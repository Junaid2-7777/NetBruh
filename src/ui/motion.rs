//! Short, interruptible motion on the existing message pump. There is one
//! layout at each instant, so text never crossfades on top of another label.
use super::*;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct Entrance {
    pub rail: i32,
    pub rise: i32,
    pub opacity: u8,
}

pub(super) struct Motion {
    start: Instant,
    from: i32,
    pub rail: i32,
}

impl<D: Driver> App<D> {
    pub(super) unsafe fn animate(&mut self, from: i32) {
        if self.canvas.contrast
            || !frame::motion_enabled()
            || SetTimer(self.h, MOTION_TIMER, 15, None) == 0
        {
            self.present(self.scene.clone(), None);
            return;
        }
        self.canvas.entrance.set(None);
        self.motion = Some(Motion {
            start: Instant::now(),
            from,
            rail: from,
        });
        self.advance();
    }

    pub(super) unsafe fn stop_motion(&mut self) {
        if self.motion.take().is_some() {
            KillTimer(self.h, MOTION_TIMER);
        }
    }

    pub(super) unsafe fn advance(&mut self) {
        let Some(motion) = &mut self.motion else {
            return;
        };
        let dest = self.state.rail();
        let resize = dest != motion.from;
        let duration = if resize { 194.0 } else { 157.0 };
        let t = (motion.start.elapsed().as_secs_f32() * 1000.0 / duration).min(1.0);
        let remaining = if resize {
            // Both ends ease gently to reveal labels only when they fit.
            (1.0 - t).powi(2) * (1.0 + 2.0 * t)
        } else {
            (1.0 - t).powi(3)
        };
        let delta = ((motion.from - dest) as f32 * remaining).round() as i32;
        if t >= 1.0 || (resize && delta == 0) {
            self.stop_motion();
            self.present(self.scene.clone(), None);
            return;
        }

        if resize {
            // Retain the visible position for an immediate reversal.
            let rail = dest + delta;
            if rail == motion.rail {
                return;
            }
            motion.rail = rail;
            // Only a width change needs to reflow the responsive columns.
            // The displayed intermediate page is disposable. Never change
            // the final layout or a page an in-progress paint still borrows.
            let page = DISPLAY.with(|slot| {
                let mut displayed = slot.borrow_mut();
                let (_, scene) = displayed.as_mut()?;
                self.state
                    .layout_at::<D>(&self.canvas, rail, Rc::get_mut(scene)?);
                Some(Rc::clone(scene))
            });
            let page = page.unwrap_or_else(|| Rc::new(self.state.display::<D>(&self.canvas, rail)));
            self.present(page, None);
        } else {
            // Every frame borrows the same labels, icons and actions.
            let entry = Entrance {
                rail: dest,
                rise: (10.0 * remaining).round() as i32,
                opacity: (100.0 * remaining).round() as u8,
            };
            if self.canvas.entrance.get() != Some(entry) {
                self.present(self.scene.clone(), Some(entry));
            }
        }
    }

    pub(super) unsafe fn present(&self, scene: Rc<Scene>, entry: Option<Entrance>) {
        let previous = self.canvas.entrance.replace(entry);
        self.canvas
            .animating
            .set(self.motion.is_some() || self.intro.is_some());
        if self.editing {
            for (i, item) in scene
                .items
                .iter()
                .enumerate()
                .filter(|(_, i)| i.style.is_edit())
            {
                if let Some(&field) = self.controls.get(i) {
                    let r = self.canvas.animated_rect(item.rect);
                    controls::place(field, r);
                }
            }
        }
        // Once the first frame has updated the title and selection, only
        // repaint the content area. No window-sized surfaces for every tick.
        let same = DISPLAY.with(|slot| {
            let mut display = slot.borrow_mut();
            if display
                .as_ref()
                .is_some_and(|(c, s)| Rc::ptr_eq(c, &self.canvas) && Rc::ptr_eq(s, &scene))
            {
                true
            } else {
                *display = Some((self.canvas.clone(), scene));
                false
            }
        });
        let region = previous.filter(|_| same).map(|prev| RECT {
            left: self.canvas.px(prev.rail),
            top: self.canvas.px(paint::TITLE + 1),
            right: self.canvas.pixels.0 - 1,
            bottom: self.canvas.pixels.1 - self.canvas.px(44),
        });
        let flags = if self.editing {
            RDW_ALLCHILDREN
        } else {
            RDW_NOCHILDREN
        };
        RedrawWindow(
            self.h,
            region.as_ref().map_or(null(), std::ptr::from_ref),
            null_mut(),
            RDW_INVALIDATE | flags | RDW_UPDATENOW,
        );
        if self.motion.is_none() && self.intro.is_none() {
            self.canvas.discard_illustration();
        }
    }
}
