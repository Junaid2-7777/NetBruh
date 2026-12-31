//! Single-writer recovery state. Effects are proposals. The worker re-reads
//! Windows state and durably reserves each action before it can leave the process.
use crate::{book::*, model::*};
use std::sync::Arc;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Check {
    Scheduled(u64),
    Extra(u64),
    Enroll,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ResultKind {
    Good,
    Partial,
    Miss,
    Dns,
    Route,
    Policy,
    Captive,
    Unclear,
}
impl ResultKind {
    pub fn text(self) -> &'static str {
        match self {
            Self::Good => "Internet verified",
            Self::Partial => "Partial internet access",
            Self::Miss => "Internet may be unavailable",
            Self::Dns => "Name lookup failed",
            Self::Route => "No usable Wi-Fi route",
            Self::Policy => "Direct Wi-Fi path unavailable",
            Self::Captive => "Sign-in may be required",
            Self::Unclear => "Couldn’t verify internet",
        }
    }
    pub fn positive(self) -> bool {
        matches!(self, Self::Good | Self::Partial)
    }
}

#[derive(Clone, Copy)]
pub struct Outcome {
    pub result: ResultKind,
    pub echoes: [bool; 2],
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Join {
    Automatic,
    Once,
    Same,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Effect {
    Scan,
    Connect(Id, Join),
    Probe(Id, Check),
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Setup,
    Paused,
    Unavailable,
    Off,
    Addressing,
    Settling,
    Outside,
    Idle,
    Disconnected,
    Ambiguous,
    Waiting,
    Looking,
    Backoff,
    Joining,
    Unresolved,
    Checking,
    NeedCheck,
    NeedConsent,
    Healthy,
    Limited,
    Miss,
    Failed,
    Portal,
    Unclear,
    ManualDone,
    Late,
    Store,
    Session,
}

impl Status {
    pub fn text(self) -> &'static str {
        match self {
            Self::Setup => "Choose your Wi-Fi adapter",
            Self::Paused => "Recovery paused",
            Self::Unavailable => "Wi-Fi unavailable",
            Self::Off => "Wi-Fi is turned off",
            Self::Addressing => "Waiting for an IP address",
            Self::Settling => "Waiting for Windows",
            Self::Outside => "Connected outside your order",
            Self::Idle => "Monitoring link loss",
            Self::Disconnected => "No Wi-Fi connection",
            Self::Ambiguous => "Unexplained disconnect",
            Self::Waiting => "Waiting for Windows to reconnect",
            Self::Looking => "Checking nearby networks",
            Self::Backoff => "Waiting for an approved network",
            Self::Joining => "Connecting to a saved network",
            Self::Unresolved => "Windows may still be connecting",
            Self::Checking => "Checking internet",
            Self::NeedCheck => "Needs a test while connected",
            Self::NeedConsent => "Waiting for network approval",
            Self::Healthy => "Internet verified",
            Self::Limited => "Partial internet access",
            Self::Miss => "Internet may be unavailable",
            Self::Failed => "Looking for a backup",
            Self::Portal => "Sign-in may be required",
            Self::Unclear => "Couldn’t verify this connection",
            Self::ManualDone => "One attempt complete",
            Self::Late => "Still offline after 15 minutes",
            Self::Store => "Private settings unavailable",
            Self::Session => "Waiting for the owner session",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Offer {
    pub target: Id,
    pub from: Id,
    pub revision: u64,
    pub epoch: u64,
    pub reason: ResultKind,
}

#[derive(Clone, Copy)]
pub struct Attempt {
    pub id: Id,
    pub kind: Join,
    pub since: u64,
    pub revision: u64,
}

#[derive(Default)]
struct Incident {
    since: Option<u64>,
    stable: Option<u64>,
    attention: bool,
    tried: Tried,
    backoff: usize,
    retry_at: u64,
    failed_at: Option<u64>,
    same_used: bool,
}

pub struct Engine {
    pub status: Status,
    pub until: Option<u64>,
    pub checked: Option<(u64, ResultKind)>,
    pub attempt: Option<Attempt>,
    pub scanning: Option<u64>,
    pub probing: bool,
    pub offer: Option<Offer>,
    pub epoch: u64,
    pub scan_after: u64,
    pub test_after: u64,
    join_times: Vec<u64>,
    startup_until: u64,
    dropped: Option<(Choice, u64)>,
    explicit_start: bool,
    ambiguous: bool,
    incident: Incident,
    misses: u8,
    last_miss: Option<u64>,
    manual_done: bool,
    joined_at: u64,
    paid_at: Option<u64>,
    reminded: bool,
    expiry_notified: Option<u64>,
    needs_extra: bool,
    next_slot: u64,
    next_check: u64,
    observed: bool,
    last_key: Option<Arc<Binding>>,
}

impl Engine {
    pub fn new(b: &Book, t: Time) -> Self {
        let phase = b.ledger.phase;
        let slot = (t.utc + phase) / 120;
        let next = 120 - (t.utc + phase) % 120;
        let recently = |stamp: u64, len| t.utc.saturating_sub(stamp) < len;
        Self {
            status: Status::Setup,
            until: None,
            checked: None,
            attempt: None,
            scanning: None,
            probing: false,
            offer: None,
            epoch: 0,
            // Restart can lose opportunities, never refund an outstanding debit.
            scan_after: if b.ledger.scan.is_some_and(|v| recently(v, 60)) {
                t.awake + 60
            } else {
                0
            },
            test_after: if b.ledger.test.is_some_and(|v| recently(v, 60)) {
                t.awake + 60
            } else {
                0
            },
            join_times: b
                .ledger
                .joins
                .iter()
                .filter(|&&v| recently(v, 120))
                .map(|_| t.awake)
                .collect(),
            startup_until: t.awake + 20,
            dropped: None,
            explicit_start: false,
            ambiguous: false,
            incident: Incident::default(),
            misses: 0,
            last_miss: None,
            manual_done: false,
            joined_at: t.awake,
            paid_at: None,
            reminded: false,
            expiry_notified: None,
            needs_extra: false,
            next_slot: slot + 1,
            next_check: t.awake + next,
            observed: false,
            last_key: None,
        }
    }

    pub fn tried(&self) -> &Tried {
        &self.incident.tried
    }

    pub fn invalidate(&mut self) {
        self.epoch = self.epoch.wrapping_add(1);
        self.checked = None;
        self.break_run();
        self.offer = None;
        self.incident.stable = None;
        self.needs_extra = true;
    }

    pub fn reset(&mut self, now: u64, arm_here: bool) {
        self.invalidate();
        self.dropped = None;
        self.incident = Incident::default();
        self.explicit_start = arm_here;
        self.ambiguous = false;
        self.manual_done = false;
        self.startup_until = now + if arm_here { 8 } else { 20 };
        self.observed = false;
        self.last_key = None;
    }

    fn break_run(&mut self) {
        self.misses = 0;
        self.last_miss = None;
        self.incident.failed_at = None;
    }
    fn start(&mut self, now: u64) {
        self.incident.since.get_or_insert(now);
    }
    fn tried_once(&mut self, choice: &Choice) {
        if !self.incident.tried.contains(choice) {
            self.incident.tried.push(choice.clone());
        }
    }

    pub fn observe(&mut self, b: &mut Book, f: &Facts, t: Time) {
        if matches!(f.link, Link::Changing) {
            self.invalidate();
            return;
        }
        let now = t.awake;
        if matches!(f.link, Link::Unavailable | Link::RadioOff) {
            self.invalidate();
            self.dropped = None;
            self.last_key = None;
            self.observed = false;
            self.explicit_start = false;
            return;
        }
        // An association that predates observation is a baseline. We do
        // not know which actor made that connection.
        let had_observation = self.observed;
        self.observed = true;
        if f.current != self.last_key {
            let old = self.last_key.take();
            self.invalidate();
            self.paid_at = None;
            self.reminded = false;
            self.incident.retry_at = 0;
            self.incident.backoff = 0;
            self.last_key = f.current.clone();
            self.joined_at = now;
            self.explicit_start = false;
            self.ambiguous = false;
            if f.link == Link::Down
                && self.attempt.is_none()
                && b.ledger.pending.is_none()
                && b.policy.armed
            {
                if let Some(r) = b
                    .policy
                    .rows
                    .iter()
                    .find(|r| r.enabled && !r.retired && Some(&r.key) == old.as_ref())
                {
                    self.incident = Incident::default();
                    self.dropped = Some((r.key.choice.clone(), now));
                    let id = r.id;
                    b.log(t.utc, Event::Lost, Some(id));
                }
            } else if f.link == Link::Joined {
                self.dropped = None;
                if self.attempt.is_none() && b.ledger.pending.is_none() {
                    self.manual_done = false;
                    let current = b.policy.current(f).map(|r| r.id);
                    if b.policy.armed && had_observation {
                        b.log(
                            t.utc,
                            if current.is_some() {
                                Event::Windows
                            } else {
                                Event::Outside
                            },
                            current,
                        );
                    }
                }
            }
        }
        if f.portal && self.checked.map(|c| c.1) != Some(ResultKind::Captive) {
            self.invalidate();
            self.checked = Some((now, ResultKind::Captive));
            if b.policy.armed {
                let current = b.policy.current(f).map(|r| r.id);
                b.log(t.utc, Event::Portal, current);
            }
        }
        if let Some(r) = b.policy.current(f) {
            let id = r.id;
            if b.policy.armed && f.cost(&r.key) != Cost::Free {
                if self.paid_at.is_none()
                    || (!self.reminded && now >= self.paid_at.unwrap_or(now) + 1800)
                {
                    self.reminded = self.paid_at.is_some();
                    self.paid_at = Some(now);
                    b.log(t.utc, Event::Paid, Some(id));
                }
            } else {
                self.paid_at = None;
                self.reminded = false;
            }
        }
    }

    pub fn reserve(&mut self, b: &mut Book, f: &mut Facts, effect: Effect, t: Time) {
        self.offer = None;
        match effect {
            Effect::Scan => {
                b.ledger.scan = Some(t.utc);
                self.scanning = Some(t.awake + 4);
                self.scan_after = t.awake + 60;
                f.scanned = None;
            }
            Effect::Connect(id, kind) => {
                if let Some(r) = b.policy.row(id) {
                    self.tried_once(&r.key.choice);
                }
                if kind == Join::Same {
                    self.incident.same_used = true;
                }
                self.manual_done = kind == Join::Once;
                self.invalidate();
                self.attempt = Some(Attempt {
                    id,
                    kind,
                    since: t.awake,
                    revision: b.policy.revision,
                });
                b.ledger.pending = Some(id);
                self.join_times.retain(|s| t.awake < *s + 120);
                self.join_times.push(t.awake);
                let previous = &b.ledger.joins;
                b.ledger.joins = previous[previous.len().saturating_sub(2)..]
                    .iter()
                    .copied()
                    .chain(std::iter::once(t.utc))
                    .collect();
                // A durable reservation keeps a crash from refunding a token.
                // Only the Windows call site can report an actual request.
            }
            Effect::Probe(_, kind) => {
                self.probing = true;
                match kind {
                    Check::Scheduled(slot) => {
                        b.ledger.slot = Some(slot);
                        self.next_check += 120;
                        self.next_slot += 1;
                    }
                    Check::Extra(slot) => {
                        b.ledger.extra = Some(slot);
                    }
                    Check::Enroll => {
                        b.ledger.test = Some(t.utc);
                        self.test_after = t.awake + 60;
                    }
                }
                self.needs_extra = false;
            }
        }
    }

    pub fn withdraw(&mut self, b: &mut Book, t: Time) {
        let Some(a) = self.attempt.take() else { return };
        b.ledger.pending = None;
        b.log(t.utc, Event::Withdrawn, Some(a.id));
        self.invalidate();
        // Do not promote a withdrawn request into a new reason to switch.
        if a.kind == Join::Once {
            self.manual_done = true;
        }
    }

    pub fn finish_join(&mut self, b: &mut Book, t: Time, success: bool, denied: bool) {
        let Some(a) = self.attempt.take() else { return };
        b.ledger.pending = None;
        let changed = b.policy.revision != a.revision || !b.policy.armed;
        if denied {
            b.retire(a.id, t.utc);
        }
        b.log(
            t.utc,
            match (changed, success, denied) {
                (true, _, _) => Event::Cancelled,
                (_, true, _) => Event::Joined,
                (_, _, true) => Event::Denied,
                _ => Event::Rejected,
            },
            Some(a.id),
        );
        self.invalidate();
        self.joined_at = t.awake;
        if success {
            self.dropped = None;
        } else if a.kind == Join::Automatic && !changed && self.last_key.is_none() {
            self.explicit_start = true;
        }
        if changed || a.kind == Join::Once {
            self.manual_done = true;
        }
    }

    pub fn complete(&mut self, b: &mut Book, id: Id, kind: Check, result: Outcome, t: Time) {
        self.probing = false;
        let Some(index) = b.policy.rows.iter().position(|r| r.id == id) else {
            return;
        };
        let calibrated = b.policy.rows[index].calibrated(t.utc);
        if (calibrated && result.echoes.contains(&true)) || result.echoes == [true, true] {
            let row = &mut b.policy_mut().rows[index];
            for (stamp, ok) in row.echoes.iter_mut().zip(result.echoes) {
                if ok {
                    *stamp = t.utc;
                }
            }
        }
        let now = t.awake;
        let previous = self.checked.map(|c| c.1);
        let mut what = result.result;
        if !matches!(kind, Check::Scheduled(_)) && what == ResultKind::Miss {
            what = ResultKind::Unclear;
        }
        self.checked = Some((now, what));
        let event = if what.positive() {
            self.break_run();
            self.incident.stable.get_or_insert(now);
            self.manual_done = false;
            if kind == Check::Enroll && result.echoes == [true, true] {
                Event::Calibrated
            } else if what == ResultKind::Partial {
                Event::Partial
            } else {
                Event::Verified
            }
        } else if let (Check::Scheduled(slot), ResultKind::Miss, true) = (kind, what, calibrated) {
            self.incident.stable = None;
            self.misses = if self.last_miss == slot.checked_sub(1) {
                self.misses.saturating_add(1)
            } else {
                1
            };
            self.last_miss = Some(slot);
            if self.misses >= 2 {
                self.start(now);
                self.incident.failed_at.get_or_insert(now);
                self.tried_once(&b.policy.row(id).unwrap().key.choice);
                self.manual_done = false;
            }
            Event::Miss
        } else {
            self.incident.stable = None;
            self.break_run();
            if what == ResultKind::Captive {
                Event::Portal
            } else {
                Event::Unknown
            }
        };
        if previous != Some(what) || kind == Check::Enroll || self.misses == 2 {
            b.log(t.utc, event, Some(id));
        }
    }

    fn wait(&mut self, status: Status, until: u64) -> Option<Effect> {
        self.status = status;
        self.until = Some(until);
        None
    }
    fn hold(&mut self, status: Status) -> Option<Effect> {
        self.status = status;
        None
    }
    fn scan(&mut self, now: u64) -> Option<Effect> {
        if let Some(deadline) = self.scanning {
            return self.wait(Status::Looking, deadline);
        }
        if now < self.scan_after {
            return self.wait(Status::Backoff, self.scan_after);
        }
        self.status = Status::Looking;
        Some(Effect::Scan)
    }
    fn quota(&mut self, now: u64) -> bool {
        self.join_times.retain(|s| now < s + 120);
        self.join_times.len() < 3
    }
    pub fn arm_offline(&mut self) {
        self.explicit_start = true;
    }
    pub fn backing_off(&self, now: u64) -> bool {
        self.incident.retry_at > now
    }
    pub fn fresh_list(&mut self, previous: &Nearby, q: &Queue<'_>) {
        if let Some(row) = q.next() {
            if !previous
                .for_ssid(&row.key.choice.ssid)
                .iter()
                .any(|v| v.choice == row.key.choice)
            {
                self.incident.retry_at = 0;
            }
        }
    }

    pub fn decide(&mut self, b: &mut Book, f: &Facts, t: Time, unlocked: bool) -> Option<Effect> {
        self.until = None;
        self.offer = None;
        let now = t.awake;
        if let Some(a) = self.attempt {
            if now >= a.since + 20 {
                self.attempt = None;
                b.log(t.utc, Event::Unresolved, Some(a.id));
            } else {
                return self.wait(
                    if a.revision == b.policy.revision {
                        Status::Joining
                    } else {
                        Status::Unresolved
                    },
                    a.since + 20,
                );
            }
        }
        if b.ledger.pending.is_some() {
            return self.hold(Status::Unresolved);
        }
        if b.policy.adapter.is_none() {
            return self.hold(Status::Setup);
        }
        if !b.policy.armed {
            return self.hold(Status::Paused);
        }
        if f.adapter != b.policy.adapter || f.link == Link::Unavailable {
            return self.hold(Status::Unavailable);
        }
        if f.link == Link::RadioOff {
            return self.hold(Status::Off);
        }
        if f.link == Link::Changing {
            return self.wait(Status::Settling, now + 5);
        }
        if self.probing {
            return self.hold(Status::Checking);
        }
        if now < self.startup_until {
            return self.wait(Status::Settling, self.startup_until);
        }
        if let Some(since) = self.incident.since {
            if self.incident.stable.is_some_and(|start| now >= start + 240)
                && (b.policy.hosts.is_none()
                    || self
                        .checked
                        .is_some_and(|(at, k)| k.positive() && now <= at + 132))
            {
                self.incident = Incident::default();
                let current = b.policy.current(f).map(|r| r.id);
                b.log(t.utc, Event::Stable, current);
            } else if !self.incident.attention
                && self.incident.stable.is_none()
                && now >= since + 900
            {
                self.incident.attention = true;
                b.log(t.utc, Event::Attention, None);
            }
        }
        if f.link == Link::Joined {
            let Some(r) = b.policy.current(f) else {
                self.incident = Incident::default();
                return self.hold(Status::Outside);
            };
            let id = r.id;
            if b.policy.hosts.is_none() {
                self.incident.stable.get_or_insert(now);
                return self.hold(if f.portal {
                    Status::Portal
                } else {
                    Status::Idle
                });
            }
            let q = Queue {
                policy: &b.policy,
                facts: f,
                time: t,
                tried: &self.incident.tried,
            };
            if let Err(reason) = q.permits(r, true) {
                self.invalidate();
                return self.hold(if reason == Block::Untested {
                    Status::NeedCheck
                } else {
                    Status::NeedConsent
                });
            }

            if !f.addressed && !f.portal {
                if self.checked.map(|c| c.1) != Some(ResultKind::Route) {
                    self.invalidate();
                }
                if now < self.joined_at + 15 {
                    return self.wait(Status::Addressing, self.joined_at + 15);
                }
                // A missing address is inconclusive, never a transport vote.
                self.checked = Some((now, ResultKind::Route));
                if unlocked && !self.manual_done && self.quota(now) {
                    let q = Queue {
                        policy: &b.policy,
                        facts: f,
                        time: t,
                        tried: &self.incident.tried,
                    };
                    if let Some(target) = q.next() {
                        self.offer = Some(Offer {
                            target: target.id,
                            from: id,
                            revision: b.policy.revision,
                            epoch: self.epoch,
                            reason: ResultKind::Route,
                        });
                    }
                }
                return self.hold(Status::Unclear);
            }
            let expiry = b
                .policy
                .rows
                .iter()
                .filter(|row| row.enabled && !row.retired && row.key.choice != r.key.choice)
                .map(Row::expires)
                .max()
                .unwrap_or(0);
            if expiry > 0 && expiry <= t.utc + 7 * DAY {
                let key = if t.utc >= expiry { 0 } else { expiry };
                if self.expiry_notified != Some(key) {
                    self.expiry_notified = Some(key);
                    b.log(t.utc, Event::Expiry, None);
                }
            }
            // Skip missed periods entirely. One complete scheduled result per slot.
            if now > self.next_check + 15 {
                // A late wake must not turn two missed slots into two checks
                // seconds apart. Preserve phase and wait for the next slot.
                let lost = (now - self.next_check) / 120 + 1;
                self.next_slot += lost;
                self.next_check += lost * 120;
                self.invalidate();
            }
            if !f.portal && now >= self.next_check {
                if b.ledger.slot.is_some_and(|spent| spent >= self.next_slot) {
                    self.next_slot += 1;
                    self.next_check += 120;
                    self.invalidate();
                    return self.wait(Status::Checking, self.next_check);
                }
                self.status = Status::Checking;
                return Some(Effect::Probe(id, Check::Scheduled(self.next_slot)));
            }
            let slot = self.next_slot.saturating_sub(1);
            if !f.portal
                && self.needs_extra
                && b.ledger.extra.is_none_or(|v| v < slot)
                && now >= self.joined_at + 3
            {
                self.status = Status::Checking;
                return Some(Effect::Probe(id, Check::Extra(slot)));
            }
            if self.misses < 2 || f.portal {
                let status = if f.portal {
                    Status::Portal
                } else {
                    match self.checked.map(|c| c.1) {
                        Some(ResultKind::Good) => Status::Healthy,
                        Some(ResultKind::Partial) => Status::Limited,
                        Some(ResultKind::Miss) => Status::Miss,
                        Some(ResultKind::Captive) => Status::Portal,
                        Some(_) => Status::Unclear,
                        None => Status::Checking,
                    }
                };
                if unlocked
                    && !self.manual_done
                    && matches!(status, Status::Unclear | Status::Portal)
                    && self.quota(now)
                {
                    let q = Queue {
                        policy: &b.policy,
                        facts: f,
                        time: t,
                        tried: &self.incident.tried,
                    };
                    if let Some(target) = q.next() {
                        self.offer = Some(Offer {
                            target: target.id,
                            from: id,
                            revision: b.policy.revision,
                            epoch: self.epoch,
                            reason: if status == Status::Portal {
                                ResultKind::Captive
                            } else {
                                self.checked
                                    .map_or(ResultKind::Unclear, |(_, reason)| reason)
                            },
                        });
                    }
                }
                let due = if self.needs_extra && now < self.joined_at + 3 {
                    self.joined_at + 3
                } else {
                    self.next_check
                };
                return if f.portal {
                    self.hold(status)
                } else {
                    self.wait(status, due)
                };
            }
        } else {
            if self.manual_done {
                return self.hold(Status::ManualDone);
            }
            if self.ambiguous {
                return self.hold(Status::Ambiguous);
            }
            if let Some((lost, at)) = &self.dropped {
                if !self.explicit_start {
                    if !f.fresh(now) || f.scanned.is_none_or(|s| s < *at) {
                        return self.scan(now);
                    }
                    let present = !f.nearby.for_ssid(&lost.ssid).is_empty();
                    if present && !b.policy.retry_ambiguous {
                        self.ambiguous = true;
                        b.log(t.utc, Event::Ambiguous, None);
                        return self.hold(Status::Ambiguous);
                    }
                    let until = *at + if present { 30 } else { 8 };
                    if now < until {
                        return self.wait(Status::Waiting, until);
                    }
                    self.explicit_start = true;
                }
            }
            if !self.explicit_start {
                return self.hold(Status::Disconnected);
            }
            self.start(now);
        }
        // Reaching here requires either qualified link loss or two current votes.
        if now < self.incident.retry_at {
            return self.wait(
                if self.incident.attention {
                    Status::Late
                } else {
                    Status::Backoff
                },
                self.incident.retry_at,
            );
        }
        if !f.fresh(now) {
            return self.scan(now);
        }
        if !self.quota(now) {
            return self.wait(Status::Backoff, self.join_times[0] + 120);
        }
        let q = Queue {
            policy: &b.policy,
            facts: f,
            time: t,
            tried: &self.incident.tried,
        };
        if let Some(r) = q.next() {
            self.status = Status::Failed;
            return Some(Effect::Connect(r.id, Join::Automatic));
        }
        if b.policy.retry_alone
            && self.misses >= 2
            && !self.incident.same_used
            && self.incident.failed_at.is_some_and(|at| now >= at + 300)
        {
            if let Some(r) = b.policy.current(f) {
                let untried = Queue { tried: &[], ..q };
                if untried.next().is_none() && untried.standing(r).is_ok() {
                    return Some(Effect::Connect(r.id, Join::Same));
                }
            }
        }
        let wait = if self.incident.attention {
            300
        } else {
            [30, 60, 120, 300][self.incident.backoff]
        };
        self.incident.backoff = (self.incident.backoff + 1).min(3);
        self.incident.tried.truncate(0);
        self.incident.retry_at = now + wait;
        self.wait(
            if self.incident.attention {
                Status::Late
            } else {
                Status::Backoff
            },
            now + wait,
        )
    }

    pub fn wake_in(&self, now: u64, checks: bool) -> u64 {
        let mut delay = 120;
        for when in [
            self.until,
            self.incident
                .since
                .filter(|_| !self.incident.attention && self.incident.stable.is_none())
                .map(|s| s + 900),
            self.incident
                .stable
                .filter(|_| self.incident.since.is_some())
                .map(|s| s + 240),
            self.paid_at.filter(|_| !self.reminded).map(|s| s + 1800),
            checks.then_some(self.next_check),
        ]
        .into_iter()
        .flatten()
        {
            if when > now {
                delay = delay.min(when - now);
            }
        }
        delay
    }
}
