//! Declarative page descriptions shared by the desktop and offline preview.
//! All actionable items become native keyboard-focusable controls.
use super::paint::*;
use crate::{book::*, engine::*, model::*, view::*};
use windows_sys::Win32::Graphics::Gdi::{
    DT_CENTER, DT_RIGHT, DT_SINGLELINE, DT_VCENTER, DT_WORDBREAK,
};
use Click::*;
use Font::*;
use Page::*;
use Style::*;

#[derive(Default, Clone)]
pub struct BlockArt {
    pub art: Vec<Art>,
}
impl BlockArt {
    fn text(&mut self, b: Bounds, font: Font, size: i32, c: Color, s: impl Into<String>) {
        self.art.push(Art::Text(
            b,
            font,
            size,
            c,
            s.into(),
            DT_SINGLELINE | DT_VCENTER,
        ));
    }
    fn right(&mut self, b: Bounds, font: Font, size: i32, c: Color, s: impl Into<String>) {
        self.art.push(Art::Text(
            b,
            font,
            size,
            c,
            s.into(),
            DT_SINGLELINE | DT_VCENTER | DT_RIGHT,
        ));
    }
    fn mid(&mut self, b: Bounds, font: Font, size: i32, c: Color, s: impl Into<String>) {
        self.art.push(Art::Text(
            b,
            font,
            size,
            c,
            s.into(),
            DT_SINGLELINE | DT_VCENTER | DT_CENTER,
        ));
    }
    fn para(&mut self, b: Bounds, size: i32, c: Color, s: impl Into<String>) {
        self.art
            .push(Art::Text(b, Normal, size, c, s.into(), DT_WORDBREAK));
    }
    fn icon(&mut self, x: i32, y: i32, d: i32, m: Mark, c: Color) {
        self.art.push(Art::Icon(x, y, d, m, c));
    }
    fn fill(&mut self, b: Bounds, c: Color) {
        self.art.push(Art::Box(b, c));
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Samples,
    SampleWifi,
    Dash,
    Welcome,
    Adapters,
    Add,
    Order,
    Details(Id),
    Rehearse,
    History,
    Export,
    Settings,
    Rules,
    Checks,
    Arm,
}

#[derive(Clone)]
pub struct Dialog {
    pub title: String,
    pub body: String,
    pub label: String,
    pub danger: bool,
    pub action: Click,
}
#[derive(Clone)]
pub enum Click {
    Go(Page),
    Return,
    Hide,
    Minimize,
    Quit,
    Reject,
    Confirm(Box<Dialog>),
    Apply(Action, Option<Page>),
    AskArm,
    Save,
    Move(usize, i32),
    Jump(usize),
    Fail(Choice),
    Sample(usize),
    Reset,
    ConfigHosts,
    CopyText,
    WifiSettings,
    LocationSettings,
    Begin(bool),
    FlipWelcome,
}

fn confirm(
    title: impl Into<String>,
    body: impl Into<String>,
    label: &str,
    danger: bool,
    action: Click,
) -> Click {
    Confirm(Box::new(Dialog {
        title: title.into(),
        body: body.into(),
        label: label.into(),
        danger,
        action,
    }))
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Style {
    Primary,
    Outline,
    Danger,
    Flat,
    Close,
    Nav(bool),
    Tile,
    Accent,
    Muted,
    Row,
    Field,
}

pub struct Item {
    pub rect: Bounds,
    pub name: String,
    pub style: Style,
    pub click: Click,
    pub body: BlockArt,
    pub drag: Option<usize>,
}
#[derive(Default)]
pub struct Scene {
    pub base: BlockArt,
    pub items: Vec<Item>,
    pub pages: Option<(usize, usize, usize)>,
}

pub struct State {
    pub view: View,
    pub page: Page,
    pub offset: usize,
    pub dialog: Option<Dialog>,
    pub draft: Vec<Id>,
    pub revision: u64,
    pub frozen: Option<View>,
    pub failed: Vec<Choice>,
    pub startup_on: bool,
    pub note: Option<String>,
    pub previous: Page,
    pub onboarded: bool,
}

impl State {
    pub fn new(view: View) -> Self {
        let demo = view.demo;
        Self {
            view,
            page: if demo { Dash } else { Welcome },
            offset: 0,
            dialog: None,
            draft: Vec::new(),
            revision: 0,
            frozen: None,
            failed: Vec::new(),
            startup_on: true,
            note: None,
            previous: Dash,
            onboarded: demo,
        }
    }
    pub fn edit(&self, c: Change, go: Option<Page>) -> Click {
        Apply(Action::Edit(self.view.book.policy.revision, c), go)
    }
    pub fn update(&mut self, mut v: View) {
        if !self.onboarded && (v.book.policy.adapter.is_some() || v.status == Status::Store) {
            self.page = Dash;
            self.onboarded = true;
        }
        if self.page == Order && self.revision != v.book.policy.revision {
            self.revision = v.book.policy.revision;
            self.draft = v.book.policy.rows.iter().map(|r| r.id).collect();
            self.offset = 0;
            self.note = Some("Your list changed. Loaded the latest order.".into());
        }
        if let Some(n) = v.note.take() {
            self.note = Some(n.into());
        }
        self.view = v;
    }
    pub fn go(&mut self, page: Page) {
        let old = self.page;
        self.page = page;
        self.dialog = None;
        self.offset = 0;
        self.note = None;
        if page == Order
            && matches!(old, Details(_) | Add)
            && self.revision == self.view.book.policy.revision
        {
            if self
                .draft
                .iter()
                .copied()
                .ne(self.view.book.policy.rows.iter().map(|r| r.id))
            {
                self.note = Some("Unsaved order. Choose Save order to apply it.".into());
            }
        } else if page == Order {
            self.draft = self.view.book.policy.rows.iter().map(|r| r.id).collect();
            self.revision = self.view.book.policy.revision;
        }
        if matches!(page, Rehearse | Export) {
            self.frozen = Some(self.view.clone());
            self.failed.clear();
        } else {
            self.frozen = None;
        }
        if matches!(page, Add | Details(_) | Adapters | Arm) {
            self.previous = old;
        }
    }
    pub fn back(&self) -> Page {
        match self.page {
            Rules | Checks => Settings,
            Export => History,
            Add | Details(_) | Adapters | Arm => self.previous,
            _ => Dash,
        }
    }
    pub fn reorder(&mut self, i: usize, j: usize) {
        if self.page != Order || i >= self.draft.len() || j >= self.draft.len() {
            return;
        }
        let id = self.draft.remove(i);
        self.draft.insert(j, id);
        self.offset = (j / 5) * 5;
        if let Some(r) = self.view.book.policy.row(id) {
            self.note = Some(format!(
                "{} · position {} of {}  /  Unsaved order",
                r.name(),
                j + 1,
                self.draft.len()
            ));
        }
    }
    pub fn display<D: super::Driver>(&self) -> Scene {
        let mut scene = Scene::default();
        scene.frame(self);
        if let Some(d) = &self.dialog {
            scene.confirmation(d);
        } else {
            match self.page {
                Samples if D::OFFLINE => scene.samples(),
                SampleWifi if D::OFFLINE => scene.sample_wifi(self),
                Samples | SampleWifi => scene.dashboard(self),
                Welcome => scene.welcome(self),
                Adapters => scene.adapters(self),
                Dash => scene.dashboard(self),
                Order => scene.order(self),
                Details(id) => scene.details(self, id),
                Rehearse => scene.preview(self),
                History | Export => scene.history(self),
                Settings | Rules => scene.settings(self),
                Checks => scene.checks(self),
                Arm => scene.arm(self),
                Add => scene.add(self),
            }
        }
        scene
    }
}

pub fn clock(at: u64) -> String {
    format!("{:02}:{:02}", (at / 3600) % 24, (at / 60) % 60)
}
fn age(sec: u64) -> String {
    if sec < 2 {
        "just now".into()
    } else if sec < 60 {
        format!("{sec}s ago")
    } else if sec < 3600 {
        format!("{}m ago", sec / 60)
    } else if sec < DAY {
        format!("{}h ago", sec / 3600)
    } else {
        format!("{}d ago", sec / DAY)
    }
}
fn expiry(row: &crate::model::Row, utc: u64) -> String {
    if !row.calibrated(utc) {
        if row.expires() > 0 {
            "Test expired".into()
        } else {
            "Needs a test".into()
        }
    } else {
        format!("Retest in {}d", (row.expires() - utc).div_ceil(DAY))
    }
}
fn review_request() -> Click {
    confirm("Has Windows settled?","First connect in Windows and confirm no previous request is still running. This clears the hold and keeps recovery paused.","Acknowledge",false,Apply(Action::Acknowledge,Some(Dash)))
}

fn label(f: &Facts) -> String {
    match f.link {
        Link::Joined => f
            .current
            .as_ref()
            .map(|r| r.choice.label())
            .unwrap_or_else(|| "Connected".into()),
        Link::Down => "Disconnected".into(),
        Link::RadioOff => "Wi-Fi off".into(),
        Link::Changing => "Connecting…".into(),
        Link::Unavailable => "No Wi-Fi data".into(),
    }
}
fn row_state(q: &Queue<'_>, r: &crate::model::Row) -> String {
    if r.retired {
        return Block::Confirm.label().into();
    }
    if !r.enabled {
        return Block::Disabled.label().into();
    }
    if q.facts.current.as_ref() == Some(&r.key) {
        if q.policy.hosts.is_some() && !r.calibrated(q.time.utc) {
            return "Needs a test".into();
        }
        return "Connected".into();
    }
    q.backup(r).err().map_or("Ready", Block::label).into()
}
fn incident_time(e: &Entry, utc: u64) -> String {
    let days = (utc / DAY).saturating_sub(e.at / DAY);
    if days > 0 {
        format!("-{days}d {}", clock(e.at))
    } else {
        clock(e.at)
    }
}
fn rank_text(e: &Entry) -> String {
    if e.rank == 0 {
        "System".into()
    } else {
        format!("Choice {:02}", e.rank)
    }
}
pub fn redacted(view: &View) -> String {
    let mut out = if view.demo {
        "NetBruh / OFFLINE SAMPLE / UTC\r\n"
    } else {
        "NetBruh / Wi-Fi history / UTC\r\n"
    }
    .to_owned();
    for e in view.book.history.iter().rev() {
        out.push_str(&format!(
            "{}  {}  {}\r\n",
            incident_time(e, view.time.utc),
            rank_text(e),
            e.event.text()
        ));
    }
    out
}

impl Scene {
    fn item(
        &mut self,
        rect: Bounds,
        name: impl Into<String>,
        style: Style,
        click: Click,
    ) -> &mut BlockArt {
        self.items.push(Item {
            rect,
            name: name.into(),
            style,
            click,
            body: BlockArt::default(),
            drag: None,
        });
        &mut self.items.last_mut().unwrap().body
    }
    fn button(&mut self, rect: Bounds, label: &str, style: Style, click: Click) {
        let color = match style {
            Primary | Danger => INK,
            Flat => YELLOW,
            _ => TEXT,
        };
        self.item(rect, label, style, click).mid(
            [5, 0, rect[2] - 10, rect[3]],
            Bold,
            15,
            color,
            label,
        );
    }
    fn icon(&mut self, rect: Bounds, name: &str, icon: Mark, style: Style, click: Click) {
        let c = if style == Flat { DIM } else { TEXT };
        self.item(rect, name, style, click).icon(
            (rect[2] - 18) / 2,
            (rect[3] - 18) / 2,
            18,
            icon,
            c,
        );
    }
    fn labeled(&mut self, b: Bounds, icon: Mark, label: &str, style: Style, click: Click) {
        let c = match style {
            Primary | Danger => INK,
            Flat => YELLOW,
            _ => TEXT,
        };
        let body = self.item(b, label, style, click);
        body.icon(13, (b[3] - 17) / 2, 17, icon, c);
        body.text([40, 0, b[2] - 46, b[3]], Bold, 15, c, label);
    }
    fn frame(&mut self, state: &State) {
        let v = &state.view;
        self.base.art.push(Art::Wordmark(23, 10));
        if state.dialog.is_none() && state.page != Welcome {
            for (x, w, title, page, active) in [
                (
                    226,
                    98,
                    "Overview",
                    Dash,
                    !matches!(state.page, Settings | Rules | Checks | History | Export),
                ),
                (
                    338,
                    86,
                    "History",
                    History,
                    matches!(state.page, History | Export),
                ),
                (
                    438,
                    86,
                    "Settings",
                    Settings,
                    matches!(state.page, Settings | Rules | Checks),
                ),
            ] {
                self.item([x, 6, w, 48], title, Nav(active), Go(page)).mid(
                    [0, 0, w, 44],
                    Bold,
                    15,
                    if active { YELLOW } else { DIM },
                    title,
                );
            }
        }
        self.icon([666, 9, 36, 38], "Minimize", Mark::Min, Flat, Minimize);
        self.icon(
            [704, 9, 36, 38],
            if v.demo {
                "Close preview"
            } else {
                "Close to tray"
            },
            Mark::Close,
            Close,
            Hide,
        );
        self.base.fill([1, 584, W - 2, 1], LINE);
        let c = if state.note.is_some() { YELLOW } else { DIM };
        let foot = state.note.clone().unwrap_or_else(|| {
            v.facts
                .device_name()
                .unwrap_or("NetBruh for Windows")
                .to_string()
        });
        self.base.icon(
            23,
            598,
            15,
            if state.note.is_some() {
                Mark::Bolt
            } else {
                Mark::Wifi
            },
            c,
        );
        self.base.text([47, 586, 463, 37], Normal, 13, c, foot);
        if v.demo {
            if state.dialog.is_none() {
                let b = self.item(
                    [500, 589, 134, 31],
                    "Offline preview · choose a sample",
                    Flat,
                    Go(Samples),
                );
                b.text([5, 0, 110, 31], Code, 13, YELLOW, "OFFLINE PREVIEW");
                b.icon(117, 9, 13, Mark::Up, YELLOW);
            } else {
                self.base
                    .right([492, 586, 137, 37], Code, 13, YELLOW, "OFFLINE PREVIEW");
            }
        } else if v.book.policy.armed && state.page != Dash && state.dialog.is_none() {
            self.button(
                [537, 589, 95, 31],
                "Pause",
                Flat,
                state.edit(Change::Pause, None),
            );
        }
        self.base
            .right([635, 586, 98, 37], Mono, 13, DIM, "v0.1 / DEV");
    }
    fn heading(&mut self, title: &str, subtitle: impl Into<String>) {
        self.icon([23, 76, 35, 35], "Back", Mark::Back, Outline, Return);
        self.base.text([72, 68, 652, 48], Heavy, 28, TEXT, title);
        self.base
            .text([24, 116, 708, 30], Normal, 15, DIM, subtitle);
    }
    fn pager(&mut self, offset: usize, total: usize, per: usize, x: i32, y: i32) -> usize {
        let first = offset.min(total.saturating_sub(1) / per * per);
        if total > per {
            self.pages = Some((first, total, per));
            if first > 0 {
                self.icon(
                    [x, y, 30, 30],
                    "Previous",
                    Mark::Up,
                    Outline,
                    Jump(first - per),
                );
            }
            self.base.mid(
                [x + 33, y, 82, 30],
                Mono,
                13,
                DIM,
                format!("{}–{} / {}", first + 1, total.min(first + per), total),
            );
            if first + per < total {
                self.icon(
                    [x + 118, y, 30, 30],
                    "Next",
                    Mark::Down,
                    Outline,
                    Jump(first + per),
                );
            }
        }
        first
    }
    fn confirmation(&mut self, d: &Dialog) {
        self.base.fill([24, 87, 708, 462], PANEL);
        self.base
            .fill([24, 87, 708, 5], if d.danger { RED } else { YELLOW });
        self.base.text(
            [60, 122, 631, 30],
            Code,
            14,
            if d.danger { RED } else { YELLOW },
            "REVIEW CHANGE",
        );
        self.base
            .text([60, 158, 630, 56], Heavy, 30, TEXT, &d.title);
        self.base.para([60, 234, 626, 206], 17, TEXT, &d.body);
        self.button([60, 464, 143, 48], "Cancel", Outline, Reject);
        self.button(
            [456, 464, 235, 48],
            &d.label,
            if d.danger { Danger } else { Primary },
            d.action.clone(),
        );
    }
    fn hero(&mut self, kicker: &str, title: &str, subtitle: &str, mark: Mark) {
        self.base.art.push(Art::Hero([24, 66, 708, 184]));
        self.base.icon(49, 94, 19, mark, INK);
        self.base.text([78, 88, 356, 30], Code, 15, INK, kicker);
        let size = match title.chars().count() {
            0..=11 => 54,
            12..=17 => 40,
            _ => 30,
        };
        self.base.text([47, 116, 406, 70], Heavy, size, INK, title);
        self.base.text([51, 189, 395, 36], Bold, 16, INK, subtitle);
    }
    fn dashboard(&mut self, s: &State) {
        let v = &s.view;
        let p = &v.book.policy;
        let f = &v.facts;
        let q = v.queue();
        let active = f.link == Link::Joined;
        let pending = v.book.ledger.pending.and_then(|id| p.row(id));
        let status = if let Some(row) = pending.filter(|_| v.status == Status::Joining) {
            format!("Trying {}", row.name())
        } else if v.status == Status::Unresolved {
            "Previous request still unresolved".into()
        } else if f.link == Link::Unavailable {
            if v.status == Status::Store {
                "Can’t open private settings".into()
            } else if p.adapter.is_none() {
                "Choose your Wi-Fi adapter".into()
            } else {
                "Can’t read Wi-Fi details".into()
            }
        } else if active && f.portal {
            "Sign-in may be required".into()
        } else if let Some((when, k)) = v
            .checked
            .filter(|(when, _)| active && v.time.awake.saturating_sub(*when) <= 132)
        {
            format!(
                "{}   ·   {}",
                k.text(),
                age(v.time.awake.saturating_sub(when))
            )
        } else if active {
            "Wi-Fi connected   ·   Internet unchecked".into()
        } else {
            v.status.text().into()
        };
        let kick = match f.link {
            Link::Joined => {
                let cost = f.current.as_ref().map(|k| f.cost(k)).unwrap_or_default();
                match cost {
                    Cost::Free => format!("CONNECTED   /   {}% SIGNAL", f.signal),
                    _ => format!("CONNECTED   /   {}", cost.label().to_uppercase()),
                }
            }
            Link::Changing => "WI-FI   /   JOINING".into(),
            Link::Unavailable => "WI-FI   /   STATUS UNKNOWN".into(),
            _ => "WI-FI   /   DISCONNECTED".into(),
        };
        if v.status == Status::Store {
            self.hero(
                "RECOVERY   /   STOPPED",
                "Settings error",
                "Can’t safely load or save private settings.",
                Mark::Alert,
            );
            self.base.text(
                [25, 284, 696, 42],
                Bold,
                21,
                TEXT,
                "Your Windows profiles are unchanged",
            );
            self.base.para([27,338,675,106],16,DIM,"NetBruh stopped automatic recovery. Check that your Windows account can access its local app data and that there’s free space, then reopen the app. Keep your existing files so your saved order can be recovered.");
            self.button([25, 507, 194, 44], "Exit NetBruh", Primary, Quit);
            return;
        }
        self.hero(
            &kick,
            &label(f),
            &status,
            if active { Mark::Wifi } else { Mark::Alert },
        );
        self.base.fill([24, 250, 708, 51], PANEL);
        if let Some(counts) = f.counts(v.time.awake) {
            for (i, name) in ["Nearby", "Saved here", "Open", "Can try"]
                .iter()
                .enumerate()
            {
                let x = [44, 160, 309, 413][i];
                let shift = if counts[i] > 9 { 38 } else { 24 };
                self.base
                    .text([x, 250, 47, 50], Code, 21, TEXT, counts[i].to_string());
                self.base
                    .text([x + shift, 250, 90, 50], Normal, 14, DIM, *name);
            }
        } else {
            self.base.text(
                [44, 250, 474, 50],
                Normal,
                14,
                DIM,
                f.issue
                    .unwrap_or("Nearby unknown. Refresh to check the recovery order."),
            );
        }
        if p.adapter.is_some() {
            self.refresh_button(v, [526, 259, 193, 33]);
        }
        self.base
            .text([24, 316, 200, 39], Bold, 21, TEXT, "Recovery order");
        let start = self.pager(s.offset, p.rows.len(), 4, 220, 320);
        if (1..=4).contains(&p.rows.len()) {
            self.labeled([298, 318, 83, 34], Mark::Plus, "Add", Flat, Go(Add));
        }
        if !p.rows.is_empty() {
            self.labeled([387, 318, 79, 34], Mark::Edit, "Edit", Flat, Go(Order));
        }
        if p.rows.is_empty() {
            let setup = p.adapter.is_none();
            self.base.fill([24, 362, 708, 200], PANEL);
            self.base.text(
                [46, 383, 658, 35],
                Bold,
                20,
                TEXT,
                if setup {
                    "Choose your Wi-Fi adapter"
                } else {
                    "Pick your first network"
                },
            );
            self.base.para([46,426,624,59],16,DIM,if setup{"Use one physical adapter for your recovery order. You can review Windows access before approving networks."}else{"Add the Wi-Fi you’re using. Join each backup in Windows once to approve it here. Recovery stays off until you turn it on."});
            if v.status == Status::Unresolved {
                self.button(
                    [46, 497, 223, 43],
                    "Review request",
                    Primary,
                    review_request(),
                );
                self.button([286, 497, 175, 43], "Wi-Fi settings", Outline, WifiSettings);
            } else if setup {
                self.labeled(
                    [46, 497, 223, 43],
                    Mark::Wifi,
                    "Choose an adapter",
                    Primary,
                    Begin(false),
                );
            } else if f.can_witness().is_some() {
                self.labeled(
                    [46, 497, 223, 43],
                    Mark::Plus,
                    "Add current Wi-Fi",
                    Primary,
                    Go(Add),
                );
                self.button([286, 497, 175, 43], "Wi-Fi settings", Outline, WifiSettings);
            } else {
                self.labeled(
                    [46, 497, 223, 43],
                    Mark::Wifi,
                    "Connect in Windows",
                    Primary,
                    WifiSettings,
                );
                self.button([286, 497, 175, 43], "Review adapter", Outline, Go(Adapters));
            }
            return;
        }
        for (i, row) in p.rows.iter().enumerate().skip(start).take(4) {
            let current = f.current.as_ref() == Some(&row.key);
            let reason = row_state(&q, row);
            let name = row.name();
            let signal = if f.fresh(v.time.awake) {
                f.nearby
                    .iter()
                    .find(|n| n.choice == row.key.choice)
                    .map_or(0, |n| n.signal)
            } else {
                0
            };
            let body = self.item(
                [24, 360 + ((i - start) * 51) as i32, 440, 50],
                format!("{}. {name}, {reason}", i + 1),
                if current { Accent } else { Style::Row },
                Go(Details(row.id)),
            );
            let ink = if current { YELLOW } else { TEXT };
            body.text(
                [15, 0, 30, 50],
                Code,
                14,
                if current { YELLOW } else { DIM },
                format!("{:02}", i + 1),
            );
            body.icon(
                52,
                16,
                18,
                Mark::Bars(if current { f.signal } else { signal }),
                ink,
            );
            body.text([86, 0, 165, 50], Bold, 16, TEXT, &name);
            body.right(
                [251, 0, 150, 50],
                Bold,
                14,
                if current { YELLOW } else { DIM },
                &reason,
            );
            body.icon(411, 17, 15, Mark::Forward, DIM);
        }
        if p.rows.len() == 1 && v.book.ledger.pending.is_none() && f.issue.is_none() {
            let add = f
                .can_witness()
                .filter(|k| *k != &p.rows[0].key || p.rows[0].retired);
            let (title, note, click) = if let Some(k) = add {
                (
                    format!("Approve {}", k.choice.label()),
                    "Add this connection to your order.",
                    Go(Add),
                )
            } else if v.demo {
                (
                    "Choose a backup".to_owned(),
                    "Switch sample Wi-Fi, then approve it here.",
                    WifiSettings,
                )
            } else {
                (
                    "Choose a backup".to_owned(),
                    "Join another Wi-Fi in Windows, then approve it.",
                    WifiSettings,
                )
            };
            let body = self.item(
                [24, 423, 440, 76],
                format!("{title}. {note}"),
                Outline,
                click,
            );
            body.icon(18, 28, 20, Mark::Plus, YELLOW);
            body.text([52, 8, 345, 28], Bold, 16, TEXT, title);
            body.text([52, 36, 353, 29], Normal, 14, DIM, note);
            body.icon(411, 30, 15, Mark::Forward, DIM);
        }
        self.recovery(s);
    }
    fn refresh_button(&mut self, v: &View, r: Bounds) {
        let left = v.scan_after.saturating_sub(v.time.awake);
        if left > 0 || v.scanning {
            self.base.right(
                r,
                Mono,
                13,
                DIM,
                if v.scanning {
                    "Scanning…".into()
                } else {
                    format!("Refresh in {left}s")
                },
            );
        } else {
            let title = if let Some(at) = v.facts.scanned.filter(|_| v.facts.fresh(v.time.awake)) {
                format!("Refresh · {}", age(v.time.awake.saturating_sub(at)))
            } else {
                "Refresh nearby".into()
            };
            self.labeled(
                r,
                Mark::Refresh,
                &title,
                Muted,
                Apply(Action::Refresh, None),
            );
        }
    }
    fn recovery(&mut self, s: &State) {
        let v = &s.view;
        let p = &v.book.policy;
        let q = v.queue();
        let count = q.counts().1;
        let ready = if !v.facts.fresh(v.time.awake) {
            "Backup count unknown".into()
        } else if p.hosts.is_some()
            && !p.rows.iter().any(|r| {
                r.enabled
                    && !r.retired
                    && r.calibrated(v.time.utc)
                    && !v
                        .facts
                        .current
                        .as_ref()
                        .is_some_and(|k| k.choice == r.key.choice)
            })
        {
            "No tested backup".into()
        } else {
            match count {
                0 => "No backups ready".into(),
                1 => "1 backup ready".into(),
                _ => format!("{count} backups ready"),
            }
        };
        let armed = p.armed;
        self.base.fill([487, 324, 245, 238], PANEL);
        self.base.icon(
            504,
            343,
            19,
            if armed { Mark::Bolt } else { Mark::Pause },
            if armed { YELLOW } else { DIM },
        );
        self.base.text(
            [531, 337, 188, 31],
            Bold,
            18,
            TEXT,
            if armed { "Recovery on" } else { "Recovery off" },
        );
        let outside = v.facts.link == Link::Joined && p.current(&v.facts).is_none();
        let right = if v.status == Status::Unresolved {
            "Request unresolved".into()
        } else if outside && !armed {
            "Outside your order".into()
        } else if armed {
            match v.status {
                Status::Healthy | Status::Idle | Status::Limited => ready,
                Status::Joining => v.book.ledger.pending.map_or_else(
                    || v.status.text().into(),
                    |id| format!("Choice {} of {}", p.rank(id), p.rows.len()),
                ),
                Status::Waiting => q.next().map_or("Waiting for Windows".into(), |r| {
                    format!("Next up   →   {}", r.name())
                }),
                Status::Portal => "Waiting for you".into(),
                Status::Unavailable => "Recovery on hold".into(),
                Status::NeedConsent => "Needs your approval".into(),
                Status::Ambiguous => "Review the dropped link".into(),
                _ => v.status.text().into(),
            }
        } else if let Some(issue) = v.facts.issue {
            issue.into()
        } else if p.rows.is_empty() {
            "Add a saved network to start.".into()
        } else {
            ready
        };
        self.base.para([507, 379, 208, 44], 15, DIM, right);
        let next = if v.status == Status::Unresolved {
            "Check Windows Wi-Fi".into()
        } else if v.status == Status::Outside || (outside && !armed) {
            "Observing only".into()
        } else if !armed {
            q.next().map_or_else(
                || "Review your order".into(),
                |r| format!("Would try   →   {}", r.name()),
            )
        } else if let Some(due) = v.until.filter(|_| {
            matches!(
                v.status,
                Status::Waiting
                    | Status::Backoff
                    | Status::Miss
                    | Status::Joining
                    | Status::Settling
                    | Status::Addressing
                    | Status::Late
            )
        }) {
            format!("Recheck in {}s", due.saturating_sub(v.time.awake))
        } else if let Some(r) = q.next() {
            format!(
                "{}   →   {}",
                if v.status == Status::Portal {
                    "Available"
                } else {
                    "Next up"
                },
                r.name()
            )
        } else if p.rows.len() == 1 && p.current(&v.facts).is_some() {
            "Reconnect on return".into()
        } else if !v.facts.fresh(v.time.awake) {
            "Refresh for a preview".into()
        } else {
            "Nothing to try yet".into()
        };
        self.base.text([507, 415, 205, 26], Bold, 15, TEXT, next);
        let primary = [506, 454, 207, 43];
        let other = [506, 505, 207, 39];
        if armed {
            self.labeled(
                primary,
                Mark::Pause,
                "Pause recovery",
                Primary,
                s.edit(Change::Pause, None),
            );
        } else if v.status == Status::Unresolved {
            self.labeled(primary, Mark::Wifi, "Wi-Fi settings", Primary, WifiSettings);
        } else {
            self.labeled(primary, Mark::Play, "Turn on recovery", Primary, AskArm);
        }
        if let Some(offer) = v
            .offer
            .filter(|o| q.next().is_some_and(|r| r.id == o.target))
        {
            let Some(target) = p.row(offer.target) else {
                return;
            };
            let name = target.name();
            let note = if v.demo {
                "This changes the sample connection only. Your Windows connection stays untouched."
            } else {
                "This can interrupt the current connection and transfers. Only this backup can be requested. A changed offer requires new confirmation."
            };
            self.button(
                other,
                &format!("Try {name} now"),
                Outline,
                confirm(
                    format!("Try {name} once?"),
                    format!(
                        "Choice {:02}    /    {}    /    {}\n\n{note}",
                        p.rank(target.id),
                        target.key.choice.security(),
                        v.facts.cost(&target.key).label()
                    ),
                    "Try once",
                    false,
                    Apply(Action::Try(offer), Some(Dash)),
                ),
            );
        } else if v.status == Status::Ambiguous {
            self.button(other, "Review retry", Outline, AskArm);
        } else if matches!(v.status, Status::NeedCheck | Status::NeedConsent) {
            if let Some(r) = p.current(&v.facts).filter(|r| q.permits(r, false).is_err()) {
                self.button(other, "Review permissions", Outline, Go(Details(r.id)));
            } else {
                self.button(other, "Review checks", Outline, Go(Checks));
            }
        } else if v.book.ledger.pending.is_some() && v.status == Status::Unresolved {
            self.button(other, "Review request", Outline, review_request());
        } else if v.facts.issue.is_some() {
            self.button(other, "Review adapter", Outline, Go(Adapters));
        } else {
            self.labeled(
                other,
                Mark::Play,
                "Preview an outage",
                Outline,
                Go(Rehearse),
            );
        }
    }

    fn sample_wifi(&mut self, s: &State) {
        self.heading("Sample Wi-Fi","Choose a fictional network to use in the preview. Your Windows connection stays untouched.");
        let f = &s.view.facts;
        if f.profiles.is_empty() {
            self.base.para(
                [27, 199, 668, 70],
                17,
                TEXT,
                "Choose a sample adapter and allow sample access to see the available networks.",
            );
            self.button(
                [25, 504, 238, 44],
                "Review sample adapter",
                Primary,
                Go(Adapters),
            );
            return;
        }
        for (i, profile) in f.profiles.iter().enumerate().take(4) {
            let name = String::from_utf16_lossy(&profile.name);
            let current = f
                .current
                .as_ref()
                .is_some_and(|k| k.profile == profile.name);
            let class = if current { Accent } else { Style::Row };
            let note = if current {
                "Connected"
            } else {
                profile.cost.label()
            };
            let body = self.item(
                [24, 162 + 75 * i as i32, 708, 70],
                format!("{name}. {note}. Use this sample."),
                class,
                Apply(Action::SampleJoin(i), Some(Dash)),
            );
            body.icon(16, 25, 20, Mark::Wifi, if current { YELLOW } else { TEXT });
            body.text([54, 0, 356, 69], Bold, 17, TEXT, name);
            body.right(
                [419, 0, 231, 69],
                Normal,
                15,
                if current { YELLOW } else { DIM },
                note,
            );
            body.icon(674, 27, 15, Mark::Forward, DIM);
        }
        self.button([24, 507, 134, 44], "Cancel", Outline, Go(Dash));
        self.base.right(
            [172, 505, 555, 48],
            Normal,
            14,
            DIM,
            "You can approve the new sample connection from Overview.",
        );
    }
    fn samples(&mut self) {
        self.heading(
            "Offline preview",
            "These examples use fictional data. Choosing one resets changes in this preview.",
        );
        for (i, (title, note)) in [
            (
                "Ready to go",
                "Cedar is connected, Annex is ready and two other choices need permission.",
            ),
            (
                "First launch",
                "Walk through setup with a sample Wi-Fi adapter.",
            ),
            (
                "No approved networks",
                "A saved connection is available to add.",
            ),
            (
                "Wi-Fi dropped",
                "See the waiting state while Windows has a chance to reconnect.",
            ),
            (
                "Sign-in required",
                "The current network is held. Review a named alternative without switching.",
            ),
            (
                "Location access unavailable",
                "Nearby counts are unknown. Your order remains available offline.",
            ),
        ]
        .iter()
        .enumerate()
        {
            self.jump(154 + 68 * i as i32, title, note, Sample(i));
        }
    }
    fn welcome(&mut self, s: &State) {
        self.hero(
            "01   /   GET STARTED",
            "NetBruh",
            "Your Wi-Fi backups, in your order.",
            Mark::Bolt,
        );
        self.base.text(
            [27, 270, 675, 39],
            Bold,
            22,
            TEXT,
            "Choose what happens when Wi-Fi drops",
        );
        self.base.para([28,319,664,75],16,DIM,"Approve saved networks while you’re connected. NetBruh can try the next one while your PC is awake and signed in, even when locked. Windows may ask for location access to show nearby Wi-Fi.");
        self.toggle(
            400,
            "Start NetBruh when I sign in",
            "Launch in the tray. Automatic recovery stays off until you turn it on.",
            s.startup_on,
            FlipWelcome,
        );
        self.button(
            [26, 508, 255, 46],
            "Continue without access",
            Outline,
            Begin(true),
        );
        self.labeled(
            [499, 508, 231, 46],
            Mark::Wifi,
            "Choose Wi-Fi adapter",
            Primary,
            Begin(false),
        );
    }
    fn adapters(&mut self, s: &State) {
        let v = &s.view;
        self.heading(
            "Wi-Fi adapter",
            "Choose one physical adapter. Recovery never changes Windows’ Wi-Fi priorities.",
        );
        self.base.para([25,155,677,54],15,DIM,v.facts.issue.unwrap_or("Nearby Wi-Fi requires location access on some versions of Windows. You can continue without access and review your saved order offline."));
        let start = self.pager(s.offset, v.facts.devices.len(), 4, 584, 73);
        if v.facts.devices.is_empty() {
            self.base.text(
                [26, 244, 677, 38],
                Bold,
                18,
                TEXT,
                "No physical Wi-Fi adapter to show yet",
            );
            self.base.para([26,289,640,70],15,DIM,"Make sure your adapter is available. Use Refresh to let Windows list the adapters.");
        }
        for (i, d) in v.facts.devices.iter().enumerate().skip(start).take(4) {
            let selected = Some(d.id) == v.book.policy.adapter;
            let change = s.edit(Change::Use(d.id), Some(Dash));
            let click = if selected {
                Go(Dash)
            } else if v.book.policy.adapter.is_some() {
                confirm("Change Wi-Fi adapter?","This pauses recovery and removes approvals for the previous adapter. Windows profiles stay in place.","Change adapter",true,change)
            } else {
                change
            };
            let body = self.item(
                [24, 223 + (i - start) as i32 * 58, 708, 55],
                &d.name,
                if selected { Accent } else { Tile },
                click,
            );
            body.icon(20, 17, 21, Mark::Wifi, YELLOW);
            body.text([59, 0, 545, 54], Bold, 16, TEXT, &d.name);
            body.right(
                [597, 0, 91, 54],
                Code,
                13,
                YELLOW,
                if selected { "SELECTED" } else { "CHOOSE" },
            );
        }
        let location = !v.demo || v.facts.issue.is_some();
        if location {
            self.button(
                [24, 505, 206, 44],
                if v.demo {
                    "Restore sample access"
                } else {
                    "Location settings"
                },
                Outline,
                LocationSettings,
            );
        }
        self.button(
            [if location { 246 } else { 24 }, 505, 199, 44],
            "Continue offline",
            Outline,
            Go(Dash),
        );
        self.labeled(
            [556, 505, 176, 44],
            Mark::Refresh,
            "Refresh",
            Primary,
            Apply(Action::Discover, None),
        );
    }
    fn add(&mut self, s: &State) {
        let v = &s.view;
        let p = &v.book.policy;
        let f = &v.facts;
        self.heading(
            "Add current Wi-Fi",
            "Join a saved network in Windows first. NetBruh never needs your Wi-Fi password.",
        );
        self.base.fill([24, 161, 708, 132], PANEL);
        self.base
            .text([45, 172, 398, 40], Heavy, 23, TEXT, label(f));
        let mut caption = "Use Windows to join a saved personal network.".to_owned();
        let mut add = None;
        if let Some(k) = f.can_witness() {
            caption = format!(
                "{}   /   {}   /   Profile {}",
                k.choice.security(),
                f.cost(k).label(),
                k.name()
            );
            if p.rows.iter().any(|r| &r.key == k && !r.retired) {
                self.base.right(
                    [478, 188, 228, 40],
                    Code,
                    14,
                    YELLOW,
                    "ALREADY IN YOUR ORDER",
                );
            } else {
                add=Some(confirm(format!("Approve {}?",k.choice.label()),
                    format!("Save this {} profile for this adapter. Review data and open network permissions separately.\n\nA replacement with identical details can look the same while NetBruh is closed. You can forget approval at any time.",k.choice.security()),
                    "Save approval",false,s.edit(Change::Add(k.clone()),Some(Dash))));
            }
        }
        self.base.text([46, 224, 635, 47], Normal, 16, DIM, caption);
        if let Some(click) = add {
            self.labeled(
                [501, 179, 209, 43],
                Mark::Plus,
                "Review approval",
                Primary,
                click,
            );
        }
        self.base
            .text([24, 308, 550, 37], Bold, 18, TEXT, "Other saved profiles");
        let others: Vec<_> = f
            .profiles
            .iter()
            .filter(|r| {
                !p.rows.iter().any(|k| k.key.profile == r.name)
                    && !f.current.as_ref().is_some_and(|k| k.profile == r.name)
            })
            .collect();
        let start = self.pager(s.offset, others.len(), 3, 584, 310);
        for (i, profile) in others.iter().enumerate().skip(start).take(3) {
            let y = 356 + (i - start) as i32 * 43;
            self.base.text(
                [26, y, 418, 42],
                Normal,
                15,
                TEXT,
                clean(&String::from_utf16_lossy(&profile.name)),
            );
            self.base.right(
                [443, y, 284, 42],
                Normal,
                15,
                DIM,
                if profile.scope & 1 != 0 {
                    "Managed profile"
                } else {
                    "Join once in Windows"
                },
            );
            self.base.fill([25, y + 42, 706, 1], LINE);
        }
        if others.is_empty() {
            self.base.text(
                [26, 355, 639, 52],
                Normal,
                16,
                DIM,
                "No other unapproved profiles to show.",
            );
        }
        self.button([24, 510, 187, 42], "Wi-Fi settings", Outline, WifiSettings);
        self.refresh_button(v, [526, 515, 201, 35]);
    }
    fn order(&mut self, s: &State) {
        let mut policy = s.view.book.policy.clone();
        policy.rows = s
            .draft
            .iter()
            .filter_map(|id| policy.row(*id).cloned())
            .collect();
        let q = Queue {
            policy: &policy,
            ..s.view.queue()
        };
        self.heading("Recovery order","Drag a row or use the arrows. Saving changes future attempts and keeps your current Wi-Fi.");
        self.labeled(
            [552, 72, 180, 39],
            Mark::Plus,
            "Add network",
            Outline,
            Go(Add),
        );
        let start = self.pager(s.offset, policy.rows.len(), 5, 584, 457);
        for (i, r) in policy.rows.iter().enumerate().skip(start).take(5) {
            let y = 160 + 59 * (i - start) as i32;
            let reason = row_state(&q, r);
            let label = format!(
                "{}, position {} of {}, {}",
                r.name(),
                i + 1,
                policy.rows.len(),
                reason
            );
            let body = self.item([24, y, 592, 54], label, Tile, Go(Details(r.id)));
            body.icon(13, 19, 16, Mark::Grip, DIM);
            body.text([48, 0, 38, 53], Code, 16, YELLOW, format!("{:02}", i + 1));
            body.text([92, 0, 272, 53], Bold, 17, TEXT, r.name());
            body.right([373, 0, 190, 53], Normal, 15, DIM, reason);
            body.icon(568, 20, 14, Mark::Forward, DIM);
            self.items.last_mut().unwrap().drag = Some(i);
            if i > 0 {
                self.icon(
                    [623, y, 51, 54],
                    &format!("Move {} up", r.name()),
                    Mark::Up,
                    Outline,
                    Move(i, -1),
                );
            }
            if i + 1 < policy.rows.len() {
                self.icon(
                    [681, y, 51, 54],
                    &format!("Move {} down", r.name()),
                    Mark::Down,
                    Outline,
                    Move(i, 1),
                );
            }
        }
        self.base.text(
            [25, 460, 544, 26],
            Bold,
            15,
            YELLOW,
            q.next()
                .map_or("No eligible backup in this snapshot".into(), |r| {
                    format!("Next eligible backup   →   {}", r.name())
                }),
        );
        self.button([24, 510, 121, 44], "Cancel", Outline, Go(Dash));
        self.button([529, 510, 203, 44], "Save order", Primary, Save);
    }
    fn toggle(&mut self, y: i32, title: &str, note: &str, on: bool, click: Click) {
        let body = self.item(
            [24, y, 708, 68],
            format!("{title}, {}. {note}", if on { "on" } else { "off" }),
            Style::Row,
            click,
        );
        body.text([3, 5, 604, 27], Bold, 16, TEXT, title);
        body.text([3, 31, 623, 27], Normal, 14, DIM, note);
        body.art.push(Art::Switch(665, 23, on));
    }
    fn jump(&mut self, y: i32, title: &str, note: &str, click: Click) {
        let body = self.item(
            [24, y, 708, 68],
            format!("{title}. {note}"),
            Style::Row,
            click,
        );
        body.text([3, 5, 624, 27], Bold, 16, TEXT, title);
        body.text([3, 31, 656, 27], Normal, 14, DIM, note);
        body.icon(681, 24, 19, Mark::Forward, DIM);
    }
    fn details(&mut self, s: &State, id: Id) {
        let v = &s.view;
        let p = &v.book.policy;
        let Some(r) = p.row(id) else {
            self.heading("Former choice", "This approval is no longer in your order.");
            return;
        };
        let cost = v.facts.cost(&r.key);
        let reason = row_state(&v.queue(), r);
        let suffix = if reason == cost.label() {
            String::new()
        } else {
            format!("    /    {reason}")
        };
        self.heading(
            &r.name(),
            format!(
                "{}    /    {}    /    Approved {}{suffix}",
                r.key.choice.security(),
                cost.label(),
                age(v.time.utc.saturating_sub(r.witnessed))
            ),
        );
        self.base.text(
            [26, 146, 690, 27],
            Mono,
            14,
            DIM,
            format!(
                "Profile {}   ·   Choice {:02}   ·   {}",
                r.key.name(),
                p.rank(id),
                if p.hosts.is_some() {
                    expiry(r, v.time.utc)
                } else {
                    "Link loss only".into()
                }
            ),
        );
        if !r.retired {
            let update = |k, on| s.edit(Change::Set(k, on), None);
            self.toggle(
                182,
                "Enabled in recovery order",
                "Disable to stop future attempts immediately.",
                r.enabled,
                update(OptionKey::Enabled(id), !r.enabled),
            );
            self.toggle(250,"Allow metered data","Other apps on this PC may use paid data after a switch.",r.metered,
                if r.metered {update(OptionKey::Metered(id),false)}else{confirm("Allow paid data?",format!("All apps on this PC could use paid data on {}. NetBruh does not set a data cap.",r.name()),"Allow metered",false,update(OptionKey::Metered(id),true))});
            self.toggle(318,"Allow unknown cost","Only approve this if you accept possible charges for the whole PC.",r.unknown,
                if r.unknown{update(OptionKey::Unknown(id),false)}else{confirm("Allow unknown cost?","Windows may not be able to classify this connection before a join. Other apps can spend data, too.","Allow unknown cost",false,update(OptionKey::Unknown(id),true))});
            if r.key.choice.needs_open() {
                if p.allow_open || r.open {
                    self.toggle(
                        386,
                        "Approve this open network",
                        "Open networks can be impersonated. Also enable open Wi-Fi in Settings.",
                        r.open,
                        update(OptionKey::AcceptOpen(id), !r.open),
                    );
                } else {
                    self.jump(
                        386,
                        "Review open Wi-Fi rules",
                        "Allow open Wi-Fi in Settings before approving this network.",
                        Go(Rules),
                    );
                }
            }
        } else {
            self.base.para([26,207,658,120],17,DIM,"Windows changed or refused this profile. Join the correct network again in Windows, then approve the current connection.");
            self.button([26, 342, 238, 44], "Review current Wi-Fi", Outline, Go(Add));
        }
        self.labeled([24,510,203,44],Mark::Bin,"Forget approval",Outline,confirm("Forget approval?",
            format!("Remove {} from NetBruh immediately. The Windows profile stays saved. Windows may still finish a pending request.",r.name()),"Forget approval",true,s.edit(Change::Forget(id),Some(Dash))));
        if p.hosts.is_some() && p.current(&v.facts).is_some_and(|k| k.id == id) {
            self.retest(s, id, [475, 510, 257, 44]);
        } else {
            self.button([506, 510, 226, 44], "Wi-Fi settings", Outline, WifiSettings);
        }
    }
    fn preview(&mut self, s: &State) {
        let v = s.frozen.as_ref().unwrap_or(&s.view);
        let mut tried = v.tried.clone();
        tried.extend_from_slice(&s.failed);
        let q = Queue {
            tried: &tried,
            ..v.queue()
        };
        self.heading("Preview an outage",format!("Offline simulation   /   Snapshot at {} UTC   /   Your connection stays untouched.",clock(v.time.utc)));
        self.base.fill([24, 158, 708, 85], YELLOW);
        self.base.text(
            [43, 165, 647, 26],
            Code,
            13,
            INK,
            if s.failed.is_empty() {
                "IF THE CURRENT CONNECTION FAILS"
            } else {
                "IF THAT BACKUP ALSO FAILS"
            },
        );
        let next = q.next();
        self.base.text(
            [43, 191, 650, 40],
            Heavy,
            25,
            INK,
            next.map_or_else(
                || "Wait for an eligible network".into(),
                |r| format!("Try {} next", r.name()),
            ),
        );
        let start = self.pager(s.offset, q.policy.rows.len(), 5, 584, 78);
        for (i, r) in q.policy.rows.iter().enumerate().skip(start).take(5) {
            let y = 253 + 46 * (i - start) as i32;
            let (meaning, col) = if s.failed.contains(&r.key.choice) {
                ("Simulated failure", RED)
            } else if Some(r.id) == next.map(|n| n.id) {
                ("Try next", YELLOW)
            } else {
                match q.backup(r) {
                    Ok(()) => ("Ready after earlier choices", DIM),
                    Err(Block::Current) => ("Current connection set aside", DIM),
                    Err(e) => (e.label(), DIM),
                }
            };
            self.base
                .text([31, y, 48, 46], Code, 15, DIM, format!("{:02}", i + 1));
            self.base.text([82, y, 333, 46], Bold, 16, TEXT, r.name());
            self.base.right([421, y, 293, 46], Bold, 15, col, meaning);
            self.base.fill([24, y + 45, 708, 1], LINE);
        }
        self.button([24, 508, 134, 44], "Close", Outline, Go(Dash));
        self.button([175, 508, 164, 44], "Start over", Outline, Reset);
        if let Some(r) = next {
            self.button(
                [419, 508, 313, 44],
                &format!("What if {} fails?", r.name()),
                Primary,
                Fail(r.key.choice.clone()),
            );
        }
    }

    fn history(&mut self, s: &State) {
        let export = s.page == Export;
        let v = if export {
            s.frozen.as_ref().unwrap_or(&s.view)
        } else {
            &s.view
        };
        self.heading(
            if export { "Redacted copy" } else { "History" },
            if export {
                "Only times, ranks and events will be copied. No network names or addresses."
            } else {
                "Local only   /   Last seven days or 256 events   /   Times in UTC"
            },
        );
        let list = &v.book.history;
        let start = self.pager(s.offset, list.len(), 7, 584, 75);
        if list.is_empty() {
            self.base
                .text([25, 220, 662, 50], Bold, 20, TEXT, "No events yet");
            self.base.para(
                [26, 286, 619, 88],
                16,
                DIM,
                "Changes to your order and recovery attempts will appear here.",
            );
            return;
        }
        for (i, e) in list.iter().rev().enumerate().skip(start).take(7) {
            let y = 156 + 47 * (i - start) as i32;
            self.base
                .text([29, y, 90, 47], Mono, 15, DIM, incident_time(e, v.time.utc));
            self.base.text(
                [123, y, 107, 47],
                Code,
                14,
                if e.rank == 0 { DIM } else { YELLOW },
                rank_text(e),
            );
            self.base
                .text([239, y, 487, 47], Normal, 15, TEXT, e.event.text());
            self.base.fill([24, y + 46, 708, 1], LINE);
        }
        if export {
            self.button([24, 509, 131, 44], "Cancel", Outline, Go(History));
            self.labeled(
                [505, 509, 227, 44],
                Mark::Copy,
                "Copy to clipboard",
                Primary,
                CopyText,
            );
        } else {
            self.labeled([24,509,176,44],Mark::Bin,"Clear history",Outline,confirm("Clear local history?","This removes the visible incident log. Recovery limits, unresolved requests and permissions are preserved.","Clear history",true,s.edit(Change::Clear,None)));
            self.labeled(
                [505, 509, 227, 44],
                Mark::Copy,
                "Preview redacted copy",
                Outline,
                Go(Export),
            );
        }
    }
    fn settings(&mut self, s: &State) {
        let v = &s.view;
        let p = &v.book.policy;
        if s.page == Rules {
            self.heading("Recovery rules","Changes apply immediately. These options can spend data or interrupt an active session.");
            let set = |key, now: bool| s.edit(Change::Set(key, !now), None);
            self.toggle(
                163,
                "Allow open Wi-Fi",
                "Open and Enhanced Open can be impersonated. Approve each one separately.",
                p.allow_open,
                set(OptionKey::Open, p.allow_open),
            );
            self.toggle(
                231,
                "Retry unexplained drops",
                "Wait 30 seconds. This could undo a manual disconnect Windows didn’t identify.",
                p.retry_ambiguous,
                set(OptionKey::Ambiguous, p.retry_ambiguous),
            );
            self.toggle(
                299,
                "Start recovery while disconnected",
                "At sign-in, try eligible Wi-Fi after Windows has had 20 seconds.",
                p.start_offline,
                set(OptionKey::Offline, p.start_offline),
            );
            self.toggle(
                367,
                "Retry the current network when it’s the only choice",
                "After 5 minutes and two complete failed checks. Once per outage.",
                p.retry_alone,
                set(OptionKey::Same, p.retry_alone),
            );
            self.base.para([26,466,663,79],15,DIM,"Each network has its own metered and unknown-cost permissions. Open a row in Overview to change them.");
        } else {
            self.heading(
                "Settings",
                "Per-user settings   /   Windows manages Wi-Fi credentials.",
            );
            if let Some(on) = v.startup {
                self.toggle(
                    155,
                    "Start NetBruh when I sign in",
                    "Launch quietly in the system tray. This does not arm recovery.",
                    on,
                    Apply(Action::Startup(!on), None),
                );
            } else {
                self.base.text(
                    [27, 155, 689, 68],
                    Normal,
                    15,
                    DIM,
                    "Startup unavailable. A different installation may already own the entry.",
                );
            }
            self.jump(
                223,
                "Wi-Fi adapter",
                v.facts.device_name().unwrap_or("Choose a physical adapter"),
                Go(Adapters),
            );
            self.jump(
                291,
                "Internet checks",
                if p.hosts.is_some() {
                    "Verified recovery   /   Two approved destinations"
                } else {
                    "Link loss only   /   No external traffic"
                },
                Go(Checks),
            );
            self.jump(
                359,
                "Recovery rules",
                "Open Wi-Fi, unexplained drops, sign-in and single-network retries",
                Go(Rules),
            );
            if v.demo {
                self.jump(
                    427,
                    "Sample Wi-Fi settings",
                    "Choose another fictional network in this preview",
                    WifiSettings,
                );
            } else {
                self.jump(
                    427,
                    "Windows Wi-Fi settings",
                    "Connect to a network or manage Windows profiles",
                    WifiSettings,
                );
            }
            self.labeled(
                [24, 516, 195, 41],
                Mark::Cross,
                "Exit NetBruh",
                Outline,
                Quit,
            );
        }
    }
    fn checks(&mut self, s: &State) {
        let v = &s.view;
        let p = &v.book.policy;
        self.heading("Internet checks","Optional   /   Only use two independent HTTPS hosts you operate or have permission to use.");
        self.base.para([26,154,681,68],15,DIM,"Every two awake minutes, an approved host receives a random challenge on /netbruh/v1/echo. Operators see your IP address and timing. A second host checks failures. Test both on each Wi-Fi before arming.");
        for (i, name) in ["First hostname", "Second hostname"].iter().enumerate() {
            let y = 233 + i as i32 * 58;
            self.base.text([28, y, 155, 43], Bold, 15, TEXT, *name);
            self.base.fill([190, y, 539, 44], PANEL2);
            self.item(
                [203, y + 10, 512, 25],
                p.hosts.as_ref().map_or("", |h| h[i].as_str()),
                Field,
                Reject,
            );
        }
        self.base.text(
            [26, 358, 692, 30],
            Code,
            14,
            YELLOW,
            if p.hosts.is_some() {
                "VERIFIED MODE"
            } else {
                "LINK LOSS ONLY"
            },
        );
        self.base.para([26,393,664,60],15,DIM,"Changing modes pauses recovery and clears old tests. Link loss only can’t detect an outage while Wi-Fi stays connected.");
        if let Some(r) = p.current(&v.facts).filter(|_| p.hosts.is_some()) {
            self.retest(s, r.id, [476, 449, 256, 39]);
        }
        if p.hosts.is_some() {
            self.button([24,511,207,44],"Use link loss only",Outline,confirm("Switch to link loss only?","This turns off internet checks, clears previous results and pauses recovery. Review and turn recovery on again when ready.","Use link loss only",false,s.edit(Change::Hosts(None),Some(Settings))));
        }
        self.button(
            [491, 511, 241, 44],
            "Review destinations",
            Primary,
            ConfigHosts,
        );
    }
    fn retest(&mut self, s: &State, id: Id, b: Bounds) {
        let v = &s.view;
        let Some(row) = v.book.policy.row(id) else {
            return;
        };
        let hold = if v.probing {
            Some("Checking internet…")
        } else if v.book.ledger.pending.is_some() {
            Some("Wait for Windows to finish")
        } else if v.facts.portal {
            Some("Sign-in may be required")
        } else if !v.facts.addressed {
            Some("Waiting for an IP address")
        } else if let Err(why) = v.queue().permits(row, false) {
            Some(match why {
                Block::Metered => "Checks blocked on metered data",
                Block::Cost => "Checks blocked by unknown cost",
                Block::OpenGlobal => "Open Wi-Fi off",
                Block::OpenRow => "Open Wi-Fi approval needed",
                _ => why.label(),
            })
        } else {
            None
        };
        if let Some(label) = hold {
            self.base.right(b, Bold, 15, DIM, label);
        } else if v.test_after > v.time.awake {
            self.base.right(
                b,
                Mono,
                14,
                DIM,
                format!("Retest in {}s", v.test_after - v.time.awake),
            );
        } else {
            let Some(hosts) = &v.book.policy.hosts else {
                return;
            };
            let detail = if v.demo {
                "Simulate two successful checks. No traffic will be sent."
            } else {
                "Send a fresh challenge to each of these hosts on your current Wi-Fi. Data charges may apply. This check cannot change your connection."
            };
            self.button(
                b,
                "Retest while connected",
                Outline,
                confirm(
                    "Check this connection?",
                    format!("{}\n{}\n\n{detail}", hosts[0], hosts[1]),
                    "Check both hosts",
                    false,
                    Apply(Action::Check(id, v.book.policy.revision), None),
                ),
            );
        }
    }

    fn arm(&mut self, s: &State) {
        let v = &s.view;
        let p = &v.book.policy;
        let q = v.queue();
        let (here, ready) = q.counts();
        self.heading(
            "Turn on recovery",
            if v.demo {
                "Offline preview. This only changes the sample data."
            } else {
                "Automatic joins can interrupt other apps. Pause at any time in the tray."
            },
        );
        self.base.fill([24, 158, 708, 82], PANEL);
        self.base.text(
            [45, 162, 654, 40],
            Bold,
            19,
            TEXT,
            if v.facts.fresh(v.time.awake) {
                format!(
                    "{here} approved here    /    {ready} {} ready",
                    if ready == 1 { "backup" } else { "backups" }
                )
            } else {
                "Nearby unknown    /    Refresh for a current count".into()
            },
        );
        let paid = p
            .rows
            .iter()
            .filter(|r| r.enabled && (r.metered || r.unknown))
            .count();
        self.base.text(
            [46, 202, 661, 26],
            Code,
            14,
            YELLOW,
            format!(
                "{}   /   {paid} DATA EXCEPTIONS",
                if p.hosts.is_some() {
                    "INTERNET CHECKS ON"
                } else {
                    "LINK LOSS ONLY"
                }
            ),
        );
        let mut summary=String::from("NetBruh can request saved profiles while this PC is awake and you’re signed in, including while locked. Windows can make independent choices.");
        if p.hosts.is_some() {
            summary.push_str(
                " After two complete failed checks it may switch away from connected Wi-Fi.",
            );
        } else {
            summary.push_str(" Internet access will stay unchecked.");
        }
        if v.facts.link == Link::Down {
            summary.push_str(" You’re disconnected. Turning this on authorizes an attempt now.");
        }
        if p.retry_ambiguous {
            summary.push_str(" Unexplained disconnects may be retried.");
        }
        if p.start_offline {
            summary.push_str(" Recovery can start disconnected at sign-in.");
        }
        self.base.para([26, 252, 697, 103], 15, DIM, summary);
        let start = self.pager(s.offset, p.rows.len(), 3, 585, 76);
        for (i, r) in p.rows.iter().enumerate().skip(start).take(3) {
            let y = 364 + (i - start) as i32 * 40;
            self.base.text(
                [28, y, 240, 39],
                Bold,
                15,
                TEXT,
                format!("{:02}   {}", i + 1, r.name()),
            );
            self.base
                .text([276, y, 213, 39], Normal, 15, DIM, row_state(&q, r));
            self.base.right(
                [484, y, 240, 39],
                Mono,
                14,
                DIM,
                if p.hosts.is_some() {
                    expiry(r, v.time.utc)
                } else {
                    v.facts.cost(&r.key).label().into()
                },
            );
            self.base.fill([25, y + 39, 704, 1], LINE);
        }
        self.button([24, 513, 130, 43], "Cancel", Outline, Go(Dash));
        self.labeled(
            [508, 513, 224, 43],
            Mark::Play,
            "Turn on recovery",
            Primary,
            s.edit(Change::Arm(v.facts.current.clone()), Some(Dash)),
        );
    }
}
