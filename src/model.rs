//! Private configuration, observed Windows facts and the shared queue evaluator.
//! No OS calls. Names are display data, never a network identity.
use serde::{Deserialize, Serialize};
use std::sync::Arc;

pub type Id = u64;
pub type Guid = [u8; 16];
pub const DAY: u64 = 86_400;
pub const MAX_ROWS: usize = 32;

#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct Time {
    /// Monotonic seconds excluding sleep. Only meaningful during this run.
    pub awake: u64,
    /// UTC seconds used for retention and dated consent.
    pub utc: u64,
}

#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Choice {
    pub ssid: Box<[u8]>,
    pub auth: i32,
    pub cipher: i32,
    pub secured: bool,
}

impl Choice {
    // All choices are infrastructure BSS. Reject ad-hoc at the OS boundary.
    pub fn security(&self) -> &'static str {
        match (self.auth, self.cipher, self.secured) {
            (1, 0, false) => "Open",
            (10, 4 | 8..=10, true) => "Enhanced Open",
            (7, 4 | 8..=10, true) => "WPA2",
            (9, 4 | 8..=10, true) => "WPA3",
            (6 | 8 | 11, _, _) => "Enterprise",
            _ => "Unrecognized",
        }
    }
    pub fn supported(&self) -> bool {
        matches!(self.security(), "WPA2" | "WPA3" | "Enhanced Open" | "Open")
            && (1..=32).contains(&self.ssid.len())
    }
    pub fn needs_open(&self) -> bool {
        matches!(self.auth, 1 | 10)
    }
    pub fn label(&self) -> String {
        match std::str::from_utf8(&self.ssid) {
            Ok(s) if !s.trim().is_empty() => clean(s),
            _ => hex(&self.ssid, b"0123456789ABCDEF"),
        }
    }
}

pub fn hex(bytes: &[u8], digits: &[u8; 16]) -> String {
    let mut text = String::with_capacity(2 * bytes.len());
    for &b in bytes {
        text.push(digits[usize::from(b >> 4)] as char);
        text.push(digits[usize::from(b & 15)] as char);
    }
    text
}

fn display_char(c: char) -> char {
    if c.is_control()
        || matches!(c, '\u{061c}' | '\u{200b}'..='\u{200f}' | '\u{2028}'..='\u{202e}' | '\u{2060}'..='\u{206f}' | '\u{feff}')
    {
        char::REPLACEMENT_CHARACTER
    } else {
        c
    }
}

pub fn clean(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    out.extend(s.chars().map(display_char));
    out
}

pub fn display_chars(s: &[u16]) -> impl Iterator<Item = char> + '_ {
    char::decode_utf16(s.iter().copied())
        .map(|c| display_char(c.unwrap_or(char::REPLACEMENT_CHARACTER)))
}

pub fn clean_wide(s: &[u16]) -> String {
    let mut out = String::with_capacity(s.len());
    out.extend(display_chars(s));
    out
}

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Binding {
    pub adapter: Guid,
    // Exact case-sensitive Windows UTF-16, without a terminating NUL.
    pub profile: Box<[u16]>,
    pub scope: u32,
    pub choice: Choice,
}

impl Binding {
    pub fn valid(&self) -> bool {
        !self.profile.is_empty()
            && self.profile.len() < 256
            && !self.profile.contains(&0)
            && self.choice.supported()
            && matches!(self.scope, 0 | 2)
    }
    pub fn name(&self) -> String {
        clean_wide(&self.profile)
    }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum Cost {
    Free,
    Metered,
    #[default]
    Unknown,
    Veto,
}

impl Cost {
    pub fn label(self) -> &'static str {
        match self {
            Self::Free => "Unrestricted",
            Self::Metered => "Metered",
            Self::Unknown => "Cost unknown",
            Self::Veto => "Data limit or roaming",
        }
    }
}

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Row {
    pub id: Id,
    pub key: Arc<Binding>,
    pub witnessed: u64,
    pub enabled: bool,
    pub open: bool,
    pub metered: bool,
    pub unknown: bool,
    pub retired: bool,
    pub echoes: [u64; 2],
}

impl Row {
    pub fn new(id: Id, key: Arc<Binding>, now: u64) -> Self {
        Self {
            id,
            key,
            witnessed: now,
            enabled: true,
            open: false,
            metered: false,
            unknown: false,
            retired: false,
            echoes: [0; 2],
        }
    }
    pub fn name(&self) -> String {
        self.key.choice.label()
    }
    pub fn expires(&self) -> u64 {
        let first = self.echoes[0].min(self.echoes[1]);
        if first == 0 {
            0
        } else {
            first.saturating_add(30 * DAY)
        }
    }
    pub fn calibrated(&self, utc: u64) -> bool {
        self.echoes.iter().all(|&t| t != 0 && t <= utc) && utc < self.expires()
    }
    pub fn allows(&self, cost: Cost) -> bool {
        match cost {
            Cost::Free => true,
            Cost::Metered => self.metered,
            Cost::Unknown => self.unknown,
            Cost::Veto => false,
        }
    }
}

#[derive(Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Policy {
    pub revision: u64,
    pub adapter: Option<Guid>,
    pub rows: Vec<Row>,
    pub armed: bool,
    pub allow_open: bool,
    pub retry_ambiguous: bool,
    pub start_offline: bool,
    pub retry_alone: bool,
    // None is explicit link-only mode. No fallback to unrelated public sites.
    pub hosts: Option<Arc<[String; 2]>>,
}

pub fn valid_hosts(pair: &[String; 2]) -> bool {
    pair[0] != pair[1]
        && pair.iter().all(|s| {
            s.len() <= 120
                && s.is_ascii()
                && s.contains('.')
                && s.rsplit('.').next().is_some_and(|t| {
                    t.len() > 1
                        && t.bytes().all(|c| c.is_ascii_lowercase())
                        && !matches!(
                            t,
                            "local"
                                | "localhost"
                                | "internal"
                                | "test"
                                | "invalid"
                                | "example"
                                | "arpa"
                                | "onion"
                        )
                })
                && s.split('.').all(|part| {
                    (1..=63).contains(&part.len())
                        && !part.starts_with('-')
                        && !part.ends_with('-')
                        && part
                            .bytes()
                            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-')
                })
        })
}

impl Policy {
    pub fn valid(&self) -> bool {
        self.rows.len() <= MAX_ROWS
            && (!self.armed || !self.rows.is_empty())
            && self.rows.iter().enumerate().all(|(i, r)| {
                r.key.valid()
                    && Some(r.key.adapter) == self.adapter
                    && r.id != 0
                    && !self.rows[..i].iter().any(|prev| prev.id == r.id)
            })
            && self.hosts.as_deref().is_none_or(valid_hosts)
    }
    pub fn row(&self, id: Id) -> Option<&Row> {
        self.rows.iter().find(|r| r.id == id)
    }
    pub fn current(&self, facts: &Facts) -> Option<&Row> {
        self.rows
            .iter()
            .find(|r| Some(&r.key) == facts.current.as_ref() && !r.retired && r.enabled)
    }
    pub fn rank(&self, id: Id) -> u8 {
        self.rows
            .iter()
            .position(|r| r.id == id)
            .map_or(0, |i| (i + 1) as u8)
    }
}

#[derive(Clone, PartialEq, Eq)]
pub struct Device {
    pub id: Guid,
    pub name: String,
}

#[derive(Clone, PartialEq, Eq)]
pub struct Profile {
    pub name: Box<[u16]>,
    pub scope: u32,
    pub cost: Cost,
}

#[derive(Clone, PartialEq, Eq)]
pub struct Visible {
    pub choice: Choice,
    pub profile: Box<[u16]>,
    pub possible: bool,
    pub signal: u32,
}

// An incident is normally empty. Only allocate after an attempt, and
// share the list with the UI until a real or simulated attempt changes it.
#[derive(Default, Clone, PartialEq, Eq)]
pub struct Tried(Option<Arc<Vec<Choice>>>);

impl std::ops::Deref for Tried {
    type Target = [Choice];
    fn deref(&self) -> &[Choice] {
        self.0.as_deref().map_or(&[], Vec::as_slice)
    }
}

impl Tried {
    pub fn push(&mut self, choice: Choice) {
        Arc::make_mut(self.0.get_or_insert_with(Arc::default)).push(choice);
    }
    pub fn truncate(&mut self, len: usize) {
        if len == 0 {
            self.0 = None;
        } else if let Some(choices) = self.0.as_mut().filter(|v| v.len() > len) {
            Arc::make_mut(choices).truncate(len);
        }
    }
}

// Sort radio observations once. The independent policy order is never sorted.
// All security variants of one SSID stay together for exact identity checks.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct Nearby(Arc<[Visible]>);

impl From<Vec<Visible>> for Nearby {
    fn from(mut rows: Vec<Visible>) -> Self {
        rows.sort_unstable_by(|a, b| a.choice.cmp(&b.choice).then(b.signal.cmp(&a.signal)));
        Self(rows.into())
    }
}

impl std::ops::Deref for Nearby {
    type Target = [Visible];
    fn deref(&self) -> &[Visible] {
        &self.0
    }
}

impl Nearby {
    pub fn for_ssid(&self, ssid: &[u8]) -> &[Visible] {
        let first = self.partition_point(|v| v.choice.ssid.as_ref() < ssid);
        let tail = &self[first..];
        &tail[..tail.partition_point(|v| v.choice.ssid.as_ref() == ssid)]
    }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum Link {
    #[default]
    Unavailable,
    Changing,
    RadioOff,
    Down,
    Joined,
}

// Each observation owns the lists once. The UI, pending update, previous
// scan and frozen preview can keep an immutable reference to the same data.
#[derive(Default, Clone, PartialEq, Eq)]
pub struct Facts {
    pub devices: Arc<[Device]>,
    pub adapter: Option<Guid>,
    pub link: Link,
    pub current: Option<Arc<Binding>>,
    pub profiles: Arc<[Profile]>,
    pub nearby: Nearby,
    pub scanned: Option<u64>,
    pub issue: Option<&'static str>,
    pub portal: bool,
    pub addressed: bool,
    pub signal: u32,
    pub index: u32,
}

impl Facts {
    pub const FRESH_FOR: u64 = 60;
    pub fn recent(stamp: u64, now: u64) -> bool {
        stamp <= now && now - stamp < Self::FRESH_FOR
    }
    pub fn fresh(&self, now: u64) -> bool {
        self.scanned.is_some_and(|t| Self::recent(t, now))
    }
    pub fn profile(&self, key: &Binding) -> Option<&Profile> {
        self.profiles
            .iter()
            .find(|p| p.name == key.profile && p.scope == key.scope)
    }
    pub fn cost(&self, key: &Binding) -> Cost {
        self.profile(key).map_or(Cost::Unknown, |p| p.cost)
    }
    pub fn can_witness(&self) -> Option<&Arc<Binding>> {
        self.current
            .as_ref()
            .filter(|k| self.link == Link::Joined && k.valid() && self.profile(k).is_some())
    }
    pub fn device_name(&self) -> Option<&str> {
        self.devices
            .iter()
            .find(|d| Some(d.id) == self.adapter)
            .map(|d| d.name.as_str())
    }
    pub fn counts(&self, now: u64) -> Option<[usize; 4]> {
        if !self.fresh(now) {
            return None;
        }
        let mut totals = [0; 4];
        for group in self.nearby.chunk_by(|a, b| a.choice == b.choice) {
            let c = &group[0].choice;
            let mut saved = false;
            let mut possible = false;
            for v in group {
                let known =
                    !v.profile.is_empty() && self.profiles.iter().any(|p| p.name == v.profile);
                saved |= known;
                possible |= v.possible && (known || c.needs_open());
            }
            totals[0] += 1;
            totals[1] += usize::from(saved);
            totals[2] += usize::from(c.security() == "Open");
            totals[3] += usize::from(possible && c.supported());
        }
        Some(totals)
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Block {
    Disabled,
    Confirm,
    Missing,
    Unknown,
    Away,
    Security,
    Windows,
    Untested,
    OpenGlobal,
    OpenRow,
    Metered,
    Cost,
    Veto,
    Current,
    Tried,
}

impl Block {
    pub fn label(self) -> &'static str {
        match self {
            Self::Disabled => "Disabled",
            Self::Confirm => "Needs confirmation",
            Self::Missing => "Profile unavailable",
            Self::Unknown => "Refresh nearby",
            Self::Away => "Out of range",
            Self::Security => "Security changed",
            Self::Windows => "Windows blocked",
            Self::Untested => "Needs a test",
            Self::OpenGlobal => "Open Wi-Fi off",
            Self::OpenRow => "Approve open Wi-Fi",
            Self::Metered => "Metered",
            Self::Cost => "Cost unknown",
            Self::Veto => "Data restrictions",
            Self::Current => "Current network",
            Self::Tried => "Already tried",
        }
    }
}

// One evaluator for the UI, rehearsal, scheduling and final preflight.
pub struct Queue<'a> {
    pub policy: &'a Policy,
    pub facts: &'a Facts,
    pub time: Time,
    pub tried: &'a [Choice],
}

impl Queue<'_> {
    pub fn permits(&self, row: &Row, require_test: bool) -> Result<(), Block> {
        let k = &row.key;
        if row.retired || Some(k.adapter) != self.facts.adapter {
            return Err(Block::Confirm);
        }
        if !row.enabled {
            return Err(Block::Disabled);
        }
        let cost = self.facts.profile(k).ok_or(Block::Missing)?.cost;
        if require_test && self.policy.hosts.is_some() && !row.calibrated(self.time.utc) {
            return Err(Block::Untested);
        }
        if k.choice.needs_open() {
            if !self.policy.allow_open {
                return Err(Block::OpenGlobal);
            }
            if !row.open {
                return Err(Block::OpenRow);
            }
        }
        if !row.allows(cost) {
            return Err(match cost {
                Cost::Metered => Block::Metered,
                Cost::Veto => Block::Veto,
                _ => Block::Cost,
            });
        }
        Ok(())
    }
    pub fn standing(&self, row: &Row) -> Result<(), Block> {
        let k = &row.key;
        self.permits(row, true)?;
        if !self.facts.fresh(self.time.awake) {
            return Err(Block::Unknown);
        }
        let seen = self.facts.nearby.for_ssid(&k.choice.ssid);
        if seen.is_empty() {
            return Err(Block::Away);
        }
        let mut exact = false;
        for v in seen {
            if v.choice == k.choice && v.profile == k.profile {
                if v.possible {
                    return Ok(());
                }
                exact = true;
            }
        }
        Err(if exact {
            Block::Windows
        } else {
            Block::Security
        })
    }
    fn current(&self, choice: &Choice) -> bool {
        self.facts
            .current
            .as_ref()
            .is_some_and(|k| &k.choice == choice)
    }
    pub fn backup(&self, row: &Row) -> Result<(), Block> {
        if self.current(&row.key.choice) {
            return Err(Block::Current);
        }
        self.standing(row)?;
        if self.tried.contains(&row.key.choice) {
            return Err(Block::Tried);
        }
        Ok(())
    }
    pub fn next(&self) -> Option<&Row> {
        self.policy.rows.iter().find(|r| self.backup(r).is_ok())
    }
    pub fn summary(&self) -> (usize, usize, Option<&Row>) {
        let mut eligible = [None; MAX_ROWS];
        let (mut here, mut ready, mut next) = (0, 0, None);
        if !self.facts.fresh(self.time.awake) {
            return (0, 0, None);
        }
        for r in self.policy.rows.iter().take(MAX_ROWS) {
            let choice = &r.key.choice;
            if eligible[..here].contains(&Some(choice)) || self.standing(r).is_err() {
                continue;
            }
            eligible[here] = Some(choice);
            here += 1;
            if !self.current(choice) && !self.tried.contains(choice) {
                ready += 1;
                next.get_or_insert(r);
            }
        }
        (here, ready, next)
    }
}
