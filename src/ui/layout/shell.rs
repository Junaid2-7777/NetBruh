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
        // Lucide symbols use different amounts of the em square. Match
        // their visible bounds and keep the center fixed on the rail.
        let size = match icon {
            Mark::Info | Mark::Gear | Mark::Checks | Mark::Wifi => 19,
            Mark::Queue => 21,
            _ => 20,
        };
        let (x, dy) = (24 - size / 2, 22 - size / 2);
        if s.dialog.is_some() {
            self.base.icon(pad + x, y + dy, size, icon, OFF);
            if !s.collapsed {
                self.base
                    .text([pad + 46, y, rail - 70, 44], Bold, 15, OFF, label);
            }
            return;
        }
        let b = self.item(rect, label, Nav(selected), Navigate(page));
        b.icon(x, dy, size, icon, color);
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
        self.base.fill([rail, TITLE, w - rail, 1], LINE);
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
                [60 + dx, 2 + dy, 140, 39],
                Slant,
                27,
                mix(NAV, YELLOW, opacity),
                "NetBruh",
            );
            brand.text(
                [62 + dx, 39 + dy, 110, 19],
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
        let wide_rail = rail >= 156;
        self.base.art.push(Art::Meters([
            1,
            h - if wide_rail { 86 } else { 70 },
            rail - 2,
            46,
        ]));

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
            .text([rail + 26, 0, 320, TITLE], Bold, 15, TEXT, section);
        if v.demo {
            if !modal {
                let b = self.item(
                    [w - 342, 4, 188, TITLE - 8],
                    "Offline preview · choose a sample",
                    Tile,
                    if s.page == Samples {
                        Return
                    } else {
                        Navigate(Samples)
                    },
                );
                b.icon(11, 6, 16, Mark::Samples, YELLOW);
                b.text([35, 0, 125, TITLE - 8], Bold, 14, YELLOW, "Offline preview");
                b.icon(
                    161,
                    7,
                    14,
                    if s.page == Samples {
                        Mark::Up
                    } else {
                        Mark::Down
                    },
                    DIM,
                );
            } else {
                self.base.right(
                    [w - 330, 0, 170, TITLE],
                    Bold,
                    14,
                    YELLOW,
                    "Offline preview",
                );
            }
        } else if v.book.policy.armed && s.page != Dash && !modal {
            self.labeled(
                [w - 330, 0, 176, TITLE],
                Mark::Pause,
                "Pause recovery",
                Flat,
                s.edit(Change::Pause, None),
            );
        }
        // Windows caption glyphs share the same em square. Keep the visible
        // artwork small, while the native button owns every pixel to the edge.
        for (n, title, glyph, style, click) in [
            (3, "Minimize", "\u{E921}", Flat, Minimize),
            (
                2,
                if c.full {
                    "Restore  (F11)"
                } else {
                    "Maximize  (F11)"
                },
                if c.full { "\u{E923}" } else { "\u{E922}" },
                Flat,
                Fullscreen,
            ),
            (
                1,
                if v.demo {
                    "Close preview"
                } else if s.prefs.exit_on_close {
                    "Exit NetBruh"
                } else {
                    "Close to tray"
                },
                "\u{E8BB}",
                Close,
                Hide,
            ),
        ] {
            let b = self.item(
                [w - n * CAPTION_WIDTH, 0, CAPTION_WIDTH, TITLE],
                title,
                style,
                click,
            );
            b.mid(
                [0, i32::from(n == 3), CAPTION_WIDTH, TITLE],
                Chrome,
                12,
                TEXT,
                glyph,
            );
        }

        if wide_rail {
            let x = (rail - 140) / 2;
            let (credit, left, top) = if modal {
                (&mut self.base, x, h - 39)
            } else {
                (
                    self.item(
                        [x, h - 39, 140, 32],
                        "Made by Junaid · junaidahamed.cv",
                        Byline,
                        Credit,
                    ),
                    0,
                    0,
                )
            };
            credit.right([left, top, 64, 32], Normal, 13, DIM, "Made by");
            credit.text([left + 68, top, 55, 32], Bold, 13, YELLOW, "Junaid");
            credit.icon(
                left + 70 + (44. * s.prefs.size.scale()).round() as i32,
                top + 9,
                14,
                Mark::External,
                YELLOW,
            );
        }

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

    pub(super) fn about(&mut self, s: &State, width: i32, height: i32) {
        use Section::*;
        let w = width - 48;
        let extra = ((height - H) / 3).min(96);
        let banner = [24, 78, w, 148 + extra];
        let measure = (w - 36).min((794. * s.prefs.size.scale()).round() as i32);
        let start = self.base.art.len();
        self.base.art.push(Art::Hero(banner));
        self.base
            .text([48, 96 + extra / 2, w - 330, 66], Heavy, 48, INK, "NetBruh");
        self.base.text(
            [52, 164 + extra / 2, w - 330, 32],
            Code,
            15,
            INK,
            concat!("WINDOWS   /   v", env!("CARGO_PKG_VERSION")),
        );
        self.base.readout(
            start,
            banner,
            concat!("NetBruh for Windows, version ", env!("CARGO_PKG_VERSION")).into(),
        );
        let mut top = 242 + extra;
        for (section, title) in [
            (Intro, "What is NetBruh?"),
            (Shortcuts, "Keyboard shortcuts"),
            (Privacy, "Privacy policy"),
            (Terms, "Terms of use"),
        ] {
            let open = s.about == Some(section);
            let label = if open { "expanded" } else { "collapsed" };
            let body = self.item(
                [24, top, w, 52],
                format!("{title}, {label}"),
                if open { Accent } else { Style::Row },
                Expand(section),
            );
            body.text(
                [18, 0, w - 78, 52],
                Bold,
                18,
                if open { YELLOW } else { TEXT },
                title,
            );
            body.icon(
                w - 38,
                16,
                20,
                if open { Mark::Up } else { Mark::Down },
                if open { YELLOW } else { DIM },
            );
            top += 52;
            if !open {
                continue;
            }
            match section {
                Intro => {
                    let step = (54. * s.prefs.size.scale()).round() as i32;
                    self.base.para([42, top + 12, measure, step], 16, TEXT,
                        "You know when you leave a download running, come back a few hours later and it’s still at 3% because your Wi-Fi dropped? Yeah, that’s why I made NetBruh.");
                    self.base.para([42, top + 12 + step, measure, step], 16, TEXT,
                        "Pick the saved Wi-Fi networks you trust, put them in order and turn on recovery. If your connection drops while your PC’s awake, NetBruh can try the next one for you.");
                    let prefix = (132. * s.prefs.size.scale()).round() as i32;
                    let byline = top + 13 + 2 * step;
                    self.base.text(
                        [42, byline, prefix, 34],
                        Normal,
                        16,
                        DIM,
                        "This was made by",
                    );
                    let link = self.item(
                        [42 + prefix, byline, 80, 34],
                        "Junaid · junaidahamed.cv",
                        Flat,
                        Credit,
                    );
                    link.text([3, 0, 58, 34], Bold, 16, YELLOW, "Junaid.");
                    link.icon(
                        (64. * s.prefs.size.scale()).round() as i32,
                        10,
                        14,
                        Mark::External,
                        YELLOW,
                    );
                    top += 60 + 2 * step;
                }
                Shortcuts => {
                    for (name, key) in [
                        ("Toggle fullscreen", "F11  /  Alt + Enter"),
                        ("Toggle the sidebar", "Ctrl + B"),
                        ("Move a selected network", "Ctrl + ↑  /  ↓"),
                        ("Find a saved profile in Recovery order", "Ctrl + F"),
                        ("Leave fullscreen or go back", "Esc"),
                        ("Close the window", "Alt + F4"),
                    ] {
                        self.base
                            .text([42, top, w - 290, 31], Normal, 15, TEXT, name);
                        self.base
                            .right([width - 290, top, 248, 31], Code, 15, YELLOW, key);
                        top += 31;
                    }
                }
                Privacy | Terms => {
                    self.base.para([42, top + 14, measure, 64], 16, DIM, if section == Privacy {
                        "Lorem ipsum dolor sit amet, consectetur adipiscing elit. Sed do eiusmod tempor incididunt ut labore et dolore magna aliqua."
                    } else {
                        "Lorem ipsum dolor sit amet, consectetur adipiscing elit. Ut enim ad minim veniam, quis nostrud exercitation ullamco laboris."
                    });
                    top += 84;
                }
            }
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
    pub(super) fn form_span(height: i32) -> i32 {
        (height - 148).min(720)
    }
    pub(super) fn fit_form(&mut self, width: i32, height: i32) {
        // Map the form grid's top and bottom edges onto the workspace.
        let span = Self::form_span(height);
        let y = |v: i32| 78 + ((v - 66) * span + 248) / 496;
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
            rect[1] = if h >= 50 {
                // Adjacent rows share one rounded boundary. Rounding each
                // center independently can overlap their native hit areas.
                y(old[1])
            } else if old[1] >= 504 && new_h == 44 {
                78 + span - 44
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
