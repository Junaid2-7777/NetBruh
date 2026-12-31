//! GDI drawing primitives. Coordinates are device-independent, in a 756 x
//! 626 design. Fonts and the icon handles are shared until the next DPI change.
use super::layout::{BlockArt, Item, Style};
use crate::win::wide;
use std::{cell::RefCell, collections::HashMap, ptr::null_mut};
use windows_sys::Win32::{Foundation::*, Graphics::Gdi::*, UI::WindowsAndMessaging::*};

pub const W: i32 = 756;
pub const H: i32 = 626;
pub type Color = u32;
pub const BG: Color = 0x101012;
pub const PANEL: Color = 0x1A1A1D;
pub const PANEL2: Color = 0x242427;
pub const HOVER: Color = 0x303035;
pub const LINE: Color = 0x343438;
pub const DIM: Color = 0x9B9BA3;
pub const TEXT: Color = 0xF3F3F2;
pub const INK: Color = 0x101010;
pub const YELLOW: Color = 0xFFE019;
pub const RED: Color = 0xFF5047;
pub const OFF: Color = 0x6D6D74;

pub fn rgb(hex: Color) -> u32 {
    (hex & 0xff00) | ((hex & 255) << 16) | (hex >> 16)
}
pub type Bounds = [i32; 4];

#[derive(Clone, Copy, Hash, PartialEq, Eq)]
pub enum Font {
    Normal,
    Bold,
    Heavy,
    Mono,
    Code,
    Slant,
}
use Font::*;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Mark {
    Close,
    Min,
    Cross,
    Plus,
    Up,
    Down,
    Forward,
    Back,
    Edit,
    Play,
    Pause,
    Alert,
    Refresh,
    Bars(u32),
    Wifi,
    Grip,
    Copy,
    Bin,
    Bolt,
}
#[derive(Clone, PartialEq, Eq)]
pub enum Art {
    Box(Bounds, Color),
    Text(Bounds, Font, i32, Color, String, u32),
    Icon(i32, i32, i32, Mark, Color),
    Switch(i32, i32, bool),
    Hero(Bounds),
    Wordmark(i32, i32),
}

pub struct Canvas {
    pub scale: f64,
    pub mascot: HICON,
    pub contrast: bool,
    fonts: RefCell<HashMap<(Font, i32), HFONT>>,
}
impl Drop for Canvas {
    fn drop(&mut self) {
        unsafe {
            for &f in self.fonts.get_mut().values() {
                DeleteObject(f);
            }
            if !self.mascot.is_null() {
                DestroyIcon(self.mascot);
            }
        }
    }
}

impl Canvas {
    pub fn new(scale: f64, mascot: HICON, contrast: bool) -> Self {
        Self {
            scale,
            mascot,
            contrast,
            fonts: RefCell::default(),
        }
    }
    pub fn px(&self, v: i32) -> i32 {
        (v as f64 * self.scale).round() as i32
    }
    pub fn rect(&self, [x, y, w, h]: Bounds) -> RECT {
        RECT {
            left: self.px(x),
            top: self.px(y),
            right: self.px(x + w),
            bottom: self.px(y + h),
        }
    }
    pub fn color(&self, c: Color) -> u32 {
        if self.contrast {
            unsafe {
                return match c {
                    LINE | DIM | OFF | TEXT => GetSysColor(COLOR_WINDOWTEXT),
                    YELLOW | RED => GetSysColor(COLOR_HIGHLIGHT),
                    INK => GetSysColor(COLOR_HIGHLIGHTTEXT),
                    HOVER | PANEL2 | PANEL | BG => GetSysColor(COLOR_WINDOW),
                    _ => rgb(c),
                };
            }
        }
        rgb(c)
    }
    pub unsafe fn font(&self, f: Font, size: i32) -> HFONT {
        *self.fonts.borrow_mut().entry((f, size)).or_insert_with(|| {
            let (face, weight) = match f {
                Normal => ("Segoe UI", 400),
                Bold => ("Segoe UI", 600),
                Heavy => ("Segoe UI", 800),
                Mono => ("Consolas", 400),
                Code => ("Consolas", 700),
                Slant => ("Arial Black", 900),
            };
            CreateFontW(
                -self.px(size),
                0,
                0,
                0,
                weight,
                (f == Slant) as u32,
                0,
                0,
                DEFAULT_CHARSET as u32,
                0,
                0,
                CLEARTYPE_QUALITY as u32,
                0,
                wide(face).as_ptr(),
            )
        })
    }
    pub unsafe fn buffer<F: FnOnce(HDC)>(&self, dc: HDC, w: i32, h: i32, draw: F) {
        let back = CreateCompatibleDC(dc);
        let bmp = CreateCompatibleBitmap(dc, w, h);
        if back.is_null() || bmp.is_null() {
            if !back.is_null() {
                DeleteDC(back);
            }
            if !bmp.is_null() {
                DeleteObject(bmp);
            }
            draw(dc);
            return;
        }
        let old = SelectObject(back, bmp);
        SetBkMode(back, TRANSPARENT as i32);
        draw(back);
        BitBlt(dc, 0, 0, w, h, back, 0, 0, SRCCOPY);
        SelectObject(back, old);
        DeleteObject(bmp);
        DeleteDC(back);
    }
    unsafe fn fill(&self, dc: HDC, b: Bounds, c: Color) {
        SetDCBrushColor(dc, self.color(c));
        FillRect(dc, &self.rect(b), GetStockObject(DC_BRUSH));
    }
    unsafe fn outline(&self, dc: HDC, [x, y, w, h]: Bounds, c: Color) {
        for b in [
            [x, y, w, 1],
            [x, y + h - 1, w, 1],
            [x, y, 1, h],
            [x + w - 1, y, 1, h],
        ] {
            self.fill(dc, b, c);
        }
    }
    unsafe fn points(&self, dc: HDC, p: &[(i32, i32)], color: Color, width: i32) {
        let points: Vec<_> = p
            .iter()
            .map(|&(x, y)| POINT {
                x: self.px(x),
                y: self.px(y),
            })
            .collect();
        let col = self.color(color);
        if width > 0 {
            let pen = CreatePen(PS_SOLID, self.px(width).max(1), col);
            let old = SelectObject(dc, pen);
            Polyline(dc, points.as_ptr(), points.len() as i32);
            SelectObject(dc, old);
            DeleteObject(pen);
        } else {
            let old = SelectObject(dc, GetStockObject(NULL_PEN));
            let b = SelectObject(dc, GetStockObject(DC_BRUSH));
            SetDCBrushColor(dc, col);
            Polygon(dc, points.as_ptr(), points.len() as i32);
            SelectObject(dc, b);
            SelectObject(dc, old);
        }
    }
    unsafe fn circle(&self, dc: HDC, x: i32, y: i32, r: i32, c: Color) {
        let old = SelectObject(dc, GetStockObject(NULL_PEN));
        let b = SelectObject(dc, GetStockObject(DC_BRUSH));
        SetDCBrushColor(dc, self.color(c));
        Ellipse(
            dc,
            self.px(x - r),
            self.px(y - r),
            self.px(x + r),
            self.px(y + r),
        );
        SelectObject(dc, b);
        SelectObject(dc, old);
    }
    unsafe fn mark(&self, dc: HDC, x: i32, y: i32, d: i32, m: Mark, c: Color) {
        let s = |n: i32| (n * d + 10) / 20;
        let line = |pts: &[(i32, i32)], w: i32| {
            self.points(
                dc,
                &pts.iter()
                    .map(|&(i, j)| (x + s(i), y + s(j)))
                    .collect::<Vec<_>>(),
                c,
                w,
            )
        };
        let bar = |a, b, w, h| self.fill(dc, [x + s(a), y + s(b), s(w).max(1), s(h).max(1)], c);
        let dot = |a, b, r| self.circle(dc, x + s(a), y + s(b), s(r).max(1), c);
        use Mark::*;
        match m {
            Close | Cross => {
                line(&[(4, 4), (16, 16)], 2);
                line(&[(4, 16), (16, 4)], 2);
            }
            Min => bar(3, 9, 14, 2),
            Plus => {
                bar(3, 9, 14, 2);
                bar(9, 3, 2, 14);
            }
            Up => line(&[(4, 13), (10, 7), (16, 13)], 2),
            Down => line(&[(4, 7), (10, 13), (16, 7)], 2),
            Forward => line(&[(7, 4), (13, 10), (7, 16)], 2),
            Back => {
                line(&[(10, 3), (3, 10), (10, 17)], 2);
                bar(3, 9, 15, 2);
            }
            Pause => {
                bar(4, 3, 4, 14);
                bar(12, 3, 4, 14);
            }
            Play => line(&[(5, 2), (18, 10), (5, 18)], 0),
            Edit => {
                line(&[(3, 17), (4, 13), (14, 3), (17, 6), (7, 16), (3, 17)], 2);
                line(&[(12, 5), (15, 8)], 2);
            }
            Alert => {
                line(&[(10, 1), (19, 17), (1, 17), (10, 1)], 2);
                bar(9, 7, 2, 5);
                dot(10, 14, 1);
            }
            Bars(p) => {
                for i in 0..4 {
                    self.fill(
                        dc,
                        [x + s(i * 5), y + s(14 - i * 4), s(3), s(4 + i * 4)],
                        if p > i as u32 * 25 { c } else { 0x505054 },
                    );
                }
            }
            Wifi => {
                line(&[(1, 6), (5, 3), (10, 2), (15, 3), (19, 6)], 2);
                line(&[(4, 10), (7, 8), (10, 7), (13, 8), (16, 10)], 2);
                line(&[(7, 13), (10, 12), (13, 13)], 2);
                dot(10, 17, 2);
            }
            Grip => {
                for i in [7, 13] {
                    for j in [4, 10, 16] {
                        dot(i, j, 2);
                    }
                }
            }
            Refresh => {
                line(
                    &[
                        (17, 8),
                        (14, 4),
                        (9, 3),
                        (5, 5),
                        (3, 9),
                        (4, 14),
                        (8, 17),
                        (13, 17),
                        (17, 13),
                    ],
                    2,
                );
                line(&[(12, 8), (17, 8), (17, 3)], 2);
            }
            Copy => {
                line(&[(7, 6), (17, 6), (17, 18), (7, 18), (7, 6)], 2);
                line(&[(4, 14), (3, 14), (3, 2), (13, 2), (13, 3)], 2);
            }
            Bin => {
                bar(2, 4, 16, 2);
                bar(7, 1, 6, 2);
                line(&[(5, 7), (6, 18), (14, 18), (15, 7)], 2);
            }
            Bolt => line(
                &[
                    (10, 1),
                    (3, 12),
                    (9, 12),
                    (7, 20),
                    (18, 7),
                    (12, 7),
                    (16, 1),
                ],
                0,
            ),
        }
    }

    unsafe fn hero(&self, dc: HDC, [x, y, w, h]: Bounds) {
        self.fill(dc, [x, y, w, h], YELLOW);
        if self.contrast {
            return;
        }
        let r = x + w;
        let bottom = y + h;
        // A screen-printed field with a torn speed stripe behind the portrait.
        for j in (4..h - 2).step_by(6) {
            for i in (0..268).step_by(6) {
                let a = r - 292 + i + j / 7;
                if a < r - 4 && i > j / 3 && (i + j * 2) % 93 > 6 {
                    self.fill(dc, [a, y + j, if i > 120 { 2 } else { 1 }, 1], 0xC7AE14);
                }
            }
        }
        for (off, thick) in [(6, 31), (47, 8), (63, 3)] {
            self.points(
                dc,
                &[
                    (r - off, y),
                    (r - off - thick, y),
                    (r - off - thick - 90, bottom),
                    (r - off - 90, bottom),
                ],
                INK,
                0,
            );
        }
        for (a, b, len, hh) in [
            (76, 23, 76, 4),
            (302, 124, 102, 3),
            (326, 143, 74, 6),
            (57, 153, 57, 5),
            (252, 151, 76, 2),
        ] {
            self.fill(dc, [r - a, y + b, len, hh], INK);
        }
        for (a, b, len, hh) in [
            (81, 48, 81, 4),
            (201, 28, 80, 2),
            (68, 127, 54, 6),
            (126, 141, 110, 2),
        ] {
            self.fill(dc, [r - a, y + b, len, hh], YELLOW);
        }
        for (a, b) in [(291, 30), (296, 82), (28, 99), (48, 162)] {
            self.mark(dc, r - a, y + b, 12, Mark::Plus, INK);
        }
        self.fill(dc, [r - 45, y + 29, 45, 7], 0xF53328);
        self.fill(dc, [r - 308, y + 137, 85, 5], 0xF53328);
        let d = h - 8;
        if !self.mascot.is_null() {
            let clip = SaveDC(dc);
            IntersectClipRect(dc, self.px(x), self.px(y), self.px(r), self.px(bottom));
            DrawIconEx(
                dc,
                self.px(r - 276),
                self.px(y + 4),
                self.mascot,
                self.px(d),
                self.px(d),
                0,
                null_mut(),
                DI_NORMAL,
            );
            RestoreDC(dc, clip);
        }
    }
    pub unsafe fn art(&self, dc: HDC, art: &[Art]) {
        for item in art {
            match item {
                Art::Box(r, c) => self.fill(dc, *r, *c),
                Art::Icon(x, y, d, m, c) => self.mark(dc, *x, *y, *d, *m, *c),
                Art::Text(r, font, size, c, s, flags) => {
                    let old = SelectObject(dc, self.font(*font, *size));
                    SetTextColor(dc, self.color(*c));
                    let w = wide(s);
                    DrawTextW(
                        dc,
                        w.as_ptr(),
                        (w.len() - 1) as i32,
                        &mut self.rect(*r),
                        *flags | DT_NOPREFIX | DT_END_ELLIPSIS,
                    );
                    SelectObject(dc, old);
                }
                Art::Switch(x, y, on) => {
                    let c = if *on { YELLOW } else { OFF };
                    self.fill(dc, [*x, *y, 40, 21], c);
                    self.fill(dc, [x + if *on { 22 } else { 3 }, y + 3, 15, 15], INK);
                }
                Art::Hero(b) => self.hero(dc, *b),
                Art::Wordmark(x, y) => {
                    // The red slashes also appear in the small tray mark.
                    self.art(
                        dc,
                        &[Art::Text(
                            [*x, *y, 159, 40],
                            Slant,
                            25,
                            YELLOW,
                            "NETBRUH".into(),
                            DT_VCENTER | DT_SINGLELINE,
                        )],
                    );
                    for a in [154, 161] {
                        self.points(
                            dc,
                            &[
                                (x + a, y + 12),
                                (x + a + 4, y + 12),
                                (x + a - 1, y + 30),
                                (x + a - 5, y + 30),
                            ],
                            RED,
                            0,
                        );
                    }
                }
            }
        }
    }

    pub unsafe fn base(&self, dc: HDC, scene: &BlockArt) {
        self.fill(dc, [0, 0, W, H], BG);
        self.outline(dc, [0, 0, W, H], LINE);
        self.art(dc, &scene.art);
    }
    pub unsafe fn control(&self, dc: HDC, item: &Item, hover: bool, pressed: bool, focus: bool) {
        let [_, _, w, h] = item.rect;
        use Style::*;
        let bg = match item.style {
            Primary => {
                if pressed {
                    0xCFB50B
                } else if hover {
                    0xFFED72
                } else {
                    YELLOW
                }
            }
            Danger => {
                if hover {
                    0xFF7069
                } else {
                    RED
                }
            }
            Close if hover => RED,
            _ if pressed => LINE,
            _ if hover => HOVER,
            Accent | Tile => PANEL,
            Muted => PANEL2,
            _ => BG,
        };
        self.fill(dc, [0, 0, w, h], bg);
        match item.style {
            Accent => self.fill(dc, [0, 0, 3, h], YELLOW),
            Nav(true) => self.fill(dc, [5, h - 3, w - 10, 3], YELLOW),
            Outline => self.outline(dc, [0, 0, w, h], if hover { DIM } else { LINE }),
            Row => self.fill(dc, [0, h - 1, w, 1], LINE),
            Primary => self.points(dc, &[(w - 8, h), (w, h - 8), (w, h)], BG, 0),
            _ => (),
        }
        self.art(dc, &item.body.art);
        if focus {
            self.outline(
                dc,
                [2, 2, w - 4, h - 4],
                if matches!(item.style, Primary | Danger) {
                    INK
                } else {
                    YELLOW
                },
            );
        }
    }
}
