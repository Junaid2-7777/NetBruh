//! Synchronize native accessibility and input controls without hiding the
//! top-level window, exposing default class brushes or moving keyboard focus.
use super::*;

pub(super) unsafe fn place(h: HWND, r: RECT) {
    SetWindowPos(
        h,
        null_mut(),
        r.left,
        r.top,
        r.right - r.left,
        r.bottom - r.top,
        SWP_NOZORDER | SWP_NOACTIVATE | SWP_NOREDRAW | SWP_NOCOPYBITS | SWP_SHOWWINDOW,
    );
}

unsafe fn retire(h: HWND) {
    if !h.is_null() {
        SetWindowPos(
            h,
            null_mut(),
            0,
            0,
            0,
            0,
            SWP_NOZORDER | SWP_NOACTIVATE | SWP_NOREDRAW | SWP_NOSIZE | SWP_NOMOVE | SWP_HIDEWINDOW,
        );
        DestroyWindow(h);
    }
}

unsafe fn child(parent: HWND, class: *const u16, value: &str, flags: u32, id: usize) -> HWND {
    CreateWindowExW(
        0,
        class,
        paint::terminated(value, &mut [0; 257]).as_ptr(),
        WS_CHILD | flags,
        0,
        0,
        0,
        0,
        parent,
        id as _,
        GetModuleHandleW(null()),
        null(),
    )
}

impl<D: Driver> App<D> {
    pub(super) unsafe fn sync_labels(&mut self, next: &Scene, moved: bool) {
        let mut pos = 0;
        let mut resume = 0;
        for (i, art) in next.base.art.iter().enumerate() {
            if i < resume {
                continue;
            }
            let mut usage;
            let (bounds, text): (&_, &str) = match art {
                Art::Text(bounds, _, _, _, text, _) => (bounds, text),
                Art::Readout(bounds, text, count) => {
                    resume = i + 1 + count;
                    (bounds, text)
                }
                Art::Meters(bounds) => {
                    // A kept meter is updated by its own sampler.
                    let retained = self.labels.get(pos).is_some_and(|(old, _)| {
                        matches!(self.scene.base.art.get(*old), Some(Art::Meters(_)))
                    });
                    let text = if retained {
                        ""
                    } else {
                        usage = [0; 96];
                        self.canvas.usage.get().label(&mut usage)
                    };
                    (bounds, text)
                }
                _ => continue,
            };
            if let Some((old_index, h)) = self.labels.get_mut(pos) {
                let previous = self.scene.base.art.get(*old_index);
                if !matches!((previous, art), (Some(Art::Meters(_)), Art::Meters(_)))
                    && !matches!(previous, Some(Art::Text(_,_,_,_,value,_) | Art::Readout(_,value,_)) if value == text)
                {
                    SetWindowTextW(*h, paint::terminated(text, &mut [0; 257]).as_ptr());
                }
                if moved
                    || !matches!(previous, Some(Art::Text(old,..) | Art::Readout(old,..) | Art::Meters(old)) if old == bounds)
                {
                    place(*h, self.canvas.rect(*bounds));
                }
                *old_index = i;
            } else {
                let h = child(self.h, w!("STATIC"), text, SS_NOPREFIX, LABEL + pos);
                if !h.is_null() {
                    SetWindowSubclass(h, Some(label), 2, 0);
                    place(h, self.canvas.rect(*bounds));
                }
                self.labels.push((i, h));
            }
            pos += 1;
        }
        for (_, h) in self.labels.drain(pos..) {
            retire(h);
        }
    }

    pub(super) unsafe fn sync_controls(
        &mut self,
        next: &Scene,
        rebuild: bool,
        reflow: bool,
        rescaled: bool,
    ) -> Option<usize> {
        let mut field = 0;
        let mut wanted = None;
        for (i, item) in next.items.iter().enumerate() {
            let old = self.scene.items.get(i);
            let edit = item.style.is_edit();
            let mut value: &str = &item.name;
            if item.style == Style::Field {
                if let Some(data) = &self.fields {
                    value = &data[field];
                }
                field += 1;
            }
            let mut h = self.controls.get(i).copied().unwrap_or(null_mut());
            // Preserve the sidebar across pages. A control whose action can
            // change gets a fresh HWND so an old queued click cannot invoke it.
            let same = old.is_some_and(|prev| {
                use Click::*;
                match (&prev.click, &item.click) {
                    (Sidebar, Sidebar)
                    | (Credit, Credit)
                    | (ExitOnClose, ExitOnClose)
                    | (Minimize, Minimize)
                    | (Fullscreen, Fullscreen)
                    | (Hide, Hide) => true,
                    (Navigate(a), Navigate(b)) => a == b,
                    (Expand(a), Expand(b)) => a == b,
                    (Size(a), Size(b)) => a == b,
                    _ => {
                        (prev.style == Style::Search && item.style == Style::Search)
                            || (reflow && prev.style == item.style && prev.name == item.name)
                    }
                }
            });
            if rebuild && !same {
                if h == HOVER.get() {
                    HOVER.set(null_mut());
                }
                retire(h);
                h = null_mut();
            }
            let create = h.is_null();
            if create {
                let (class, style) = if edit {
                    (w!("EDIT"), ES_AUTOHSCROLL)
                } else {
                    (w!("BUTTON"), BS_OWNERDRAW)
                };
                h = child(self.h, class, value, WS_TABSTOP | style as u32, FIRST + i);
                if i < self.controls.len() {
                    self.controls[i] = h;
                } else {
                    self.controls.push(h);
                }
                if h.is_null() {
                    continue;
                }
                if item.style == Style::Search {
                    SetWindowSubclass(h, Some(profiles::search_edit), 3, 0);
                    SendMessageW(h, EM_SETLIMITTEXT, 256, 0);
                    SendMessageW(h, EM_SETCUEBANNER, 0, w!("Search profiles") as isize);
                } else if edit {
                    SendMessageW(h, EM_SETLIMITTEXT, 120, 0);
                } else {
                    SetWindowSubclass(h, Some(button), 1, 0);
                }
            } else if !edit && old.is_some_and(|prev| prev.name != item.name) {
                SetWindowTextW(h, paint::terminated(value, &mut [0; 257]).as_ptr());
            }
            if edit && (create || reflow) {
                SendMessageW(
                    h,
                    WM_SETFONT,
                    if item.style == Style::Search {
                        self.canvas.font(paint::Font::Normal, 16)
                    } else {
                        self.canvas.font(paint::Font::Mono, 16)
                    } as usize,
                    0,
                );
            }
            // Caption endpoints are anchored to physical pixels even when
            // DPI rounding leaves the logical width unchanged.
            if create
                || rescaled
                || (reflow && item.rect[1] == 0)
                || old.is_some_and(|prev| prev.rect != item.rect)
            {
                place(h, self.canvas.rect(item.rect));
            }
            if item.slot().is_some() && item.slot() == self.focus {
                wanted = Some(i);
            }
        }
        for h in self.controls.drain(next.items.len()..) {
            if h == HOVER.get() {
                HOVER.set(null_mut());
            }
            retire(h);
        }
        wanted
    }
}
