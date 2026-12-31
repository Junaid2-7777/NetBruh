use super::*;
use crate::{book::Event, engine::Status};

pub const INVOKE: u32 = WM_APP + 5;
pub const RESTORE: u32 = WM_APP + 6;

// A 16-pixel sibling of the portrait. Preserve three signal arcs, two
// narrow eyes and the red earring when the full haircut would blur.
unsafe fn mini(accent: u32, paused: bool) -> HICON {
    let mut color = [0u32; 256];
    let mut mask = [0xffu8; 32];
    for (y, row) in [
        ".....######.....",
        "..###YYYYYY###..",
        ".#YYYYYYYYYYYY#.",
        "#YYY########YYY#",
        "#Y##YYYYYYYY##Y#",
        ".##YY######YY##.",
        "..##..#YY#..##..",
        ".##############.",
        ".#YYYYYYYYYYYY#.",
        ".#Y####YY####Y#.",
        ".#YY##YYYY##YY#.",
        ".#YYYYYYYYYYYYR#",
        "..#YYYY####YY#..",
        "..##YYYYYYYY##..",
        "....##YYYY##....",
        "......####......",
    ]
    .iter()
    .enumerate()
    {
        for (x, mut ch) in row.bytes().enumerate() {
            if paused && (8..14).contains(&y) && (4..12).contains(&x) {
                ch = if matches!(x, 5 | 6 | 9 | 10) {
                    b'R'
                } else {
                    b'#'
                };
            }
            if ch == b'.' {
                continue;
            }
            mask[y * 2 + x / 8] &= !(128 >> (x % 8));
            color[y * 16 + x] = 0xff000000
                | match ch {
                    b'Y' => accent,
                    b'R' => paint::RED,
                    _ => paint::INK,
                };
        }
    }
    let mono = CreateBitmap(16, 16, 1, 1, mask.as_ptr().cast());
    let bitmap = CreateBitmap(16, 16, 1, 32, color.as_ptr().cast());
    let info = ICONINFO {
        fIcon: 1,
        hbmMask: mono,
        hbmColor: bitmap,
        ..Default::default()
    };
    let icon = CreateIconIndirect(&info);
    DeleteObject(bitmap);
    DeleteObject(mono);
    icon
}

pub struct Tray {
    data: NOTIFYICONDATAW,
    icons: [HICON; 3],
    pub present: bool,
    pub restarted: u32,
    last: Option<(u64, Event)>,
    first: bool,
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
        let icons = [
            mini(paint::YELLOW, false),
            mini(0xCECED0, true),
            mini(paint::RED, false),
        ];
        let mut tray = Self {
            data,
            icons,
            present: false,
            restarted: RegisterWindowMessageW(w!("TaskbarCreated")),
            last: None,
            first: true,
        };
        tray.add();
        tray
    }
    pub unsafe fn add(&mut self) {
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
        let icon = if matches!(
            v.status,
            Status::Unresolved | Status::Store | Status::Ambiguous | Status::Late | Status::Portal
        ) {
            2
        } else if !v.book.policy.armed {
            1
        } else {
            0
        };
        if !self.icons[icon].is_null() {
            self.data.hIcon = self.icons[icon];
        }
        put(&mut self.data.szTip, &format!("NetBruh · {status}"));
        let event = v.book.history.last().map(|e| (e.at, e.event));
        if !self.first && self.last != event {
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
        self.first = false;
        if !self.present || Shell_NotifyIconW(NIM_MODIFY, &self.data) == 0 {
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
            AppendMenuW(menu, MF_STRING, idx + 1, wide(label).as_ptr());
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
            1 => Some(Click::Go(Page::Dash)),
            2 if armed => Some(Click::Apply(Action::Edit(0, Change::Pause), None)),
            2 => Some(Click::AskArm),
            3 => Some(Click::Go(Page::Order)),
            4 => Some(Click::Go(Page::History)),
            5 => Some(Click::Quit),
            _ => None,
        }
    }
}
impl Drop for Tray {
    fn drop(&mut self) {
        unsafe {
            Shell_NotifyIconW(NIM_DELETE, &self.data);
            for icon in self.icons {
                if !icon.is_null() {
                    DestroyIcon(icon);
                }
            }
        }
    }
}
