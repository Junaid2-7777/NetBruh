use crate::{book::*, engine::*, model::*};
use std::sync::Arc;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum OptionKey {
    Open,
    Ambiguous,
    Offline,
    Same,
    Enabled(Id),
    Metered(Id),
    Unknown(Id),
    AcceptOpen(Id),
}

#[derive(Clone)]
pub enum Change {
    Use(Guid),
    Add(Arc<Binding>),
    Order(Vec<Id>),
    Forget(Id),
    Set(OptionKey, bool),
    Hosts(Option<Arc<[String; 2]>>),
    Arm(Option<Arc<Binding>>),
    Pause,
    ClearToday(crate::win::calendar::Date),
}

#[derive(Clone)]
pub enum Action {
    Edit(u64, Change),
    Discover,
    Refresh,
    Startup(bool),
    Check(Id, u64),
    Try(Offer),
    Acknowledge,
    Sample(usize),
    SampleJoin(usize),
    SampleAccess,
    Session(bool),
    Sleep,
    Wake,
    Quit,
}

#[derive(Clone, PartialEq, Eq)]
pub struct View {
    pub book: Book,
    pub facts: Facts,
    pub time: Time,
    pub status: Status,
    pub checked: Option<(u64, ResultKind)>,
    pub until: Option<u64>,
    pub scanning: bool,
    pub probing: bool,
    pub scan_after: u64,
    pub test_after: u64,
    pub offer: Option<Offer>,
    pub tried: Tried,
    pub startup: Option<bool>,
    pub demo: bool,
    pub note: Option<&'static str>,
}

impl Default for View {
    fn default() -> Self {
        Self {
            book: Book::default(),
            facts: Facts::default(),
            time: Time::default(),
            status: Status::Setup,
            checked: None,
            until: None,
            scanning: false,
            probing: false,
            scan_after: 0,
            test_after: 0,
            offer: None,
            tried: Tried::default(),
            startup: None,
            demo: false,
            note: None,
        }
    }
}
impl View {
    pub fn queue(&self) -> Queue<'_> {
        Queue {
            policy: &self.book.policy,
            facts: &self.facts,
            time: self.time,
            tried: &self.tried,
        }
    }
}

type Failure = &'static str;

// Mutate a private draft, never an unvalidated replacement supplied by the UI.
// Preview uses the same settings and permission rules with a memory-only book.
pub fn edit(
    b: &mut Book,
    f: &Facts,
    t: Time,
    revision: u64,
    change: Change,
    new_id: Id,
) -> Result<(), Failure> {
    if b.policy.revision != revision && !matches!(change, Change::Pause | Change::ClearToday(_)) {
        return Err("The list changed. Review the updated order.");
    }
    let p = Arc::make_mut(&mut b.policy);
    let mut event = Event::Edited;
    let mut subject = None;
    let missing = "That approval is no longer available.";
    match change {
        Change::ClearToday(day) => {
            use crate::win::calendar::local;
            if local(t.utc).is_none_or(|now| now.date != day) {
                return Err("The date changed. Open Clear history again.");
            }
            b.history_mut()
                .retain(|e| local(e.at).is_none_or(|at| at.date != day));
            b.pending_logs = 0;
            return Ok(());
        }
        Change::Use(id) => {
            if !f.devices.iter().any(|d| d.id == id) {
                return Err("That adapter is no longer available.");
            }
            if p.adapter != Some(id) {
                if b.ledger.pending.is_some() {
                    return Err("Resolve the previous request before changing adapters.");
                }
                *p = Policy {
                    adapter: Some(id),
                    revision: p.revision,
                    ..Policy::default()
                };
            }
        }
        Change::Add(key) => {
            if f.can_witness() != Some(&key) || p.adapter != Some(key.adapter) {
                return Err("Wi-Fi changed. Review the connected network again.");
            }
            if let Some(index) = p
                .rows
                .iter()
                .position(|r| r.key.profile == key.profile && r.key.choice.ssid == key.choice.ssid)
            {
                if p.rows[index].key == key && !p.rows[index].retired {
                    return Err("This network is already in your order.");
                }
                p.rows[index] = Row::new(new_id, key, t.utc);
            } else {
                if p.rows.len() >= MAX_ROWS {
                    return Err("Your order can hold up to 32 networks.");
                }
                p.rows.push(Row::new(new_id, key, t.utc));
            }
            subject = Some(new_id);
        }
        Change::Order(ids) => {
            if ids.len() != p.rows.len() {
                return Err(missing);
            }
            // Each requested ID must still occur in the unused suffix.
            // A repeated or unknown ID rejects this private draft.
            for (at, id) in ids.into_iter().enumerate() {
                let suffix = &mut p.rows[at..];
                let index = suffix.iter().position(|r| r.id == id).ok_or(missing)?;
                suffix.swap(0, index);
            }
        }
        Change::Forget(id) => {
            if p.row(id).is_none() {
                return Err(missing);
            }
            p.rows.retain(|r| r.id != id);
            event = Event::Removed;
        }
        Change::Set(k, on) => match k {
            OptionKey::Open => p.allow_open = on,
            OptionKey::Ambiguous => p.retry_ambiguous = on,
            OptionKey::Offline => p.start_offline = on,
            OptionKey::Same => p.retry_alone = on,
            OptionKey::Enabled(id)
            | OptionKey::Metered(id)
            | OptionKey::Unknown(id)
            | OptionKey::AcceptOpen(id) => {
                let row = p
                    .rows
                    .iter_mut()
                    .find(|r| r.id == id && !r.retired)
                    .ok_or(missing)?;
                match k {
                    OptionKey::Enabled(_) => row.enabled = on,
                    OptionKey::Metered(_) => row.metered = on,
                    OptionKey::Unknown(_) => row.unknown = on,
                    OptionKey::AcceptOpen(_)
                        if row.key.choice.needs_open() && (!on || p.allow_open) =>
                    {
                        row.open = on
                    }
                    _ => return Err("Enable open Wi-Fi in Settings first."),
                }
                subject = Some(id);
            }
        },
        Change::Hosts(pair) => {
            if pair.as_ref().is_some_and(|h| !valid_hosts(h)) {
                return Err("Use two different public hostnames without https:// or paths.");
            }
            if p.hosts != pair {
                p.armed = false;
                p.hosts = pair;
                for r in &mut p.rows {
                    r.echoes = [0, 0];
                }
            }
        }
        Change::Arm(current) => {
            if current != f.current {
                return Err("Wi-Fi changed. Review recovery again.");
            }
            if f.adapter != p.adapter
                || !matches!(f.link, Link::Down | Link::Joined)
                || b.ledger.pending.is_some()
            {
                return Err("Wait for a stable Wi-Fi adapter before arming.");
            }
            if !p
                .rows
                .iter()
                .any(|r| r.enabled && !r.retired && (p.hosts.is_none() || r.calibrated(t.utc)))
            {
                return Err("Approve an enabled network and complete any required checks first.");
            }
            p.armed = true;
            event = Event::Armed;
        }
        Change::Pause => {
            p.armed = false;
            event = Event::Paused;
        }
    }
    if !p.rows.iter().any(|r| r.enabled && !r.retired) {
        p.armed = false;
    }
    if !p.valid() {
        return Err("Couldn’t save those settings.");
    }
    b.revise();
    b.log(t.utc, event, subject);
    Ok(())
}
