//! Pointer capture belongs to the parent while reordering. Child windows
//! may be re-bound as tiles exchange places without losing the gesture.
use super::*;

use layout::ORDER_PAGE as PAGE;

#[derive(Clone, Copy)]
pub(super) struct Lift {
    pub slot: usize,
    pub x: i32,
    pub y: i32,
    pub first: usize,
    // Physical offsets decay to zero as neighbours slide into their slots.
    pub shifts: [i32; PAGE],
}

#[derive(Clone, Copy)]
pub(super) struct Pick {
    from: usize,
    first: usize,
    origin: POINT,
    bounds: RECT,
    edge: i32,
    animate: bool,
}

impl<D: Driver> App<D> {
    pub(super) unsafe fn order_input(&mut self, msg: &MSG) -> bool {
        if self.pick.is_none() {
            if msg.message == WM_TIMER && msg.hwnd == self.h && msg.wParam == SLIDE_TIMER {
                self.slide_rows();
                return true;
            }
            if self.canvas.lift.get().is_some()
                && matches!(
                    msg.message,
                    WM_LBUTTONDOWN
                        | WM_KEYDOWN
                        | WM_SYSKEYDOWN
                        | WM_MOUSEWHEEL
                        | CLICK
                        | SHELL
                        | REDRAW
                        | SESSION
                        | CLOSE
                )
            {
                self.finish_landing();
                self.repaint_order();
            }
            if msg.message != WM_LBUTTONDOWN || self.state.dialog.is_some() {
                return false;
            }
            let Some(i) = self.controls.iter().position(|&h| h == msg.hwnd) else {
                return false;
            };
            let item = &self.scene.items[i];
            let Some(from) = item.slot() else {
                return false;
            };
            let origin = pointer_position(msg, self.h);
            let bounds = self.canvas.rect(item.rect);
            KEYBOARD.set(false);
            frame::pressed(msg.hwnd);
            if self.motion.is_some() {
                self.stop_motion();
                self.present(self.scene.clone(), None);
            }
            SetFocus(msg.hwnd);
            SetCapture(self.h);
            if GetCapture() != self.h {
                return false;
            }
            self.pick = Some(Pick {
                from,
                first: self.state.offset,
                origin,
                bounds,
                edge: 0,
                animate: !self.canvas.contrast && frame::motion_enabled(),
            });
            return true;
        }

        if GetCapture() != self.h || (msg.message == CANCEL_POINTER && msg.wParam != 0) {
            self.cancel_pick();
            self.render();
            return false;
        }

        match msg.message {
            WM_MOUSEMOVE | WM_LBUTTONUP => {
                let at = pointer_position(msg, self.h);
                self.move_pick(at, false);
                if msg.message == WM_LBUTTONUP {
                    self.drop_pick(at);
                }
            }
            WM_TIMER if msg.hwnd == self.h && msg.wParam == SLIDE_TIMER => self.slide_rows(),
            WM_TIMER if msg.hwnd == self.h && msg.wParam == EDGE_TIMER => {
                let mut at = POINT::default();
                if GetCursorPos(&mut at) != 0 {
                    ScreenToClient(self.h, &mut at);
                    self.move_pick(at, true);
                }
            }
            WM_KEYDOWN if msg.wParam as u16 == VK_ESCAPE => {
                self.cancel_pick();
                self.render();
            }
            WM_RBUTTONDOWN => {
                self.cancel_pick();
                self.render();
            }
            WM_MOUSEWHEEL | WM_KEYDOWN | WM_LBUTTONDOWN | SCROLL | CLICK => (),
            REDRAW | TRIM | SHELL | CLOSE | SESSION | WM_SYSKEYDOWN => {
                self.cancel_pick();
                self.render();
                return false;
            }
            _ => return false,
        }
        true
    }

    // Keep the original grab point on the tile. Restrict horizontal travel
    // to the gutter so that the row cannot cover the sidebar or arrow keys.
    unsafe fn move_pick(&mut self, at: POINT, edge_tick: bool) {
        let Some(mut pick) = self.pick else {
            return;
        };
        let dy = at.y - pick.origin.y;
        let dx = at.x - pick.origin.x;
        let c = &self.canvas;
        let old = c.lift.get();
        if old.is_none() && dx.abs().max(dy.abs()) < c.px(5).max(3) {
            return;
        }

        let mut rows = self
            .scene
            .items
            .iter()
            .filter_map(|item| item.slot().map(|i| (i, c.rect(item.rect))));
        let Some((first, head)) = rows.next() else {
            self.cancel_pick();
            return;
        };
        let (last, tail) = rows.next_back().unwrap_or((first, head));
        let total = self.state.draft.len();
        let upper = head.top - c.px(9);
        let lower = tail.bottom - (head.bottom - head.top) + c.px(9);
        let y = (pick.bounds.top + dy).clamp(upper, lower);
        let x = head.left + dx.clamp(-c.px(10), c.px(6));
        let mut to = self
            .scene
            .items
            .iter()
            .filter_map(|item| item.slot().map(|i| (i, (c.rect(item.rect).top - y).abs())))
            .min_by_key(|(_, distance)| *distance)
            .map_or(first, |(i, _)| i);

        let edge = if at.y <= head.top + c.px(8) && first > 0 {
            -1
        } else if at.y >= tail.bottom - c.px(8) && last + 1 < total {
            1
        } else {
            0
        };
        let advance = edge_tick && edge != 0 && pick.edge == edge;
        if edge != pick.edge {
            KillTimer(self.h, EDGE_TIMER);
            if edge != 0 {
                SetTimer(self.h, EDGE_TIMER, 440, None);
            }
            pick.edge = edge;
            self.pick = Some(pick);
        }
        let mut lift = old.unwrap_or(Lift {
            slot: pick.from,
            x,
            y,
            first,
            shifts: [0; PAGE],
        });
        if advance {
            // Crossing a page boundary advances by one row, keeping the
            // held tile under the pointer rather than jumping five places.
            lift.first = first.saturating_add_signed(edge as isize);
            self.state.offset = lift.first;
            to = if edge < 0 { first - 1 } else { last + 1 };
            lift.shifts = [0; PAGE];
        }
        if old.is_none() {
            HOVER.set(null_mut());
            self.state.dragging = Some(self.state.draft.clone());
            SetCursor(LoadCursorW(null_mut(), IDC_SIZEALL));
        }
        lift.x = x;
        lift.y = y;
        let moved = to != lift.slot;
        if moved {
            if pick.animate && !advance && SetTimer(self.h, SLIDE_TIMER, 15, None) != 0 {
                let stride = (tail.top - head.top) / (last - first).max(1) as i32;
                let before = lift.shifts;
                let src = lift.slot - first;
                let dest = to - first;
                if dest > src {
                    for i in src..dest {
                        lift.shifts[i] = stride + before[i + 1];
                    }
                } else {
                    for i in dest + 1..=src {
                        lift.shifts[i] = before[i - 1] - stride;
                    }
                }
                lift.shifts[dest] = 0;
            }
            if let Some(order) = &mut self.state.dragging {
                layout::move_row(order, lift.slot, to);
            }
            lift.slot = to;
        }
        self.canvas.lift.set(Some(lift));
        if moved || advance {
            self.render();
        } else {
            self.repaint_order();
        }
    }

    pub(super) unsafe fn finish_landing(&self) {
        KillTimer(self.h, SLIDE_TIMER);
        self.canvas.lift.set(None);
    }

    unsafe fn slide_rows(&self) {
        let Some(mut lift) = self.canvas.lift.get() else {
            KillTimer(self.h, SLIDE_TIMER);
            return;
        };
        for shift in &mut lift.shifts {
            *shift = *shift * 3 / 5;
        }
        if self.pick.is_none() {
            let Some(item) = self
                .scene
                .items
                .iter()
                .find(|i| i.slot() == Some(lift.slot))
            else {
                self.finish_landing();
                return;
            };
            let target = self.canvas.rect(item.rect);
            lift.x = target.left + (lift.x - target.left) * 3 / 5;
            lift.y = target.top + (lift.y - target.top) * 3 / 5;
            if lift.x == target.left && lift.y == target.top && lift.shifts == [0; PAGE] {
                self.finish_landing();
                self.repaint_order();
                return;
            }
        } else if lift.shifts == [0; PAGE] {
            KillTimer(self.h, SLIDE_TIMER);
        }
        self.canvas.lift.set(Some(lift));
        self.repaint_order();
    }

    unsafe fn repaint_order(&self) {
        let mut rows = self.scene.items.iter().filter(|i| i.slot().is_some());
        if let Some(first) = rows.next() {
            let mut r = self.canvas.rect(first.rect);
            r.bottom = self
                .canvas
                .rect(rows.next_back().unwrap_or(first).rect)
                .bottom;
            InflateRect(&mut r, self.canvas.px(16), self.canvas.px(18));
            RedrawWindow(
                self.h,
                &r,
                null_mut(),
                RDW_NOCHILDREN | RDW_INVALIDATE | RDW_UPDATENOW,
            );
        }
    }

    unsafe fn drop_pick(&mut self, at: POINT) {
        let Some(pick) = self.pick else {
            return;
        };
        let lift = self.canvas.lift.get();
        let within =
            at.x >= 0 && at.y >= 0 && at.x < self.canvas.pixels.0 && at.y < self.canvas.pixels.1;
        self.cancel_pick();
        if let Some(row) = lift {
            if within && row.slot != pick.from {
                // Preserve an edge-scrolled viewport at drop, even when its
                // first row isn't a multiple of the paging increment.
                self.state.offset = row.first;
                self.state.reorder(pick.from, row.slot);
                self.focus = Some(row.slot);
            }
            if within
                && pick.animate
                && row.first == self.state.offset
                && SetTimer(self.h, SLIDE_TIMER, 15, None) != 0
            {
                self.canvas.lift.set(Some(row));
            }
        } else if PtInRect(&pick.bounds, at) != 0 {
            if let Some(&id) = self.state.draft.get(pick.from) {
                self.focus = None;
                self.click(Click::Go(Page::Details(id)));
                return;
            }
        }
        self.render();
    }

    pub(super) unsafe fn cancel_pick(&mut self) {
        self.finish_landing();
        let Some(pick) = self.pick.take() else {
            return;
        };
        KillTimer(self.h, EDGE_TIMER);
        self.state.dragging = None;
        self.state.offset = pick.first;
        self.focus = Some(pick.from);
        if GetCapture() == self.h {
            ReleaseCapture();
        }
        SetCursor(LoadCursorW(null_mut(), IDC_ARROW));
    }
}
