use crate::model::*;
use serde::{Deserialize, Serialize};
use std::sync::Arc;

// Only closed categories can reach the incident log or the clipboard.
#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Event {
    Armed,
    Paused,
    Edited,
    Removed,
    Retired,
    Windows,
    Lost,
    Ambiguous,
    Denied,
    Request,
    Joined,
    Rejected,
    Unresolved,
    Verified,
    Partial,
    Miss,
    Unknown,
    Portal,
    Outside,
    Attention,
    Paid,
    Expiry,
    Stable,
    Limited,
    Calibrated,
    Cancelled,
    Withdrawn,
}

impl Event {
    pub fn text(self) -> &'static str {
        match self {
            Self::Armed => "Recovery turned on",
            Self::Paused => "Recovery paused",
            Self::Edited => "Recovery preferences saved",
            Self::Removed => "Approval removed",
            Self::Retired => "Profile changed. Confirm it again",
            Self::Windows => "Windows connected independently",
            Self::Lost => "Wi-Fi link lost. Waiting for Windows",
            Self::Ambiguous => "Unexplained disconnect. Waiting for you",
            Self::Denied => "Windows refused access. Approval suspended",
            Self::Request => "NetBruh requested a saved profile",
            Self::Joined => "Windows confirmed the requested connection",
            Self::Rejected => "Windows could not complete the request",
            Self::Unresolved => "Connection outcome uncertain. Recovery held",
            Self::Verified => "Internet check passed on this Wi-Fi",
            Self::Partial => "One destination answered. Keeping Wi-Fi",
            Self::Miss => "Neither destination could be reached",
            Self::Unknown => "Internet check inconclusive",
            Self::Portal => "Sign-in may be required",
            Self::Outside => "Windows connected outside the order",
            Self::Attention => "Still offline after 15 minutes. Retrying less often",
            Self::Paid => "This connection may use paid data",
            Self::Expiry => "Review the last tested backup",
            Self::Stable => "Connection stable for four minutes",
            Self::Limited => "Internet checks stopped by data policy",
            Self::Calibrated => "Both checks passed on the current network",
            Self::Cancelled => "Previous request ended after a settings change",
            Self::Withdrawn => "Request withdrawn before reaching Windows",
        }
    }
}

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Entry {
    pub at: u64,
    pub event: Event,
    pub rank: u8,
}

#[derive(Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ledger {
    pub pending: Option<Id>,
    pub joins: Arc<[u64]>,
    pub scan: Option<u64>,
    pub test: Option<u64>,
    pub slot: Option<u64>,
    pub extra: Option<u64>,
    pub phase: u64,
    pub last_write: u64,
}

#[derive(Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Book {
    // Reserving a scan, join or check changes only the ledger. Keep
    // approvals and incident history shared with the last durable view.
    pub policy: Arc<Policy>,
    pub ledger: Ledger,
    pub history: Arc<Vec<Entry>>,
    // Runtime-only suffix awaiting JSON publication. Keep owner.nbd v1 compatible.
    #[serde(skip)]
    pub pending_logs: usize,
}

impl Book {
    pub fn policy_mut(&mut self) -> &mut Policy {
        Arc::make_mut(&mut self.policy)
    }
    pub fn history_mut(&mut self) -> &mut Vec<Entry> {
        Arc::make_mut(&mut self.history)
    }

    pub fn valid(&self) -> bool {
        self.policy.valid()
            && self.history.len() <= 256
            && self.ledger.joins.len() <= 3
            && self.ledger.phase < 120
    }
    // Appends prune future entries first, so the oldest/newest timestamps
    // bound the whole log. No full history pass on routine wakeups.
    pub fn prune_due(&self, utc: u64) -> bool {
        self.history
            .first()
            .is_some_and(|e| utc.saturating_sub(e.at) >= 7 * DAY)
            || self.history.last().is_some_and(|e| e.at > utc)
    }
    pub fn prune(&mut self, utc: u64) {
        // A clock correction can trim either end of a pending batch.
        let first = self.history.len().saturating_sub(self.pending_logs);
        self.pending_logs = self.history[first..]
            .iter()
            .filter(|e| e.at <= utc && utc - e.at < 7 * DAY)
            .count();
        self.history_mut()
            .retain(|e| e.at <= utc && utc - e.at < 7 * DAY);
    }
    pub fn log(&mut self, utc: u64, event: Event, id: Option<Id>) {
        if self.prune_due(utc) {
            self.prune(utc);
        }
        let rank = id.map_or(0, |id| self.policy.rank(id));
        self.pending_logs = (self.pending_logs + 1).min(256);
        let history = self.history_mut();
        if history.len() == 256 {
            history.remove(0);
        }
        history.push(Entry {
            at: utc - utc % 60,
            event,
            rank,
        });
    }
    pub fn revise(&mut self) {
        self.policy_mut().revision = self.policy.revision.saturating_add(1);
    }
    pub fn retire(&mut self, id: Id, utc: u64) {
        if let Some(row) = self
            .policy_mut()
            .rows
            .iter_mut()
            .find(|r| r.id == id && !r.retired)
        {
            row.retired = true;
            row.echoes = [0, 0];
            row.metered = false;
            row.unknown = false;
            row.open = false;
            self.revise();
            self.log(utc, Event::Retired, Some(id));
        }
    }
}
