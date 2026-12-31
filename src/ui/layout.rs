//! Declarative page descriptions shared by the desktop and offline preview.
//! All actionable items become native keyboard-focusable controls.
mod shell;
use super::{
    paint::*,
    preferences::{Preferences, UiSize},
};
use crate::{book::*, engine::*, model::*, view::*};
use std::fmt::{self, Write};
use windows_sys::Win32::Graphics::Gdi::{
    DT_CENTER, DT_RIGHT, DT_SINGLELINE, DT_VCENTER, DT_WORDBREAK,
};
use Click::*;
use Font::*;
use Page::*;
use Style::*;
pub(super) const ORDER_PAGE: usize = 5;

#[derive(Default, Clone)]
pub struct BlockArt {
    pub art: Vec<Art>,
}
impl BlockArt {
    // Keep related values and units in one screen-reader stop without a
    // separate child window for each number, word or typographic treatment.
    fn readout(&mut self, start: usize, bounds: Bounds, label: String) {
        let count = self.art.len() - start;
        self.art
            .insert(start, Art::Readout(bounds, label.into(), count));
    }
    fn text(&mut self, b: Bounds, font: Font, size: i32, c: Color, s: impl Into<Caption>) {
        self.art.push(Art::Text(
            b,
            font,
            size,
            c,
            s.into(),
            DT_SINGLELINE | DT_VCENTER,
        ));
    }
    fn right(&mut self, b: Bounds, font: Font, size: i32, c: Color, s: impl Into<Caption>) {
        self.art.push(Art::Text(
            b,
            font,
            size,
            c,
            s.into(),
            DT_SINGLELINE | DT_VCENTER | DT_RIGHT,
        ));
    }
    fn mid(&mut self, b: Bounds, font: Font, size: i32, c: Color, s: impl Into<Caption>) {
        self.art.push(Art::Text(
            b,
            font,
            size,
            c,
            s.into(),
            DT_SINGLELINE | DT_VCENTER | DT_CENTER,
        ));
    }
    fn para(&mut self, b: Bounds, size: i32, c: Color, s: impl Into<Caption>) {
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
    About,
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
    pub title: Caption,
    pub body: Caption,
    pub label: Caption,
    pub danger: bool,
    pub action: Click,
}
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Section {
    Intro,
    Shortcuts,
    Privacy,
    Terms,
}
#[derive(Clone)]
pub enum Click {
    Go(Page),
    NetworkRow(Id, usize),
    Navigate(Page),
    Discard(Page),
    Fullscreen,
    Size(UiSize),
    ExitOnClose,
    Expand(Section),
    Sidebar,
    Credit,
    OpenLogs,
    AskClear,
    FindProfiles,
    ClearSearch,
    ProfileList,
    Show,
    Return,
    Hide,
    Minimize,
    Quit,
    Reject,
    Confirm(Box<Dialog>),
    Apply(Box<Action>, Option<Page>),
    AskArm,
    Save,
    Move(usize, i32),
    Jump(usize),
    Fail(Id),
    Sample(usize),
    Reset,
    ConfigHosts,
    CopyText,
    WifiSettings,
    LocationSettings,
    Begin(bool),
    FlipWelcome,
}

pub(super) fn apply(action: Action, page: Option<Page>) -> Click {
    Apply(Box::new(action), page)
}

fn confirm(
    title: impl Into<Caption>,
    body: impl Into<Caption>,
    label: &'static str,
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
    Brand,
    Byline,
    Tile,
    Accent,
    Muted,
    Row,
    Field,
    Search,
    Profiles,
}

impl Style {
    pub fn is_edit(self) -> bool {
        matches!(self, Self::Field | Self::Search)
    }
}

pub struct Item {
    pub rect: Bounds,
    pub name: Caption,
    pub style: Style,
    pub click: Click,
    pub start: usize,
}

impl Item {
    pub fn slot(&self) -> Option<usize> {
        match self.click {
            NetworkRow(_, slot) => Some(slot),
            _ => None,
        }
    }
}
#[derive(Default)]
pub struct Scene {
    pub base: BlockArt,
    pub items: Vec<Item>,
    // All control artwork is contiguous, in item order. This also covers
    // controls with no drawn content (native text fields).
    pub controls: BlockArt,
    pub pages: Option<(usize, usize, usize)>,
    // Milliseconds until a visible label can change. Zero means no timer.
    pub next_label: u32,
    // Indices at which the scrolling content begins in the two draw lists.
    pub body_start: (usize, usize),
}

pub struct State {
    pub view: View,
    pub page: Page,
    pub offset: usize,
    pub dialog: Option<Dialog>,
    pub draft: Vec<Id>,
    // While a tile is in the air its proposed position is only a projection.
    // Escape or lost capture can discard this without changing the draft.
    pub dragging: Option<Vec<Id>>,
    pub revision: u64,
    pub frozen: Option<Box<View>>,
    // Only attempts appended past this boundary belong to the rehearsal.
    pub tried_before: usize,
    pub startup_on: bool,
    pub note: Option<String>,
    trail: Vec<Page>,
    pub onboarded: bool,
    pub collapsed: bool,
    pub prefs: Preferences,
    pub about: Option<Section>,
    pub saved: super::profiles::Search,
}

pub(super) fn move_row(rows: &mut [Id], from: usize, to: usize) {
    if from < to {
        rows[from..=to].rotate_left(1);
    } else if from > to {
        rows[to..=from].rotate_right(1);
    }
}

impl State {
    pub fn new(view: View, prefs: Preferences) -> Self {
        let demo = view.demo;
        Self {
            view,
            page: if demo { Dash } else { Welcome },
            offset: 0,
            dialog: None,
            draft: Vec::new(),
            dragging: None,
            revision: 0,
            frozen: None,
            tried_before: 0,
            startup_on: true,
            note: None,
            trail: Vec::new(),
            onboarded: demo,
            collapsed: false,
            prefs,
            about: Some(Section::Intro),
            saved: Default::default(),
        }
    }
    pub fn edit(&self, c: Change, go: Option<Page>) -> Click {
        apply(Action::Edit(self.view.book.policy.revision, c), go)
    }
    pub fn update(&mut self, v: View) {
        let profiles_changed = self.page == Add
            && (v.book.policy.revision != self.view.book.policy.revision
                || v.facts.current != self.view.facts.current
                || v.facts.profiles != self.view.facts.profiles);
        self.view = v;
        self.sync_view(profiles_changed);
    }
    pub fn sync_view(&mut self, profiles_changed: bool) {
        let v = &mut self.view;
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
        if self.page == Add && profiles_changed {
            self.saved.refresh(v, false);
        }
    }
    pub fn order_dirty(&self) -> bool {
        let policy = &self.view.book.policy;
        (self.page == Order || (matches!(self.page, Details(_) | Add) && self.back() == Order))
            && self.revision == policy.revision
            && self
                .draft
                .iter()
                .copied()
                .ne(policy.rows.iter().map(|r| r.id))
    }
    pub fn go(&mut self, page: Page) {
        let old = self.page;
        if page != old {
            if page == Add {
                self.saved.refresh(&self.view, true);
            } else if old == Add {
                self.saved = Default::default();
            }
        }
        let resume = self.back() == Order;
        // A single entry per visited page avoids cycles when switching sections.
        if page == Dash || old == Welcome {
            self.trail.clear();
        } else if let Some(i) = self.trail.iter().position(|p| *p == page) {
            self.trail.truncate(i);
        } else if old != page {
            self.trail.push(old);
        }
        self.page = page;
        self.dialog = None;
        self.offset = 0;
        self.note = None;
        if page == Order
            && resume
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
            self.frozen = Some(Box::new(self.view.clone()));
            self.tried_before = self.view.tried.len();
        } else {
            self.frozen = None;
        }
    }
    pub fn back(&self) -> Page {
        self.trail.last().copied().unwrap_or(Dash)
    }
    pub fn reorder(&mut self, i: usize, j: usize) {
        if self.page != Order || i >= self.draft.len() || j >= self.draft.len() {
            return;
        }
        let id = self.draft[i];
        move_row(&mut self.draft, i, j);
        if !(self.offset..self.offset + ORDER_PAGE).contains(&j) {
            self.offset = (j / ORDER_PAGE) * ORDER_PAGE;
        }
        if !self.order_dirty() {
            self.note = None;
            return;
        }
        if let Some(r) = self.view.book.policy.row(id) {
            self.note = Some(format!(
                "{} · position {} of {}  /  Unsaved order",
                r.name(),
                j + 1,
                self.draft.len()
            ));
        }
    }
    pub fn rail(&self) -> i32 {
        if self.collapsed {
            RAIL
        } else {
            SIDEBAR
        }
    }
    pub fn display<D: super::Driver>(&self, canvas: &Canvas, rail: i32) -> Scene {
        let mut scene = Scene::default();
        self.layout_at::<D>(canvas, rail, &mut scene);
        scene
    }
    pub(super) fn layout_at<D: super::Driver>(
        &self,
        canvas: &Canvas,
        rail: i32,
        scene: &mut Scene,
    ) {
        // During sidebar motion only the geometry changes. Reuse the three
        // display lists while rebuilding labels and positions for this width.
        scene.base.art.clear();
        scene.items.clear();
        scene.controls.art.clear();
        scene.pages = None;
        scene.next_label = 0;
        // Reserve for the common layouts. Larger pages grow on demand.
        let (base, items, controls) = match self.page {
            Dash => (44, 24, 60),
            Order => (22, 34, 70),
            History | Export => (50, 20, 36),
            About | Rehearse => (44, 18, 32),
            _ => (30, 24, 48),
        };
        scene.base.art.reserve_exact(base);
        scene.items.reserve_exact(items);
        scene.controls.art.reserve_exact(controls);
        let available = canvas.width - rail;
        let width = if self.page == Dash {
            available
        } else {
            available.min(1264)
        };
        let left = rail + (available - width) / 2;
        // Align every section to the same top edge. Dialogs stay centered.
        let top = if self.dialog.is_some() {
            (canvas.height - H) / 2
        } else {
            0
        } - 16;
        scene.frame(self, canvas, rail);
        scene.body_start = (scene.base.art.len(), scene.items.len());
        let mut form = true;
        if let Some(d) = &self.dialog {
            form = false;
            scene.confirmation(d, width);
        } else {
            match self.page {
                Samples if D::OFFLINE => scene.samples(),
                SampleWifi if D::OFFLINE => scene.sample_wifi(self),
                Samples | SampleWifi | Dash => {
                    form = false;
                    scene.dashboard(self, width, canvas.height);
                }
                About => {
                    form = false;
                    scene.about(self, width, canvas.height);
                }
                Welcome => scene.welcome(self),
                Adapters => scene.adapters(self),
                Order => scene.order(self),
                Details(id) => scene.details(self, id),
                Rehearse => scene.preview(self),
                History | Export => scene.history(self, canvas.height),
                Settings | Rules => scene.settings(self, canvas.full),
                Checks => scene.checks(self),
                Arm => scene.arm(self),
                Add => {
                    form = false;
                    scene.add(self, width, canvas.height);
                }
            }
        }
        if !D::OFFLINE && self.dialog.is_none() {
            // These pages show the eligibility of approved networks. Losing
            // scan evidence or a calibration can change a row or a count.
            let v = &self.view;
            let p = &v.book.policy;
            if matches!(self.page, Dash | Add | Order | Details(_) | Arm)
                && v.facts.fresh(v.time.awake)
            {
                if let Some(at) = v.facts.scanned {
                    scene.refresh_in(Facts::FRESH_FOR - (v.time.awake - at));
                }
            }
            if p.hosts.is_some() && matches!(self.page, Dash | Order | Details(_) | Arm) {
                for row in &p.rows {
                    if !row.calibrated(v.time.utc) {
                        continue;
                    }
                    let left = row.expires() - v.time.utc;
                    if self.page == Arm || self.page == Details(row.id) {
                        // "Retest in Nd" rounds up.
                        scene.refresh_in(1 + (left - 1) % DAY);
                    } else if row.enabled && !row.retired && matches!(self.page, Dash | Order) {
                        scene.refresh_in(left);
                    }
                }
            }
        }
        if form {
            scene.fit_form(width, canvas.height);
        }
        scene.place(left, top);
    }
}

// Counters and two-digit ranks are shared by labels, tiles and the live
// dashboard. Borrow their digits for the common case.
fn number(n: usize, padded: bool) -> Caption {
    const PAIRS: &str = concat!(
        "0001020304050607080910111213141516171819",
        "2021222324252627282930313233343536373839",
        "4041424344454647484950515253545556575859",
        "6061626364656667686970717273747576777879",
        "8081828384858687888990919293949596979899",
    );
    if n >= 100 {
        return n.to_string().into();
    }
    let first = n * 2 + usize::from(n < 10 && !padded);
    PAIRS[first..n * 2 + 2].into()
}
fn clock(at: u64) -> impl fmt::Display {
    fmt::from_fn(move |f| write!(f, "{:02}:{:02}", (at / 3600) % 24, (at / 60) % 60))
}
fn age(sec: u64) -> impl fmt::Display {
    fmt::from_fn(move |f| match sec {
        0..2 => f.write_str("just now"),
        2..60 => write!(f, "{sec}s ago"),
        60..3600 => write!(f, "{}m ago", sec / 60),
        3600..DAY => write!(f, "{}h ago", sec / 3600),
        _ => write!(f, "{}d ago", sec / DAY),
    })
}
fn expiry(row: &crate::model::Row, utc: u64) -> Caption {
    if !row.calibrated(utc) {
        if row.expires() > 0 {
            "Test expired".into()
        } else {
            "Needs a test".into()
        }
    } else {
        format!("Retest in {}d", (row.expires() - utc).div_ceil(DAY)).into()
    }
}
fn review_request() -> Click {
    confirm("Has Windows settled?","First connect in Windows and confirm no previous request is still running. This clears the hold and keeps recovery paused.","Acknowledge",false,apply(Action::Acknowledge,Some(Dash)))
}

fn wifi_label(v: &View) -> &'static str {
    if v.demo {
        "Sample Wi-Fi"
    } else {
        "Wi-Fi settings"
    }
}
fn label(f: &Facts) -> Caption {
    match f.link {
        Link::Joined => f
            .current
            .as_ref()
            .map(|r| r.choice.label().into())
            .unwrap_or_else(|| "Connected".into()),
        Link::Down => "Disconnected".into(),
        Link::RadioOff => "Wi-Fi off".into(),
        Link::Changing => "Connecting…".into(),
        Link::Unavailable => "No Wi-Fi data".into(),
    }
}
fn row_state(q: &Queue<'_>, r: &crate::model::Row) -> &'static str {
    if r.retired {
        return Block::Confirm.label();
    }
    if !r.enabled {
        return Block::Disabled.label();
    }
    if q.facts.current.as_ref() == Some(&r.key) {
        if q.policy.hosts.is_some() && !r.calibrated(q.time.utc) {
            return "Needs a test";
        }
        return "Connected";
    }
    q.backup(r).err().map_or("Ready", Block::label)
}
fn incident_time(e: &Entry, utc: u64) -> impl fmt::Display + '_ {
    fmt::from_fn(move |f| {
        let days = (utc / DAY).saturating_sub(e.at / DAY);
        if days > 0 {
            write!(f, "-{days}d ")?;
        }
        write!(f, "{}", clock(e.at))
    })
}
fn rank_text(e: &Entry) -> impl fmt::Display + '_ {
    fmt::from_fn(move |f| {
        if e.rank == 0 {
            f.write_str("System")
        } else {
            write!(f, "Choice {:02}", e.rank)
        }
    })
}
pub fn redacted(view: &View) -> String {
    let mut out = String::with_capacity(36 + view.book.history.len() * 60);
    out.push_str(if view.demo {
        "NetBruh / OFFLINE SAMPLE / UTC\r\n"
    } else {
        "NetBruh / Wi-Fi history / UTC\r\n"
    });
    for e in view.book.history.iter().rev() {
        let _ = write!(
            out,
            "{}  {}  {}\r\n",
            incident_time(e, view.time.utc),
            rank_text(e),
            e.event.text()
        );
    }
    out
}

impl Scene {
    fn refresh_in(&mut self, seconds: u64) {
        if seconds == 0 {
            return;
        }
        // Win32 caps SetTimer at a signed 32-bit interval. Very long
        // calibrations are re-evaluated at that boundary.
        let delay = seconds.saturating_mul(1000).min(i32::MAX as u64) as u32;
        if self.next_label == 0 || delay < self.next_label {
            self.next_label = delay;
        }
    }

    pub fn content(&self, i: usize) -> std::ops::Range<usize> {
        let end = self
            .items
            .get(i + 1)
            .map_or(self.controls.art.len(), |item| item.start);
        self.items[i].start..end
    }
    // Geometry and styles have already been checked by render(). A clock
    // update or a new search result generally changes just one or two spots.
    // Fall back to one composed frame for effects or a larger layout change.
    pub fn damage<'a>(&self, old: &Scene, areas: &'a mut [Bounds]) -> Option<&'a [Bounds]> {
        if self.base.art.len() != old.base.art.len() {
            return None;
        }
        let mut n = 0;
        for (a, b) in self.base.art.iter().zip(&old.base.art) {
            if a == b {
                continue;
            }
            match (a, b) {
                (Art::Readout(..), Art::Readout(..)) => continue,
                (Art::Text(r, ..), Art::Text(prev, ..)) if r == prev => {
                    *areas.get_mut(n)? = *r;
                    n += 1;
                }
                _ => return None,
            }
        }
        for (i, (a, b)) in self.items.iter().zip(&old.items).enumerate() {
            if a.slot() != b.slot() {
                return None;
            }
            if self.controls.art[self.content(i)] != old.controls.art[old.content(i)] {
                *areas.get_mut(n)? = a.rect;
                n += 1;
            }
        }
        Some(&areas[..n])
    }

    fn item(
        &mut self,
        rect: Bounds,
        name: impl Into<Caption>,
        style: Style,
        click: Click,
    ) -> &mut BlockArt {
        self.items.push(Item {
            rect,
            name: name.into(),
            style,
            click,
            start: self.controls.art.len(),
        });
        &mut self.controls
    }
    fn button(&mut self, rect: Bounds, label: impl Into<Caption>, style: Style, click: Click) {
        let label = label.into();
        let color = match style {
            Primary | Danger => INK,
            Flat => YELLOW,
            _ => TEXT,
        };
        self.item(rect, label.clone(), style, click).mid(
            [5, 0, rect[2] - 10, rect[3]],
            Bold,
            15,
            color,
            label,
        );
    }
    fn icon(
        &mut self,
        rect: Bounds,
        name: impl Into<Caption>,
        icon: Mark,
        style: Style,
        click: Click,
    ) {
        let c = if style == Flat { DIM } else { TEXT };
        let d = if matches!(icon, Mark::Back) { 21 } else { 18 };
        self.item(rect, name, style, click)
            .icon((rect[2] - d) / 2, (rect[3] - d) / 2, d, icon, c);
    }
    fn labeled(
        &mut self,
        b: Bounds,
        icon: Mark,
        label: impl Into<Caption>,
        style: Style,
        click: Click,
    ) {
        let c = match style {
            Primary | Danger => INK,
            Flat => YELLOW,
            _ => TEXT,
        };
        let label = label.into();
        let body = self.item(b, label.clone(), style, click);
        // Match the visible strokes, not just the glyph em squares.
        let d = match icon {
            Mark::Plus => 21,
            Mark::Pause | Mark::Play => 19,
            _ => 17,
        };
        body.icon((43 - d) / 2, (b[3] - d) / 2, d, icon, c);
        body.text([40, 0, b[2] - 46, b[3]], Bold, 15, c, label);
    }
    fn heading(&mut self, title: impl Into<Caption>, subtitle: impl Into<Caption>) {
        self.icon([23, 76, 35, 35], "Back", Mark::Back, Outline, Return);
        self.base.text([72, 68, 460, 48], Heavy, 28, TEXT, title);
        self.base
            .text([24, 116, 708, 30], Normal, 15, DIM, subtitle);
    }
    fn pager(&mut self, offset: usize, total: usize, per: usize, x: i32, y: i32) -> usize {
        // Dragging to the edge of the order editor can advance a single
        // row. Only resizable tables round down to their new page boundary.
        let first = offset.min(total.saturating_sub(1) / per * per);
        if total > per {
            self.pages = Some((first, total, per));
            if first > 0 {
                self.icon(
                    [x, y, 30, 30],
                    "Previous",
                    Mark::Up,
                    Outline,
                    Jump(first.saturating_sub(per)),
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
    fn confirmation(&mut self, d: &Dialog, width: i32) {
        let color = if d.danger { RED } else { YELLOW };
        let w = (width - 108).min(692);
        let x = (width - w) / 2;
        let lines = d
            .body
            .lines()
            .map(|s| s.chars().count().max(1).div_ceil(62))
            .sum::<usize>() as i32;
        let h = (237 + 26 * lines).clamp(272, 524);
        let y = (H - h) / 2;
        self.base.fill([x, y, w, h], PANEL);
        self.base.fill([x, y, w, 4], color);
        self.base.icon(
            x + 30,
            y + 31,
            18,
            if d.danger { Mark::Alert } else { Mark::Checks },
            color,
        );
        self.base.text(
            [x + 58, y + 25, w - 140, 30],
            Code,
            14,
            color,
            "REVIEW CHANGE",
        );
        self.base
            .art
            .push(Art::Hashes([x + w - 92, y + 35, 62, 9], LINE));
        self.base.text(
            [x + 30, y + 61, w - 60, 45],
            Heavy,
            27,
            TEXT,
            d.title.clone(),
        );
        self.base
            .para([x + 32, y + 124, w - 64, h - 220], 16, TEXT, d.body.clone());
        self.button([x + 32, y + h - 76, 143, 44], "Cancel", Outline, Reject);
        if matches!(&d.action, Apply(a, _) if matches!(**a, Action::Edit(_, Change::ClearToday(_))))
        {
            self.labeled(
                [x + 187, y + h - 76, 179, 44],
                Mark::External,
                "Access all logs",
                Outline,
                OpenLogs,
            );
        }
        self.button(
            [x + w - 254, y + h - 76, 222, 44],
            d.label.clone(),
            if d.danger { Danger } else { Primary },
            d.action.clone(),
        );
    }
    fn hero(
        &mut self,
        bounds: Bounds,
        kicker: impl Into<Caption>,
        title: impl Into<Caption>,
        subtitle: impl Into<Caption>,
        mark: Mark,
    ) {
        let (kicker, title, subtitle) = (kicker.into(), title.into(), subtitle.into());
        let readout = [&*title, ". ", &*kicker, ". ", &*subtitle].concat();
        let [x, y, w, h] = bounds;
        let start = self.base.art.len();
        self.base.art.push(Art::Hero(bounds));
        let art = h + 119;
        let inset = (h - 204).max(0) / 3;
        self.base.icon(x + 27, y + inset + 29, 21, mark, INK);
        self.base.text(
            [x + 58, y + inset + 24, w - art - 44, 30],
            Code,
            15,
            INK,
            kicker,
        );
        let size = match title.chars().count() {
            0..=11 if w >= 915 && h >= 260 => 66,
            0..=11 => 56,
            12..=17 => 40,
            _ => 30,
        };
        self.base.text(
            [x + 24, y + h / 2 - 52, w - art, 92],
            Heavy,
            size,
            INK,
            title,
        );
        self.base.text(
            [x + 28, y + h - inset - 58, w - art - 10, 36],
            Bold,
            16,
            INK,
            subtitle,
        );
        self.base.readout(start, bounds, readout);
    }
    fn dashboard(&mut self, s: &State, width: i32, height: i32) {
        let v = &s.view;
        let p = &v.book.policy;
        let f = &v.facts;
        let q = v.queue();
        let active = f.link == Link::Joined;
        let pending = v.book.ledger.pending.and_then(|id| p.row(id));
        let status: Caption = if let Some(row) = pending.filter(|_| v.status == Status::Joining) {
            format!("Trying {}", row.name()).into()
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
            let elapsed = v.time.awake.saturating_sub(when);
            self.refresh_in(if elapsed < 60 {
                5.min(60 - elapsed)
            } else {
                (60 - elapsed % 60).min(133 - elapsed)
            });
            format!("{}   ·   {}", k.text(), age(elapsed)).into()
        } else if active {
            "Wi-Fi connected   ·   Internet unchecked".into()
        } else {
            v.status.text().into()
        };
        let kick: Caption = match f.link {
            Link::Joined => {
                let cost = f.current.as_ref().map(|k| f.cost(k)).unwrap_or_default();
                match cost {
                    Cost::Free => format!("CONNECTED   /   {}% SIGNAL", f.signal).into(),
                    _ => format!("CONNECTED   /   {}", cost.label().to_ascii_uppercase()).into(),
                }
            }
            Link::Changing => "WI-FI   /   JOINING".into(),
            Link::Unavailable => "WI-FI   /   STATUS UNKNOWN".into(),
            _ => "WI-FI   /   DISCONNECTED".into(),
        };
        if v.status == Status::Store {
            self.hero(
                [24, 78, width - 48, 204],
                "RECOVERY   /   STOPPED",
                "Settings error",
                "Can’t safely load or save private settings.",
                Mark::Alert,
            );
            self.base.text(
                [25, 324, width - 48, 42],
                Bold,
                21,
                TEXT,
                "Your Windows profiles are unchanged",
            );
            self.base.para([27,384,width-54,115],16,DIM,"NetBruh stopped automatic recovery. Check that your Windows account can access its local app data and that there’s free space, then reopen the app. Keep your existing files so your saved order can be recovered.");
            self.button([25, 556, 194, 44], "Exit NetBruh", Primary, Quit);
            return;
        }
        // When both cards fit across the top, give the order the full width
        // below them. Narrow windows keep recovery beside the shorter list.
        let wide = width >= 1200 && !p.rows.is_empty();
        let right = width - 24;
        let bottom = height - 54;
        let panel = if wide {
            (width * 28 / 100).min(448)
        } else {
            (width / 3).clamp(270, 360)
        };
        let split = right - panel;
        let list = if wide { width - 48 } else { split - 48 };
        let hero_w = if wide { split - 48 } else { width - 48 };
        let hero_h = if wide {
            (height * 37 / 100 - 60).clamp(210, 356)
        } else {
            (204 + (height - H) / 4).min(292)
        };
        let stats = 78 + hero_h;
        let lower = stats + 84;
        self.hero(
            [24, 78, hero_w, hero_h],
            kick,
            label(f),
            status,
            if active { Mark::Wifi } else { Mark::Alert },
        );
        self.base.fill([24, stats, hero_w, 60], PANEL);
        if let Some(counts) = f.counts(v.time.awake) {
            let space = hero_w - 226;
            let start = self.base.art.len();
            for (i, name) in ["Nearby", "Saved here", "Open", "Can try"]
                .iter()
                .enumerate()
            {
                let x = 24 + space * [0, 25, 55, 75][i] / 100;
                if i != 0 {
                    self.base.fill([x, stats + 19, 1, 22], LINE);
                }
                let offset = if counts[i] > 99 {
                    49
                } else if counts[i] > 9 {
                    37
                } else {
                    24
                };
                self.base.text(
                    [x + 20, stats, 49, 60],
                    Code,
                    22,
                    TEXT,
                    number(counts[i], false),
                );
                self.base
                    .text([x + 20 + offset, stats, 88, 60], Normal, 14, DIM, *name);
            }
            self.base.readout(
                start,
                [24, stats, space, 60],
                format!(
                    "{} nearby, {} saved here, {} open, {} can try.",
                    counts[0], counts[1], counts[2], counts[3]
                ),
            );
        } else {
            self.base.text(
                [44, stats, hero_w - 254, 60],
                Normal,
                15,
                DIM,
                f.issue
                    .unwrap_or("Nearby unknown. Refresh to check the recovery order."),
            );
        }
        if p.adapter.is_some() {
            self.refresh_button(v, [24 + hero_w - 211, stats + 11, 196, 38]);
        }
        if p.rows.is_empty() {
            let setup = p.adapter.is_none();
            self.base
                .fill([24, lower, width - 48, bottom - lower], PANEL);
            self.base.text(
                [50, lower + 24, width - 100, 42],
                Bold,
                20,
                TEXT,
                if setup {
                    "Choose your Wi-Fi adapter"
                } else {
                    "Pick your first network"
                },
            );
            let note=match (setup,v.demo) {
                (true,true)=>"Choose the sample adapter to start building a recovery order.",
                (true,false)=>"Use one physical adapter for recovery. You can review Windows access before approving networks.",
                (false,true)=>"Add this sample connection. Then choose another network in Sample Wi-Fi and approve it as a backup. Recovery stays off until you turn it on.",
                (false,false)=>"Add the Wi-Fi you’re using. Join each backup in Windows once to approve it here. Recovery stays off until you turn it on.",
            };
            self.base
                .para([50, lower + 85, (width - 105).min(812), 67], 16, DIM, note);
            if v.status == Status::Unresolved {
                self.button(
                    [50, lower + 191, 223, 44],
                    "Review request",
                    Primary,
                    review_request(),
                );
                self.button(
                    [290, lower + 191, 175, 44],
                    wifi_label(v),
                    Outline,
                    WifiSettings,
                );
            } else if setup {
                self.labeled(
                    [50, lower + 191, 223, 44],
                    Mark::Wifi,
                    "Choose an adapter",
                    Primary,
                    Begin(false),
                );
            } else if f.can_witness().is_some() {
                self.labeled(
                    [50, lower + 191, 223, 44],
                    Mark::Plus,
                    "Add current Wi-Fi",
                    Primary,
                    Go(Add),
                );
                self.button(
                    [290, lower + 191, 175, 44],
                    wifi_label(v),
                    Outline,
                    WifiSettings,
                );
            } else {
                self.labeled(
                    [50, lower + 191, 223, 44],
                    Mark::Wifi,
                    if v.demo {
                        "Choose sample Wi-Fi"
                    } else {
                        "Connect in Windows"
                    },
                    Primary,
                    WifiSettings,
                );
                self.button(
                    [290, lower + 191, 175, 44],
                    "Review adapter",
                    Outline,
                    Go(Adapters),
                );
            }
            return;
        }
        self.base
            .text([24, lower - 6, 187, 44], Bold, 22, TEXT, "Recovery order");
        let list_right = 24 + list;
        let rows_y = lower + if wide { 76 } else { 46 };
        let room = bottom - rows_y;
        let desired = (56. * s.prefs.size.scale()).round() as i32;
        let per = (room / desired).max(4) as usize;
        let row_h = (room / per.min(p.rows.len().max(4)) as i32).min(92);
        let show_add = p.rows.len() <= per || list >= 588;
        let start = self.pager(
            s.offset / per * per,
            p.rows.len(),
            per,
            list_right - if show_add { 338 } else { 253 },
            lower + 2,
        );
        if show_add {
            self.labeled(
                [list_right - 170, lower - 1, 82, 36],
                Mark::Plus,
                "Add",
                Flat,
                Go(Add),
            );
        }
        self.labeled(
            [list_right - 81, lower - 1, 81, 36],
            Mark::Edit,
            "Edit",
            Flat,
            Go(Order),
        );
        let security = list * 39 / 100;
        let cost = list * 55 / 100;
        let strength = list * 72 / 100;
        if wide {
            for (x, w, name) in [
                (16, 34, "#"),
                (86, security - 92, "NETWORK"),
                (security, cost - security, "SECURITY"),
                (cost, strength - cost, "DATA COST"),
                (strength, 84, "SIGNAL"),
            ] {
                self.base
                    .text([24 + x, rows_y - 35, w, 32], Code, 13, DIM, name);
            }
            self.base.right(
                [list_right - 202, rows_y - 35, 160, 32],
                Code,
                13,
                DIM,
                "STATUS",
            );
            self.base.fill([24, rows_y - 1, list, 1], LINE);
        }
        for (i, row) in p.rows.iter().enumerate().skip(start).take(per) {
            let current = f.current.as_ref() == Some(&row.key);
            let reason = row_state(&q, row);
            let name = row.name();
            let signal = if f.fresh(v.time.awake) {
                f.nearby
                    .for_ssid(&row.key.choice.ssid)
                    .iter()
                    .find(|n| n.choice == row.key.choice)
                    .map_or(0, |n| n.signal)
            } else {
                0
            };
            let signal = if current { f.signal } else { signal };
            let strength_text: Caption = if !wide || signal == 0 {
                "—".into()
            } else {
                format!("{signal}%").into()
            };
            let auth = row.key.choice.security();
            let cost_text = f.cost(&row.key).label();
            let body = self.item(
                [24, rows_y + (i - start) as i32 * row_h, list, row_h],
                if wide {
                    format!(
                        "{}. {name}, {auth}, {cost_text}, signal {strength_text}, {reason}",
                        i + 1
                    )
                } else {
                    format!("{}. {name}, {auth}, {reason}", i + 1)
                },
                if current { Accent } else { Style::Row },
                Go(Details(row.id)),
            );
            let ink = if current { YELLOW } else { DIM };
            body.text([16, 0, 31, row_h], Code, 14, ink, number(i + 1, true));
            body.icon(
                52,
                (row_h - 18) / 2,
                18,
                Mark::Bars(signal),
                if current { YELLOW } else { TEXT },
            );
            let auth_x = if wide {
                security
            } else if list >= 565 {
                list - 318
            } else {
                list - 194
            };
            body.text([86, 0, auth_x - 98, row_h], Bold, 16, TEXT, name);
            if list >= 565 {
                body.text(
                    [
                        auth_x,
                        0,
                        if wide { cost - security - 12 } else { 116 },
                        row_h,
                    ],
                    Mono,
                    14,
                    DIM,
                    auth,
                );
            }
            if wide {
                body.text(
                    [cost, 0, strength - cost - 12, row_h],
                    Normal,
                    15,
                    DIM,
                    cost_text,
                );
                body.text([strength, 0, 84, row_h], Mono, 15, DIM, strength_text);
            }
            body.right([list - 202, 0, 160, row_h], Bold, 14, ink, reason);
            body.icon(list - 29, (row_h - 16) / 2, 16, Mark::Forward, DIM);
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
                [24, rows_y + row_h + 15, list, 76],
                format!("{title}. {note}"),
                Outline,
                click,
            );
            body.icon(18, 28, 20, Mark::Plus, YELLOW);
            body.text([52, 8, 345, 28], Bold, 16, TEXT, title);
            body.text([52, 36, 353, 29], Normal, 14, DIM, note);
            body.icon(list - 29, 30, 16, Mark::Forward, DIM);
        }
        let (y, h) = if wide {
            (78, hero_h + 60)
        } else {
            (lower, bottom - lower)
        };
        self.recovery(s, [split, y, panel, h]);
    }
    fn refresh_button(&mut self, v: &View, r: Bounds) {
        let left = v.scan_after.saturating_sub(v.time.awake);
        if left > 0 || v.scanning {
            if !v.scanning {
                self.refresh_in(left.min(5));
            }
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
                self.refresh_in(5);
                format!("Refresh · {}", age(v.time.awake.saturating_sub(at)))
            } else {
                "Refresh nearby".into()
            };
            self.labeled(r, Mark::Refresh, title, Muted, apply(Action::Refresh, None));
        }
    }
    fn recovery(&mut self, s: &State, [x, y, width, height]: Bounds) {
        let v = &s.view;
        let p = &v.book.policy;
        let q = v.queue();
        let (_, count, backup) = q.summary();
        let ready: Caption = if !v.facts.fresh(v.time.awake) {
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
                _ => format!("{count} backups ready").into(),
            }
        };
        let armed = p.armed;
        self.base.fill([x, y, width, height], PANEL);
        self.base
            .art
            .push(Art::Hashes([x + width - 69, y + 31, 49, 8], LINE));
        self.base.icon(
            x + 20,
            y + 23,
            22,
            if armed { Mark::Bolt } else { Mark::Pause },
            if armed { YELLOW } else { DIM },
        );
        let start = self.base.art.len();
        let heading = if armed { "Recovery on" } else { "Recovery off" };
        self.base
            .text([x + 51, y + 16, width - 110, 36], Bold, 20, TEXT, heading);
        let outside = v.facts.link == Link::Joined && p.current(&v.facts).is_none();
        let right: Caption = if v.status == Status::Unresolved {
            "Request unresolved".into()
        } else if outside && !armed {
            "Outside your order".into()
        } else if armed {
            match v.status {
                Status::Healthy | Status::Idle | Status::Limited => ready,
                Status::Joining => v.book.ledger.pending.map_or_else(
                    || v.status.text().into(),
                    |id| format!("Choice {} of {}", p.rank(id), p.rows.len()).into(),
                ),
                Status::Waiting => backup.map_or_else(
                    || "Waiting for Windows".into(),
                    |r| format!("Next up   →   {}", r.name()).into(),
                ),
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
        let next: Caption = if v.status == Status::Unresolved {
            "Check Windows Wi-Fi".into()
        } else if v.status == Status::Outside || (outside && !armed) {
            "Observing only".into()
        } else if !armed {
            backup.map_or_else(
                || "Review your order".into(),
                |r| format!("Would try   →   {}", r.name()).into(),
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
            let left = due.saturating_sub(v.time.awake);
            self.refresh_in(left.min(1));
            format!("Recheck in {left}s").into()
        } else if let Some(r) = backup {
            format!(
                "{}   →   {}",
                if v.status == Status::Portal {
                    "Available"
                } else {
                    "Next up"
                },
                r.name()
            )
            .into()
        } else if p.rows.len() == 1 && p.current(&v.facts).is_some() {
            "Reconnect on return".into()
        } else if !v.facts.fresh(v.time.awake) {
            "Refresh for a preview".into()
        } else {
            "Nothing to try yet".into()
        };
        let summary = [heading, ". ", &right, ". ", &next].concat();
        self.base
            .para([x + 22, y + 60, width - 44, 44], 15, DIM, right);
        self.base.text(
            [x + 22, y + 103 + (height - 270) / 3, width - 44, 28],
            Bold,
            15,
            TEXT,
            next,
        );
        self.base
            .readout(start, [x, y, width, height - 128], summary);
        let primary = [x + 21, y + height - 120, width - 42, 44];
        let other = [x + 21, y + height - 66, width - 42, 44];
        if armed {
            self.labeled(
                primary,
                Mark::Pause,
                "Pause recovery",
                Primary,
                s.edit(Change::Pause, None),
            );
        } else if v.status == Status::Unresolved {
            self.labeled(primary, Mark::Wifi, wifi_label(v), Primary, WifiSettings);
        } else {
            self.labeled(primary, Mark::Play, "Turn on recovery", Primary, AskArm);
        }
        if let Some((offer, target)) = v.offer.zip(backup).filter(|(o, r)| o.target == r.id) {
            let name = target.name();
            let note = if v.demo {
                "This changes the sample connection only. Your Windows connection stays untouched."
            } else {
                "This can interrupt the current connection and transfers. Only this backup can be requested. A changed offer requires new confirmation."
            };
            self.button(
                other,
                format!("Try {name} now"),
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
                    apply(Action::Try(offer), Some(Dash)),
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
                apply(Action::SampleJoin(i), Some(Dash)),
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
        self.button([24, 507, 134, 44], "Cancel", Outline, Return);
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
            self.jump(154 + 68 * i as i32, title, *note, Sample(i));
        }
    }
    fn welcome(&mut self, s: &State) {
        self.hero(
            [24, 66, 708, 184],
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
            if s.view.demo {
                "This is a sample preference. Your Windows startup apps stay unchanged."
            } else {
                "Launch in the tray. Automatic recovery stays off until you turn it on."
            },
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
                d.name.clone(),
                if selected { Accent } else { Tile },
                click,
            );
            body.icon(20, 17, 21, Mark::Wifi, YELLOW);
            body.text([59, 0, 545, 54], Bold, 16, TEXT, d.name.clone());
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
            apply(Action::Discover, None),
        );
    }
    fn add(&mut self, s: &State, width: i32, height: i32) {
        let v = &s.view;
        let p = &v.book.policy;
        let f = &v.facts;
        let right = width - 24;
        let inner = width - 48;
        self.icon([24, 89, 35, 35], "Back", Mark::Back, Outline, Return);
        self.base.text(
            [72, 80, inner - 60, 48],
            Heavy,
            28,
            TEXT,
            "Add current Wi-Fi",
        );
        self.base.text(
            [24, 128, inner, 30],
            Normal,
            15,
            DIM,
            if v.demo {
                "Approve the sample connection, or choose a new one in Sample Wi-Fi."
            } else {
                "Connect in Windows first. NetBruh can only approve the network you’re using."
            },
        );
        self.base.fill([24, 175, inner, 108], PANEL);
        self.base.icon(45, 197, 22, Mark::Wifi, YELLOW);
        self.base
            .text([80, 188, inner - 320, 39], Heavy, 22, TEXT, label(f));
        let mut caption = "Use Windows to join a saved personal network.".to_owned();
        if let Some(k) = f.can_witness() {
            caption = format!(
                "{}   /   {}   /   Profile {}",
                k.choice.security(),
                f.cost(k).label(),
                k.name()
            );
            if p.rows.iter().any(|r| &r.key == k && !r.retired) {
                self.base.right(
                    [right - 250, 188, 229, 39],
                    Code,
                    14,
                    YELLOW,
                    "ALREADY IN YOUR ORDER",
                );
            } else {
                let click=confirm(format!("Approve {}?",k.choice.label()),
                    format!("Save this {} profile for this adapter. Review data and open network permissions separately.\n\nA replacement with identical details can look the same while NetBruh is closed. You can forget approval at any time.",k.choice.security()),
                    "Save approval",false,s.edit(Change::Add(k.clone()),Some(Dash)));
                self.labeled(
                    [right - 229, 185, 209, 44],
                    Mark::Plus,
                    "Review approval",
                    Primary,
                    click,
                );
            }
        }
        self.base
            .text([45, 232, inner - 40, 31], Normal, 15, DIM, caption);
        let rows = &s.saved.rows;
        let start = self.base.art.len();
        self.base
            .text([24, 304, 210, 42], Bold, 18, TEXT, "Other saved profiles");
        self.base.text(
            [236, 304, 78, 42],
            Code,
            14,
            YELLOW,
            number(rows.len(), true),
        );
        self.base.readout(
            start,
            [24, 304, 273, 42],
            format!("Other saved profiles, {}", rows.len()),
        );
        let x = right - 336;
        self.base.fill([x, 304, 336, 42], PANEL2);
        self.icon(
            [x, 304, 38, 42],
            "Search saved profiles  (Ctrl+F)",
            Mark::Search,
            Muted,
            FindProfiles,
        );
        self.item(
            [x + 40, 314, 254, 23],
            s.saved.text.clone(),
            Search,
            FindProfiles,
        );
        if !s.saved.text.is_empty() {
            self.icon(
                [right - 39, 304, 39, 42],
                "Clear search",
                Mark::Close,
                Muted,
                ClearSearch,
            );
        }
        let list = self.item(
            [24, 361, inner, rows.fit(height - 498, s.prefs.size)],
            rows.accessible(),
            Profiles,
            ProfileList,
        );
        list.art.push(Art::Profiles(inner, rows.clone()));
        self.button(
            [24, height - 114, 209, 44],
            wifi_label(v),
            Outline,
            WifiSettings,
        );
        self.refresh_button(v, [right - 201, height - 114, 201, 44]);
    }
    fn order(&mut self, s: &State) {
        let policy = &s.view.book.policy;
        let q = s.view.queue();
        // A draft only changes the order. Borrow the owner's rows for both
        // the labels and the first eligible backup instead of cloning keys.
        let order = s.dragging.as_ref().unwrap_or(&s.draft);
        let mut rows = order.iter().filter_map(|id| policy.row(*id));
        let total = order.len();
        self.heading(
            "Recovery order",
            if total == 0 {
                "Choose which saved networks NetBruh can try."
            } else {
                "Drag a row or use the arrows. Saving the order keeps your current Wi-Fi."
            },
        );
        if total == 0 {
            self.base.fill([24, 167, 708, 232], PANEL);
            self.base
                .text([48, 188, 642, 41], Bold, 21, TEXT, "No approved Wi-Fi yet");
            self.base.para([48,248,622,84],16,DIM,"Approve your current saved Wi-Fi first. Each network you add here becomes a choice in your recovery order.");
            if policy.adapter.is_none() {
                self.labeled(
                    [48, 326, 217, 44],
                    Mark::Wifi,
                    "Choose an adapter",
                    Primary,
                    Go(Adapters),
                );
            } else {
                self.labeled(
                    [48, 326, 217, 44],
                    Mark::Plus,
                    "Add current Wi-Fi",
                    Primary,
                    Go(Add),
                );
                self.labeled(
                    [292, 326, 219, 44],
                    Mark::Search,
                    "Other saved profiles",
                    Outline,
                    FindProfiles,
                );
            }
            return;
        }
        self.labeled(
            [552, 72, 180, 44],
            Mark::Plus,
            "Add network",
            Outline,
            Navigate(Add),
        );
        let start = self.pager(s.offset, total, ORDER_PAGE, 584, 457);
        for (i, r) in rows.clone().enumerate().skip(start).take(ORDER_PAGE) {
            let y = 160 + 59 * (i - start) as i32;
            let reason = row_state(&q, r);
            let name = r.name();
            let label = format!("{name}, position {} of {total}, {reason}", i + 1);
            let up = (i > 0).then(|| format!("Move {name} up"));
            let down = (i + 1 < total).then(|| format!("Move {name} down"));
            let body = self.item([24, y, 592, 54], label, Tile, NetworkRow(r.id, i));
            body.icon(13, 19, 16, Mark::Grip, DIM);
            body.text([48, 0, 38, 53], Code, 16, YELLOW, number(i + 1, true));
            body.text([92, 0, 272, 53], Bold, 17, TEXT, name);
            body.right([373, 0, 190, 53], Normal, 15, DIM, reason);
            body.icon(568, 20, 14, Mark::Forward, DIM);
            if let Some(label) = up {
                self.icon([623, y, 51, 54], label, Mark::Up, Outline, Move(i, -1));
            }
            if let Some(label) = down {
                self.icon([681, y, 51, 54], label, Mark::Down, Outline, Move(i, 1));
            }
        }
        self.base.text(
            [25, 460, 544, 26],
            Bold,
            15,
            YELLOW,
            rows.find(|row| q.backup(row).is_ok()).map_or_else(
                || "No eligible backup in this snapshot".into(),
                |r| format!("Next eligible backup   →   {}", r.name()),
            ),
        );
        self.button([24, 510, 121, 44], "Cancel", Outline, Go(Dash));
        self.labeled(
            [160, 510, 216, 44],
            Mark::Search,
            "Other saved profiles",
            Flat,
            FindProfiles,
        );
        self.button([529, 510, 203, 44], "Save order", Primary, Save);
    }
    fn toggle(
        &mut self,
        y: i32,
        title: &'static str,
        note: impl Into<Caption>,
        on: bool,
        click: Click,
    ) {
        let note = note.into();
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
    fn jump(&mut self, y: i32, title: &'static str, note: impl Into<Caption>, click: Click) {
        let note = note.into();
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
        let elapsed = v.time.utc.saturating_sub(r.witnessed);
        let unit = match elapsed {
            0..60 => 30,
            60..3600 => 60,
            3600..DAY => 3600,
            _ => DAY,
        };
        self.refresh_in(unit - elapsed % unit);
        self.heading(
            r.name(),
            format!(
                "{}    /    {}    /    Approved {}{suffix}",
                r.key.choice.security(),
                cost.label(),
                age(elapsed)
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
            self.button([506, 510, 226, 44], wifi_label(v), Outline, WifiSettings);
        }
    }
    fn preview(&mut self, s: &State) {
        let v = s.frozen.as_deref().unwrap_or(&s.view);
        let failed = v.tried.get(s.tried_before..).unwrap_or_default();
        let q = v.queue();
        self.heading("Preview an outage",format!("Offline simulation   /   Snapshot at {} UTC   /   Your connection stays untouched.",clock(v.time.utc)));
        self.base.fill([24, 158, 708, 85], YELLOW);
        self.base.icon(602, 175, 52, Mark::Pulse, INK);
        self.base.fill([563, 201, 43, 2], INK);
        self.base.fill([650, 197, 54, 2], INK);
        self.base.fill([580, 206, 15, 4], RED);
        self.base.fill([672, 190, 32, 4], RED);
        self.base.text(
            [43, 165, 505, 26],
            Code,
            13,
            INK,
            if failed.is_empty() {
                "IF THE CURRENT CONNECTION FAILS"
            } else {
                "IF THAT BACKUP ALSO FAILS"
            },
        );
        let next = q.next();
        self.base.text(
            [43, 191, 505, 40],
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
            let (meaning, col) = if failed.contains(&r.key.choice) {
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
                .text([31, y, 48, 46], Code, 15, DIM, number(i + 1, true));
            self.base.text([82, y, 333, 46], Bold, 16, TEXT, r.name());
            self.base.right([421, y, 293, 46], Bold, 15, col, meaning);
            self.base.fill([24, y + 45, 708, 1], LINE);
        }
        self.button([24, 508, 134, 44], "Close", Outline, Return);
        if !failed.is_empty() {
            self.button([175, 508, 164, 44], "Start over", Outline, Reset);
        }
        if let Some(r) = next {
            self.button(
                [419, 508, 313, 44],
                format!("What if {} fails?", r.name()),
                Primary,
                Fail(r.id),
            );
        }
    }

    fn history(&mut self, s: &State, height: i32) {
        let export = s.page == Export;
        let v = if export {
            s.frozen.as_deref().unwrap_or(&s.view)
        } else {
            &s.view
        };
        self.heading(
            if export { "Redacted copy" } else { "History" },
            if export {
                "Only UTC times, ranks and events will be copied. No network names or addresses."
            } else if v.demo {
                "Sample events in local time. Access all logs opens the preview’s own folder."
            } else {
                "Local time   /   Last 7 days or 256 events   /   Older days are saved in JSON logs."
            },
        );
        let list = &v.book.history;
        if !export {
            self.labeled(
                [212, 509, 179, 44],
                Mark::External,
                "Access all logs",
                Outline,
                OpenLogs,
            );
        }
        let available = 329 * Self::form_span(height) / 496;
        let row_height = (52. * s.prefs.size.scale()).round() as i32;
        let per = (available / row_height).max(7) as usize;
        let start = self.pager(s.offset / per * per, list.len(), per, 584, 75);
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
        let edge = |i: usize| 156 + (329 * i / per) as i32;
        for (i, e) in list.iter().rev().skip(start).take(per).enumerate() {
            let y = edge(i);
            let h = edge(i + 1) - y;
            self.base.text(
                [29, y, 118, h],
                Mono,
                15,
                DIM,
                if export {
                    incident_time(e, v.time.utc).to_string()
                } else {
                    crate::win::calendar::local(e.at)
                        .map_or_else(|| "—".to_owned(), |stamp| stamp.short().to_string())
                },
            );
            self.base.text(
                [148, y, 104, h],
                Code,
                14,
                if e.rank == 0 { DIM } else { YELLOW },
                rank_text(e).to_string(),
            );
            let (symbol, color) = match e.event {
                Event::Lost
                | Event::Unresolved
                | Event::Rejected
                | Event::Attention
                | Event::Denied
                | Event::Miss => (Mark::Alert, RED),
                Event::Verified | Event::Stable | Event::Calibrated => (Mark::Checks, YELLOW),
                Event::Request | Event::Joined | Event::Windows => (Mark::Wifi, DIM),
                Event::Paused => (Mark::Pause, DIM),
                Event::Armed => (Mark::Bolt, YELLOW),
                _ => (Mark::History, DIM),
            };
            self.base.icon(255, y + (h - 17) / 2, 17, symbol, color);
            self.base
                .text([287, y, 441, h], Normal, 15, TEXT, e.event.text());
            self.base.fill([24, y + h - 1, 708, 1], LINE);
        }
        if export {
            self.button([24, 509, 131, 44], "Cancel", Outline, Go(History));
            self.labeled(
                [482, 509, 250, 44],
                Mark::Copy,
                "Copy to clipboard",
                Primary,
                CopyText,
            );
        } else {
            self.labeled(
                [24, 509, 176, 44],
                Mark::Bin,
                "Clear history",
                Outline,
                AskClear,
            );
            self.labeled(
                [482, 509, 250, 44],
                Mark::Copy,
                "Preview redacted copy",
                Outline,
                Go(Export),
            );
        }
    }
    fn settings(&mut self, s: &State, full: bool) {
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
                if v.demo { "These settings last for this preview session. Closing the preview always exits." }
                else {"UI size and close behavior are saved for your Windows account."},
            );
            self.base
                .text([27, 147, 334, 26], Bold, 16, TEXT, "UI size");
            self.base.text(
                [27, 172, 394, 24],
                Normal,
                14,
                DIM,
                if full {
                    "Change text and icons. Restore the window to resize it."
                } else {
                    "Change text and icons. Drag a window edge to resize."
                },
            );
            for (i, (size, label)) in [
                (UiSize::Small, "Small"),
                (UiSize::Normal, "Normal"),
                (UiSize::Large, "Large"),
            ]
            .into_iter()
            .enumerate()
            {
                let selected = s.prefs.size == size;
                let body = self.item(
                    [444 + i as i32 * 97, 154, 94, 38],
                    format!(
                        "UI size, {label}{}",
                        if selected { ", selected" } else { "" }
                    ),
                    if selected { Primary } else { Outline },
                    Size(size),
                );
                body.mid(
                    [0, 0, 94, 38],
                    Bold,
                    15,
                    if selected { INK } else { TEXT },
                    label,
                );
            }
            self.base.fill([24, 202, 708, 1], LINE);
            self.toggle(
                203,
                "Exit when I close NetBruh",
                if s.prefs.exit_on_close {
                    "The close button and Alt + F4 will stop recovery and exit the app."
                } else {
                    "Closing the window keeps NetBruh running in the system tray."
                },
                s.prefs.exit_on_close,
                ExitOnClose,
            );
            if let Some(on) = v.startup {
                self.toggle(
                    271,
                    "Start NetBruh when I sign in",
                    if v.demo {
                        "Simulate opening in the tray. Your Windows startup apps stay unchanged."
                    } else {
                        "Launch quietly in the system tray. Recovery keeps its current setting."
                    },
                    on,
                    apply(Action::Startup(!on), None),
                );
            } else {
                self.base.text(
                    [27, 271, 689, 68],
                    Normal,
                    15,
                    DIM,
                    "Startup unavailable. A different installation may already own the entry.",
                );
            }
            self.toggle(
                339,
                "Fullscreen",
                "Fill the desktop and keep the taskbar visible. Press F11 or Alt + Enter to switch.",
                full,
                Fullscreen,
            );
            self.toggle(
                407,
                "Compact sidebar",
                "Click the NetBruh logo or press Ctrl + B to switch between icons and labels.",
                s.collapsed,
                Sidebar,
            );
            self.labeled(
                [24, 509, 169, 44],
                Mark::Info,
                "About NetBruh",
                Outline,
                Go(About),
            );
            self.labeled(
                [205, 509, 169, 44],
                Mark::Wifi,
                wifi_label(v),
                Outline,
                WifiSettings,
            );
            self.labeled(
                [563, 509, 169, 44],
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
        self.heading(
            "Internet checks",
            if v.demo {
                "Offline preview   /   These sample hosts never receive traffic."
            } else {
                "Use two independent HTTPS hosts you operate or have permission to use."
            },
        );
        self.base.para([26,154,681,68],15,DIM,"Every two awake minutes, an approved host receives a random challenge on /netbruh/v1/echo. Operators see your IP address and timing. A second host checks failures. Test both on each Wi-Fi before arming.");
        for (i, name) in ["First hostname", "Second hostname"].iter().enumerate() {
            let y = 233 + i as i32 * 58;
            self.base.text([28, y, 155, 43], Bold, 15, TEXT, *name);
            self.base.fill([190, y, 539, 44], PANEL2);
            self.item(
                [203, y + 10, 512, 25],
                p.hosts.as_ref().map(|h| h[i].clone()).unwrap_or_default(),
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
            self.button([24,511,207,44],"Use link loss only",Outline,confirm("Switch to link loss only?","This turns off internet checks, clears previous results and pauses recovery. Review and turn recovery on again when ready.","Use link loss only",false,s.edit(Change::Hosts(None),Some(Dash))));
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
            self.refresh_in((v.test_after - v.time.awake).min(5));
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
                    apply(Action::Check(id, v.book.policy.revision), None),
                ),
            );
        }
    }

    fn arm(&mut self, s: &State) {
        let v = &s.view;
        let p = &v.book.policy;
        let q = v.queue();
        let (here, ready, _) = q.summary();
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
