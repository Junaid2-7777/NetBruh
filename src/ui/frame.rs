//! One composited client area. Native buttons and labels still provide hit
//! testing, keyboard navigation and accessibility. Only text fields draw into
//! their own windows. There is no permanently resident window-sized bitmap.
use super::*;
use layout::Item;
use paint::{Color, Font};

const HINT_DELAY_MS: u32 = 260;
thread_local! {
    static HINT: Cell<Option<(HWND, RECT)>> = const { Cell::new(None) };
    static HINT_ZONE: Cell<bool> = const { Cell::new(false) };
    static HINT_PENDING: Cell<bool> = const { Cell::new(false) };
}

pub(super) fn showing_hint() -> bool {
    HINT.get().is_some()
}

pub(super) unsafe fn motion_enabled() -> bool {
    let mut enabled = 1i32;
    SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, (&raw mut enabled).cast(), 0);
    enabled != 0
}

pub(super) struct Surface {
    pub dc: HDC,
    bitmap: HBITMAP,
    old: HGDIOBJ,
}
impl Surface {
    pub(super) unsafe fn new(dc: HDC, width: i32, height: i32) -> Option<Self> {
        Self::with_bitmap(dc, CreateCompatibleBitmap(dc, width, height))
    }

    pub(super) unsafe fn with_bitmap(dc: HDC, bitmap: HBITMAP) -> Option<Self> {
        if bitmap.is_null() {
            return None;
        }
        let memory = CreateCompatibleDC(dc);
        if memory.is_null() {
            DeleteObject(bitmap);
            return None;
        }
        let old = SelectObject(memory, bitmap);
        if old.is_null() {
            DeleteObject(bitmap);
            DeleteDC(memory);
            return None;
        }
        SetBkMode(memory, TRANSPARENT as i32);
        Some(Self {
            dc: memory,
            bitmap,
            old,
        })
    }
}
impl Drop for Surface {
    fn drop(&mut self) {
        unsafe {
            SelectObject(self.dc, self.old);
            DeleteObject(self.bitmap);
            DeleteDC(self.dc);
        }
    }
}

// Shade the newly composed body in memory. Never sample stale window pixels.
unsafe fn shade(dc: HDC, canvas: &Canvas, rail: i32, opacity: u8) {
    if opacity == 0 {
        return;
    }
    let Some(ink) = Surface::new(dc, 1, 1) else {
        return;
    };
    SetPixelV(ink.dc, 0, 0, canvas.color(paint::BG));
    let x = canvas.px(rail);
    let y = canvas.px(paint::TITLE + 1);
    let (w, h) = canvas.pixels;
    GdiAlphaBlend(
        dc,
        x,
        y,
        w - x - 1,
        h - y - canvas.px(44),
        ink.dc,
        0,
        0,
        1,
        1,
        BLENDFUNCTION {
            BlendOp: AC_SRC_OVER as u8,
            BlendFlags: 0,
            SourceConstantAlpha: opacity,
            AlphaFormat: 0,
        },
    );
}

unsafe fn index(h: HWND) -> Option<usize> {
    if h.is_null() {
        return None;
    }
    (GetDlgCtrlID(h) as usize).checked_sub(FIRST)
}

unsafe fn repaint(h: HWND) {
    let Some(i) = index(h) else { return };
    let parent = GetParent(h);
    if parent.is_null() {
        return;
    }
    drawing(|c, scene| {
        if let Some(item) = scene.items.get(i) {
            InvalidateRect(parent, &c.rect(item.rect), 0);
        }
    });
}

pub(super) unsafe fn clear_hint(parent: HWND) {
    if let Some((_, rect)) = HINT.take() {
        if !parent.is_null() {
            KillTimer(parent, HINT_TIMER);
            InvalidateRect(parent, &rect, 0);
        }
    }
}

pub(super) unsafe fn entered(h: HWND, x: i32) {
    let old = HOVER.replace(h);
    let Some(i) = index(h) else { return };
    let mut eligible = false;
    drawing(|c, scene| {
        if let Some(item) = scene.items.get(i) {
            eligible = item.rect[2] <= 62
                || matches!(item.style, Style::Brand | Style::Byline)
                || (matches!(item.style, Style::Nav(_)) && x < c.px(46));
        }
    });
    let changed_zone = HINT_ZONE.replace(eligible) != eligible;
    if old == h && !changed_zone {
        return;
    }
    clear_hint(GetParent(h));
    HINT_PENDING.set(eligible);
    let mut track = TRACKMOUSEEVENT {
        cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
        dwFlags: TME_LEAVE | if eligible { TME_HOVER } else { 0 },
        hwndTrack: h,
        dwHoverTime: HINT_DELAY_MS,
    };
    TrackMouseEvent(&mut track);
    if old != h {
        repaint(old);
        repaint(h);
    }
}

pub(super) unsafe fn pressed(h: HWND) {
    // A click is not a hover. Wait for a fresh entry into the icon before
    // showing the name, even if Windows already queued WM_MOUSEHOVER.
    HINT_PENDING.set(false);
    changed(h);
}

pub(super) unsafe fn hovered(h: HWND) {
    let parent = GetParent(h);
    if HOVER.get() != h
        || !HINT_PENDING.take()
        || !GetCapture().is_null()
        || parent.is_null()
        || GetForegroundWindow() != parent
    {
        return;
    }
    let Some(i) = index(h) else { return };
    drawing(|c, scene| {
        if let Some(item) = scene.items.get(i) {
            let dc = GetDC(parent);
            if dc.is_null() {
                return;
            }
            let [x, y, w, hgt] = c.hint_bounds(dc, item);
            ReleaseDC(parent, dc);
            let r = c.rect([x, y, w + 2, hgt + 3]);
            if SetTimer(parent, HINT_TIMER, 3800, None) != 0 {
                HINT.set(Some((h, r)));
                InvalidateRect(parent, &r, 0);
            }
        }
    });
}

pub(super) unsafe fn left(h: HWND) {
    if HOVER.get() == h {
        HOVER.set(null_mut());
        clear_hint(GetParent(h));
        repaint(h);
    }
}

pub(super) unsafe fn changed(h: HWND) {
    clear_hint(GetParent(h));
    repaint(h);
}

impl Canvas {
    unsafe fn hint_bounds(&self, dc: HDC, item: &Item) -> paint::Bounds {
        let [x, y, w, h] = item.rect;
        let mut buf = [0; 257];
        let label = paint::terminated(&item.name, &mut buf);
        let old = SelectObject(dc, self.font(Font::Bold, 14));
        let mut measure = RECT::default();
        let n = (label.len() - 1) as i32;
        let flags = DT_NOPREFIX | DT_SINGLELINE;
        DrawTextW(dc, label.as_ptr(), n, &mut measure, flags | DT_CALCRECT);
        SelectObject(dc, old);
        let width = ((measure.right as f64 / self.scale).ceil() as i32 + 28).min(self.width - 12);
        let height = 34;
        let side = matches!(item.style, Style::Brand | Style::Nav(_));
        let left = if side {
            x + w + 14
        } else {
            x + (w - width) / 2
        }
        .clamp(5, self.width - width - 5);
        let top = if side {
            y + (h - height) / 2
        } else if y + h + height + 10 < self.height {
            y + h + 5
        } else {
            y - height - 5
        };
        [left, top, width, height]
    }

    unsafe fn tooltip(&self, dc: HDC, item: &Item) {
        let [left, top, width, height] = self.hint_bounds(dc, item);
        let mut buf = [0; 257];
        let label = paint::terminated(&item.name, &mut buf);
        let old = SelectObject(dc, self.font(Font::Bold, 14));
        let flags = DT_NOPREFIX | DT_SINGLELINE;
        let n = (label.len() - 1) as i32;
        let fill = |r, color: Color| self.fill(dc, r, color);
        fill([left + 2, top + 3, width, height], paint::INK);
        fill([left, top, width, height], paint::BORDER);
        fill([left + 1, top + 1, width - 2, height - 2], paint::PANEL);
        fill([left, top, 3, height], paint::YELLOW);
        SetTextColor(dc, self.color(paint::TEXT));
        DrawTextW(
            dc,
            label.as_ptr(),
            n,
            &mut self.rect([left + 3, top, width - 3, height]),
            flags | DT_CENTER | DT_VCENTER,
        );
        SelectObject(dc, old);
    }

    unsafe fn compose(&self, dc: HDC, s: &Scene, damage: Option<RECT>) {
        let hovered = index(HOVER.get());
        let focus = index(GetFocus()).filter(|_| KEYBOARD.get());
        let pressed = index(GetCapture());
        let hint = HINT.get().and_then(|(h, _)| index(h));
        let lift = self.lift.get();
        let control = |i: usize, item: &Item, floating: bool| {
            if item.style.is_edit() {
                return;
            }
            let mut r = if i >= s.body_start.1 {
                self.animated_rect(item.rect)
            } else {
                self.rect(item.rect)
            };
            if let (Some(lift), Some(slot)) = (lift, item.slot()) {
                if slot == lift.slot {
                    if !floating {
                        // The empty, inset slot is the landing position.
                        self.fill(dc, item.rect, paint::ACTIVE);
                        let [x, y, w, h] = item.rect;
                        self.fill(dc, [x, y, 3, h], paint::YELLOW);
                        self.fill(dc, [x + w - 3, y, 3, h], paint::YELLOW);
                        return;
                    }
                    let dx = lift.x - r.left;
                    let dy = lift.y - r.top;
                    OffsetRect(&mut r, dx, dy);
                    let mut shadow = r;
                    OffsetRect(&mut shadow, self.px(4), self.px(5));
                    SetDCBrushColor(dc, self.color(0x060607));
                    FillRect(dc, &shadow, GetStockObject(DC_BRUSH));
                } else if let Some(&dy) = lift.shifts.get(slot.wrapping_sub(lift.first)) {
                    OffsetRect(&mut r, 0, dy);
                }
            }
            if RectVisible(dc, &r) == 0 {
                return;
            }
            let saved = SaveDC(dc);
            IntersectClipRect(dc, r.left, r.top, r.right, r.bottom);
            OffsetViewportOrgEx(dc, r.left, r.top, null_mut());
            self.control(
                dc,
                item,
                &s.controls.art[s.content(i)],
                floating || hovered == Some(i),
                pressed == Some(i) && hovered == Some(i),
                focus == Some(i),
            );
            RestoreDC(dc, saved);
        };
        // Pointer and focus changes only damage the one affected control.
        if let Some(rect) =
            damage.filter(|_| lift.is_none() && hint.is_none() && self.entrance.get().is_none())
        {
            if let Some(Art::Meters(bounds)) =
                s.base.art.iter().find(|a| matches!(a, Art::Meters(_)))
            {
                if EqualRect(&rect, &self.rect(*bounds)) != 0 {
                    self.fill(dc, *bounds, paint::NAV);
                    self.meters(dc, *bounds);
                    return;
                }
            }
            if let Some((i, item)) = s.items.iter().enumerate().find(|(_, item)| {
                !item.style.is_edit() && EqualRect(&rect, &self.rect(item.rect)) != 0
            }) {
                control(i, item, false);
                return;
            }
        }
        self.base(dc, s);
        for (i, item) in s.items.iter().enumerate() {
            if item.style == Style::Search && index(GetFocus()) == Some(i) {
                SetDCBrushColor(dc, self.color(paint::YELLOW));
                FillRect(
                    dc,
                    &self.animated_rect(profiles::search_line(item.rect)),
                    GetStockObject(DC_BRUSH),
                );
            }
            control(i, item, false);
        }
        if let Some(pick) = lift {
            if let Some((i, item)) = s
                .items
                .iter()
                .enumerate()
                .find(|(_, item)| item.slot() == Some(pick.slot))
            {
                control(i, item, true);
            }
        }
        if let Some(entry) = self.entrance.get() {
            shade(dc, self, entry.rail, entry.opacity);
        }
        if let Some(item) = hint.and_then(|i| s.items.get(i)) {
            self.tooltip(dc, item);
        }
    }
}

pub(super) unsafe fn paint(dc: HDC, damage: RECT, c: &Canvas, s: &Scene) {
    let (w, height) = (damage.right - damage.left, damage.bottom - damage.top);
    if w <= 0 || height <= 0 {
        return;
    }
    // Search and hostnames use native IME, selection and caret rendering.
    for item in s.items.iter().filter(|item| item.style.is_edit()) {
        let r = c.animated_rect(item.rect);
        ExcludeClipRect(dc, r.left, r.top, r.right, r.bottom);
    }
    // Bound the temporary compatible bitmap even on large work areas.
    // Horizontal bands preserve the source of the intro's horizontal shifts.
    const MAX_PIXELS: i32 = 192 * 1024; // 768 KiB at 32 bits per pixel
    let rows = (MAX_PIXELS / w).max(1);
    let bands = (height + rows - 1) / rows;
    let rows = (height + bands - 1) / bands;
    let Some(buffer) = Surface::new(dc, w, rows) else {
        SetBkMode(dc, TRANSPARENT as i32);
        c.compose(dc, s, Some(damage));
        return;
    };
    // Keep one decoded illustration across the bands, never between
    // unrelated repaints. All coordinates stay relative to the full window.
    let temporary = bands > 1 && !c.animating.replace(true);
    let mut y = damage.top;
    while y < damage.bottom {
        let h = rows.min(damage.bottom - y);
        SetViewportOrgEx(buffer.dc, -damage.left, -y, null_mut());
        c.compose(buffer.dc, s, Some(damage));
        SetViewportOrgEx(buffer.dc, 0, 0, null_mut());
        BitBlt(dc, damage.left, y, w, h, buffer.dc, 0, 0, SRCCOPY);
        y += h;
    }
    if temporary {
        c.animating.set(false);
        c.discard_illustration();
    }
}
