use super::*;
use crate::{book::Event, engine::Status};

pub const INVOKE: u32 = WM_APP + 5;
pub const RESTORE: u32 = WM_APP + 6;

// The Small NetBruh Head is the single multi-size icon in app.rc. Use it for
// both window metrics and the notification area, even when recovery is off.
pub(super) unsafe fn small_head(metric: i32) -> HICON {
    let module = GetModuleHandleW(null());
    // MAKEINTRESOURCEW(1) selects the icon group declared in assets/app.rc.
    let resource = std::ptr::without_provenance::<u16>(1);
    let mut head = null_mut();
    if LoadIconMetric(module, resource, metric, &mut head) >= 0 && !head.is_null() {
        return head;
    }
    let size = GetSystemMetrics(if metric == LIM_SMALL {
        SM_CXSMICON
    } else {
        SM_CXICON
    });
    LoadImageW(module, resource, IMAGE_ICON, size, size, LR_DEFAULTCOLOR)
}

pub struct Tray {
    data: NOTIFYICONDATAW,
    class_icon: HICON,
    pub present: bool,
    pub restarted: u32,
    last: Option<(u64, Event)>,
    tip: Option<&'static str>,
}

fn put(buf: &mut [u16], s: &str) {
    buf.fill(0);
    let n = buf.len() - 1;
    for (d, c) in buf.iter_mut().take(n).zip(s.encode_utf16()) {
        *d = c;
    }
}

impl Tray {
    pub unsafe fn new(h: HWND, icon: HICON) -> Self {
        let mut data = NOTIFYICONDATAW {
            cbSize: size_of::<NOTIFYICONDATAW>() as u32,
            hWnd: h,
            uID: 1,
            uFlags: NIF_ICON | NIF_MESSAGE | NIF_TIP | NIF_SHOWTIP,
            hIcon: icon,
            uCallbackMessage: INVOKE,
            ..Default::default()
        };
        put(&mut data.szTip, "NetBruh");
        let mut tray = Self {
            data,
            class_icon: icon,
            present: false,
            restarted: RegisterWindowMessageW(w!("TaskbarCreated")),
            last: None,
            tip: None,
        };
        if icon.is_null() {
            tray.add();
        } else {
            tray.register();
        }
        tray
    }
    pub unsafe fn add(&mut self) {
        // Explorer may have restarted at another DPI. Re-resolve its small
        // metric and always send the head, never a generated status overlay.
        let icon = small_head(LIM_SMALL);
        if !icon.is_null() {
            let old = std::mem::replace(&mut self.data.hIcon, icon);
            if old != self.class_icon && !old.is_null() {
                DestroyIcon(old);
            }
        }
        self.register();
    }
    unsafe fn register(&mut self) {
        if self.data.hIcon.is_null() {
            self.present = false;
            return;
        }
        self.present = Shell_NotifyIconW(NIM_ADD, &self.data) != 0;
        if self.present {
            self.data.Anonymous.uVersion = NOTIFYICON_VERSION_4;
            Shell_NotifyIconW(NIM_SETVERSION, &self.data);
        }
    }
    pub unsafe fn update(&mut self, v: &View) {
        let mut status = v.status.text();
        if !v.book.policy.armed && v.status != Status::Store && v.status != Status::Unresolved {
            status = "Recovery off";
        }
        let changed = self.tip != Some(status);
        if changed {
            let tip = &mut self.data.szTip;
            let n = paint::units("NetBruh · ", tip).len();
            put(&mut tip[n..], status);
        }
        let event = v.book.history.last().map(|e| (e.at, e.event));
        if self.tip.is_some() && self.last != event {
            if let Some((
                _,
                e @ (Event::Paid
                | Event::Expiry
                | Event::Attention
                | Event::Unresolved
                | Event::Denied
                | Event::Ambiguous),
            )) = event
            {
                self.data.uFlags |= NIF_INFO;
                put(&mut self.data.szInfoTitle, "NetBruh");
                put(&mut self.data.szInfo, e.text());
            }
        }
        self.last = event;
        self.tip = Some(status);
        if self.present && !changed && self.data.uFlags & NIF_INFO == 0 {
            return;
        }
        // Only the tooltip and an optional notification changed. Keep the
        // existing shell icon and callback until Explorer needs a new one.
        self.data.uFlags &= !(NIF_ICON | NIF_MESSAGE);
        let modified = self.present && Shell_NotifyIconW(NIM_MODIFY, &self.data) != 0;
        self.data.uFlags |= NIF_ICON | NIF_MESSAGE;
        if !modified {
            self.add();
        }
        self.data.uFlags &= !NIF_INFO;
    }
    pub unsafe fn menu(&self, h: HWND, armed: bool) -> Option<Click> {
        let menu = CreatePopupMenu();
        if menu.is_null() {
            return None;
        }
        for (idx, label) in [
            "Open NetBruh",
            if armed {
                "Pause recovery"
            } else {
                "Turn on recovery…"
            },
            "Recovery order",
            "History",
            "Exit NetBruh",
        ]
        .iter()
        .enumerate()
        {
            if idx == 4 {
                AppendMenuW(menu, MF_SEPARATOR, 0, null());
            }
            AppendMenuW(
                menu,
                MF_STRING,
                idx + 1,
                paint::terminated(label, &mut [0; 257]).as_ptr(),
            );
        }
        SetForegroundWindow(h);
        let mut at = POINT::default();
        GetCursorPos(&mut at);
        let pick = TrackPopupMenu(
            menu,
            TPM_RETURNCMD | TPM_RIGHTBUTTON | TPM_BOTTOMALIGN,
            at.x,
            at.y,
            0,
            h,
            null(),
        );
        DestroyMenu(menu);
        PostMessageW(h, WM_NULL, 0, 0);
        match pick {
            1 => Some(Click::Show),
            2 if armed => Some(layout::apply(Action::Edit(0, Change::Pause), None)),
            2 => Some(Click::AskArm),
            3 => Some(Click::Navigate(Page::Order)),
            4 => Some(Click::Navigate(Page::History)),
            5 => Some(Click::Quit),
            _ => None,
        }
    }
}
impl Drop for Tray {
    fn drop(&mut self) {
        unsafe {
            Shell_NotifyIconW(NIM_DELETE, &self.data);
            if self.data.hIcon != self.class_icon && !self.data.hIcon.is_null() {
                DestroyIcon(self.data.hIcon);
            }
        }
    }
}
