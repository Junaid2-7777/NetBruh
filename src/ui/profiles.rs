//! Saved profiles on the Add page. The search is local and only matches
//! display names. Approval always uses the current Windows binding.
use super::*;
use crate::model::{display_chars, Profile};
use paint::{Font, DIM, LINE, PANEL, TEXT, YELLOW};
use std::{fmt::Write, sync::Arc};
use windows_sys::Win32::Globalization::{FindStringOrdinal, FIND_FROMSTART};

const GUTTER: i32 = 24;

#[derive(Clone, Copy, PartialEq, Eq)]
struct Viewport {
    height: i32,
    row: i32,
}
impl Default for Viewport {
    fn default() -> Self {
        Self {
            height: 208,
            row: 52,
        }
    }
}

// Preserve the native edit control for keyboard input, IME and accessibility.
// The stock cue text is almost invisible on dark backgrounds.
pub(super) unsafe extern "system" fn search_edit(
    h: HWND,
    msg: u32,
    w: usize,
    l: isize,
    _: usize,
    _: usize,
) -> isize {
    if matches!(msg, WM_SETFOCUS | WM_KILLFOCUS) {
        let parent = GetParent(h);
        drawing(|c, s| {
            if let Some(item) = s.items.iter().find(|i| i.style == Style::Search) {
                InvalidateRect(parent, &c.animated_rect(search_line(item.rect)), 0);
            }
        });
    }
    if msg == WM_PAINT && GetWindowTextLengthW(h) == 0 {
        let mut ps = PAINTSTRUCT::default();
        let dc = BeginPaint(h, &mut ps);
        drawing(|c, _| {
            let mut r = RECT::default();
            GetClientRect(h, &mut r);
            let opacity = c.entrance.get().map_or(0, |e| e.opacity);
            let color = |ink| paint::mix(c.color(ink), c.color(paint::BG), opacity);
            SetDCBrushColor(dc, color(paint::PANEL2));
            FillRect(dc, &r, GetStockObject(DC_BRUSH));
            let old = SelectObject(dc, c.font(Font::Normal, 16));
            SetBkMode(dc, TRANSPARENT as i32);
            SetTextColor(dc, color(DIM));
            r.left += c.px(3);
            DrawTextW(
                dc,
                w!("Search profiles"),
                -1,
                &mut r,
                DT_NOPREFIX | DT_SINGLELINE | DT_VCENTER,
            );
            SelectObject(dc, old);
        });
        EndPaint(h, &ps);
        if GetFocus() == h {
            // Native text painting normally places the caret. When an empty
            // edit displays its cue, put it back at the start of the line.
            let mut r = RECT::default();
            SendMessageW(h, EM_GETRECT, 0, (&raw mut r) as isize);
            SetCaretPos(r.left, r.top);
        }
        return 0;
    }
    DefSubclassProc(h, msg, w, l)
}

pub(super) fn search_line([x, y, w, _]: paint::Bounds) -> paint::Bounds {
    [x - 40, y + 32, w + 82, 2]
}

#[derive(Default)]
pub(super) struct Search {
    pub text: String,
    pub rows: Rc<Rows>,
    remainder: i32,
}

#[derive(Default, PartialEq, Eq)]
pub(super) struct Rows {
    profiles: Arc<[Profile]>,
    // One bit per original index keeps Windows order. Even the largest
    // allowed snapshot (4096 profiles) needs only 512 bytes of result data.
    first: u64,
    rest: Box<[u64]>,
    count: usize,
    top: Cell<i32>,
    viewport: Cell<Viewport>,
    filtered: bool,
    demo: bool,
}

// Profile names and the edit control are both bounded by 256 UTF-16 units.
// Keep display sanitization identical in search, the list and its spoken text.
fn display_name<'a>(s: &'a [u16], buf: &'a mut [u16; 256]) -> &'a [u16] {
    if s.iter().all(|u| (32..=126).contains(u)) {
        return s;
    }
    let mut used = 0;
    for c in display_chars(s) {
        if used + c.len_utf16() > buf.len() {
            break;
        }
        used += c.encode_utf16(&mut buf[used..]).len();
    }
    &buf[..used]
}

fn contains(name: &[u16], needle: &[u16], buf: &mut [u16; 256]) -> bool {
    if needle.is_empty() {
        return true;
    }
    if needle.len() > name.len() {
        return false;
    }
    let name = display_name(name, buf);
    // Both slices remain alive for the call, with explicit lengths in units.
    unsafe {
        FindStringOrdinal(
            FIND_FROMSTART,
            name.as_ptr(),
            name.len() as i32,
            needle.as_ptr(),
            needle.len() as i32,
            1,
        ) >= 0
    }
}

impl Search {
    pub fn refresh(&mut self, view: &View, reset: bool) {
        let f = &view.facts;
        let mut buf = [0; 256];
        let needle = super::paint::units(self.text.trim(), &mut buf);
        // An ordinary profile list fits directly in the result object.
        let mut first = 0;
        let mut rest = vec![0; f.profiles.len().saturating_sub(64).div_ceil(64)].into_boxed_slice();
        let mut count = 0;
        let mut display = [0; 256];
        for (i, p) in f.profiles.iter().enumerate() {
            if !contains(&p.name, needle, &mut display)
                || f.current.as_ref().is_some_and(|k| k.profile == p.name)
                || view
                    .book
                    .policy
                    .rows
                    .iter()
                    .any(|row| row.key.profile == p.name)
            {
                continue;
            }
            let bits = if i < 64 {
                &mut first
            } else {
                &mut rest[i / 64 - 1]
            };
            *bits |= 1u64 << (i % 64);
            count += 1;
        }
        let rows = Rows {
            profiles: Arc::clone(&f.profiles),
            first,
            rest,
            count,
            top: Cell::new(0),
            viewport: self.rows.viewport.clone(),
            filtered: !needle.is_empty(),
            demo: view.demo,
        };
        if !reset {
            rows.top.set(self.rows.top.get().min(rows.max_top()));
        }
        self.rows = Rc::new(rows);
    }
}

impl Rows {
    pub fn len(&self) -> usize {
        self.count
    }
    fn indices(&self, mut skip: usize) -> impl Iterator<Item = usize> + '_ {
        std::iter::once(&self.first)
            .chain(&self.rest)
            .enumerate()
            .flat_map(move |(block, &word)| {
                let count = word.count_ones() as usize;
                let mut bits = if skip >= count {
                    skip -= count;
                    0
                } else {
                    let mut bits = word;
                    for _ in 0..skip {
                        bits &= bits - 1;
                    }
                    skip = 0;
                    bits
                };
                std::iter::from_fn(move || {
                    if bits == 0 {
                        return None;
                    }
                    let index = bits.trailing_zeros() as usize;
                    bits &= bits - 1;
                    Some(block * 64 + index)
                })
            })
    }
    // The same viewport drives painting, accessible names, wheel distance
    // and pointer travel. Preserve the first visible result across reflow.
    pub(super) fn fit(&self, room: i32, size: UiSize) -> i32 {
        let desired = (52. * size.scale()).round() as i32;
        let count = (room / desired).max(4);
        let row = room / count;
        let height = row * count;
        let next = Viewport { height, row };
        let prev = self.viewport.replace(next);
        if prev != next {
            self.top
                .set((self.top.get() * row / prev.row).min(self.max_top()));
        }
        height
    }
    fn max_top(&self) -> i32 {
        let Viewport { height, row } = self.viewport.get();
        (self.len() as i32 * row - height).max(0)
    }
    fn thumb(&self) -> (i32, i32) {
        let height = self.viewport.get().height;
        let track = height - 12;
        let total = self.max_top() + height;
        let h = (track * height / total).max(24);
        let max = self.max_top().max(1);
        (6 + (self.top.get() * (track - h) + max / 2) / max, h)
    }
    fn visible(&self) -> impl Iterator<Item = (i32, &[u16], &'static str)> + '_ {
        let Viewport { height, row } = self.viewport.get();
        let first = self.top.get() / row;
        let clipped = self.top.get() % row;
        self.indices(first as usize)
            .take(((height + clipped + row - 1) / row) as usize)
            .enumerate()
            .map(move |(i, index)| {
                let profile = &self.profiles[index];
                let hint = if profile.scope & 1 != 0 {
                    "Managed profile"
                } else if self.demo && index >= 4 {
                    "Out of range"
                } else if self.demo {
                    "Choose in Sample Wi-Fi"
                } else {
                    "Join once in Windows"
                };
                (i as i32 * row - clipped, profile.name.as_ref(), hint)
            })
    }
    pub fn accessible(&self) -> String {
        let mut text = String::with_capacity(224);
        let _ = write!(
            text,
            "Other saved profiles, {} results. Scroll with the arrow keys.",
            self.len()
        );
        for (_, name, hint) in self.visible() {
            text.push(' ');
            text.extend(display_chars(name));
            text.push_str(", ");
            text.push_str(hint);
            text.push('.');
        }
        text
    }
}

impl Canvas {
    pub(super) unsafe fn profile_rows(&self, dc: HDC, width: i32, rows: &Rows) {
        let Viewport { height, row } = rows.viewport.get();
        let text = |value: &[u16], rect, font, size, color, align| {
            let previous = SelectObject(dc, self.font(font, size));
            SetTextColor(dc, self.color(color));
            DrawTextW(
                dc,
                value.as_ptr(),
                value.len() as i32,
                &mut self.rect(rect),
                DT_SINGLELINE | DT_VCENTER | DT_NOPREFIX | DT_END_ELLIPSIS | align,
            );
            SelectObject(dc, previous);
        };
        let mut buf = [0; 256];
        if rows.len() == 0 {
            let (title, hint) = if rows.filtered {
                (
                    "No matching profiles",
                    "Try another name or clear the search.",
                )
            } else {
                (
                    "No other saved profiles",
                    "Your current connection and approved networks are listed separately.",
                )
            };
            text(
                paint::units(title, &mut buf),
                [20, height / 2 - 40, width - 40, 34],
                Font::Bold,
                17,
                TEXT,
                DT_CENTER,
            );
            text(
                paint::units(hint, &mut buf),
                [20, height / 2 - 3, width - 40, 32],
                Font::Normal,
                15,
                DIM,
                DT_CENTER,
            );
            return;
        }
        // Convert just the rows in view, including any partially visible row.
        for (y, name, hint) in rows.visible() {
            text(
                display_name(name, &mut buf),
                [18, y, width - 254, row],
                Font::Bold,
                16,
                TEXT,
                DT_LEFT,
            );
            text(
                paint::units(hint, &mut buf),
                [width - 234, y, 196, row],
                Font::Normal,
                14,
                DIM,
                DT_RIGHT,
            );
            self.fill(dc, [18, y + row - 1, width - 56, 1], LINE);
        }
        if rows.max_top() > 0 {
            let (top, size) = rows.thumb();
            self.fill(dc, [width - 15, 6, 6, height - 12], PANEL);
            self.fill(dc, [width - 15, top, 6, size], YELLOW);
        }
    }
}

pub(super) struct Scroll {
    start: Instant,
    from: i32,
    to: i32,
    rows: Rc<Rows>,
}

impl<D: Driver> App<D> {
    fn by_style(&self, style: Style) -> Option<HWND> {
        let i = self
            .scene
            .items
            .iter()
            .position(|item| item.style == style)?;
        self.controls.get(i).copied().filter(|h| !h.is_null())
    }

    pub(super) unsafe fn focus_search(&self) {
        if let Some(edit) = self.by_style(Style::Search) {
            SetFocus(edit);
            SendMessageW(edit, EM_SETSEL, 0, -1);
        }
    }

    pub(super) unsafe fn query_changed(&mut self, h: HWND) {
        if self.by_style(Style::Search) != Some(h) {
            return;
        }
        let mut buf = [0u16; 257];
        let length = GetWindowTextW(h, buf.as_mut_ptr(), buf.len() as i32) as usize;
        let query = &buf[..length];
        if self
            .state
            .saved
            .text
            .encode_utf16()
            .eq(query.iter().copied())
        {
            return;
        }
        self.stop_scroll();
        self.state.saved.remainder = 0;
        let text = &mut self.state.saved.text;
        text.clear();
        text.extend(
            char::decode_utf16(query.iter().copied())
                .map(|c| c.unwrap_or(char::REPLACEMENT_CHARACTER)),
        );
        self.state.saved.refresh(&self.state.view, true);
        self.render();
    }

    pub(super) unsafe fn clear_search(&mut self) {
        if let Some(edit) = self.by_style(Style::Search) {
            SetWindowTextW(edit, w!(""));
            self.query_changed(edit);
            self.focus_search();
        }
    }

    pub(super) unsafe fn stop_scroll(&mut self) {
        if self.scroll.take().is_some() {
            KillTimer(self.h, LIST_TIMER);
        }
        if self.thumb.take().is_some() && GetCapture() == self.h {
            ReleaseCapture();
        }
    }

    unsafe fn scroll_position(&self, pos: i32) {
        let rows = &self.state.saved.rows;
        let pos = pos.clamp(0, rows.max_top());
        let old = rows.top.replace(pos);
        if old == pos {
            return;
        }
        if let Some((i, item)) = self
            .scene
            .items
            .iter()
            .enumerate()
            .find(|(_, item)| item.style == Style::Profiles)
        {
            let row = rows.viewport.get().row;
            if old / row != pos / row || (old % row == 0) != (pos % row == 0) {
                SetWindowTextW(
                    self.controls[i],
                    paint::terminated(&rows.accessible(), &mut [0; 257]).as_ptr(),
                );
            }
            InvalidateRect(self.h, &self.canvas.animated_rect(item.rect), 0);
        }
    }

    unsafe fn scroll_by(&mut self, delta: i32) {
        // Touchpads can send events faster than a frame. Do not restart a
        // running timer or let a previous target fight a direction reversal.
        if delta == 0 {
            return;
        }
        if self.scroll.is_some() {
            self.animate_scroll();
        }
        let rows = &self.state.saved.rows;
        let from = rows.top.get();
        let base = self
            .scroll
            .as_ref()
            .filter(|s| (s.to - from).signum() == delta.signum())
            .map_or(from, |s| s.to);
        let to = base.saturating_add(delta).clamp(0, rows.max_top());
        if to == base {
            if to == from {
                self.stop_scroll();
            }
            return;
        }
        if to == from
            || self.canvas.contrast
            || (self.scroll.is_none()
                && (!frame::motion_enabled() || SetTimer(self.h, LIST_TIMER, 15, None) == 0))
        {
            self.stop_scroll();
            self.scroll_position(to);
        } else {
            self.scroll = Some(Scroll {
                start: Instant::now(),
                from,
                to,
                rows: Rc::clone(rows),
            });
        }
    }

    pub(super) unsafe fn animate_scroll(&mut self) {
        let Some(anim) = &self.scroll else {
            return;
        };
        if !Rc::ptr_eq(&self.state.saved.rows, &anim.rows) {
            self.stop_scroll();
            return;
        }
        let t = (anim.start.elapsed().as_secs_f32() / 0.145).min(1.0);
        let pos = anim.to + ((anim.from - anim.to) as f32 * (1.0 - t).powi(3)).round() as i32;
        if pos == anim.to {
            self.stop_scroll();
        }
        self.scroll_position(pos);
    }

    pub(super) unsafe fn list_input(&mut self, msg: &MSG) -> bool {
        let Viewport { height, row } = self.state.saved.rows.viewport.get();
        let Some(list) = self.by_style(Style::Profiles) else {
            return false;
        };
        match msg.message {
            WM_LBUTTONDOWN if msg.hwnd == self.h => {
                let Some(field) = self.scene.items.iter().find(|i| i.style == Style::Search) else {
                    return false;
                };
                let [x, y, width, _] = field.rect;
                let r = self.canvas.animated_rect([x - 40, y - 10, width + 82, 44]);
                if PtInRect(&r, pointer_position(msg, self.h)) == 0 {
                    return false;
                }
                self.focus_search();
            }
            WM_MOUSEWHEEL => {
                if self.thumb.is_none() {
                    let delta = (msg.wParam >> 16) as i16 as i32;
                    let mut lines = 3u32;
                    SystemParametersInfoW(SPI_GETWHEELSCROLLLINES, 0, (&raw mut lines).cast(), 0);
                    let distance = height.min(lines.min((height / row) as u32) as i32 * row);
                    let raw = self.state.saved.remainder - delta * distance;
                    self.state.saved.remainder = raw % WHEEL_DELTA as i32;
                    self.scroll_by(raw / WHEEL_DELTA as i32);
                }
            }
            WM_KEYDOWN => {
                KEYBOARD.set(true);
                let key = msg.wParam as u16;
                let edit = self.by_style(Style::Search);
                let focused = GetFocus();
                let typing = Some(focused) == edit;
                let control = GetKeyState(VK_CONTROL as i32) < 0;
                match key {
                    VK_ESCAPE if self.thumb.is_some() => self.stop_scroll(),
                    VK_ESCAPE if !self.state.saved.text.is_empty() => self.clear_search(),
                    VK_RETURN if typing => {
                        KEYBOARD.set(true);
                        SetFocus(list);
                    }
                    VK_RETURN if focused == list => self.focus_search(),
                    VK_UP if typing || focused == list => self.scroll_by(-row),
                    VK_DOWN if typing || focused == list => self.scroll_by(row),
                    VK_PRIOR => self.scroll_by(-height),
                    VK_NEXT => self.scroll_by(height),
                    VK_HOME if !typing || control => self.scroll_by(i32::MIN),
                    VK_END if !typing || control => self.scroll_by(i32::MAX),
                    _ => return false,
                }
            }
            WM_LBUTTONDOWN if msg.hwnd == list => {
                KEYBOARD.set(false);
                SetFocus(list);
                self.stop_scroll();
                let mut r = RECT::default();
                GetClientRect(list, &mut r);
                let at = pointer_position(msg, list);
                let rows = &self.state.saved.rows;
                if at.x >= r.right - self.canvas.px(GUTTER) && rows.max_top() > 0 {
                    let (top, h) = rows.thumb();
                    let y = (at.y as f64 / self.canvas.scale).round() as i32;
                    if y < top {
                        self.scroll_by(-height);
                    } else if y >= top + h {
                        self.scroll_by(height);
                    } else {
                        self.thumb = Some(y - top);
                        SetCapture(self.h);
                    }
                }
            }
            WM_MOUSEMOVE | WM_LBUTTONUP if self.thumb.is_some() => {
                if GetCapture() != self.h {
                    self.stop_scroll();
                    return true;
                }
                let y = (pointer_position(msg, list).y as f64 / self.canvas.scale).round() as i32;
                let rows = &self.state.saved.rows;
                let distance = height - 12 - rows.thumb().1;
                if distance > 0 {
                    let travel = (y - self.thumb.unwrap() - 6).clamp(0, distance);
                    self.scroll_position((travel * rows.max_top() + distance / 2) / distance);
                }
                if msg.message == WM_LBUTTONUP {
                    self.stop_scroll();
                }
            }
            _ => return false,
        }
        true
    }
}
