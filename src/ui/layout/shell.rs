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
            let start = self.base.art.len();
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
            self.base.readout(
                start,
                [pad, y, rail - 2 * pad, 32],
                format!("Step {}. {title}", i + 1),
            );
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
    fn nav(
        &mut self,
        s: &State,
        rail: i32,
        y: i32,
        (page, icon, label): (Page, Mark, &'static str),
    ) {
        let current = match s.page {
            Export => History,
            Details(_) | Add => Order,
            SampleWifi => Settings,
            Arm => Dash,
            other => other,
        };
        let selected = current == page;
        let color = if selected { YELLOW } else { DIM };
        let pad = 12;
        let rect = [pad, y, rail - pad * 2, 44];
        let x = 14;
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
        if rail > 190 {
            let opacity = ((rail - 190) * 255 / (SIDEBAR - 190)) as u8;
            let text = mix(if selected { ACTIVE } else { NAV }, color, opacity);
            b.text([47, 0, SIDEBAR - 2 * pad - 50, 44], Bold, 15, text, label);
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
        let (brand, dx, dy) = if modal {
            (&mut self.base, 8, 2)
        } else {
            (
                self.item(
                    [8, 2, rail - 16, 62],
                    if s.collapsed {
                        "NetBruh · Expand sidebar  (Ctrl+B)"
                    } else {
                        "NetBruh · Collapse sidebar  (Ctrl+B)"
                    },
                    Brand,
                    Sidebar,
                ),
                0,
                0,
            )
        };
        // Pin the head to the same center as the navigation icons. The
        // name and version appear together as the rail opens beside it.
        brand.art.push(Art::Head(8 + dx, 11 + dy));
        if rail > 160 {
            let opacity = ((rail - 160) * 255 / (SIDEBAR - 160)) as u8;
            brand.text(
                [60 + dx, 4 + dy, 140, 35],
                Slant,
                27,
                mix(NAV, YELLOW, opacity),
                "NetBruh",
            );
            brand.text(
                [62 + dx, 37 + dy, 110, 19],
                Mono,
                13,
                mix(NAV, DIM, opacity),
                concat!("v", env!("CARGO_PKG_VERSION")),
            );
        }
        if s.page == Welcome {
            self.setup_guide(rail, rail < SIDEBAR - 8);
        } else {
            for (y, name, group) in [(80, "WORKSPACE", MONITOR), (324, "PREFERENCES", CONFIGURE)] {
                if rail >= 181 {
                    let opacity = ((rail - 181) * 255 / (SIDEBAR - 181)) as u8;
                    self.base
                        .text([26, y, 120, 22], Code, 13, mix(NAV, DIM, opacity), name);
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
            self.nav(s, rail, h - 151, (About, Mark::Info, "About NetBruh"));
        }
        self.base.fill([1, h - 94, rail - 1, 1], LINE);
        self.base.art.push(Art::Meters([1, h - 86, rail - 2, 46]));
        let wide_rail = rail >= 156;
        let (link_x, link_w) = if wide_rail {
            ((rail - 117) / 2, 120)
        } else {
            ((rail - 46) / 2, 46)
        };
        let (credit, left, top) = if modal {
            (&mut self.base, link_x, h - 39)
        } else {
            (
                self.item(
                    [link_x, h - 39, link_w, 32],
                    "Made By Junaid · junaidahamed.cv",
                    Byline,
                    Credit,
                ),
                0,
                0,
            )
        };
        if wide_rail {
            credit.text([left, top, 52, 32], Normal, 13, DIM, "Made By");
            credit.text([left + 55, top, 45, 32], Bold, 13, YELLOW, "Junaid");
            credit.icon(left + 99, top + 9, 14, Mark::External, YELLOW);
        } else {
            credit.text([left + 10, top, 12, 32], Bold, 14, YELLOW, "J");
            credit.icon(left + 20, top + 9, 14, Mark::External, YELLOW);
        }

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
            .text([rail + 26, 0, 320, 60], Bold, 17, TEXT, section);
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
        let start = self.base.art.len();
        self.base.text(
            [rail + 51, footer, w - rail - 251, 43],
            Normal,
            13,
            color,
            foot.to_owned(),
        );
        let verified = v.book.policy.hosts.is_some();
        let mode = if verified {
            "INTERNET CHECKS ON"
        } else {
            "LINK LOSS ONLY"
        };
        self.base
            .right([w - 215, footer, 191, 43], Code, 13, DIM, mode);
        self.base.readout(
            start,
            [rail + 24, footer, w - rail - 48, 43],
            format!("{foot}. {mode}"),
        );
    }

    pub(super) fn about(&mut self, width: i32) {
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
            ("Toggle the sidebar", "Ctrl + B"),
            ("Move a selected network", "Ctrl + ↑  /  ↓"),
            ("Find a saved profile in Recovery order", "Ctrl + F"),
            ("Leave fullscreen or go back", "Esc"),
        ]
        .into_iter()
        .enumerate()
        {
            let y = 369 + i as i32 * 42;
            self.base.text([26, y, 390, 41], Normal, 16, TEXT, name);
            self.base
                .right([width - 315, y, 287, 41], Code, 15, YELLOW, key);
            self.base.fill([24, y + 41, width - 48, 1], LINE);
        }
        self.base.text(
            [25, 592, 426, 44],
            Normal,
            15,
            DIM,
            "Development build  /  Made by Junaid Ahamed",
        );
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
    fn offset(art: &mut [Art], dx: i32, dy: i32) {
        for a in art {
            let (x, y) = match a {
                Art::Text([x, y, ..], ..)
                | Art::Readout([x, y, ..], ..)
                | Art::Box([x, y, ..], _)
                | Art::Hashes([x, y, ..], _)
                | Art::Meters([x, y, ..])
                | Art::Hero([x, y, ..])
                | Art::Icon(x, y, ..)
                | Art::Head(x, y)
                | Art::Switch(x, y, _) => (x, y),
                Art::Intro(_) | Art::Profiles(..) => continue,
            };
            *x += dx;
            *y += dy;
        }
    }
    fn widen(art: &mut [Art], extra: i32) {
        for a in art {
            match a {
                Art::Box(r, _)
                | Art::Text(r, ..)
                | Art::Readout(r, ..)
                | Art::Hero(r)
                | Art::Hashes(r, _) => widen(r, extra),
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
        let body = &mut self.base.art[self.body_start.0..];
        BlockArt::widen(body, extra);
        for a in body {
            match a {
                Art::Text(r, ..) | Art::Readout(r, ..) | Art::Box(r, _) | Art::Hero(r) => {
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
        for i in self.body_start.1..self.items.len() {
            let range = self.content(i);
            let body = &mut self.controls.art[range];
            let rect = &mut self.items[i].rect;
            let old = *rect;
            widen(rect, extra);
            BlockArt::widen(body, rect[2] - old[2]);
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
            BlockArt::offset(body, 0, (new_h - h) / 2);
        }
    }
    pub(super) fn place(&mut self, dx: i32, dy: i32) {
        BlockArt::offset(&mut self.base.art[self.body_start.0..], dx, dy);
        for item in &mut self.items[self.body_start.1..] {
            item.rect[0] += dx;
            item.rect[1] += dy;
        }
    }
}
