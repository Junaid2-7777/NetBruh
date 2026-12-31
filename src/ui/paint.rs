//! Native vector marks and artwork. All layout coordinates are logical pixels.
//! Fonts and artwork are shared until a monitor or window mode change.
use super::layout::{BlockArt, Item, Style};
use crate::win::wide;
use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    ptr::null_mut,
};
use windows_sys::Win32::{Foundation::*, Graphics::Gdi::*, UI::WindowsAndMessaging::*};

pub const W: i32 = 1048;
pub const H: i32 = 706;
pub const SIDEBAR: i32 = 216;
pub const RAIL: i32 = 72;
pub type Color = u32;
pub const BG: Color = 0x0E0E11;
pub const NAV: Color = 0x151518;
pub const ACTIVE: Color = 0x2A2819;
pub const PANEL: Color = 0x1C1C21;
pub const PANEL2: Color = 0x28282E;
pub const HOVER: Color = 0x303036;
pub const LINE: Color = 0x39393F;
pub const BORDER: Color = 0x505058;
pub const DIM: Color = 0xABABB5;
pub const TEXT: Color = 0xF5F5F4;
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
    Overview,
    Queue,
    Pulse,
    History,
    Checks,
    Sliders,
    Gear,
    Info,
    Samples,
    Sidebar(bool),
    Fullscreen(bool),
}
#[derive(Clone, PartialEq, Eq)]
pub enum Art {
    Box(Bounds, Color),
    Text(Bounds, Font, i32, Color, String, u32),
    Icon(i32, i32, i32, Mark, Color),
    Switch(i32, i32, bool),
    Hero(Bounds),
    Wordmark(i32, i32, bool),
    Hashes(Bounds, Color),
    Intro(u32),
}

pub struct Canvas {
    pub scale: f64,
    pub pixels: (i32, i32),
    pub width: i32,
    pub height: i32,
    pub full: bool,
    mascot: Cell<HICON>,
    pub contrast: bool,
    fonts: RefCell<HashMap<(Font, i32), HFONT>>,
}
impl Drop for Canvas {
    fn drop(&mut self) {
        unsafe {
            for &f in self.fonts.get_mut().values() {
                DeleteObject(f);
            }
            self.release_artwork();
        }
    }
}

impl Canvas {
    pub fn new(scale: f64, pixels: (i32, i32), full: bool, contrast: bool) -> Self {
        Self {
            scale,
            pixels,
            width: ((pixels.0 as f64 / scale).round() as i32).max(W),
            height: ((pixels.1 as f64 / scale).round() as i32).max(H),
            full,
            mascot: Cell::new(null_mut()),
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
                    LINE | BORDER | DIM | OFF | TEXT => GetSysColor(COLOR_WINDOWTEXT),
                    YELLOW | RED => GetSysColor(COLOR_HIGHLIGHT),
                    INK => GetSysColor(COLOR_HIGHLIGHTTEXT),
                    HOVER | PANEL2 | PANEL | BG | NAV | ACTIVE => GetSysColor(COLOR_WINDOW),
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
    pub(super) unsafe fn fill(&self, dc: HDC, b: Bounds, c: Color) {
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
    pub(super) unsafe fn points(&self, dc: HDC, p: &[(i32, i32)], color: Color, width: i32) {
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
    pub(super) unsafe fn circle(&self, dc: HDC, x: i32, y: i32, r: i32, c: Color) {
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
    pub(super) unsafe fn mark(&self, dc: HDC, x: i32, y: i32, d: i32, m: Mark, c: Color) {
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
            Min => bar(3, 10, 14, 2),
            Fullscreen(restore) => {
                for (a, b) in [(1, 1), (-1, 1), (-1, -1), (1, -1)] {
                    let edge = if restore { 3 } else { 8 };
                    let tip = 11 - edge;
                    line(
                        &[
                            (10 + a * tip, 10 + b * edge),
                            (10 + a * edge, 10 + b * edge),
                            (10 + a * edge, 10 + b * tip),
                        ],
                        2,
                    );
                }
            }
            Sidebar(collapsed) => {
                line(&[(2, 3), (18, 3), (18, 17), (2, 17), (2, 3)], 2);
                bar(6, 4, 2, 12);
                if collapsed {
                    line(&[(11, 7), (14, 10), (11, 13)], 2);
                } else {
                    line(&[(14, 7), (11, 10), (14, 13)], 2);
                }
            }
            Overview => {
                for (a, b) in [(2, 2), (12, 2), (2, 12), (12, 12)] {
                    line(&[(a, b), (a + 6, b), (a + 6, b + 6), (a, b + 6), (a, b)], 2);
                }
            }
            Queue => {
                for j in [3, 9, 15] {
                    bar(1, j, 3, 3);
                    bar(7, j, 12, 2);
                }
            }
            Pulse => line(&[(0, 11), (4, 11), (8, 3), (12, 17), (15, 9), (20, 9)], 2),
            History => {
                line(&[(2, 3), (2, 8), (7, 8)], 2);
                line(
                    &[
                        (2, 8),
                        (4, 4),
                        (8, 2),
                        (12, 2),
                        (16, 4),
                        (18, 8),
                        (18, 12),
                        (16, 16),
                        (12, 18),
                        (8, 18),
                        (4, 16),
                        (2, 13),
                    ],
                    2,
                );
                line(&[(10, 6), (10, 11), (14, 13)], 2);
            }
            Checks => {
                line(
                    &[
                        (10, 1),
                        (18, 4),
                        (18, 10),
                        (16, 15),
                        (10, 19),
                        (4, 15),
                        (2, 10),
                        (2, 4),
                        (10, 1),
                    ],
                    2,
                );
                line(&[(6, 9), (9, 12), (14, 7)], 2);
            }
            Sliders => {
                for (i, j) in [(6, 4), (14, 10), (8, 16)] {
                    bar(1, j - 1, 18, 2);
                    bar(i - 2, j - 3, 4, 6);
                }
            }
            Gear => {
                line(
                    &[
                        (7, 1),
                        (13, 1),
                        (13, 4),
                        (16, 6),
                        (18, 6),
                        (19, 10),
                        (17, 12),
                        (17, 15),
                        (13, 18),
                        (10, 17),
                        (7, 18),
                        (3, 15),
                        (3, 12),
                        (1, 10),
                        (2, 6),
                        (4, 6),
                        (7, 4),
                        (7, 1),
                    ],
                    2,
                );
                line(
                    &[
                        (7, 9),
                        (9, 7),
                        (11, 7),
                        (13, 9),
                        (13, 11),
                        (11, 13),
                        (9, 13),
                        (7, 11),
                        (7, 9),
                    ],
                    2,
                );
            }
            Info => {
                line(
                    &[
                        (7, 2),
                        (13, 2),
                        (18, 7),
                        (18, 13),
                        (13, 18),
                        (7, 18),
                        (2, 13),
                        (2, 7),
                        (7, 2),
                    ],
                    2,
                );
                dot(10, 6, 1);
                bar(9, 9, 2, 6);
            }
            Samples => {
                line(&[(1, 6), (10, 1), (19, 6), (10, 11), (1, 6)], 2);
                line(&[(1, 10), (10, 15), (19, 10)], 2);
                line(&[(1, 14), (10, 19), (19, 14)], 2);
            }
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

    // No decoded artwork for a hidden startup. Drop the cached handle along
    // with the backing bitmap when a window is minimized or sent to the tray.
    pub(super) unsafe fn mascot(&self) -> HICON {
        if self.mascot.get().is_null() {
            self.mascot.set(super::portrait());
        }
        self.mascot.get()
    }
    pub(super) unsafe fn release_artwork(&self) {
        let icon = self.mascot.replace(null_mut());
        if !icon.is_null() {
            DestroyIcon(icon);
        }
    }
    pub(super) unsafe fn portrait(&self, dc: HDC, x: i32, y: i32, d: i32) {
        let icon = self.mascot();
        if icon.is_null() {
            return;
        }
        let (x, y, d) = (self.px(x), self.px(y), self.px(d));
        // DrawIconEx alone uses nearest-neighbor scaling. Composite at the
        // resource's native resolution, then filter down to the monitor size.
        const SOURCE: i32 = 480;
        let memory = CreateCompatibleDC(dc);
        let bmp = CreateCompatibleBitmap(dc, SOURCE, SOURCE);
        let mut drawn = false;
        if !memory.is_null() && !bmp.is_null() {
            let old = SelectObject(memory, bmp);
            SetStretchBltMode(memory, COLORONCOLOR);
            if StretchBlt(memory, 0, 0, SOURCE, SOURCE, dc, x, y, d, d, SRCCOPY) != 0 {
                DrawIconEx(memory, 0, 0, icon, SOURCE, SOURCE, 0, null_mut(), DI_NORMAL);
                let saved = SaveDC(dc);
                SetStretchBltMode(dc, HALFTONE);
                SetBrushOrgEx(dc, 0, 0, null_mut());
                drawn = StretchBlt(dc, x, y, d, d, memory, 0, 0, SOURCE, SOURCE, SRCCOPY) != 0;
                RestoreDC(dc, saved);
            }
            SelectObject(memory, old);
        }
        if !memory.is_null() {
            DeleteDC(memory);
        }
        if !bmp.is_null() {
            DeleteObject(bmp);
        }
        if !drawn {
            DrawIconEx(dc, x, y, icon, d, d, 0, null_mut(), DI_NORMAL);
        }
    }

    unsafe fn hero(&self, dc: HDC, [x, y, w, h]: Bounds) {
        self.fill(dc, [x, y, w, h], YELLOW);
        if self.contrast {
            return;
        }
        let r = x + w;
        let bottom = y + h;
        let clip = SaveDC(dc);
        IntersectClipRect(dc, self.px(x), self.px(y), self.px(r), self.px(bottom));
        // Printed dots and fragmented stripes follow the same lean as the shades.
        let d = h - 12;
        let head = r - d - 104;
        for j in (3..h).step_by(6) {
            for i in (0..d + 205).step_by(6) {
                let a = r - i;
                if i + j / 2 < d + 194 {
                    let size = if i + j / 3 < 196 { 2 } else { 1 };
                    self.fill(dc, [a, y + j, size, size], 0xCEB318);
                }
            }
        }
        for (offset, thickness) in [(-52, 57), (7, 10), (24, 4)] {
            self.points(
                dc,
                &[
                    (r - offset, y),
                    (r - offset - thickness, y),
                    (r - offset - thickness - h / 2, bottom),
                    (r - offset - h / 2, bottom),
                ],
                INK,
                0,
            );
        }
        for (a, b, len, hh) in [
            (r - 67, 27, 90, 6),
            (head - 59, 58, 79, 3),
            (head - 77, 69, 63, 6),
            (r - 57, h - 37, 66, 4),
            (r - 138, h - 14, 122, 3),
        ] {
            self.fill(dc, [a, y + b, len, hh], INK);
        }
        for (a, b, len, hh) in [
            (r - 85, 46, 116, 3),
            (r - 128, h - 75, 134, 6),
            (r - 106, h - 57, 92, 2),
        ] {
            self.fill(dc, [a, y + b, len, hh], YELLOW);
        }
        for (a, b) in [(head - 13, 28), (head - 41, h - 56), (r - 32, h - 54)] {
            self.mark(dc, a, y + b, 12, Mark::Plus, INK);
        }
        self.fill(dc, [r - 52, y + 31, 72, 7], 0xFF3428);
        self.fill(dc, [head - 46, y + 63, 58, 5], 0xFF3428);
        self.portrait(dc, head, y + 6, d);
        RestoreDC(dc, clip);
    }

    pub(super) unsafe fn wordmark(&self, dc: HDC, x: i32, y: i32, compact: bool) {
        let (name, width, size) = if compact {
            ("N", 26, 26)
        } else {
            ("NETBRUH", 147, 25)
        };
        self.art(
            dc,
            &[Art::Text(
                [x, y, width + 5, 40],
                Slant,
                size,
                YELLOW,
                name.into(),
                DT_VCENTER | DT_SINGLELINE,
            )],
        );
        for a in [width + 5, width + 13] {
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
                Art::Wordmark(x, y, compact) => self.wordmark(dc, *x, *y, *compact),
                Art::Hashes([x, y, w, h], c) => {
                    for i in (0..w - h).step_by(6) {
                        self.points(dc, &[(x + i, y + h), (x + i + h, *y)], *c, 2);
                    }
                }
                Art::Intro(ms) => self.intro(dc, *ms),
            }
        }
    }

    pub unsafe fn base(&self, dc: HDC, scene: &BlockArt) {
        // Cover any fraction of an extra logical pixel on high-DPI monitors.
        self.fill(dc, [0, 0, self.width + 2, self.height + 2], BG);
        self.art(dc, &scene.art);
        if !self.full {
            self.outline(dc, [0, 0, self.width, self.height], LINE);
        }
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
            Nav(true) => ACTIVE,
            Nav(false) | Brand => NAV,
            Outline => NAV,
            Accent | Tile => PANEL,
            Muted => PANEL2,
            _ => BG,
        };
        // Align the outside edge to the *physical* native button. Rounding
        // the width on its own can leave a 1 px sliver at fractional scale.
        let bounds = self.rect(item.rect);
        let mut edge = RECT {
            left: 0,
            top: 0,
            right: bounds.right - bounds.left,
            bottom: bounds.bottom - bounds.top,
        };
        let brush = GetStockObject(DC_BRUSH);
        SetDCBrushColor(dc, self.color(bg));
        FillRect(dc, &edge, brush);
        match item.style {
            Accent => self.fill(dc, [0, 0, 3, h + 2], YELLOW),
            Nav(true) => {
                self.fill(dc, [0, 0, 3, h + 2], YELLOW);
                self.points(dc, &[(w - 9, 0), (w, 0), (w, 9)], NAV, 0);
            }
            Outline => {
                SetDCBrushColor(dc, self.color(if hover { DIM } else { BORDER }));
                // Keep thin edges visible at fractional DPI.
                for _ in 0..self.scale.ceil() as i32 {
                    FrameRect(dc, &edge, brush);
                    edge.left += 1;
                    edge.top += 1;
                    edge.right -= 1;
                    edge.bottom -= 1;
                }
            }
            Row => {
                SetDCBrushColor(dc, self.color(LINE));
                edge.top = edge.bottom - self.scale.ceil() as i32;
                FillRect(dc, &edge, brush);
            }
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
