//! Persistent navigation, title bar, and the shared form layout grid.
use super::*;

const MONITOR: [(Page, Mark, &str); 4] = [
    (Dash, Mark::Overview, "Overview"),
    (Order, Mark::Queue, "Recovery order"),
    (Rehearse, Mark::Pulse, "Outage preview"),
    (History, Mark::History, "History"),
];
const CONFIGURE: [(Page, Mark, &str); 4] = [
    (Adapters, Mark::Wifi, "Wi-Fi adapter"),
    (Checks, Mark::Checks, "Internet checks"),
    (Rules, Mark::Sliders, "Recovery rules"),
    (Settings, Mark::Gear, "Settings"),
];

impl Scene {
    fn setup_guide(&mut self, rail: i32, collapsed: bool) {
        let pad = if collapsed { 20 } else { 24 };
        if !collapsed {
            self.base
                .text([pad, 80, 164, 24], Code, 13, DIM, "GETTING STARTED");
        }
        for (i, title) in [
            "Pick an adapter",
            "Approve Wi-Fi",
            "Order backups",
            "Enable recovery",
        ]
        .iter()
        .enumerate()
        {
            let y = 126 + i as i32 * 68;
            self.base
                .fill([pad, y, 32, 32], if i == 0 { YELLOW } else { PANEL2 });
            self.base.mid(
                [pad, y, 32, 32],
                Code,
                15,
                if i == 0 { INK } else { DIM },
                format!("{:02}", i + 1),
            );
            if i < 3 {
                self.base.fill([pad + 15, y + 35, 2, 30], LINE);
            }
            if !collapsed {
                self.base.text(
                    [pad + 44, y, rail - pad - 55, 32],
                    Bold,
                    15,
                    if i == 0 { TEXT } else { DIM },
                    *title,
                );
            }
        }
        if !collapsed {
            self.base.fill([pad, 414, rail - 2 * pad, 1], LINE);
            self.base.icon(pad, 442, 18, Mark::Checks, YELLOW);
            self.base.text(
                [pad + 26, 436, rail - pad - 40, 30],
                Bold,
                15,
                TEXT,
                "Your choice",
            );
            self.base.para([pad,478,rail-2*pad,110],15,DIM,"You can finish setup later. Recovery stays off until you approve a network and turn it on.");
        }
    }
    fn nav(&mut self, s: &State, rail: i32, y: i32, (page, icon, label): (Page, Mark, &str)) {
        let current = match s.page {
            Export => History,
            Details(_) | Add => Order,
            SampleWifi => Settings,
            Arm => Dash,
            other => other,
        };
        let selected = current == page;
        let color = if selected { YELLOW } else { DIM };
        let pad = if s.collapsed { 12 } else { 14 };
        let rect = [pad, y, rail - pad * 2, 44];
        let x = if s.collapsed { 14 } else { 13 };
        if s.dialog.is_some() {
            self.base.icon(pad + x, y + 12, 20, icon, OFF);
            if !s.collapsed {
                self.base
                    .text([pad + 46, y, rail - 70, 44], Bold, 15, OFF, label);
            }
            return;
        }
        let b = self.item(rect, label, Nav(selected), Navigate(page));
        b.icon(x, 12, 20, icon, color);
        if !s.collapsed {
            b.text([46, 0, rect[2] - 50, 44], Bold, 15, color, label);
        }
    }

    pub(super) fn frame(&mut self, s: &State, c: &Canvas, rail: i32) {
        let v = &s.view;
        let (w, h) = (c.width, c.height);
        let footer = h - 44;
        let modal = s.dialog.is_some();
        self.base.fill([0, 0, rail, h], NAV);
        self.base.fill([rail - 1, 0, 1, h], LINE);
        self.base.fill([rail, 60, w - rail, 1], LINE);
        self.base.fill([rail, footer, w - rail, 1], LINE);
        if c.contrast || modal {
            self.base.art.push(Art::Wordmark(
                if s.collapsed { 16 } else { 24 },
                12,
                s.collapsed,
            ));
        } else {
            self.item(
                [8, 6, rail - 16, 52],
                "Replay launch animation",
                Brand,
                Replay,
            )
            .art
            .push(Art::Wordmark(
                if s.collapsed { 8 } else { 16 },
                6,
                s.collapsed,
            ));
        }
        if s.page == Welcome {
            self.setup_guide(rail, s.collapsed);
        } else {
            for (y, name, group) in [(80, "WORKSPACE", MONITOR), (324, "PREFERENCES", CONFIGURE)] {
                if !s.collapsed {
                    self.base.text([26, y, 120, 22], Code, 13, DIM, name);
                    self.base
                        .art
                        .push(Art::Hashes([rail - 68, y + 8, 42, 7], LINE));
                } else {
                    self.base.fill([21, y + 10, rail - 42, 1], LINE);
                }
                for (i, item) in group.into_iter().enumerate() {
                    self.nav(s, rail, y + 31 + 48 * i as i32, item);
                }
            }
            self.nav(s, rail, footer - 60, (About, Mark::Info, "About NetBruh"));
        }
        self.base.fill([1, footer, rail - 1, 1], LINE);
        if s.collapsed {
            self.base
                .mid([1, footer, rail - 2, 43], Code, 13, DIM, "DEV");
        } else {
            self.base.text(
                [26, footer, 150, 43],
                Mono,
                13,
                DIM,
                concat!("v", env!("CARGO_PKG_VERSION")),
            );
            self.base
                .art
                .push(Art::Hashes([rail - 72, footer + 18, 47, 8], LINE));
        }

        self.icon(
            [rail + 14, 11, 40, 38],
            if s.collapsed {
                "Expand sidebar  (Ctrl+B)"
            } else {
                "Collapse sidebar  (Ctrl+B)"
            },
            Mark::Sidebar(s.collapsed),
            Flat,
            Sidebar,
        );
        self.base.fill([rail + 66, 20, 1, 20], LINE);
        let section = match s.page {
            Dash => "Overview",
            Add | Details(_) | Order => "Networks",
            History | Export => "Activity",
            Rehearse | Arm => "Recovery",
            Rules | Checks | Settings | Adapters | SampleWifi => "Preferences",
            Welcome => "Setup",
            About => "About",
            Samples => "Samples",
        };
        self.base
            .text([rail + 85, 0, 280, 60], Bold, 17, TEXT, section);
        if v.demo {
            if !modal {
                let b = self.item(
                    [w - 334, 13, 169, 34],
                    "Offline preview · choose a sample",
                    Tile,
                    if s.page == Samples {
                        Return
                    } else {
                        Navigate(Samples)
                    },
                );
                b.icon(11, 9, 16, Mark::Samples, YELLOW);
                b.text([35, 0, 110, 34], Bold, 14, YELLOW, "Offline preview");
                b.icon(
                    142,
                    10,
                    14,
                    if s.page == Samples {
                        Mark::Up
                    } else {
                        Mark::Down
                    },
                    DIM,
                );
            } else {
                self.base
                    .right([w - 340, 0, 170, 60], Bold, 14, YELLOW, "Offline preview");
            }
        } else if v.book.policy.armed && s.page != Dash && !modal {
            self.labeled(
                [w - 341, 10, 176, 40],
                Mark::Pause,
                "Pause recovery",
                Flat,
                s.edit(Change::Pause, None),
            );
        }
        self.base.fill([w - 149, 20, 1, 20], LINE);
        self.icon([w - 139, 10, 42, 40], "Minimize", Mark::Min, Flat, Minimize);
        self.icon(
            [w - 96, 10, 42, 40],
            if c.full {
                "Exit fullscreen  (F11)"
            } else {
                "Fullscreen  (F11)"
            },
            Mark::Fullscreen(c.full),
            Flat,
            Fullscreen,
        );
        self.icon(
            [w - 53, 10, 42, 40],
            if v.demo {
                "Close preview"
            } else {
                "Close to tray"
            },
            Mark::Close,
            Close,
            Hide,
        );

        let has_note = s.note.is_some();
        let foot = s
            .note
            .as_deref()
            .unwrap_or_else(|| v.facts.device_name().unwrap_or("NetBruh for Windows"));
        let color = if has_note { YELLOW } else { DIM };
        self.base.icon(
            rail + 24,
            footer + 14,
            16,
            if has_note { Mark::Bolt } else { Mark::Wifi },
            color,
        );
        self.base.text(
            [rail + 51, footer, w - rail - 251, 43],
            Normal,
            13,
            color,
            foot,
        );
        let verified = v.book.policy.hosts.is_some();
        self.base.right(
            [w - 215, footer, 191, 43],
            Code,
            13,
            DIM,
            if verified {
                "INTERNET CHECKS ON"
            } else {
                "LINK LOSS ONLY"
            },
        );
    }

    pub(super) fn about(&mut self, width: i32, contrast: bool) {
        self.hero(
            [24, 78, width - 48, 218],
            concat!("WINDOWS   /   ", env!("CARGO_PKG_VERSION")),
            "NetBruh",
            "Your Wi-Fi backups, in your order.",
            Mark::Bolt,
        );
        self.base
            .text([25, 322, 380, 40], Bold, 22, TEXT, "Keyboard shortcuts");
        for (i, (name, key)) in [
            ("Toggle fullscreen", "F11   /   Alt + Enter"),
            ("Show or hide the sidebar", "Ctrl + B"),
            ("Move a selected network", "Ctrl + ↑  /  ↓"),
            ("Leave fullscreen or go back", "Esc"),
        ]
        .into_iter()
        .enumerate()
        {
            let y = 375 + i as i32 * 47;
            self.base.text([26, y, 390, 46], Normal, 16, TEXT, name);
            self.base
                .right([width - 315, y, 287, 46], Code, 15, YELLOW, key);
            self.base.fill([24, y + 46, width - 48, 1], LINE);
        }
        self.base.text(
            [25, 592, 426, 44],
            Normal,
            15,
            DIM,
            "Development build  /  Made by Junaid Ahamed",
        );
        if !contrast {
            self.labeled(
                [width - 259, 592, 235, 44],
                Mark::Play,
                "Replay launch animation",
                Primary,
                Replay,
            );
        }
    }
}

// Forms have two anchored edges with one flexible center column. This keeps
// labels, trailing toggles, and native text inputs aligned as the rail moves.
fn widen([x, _, w, _]: &mut Bounds, delta: i32) {
    if *x >= 370 {
        *x += delta;
    } else if *x + *w >= 360 && *w > 200 {
        *w += delta;
    }
}

impl BlockArt {
    fn offset(&mut self, dx: i32, dy: i32) {
        for a in &mut self.art {
            let (x, y) = match a {
                Art::Text([x, y, ..], ..)
                | Art::Box([x, y, ..], _)
                | Art::Hashes([x, y, ..], _)
                | Art::Hero([x, y, ..])
                | Art::Icon(x, y, ..)
                | Art::Wordmark(x, y, _)
                | Art::Switch(x, y, _) => (x, y),
                Art::Intro(_) => continue,
            };
            *x += dx;
            *y += dy;
        }
    }
    fn widen(&mut self, extra: i32) {
        for a in &mut self.art {
            match a {
                Art::Box(r, _) | Art::Text(r, ..) | Art::Hero(r) | Art::Hashes(r, _) => {
                    widen(r, extra)
                }
                Art::Icon(x, ..) | Art::Switch(x, ..) if *x >= 370 => *x += extra,
                _ => (),
            }
        }
    }
}

impl Scene {
    pub(super) fn fit_form(&mut self, width: i32) {
        // Map the form grid's top and bottom edges onto the workspace.
        let y = |v: i32| 78 + ((v - 66) * 558 + 248) / 496;
        let extra = width - 756;
        self.base.widen(extra);
        for a in &mut self.base.art {
            match a {
                Art::Text(r, ..) | Art::Box(r, _) | Art::Hero(r) => {
                    let bottom = y(r[1] + r[3]);
                    r[1] = y(r[1]);
                    if r[3] > 1 {
                        r[3] = bottom - r[1];
                    }
                }
                Art::Icon(_, top, d, ..) => *top = y(*top + *d / 2) - *d / 2,
                _ => (),
            }
        }
        for item in &mut self.items {
            let rect = &mut item.rect;
            let old = *rect;
            widen(rect, extra);
            item.body.widen(rect[2] - old[2]);
            let h = old[3];
            let new_h = match h {
                50.. => y(old[1] + h) - y(old[1]),
                39..=49 => 44,
                _ => h,
            };
            rect[1] = if old[1] >= 504 && new_h == 44 {
                592
            } else {
                y(old[1] + h / 2) - new_h / 2
            };
            rect[3] = new_h;
            item.body.offset(0, (new_h - h) / 2);
        }
    }
    pub(super) fn place(&mut self, mut section: Scene, dx: i32, dy: i32) {
        section.base.offset(dx, dy);
        self.base.art.append(&mut section.base.art);
        for item in &mut section.items {
            item.rect[0] += dx;
            item.rect[1] += dy;
        }
        self.items.append(&mut section.items);
        self.pages = section.pages;
    }
}
