//! A single owner thread holds the WLAN handle and the durable policy.
//! Callbacks only copy observations into a bounded inbox. Neither the window
//! nor the HTTPS worker can issue a join.
use crate::{
    book::*,
    engine::*,
    logs,
    model::*,
    view::*,
    win::{
        self,
        storage::{self, Store},
        wlan::{self, Client, Notice},
    },
};
use std::{
    sync::{
        atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering::SeqCst},
        mpsc::{self, SyncSender},
        Arc, Mutex, OnceLock,
    },
    thread,
    time::{Duration, Instant},
};
use windows_sys::Win32::{Foundation::ERROR_ACCESS_DENIED, UI::WindowsAndMessaging::PostMessageW};

enum Input {
    Action(Action),
    Changed(Notice),
    Result {
        run: u64,
        id: Id,
        epoch: u64,
        generation: u64,
        kind: Check,
        outcome: Outcome,
    },
}

static INBOX: OnceLock<SyncSender<Input>> = OnceLock::new();
static LATEST: Mutex<Option<View>> = Mutex::new(None);
static GENERATION: AtomicU64 = AtomicU64::new(0);
static PUBLISHING: AtomicUsize = AtomicUsize::new(0);
static STOP: AtomicBool = AtomicBool::new(false);
static EXIT: AtomicBool = AtomicBool::new(false);
static DIRTY: AtomicBool = AtomicBool::new(false);
// A TLS provider call can outlive its usefulness. Keep at most one
// round in memory even if the operating system is slow to return.
static CHECK_RUNNING: AtomicBool = AtomicBool::new(false);

fn valid(g: u64) -> bool {
    PUBLISHING.load(SeqCst) == 0
        && !STOP.load(SeqCst)
        && !EXIT.load(SeqCst)
        && !DIRTY.load(SeqCst)
        && GENERATION.load(SeqCst) == g
}

fn push(input: Input) {
    let Some(channel) = INBOX.get() else { return };
    PUBLISHING.fetch_add(1, SeqCst);
    if !matches!(
        input,
        Input::Result { .. }
            | Input::Changed(Notice::Scan(..))
            | Input::Action(Action::Refresh | Action::Startup(_))
    ) {
        GENERATION.fetch_add(1, SeqCst);
    }
    if channel.try_send(input).is_err() {
        DIRTY.store(true, SeqCst);
    }
    PUBLISHING.fetch_sub(1, SeqCst);
}

fn notify(n: Notice) {
    push(Input::Changed(n));
}

pub struct Live {
    handle: Option<thread::JoinHandle<()>>,
}
impl Live {
    pub fn new() -> Self {
        Self { handle: None }
    }
}
impl crate::ui::Driver for Live {
    fn begin(&mut self, window: isize, tray: bool) -> View {
        let (tx, rx) = mpsc::sync_channel(64);
        let _ = INBOX.set(tx);
        self.handle = Some(thread::spawn(move || {
            let mut owner = Owner::new(tray);
            let mut input = None;
            let mut batch = Vec::new();
            loop {
                batch.extend(input.take());
                // Route and association notifications often arrive in a burst.
                // Stop collecting immediately for a control, intent or terminal result.
                let end = Instant::now() + Duration::from_millis(160);
                while batch.len() < 64
                    && matches!(
                        batch.last(),
                        Some(Input::Changed(Notice::Changed(_) | Notice::Route))
                    )
                {
                    if STOP.load(SeqCst) || EXIT.load(SeqCst) || Instant::now() >= end {
                        break;
                    }
                    match rx.recv_timeout(end.saturating_duration_since(Instant::now())) {
                        Ok(message) => batch.push(message),
                        Err(_) => break,
                    }
                }
                let generation = GENERATION.load(SeqCst);
                batch.extend(rx.try_iter().take(65 - batch.len()));
                owner.step(&mut batch, generation);
                if batch.capacity() > 8 {
                    // Keep the common small batch. Release exceptional bursts.
                    batch = Vec::new();
                }
                if EXIT.load(SeqCst) {
                    break;
                }
                let now = win::now();
                let mut lock = LATEST.lock().unwrap();
                let post = lock.is_none();
                let mut view = owner.view(now);
                if view.note.is_none() {
                    view.note = lock.as_ref().and_then(|v| v.note);
                }
                *lock = Some(view);
                drop(lock);
                if post {
                    unsafe {
                        PostMessageW(window as _, crate::ui::UPDATE, 0, 0);
                    }
                }
                input = match owner.next_wait(now, generation) {
                    Some(delay) => rx.recv_timeout(delay).ok(),
                    None => rx.recv().ok(),
                };
            }
        }));
        View::default()
    }
    fn action(&mut self, a: Action, _: &mut View) {
        if matches!(a, Action::Edit(_, Change::Pause)) {
            STOP.store(true, SeqCst);
        }
        if matches!(a, Action::Quit) {
            EXIT.store(true, SeqCst);
        }
        push(Input::Action(a));
    }
    fn read(&self) -> Option<View> {
        LATEST.lock().unwrap().take()
    }
}
impl Drop for Live {
    fn drop(&mut self) {
        EXIT.store(true, SeqCst);
        push(Input::Action(Action::Quit));
        if let Some(h) = self.handle.take() {
            let _ = h.join();
        }
    }
}

struct Owner {
    store: Option<Store>,
    logs: logs::Writer,
    // Separate inline ledgers keep rollback independent. Book shares its
    // variable-size data until a particular part is actually edited.
    book: Book,
    saved: Book,
    bad: bool,
    channel: Option<Client>,
    discover: bool,
    engine: Engine,
    facts: Facts,
    startup: Option<bool>,
    sleeping: bool,
    locked: bool,
    owner: bool,
    note: Option<&'static str>,
    reopen: u64,
    quiet: u64,
    // Ephemeral binding of the one request accepted by Windows. It allows
    // attribution after an edit without keeping a removed profile on disk.
    submitted: Option<Arc<Binding>>,
    terminal: Option<(Id, bool, bool, u64)>,
    boot_offline: bool,
    probe_since: u64,
    probe_run: u64,
    scan_expired: bool,
    denied: bool,
}

impl Owner {
    fn new(tray: bool) -> Self {
        let store = Store::open().ok();
        let loaded = store.as_ref().ok_or(()).and_then(Store::load);
        let t = win::now();
        let mut bad = loaded.is_err();
        let mut b = loaded.unwrap_or_default();
        bad |= b.ledger.last_write > t.utc + 5;
        let mut note = None;
        let mut logs = logs::Writer::default();
        // Import the previous build's bounded history once, on upgrade.
        if !bad && !b.history.is_empty() {
            if let Some(store) = &store {
                let dir = store.logs();
                if !dir.exists() {
                    b.prune(t.utc);
                    b.pending_logs = b.history.len();
                    if logs.append(&dir, &b.history, &mut b.pending_logs).is_err() {
                        note = Some(logs::WRITE_FAILED);
                    }
                }
            }
        }
        Self {
            store,
            logs,
            engine: Engine::new(&b, t),
            saved: b.clone(),
            bad,
            channel: None,
            discover: b.policy.adapter.is_some(),
            facts: Facts::default(),
            startup: storage::startup().ok(),
            sleeping: false,
            locked: false,
            owner: win::console_owner(),
            note,
            reopen: 0,
            quiet: t.awake + 5,
            submitted: None,
            terminal: None,
            boot_offline: tray
                && b.policy.start_offline
                && b.policy.armed
                && b.ledger.pending.is_none(),
            probe_since: 0,
            probe_run: 0,
            scan_expired: false,
            book: b,
            denied: false,
        }
    }
    fn next_wait(&self, t: Time, generation: u64) -> Option<Duration> {
        if !valid(generation) {
            return Some(Duration::from_secs(1));
        }
        // The command channel also carries resume, retry, and shutdown.
        // Do not poll for changes that require an explicit action.
        if self.bad || self.sleeping {
            return None;
        }
        let now = t.awake;
        let mut delay = u64::MAX;
        if self.discover && !self.denied {
            // Reconcile subscribed adapters even if Windows drops a notice.
            let checks = self.book.policy.armed
                && self.book.policy.hosts.is_some()
                && self.facts.link == Link::Joined
                && !self.facts.portal;
            delay = self.engine.wake_in(now, checks);
            if self.channel.is_none() && self.reopen > now {
                delay = delay.min(self.reopen - now);
            }
        }
        if let Some(at) = self.engine.scanning {
            delay = delay.min(at.saturating_sub(now));
        }
        if self.engine.probing {
            delay = delay.min((self.probe_since + 13).saturating_sub(now));
        }
        if self.owner && self.engine.attempt.is_some() {
            delay = delay.min(if self.terminal.is_some() { 1 } else { 3 });
        }
        if let Some(first) = self.book.history.first() {
            delay = delay.min(first.at.saturating_add(7 * DAY).saturating_sub(t.utc));
        }
        (delay != u64::MAX).then(|| Duration::from_secs(delay.max(1)))
    }
    fn view(&mut self, t: Time) -> View {
        View {
            book: self.book.clone(),
            facts: self.facts.clone(),
            time: t,
            status: self.engine.status,
            checked: self.engine.checked,
            until: self.engine.until,
            scanning: self.engine.scanning.is_some(),
            probing: self.engine.probing,
            scan_after: self.engine.scan_after,
            test_after: self.engine.test_after,
            offer: self.engine.offer,
            tried: self.engine.tried().clone(),
            startup: self.startup,
            demo: false,
            note: self.note.take(),
        }
    }
    fn persist(&mut self, t: Time, arm: bool) -> bool {
        if self.bad {
            return false;
        }
        if !arm && self.saved == self.book {
            return true;
        }
        self.book.ledger.last_write = t.utc;
        if self
            .store
            .as_ref()
            .is_none_or(|s| s.save(&self.book, arm).is_err())
        {
            self.bad = true;
            if let Some(s) = &self.store {
                let _ = s.stop();
            }
            self.engine.invalidate();
            self.book = self.saved.clone();
            if self.book.policy.armed {
                self.book.policy_mut().armed = false;
            }
            self.note = Some("Couldn’t save settings. Recovery stopped.");
            return false;
        }
        // The JSON archive is informational. Failure must not roll back a
        // durable stop, approval or reservation. Retry on the next save.
        self.flush_logs();
        self.saved = self.book.clone();
        true
    }

    fn flush_logs(&mut self) {
        if self.book.pending_logs == 0 {
            return;
        }
        if let Some(store) = &self.store {
            if self
                .logs
                .append(
                    &store.logs(),
                    &self.book.history,
                    &mut self.book.pending_logs,
                )
                .is_err()
            {
                self.note = Some(logs::WRITE_FAILED);
            }
        }
    }

    fn pause(&mut self, t: Time) {
        if let Some(s) = &self.store {
            let _ = s.stop();
        }
        self.boot_offline = false;
        self.engine.reset(t.awake, false);
        if self.book.policy.armed {
            let book = &mut self.book;
            book.policy_mut().armed = false;
            book.revise();
            book.log(t.utc, Event::Paused, None);
        }
        self.persist(t, false);
    }
    // Also used when WlanScan itself is denied. Windows may allow
    // profile reads while withholding permission for nearby networks.
    fn unavailable(&mut self, t: Time, code: u32) {
        let devices = std::mem::take(&mut self.facts.devices);
        self.denied = code == ERROR_ACCESS_DENIED;
        let issue = if self.denied {
            "Windows blocked nearby access. Review Location permissions, then retry."
        } else {
            "Wi-Fi information unavailable. Waiting for Windows."
        };
        self.facts = Facts {
            adapter: self.book.policy.adapter,
            devices,
            issue: Some(issue),
            ..Default::default()
        };
        self.channel = None;
        self.reopen = t.awake + 15;
        self.engine.reset(t.awake, false);
        self.boot_offline = false;
    }
    // False means the association changed or a fresh snapshot was
    // unavailable. A proposed operation must then be abandoned.
    fn refresh(&mut self, t: Time, stamp: Option<u64>) -> bool {
        if !self.discover || self.sleeping || !self.owner || self.denied || self.bad {
            return false;
        }
        if self.channel.is_none() && t.awake >= self.reopen {
            self.channel = Client::open(notify).ok();
            if self.channel.is_none() {
                self.reopen = t.awake + 30;
                self.facts = Facts {
                    issue: Some("Windows Wi-Fi service unavailable. Retrying shortly."),
                    ..Default::default()
                };
                self.engine.invalidate();
            }
        }
        let Some(client) = &self.channel else {
            return false;
        };
        let stamp = stamp.filter(|&at| Facts::recent(at, t.awake));
        let mut f = match client.snapshot(&self.book.policy, stamp, &self.facts) {
            Ok(f) => f,
            Err(code) => {
                self.unavailable(t, code);
                return false;
            }
        };
        let same = self.facts.current == f.current && f.link != Link::Changing;
        if !same {
            f.scanned = None;
        }
        if matches!(f.link, Link::Joined | Link::Down) {
            let mut retire = Vec::new();
            for row in &self.book.policy.rows {
                if row.retired {
                    continue;
                }
                let k = &row.key;
                let mismatch = f.current.as_ref().is_some_and(|key| {
                    key.profile == k.profile && key.choice.ssid == k.choice.ssid && key != k
                });
                let changed = f.fresh(t.awake) && {
                    let seen = f.nearby.for_ssid(&k.choice.ssid);
                    seen.iter()
                        .any(|n| n.profile == k.profile && n.choice != k.choice)
                        && !seen
                            .iter()
                            .any(|n| n.profile == k.profile && n.choice == k.choice)
                };
                if f.profile(k).is_none() || mismatch || changed {
                    retire.push(row.id);
                }
            }
            for id in retire {
                self.book.retire(id, t.utc);
                self.engine.invalidate();
            }
        }
        if f.link == Link::RadioOff && self.book.policy.armed {
            self.pause(t);
        }
        if self.facts.index != f.index
            || self.facts.profiles != f.profiles
            || self.facts.addressed != f.addressed
            || self.facts.portal != f.portal
        {
            self.engine.invalidate();
        }
        self.engine.observe(&mut self.book, &f, t);
        if self.boot_offline && matches!(f.link, Link::Joined | Link::Down | Link::RadioOff) {
            self.boot_offline = false;
            if f.link == Link::Down {
                self.engine.arm_offline();
            }
        }
        // Stale scan rows cannot authorize a join. Only an outstanding
        // backoff needs the previous list to recognize a returning choice.
        if f.scanned.is_none() {
            if !self.engine.backing_off(t.awake) {
                f.nearby = Nearby::default();
            } else if stamp.is_none() && f.adapter == self.facts.adapter {
                f.nearby = std::mem::take(&mut self.facts.nearby);
            }
        }
        self.facts = f;
        same
    }

    fn change_notice(&mut self, n: &Notice, t: Time, stamp: &mut Option<u64>) {
        let selected = self.book.policy.adapter;
        match *n {
            Notice::Route => self.engine.invalidate(),
            Notice::Scan(id, success) if selected == Some(id) => {
                // ACM has no application request ID. After a timeout, a late
                // completion cannot be used to establish that an AP vanished.
                if t.awake >= self.engine.scan_after {
                    self.scan_expired = false;
                }
                if self.engine.scanning.is_some_and(|due| t.awake > due) {
                    self.scan_expired = true;
                }
                *stamp = (success && !self.scan_expired).then_some(t.awake);
                let requested = self.engine.scanning.take().is_some();
                if requested && self.scan_expired {
                    self.note = Some("Scan timed out. Nearby networks are unknown.");
                } else if requested && !success {
                    self.note = Some("Nearby scan failed. Try again later.");
                }
            }
            Notice::Profiles(id, ref name) if selected == Some(id) => {
                *stamp = None;
                self.engine.invalidate();
                let ids: Vec<_> = self
                    .book
                    .policy
                    .rows
                    .iter()
                    .filter(|r| name.as_ref().is_some_and(|v| v == &r.key.profile))
                    .map(|r| r.id)
                    .collect();
                for id in ids {
                    self.book.retire(id, t.utc);
                }
            }
            Notice::Changed(id) if selected == Some(id) => {
                self.quiet = t.awake + 5;
                self.engine.invalidate();
                *stamp = None;
            }
            Notice::Intent(id) if selected == Some(id) => {
                self.quiet = t.awake + 5;
                self.pause(t);
                *stamp = None;
            }
            Notice::Done(id, ref profile, ref ssid, reason) if selected == Some(id) => {
                self.quiet = t.awake + 5;
                self.engine.invalidate();
                *stamp = None;
                if let Some(a) = self.engine.attempt {
                    if self
                        .submitted
                        .as_ref()
                        .is_some_and(|r| &r.profile == profile && &r.choice.ssid == ssid)
                    {
                        self.terminal = Some((a.id, reason == 0, wlan::denied(reason), t.awake));
                    }
                }
            }
            _ => (),
        }
    }

    fn reconcile(&mut self, t: Time) {
        let Some((id, success, denied, at)) = self.terminal else {
            return;
        };
        if self.engine.attempt.is_none_or(|a| a.id != id) {
            self.terminal = None;
            return;
        }
        let stable = matches!(self.facts.link, Link::Joined | Link::Down);
        let matched = self
            .submitted
            .as_ref()
            .is_some_and(|key| Some(key) == self.facts.current.as_ref());
        if (success && matched) || (!success && stable && !matched && t.awake > at) {
            self.engine.finish_join(&mut self.book, t, success, denied);
            self.submitted = None;
            self.terminal = None;
        }
    }

    fn step(&mut self, inputs: &mut Vec<Input>, g: u64) {
        let t = win::now();
        if self.book.prune_due(t.utc) {
            self.book.prune(t.utc);
        }
        if self.book.ledger.last_write > t.utc + 5 {
            self.bad = true;
        }
        // Only one probe round may be in flight. Keep its result inline.
        let mut result = None;
        let mut stamp = self.facts.scanned;
        let old_stamp = stamp;
        let overflow = DIRTY.swap(false, SeqCst);
        let mut stop = STOP.swap(false, SeqCst) || overflow;
        if stop {
            self.pause(t);
            if overflow {
                self.channel = None;
                self.engine.probing = false;
                stamp = None;
                self.note = Some("Too many updates. Paused for a fresh snapshot.");
            }
        }
        let active = win::console_owner();
        if self.owner != active {
            self.owner = active;
            self.engine.reset(t.awake, false);
            self.channel = None;
            stamp = None;
            self.boot_offline = false;
        }
        // Process notices first and keep only user requests in the same
        // buffer, preserving order across the snapshot and consent checks.
        inputs.retain_mut(|input| {
            match input {
                Input::Changed(n) => {
                    if matches!(n,Notice::Intent(id) if Some(*id)==self.book.policy.adapter) {
                        stop = true;
                    }
                    self.change_notice(n, t, &mut stamp);
                }
                Input::Action(Action::Sleep) => {
                    self.sleeping = true;
                    self.engine.invalidate();
                    stamp = None;
                }
                Input::Action(Action::Wake) => {
                    self.sleeping = false;
                    self.engine.reset(t.awake, false);
                    self.channel = None;
                    self.boot_offline = false;
                    stamp = None;
                }
                Input::Action(Action::Session(locked)) => {
                    self.locked = *locked;
                    self.engine.epoch = self.engine.epoch.wrapping_add(1);
                    self.engine.offer = None;
                }
                Input::Action(Action::Discover | Action::Refresh) => {
                    self.discover = true;
                    self.denied = false;
                    self.reopen = 0;
                    *input = Input::Action(Action::Refresh);
                    return true;
                }
                Input::Action(_) => return true,
                Input::Result {
                    run,
                    id,
                    epoch,
                    generation,
                    kind,
                    outcome,
                } => {
                    // A worker may finish after its time budget. Never let an
                    // old callback stop a different round or replace its result.
                    if self.engine.probing && *run == self.probe_run {
                        self.engine.probing = false;
                        result = Some((*id, *epoch, *generation, *kind, *outcome));
                    }
                }
            }
            false
        });
        if self.engine.scanning.is_some_and(|due| t.awake >= due) {
            self.scan_expired = true;
            stamp = None;
            self.engine.scanning = None;
            self.note = Some("Scan timed out. Nearby networks are unknown.");
        }
        if self.engine.probing && t.awake > self.probe_since + 12 {
            GENERATION.fetch_add(1, SeqCst);
            self.engine.probing = false;
            self.engine.invalidate();
        }
        if EXIT.load(SeqCst) {
            self.persist(t, false);
            return;
        }
        let previous = (stamp != old_stamp && stamp.is_some() && self.engine.backing_off(t.awake))
            .then(|| self.facts.nearby.clone());
        self.refresh(t, stamp);
        self.reconcile(t);
        if let Some(previous) = previous {
            let q = Queue {
                policy: &self.book.policy,
                facts: &self.facts,
                time: t,
                tried: &[],
            };
            self.engine.fresh_list(&previous, &q);
        }
        if let Some((id, epoch, generation, kind, outcome)) = result {
            if self.engine.epoch == epoch
                && valid(generation)
                && self.probe_allowed(id, t, kind)
                && t.awake <= self.probe_since + 12
            {
                self.engine.complete(&mut self.book, id, kind, outcome, t);
                if kind == Check::Enroll {
                    self.note = Some(if outcome.echoes == [true, true] {
                        "Both destinations passed."
                    } else {
                        outcome.result.text()
                    });
                }
            } else {
                self.engine.invalidate();
            }
        }
        let mut user = None;
        let mut paused = false;
        for request in inputs.drain(..) {
            let Input::Action(a) = request else { continue };
            if matches!(a, Action::Edit(_, Change::Pause)) {
                paused = true;
                user = None;
            } else if paused {
                continue;
            }
            if matches!(a, Action::Edit(_, Change::Pause)) && stop {
                continue;
            }
            if !matches!(a, Action::Edit(_, Change::Pause))
                && (self.locked || self.sleeping || !self.owner || stop)
            {
                continue;
            }
            if let Some(effect) = self.user_action(a, t) {
                user = Some(effect);
            }
        }
        self.persist(t, false);
        if self.bad {
            self.engine.status = Status::Store;
            self.channel = None;
            if self.book.policy.armed {
                self.book.policy_mut().armed = false;
            }
            return;
        }
        if !self.owner || self.sleeping {
            self.engine.status = Status::Session;
            return;
        }
        let proposed = self
            .engine
            .decide(&mut self.book, &self.facts, t, !self.locked);
        if self.engine.attempt.is_none() {
            self.submitted = None;
            self.terminal = None;
        }
        self.persist(t, false);
        if let Some(effect) = user.or(proposed) {
            if valid(g) && !self.bad {
                self.execute(effect, g, t);
            }
        }
    }

    fn user_action(&mut self, a: Action, t: Time) -> Option<Effect> {
        match a {
            Action::Edit(_, Change::Pause) => self.pause(t),
            Action::Edit(rev, c) => {
                if self.bad {
                    return None;
                }
                let arm = matches!(c, Change::Arm(_));
                let use_adapter = matches!(c, Change::Use(_));
                let clear = match c {
                    Change::ClearToday(day) => Some(day),
                    _ => None,
                };
                if clear.is_some() {
                    // An earlier failure may have left unarchived events.
                    // Retry once on this explicit action before any deletion.
                    if self.saved == self.book {
                        self.flush_logs();
                    }
                    if !self.persist(t, false) || self.book.pending_logs != 0 {
                        return None;
                    }
                }
                let mut book = self.book.clone();
                let id = if matches!(c, Change::Add(_)) {
                    u64::from_le_bytes(win::random().unwrap_or_default())
                } else {
                    0
                };
                if let Err(reason) = edit(&mut book, &self.facts, t, rev, c, id) {
                    self.note = Some(reason);
                    return None;
                }
                if let Some(date) = clear {
                    if self
                        .store
                        .as_ref()
                        .is_none_or(|store| logs::clear_today(&store.logs(), date).is_err())
                    {
                        self.note =
                            Some("Couldn’t clear today’s logs. Check access to the logs folder.");
                        return None;
                    }
                }
                if self.book.policy.armed && !book.policy.armed {
                    if let Some(store) = &self.store {
                        let _ = store.stop();
                    }
                }
                self.book = book;
                if !self.persist(t, arm) {
                    return None;
                }
                if clear.is_none() {
                    if arm || !self.book.policy.armed {
                        self.engine
                            .reset(t.awake, arm && self.facts.link == Link::Down);
                        if arm {
                            self.engine.observe(&mut self.book, &self.facts, t);
                        }
                    } else {
                        self.engine.invalidate();
                    }
                    if self.book.ledger.pending.is_some() {
                        self.note = Some("Windows may still finish the previous request.");
                    }
                }
                if use_adapter {
                    self.refresh(t, None);
                    if t.awake >= self.engine.scan_after && self.channel.is_some() {
                        return Some(Effect::Scan);
                    }
                }
            }
            Action::Startup(on) => {
                if storage::set_startup(on).is_err() {
                    self.note =
                        Some("Startup belongs to another copy or Windows blocked the change.");
                }
                self.startup = storage::startup().ok();
            }
            Action::Refresh => {
                if self.channel.is_some()
                    && self.book.policy.adapter.is_some()
                    && t.awake >= self.engine.scan_after
                {
                    return Some(Effect::Scan);
                }
            }
            Action::Check(id, rev) => {
                if !self.engine.probing
                    && self.book.policy.revision == rev
                    && self.probe_allowed(id, t, Check::Enroll)
                    && t.awake >= self.engine.test_after
                {
                    return Some(Effect::Probe(id, Check::Enroll));
                }
                self.note = Some("Retest while connected with data permissions and recovery idle.");
            }
            Action::Try(offer) => {
                self.engine.decide(&mut self.book, &self.facts, t, true);
                if self.engine.offer == Some(offer) {
                    return Some(Effect::Connect(offer.target, Join::Once));
                }
                self.note = Some("The proposed backup changed. Review it again.");
            }
            Action::Acknowledge => {
                if self.engine.attempt.is_none()
                    && self.book.ledger.pending.is_some()
                    && t.awake >= self.quiet
                    && self.facts.link == Link::Joined
                    && self.facts.current.is_some()
                {
                    self.pause(t);
                    self.book.ledger.pending = None;
                    self.note =
                        Some("Windows connection acknowledged. Review your order before resuming.");
                } else {
                    self.note =
                        Some("Confirm a stable connection in Windows and wait five quiet seconds.");
                }
            }
            _ => (),
        }
        None
    }

    fn probe_allowed(&self, id: Id, t: Time, kind: Check) -> bool {
        let p = &self.book.policy;
        let q = Queue {
            policy: p,
            facts: &self.facts,
            time: t,
            tried: &[],
        };
        self.owner
            && !self.sleeping
            && self.facts.addressed
            && !self.facts.portal
            && self.book.ledger.pending.is_none()
            && p.hosts.is_some()
            && (p.armed || kind == Check::Enroll)
            && p.current(&self.facts)
                .is_some_and(|r| r.id == id && q.permits(r, kind != Check::Enroll).is_ok())
    }

    fn execute(&mut self, e: Effect, g: u64, t: Time) {
        if self.channel.is_none()
            || self.book.ledger.pending.is_some()
            || self.engine.probing
            || self.bad
        {
            return;
        }
        let rev = self.book.policy.revision;
        let offered = self.engine.offer;
        if !self.refresh(t, self.facts.scanned)
            || rev != self.book.policy.revision
            || !matches!(self.facts.link, Link::Down | Link::Joined)
            || !valid(g)
            || !win::console_owner()
        {
            return;
        }
        let Some(id) = self.facts.adapter else {
            return;
        };
        match e {
            Effect::Scan if t.awake < self.engine.scan_after || self.engine.scanning.is_some() => {
                return
            }
            Effect::Connect(target, kind) => {
                let next = self
                    .engine
                    .decide(&mut self.book, &self.facts, t, !self.locked);
                if kind == Join::Once {
                    if self.locked
                        || offered.is_none_or(|o| o.target != target)
                        || self.engine.offer != offered
                    {
                        return;
                    }
                } else if next != Some(e) {
                    return;
                }
                if !self.book.policy.armed || !self.facts.fresh(t.awake) {
                    return;
                }
            }
            Effect::Probe(target, kind) if !self.probe_allowed(target, t, kind) => return,
            _ => (),
        }
        // Reservation can append the selected choice. The final snapshot
        // must evaluate against exactly the prefix preceding that charge.
        let tried_before = self.engine.tried().len();
        self.engine.reserve(&mut self.book, &mut self.facts, e, t);
        if !self.persist(t, false) {
            return;
        }
        // A stop/change may have arrived during the disk write. Keep the
        // charge but cancel before issuing any Windows operation.
        if !valid(g) || !win::console_owner() {
            self.engine.scanning = None;
            self.engine.probing = false;
            self.engine.withdraw(&mut self.book, t);
            self.persist(t, false);
            return;
        }
        let Some(client) = &self.channel else {
            return;
        };
        match e {
            Effect::Scan => {
                self.scan_expired = false;
                if let Err(code) = client.scan(id) {
                    self.engine.scanning = None;
                    if code == ERROR_ACCESS_DENIED {
                        self.unavailable(t, code);
                    } else {
                        self.note =
                            Some("Nearby scan unavailable. Windows may need location access.");
                    }
                }
            }
            Effect::Connect(target, mode) => {
                let Some(r) = self.book.policy.row(target) else {
                    return;
                };
                let snapshot = client.snapshot(&self.book.policy, self.facts.scanned, &self.facts);
                let now = win::now();
                let approved = snapshot.is_ok_and(|fresh| {
                    let Some(tried) = self.engine.tried().get(..tried_before) else {
                        return false;
                    };
                    let q = Queue {
                        policy: &self.book.policy,
                        facts: &fresh,
                        time: now,
                        tried,
                    };
                    let first = if mode == Join::Same {
                        q.policy.current(&fresh) == Some(r)
                            && (Queue { tried: &[], ..q }).next().is_none()
                    } else {
                        q.next() == Some(r)
                    };
                    first
                        && fresh.current == self.facts.current
                        && fresh.link == self.facts.link
                        && fresh.index == self.facts.index
                        && fresh.portal == self.facts.portal
                        && fresh.addressed == self.facts.addressed
                        && fresh.profiles == self.facts.profiles
                        && q.standing(r).is_ok()
                });
                if !approved || !valid(g) || !win::console_owner() {
                    self.engine.withdraw(&mut self.book, now);
                } else if let Err(code) = client.request(&r.key) {
                    self.engine
                        .finish_join(&mut self.book, t, false, wlan::denied(code));
                    self.engine.status = Status::Backoff;
                    self.engine.until = Some(t.awake + 1);
                } else {
                    self.submitted = Some(r.key.clone());
                    self.book.log(now.utc, Event::Request, Some(target));
                    self.engine.status = Status::Joining;
                    self.engine.until = Some(t.awake + 20);
                }
                self.persist(t, false);
            }
            Effect::Probe(id, kind) => {
                self.probe_since = t.awake;
                self.probe_run = self.probe_run.wrapping_add(1);
                let run = self.probe_run;
                self.engine.status = Status::Checking;
                let row = self.book.policy.row(id).unwrap().clone();
                let plan = win::probe::Plan {
                    cost: self.facts.cost(&row.key),
                    row,
                    hosts: self.book.policy.hosts.clone().unwrap(),
                    index: self.facts.index,
                    kind,
                    generation: g,
                    valid,
                };
                let epoch = self.engine.epoch;
                if thread::Builder::new()
                    .name("Internet check".into())
                    .spawn(move || {
                        let outcome = if CHECK_RUNNING.swap(true, SeqCst) {
                            Outcome {
                                result: ResultKind::Unclear,
                                echoes: [false; 2],
                            }
                        } else {
                            let outcome = plan.run();
                            CHECK_RUNNING.store(false, SeqCst);
                            outcome
                        };
                        push(Input::Result {
                            run,
                            id,
                            epoch,
                            generation: g,
                            kind,
                            outcome,
                        });
                    })
                    .is_err()
                {
                    self.engine.probing = false;
                    self.engine.invalidate();
                }
            }
        }
    }
}
