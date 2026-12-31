mod layout;
mod paint;
mod tray;

use crate::{
    view::{Action, Change, View},
    win::{self, wide},
};
use layout::{Click, Dialog, Page, Scene, State, Style};
use paint::{Art, Canvas, H, W};
use std::{
    cell::{Cell, RefCell},
    mem::size_of,
    ptr::{null, null_mut},
    rc::Rc,
};
use windows_sys::Win32::System::SystemServices::SS_NOPREFIX;
use windows_sys::{
    core::w,
    Win32::{
        Foundation::*,
        Graphics::{Dwm::*, Gdi::*},
        System::{
            DataExchange::*, LibraryLoader::GetModuleHandleW, Memory::*, RemoteDesktop::*,
            Threading::*,
        },
        UI::{
            Accessibility::*, Controls::*, HiDpi::*, Input::KeyboardAndMouse::*, Shell::*,
            WindowsAndMessaging::*,
        },
    },
};

pub const UPDATE: u32 = WM_APP + 1;
const CLICK: u32 = WM_APP + 2;
const REDRAW: u32 = WM_APP + 3;
const DRAG: u32 = WM_APP + 4;
const SESSION: u32 = WM_APP + 7;
const SHELL: u32 = WM_APP + 8;
const SCROLL: u32 = WM_APP + 9;
const CLOSE: u32 = WM_APP + 10;
const FIRST: usize = 100;
const LABEL: usize = 1000;

pub trait Driver {
    // Specialize the two executables at compile time. A preview build
    // cannot route a click into a live settings or Wi-Fi implementation.
    const OFFLINE: bool = false;
    fn begin(&mut self, window: isize, tray: bool) -> View;
    fn action(&mut self, a: Action) -> Option<View>;
    fn read(&self) -> Option<View>;
}

// The message pump owns mutable application state. Re-entrant window
// procedures only see an immutable drawing snapshot and enqueue commands.
thread_local! {
    static DISPLAY:RefCell<Option<(Rc<Canvas>,Rc<Scene>)>>=const { RefCell::new(None) };
    static BACKDROP:RefCell<Option<Backdrop>>=const { RefCell::new(None) };
    static HOVER:Cell<HWND>=const { Cell::new(null_mut()) };
    static KEYBOARD:Cell<bool>=const { Cell::new(false) };
    static TASKBAR:Cell<u32>=const { Cell::new(0) };
    static DRAGGING:Cell<Option<(usize,i32)>>=const { Cell::new(None) };
}
fn drawing(f: impl FnOnce(&Canvas, &Scene)) {
    let current = DISPLAY.with(|cell| cell.borrow().clone());
    if let Some((canvas, scene)) = current {
        f(&canvas, &scene);
    }
}

// One backing bitmap for the window and its native static labels. The text
// remains available to Windows accessibility while the page is composited once.
struct Backdrop {
    dc: HDC,
    bitmap: HBITMAP,
    old: HGDIOBJ,
    size: (i32, i32),
}
impl Backdrop {
    unsafe fn paint(h: HWND, c: &Canvas, s: &Scene) {
        let size = (c.px(W), c.px(H));
        if let Some(dc) =
            BACKDROP.with(|b| b.borrow().as_ref().filter(|b| b.size == size).map(|b| b.dc))
        {
            c.base(dc, &s.base);
            return;
        }
        let dc = GetDC(h);
        let memory = CreateCompatibleDC(dc);
        let bitmap = CreateCompatibleBitmap(dc, c.px(W), c.px(H));
        ReleaseDC(h, dc);
        if bitmap.is_null() || memory.is_null() {
            if !bitmap.is_null() {
                DeleteObject(bitmap);
            }
            if !memory.is_null() {
                DeleteDC(memory);
            }
            BACKDROP.with(|b| b.replace(None));
            return;
        }
        let old = SelectObject(memory, bitmap);
        SetBkMode(memory, TRANSPARENT as i32);
        c.base(memory, &s.base);
        BACKDROP.with(|b| {
            b.replace(Some(Self {
                dc: memory,
                bitmap,
                old,
                size,
            }))
        });
    }
    unsafe fn draw(c: &Canvas, s: &Scene, dc: HDC, r: RECT) {
        BACKDROP.with(|b| {
            if let Some(back) = b.borrow().as_ref() {
                BitBlt(
                    dc,
                    0,
                    0,
                    r.right - r.left,
                    r.bottom - r.top,
                    back.dc,
                    r.left,
                    r.top,
                    SRCCOPY,
                );
            } else {
                let save = SaveDC(dc);
                SetViewportOrgEx(dc, -r.left, -r.top, null_mut());
                c.base(dc, &s.base);
                RestoreDC(dc, save);
            }
        })
    }
}
impl Drop for Backdrop {
    fn drop(&mut self) {
        unsafe {
            SelectObject(self.dc, self.old);
            DeleteObject(self.bitmap);
            DeleteDC(self.dc);
        }
    }
}

unsafe extern "system" fn label(
    h: HWND,
    msg: u32,
    w: usize,
    l: isize,
    _: usize,
    index: usize,
) -> isize {
    if msg == WM_ERASEBKGND {
        return 1;
    }
    if msg == WM_PAINT {
        let mut ps = PAINTSTRUCT::default();
        let dc = BeginPaint(h, &mut ps);
        drawing(|c, s| {
            if let Some(Art::Text(r, ..)) = s.base.art.get(index) {
                Backdrop::draw(c, s, dc, c.rect(*r));
            }
        });
        EndPaint(h, &ps);
        return 0;
    }
    DefSubclassProc(h, msg, w, l)
}

unsafe extern "system" fn button(
    h: HWND,
    msg: u32,
    w: usize,
    l: isize,
    _: usize,
    _: usize,
) -> isize {
    match msg {
        WM_SETCURSOR => {
            SetCursor(LoadCursorW(null_mut(), IDC_HAND));
            return 1;
        }
        WM_MOUSEMOVE => {
            if HOVER.replace(h) != h {
                let mut track = TRACKMOUSEEVENT {
                    cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                    dwFlags: TME_LEAVE,
                    hwndTrack: h,
                    dwHoverTime: 0,
                };
                TrackMouseEvent(&mut track);
                InvalidateRect(h, null(), 0);
            }
        }
        WM_MOUSELEAVE => {
            if HOVER.get() == h {
                HOVER.set(null_mut());
            }
            InvalidateRect(h, null(), 0);
        }
        WM_LBUTTONDOWN => {
            KEYBOARD.set(false);
            let i = (GetDlgCtrlID(h) as usize).saturating_sub(FIRST);
            drawing(|_, scene| {
                if let Some(from) = scene.items.get(i).and_then(|item| item.drag) {
                    let mut point = POINT::default();
                    GetCursorPos(&mut point);
                    DRAGGING.set(Some((from, point.y)));
                }
            });
        }
        WM_LBUTTONUP => {
            if let Some((from, y)) = DRAGGING.take() {
                let mut point = POINT::default();
                GetCursorPos(&mut point);
                if (point.y - y).abs() > 5 {
                    let parent = GetParent(h);
                    ScreenToClient(parent, &mut point);
                    drawing(|canvas, scene| {
                        for item in &scene.items {
                            if let Some(to) = item.drag {
                                let r = canvas.rect(item.rect);
                                if point.y >= r.top - 2 && point.y < r.bottom + 3 {
                                    PostMessageW(parent, DRAG, from, to as isize);
                                    break;
                                }
                            }
                        }
                    });
                    ReleaseCapture();
                    SendMessageW(h, BM_SETSTATE, 0, 0);
                    return 0;
                }
            }
        }
        WM_CAPTURECHANGED => DRAGGING.set(None),
        _ => (),
    }
    DefSubclassProc(h, msg, w, l)
}

unsafe extern "system" fn window_proc(h: HWND, msg: u32, w: usize, l: isize) -> isize {
    match msg {
        WM_PAINT => {
            let mut ps = PAINTSTRUCT::default();
            let dc = BeginPaint(h, &mut ps);
            drawing(|canvas, scene| Backdrop::draw(canvas, scene, dc, canvas.rect([0, 0, W, H])));
            EndPaint(h, &ps);
            return 0;
        }
        WM_ERASEBKGND => return 1,
        WM_DRAWITEM if l != 0 => {
            let d = &*(l as *const DRAWITEMSTRUCT);
            if d.CtlType == ODT_BUTTON {
                drawing(|canvas, scene| {
                    if let Some(item) = scene.items.get((d.CtlID as usize).saturating_sub(FIRST)) {
                        canvas.buffer(d.hDC, d.rcItem.right, d.rcItem.bottom, |dc| {
                            canvas.control(
                                dc,
                                item,
                                HOVER.get() == d.hwndItem,
                                d.itemState & ODS_SELECTED != 0,
                                d.itemState & ODS_FOCUS != 0 && KEYBOARD.get(),
                            )
                        });
                    }
                });
                return 1;
            }
        }
        WM_CTLCOLOREDIT => {
            let dc = w as HDC;
            drawing(|c, _| {
                SetTextColor(dc, c.color(paint::TEXT));
                SetBkColor(dc, c.color(paint::PANEL2));
                SetDCBrushColor(dc, c.color(paint::PANEL2));
            });
            return GetStockObject(DC_BRUSH) as isize;
        }
        WM_COMMAND if l != 0 && (w >> 16) == BN_CLICKED as usize => {
            PostMessageW(h, CLICK, w & 0xffff, l);
            return 0;
        }
        WM_NCHITTEST => {
            let mut p = POINT {
                x: l as i16 as i32,
                y: (l >> 16) as i16 as i32,
            };
            ScreenToClient(h, &mut p);
            let mut caption = false;
            drawing(|c, s| {
                caption = p.y < c.px(60)
                    && !s
                        .items
                        .iter()
                        .any(|item| PtInRect(&c.rect(item.rect), p) != 0)
            });
            return if caption {
                HTCAPTION as isize
            } else {
                HTCLIENT as isize
            };
        }
        WM_MOUSEWHEEL => {
            PostMessageW(h, SCROLL, ((w >> 16) as i16 > 0) as usize, 0);
            return 0;
        }
        WM_SIZE if w == SIZE_MINIMIZED as usize => {
            KillTimer(h, 1);
            BACKDROP.with(|b| b.replace(None));
        }
        WM_SIZE if w == SIZE_RESTORED as usize && TASKBAR.get() != 0 => {
            SetTimer(h, 1, 100, None);
        }
        WM_CLOSE => {
            PostMessageW(h, CLOSE, 0, 0);
            return 0;
        }
        WM_DESTROY => {
            PostQuitMessage(0);
            return 0;
        }
        WM_DPICHANGED | WM_SETTINGCHANGE | WM_DISPLAYCHANGE => {
            PostMessageW(h, REDRAW, 0, 0);
        }
        WM_WTSSESSION_CHANGE => {
            PostMessageW(h, SESSION, w, 0);
        }
        WM_POWERBROADCAST => {
            PostMessageW(h, SESSION, w, 1);
            return 1;
        }
        WM_QUERYENDSESSION => return 1,
        WM_ENDSESSION if w != 0 => {
            PostQuitMessage(0);
            return 0;
        }
        tray::RESTORE => {
            PostMessageW(h, SHELL, 1, 0);
            return 0;
        }
        tray::INVOKE => {
            PostMessageW(h, SHELL, 2, l);
            return 0;
        }
        _ if msg != 0 && msg == TASKBAR.get() => {
            PostMessageW(h, SHELL, 3, 0);
            return 0;
        }
        _ => (),
    }
    DefWindowProcW(h, msg, w, l)
}

unsafe fn icon(size: i32) -> HICON {
    LoadImageW(
        GetModuleHandleW(null()),
        1usize as _,
        IMAGE_ICON,
        size,
        size,
        LR_DEFAULTCOLOR,
    )
}
unsafe fn canvas(h: HWND) -> (Rc<Canvas>, RECT) {
    let mut info = MONITORINFO {
        cbSize: size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    GetMonitorInfoW(MonitorFromWindow(h, MONITOR_DEFAULTTONEAREST), &mut info);
    let area = info.rcWork;
    let dpi = if h.is_null() {
        GetDpiForSystem()
    } else {
        GetDpiForWindow(h)
    };
    let fit = ((area.right - area.left - 22) as f64 / W as f64)
        .min((area.bottom - area.top - 22) as f64 / H as f64);
    let scale = (dpi as f64 / 96.).min(fit).max(0.65);
    let mut hi = HIGHCONTRASTW {
        cbSize: size_of::<HIGHCONTRASTW>() as u32,
        ..Default::default()
    };
    SystemParametersInfoW(
        SPI_GETHIGHCONTRAST,
        hi.cbSize,
        (&mut hi as *mut HIGHCONTRASTW).cast(),
        0,
    );
    (
        Rc::new(Canvas::new(
            scale,
            icon((176. * scale) as i32),
            hi.dwFlags & HCF_HIGHCONTRASTON != 0,
        )),
        area,
    )
}
unsafe fn copy_text(h: HWND, text: &str) -> bool {
    if OpenClipboard(h) == 0 {
        return false;
    }
    let data = wide(text);
    let mem = GlobalAlloc(GMEM_MOVEABLE, data.len() * 2);
    let mut copied = false;
    if !mem.is_null() {
        let dst = GlobalLock(mem) as *mut u16;
        if !dst.is_null() {
            dst.copy_from_nonoverlapping(data.as_ptr(), data.len());
            GlobalUnlock(mem);
            copied = EmptyClipboard() != 0 && !SetClipboardData(13, mem).is_null();
        }
        if !copied {
            GlobalFree(mem);
        }
    }
    CloseClipboard();
    copied
}

struct App<D: Driver> {
    h: HWND,
    canvas: Rc<Canvas>,
    scene: Rc<Scene>,
    state: State,
    controls: Vec<HWND>,
    labels: Vec<(usize, HWND)>,
    driver: D,
    tray: Option<tray::Tray>,
    editing: bool,
    focus: Option<usize>,
    fields: Option<[String; 2]>,
}

impl<D: Driver> App<D> {
    fn send(&mut self, a: Action) {
        if let Some(v) = self.driver.action(a) {
            self.state.update(v);
        }
    }
    unsafe fn fields(&self) -> Option<[String; 2]> {
        let mut values = Vec::new();
        for (i, item) in self.scene.items.iter().enumerate() {
            if item.style == Style::Field {
                let mut text = [0u16; 128];
                let n = GetWindowTextW(self.controls[i], text.as_mut_ptr(), 128) as usize;
                values.push(
                    String::from_utf16_lossy(&text[..n])
                        .trim()
                        .to_ascii_lowercase(),
                );
            }
        }
        values.try_into().ok()
    }
    unsafe fn clock(&mut self) {
        if D::OFFLINE {
            return;
        }
        // Timers exist solely to render a changing label in a visible window.
        // The worker, not the UI, owns scheduling of any connection or check.
        use crate::engine::Status;
        let v = &mut self.state.view;
        v.time = win::now();
        let now = v.time.awake;
        let tick = match self.state.page {
            _ if self.state.dialog.is_some() => 0,
            Page::Dash
                if v.until.is_some_and(|d| d > now)
                    && matches!(
                        v.status,
                        Status::Waiting
                            | Status::Backoff
                            | Status::Miss
                            | Status::Joining
                            | Status::Settling
                            | Status::Addressing
                            | Status::Late
                    ) =>
            {
                1000
            }
            Page::Dash | Page::Add if v.scan_after > now || v.facts.fresh(now) => 5000,
            Page::Dash if v.checked.is_some_and(|(t, _)| now.saturating_sub(t) <= 132) => 5000,
            Page::Details(_) | Page::Checks if v.test_after > now => 5000,
            Page::Arm | Page::Order if v.facts.fresh(now) => 5000,
            Page::Details(_) | Page::Arm | Page::Order | Page::History => 30000,
            _ => 0,
        };
        if tick == 0 {
            KillTimer(self.h, 1);
        } else {
            SetTimer(self.h, 1, tick, None);
        }
    }
    unsafe fn render(&mut self) {
        if IsWindowVisible(self.h) == 0 || IsIconic(self.h) != 0 {
            return;
        }
        self.clock();
        let next = Rc::new(self.state.display::<D>());
        let current_focus = GetFocus();
        let previous = self.controls.iter().position(|w| *w == current_focus);
        let canvas = &self.canvas;
        let keep_fields = self.editing && next.items.iter().any(|i| i.style == Style::Field);
        let rebuild = next.items.len() != self.controls.len()
            || self
                .scene
                .items
                .iter()
                .zip(&next.items)
                .any(|(a, b)| a.style != b.style || a.rect != b.rect);
        // Keep the latest actions even when only a policy revision changed.
        // If all visible content is identical, do no painting or control work.
        if !rebuild
            && self.focus.is_none()
            && BACKDROP.with(|b| b.borrow().is_some())
            && next.base.art == self.scene.base.art
            && next
                .items
                .iter()
                .zip(&self.scene.items)
                .all(|(a, b)| a.name == b.name && a.body.art == b.body.art && a.drag == b.drag)
        {
            DISPLAY.with(|d| d.replace(Some((self.canvas.clone(), next.clone()))));
            self.scene = next;
            return;
        }
        if self.editing {
            self.fields = self.fields();
        }
        self.editing = next.items.iter().any(|i| i.style == Style::Field);
        if self.state.page != Page::Checks {
            self.fields = None;
        }
        let relabel = rebuild
            || next.base.art.len() != self.scene.base.art.len()
            || next
                .base
                .art
                .iter()
                .zip(&self.scene.base.art)
                .any(|(a, b)| match (a, b) {
                    (Art::Text(ra, ..), Art::Text(rb, ..)) => ra != rb,
                    (Art::Text(..), _) | (_, Art::Text(..)) => true,
                    _ => false,
                });
        if relabel {
            for (_, h) in self.labels.drain(..) {
                DestroyWindow(h);
            }
        }
        if rebuild {
            for h in self.controls.drain(..) {
                DestroyWindow(h);
            }
            HOVER.set(null_mut());
        }
        DISPLAY.with(|d| d.replace(Some((self.canvas.clone(), next.clone()))));
        Backdrop::paint(self.h, canvas, &next);
        if relabel {
            for (i, part) in next.base.art.iter().enumerate() {
                if let Art::Text(rect, _, _, _, value, _) = part {
                    let r = canvas.rect(*rect);
                    let child = CreateWindowExW(
                        0,
                        w!("STATIC"),
                        wide(value).as_ptr(),
                        WS_CHILD | WS_VISIBLE | SS_NOPREFIX,
                        r.left,
                        r.top,
                        r.right - r.left,
                        r.bottom - r.top,
                        self.h,
                        (LABEL + i) as _,
                        GetModuleHandleW(null()),
                        null(),
                    );
                    SetWindowSubclass(child, Some(label), 2, i);
                    self.labels.push((i, child));
                }
            }
        } else {
            for &(i, h) in &self.labels {
                if let (Art::Text(_, _, _, _, v, _), Art::Text(_, _, _, _, old, _)) =
                    (&next.base.art[i], &self.scene.base.art[i])
                {
                    if v != old {
                        SetWindowTextW(h, wide(v).as_ptr());
                    }
                }
            }
        }
        let mut input = 0;
        let mut wanted = None;
        for (i, item) in next.items.iter().enumerate() {
            let r = canvas.rect(item.rect);
            let edit = item.style == Style::Field;
            let mut value = &item.name;
            if edit {
                if let Some(data) = &self.fields {
                    value = &data[input];
                }
                input += 1;
            }
            if rebuild {
                let class = if edit { w!("EDIT") } else { w!("BUTTON") };
                let flags = if edit { ES_AUTOHSCROLL } else { BS_OWNERDRAW };
                let h = CreateWindowExW(
                    0,
                    class,
                    wide(value).as_ptr(),
                    WS_CHILD | WS_VISIBLE | WS_TABSTOP | flags as u32,
                    r.left,
                    r.top,
                    r.right - r.left,
                    r.bottom - r.top,
                    self.h,
                    (FIRST + i) as _,
                    GetModuleHandleW(null()),
                    null(),
                );
                if edit {
                    SendMessageW(h, EM_SETLIMITTEXT, 120, 0);
                    SendMessageW(
                        h,
                        WM_SETFONT,
                        canvas.font(paint::Font::Mono, 16) as usize,
                        0,
                    );
                } else {
                    SetWindowSubclass(h, Some(button), 1, 0);
                }
                self.controls.push(h);
            } else if !edit && item.name != self.scene.items[i].name {
                SetWindowTextW(self.controls[i], wide(&item.name).as_ptr());
            }
            if item.drag.is_some() && item.drag == self.focus {
                wanted = Some(i);
            }
        }
        if rebuild {
            if wanted.is_none() && keep_fields {
                wanted = previous;
            }
            if wanted.is_none() && KEYBOARD.get() {
                wanted = next.items.iter().position(|item| {
                    !matches!(
                        item.click,
                        Click::Hide
                            | Click::Minimize
                            | Click::Go(Page::Dash | Page::Settings | Page::History)
                    )
                });
            }
        }
        self.focus = None;
        self.scene = next;
        if let Some(i) = wanted.filter(|i| *i < self.controls.len()) {
            SetFocus(self.controls[i]);
            NotifyWinEvent(EVENT_OBJECT_NAMECHANGE, self.controls[i], OBJID_CLIENT, 0);
        }
        RedrawWindow(
            self.h,
            null(),
            null_mut(),
            RDW_INVALIDATE | RDW_ALLCHILDREN | RDW_UPDATENOW,
        );
    }
    unsafe fn show(&mut self) {
        ShowWindow(self.h, SW_RESTORE);
        SetForegroundWindow(self.h);
        self.render();
    }
    unsafe fn hide(&mut self) {
        if D::OFFLINE {
            self.exit();
            return;
        }
        KillTimer(self.h, 1);
        if self.tray.as_ref().is_some_and(|t| t.present) {
            ShowWindow(self.h, SW_HIDE);
            BACKDROP.with(|b| b.replace(None));
        } else {
            ShowWindow(self.h, SW_MINIMIZE);
        }
    }
    unsafe fn exit(&mut self) {
        self.send(Action::Quit);
        self.tray.take();
        DestroyWindow(self.h);
    }
    unsafe fn open_settings(&mut self, wifi: bool) {
        if D::OFFLINE {
            if wifi {
                self.state.go(Page::SampleWifi);
            } else {
                self.send(Action::SampleAccess);
            }
            return;
        }
        let uri = if wifi {
            w!("ms-settings:network-wifi")
        } else {
            w!("ms-settings:privacy-location")
        };
        if ShellExecuteW(self.h, w!("open"), uri, null(), null(), SW_SHOWNORMAL) as isize <= 32 {
            self.state.note = Some("Couldn’t open Windows Settings.".into());
        }
    }
    unsafe fn click(&mut self, c: Click) {
        use Click::*;
        self.state.note = None;
        match c {
            Sample(i) => {
                if D::OFFLINE {
                    self.send(Action::Sample(i));
                    self.state = State::new(self.state.view.clone());
                    if i == 1 {
                        self.state.page = Page::Welcome;
                    }
                }
            }
            Go(page) => self.state.go(page),
            Return if self.state.dialog.is_some() => self.state.dialog = None,
            Return if self.state.page == Page::Dash || self.state.page == Page::Welcome => {
                self.hide();
                return;
            }
            Return => self.state.go(self.state.back()),
            Hide => {
                self.hide();
                return;
            }
            Quit => {
                self.exit();
                return;
            }
            Minimize => {
                ShowWindow(self.h, SW_MINIMIZE);
                return;
            }
            Reject => self.state.dialog = None,
            Confirm(d) => self.state.dialog = Some(*d),
            Begin(skip) => {
                if self.state.page == Page::Welcome
                    && self.state.view.startup != Some(self.state.startup_on)
                {
                    self.send(Action::Startup(self.state.startup_on));
                }
                self.state.onboarded = true;
                if skip {
                    self.state.go(Page::Dash);
                } else {
                    self.state.go(Page::Adapters);
                    self.send(Action::Discover);
                }
            }
            FlipWelcome => self.state.startup_on = !self.state.startup_on,
            Apply(a, go) => {
                self.state.dialog = None;
                if let Some(page) = go {
                    self.state.go(page);
                }
                self.send(a);
            }
            AskArm => {
                if self.state.view.book.policy.rows.is_empty() {
                    self.state.go(Page::Add);
                } else {
                    self.state.go(Page::Arm);
                }
            }
            Save => {
                let choice =
                    Action::Edit(self.state.revision, Change::Order(self.state.draft.clone()));
                self.state.go(Page::Dash);
                self.send(choice);
            }
            Move(i, delta) => {
                let to = i.saturating_add_signed(delta as isize);
                self.state.reorder(i, to);
                self.focus = Some(to);
            }
            Jump(i) => self.state.offset = i,
            Reset => {
                self.state.failed.clear();
                self.state.offset = 0;
            }
            Fail(k) => {
                self.state.failed.push(k);
                self.state.offset = 0;
            }
            WifiSettings => self.open_settings(true),
            LocationSettings => self.open_settings(false),
            CopyText => {
                let Some(v) = &self.state.frozen else {
                    return;
                };
                self.state.note = Some(
                    if copy_text(self.h, &layout::redacted(v)) {
                        "Redacted events copied."
                    } else {
                        "Clipboard unavailable."
                    }
                    .into(),
                );
            }
            ConfigHosts => {
                let Some(pair) = self.fields() else {
                    return;
                };
                if !crate::model::valid_hosts(&pair) {
                    self.state.note = Some(
                        "Enter two distinct public hostnames without https:// or paths.".into(),
                    );
                } else {
                    let body=format!("{}\n{}\n\nI’m authorized to use both HTTPS echo services. Checks disclose my IP address and timing, and can use paid data. Changing the pair pauses recovery and clears old tests.",pair[0],pair[1]);
                    self.state.dialog = Some(Dialog {
                        title: "Allow internet checks?".into(),
                        body,
                        label: "Use these hosts".into(),
                        danger: false,
                        action: self
                            .state
                            .edit(Change::Hosts(Some(pair)), Some(Page::Settings)),
                    });
                }
            }
        }
        self.render();
    }

    unsafe fn shell(&mut self, kind: usize, param: isize) {
        if kind == 1 {
            self.show();
            return;
        }
        let Some(tray) = &mut self.tray else {
            return;
        };
        if kind == 3 {
            tray.add();
            return;
        }
        let click = match param as u32 & 0xffff {
            NIN_SELECT | 1025 | WM_LBUTTONUP | NIN_BALLOONUSERCLICK => Some(Click::Go(Page::Dash)),
            WM_CONTEXTMENU | WM_RBUTTONUP => tray.menu(self.h, self.state.view.book.policy.armed),
            _ => None,
        };
        if let Some(action) = click {
            if !matches!(action, Click::Quit | Click::Apply(..)) {
                self.show();
            }
            self.click(action);
        }
    }
    unsafe fn resize(&mut self) {
        let (c, area) = canvas(self.h);
        let mut rect = RECT::default();
        GetWindowRect(self.h, &mut rect);
        let w = c.px(W);
        let h = c.px(H);
        let x = rect.left.min(area.right - w).max(area.left);
        let y = rect.top.min(area.bottom - h).max(area.top);
        SetWindowPos(
            self.h,
            null_mut(),
            x,
            y,
            w,
            h,
            SWP_NOZORDER | SWP_NOACTIVATE,
        );
        if self.editing {
            self.fields = self.fields();
        }
        self.editing = false;
        for h in self.controls.drain(..) {
            DestroyWindow(h);
        }
        for (_, h) in self.labels.drain(..) {
            DestroyWindow(h);
        }
        self.canvas = c;
        self.render();
    }
    unsafe fn process(&mut self, msg: &MSG) -> bool {
        let w = msg.wParam;
        let l = msg.lParam;
        match msg.message {
            UPDATE => {
                if let Some(v) = self.driver.read() {
                    if let Some(tray) = &mut self.tray {
                        tray.update(&v);
                    }
                    self.state.update(v);
                    self.render();
                }
            }
            CLICK => {
                let i = w.saturating_sub(FIRST);
                if self.controls.get(i).copied() == Some(l as HWND) {
                    self.click(self.scene.items[i].click.clone());
                }
            }
            REDRAW => self.resize(),
            DRAG => {
                self.state.reorder(w, l as usize);
                self.focus = Some(l as usize);
                self.render();
            }
            SHELL => self.shell(w, l),
            CLOSE => self.hide(),
            SESSION if l == 1 => match w as u32 {
                PBT_APMSUSPEND => self.send(Action::Sleep),
                PBT_APMRESUMEAUTOMATIC | PBT_APMRESUMESUSPEND => self.send(Action::Wake),
                _ => (),
            },
            SESSION => match w as u32 {
                WTS_SESSION_LOCK | WTS_CONSOLE_DISCONNECT | WTS_REMOTE_DISCONNECT => {
                    self.send(Action::Session(true))
                }
                WTS_SESSION_UNLOCK | WTS_CONSOLE_CONNECT | WTS_REMOTE_CONNECT => {
                    self.send(Action::Session(false))
                }
                _ => (),
            },
            WM_TIMER if w == 1 => {
                if !D::OFFLINE && IsWindowVisible(self.h) != 0 && IsIconic(self.h) == 0 {
                    self.render();
                }
            }
            SCROLL => {
                if let Some((offset, total, per)) = self.scene.pages {
                    if w != 0 {
                        self.click(Click::Jump(offset.saturating_sub(per)));
                    } else if offset + per < total {
                        self.click(Click::Jump(offset + per));
                    }
                }
            }
            WM_KEYDOWN => {
                KEYBOARD.set(true);
                let i = self.controls.iter().position(|h| *h == GetFocus());
                let key = w as u16;
                let shift = GetKeyState(VK_SHIFT as i32) < 0;
                let control = GetKeyState(VK_CONTROL as i32) < 0;
                if key == VK_ESCAPE {
                    self.click(Click::Return);
                } else if key == VK_TAB && !self.controls.is_empty() {
                    let n = self.controls.len();
                    let index = if shift {
                        i.map_or(n - 1, |x| (x + n - 1) % n)
                    } else {
                        i.map_or(0, |x| (x + 1) % n)
                    };
                    SetFocus(self.controls[index]);
                } else if key == VK_RETURN && i.is_some() {
                    let item = &self.scene.items[i.unwrap()];
                    if item.style == Style::Field {
                        self.click(Click::ConfigHosts);
                    } else {
                        self.click(item.click.clone());
                    }
                } else if control
                    && (key == VK_UP || key == VK_DOWN)
                    && self.state.page == Page::Order
                {
                    if let Some(row) = i.and_then(|i| self.scene.items[i].drag) {
                        self.click(Click::Move(row, if key == VK_UP { -1 } else { 1 }));
                    }
                } else if key == VK_NEXT || key == VK_PRIOR {
                    PostMessageW(self.h, SCROLL, (key == VK_PRIOR) as usize, 0);
                } else {
                    return false;
                }
            }
            _ => return false,
        }
        true
    }
}

pub fn run<D: Driver>(mut driver: D) {
    let offline = D::OFFLINE;
    unsafe {
        let instance = GetModuleHandleW(null());
        let class = if offline {
            w!("NetBruh.Preview")
        } else {
            w!("NetBruh.Owner")
        };
        let name = if offline {
            w!("Local\\NetBruh.OfflinePreview")
        } else {
            w!("Global\\NetBruh.Desktop.Owner")
        };
        let mutex = CreateMutexW(null(), 0, name);
        if mutex.is_null() || GetLastError() == ERROR_ALREADY_EXISTS {
            let existing = FindWindowW(class, null());
            if !existing.is_null() {
                PostMessageW(existing, tray::RESTORE, 0, 0);
            } else {
                MessageBoxW(null_mut(),w!("NetBruh is already running in another session or ownership is unavailable."),w!("NetBruh"),MB_ICONINFORMATION);
            }
            if !mutex.is_null() {
                CloseHandle(mutex);
            }
            return;
        }
        let (c, area) = canvas(null_mut());
        let w = c.px(W);
        let h = c.px(H);
        let main = icon(48);
        let small = icon(24);
        let cls = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(window_proc),
            hInstance: instance,
            hIcon: main,
            hIconSm: small,
            hCursor: LoadCursorW(null_mut(), IDC_ARROW),
            lpszClassName: class,
            ..Default::default()
        };
        RegisterClassExW(&cls);
        let title = if offline {
            w!("NetBruh — Offline Preview")
        } else {
            w!("NetBruh")
        };
        let window = CreateWindowExW(
            WS_EX_APPWINDOW,
            class,
            title,
            WS_POPUP | WS_SYSMENU | WS_MINIMIZEBOX | WS_CLIPCHILDREN,
            area.left + (area.right - area.left - w) / 2,
            area.top + (area.bottom - area.top - h) / 2,
            w,
            h,
            null_mut(),
            null_mut(),
            instance,
            null(),
        );
        if window.is_null() {
            CloseHandle(mutex);
            return;
        }
        let edges = MARGINS {
            cxLeftWidth: 1,
            cxRightWidth: 1,
            cyTopHeight: 1,
            cyBottomHeight: 1,
        };
        DwmExtendFrameIntoClientArea(window, &edges);
        let tray = if offline {
            None
        } else {
            Some(tray::Tray::new(window, small))
        };
        if let Some(t) = &tray {
            TASKBAR.set(t.restarted);
        }
        let startup = !offline && std::env::args_os().any(|arg| arg == "--tray");
        let hide = startup && tray.as_ref().is_some_and(|t| t.present);
        let session =
            offline || WTSRegisterSessionNotification(window, NOTIFY_FOR_THIS_SESSION) != 0;
        if !session {
            // Without lock and console change notifications a stale dialog
            // could outlive the signed-in owner's explicit authorization.
            drop(tray);
            if !startup {
                MessageBoxW(window,w!("Windows session events are unavailable. Recovery did not start. Reopen NetBruh after sign-in is complete."),w!("NetBruh"),MB_ICONWARNING);
            }
            DestroyWindow(window);
            DestroyIcon(main);
            DestroyIcon(small);
            CloseHandle(mutex);
            return;
        }
        let initial = driver.begin(window as isize, startup);
        let mut app = App {
            h: window,
            canvas: c,
            scene: Rc::new(Scene::default()),
            state: State::new(initial),
            controls: Vec::new(),
            labels: Vec::new(),
            driver,
            tray,
            editing: false,
            focus: None,
            fields: None,
        };
        if !hide {
            app.show();
        }

        let mut msg = MSG::default();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            if !app.process(&msg) {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
        if !offline && session {
            WTSUnRegisterSessionNotification(window);
        }
        DISPLAY.with(|cell| cell.replace(None));
        BACKDROP.with(|cell| cell.replace(None));
        drop(app);
        DestroyIcon(main);
        DestroyIcon(small);
        CloseHandle(mutex);
    }
}
