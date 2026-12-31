//! Drag sizing for the borderless window. The main pump stays in charge
//! of rendering and input, including Escape and capture loss.
use super::*;

#[derive(Clone, Copy)]
pub(super) struct Edge {
    x: i32,
    y: i32,
}

impl Edge {
    pub(super) fn at(c: &Canvas, p: POINT) -> Option<Self> {
        let (w, h) = c.pixels;
        // The caption commands own their entire rectangle, including the
        // last screen pixel. The right edge starts below Close.
        if c.full || (p.y < c.px(paint::TITLE) && p.x >= w - 3 * c.px(paint::CAPTION_WIDTH)) {
            return None;
        }
        let axis = |pos: i32, length: i32, pad: i32| {
            if pos < pad {
                -1
            } else if pos >= length - pad {
                1
            } else {
                0
            }
        };
        let band = c.px(6).max(5);
        let corner = c.px(14);
        let x = axis(p.x, w, band);
        let y = axis(p.y, h, band);
        if x == 0 && y == 0 {
            return None;
        }
        Some(Self {
            x: axis(p.x, w, corner),
            y: axis(p.y, h, corner),
        })
    }

    pub(super) unsafe fn cursor(self) {
        let id = match (self.x, self.y) {
            (0, _) => IDC_SIZENS,
            (_, 0) => IDC_SIZEWE,
            (x, y) if x == y => IDC_SIZENWSE,
            _ => IDC_SIZENESW,
        };
        SetCursor(LoadCursorW(null_mut(), id));
    }
}

pub(super) struct Drag {
    edge: Edge,
    start: POINT,
    initial: RECT,
    pub(super) work: RECT,
    minimum: (i32, i32),
    last: Option<Instant>,
}

impl Drag {
    fn target(&self, pt: POINT) -> RECT {
        let mut r = self.initial;
        let (dx, dy) = (pt.x - self.start.x, pt.y - self.start.y);
        let (w, h) = self.minimum;
        match self.edge.x {
            -1 => r.left = (r.left + dx).max(self.work.left).min(r.right - w),
            1 => r.right = (r.right + dx).min(self.work.right).max(r.left + w),
            _ => (),
        }
        match self.edge.y {
            -1 => r.top = (r.top + dy).max(self.work.top).min(r.bottom - h),
            1 => r.bottom = (r.bottom + dy).min(self.work.bottom).max(r.top + h),
            _ => (),
        }
        r
    }
}

impl<D: Driver> App<D> {
    unsafe fn finish_resize(&mut self) {
        self.sizing = None;
        self.canvas.animating.set(false);
        self.canvas.discard_illustration();
        if GetCapture() == self.h {
            ReleaseCapture();
        }
    }

    pub(super) unsafe fn size_input(&mut self, msg: &MSG) -> bool {
        let Some(drag) = self.sizing.as_mut() else {
            if msg.message != WM_LBUTTONDOWN
                || msg.hwnd != self.h
                || self.pick.is_some()
                || self.thumb.is_some()
            {
                return false;
            }
            let Some(edge) = Edge::at(&self.canvas, pointer_position(msg, self.h)) else {
                return false;
            };
            let mut initial = RECT::default();
            if GetWindowRect(self.h, &mut initial) == 0 {
                return false;
            }
            SetCapture(self.h);
            if GetCapture() != self.h {
                return false;
            }
            self.stop_scroll();
            frame::clear_hint(self.h);
            edge.cursor();
            let work = work_area(self.h);
            let scale = self.canvas.dpi as f64 / 96.;
            self.sizing = Some(Drag {
                edge,
                start: msg.pt,
                initial,
                work,
                minimum: (
                    ((840. * scale).round() as i32).min(initial.right - initial.left),
                    ((566. * scale).round() as i32).min(initial.bottom - initial.top),
                ),
                last: None,
            });
            return true;
        };
        if GetCapture() != self.h || (msg.message == CANCEL_POINTER && msg.wParam != 0) {
            self.finish_resize();
            return false;
        }
        // Only spend time laying out intermediate frames while the pointer
        // moves. Always commit the exact final rectangle on mouse-up.
        let rect = match msg.message {
            WM_MOUSEMOVE => {
                if drag.last.is_some_and(|t| t.elapsed().as_millis() < 32) {
                    return true;
                }
                drag.last = Some(Instant::now());
                drag.target(msg.pt)
            }
            WM_LBUTTONUP => drag.target(msg.pt),
            WM_KEYDOWN if msg.wParam as u16 == VK_ESCAPE => drag.initial,
            WM_KEYDOWN | WM_LBUTTONDOWN | SCROLL | CLICK => return true,
            _ => return false,
        };
        if msg.message != WM_MOUSEMOVE {
            self.finish_resize();
        }
        if self.canvas.pixels != (rect.right - rect.left, rect.bottom - rect.top) {
            self.resize(Some(rect));
        }
        true
    }
}
