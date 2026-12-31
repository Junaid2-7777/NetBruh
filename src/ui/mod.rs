mod controls;
mod drag;
mod frame;
mod icons;
mod intro;
mod layout;
mod motion;
mod paint;
mod portrait;
mod preferences;
mod profiles;
mod sizing;
mod tray;
mod usage;

use crate::{
    view::{Action, Change, View},
    win::{self, wide},
};
use layout::{Click, Dialog, Page, Scene, State, Style};
use paint::{Art, Canvas, H, W};
use preferences::{Preferences, UiSize};
use std::{
    cell::{Cell, RefCell},
    mem::{size_of, size_of_val},
    ptr::{null, null_mut},
    rc::Rc,
    time::Instant,
};
use windows_sys::Win32::System::SystemServices::{
    HEAP_OPTIMIZE_RESOURCES_CURRENT_VERSION, HEAP_OPTIMIZE_RESOURCES_INFORMATION, SS_NOPREFIX,
};
use windows_sys::{
    core::w,
    Win32::{
        Foundation::*,
        Graphics::Gdi::*,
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
const SLIDE_TIMER: usize = 7;
const EDGE_TIMER: usize = 8;
const SESSION: u32 = WM_APP + 7;
const SHELL: u32 = WM_APP + 8;
const SCROLL: u32 = WM_APP + 9;
const CLOSE: u32 = WM_APP + 10;
const RESTORED: u32 = WM_APP + 11;
const INTRO_TIMER: usize = 2;
const MOTION_TIMER: usize = 3;
const HINT_TIMER: usize = 4;
const USAGE_TIMER: usize = 5;
const TRIM: u32 = WM_APP + 12;
const QUERY: u32 = WM_APP + 13;
const CANCEL_POINTER: u32 = WM_APP + 14;
const LIST_TIMER: usize = 6;
const FIRST: usize = 100;
const LABEL: usize = 1000;

pub trait Driver {
    // Specialize the two executables at compile time. A preview build
    // cannot route a click into a live settings or Wi-Fi implementation.
    const OFFLINE: bool = false;
    fn begin(&mut self, window: isize, tray: bool) -> View;
    fn action(&mut self, a: Action, current: &mut View);
    fn read(&self) -> Option<View>;
    fn log_folder(&mut self, _: &mut View) -> Result<std::path::PathBuf, ()> {
        Ok(win::storage::Store::open()?.logs())
    }
}

// The message pump owns mutable application state. Re-entrant window
// procedures only see an immutable drawing snapshot and enqueue commands.
thread_local! {
    static DISPLAY:RefCell<Option<(Rc<Canvas>,Rc<Scene>)>>=const { RefCell::new(None) };
    static HOVER:Cell<HWND>=const { Cell::new(null_mut()) };
    static KEYBOARD:Cell<bool>=const { Cell::new(false) };
    static TASKBAR:Cell<u32>=const { Cell::new(0) };
    static DPI_RECT:Cell<Option<RECT>>=const { Cell::new(None) };
}
fn drawing(f: impl FnOnce(&Canvas, &Scene)) {
    let current = DISPLAY.with(|cell| cell.borrow().clone());
    if let Some((canvas, scene)) = current {
        f(&canvas, &scene);
    }
}

// Use the position carried by each input message, even when Windows has
// already queued the next move. Capture can deliver events to the parent.
unsafe fn pointer_position(msg: &MSG, target: HWND) -> POINT {
    let mut p = POINT {
        x: msg.lParam as i16 as i32,
        y: (msg.lParam >> 16) as i16 as i32,
    };
    MapWindowPoints(msg.hwnd, target, &mut p, 1);
    p
}

// Native labels remain available to assistive technology. The parent paints
// their pixels along with the rest of the frame.
unsafe extern "system" fn label(
    h: HWND,
    msg: u32,
    w: usize,
    l: isize,
    _: usize,
    _: usize,
) -> isize {
    match msg {
        WM_SETTEXT => DefWindowProcW(h, msg, w, l),
        WM_ERASEBKGND => 1,
        WM_PAINT => {
            ValidateRect(h, null());
            0
        }
        _ => DefSubclassProc(h, msg, w, l),
    }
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
            let mut cursor = IDC_HAND;
            drawing(|_, scene| {
                let index = (GetDlgCtrlID(h) as usize).saturating_sub(FIRST);
                if scene
                    .items
                    .get(index)
                    .is_some_and(|i| i.style == Style::Profiles)
                {
                    cursor = IDC_ARROW;
                }
            });
            SetCursor(LoadCursorW(null_mut(), cursor));
            return 1;
        }
        WM_PAINT => {
            ValidateRect(h, null());
            return 0;
        }
        WM_ERASEBKGND => return 1,
        WM_MOUSEMOVE => frame::entered(h, l as i16 as i32),
        WM_MOUSEHOVER => frame::hovered(h),
        WM_MOUSELEAVE => frame::left(h),
        WM_SETFOCUS | WM_KILLFOCUS | BM_SETSTATE => frame::changed(h),
        WM_LBUTTONDOWN => {
            KEYBOARD.set(false);
            frame::pressed(h);
        }
        WM_CAPTURECHANGED => frame::changed(h),
        _ => (),
    }
    DefSubclassProc(h, msg, w, l)
}

unsafe extern "system" fn window_proc(h: HWND, msg: u32, w: usize, l: isize) -> isize {
    match msg {
        WM_PAINT => {
            let mut ps = PAINTSTRUCT::default();
            let dc = BeginPaint(h, &mut ps);
            drawing(|canvas, scene| frame::paint(dc, ps.rcPaint, canvas, scene));
            EndPaint(h, &ps);
            return 0;
        }
        WM_ERASEBKGND => return 1,
        WM_DRAWITEM => return 1,
        WM_CTLCOLORBTN | WM_CTLCOLORSTATIC => return GetStockObject(NULL_BRUSH) as isize,
        WM_ACTIVATEAPP if w == 0 => {
            HOVER.set(null_mut());
            frame::clear_hint(h);
        }
        WM_CTLCOLOREDIT => {
            let dc = w as HDC;
            drawing(|c, _| {
                let opacity = c.entrance.get().map_or(0, |entry| entry.opacity);
                let shade = |ink| paint::mix(c.color(ink), c.color(paint::BG), opacity);
                SetTextColor(dc, shade(paint::TEXT));
                SetBkColor(dc, shade(paint::PANEL2));
                SetDCBrushColor(dc, shade(paint::PANEL2));
            });
            return GetStockObject(DC_BRUSH) as isize;
        }
        WM_COMMAND if l != 0 && (w >> 16) == BN_CLICKED as usize => {
            PostMessageW(h, CLICK, w & 0xffff, l);
            return 0;
        }
        WM_COMMAND if l != 0 && (w >> 16) == EN_CHANGE as usize => {
            PostMessageW(h, QUERY, w & 0xffff, l);
            return 0;
        }
        WM_CAPTURECHANGED | WM_CANCELMODE => {
            PostMessageW(h, CANCEL_POINTER, (msg == WM_CANCELMODE) as usize, 0);
        }
        WM_SETCURSOR if w as HWND == h => {
            let mut p = POINT::default();
            GetCursorPos(&mut p);
            ScreenToClient(h, &mut p);
            let mut edge = None;
            drawing(|c, s| {
                if !matches!(s.base.art.first(), Some(Art::Intro(_))) {
                    edge = sizing::Edge::at(c, p);
                }
            });
            if let Some(edge) = edge {
                edge.cursor();
                return 1;
            }
        }
        WM_NCHITTEST => {
            let mut p = POINT {
                x: l as i16 as i32,
                y: (l >> 16) as i16 as i32,
            };
            ScreenToClient(h, &mut p);
            let mut caption = false;
            drawing(|c, s| {
                caption = !c.full
                    && sizing::Edge::at(c, p).is_none()
                    && !matches!(s.base.art.first(), Some(Art::Intro(_)))
                    && p.y < c.px(paint::TITLE)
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
            KillTimer(h, INTRO_TIMER);
            KillTimer(h, MOTION_TIMER);
            KillTimer(h, HINT_TIMER);
            PostMessageW(h, TRIM, 0, 0);
        }
        WM_SIZE if w == SIZE_RESTORED as usize => {
            PostMessageW(h, RESTORED, 0, 0);
        }
        WM_CLOSE => {
            PostMessageW(h, CLOSE, 0, 0);
            return 0;
        }
        WM_DESTROY => {
            PostQuitMessage(0);
            return 0;
        }
        WM_TIMECHANGE => {
            // Recompute UTC day and expiry labels if the wall clock jumps.
            PostMessageW(h, WM_TIMER, 1, 0);
        }
        WM_DPICHANGED => {
            // The recommended bounds live only for this dispatch.
            if l != 0 && IsIconic(h) == 0 {
                DPI_RECT.set(Some(*(l as *const RECT)));
            }
            PostMessageW(h, REDRAW, 0, 0);
            return 0;
        }
        WM_SETTINGCHANGE | WM_DISPLAYCHANGE => {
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

unsafe fn work_area(h: HWND) -> RECT {
    let mut info = MONITORINFO {
        cbSize: size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    GetMonitorInfoW(MonitorFromWindow(h, MONITOR_DEFAULTTONEAREST), &mut info);
    // Fullscreen fills this display's work area, including when the taskbar
    // is anchored to the top or side or the display has a negative origin.
    info.rcWork
}

unsafe fn canvas(h: HWND, full: bool, size: UiSize, requested: Option<RECT>) -> (Rc<Canvas>, RECT) {
    let area = work_area(h);
    let dpi = if h.is_null() {
        GetDpiForSystem()
    } else {
        GetDpiForWindow(h)
    };
    let (w, h) = (area.right - area.left, area.bottom - area.top);
    let base = dpi as f64 / 96.;
    // Preserve the exact requested pixel dimensions across UI size changes.
    // A small display or a drag below the design minimum can still fit every
    // screen. Above it the layout grows and text keeps its chosen size.
    let pixels = if full {
        (w, h)
    } else if let Some(r) = requested {
        (
            (r.right - r.left).clamp(1, w),
            (r.bottom - r.top).clamp(1, h),
        )
    } else {
        let initial = base
            .min((w - 20) as f64 / W as f64)
            .min((h - 20) as f64 / H as f64);
        (
            (initial * W as f64).round() as i32,
            (initial * H as f64).round() as i32,
        )
    };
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
            dpi,
            pixels,
            full,
            hi.dwFlags & HCF_HIGHCONTRASTON != 0,
            size,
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

// Preserve the exact input and selection when fullscreen or sidebar changes
// recreate Win32 controls. A layout command should never trigger a page action.
struct WindowFocus {
    index: Option<usize>,
    selection: Option<usize>,
}

struct App<D: Driver> {
    h: HWND,
    canvas: Rc<Canvas>,
    restore: Option<RECT>,
    sizing: Option<sizing::Drag>,
    first_open: bool,
    intro: Option<Instant>,
    motion: Option<motion::Motion>,
    usage: usage::Monitor,
    scroll: Option<profiles::Scroll>,
    thumb: Option<i32>,
    pick: Option<drag::Pick>,
    layout: Option<(Page, bool, bool)>,
    scene: Rc<Scene>,
    state: State,
    controls: Vec<HWND>,
    labels: Vec<(usize, HWND)>,
    driver: D,
    tray: Option<tray::Tray>,
    editing: bool,
    focus: Option<usize>,
    reflow: Option<WindowFocus>,
    fields: Option<[String; 2]>,
}

impl<D: Driver> App<D> {
    fn send(&mut self, a: Action) {
        self.driver.action(a, &mut self.state.view);
        if D::OFFLINE {
            self.state.sync_view(true);
        }
    }
    unsafe fn fields(&self) -> Option<[String; 2]> {
        let mut fields = self
            .scene
            .items
            .iter()
            .zip(&self.controls)
            .filter(|(item, _)| item.style == Style::Field)
            .map(|(_, &window)| {
                let mut text = [0u16; 128];
                let n = GetWindowTextW(window, text.as_mut_ptr(), text.len() as i32) as usize;
                String::from_utf16_lossy(&text[..n])
            });
        Some([fields.next()?, fields.next()?])
    }
    unsafe fn hostnames(&self) -> Option<[String; 2]> {
        self.fields()
            .map(|pair| pair.map(|value| value.trim().to_ascii_lowercase()))
    }
    unsafe fn remember_focus(&mut self) {
        let focus = GetFocus();
        let index = self.controls.iter().position(|h| *h == focus);
        let selection = index
            .filter(|&i| self.scene.items[i].style.is_edit())
            .map(|_| SendMessageW(focus, EM_GETSEL, 0, 0) as usize);
        self.reflow = Some(WindowFocus { index, selection });
    }
    unsafe fn start_intro(&mut self) {
        if self.canvas.contrast {
            return;
        }
        if frame::motion_enabled() {
            KillTimer(self.h, 1);
            self.intro = Some(Instant::now());
        }
    }
    unsafe fn stop_intro(&mut self) {
        if self.intro.take().is_some() {
            KillTimer(self.h, INTRO_TIMER);
        }
    }
    unsafe fn render(&mut self) {
        if IsWindowVisible(self.h) == 0 || IsIconic(self.h) != 0 {
            return;
        }
        if self.state.page != Page::Order && self.canvas.lift.get().is_some() {
            self.finish_landing();
        }
        if self.state.page != Page::Add || self.state.dialog.is_some() {
            self.stop_scroll();
        }
        let beat = self.intro.and_then(|at| {
            let ms = at.elapsed().as_millis();
            if ms >= u128::from(intro::DURATION) || self.canvas.contrast {
                return None;
            }
            let (frame, delay) = intro::timing(ms as u32);
            (SetTimer(self.h, INTRO_TIMER, delay, None) != 0).then_some(frame)
        });
        let next = if let Some(frame) = beat {
            if self.reflow.is_none() {
                if let [Art::Intro(current)] = self.scene.base.art.as_slice() {
                    if current.replace(frame) != frame {
                        let area = self.canvas.intro_damage();
                        RedrawWindow(
                            self.h,
                            &area,
                            null_mut(),
                            RDW_INVALIDATE | RDW_UPDATENOW | RDW_NOCHILDREN,
                        );
                    }
                    return;
                }
            }
            let mut splash = Scene::default();
            splash.base.art = vec![Art::Intro(Cell::new(frame))];
            Rc::new(splash)
        } else {
            self.stop_intro();
            self.usage.start(self.h, &self.canvas);
            if !D::OFFLINE {
                self.state.view.time = win::now();
            }
            let scene = self.state.display::<D>(&self.canvas, self.state.rail());
            if !D::OFFLINE {
                if scene.next_label != 0 {
                    SetTimer(self.h, 1, scene.next_label, None);
                } else if self.scene.next_label != 0 {
                    KillTimer(self.h, 1);
                }
            }
            Rc::new(scene)
        };
        let layout = self.intro.is_none().then_some((
            self.state.page,
            self.state.collapsed,
            self.state.dialog.is_some(),
        ));
        let from = self.motion.as_ref().map_or_else(
            || match self.layout {
                Some((_, true, _)) => paint::RAIL,
                _ => paint::SIDEBAR,
            },
            |motion| motion.rail,
        );
        let animate = matches!((self.layout,layout), (Some(prev),Some(new)) if prev != new)
            && !self.scene.items.is_empty();
        let reflow = self.reflow.take();
        let current_focus = GetFocus();
        let previous = self.controls.iter().position(|w| *w == current_focus);
        let keep_fields = self.editing && next.items.iter().any(|i| i.style.is_edit());
        let rebuild = reflow.is_some()
            || next.items.len() != self.controls.len()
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
            && !animate
            && next.base.art == self.scene.base.art
            && next.controls.art == self.scene.controls.art
            && next
                .items
                .iter()
                .zip(&self.scene.items)
                .all(|(a, b)| a.name == b.name && a.start == b.start && a.slot() == b.slot())
        {
            if self.motion.is_none() {
                DISPLAY.with(|d| d.replace(Some((self.canvas.clone(), next.clone()))));
            }
            self.scene = next;
            return;
        }
        let mut areas = [[0; 4]; 4];
        let damage = if !rebuild
            && !animate
            && self.layout.is_some()
            && self.motion.is_none()
            && self.focus.is_none()
            && self.canvas.lift.get().is_none()
            && !frame::showing_hint()
        {
            next.damage(&self.scene, &mut areas)
        } else {
            None
        };
        if self.editing {
            self.fields = self.fields();
        }
        self.editing = next.items.iter().any(|i| i.style.is_edit());
        if self.state.page != Page::Checks {
            self.fields = None;
        }
        self.stop_motion();
        if rebuild {
            frame::clear_hint(self.h);
        }
        let reflowed = reflow.is_some() || self.layout.is_none();
        // During a drag, leave unchanged children at their current physical
        // coordinates. Their accessibility handles can stay in place too.
        let rescaled = reflowed
            && DISPLAY.with(|d| {
                d.borrow()
                    .as_ref()
                    .is_none_or(|(old, _)| old.scale != self.canvas.scale)
            });
        self.sync_labels(&next, rescaled);
        let mut wanted = self.sync_controls(&next, rebuild, reflowed, rescaled);
        if rebuild {
            if wanted.is_none() && keep_fields {
                wanted = previous;
            }
            if let Some(ref before) = reflow {
                // A collapsed rail removes the author link. Opening the
                // introduction also inserts a link before the next heading.
                wanted = before.index.and_then(|i| {
                    let previous = &self.scene.items[i];
                    if let Click::Expand(section) = previous.click {
                        return next.items.iter().position(
                            |item| matches!(item.click, Click::Expand(s) if section == s),
                        );
                    }
                    if previous.style == Style::Byline && self.state.collapsed {
                        return next
                            .items
                            .iter()
                            .position(|item| matches!(item.click, Click::Sidebar));
                    }
                    Some(if i >= self.scene.body_start.1 {
                        i - self.scene.body_start.1 + next.body_start.1
                    } else {
                        i
                    })
                });
            } else if matches!(self.scene.base.art.first(), Some(Art::Intro(_))) {
                // Skipping launch must never hand a key press to an action.
                wanted = None;
            } else if wanted.is_none() && KEYBOARD.get() {
                wanted = next.items.iter().position(|item| {
                    !matches!(
                        item.click,
                        Click::Hide
                            | Click::Minimize
                            | Click::Fullscreen
                            | Click::Sidebar
                            | Click::Navigate(_)
                            | Click::Credit
                    )
                });
            }
        }
        self.focus = None;
        self.layout = layout;
        self.scene = next;
        if let Some(i) = wanted.filter(|&i| {
            i < self.controls.len() && (self.sizing.is_none() || self.controls[i] != current_focus)
        }) {
            SetFocus(self.controls[i]);
            if let Some(sel) = reflow.and_then(|f| f.selection) {
                SendMessageW(
                    self.controls[i],
                    EM_SETSEL,
                    sel & 0xffff,
                    (sel >> 16) as isize,
                );
            }
            NotifyWinEvent(EVENT_OBJECT_NAMECHANGE, self.controls[i], OBJID_CLIENT, 0);
        }
        if let Some(areas) = damage {
            // Paint separate small buffers. A single union rectangle for the
            // connection status and refresh action would include the portrait.
            DISPLAY.with(|slot| slot.replace(Some((self.canvas.clone(), self.scene.clone()))));
            for &area in areas {
                RedrawWindow(
                    self.h,
                    &self.canvas.rect(area),
                    null_mut(),
                    RDW_INVALIDATE | RDW_UPDATENOW | RDW_NOCHILDREN,
                );
            }
        } else if animate {
            self.animate(from);
        } else {
            self.present(self.scene.clone(), None);
        }
    }
    unsafe fn release_view(&mut self) {
        self.cancel_pick();
        self.stop_scroll();
        self.usage.stop(self.h);
        self.stop_intro();
        self.stop_motion();
        frame::clear_hint(self.h);
        HOVER.set(null_mut());
        if self.editing {
            self.fields = self.fields();
        }
        self.editing = false;
        self.layout = None;
        for child in std::mem::take(&mut self.controls) {
            DestroyWindow(child);
        }
        for (_, child) in std::mem::take(&mut self.labels) {
            DestroyWindow(child);
        }
        self.reflow = None;
        self.scene = Rc::new(Scene::default());
        DISPLAY.with(|slot| slot.replace(None));
        self.canvas.release_artwork();
        // The view and controls are gone. Return unused heap pages at this
        // lifecycle boundary without evicting active worker or code pages.
        let info = HEAP_OPTIMIZE_RESOURCES_INFORMATION {
            Version: HEAP_OPTIMIZE_RESOURCES_CURRENT_VERSION,
            Flags: 0,
        };
        HeapSetInformation(
            GetProcessHeap(),
            HeapOptimizeResources,
            (&raw const info).cast(),
            size_of_val(&info),
        );
    }

    unsafe fn show(&mut self, launch: bool) {
        // A silent tray startup defers the intro until the first normal open.
        // Notification and menu shortcuts go straight to the requested task.
        if !launch {
            self.stop_intro();
        } else if self.first_open {
            self.start_intro();
        }
        self.first_open = false;
        ShowWindow(self.h, SW_RESTORE);
        SetForegroundWindow(self.h);
        self.render();
    }
    unsafe fn hide(&mut self) {
        self.stop_intro();
        if D::OFFLINE {
            self.exit();
            return;
        }
        KillTimer(self.h, 1);
        if self.tray.as_ref().is_some_and(|t| t.present) {
            ShowWindow(self.h, SW_HIDE);
            self.release_view();
        } else {
            ShowWindow(self.h, SW_MINIMIZE);
        }
    }
    unsafe fn request_close(&mut self) {
        if self.state.prefs.exit_on_close {
            self.exit();
        } else {
            self.hide();
        }
    }
    fn save_preferences(&mut self) {
        if !D::OFFLINE && self.state.prefs.save().is_err() {
            self.state.note =
                Some("Couldn’t save window settings. Changes apply until you exit.".into());
        }
    }
    unsafe fn exit(&mut self) {
        self.stop_intro();
        self.stop_motion();
        self.send(Action::Quit);
        self.tray.take();
        DestroyWindow(self.h);
    }
    unsafe fn open_logs(&mut self) -> Result<(), ()> {
        use std::os::windows::ffi::OsStrExt;
        let dir = self.driver.log_folder(&mut self.state.view)?;
        std::fs::create_dir_all(&dir).map_err(|_| ())?;
        let path: Vec<u16> = dir.as_os_str().encode_wide().chain([0]).collect();
        let result = ShellExecuteW(
            self.h,
            w!("open"),
            path.as_ptr(),
            null(),
            null(),
            SW_SHOWNORMAL,
        );
        (result as isize > 32).then_some(()).ok_or(())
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
    unsafe fn navigate(&mut self, page: Page) {
        let policy = &self.state.view.book.policy;
        let changed = match self.state.page {
            _ if page != Page::Order && self.state.order_dirty() =>
                Some(("Discard the new order?", "Your saved recovery order will stay the same.")),
            Page::Checks if self.hostnames().is_some_and(|fields| policy.hosts.as_deref().map_or_else(|| fields.iter().any(|s| !s.is_empty()), |pair| &fields != pair)) =>
                Some(("Discard these hostnames?", "These changes have not been saved. Your existing check settings will stay in place.")),
            _ => None,
        };
        if let Some((title, body)) = changed {
            self.state.dialog = Some(Dialog {
                title: title.into(),
                body: body.into(),
                label: "Discard changes".into(),
                danger: true,
                action: Click::Discard(page),
            });
        } else {
            self.state.go(page);
        }
    }
    unsafe fn click(&mut self, c: Click) {
        use Click::*;
        if !matches!(c, Sidebar | Fullscreen | Minimize | Credit | Show) {
            self.state.note = None;
        }
        match c {
            Sidebar => {
                self.remember_focus();
                self.state.collapsed = !self.state.collapsed;
            }
            Size(size) => {
                if self.state.prefs.size != size {
                    self.state.prefs.size = size;
                    self.save_preferences();
                    // A preference change cannot move or resize this window.
                    self.reflow_canvas(Rc::new(Canvas::new(
                        self.canvas.dpi,
                        self.canvas.pixels,
                        self.canvas.full,
                        self.canvas.contrast,
                        size,
                    )));
                }
                return;
            }
            ExitOnClose => {
                self.remember_focus();
                self.state.prefs.exit_on_close = !self.state.prefs.exit_on_close;
                self.save_preferences();
            }
            Expand(section) => {
                self.remember_focus();
                self.state.about = (self.state.about != Some(section)).then_some(section);
            }
            Fullscreen => {
                self.toggle_fullscreen();
                return;
            }
            Show => {
                self.show(true);
                return;
            }
            Credit => {
                if ShellExecuteW(
                    self.h,
                    w!("open"),
                    w!("https://junaidahamed.cv/"),
                    null(),
                    null(),
                    SW_SHOWNORMAL,
                ) as isize
                    > 32
                {
                    return;
                }
                self.state.note = Some("Couldn’t open junaidahamed.cv in your browser.".into());
            }
            OpenLogs => {
                if self.open_logs().is_err() {
                    self.state.note = Some("Couldn’t open the logs folder.".into());
                } else {
                    self.state.dialog = None;
                    self.render();
                    return;
                }
            }
            AskClear => {
                let now = if D::OFFLINE {
                    self.state.view.time
                } else {
                    win::now()
                };
                if let Some(stamp) = win::calendar::local(now.utc) {
                    self.state.dialog = Some(Dialog {
                        title: "Clear today’s history?".into(),
                        body: format!("This deletes all events for {} from History and the JSON logs. Earlier days, recovery limits and network permissions stay intact.", stamp.date).into(),
                        label: "Clear today’s history".into(),
                        danger: true,
                        action: self.state.edit(Change::ClearToday(stamp.date), None),
                    });
                } else {
                    self.state.note = Some("Couldn’t read the local date.".into());
                }
            }
            FindProfiles => {
                if self.state.page != Page::Add {
                    self.navigate(Page::Add);
                    self.render();
                }
                self.focus_search();
                return;
            }
            ClearSearch => {
                self.clear_search();
                return;
            }
            ProfileList => return,
            Navigate(page) => {
                if self.state.page != page {
                    self.navigate(page);
                }
            }
            Sample(i) => {
                if D::OFFLINE {
                    self.send(Action::Sample(i));
                    let collapsed = self.state.collapsed;
                    self.state = State::new(std::mem::take(&mut self.state.view), self.state.prefs);
                    self.state.collapsed = collapsed;
                    if i == 1 {
                        self.state.page = Page::Welcome;
                    }
                }
            }
            Discard(page) => {
                self.state.draft = self
                    .state
                    .view
                    .book
                    .policy
                    .rows
                    .iter()
                    .map(|r| r.id)
                    .collect();
                self.fields = None;
                self.state.go(page);
            }
            Go(page) => self.state.go(page),
            NetworkRow(id, _) => self.state.go(Page::Details(id)),
            Return if self.state.dialog.is_some() => self.state.dialog = None,
            Return if self.state.page == Page::Dash || self.state.page == Page::Welcome => {
                self.hide();
                return;
            }
            Return => self.navigate(self.state.back()),
            Hide => {
                self.request_close();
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
                if matches!(*a, Action::Edit(_, Change::ClearToday(_))) {
                    self.state.offset = 0;
                }
                if let Some(page) = go {
                    self.state.go(page);
                }
                self.send(*a);
            }
            AskArm => {
                if self.state.view.book.policy.rows.is_empty() {
                    self.navigate(Page::Add);
                } else {
                    self.navigate(Page::Arm);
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
                if let Some(v) = self.state.frozen.as_mut() {
                    v.tried.truncate(self.state.tried_before);
                }
                self.state.offset = 0;
            }
            Fail(id) => {
                if let Some(v) = self.state.frozen.as_mut() {
                    if let Some(row) = v.book.policy.row(id) {
                        v.tried.push(row.key.choice.clone());
                        self.state.offset = 0;
                    }
                }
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
                let Some(pair) = self.hostnames() else {
                    return;
                };
                if !crate::model::valid_hosts(&pair) {
                    self.state.note = Some(
                        "Enter two distinct public hostnames without https:// or paths.".into(),
                    );
                } else {
                    // Show even a long unbroken hostname in full. The edit
                    // action keeps the original validated ASCII value.
                    let detail = "I’m authorized to use both HTTPS echo services. Checks disclose my IP address and timing, and can use paid data. Changing the pair pauses recovery and clears old tests.";
                    let mut body =
                        String::with_capacity(pair[0].len() + pair[1].len() + detail.len() + 7);
                    for host in &pair {
                        for chunk in host.as_bytes().chunks(44) {
                            body.push_str(std::str::from_utf8(chunk).unwrap());
                            body.push('\n');
                        }
                    }
                    body.push('\n');
                    body.push_str(detail);
                    self.state.dialog = Some(Dialog {
                        title: "Allow internet checks?".into(),
                        body: body.into(),
                        label: "Use these hosts".into(),
                        danger: false,
                        action: self
                            .state
                            .edit(Change::Hosts(Some(pair.into())), Some(Page::Dash)),
                    });
                }
            }
        }
        self.render();
    }

    unsafe fn shell(&mut self, kind: usize, param: isize) {
        if kind == 1 {
            self.show(true);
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
            NIN_SELECT | 1025 | WM_LBUTTONUP => Some(Click::Show),
            NIN_BALLOONUSERCLICK => Some(Click::Navigate(Page::Dash)),
            WM_CONTEXTMENU | WM_RBUTTONUP => tray.menu(self.h, self.state.view.book.policy.armed),
            _ => None,
        };
        if let Some(action) = click {
            if !matches!(action, Click::Quit | Click::Apply(..) | Click::Show) {
                self.show(false);
                // Preserve a pending decision, including its unsaved text fields.
                if self.state.dialog.is_some() {
                    return;
                }
            }
            self.click(action);
        }
    }
    unsafe fn toggle_fullscreen(&mut self) {
        let mut rect = RECT::default();
        GetWindowRect(self.h, &mut rect);
        let old = self.restore.take();
        if old.is_none() {
            self.restore = Some(rect);
        }
        self.resize(old);
    }
    unsafe fn resize(&mut self, previous: Option<RECT>) {
        let mut current = RECT::default();
        GetWindowRect(self.h, &mut current);
        let rect = previous.unwrap_or(current);
        let (c, area) = if let Some(drag) = &self.sizing {
            // The work area and display settings were already read at pickup.
            let pixels = (rect.right - rect.left, rect.bottom - rect.top);
            (
                Rc::new(Canvas::new(
                    self.canvas.dpi,
                    pixels,
                    false,
                    self.canvas.contrast,
                    self.state.prefs.size,
                )),
                drag.work,
            )
        } else {
            canvas(
                self.h,
                self.restore.is_some(),
                self.state.prefs.size,
                Some(rect),
            )
        };
        let (w, h) = c.pixels;
        let x = rect.left.min(area.right - w).max(area.left);
        let y = rect.top.min(area.bottom - h).max(area.top);
        if (current.left, current.top, current.right, current.bottom) != (x, y, x + w, y + h) {
            SetWindowPos(
                self.h,
                null_mut(),
                x,
                y,
                w,
                h,
                SWP_NOZORDER | SWP_NOACTIVATE | SWP_NOREDRAW | SWP_NOCOPYBITS,
            );
        }
        self.reflow_canvas(c);
    }
    unsafe fn reflow_canvas(&mut self, c: Rc<Canvas>) {
        self.remember_focus();
        self.stop_motion();
        self.layout = None;
        c.reuse_from(&self.canvas);
        self.canvas = c;
        self.render();
    }
    unsafe fn process(&mut self, msg: &MSG) -> bool {
        let w = msg.wParam;
        let l = msg.lParam;
        // Eat the key or click that skips the introduction. It must never
        // activate a newly exposed network control on the next frame.
        if self.intro.is_some()
            && matches!(msg.message, WM_LBUTTONDOWN | WM_RBUTTONDOWN | WM_KEYDOWN)
        {
            self.stop_intro();
            if msg.message != WM_KEYDOWN || w as u16 != VK_F11 {
                self.render();
                return true;
            }
        }
        if (self.sizing.is_some() || msg.message == WM_LBUTTONDOWN) && self.size_input(msg) {
            return true;
        }
        if (self.pick.is_some() || self.state.page == Page::Order) && self.order_input(msg) {
            return true;
        }
        if self.state.page == Page::Add && self.state.dialog.is_none() && self.list_input(msg) {
            return true;
        }
        match msg.message {
            QUERY => self.query_changed(l as HWND),
            CANCEL_POINTER if w != 0 || GetCapture() != self.h => self.stop_scroll(),
            WM_TIMER if msg.hwnd == self.h && w == LIST_TIMER => self.animate_scroll(),
            UPDATE => {
                if let Some(v) = self.driver.read() {
                    // Initialize the tip even if the first snapshot matches
                    // setup. Tray skips unchanged updates to Explorer.
                    if let Some(tray) = &mut self.tray {
                        tray.update(&v);
                    }
                    // The label timer already handles the passage of time.
                    // A duplicate Windows notice needs no new layout.
                    self.state.view.time = v.time;
                    if self.state.view == v {
                        return true;
                    }
                    if v.book.policy.revision != self.state.revision {
                        self.cancel_pick();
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
            REDRAW => {
                let suggested = DPI_RECT.take();
                // The system reports a parked rectangle while minimized.
                // Read the real dimensions again after restoration.
                if IsIconic(self.h) == 0 {
                    self.resize(suggested);
                }
            }
            TRIM => {
                if IsIconic(self.h) != 0 {
                    self.release_view();
                }
            }
            WM_TIMER if msg.hwnd == self.h && w == MOTION_TIMER => self.advance(),
            WM_TIMER if msg.hwnd == self.h && w == USAGE_TIMER => self.update_usage(),
            WM_TIMER if msg.hwnd == self.h && w == HINT_TIMER => frame::clear_hint(self.h),
            RESTORED if self.layout.is_none() && self.intro.is_none() && IsIconic(self.h) == 0 => {
                self.resize(None)
            }
            WM_TIMER if msg.hwnd == self.h && w == INTRO_TIMER => {
                if self.intro.is_some() {
                    self.render();
                }
            }
            WM_SYSKEYDOWN if w as u16 == VK_RETURN && (l & (1 << 29)) != 0 => {
                if l & (1 << 30) == 0 {
                    self.toggle_fullscreen();
                }
            }
            SHELL => self.shell(w, l),
            CLOSE => self.request_close(),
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
            WM_TIMER if msg.hwnd == self.h && w == 1 => {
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
                if key == VK_F11
                    || (key == VK_ESCAPE && self.canvas.full && self.state.dialog.is_none())
                {
                    if l & (1 << 30) == 0 {
                        self.toggle_fullscreen();
                    }
                } else if control
                    && key == VK_F
                    && self.state.dialog.is_none()
                    && matches!(self.state.page, Page::Order | Page::Add)
                {
                    self.click(Click::FindProfiles);
                } else if control && key == VK_B && self.state.dialog.is_none() {
                    if l & (1 << 30) == 0 {
                        self.click(Click::Sidebar);
                    }
                } else if key == VK_ESCAPE {
                    if l & (1 << 30) == 0 {
                        self.click(Click::Return);
                    }
                } else if key == VK_TAB && !self.controls.is_empty() {
                    let n = self.controls.len();
                    let index = if shift {
                        i.map_or(n - 1, |x| (x + n - 1) % n)
                    } else {
                        i.map_or(0, |x| (x + 1) % n)
                    };
                    SetFocus(self.controls[index]);
                } else if let (VK_RETURN, Some(index)) = (key, i) {
                    if l & (1 << 30) != 0 {
                        return true;
                    }
                    let item = &self.scene.items[index];
                    if item.style == Style::Field {
                        self.click(Click::ConfigHosts);
                    } else {
                        self.click(item.click.clone());
                    }
                } else if control
                    && (key == VK_UP || key == VK_DOWN)
                    && self.state.page == Page::Order
                {
                    if let Some(row) = i.and_then(|i| self.scene.items[i].slot()) {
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
        let prefs = if offline {
            Preferences::default()
        } else {
            Preferences::load().unwrap_or_default()
        };
        let (c, area) = canvas(null_mut(), false, prefs.size, None);
        let (w, h) = c.pixels;
        let main = tray::small_head(LIM_LARGE);
        let small = tray::small_head(LIM_SMALL);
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
        let registered = RegisterClassExW(&cls) != 0;
        let release = || {
            if registered {
                UnregisterClassW(class, instance);
            }
            DestroyIcon(main);
            DestroyIcon(small);
            CloseHandle(mutex);
        };
        if !registered {
            release();
            return;
        }
        let title = if offline {
            w!("NetBruh — Offline Preview")
        } else {
            w!("NetBruh")
        };
        let window = CreateWindowExW(
            WS_EX_APPWINDOW,
            class,
            title,
            WS_POPUP | WS_SYSMENU | WS_MINIMIZEBOX,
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
            release();
            return;
        }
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
            release();
            return;
        }
        let initial = driver.begin(window as isize, startup);
        let mut app = App {
            h: window,
            canvas: c,
            restore: None,
            sizing: None,
            first_open: true,
            intro: None,
            motion: None,
            usage: usage::Monitor::default(),
            scroll: None,
            thumb: None,
            pick: None,
            layout: None,
            scene: Rc::new(Scene::default()),
            state: State::new(initial, prefs),
            controls: Vec::new(),
            labels: Vec::new(),
            driver,
            tray,
            editing: false,
            focus: None,
            reflow: None,
            fields: None,
        };
        if !hide {
            app.show(!startup);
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
        app.stop_motion();
        drop(app);
        release();
    }
}
