//! Private configuration, observed Windows facts and the shared queue evaluator.
//! No OS calls. Names are display data, never a network identity.
use serde::{Deserialize, Serialize};
use std::{collections::HashSet, sync::Arc};

pub type Id = u64;
pub type Guid = [u8; 16];
pub const DAY: u64 = 86_400;
pub const MAX_ROWS: usize = 32;

#[derive(Clone, Copy, Default, Debug)]
pub struct Time {
    /// Monotonic seconds excluding sleep. Only meaningful during this run.
    pub awake: u64,
    /// UTC seconds used for retention and dated consent.
    pub utc: u64,
}

#[derive(Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Choice {
    pub ssid: Vec<u8>,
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
            _ => self.ssid.iter().map(|b| format!("{b:02X}")).collect(),
        }
    }
}

pub fn clean(s: &str) -> String {
    s.chars().map(|c| if c.is_control() || matches!(c, '\u{061c}' | '\u{200b}'..='\u{200f}' | '\u{2028}'..='\u{202e}' | '\u{2060}'..='\u{206f}' | '\u{feff}') { '�' } else { c }).collect()
}

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Binding {
    pub adapter: Guid,
    // Exact case-sensitive Windows UTF-16, without a terminating NUL.
    pub profile: Vec<u16>,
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
        clean(&String::from_utf16_lossy(&self.profile))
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
    pub key: Binding,
    pub witnessed: u64,
    pub enabled: bool,
    pub open: bool,
    pub metered: bool,
    pub unknown: bool,
    pub retired: bool,
    pub echoes: [u64; 2],
}

impl Row {
    pub fn new(id: Id, key: Binding, now: u64) -> Self {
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
    pub hosts: Option<[String; 2]>,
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
        let mut ids = HashSet::new();
        self.rows.len() <= MAX_ROWS
            && (!self.armed || !self.rows.is_empty())
            && self.rows.iter().all(|r| {
                r.key.valid()
                    && Some(r.key.adapter) == self.adapter
                    && r.id != 0
                    && ids.insert(r.id)
            })
            && self.hosts.as_ref().is_none_or(valid_hosts)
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

#[derive(Clone)]
pub struct Device {
    pub id: Guid,
    pub name: String,
}

#[derive(Clone, PartialEq, Eq)]
pub struct Profile {
    pub name: Vec<u16>,
    pub scope: u32,
    pub cost: Cost,
}

#[derive(Clone)]
pub struct Visible {
    pub choice: Choice,
    pub profile: Vec<u16>,
    pub possible: bool,
    pub signal: u32,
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
#[derive(Default, Clone)]
pub struct Facts {
    pub devices: Arc<[Device]>,
    pub adapter: Option<Guid>,
    pub link: Link,
    pub current: Option<Binding>,
    pub profiles: Arc<[Profile]>,
    pub nearby: Arc<[Visible]>,
    pub scanned: Option<u64>,
    pub issue: Option<&'static str>,
    pub portal: bool,
    pub addressed: bool,
    pub signal: u32,
    pub index: u32,
}

impl Facts {
    pub fn fresh(&self, now: u64) -> bool {
        self.scanned.is_some_and(|t| t <= now && now - t < 60)
    }
    pub fn profile(&self, key: &Binding) -> Option<&Profile> {
        self.profiles
            .iter()
            .find(|p| p.name == key.profile && p.scope == key.scope)
    }
    pub fn cost(&self, key: &Binding) -> Cost {
        self.profile(key).map_or(Cost::Unknown, |p| p.cost)
    }
    pub fn can_witness(&self) -> Option<&Binding> {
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
        let mut all = HashSet::new();
        let mut saved = HashSet::new();
        let mut open = HashSet::new();
        let mut possible = HashSet::new();
        for v in self.nearby.iter() {
            let c = &v.choice;
            all.insert(c);
            let known = self.profiles.iter().any(|p| p.name == v.profile);
            if known {
                saved.insert(c);
            }
            if c.security() == "Open" {
                open.insert(c);
            }
            if v.possible && c.supported() && (known || c.needs_open()) {
                possible.insert(c);
            }
        }
        Some([all.len(), saved.len(), open.len(), possible.len()])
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
        if self.facts.profile(k).is_none() {
            return Err(Block::Missing);
        }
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
        let cost = self.facts.cost(k);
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
        let mut seen = false;
        let mut exact = false;
        let mut allowed = false;
        for v in self.facts.nearby.iter() {
            if v.choice.ssid != k.choice.ssid {
                continue;
            }
            seen = true;
            if v.choice == k.choice && v.profile == k.profile {
                exact = true;
                allowed |= v.possible;
            }
        }
        if !seen {
            return Err(Block::Away);
        }
        if !exact {
            return Err(Block::Security);
        }
        if !allowed {
            return Err(Block::Windows);
        }
        Ok(())
    }
    pub fn backup(&self, row: &Row) -> Result<(), Block> {
        if self
            .facts
            .current
            .as_ref()
            .is_some_and(|k| k.choice == row.key.choice)
        {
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
    pub fn counts(&self) -> (usize, usize) {
        let mut eligible = HashSet::new();
        let mut backups = HashSet::new();
        for r in &self.policy.rows {
            if self.standing(r).is_ok() {
                eligible.insert(&r.key.choice);
            }
            if self.backup(r).is_ok() {
                backups.insert(&r.key.choice);
            }
        }
        (eligible.len(), backups.len())
    }
}
