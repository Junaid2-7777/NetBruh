//! Native text, color and mascot artwork. All layout coordinates are logical pixels.
//! A single illustration is reused during motion and released at rest.
use super::{
    frame::Surface,
    layout::{Item, Scene, Style},
    preferences::UiSize,
};
use crate::win::wide;
use std::{
    cell::{Cell, RefCell},
    ptr::null_mut,
};
use windows_sys::core::w;
use windows_sys::Win32::UI::WindowsAndMessaging::{DestroyIcon, DrawIconEx, DI_NORMAL, HICON};
use windows_sys::Win32::{Foundation::*, Graphics::Gdi::*};

pub const W: i32 = 1048;
pub const TITLE: i32 = 36;
pub const CAPTION_WIDTH: i32 = 46;
pub const H: i32 = 706;
pub const SIDEBAR: i32 = 216;
pub const RAIL: i32 = 72;
pub(super) const MAX_VERTICES: usize = 18;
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
pub(super) const DOTS: Color = 0xCEB318;
pub(super) const STREAK: Color = 0xFF3428;
pub const OFF: Color = 0x6D6D74;

// Works with both RGB and COLORREF because all three channels are weighted
// equally. Native edit controls follow the same fade as the parent renderer.
pub fn mix(a: Color, b: Color, amount: u8) -> Color {
    let t = amount as u32;
    let channel = |shift: u32| {
        let left = (a >> shift) & 255;
        let right = (b >> shift) & 255;
        ((left * (255 - t) + right * t + 127) / 255) << shift
    };
    channel(16) | channel(8) | channel(0)
}

pub fn rgb(hex: Color) -> u32 {
    (hex & 0xff00) | ((hex & 255) << 16) | (hex >> 16)
}
pub type Bounds = [i32; 4];

// Bounded labels, control text and search input share stack scratch space.
pub(super) fn units<'a>(s: &str, buf: &'a mut [u16]) -> &'a [u16] {
    let mut n = 0;
    for (slot, unit) in buf.iter_mut().zip(s.encode_utf16()) {
        *slot = unit;
        n += 1;
    }
    &buf[..n]
}

// Keep short Win32 control labels on the stack. Longer accessibility
// descriptions are passed in full, including multi-unit Unicode characters.
pub(super) fn terminated<'a>(s: &str, buf: &'a mut [u16; 257]) -> std::borrow::Cow<'a, [u16]> {
    if s.len() >= buf.len() {
        return std::borrow::Cow::Owned(wide(s));
    }
    let n = units(s, buf).len();
    buf[n] = 0;
    std::borrow::Cow::Borrowed(&buf[..=n])
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Font {
    Normal,
    Bold,
    Heavy,
    Mono,
    Code,
    Slant,
    Glyph,
    Chrome,
}
use Font::*;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Mark {
    Close,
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
    Search,
    External,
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
}
pub type Caption = std::borrow::Cow<'static, str>;

#[derive(Clone, PartialEq, Eq)]
pub enum Art {
    Box(Bounds, Color),
    Text(Bounds, Font, i32, Color, Caption, u32),
    // One accessible phrase for the next N fragments of a visual readout.
    Readout(Bounds, Caption, usize),
    Icon(i32, i32, i32, Mark, Color),
    Switch(i32, i32, bool),
    Hero(Bounds),
    Head(i32, i32),
    Hashes(Bounds, Color),
    Meters(Bounds),
    Profiles(i32, std::rc::Rc<super::profiles::Rows>),
    Intro(Cell<u32>),
}

// A window uses a small fixed repertoire of font/size pairs and two
// stroke colors. Cache only resources that have actually been selected.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Resource {
    Face(Font, i32),
    Pen(Color, i32),
}

pub struct Canvas {
    pub scale: f64,
    pub(super) dpi: u32,
    size: UiSize,
    stroke: i32,
    pub pixels: (i32, i32),
    pub width: i32,
    pub height: i32,
    pub full: bool,
    illustration: RefCell<Option<(i32, i32, Surface)>>,
    pub(super) animating: Cell<bool>,
    icons: Cell<Option<HANDLE>>,
    head: Cell<HICON>,
    pub contrast: bool,
    pub(super) usage: Cell<super::usage::Reading>,
    pub(super) lift: Cell<Option<super::drag::Lift>>,
    pub(super) entrance: Cell<Option<super::motion::Entrance>>,
    objects: RefCell<Vec<(Resource, HGDIOBJ)>>,
}
impl Drop for Canvas {
    fn drop(&mut self) {
        unsafe {
            self.release_artwork();
        }
    }
}

impl Canvas {
    pub(super) fn new(
        dpi: u32,
        pixels: (i32, i32),
        full: bool,
        contrast: bool,
        size: UiSize,
    ) -> Self {
        let scale = (dpi as f64 / 96.)
            .min(pixels.0 as f64 / W as f64)
            .min(pixels.1 as f64 / H as f64)
            .max(0.1);
        Self {
            scale,
            dpi,
            size,
            // Thin edges follow display DPI even when the content is tiny.
            stroke: dpi.div_ceil(96).max(1) as i32,
            pixels,
            width: ((pixels.0 as f64 / scale).round() as i32).max(W),
            height: ((pixels.1 as f64 / scale).round() as i32).max(H),
            full,
            illustration: RefCell::default(),
            animating: Cell::new(false),
            icons: Cell::new(None),
            head: Cell::new(null_mut()),
            contrast,
            usage: Cell::default(),
            lift: Cell::new(None),
            entrance: Cell::new(None),
            objects: RefCell::default(),
        }
    }
    pub fn px(&self, v: i32) -> i32 {
        (v as f64 * self.scale).round() as i32
    }
    // Text and glyphs scale inside the layout. Hit targets, wrapping bounds
    // and the window itself use the display scale, independent of UI size.
    fn ink(&self, v: i32) -> i32 {
        ((v as f64 * self.scale * self.size.scale()).round() as i32).max(8)
    }
    pub fn rect(&self, [x, y, w, h]: Bounds) -> RECT {
        // Derive each caption boundary from the last physical pixel. This
        // keeps all three native targets equal and gapless at fractional DPI.
        if y == 0 && w == CAPTION_WIDTH && h == TITLE && x >= self.width - 3 * w {
            let right = self.pixels.0 - ((self.width - x) / w - 1) * self.px(w);
            return RECT {
                left: right - self.px(w),
                top: 0,
                right,
                bottom: self.px(h),
            };
        }
        RECT {
            left: self.px(x),
            top: self.px(y),
            right: if x + w == self.width {
                self.pixels.0
            } else {
                self.px(x + w)
            },
            bottom: self.px(y + h),
        }
    }
    pub(super) fn animated_rect(&self, bounds: Bounds) -> RECT {
        let mut r = self.rect(bounds);
        if let Some(entry) = self.entrance.get() {
            let dy = self.px(entry.rise);
            r.top += dy;
            r.bottom += dy;
        }
        r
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
    pub(super) unsafe fn use_lucide(&self) -> bool {
        let handle = self.icons.get().unwrap_or_else(|| {
            let handle = super::icons::load();
            self.icons.set(Some(handle));
            handle
        });
        !handle.is_null()
    }

    fn cached(&self, key: Resource, create: impl FnOnce() -> HGDIOBJ) -> HGDIOBJ {
        if let Some(&(_, handle)) = self.objects.borrow().iter().find(|(k, _)| *k == key) {
            return handle;
        }
        let handle = create();
        if !handle.is_null() {
            self.objects.borrow_mut().push((key, handle));
        }
        handle
    }
    pub unsafe fn font(&self, f: Font, size: i32) -> HFONT {
        self.cached(Resource::Face(f, size), || {
            let (face, weight) = match f {
                Normal => (w!("Segoe UI"), 400),
                Bold => (w!("Segoe UI"), 600),
                Heavy => (w!("Segoe UI"), 800),
                Mono => (w!("Consolas"), 400),
                Code => (w!("Consolas"), 700),
                Slant => (w!("Arial Black"), 900),
                Glyph if self.use_lucide() => (w!("lucide"), 400),
                Chrome | Glyph => (w!("Segoe MDL2 Assets"), 400),
            };
            CreateFontW(
                -if f == Chrome {
                    self.px(size)
                } else {
                    self.ink(size)
                },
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
                if matches!(f, Glyph | Chrome) {
                    ANTIALIASED_QUALITY
                } else {
                    CLEARTYPE_QUALITY
                } as u32,
                0,
                face,
            )
        })
    }
    pub(super) unsafe fn fill(&self, dc: HDC, b: Bounds, c: Color) {
        SetDCBrushColor(dc, self.color(c));
        let mut r = self.rect(b);
        if b[2] == 1 {
            r.right = r.left + self.stroke;
        }
        if b[3] == 1 {
            r.bottom = r.top + self.stroke;
        }
        FillRect(dc, &r, GetStockObject(DC_BRUSH));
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
        // The largest intro mask has 18 vertices. All button corners, stripes
        // and mask vertices fit on the stack without per-frame allocations.
        let mut storage = [POINT::default(); MAX_VERTICES];
        let Some(points) = storage.get_mut(..p.len()) else {
            return;
        };
        for (point, &(x, y)) in points.iter_mut().zip(p) {
            *point = POINT {
                x: self.px(x),
                y: self.px(y),
            };
        }
        let col = self.color(color);
        if width > 0 {
            let pen = self.cached(Resource::Pen(col, width), || {
                CreatePen(PS_SOLID, self.px(width).max(1), col)
            });
            let old = SelectObject(dc, pen);
            Polyline(dc, points.as_ptr(), points.len() as i32);
            SelectObject(dc, old);
        } else {
            let old = SelectObject(dc, GetStockObject(NULL_PEN));
            let b = SelectObject(dc, GetStockObject(DC_BRUSH));
            SetDCBrushColor(dc, col);
            Polygon(dc, points.as_ptr(), points.len() as i32);
            SelectObject(dc, b);
            SelectObject(dc, old);
        }
    }
    // A horizontal drag often only moves a panel. Keep the existing GDI
    // handles and decoded masthead until its dimensions or scale change.
    pub(super) fn reuse_from(&self, old: &Self) {
        if self.scale == old.scale && self.size == old.size && self.contrast == old.contrast {
            self.objects.swap(&old.objects);
            self.icons.swap(&old.icons);
            self.head.swap(&old.head);
            self.illustration.swap(&old.illustration);
        }
    }

    pub(super) fn discard_illustration(&self) {
        self.illustration.take();
    }

    pub(super) unsafe fn release_artwork(&self) {
        // All child controls have been released or received their new fonts.
        self.discard_illustration();
        for (_, object) in self.objects.take() {
            DeleteObject(object);
        }
        let head = self.head.take();
        if !head.is_null() {
            DestroyIcon(head);
        }
        if let Some(font) = self.icons.take().filter(|h| !h.is_null()) {
            RemoveFontMemResourceEx(font);
        }
    }

    // A square contains just the launch portrait. A wide strip contains the
    // right edge of a header. Render independently of the current damage rect
    // so partially covered windows never give the transparent hair a black box.
    pub(super) unsafe fn illustrate(&self, dc: HDC, [x, y, w, h]: Bounds) {
        if RectVisible(dc, &self.rect([x, y, w, h])) == 0 {
            return;
        }
        let (width, height) = (self.px(w), self.px(h));
        // Text that touches only the leftmost dots of the masthead does
        // not need a new backing tile or a 480 px portrait decode.
        if w != h && !self.animating.get() {
            let [tx, ty, d] = self.face_area(w, h);
            let left = self.px(x + w) - width;
            let top = self.px(y);
            let head = RECT {
                left: left + tx,
                top: top + ty,
                right: left + tx + d,
                bottom: top + ty + d,
            };
            if RectVisible(dc, &head) == 0 {
                let save = SaveDC(dc);
                IntersectClipRect(dc, left, top, left + width, top + height);
                OffsetViewportOrgEx(dc, left, top, null_mut());
                self.print_header(dc, w, h);
                RestoreDC(dc, save);
                return;
            }
        }
        let mut cached = self.illustration.borrow_mut();
        if !matches!(&*cached, Some((a,b,_)) if (*a,*b) == (w,h)) {
            *cached = None;
            let Some(tile) = self.illustration_tile(dc, w, h) else {
                return;
            };
            *cached = Some((w, h, tile));
        }
        if let Some((_, _, tile)) = &*cached {
            BitBlt(
                dc,
                self.px(x + w) - width,
                self.px(y),
                width,
                height,
                tile.dc,
                0,
                0,
                SRCCOPY,
            );
        }
        if !self.animating.get() {
            *cached = None;
        }
    }

    unsafe fn hero(&self, dc: HDC, [x, y, w, h]: Bounds) {
        if RectVisible(dc, &self.rect([x, y, w, h])) == 0 {
            return;
        }
        self.fill(dc, [x, y, w, h], YELLOW);
        if self.contrast {
            return;
        }
        let strip = h + 194;
        self.illustrate(dc, [x + w - strip, y, strip, h]);
    }

    pub(super) unsafe fn print_header(&self, dc: HDC, r: i32, h: i32) {
        let bottom = h;
        let y = 0;
        // Printed dots and fragmented stripes follow the same lean as the shades.
        let d = h - 12;
        let head = r - d - 104;
        let mut clip = RECT::default();
        GetClipBox(dc, &mut clip);
        SetDCBrushColor(dc, self.color(DOTS));
        let dots = GetStockObject(DC_BRUSH);
        for j in (3..h).step_by(6) {
            if self.px(j + 2) <= clip.top || self.px(j) >= clip.bottom {
                continue;
            }
            for i in (0..d + 194 - j / 2).step_by(6) {
                let a = r - i;
                if self.px(a) >= clip.right {
                    continue;
                }
                let size = if i + j / 3 < 196 { 2 } else { 1 };
                if self.px(a + size) <= clip.left {
                    break;
                }
                FillRect(dc, &self.rect([a, j, size, size]), dots);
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
        self.fill(dc, [r - 52, y + 31, 72, 7], STREAK);
        self.fill(dc, [head - 46, y + 63, 58, 5], STREAK);
    }

    unsafe fn small_head(&self, dc: HDC, x: i32, y: i32) {
        let r = self.rect([x, y, 40, 40]);
        if RectVisible(dc, &r) == 0 {
            return;
        }
        // Prefer the native 48 px frame on intermediate scales. One icon
        // per visible canvas, released with the font and pen cache.
        let requested = self.ink(40);
        let size = if (49..=56).contains(&requested) {
            48
        } else {
            requested
        };
        let mut head = self.head.get();
        if head.is_null() {
            head = super::tray::small_head_at(size);
            self.head.set(head);
        }
        if head.is_null()
            || DrawIconEx(
                dc,
                r.left + (r.right - r.left - size) / 2,
                r.top + (r.bottom - r.top - size) / 2,
                head,
                size,
                size,
                0,
                null_mut(),
                DI_NORMAL,
            ) == 0
        {
            self.mark(dc, x, y, 40, Mark::Wifi, YELLOW);
        }
    }

    pub unsafe fn art(&self, dc: HDC, art: &[Art]) {
        for item in art {
            match item {
                Art::Readout(..) => (),
                Art::Box(r, c) => self.fill(dc, *r, *c),
                Art::Icon(x, y, d, m, c) => self.mark(dc, *x, *y, *d, *m, *c),
                Art::Text(r, font, size, c, s, flags) => {
                    let mut rect = self.rect(*r);
                    if RectVisible(dc, &rect) == 0 {
                        continue;
                    }
                    let old = SelectObject(dc, self.font(*font, *size));
                    SetTextColor(dc, self.color(*c));
                    let mut storage = [0u16; 256];
                    let long;
                    let w: &[u16] = if s.len() <= storage.len() {
                        units(s, &mut storage)
                    } else {
                        long = wide(s);
                        &long[..long.len() - 1]
                    };
                    DrawTextW(
                        dc,
                        w.as_ptr(),
                        w.len() as i32,
                        &mut rect,
                        *flags | DT_NOPREFIX | DT_END_ELLIPSIS,
                    );
                    SelectObject(dc, old);
                }
                Art::Switch(x, y, on) => {
                    let c = if *on { YELLOW } else { OFF };
                    let (w, h, pad) = match self.size {
                        UiSize::Large => (40, 21, 3),
                        UiSize::Normal => (36, 19, 3),
                        UiSize::Small => (28, 15, 2),
                    };
                    let (x, y) = (x + (40 - w) / 2, y + (21 - h) / 2);
                    self.fill(dc, [x, y, w, h], c);
                    let d = h - 2 * pad;
                    self.fill(
                        dc,
                        [x + pad + if *on { w - h } else { 0 }, y + pad, d, d],
                        INK,
                    );
                }
                Art::Hero(b) => self.hero(dc, *b),
                Art::Head(x, y) => self.small_head(dc, *x, *y),
                Art::Hashes([x, y, w, h], c) => {
                    if RectVisible(dc, &self.rect([x - 2, y - 2, w + 4, h + 4])) == 0 {
                        continue;
                    }
                    for i in (0..w - h).step_by(6) {
                        self.points(dc, &[(x + i, y + h), (x + i + h, *y)], *c, 2);
                    }
                }
                Art::Meters(rect) => {
                    if RectVisible(dc, &self.rect(*rect)) != 0 {
                        self.meters(dc, *rect);
                    }
                }
                Art::Profiles(width, rows) => self.profile_rows(dc, *width, rows),
                Art::Intro(ms) => self.intro(dc, ms.get()),
            }
        }
    }

    pub unsafe fn base(&self, dc: HDC, scene: &Scene) {
        // Cover any fraction of an extra logical pixel on high-DPI monitors.
        if !matches!(scene.base.art.as_slice(), [Art::Intro(_)]) {
            self.fill(dc, [0, 0, self.width + 2, self.height + 2], BG);
        }
        if let Some(entry) = self.entrance.get() {
            let (fixed, moving) = scene.base.art.split_at(scene.body_start.0);
            self.art(dc, fixed);
            let dy = self.px(entry.rise);
            OffsetViewportOrgEx(dc, 0, dy, null_mut());
            self.art(dc, moving);
            OffsetViewportOrgEx(dc, 0, -dy, null_mut());
        } else {
            self.art(dc, &scene.base.art);
        }
        if !self.full {
            self.frame(
                dc,
                RECT {
                    left: 0,
                    top: 0,
                    right: self.pixels.0,
                    bottom: self.pixels.1,
                },
                LINE,
            );
        }
    }
    unsafe fn frame(&self, dc: HDC, mut edge: RECT, color: Color) {
        SetDCBrushColor(dc, self.color(color));
        for _ in 0..self.stroke {
            FrameRect(dc, &edge, GetStockObject(DC_BRUSH));
            edge.left += 1;
            edge.top += 1;
            edge.right -= 1;
            edge.bottom -= 1;
        }
    }
    pub unsafe fn control(
        &self,
        dc: HDC,
        item: &Item,
        body: &[Art],
        hover: bool,
        pressed: bool,
        focus: bool,
    ) {
        let [_, _, w, h] = item.rect;
        use Style::*;
        let bg = match item.style {
            Profiles => NAV,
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
            Nav(false) | Brand | Byline => NAV,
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
            Outline => self.frame(dc, edge, if hover { DIM } else { BORDER }),
            Row => {
                SetDCBrushColor(dc, self.color(LINE));
                edge.top = edge.bottom - self.stroke;
                FillRect(dc, &edge, brush);
            }
            Primary => self.points(dc, &[(w - 8, h), (w, h - 8), (w, h)], BG, 0),
            _ => (),
        }
        self.art(dc, body);
        // Native children repaint independently on hover. Redraw the same
        // perimeter as the parent, keeping the outer pixels clickable.
        if !self.full && bounds.top == 0 {
            SetDCBrushColor(dc, self.color(LINE));
            FillRect(
                dc,
                &RECT {
                    bottom: self.stroke,
                    ..edge
                },
                brush,
            );
            if bounds.right == self.pixels.0 {
                FillRect(
                    dc,
                    &RECT {
                        left: edge.right - self.stroke,
                        ..edge
                    },
                    brush,
                );
            }
        }
        if item
            .slot()
            .is_some_and(|row| self.lift.get().is_some_and(|lift| lift.slot == row))
        {
            self.outline(dc, [0, 0, w, h], YELLOW);
            self.fill(dc, [0, 0, 4, h], YELLOW);
        }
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
