//! Entirely in memory. The preview has no live worker or adapter handle.
use crate::{book::*, engine::*, model::*, view::*};
use std::sync::Arc;

pub fn sample(t: Time) -> View {
    let mut view = View {
        demo: true,
        time: t,
        status: Status::Healthy,
        checked: Some((t.awake.saturating_sub(32), ResultKind::Good)),
        startup: Some(true),
        ..View::default()
    };
    let book = Arc::make_mut(&mut view.book);
    let policy = book.policy_mut();
    policy.armed = true;
    policy.hosts = Some(["cedar.example.net".into(), "annex.example.org".into()]);
    view.facts = sample_facts(t, Some(policy));
    policy.adapter = view.facts.adapter;
    book.history_mut().reserve_exact(6);
    for (ago, event, id) in [
        (20520, Event::Armed, None),
        (3700, Event::Lost, Some(2)),
        (3640, Event::Request, Some(1)),
        (3638, Event::Joined, Some(1)),
        (3630, Event::Verified, Some(1)),
        (3390, Event::Stable, Some(1)),
    ] {
        book.log(t.utc - ago, event, id);
    }
    view
}

fn sample_name(name: &str) -> Box<[u16]> {
    let mut result = Vec::with_capacity(name.encode_utf16().count());
    result.extend(name.encode_utf16());
    result.into_boxed_slice()
}

fn sample_facts(t: Time, mut policy: Option<&mut Policy>) -> Facts {
    let device = [1; 16];
    let mut f = Facts {
        adapter: Some(device),
        devices: Arc::from([Device {
            id: device,
            name: "Sample Wi-Fi 6 adapter".into(),
        }]),
        link: Link::Joined,
        addressed: true,
        scanned: Some(t.awake.saturating_sub(12)),
        ..Facts::default()
    };
    let mut nearby = Vec::with_capacity(7);
    let mut profiles = Vec::with_capacity(20);
    for (n, (name, auth, signal)) in [
        ("Cedar", 9, 92),
        ("Annex", 7, 68),
        ("My phone", 7, 84),
        ("Guest", 1, 52),
        ("Studio 54", 7, 72),
        ("Library", 1, 57),
        ("Roof garden", 9, 37),
    ]
    .into_iter()
    .enumerate()
    {
        let choice = Choice {
            ssid: name.as_bytes().into(),
            auth,
            cipher: if auth == 1 { 0 } else { 4 },
            secured: auth != 1,
        };
        if n >= 4 {
            nearby.push(Visible {
                choice,
                profile: Box::default(),
                signal,
                possible: true,
            });
            continue;
        }
        let profile = sample_name(name);
        nearby.push(Visible {
            choice: choice.clone(),
            profile: profile.clone(),
            signal,
            possible: true,
        });
        profiles.push(Profile {
            name: profile.clone(),
            scope: 2,
            cost: if n == 2 { Cost::Metered } else { Cost::Free },
        });
        if n != 0 && policy.is_none() {
            continue;
        }
        let key = Arc::new(Binding {
            adapter: device,
            profile,
            scope: 2,
            choice,
        });
        if n == 0 {
            f.current = Some(Arc::clone(&key));
            f.signal = signal;
        }
        if let Some(p) = policy.as_deref_mut() {
            let mut row = Row::new(n as u64 + 1, key, t.utc - 3 * DAY);
            row.echoes = [t.utc - DAY, t.utc - 2 * DAY];
            p.rows.push(row);
        }
    }
    // Saved outside the sample's current range. These give the preview a
    // scrollable list without representing any real profiles or credentials.
    for name in [
        "Atrium",
        "Brickhouse",
        "Campus lab",
        "Canopy Café",
        "Cedar Library",
        "Courtyard",
        "Design studio",
        "East Hall",
        "Guest lounge",
        "Juniper",
        "Library upstairs",
        "North Campus",
        "Orchard",
        "Platform 7",
        "Studio guest",
        "Workshop",
    ] {
        profiles.push(Profile {
            name: sample_name(name),
            scope: if matches!(name, "Campus lab" | "North Campus") {
                1
            } else {
                2
            },
            cost: Cost::Unknown,
        });
    }
    f.nearby = nearby.into();
    f.profiles = profiles.into();
    f
}

fn sample_join(v: &mut View, index: usize, requested: bool) {
    // Rebuild only the fixture's radio observations. The user's in-memory
    // approvals, order, grants and event log survive a sample handoff.
    let mut f = sample_facts(v.time, None);
    let Some(profile) = f.profiles.get(index) else {
        return;
    };
    let Some(network) = f.nearby.iter().find(|n| n.profile == profile.name) else {
        return;
    };
    f.signal = network.signal;
    f.current = Some(Arc::new(Binding {
        adapter: [1; 16],
        profile: profile.name.clone(),
        scope: profile.scope,
        choice: network.choice.clone(),
    }));
    f.scanned = Some(v.time.awake);
    v.facts = f;
    v.checked = None;
    v.until = None;
    let book = Arc::make_mut(&mut v.book);
    let id = book.policy.current(&v.facts).map(|r| r.id);
    if requested {
        book.log(v.time.utc, Event::Request, id);
    }
    book.log(
        v.time.utc,
        if requested {
            Event::Joined
        } else if id.is_some() {
            Event::Windows
        } else {
            Event::Outside
        },
        id,
    );
    v.note = Some("Sample connection changed. Windows Wi-Fi is untouched.");
}

pub fn change(v: &mut View, a: Action) {
    v.note = None;
    match a {
        Action::Sample(i) => {
            *v = sample(v.time);
            match i {
                1 | 2 => {
                    v.book = Arc::default();
                    v.checked = None;
                    v.startup = Some(false);
                    if i == 2 {
                        Arc::make_mut(&mut v.book).policy_mut().adapter = v.facts.adapter;
                    } else {
                        v.facts = Facts {
                            devices: v.facts.devices.clone(),
                            ..Facts::default()
                        };
                    }
                    v.status = if i == 1 {
                        Status::Setup
                    } else {
                        Status::Paused
                    };
                }
                3 => {
                    v.facts.current = None;
                    v.facts.link = Link::Down;
                    v.facts.nearby = v
                        .facts
                        .nearby
                        .iter()
                        .filter(|n| n.choice.ssid.as_ref() != b"Cedar")
                        .cloned()
                        .collect::<Vec<_>>()
                        .into();
                    v.checked = None;
                    v.status = Status::Waiting;
                    v.until = Some(v.time.awake + 8);
                }
                4 => {
                    v.facts.portal = true;
                    v.checked = Some((v.time.awake, ResultKind::Captive));
                    v.status = Status::Portal;
                    v.offer = Some(Offer {
                        target: 2,
                        from: 1,
                        revision: 0,
                        epoch: 0,
                        reason: ResultKind::Captive,
                    });
                }
                5 => {
                    v.facts.current = None;
                    v.facts.link = Link::Unavailable;
                    v.facts.scanned = None;
                    v.facts.nearby = Nearby::default();
                    v.facts.profiles = Arc::default();
                    v.facts.issue = Some(
                        "Windows blocked nearby access. Review Location permissions, then retry.",
                    );
                    v.checked = None;
                    v.status = Status::Unavailable;
                }
                _ => (),
            }
            return;
        }
        Action::Try(offer) if v.offer == Some(offer) => {
            let Some(r) = v.queue().next().cloned().filter(|r| r.id == offer.target) else {
                return;
            };
            if let Some(i) = v
                .facts
                .profiles
                .iter()
                .position(|p| p.name == r.key.profile)
            {
                sample_join(v, i, true);
            }
        }
        Action::SampleJoin(i) => sample_join(v, i, false),
        Action::SampleAccess => {
            if v.book.policy.adapter.is_some() {
                v.facts = sample_facts(v.time, None);
                v.note = Some("Sample location access restored. Windows settings are unchanged.");
            } else {
                v.note = Some("Sample access is available. Choose an adapter to continue.");
            }
        }
        Action::Edit(rev, c) => {
            let select = matches!(c, Change::Use(_));
            let mut book = (*v.book).clone();
            match edit(&mut book, &v.facts, v.time, rev, c, 100 + rev) {
                Err(e) => v.note = Some(e),
                Ok(()) => {
                    v.book = Arc::new(book);
                    if select {
                        v.facts = sample_facts(v.time, None);
                    }
                    if !v.book.policy.armed {
                        v.checked = None;
                        v.until = None;
                    }
                }
            }
        }
        Action::Refresh | Action::Discover => {
            if v.facts.issue.is_some() {
                v.note = Some("Open Location settings to allow access in the sample.");
                return;
            }
            if v.facts.adapter.is_some() {
                v.facts.scanned = Some(v.time.awake);
            }
            v.note = Some("Sample network list refreshed.");
        }
        Action::Startup(on) => v.startup = Some(on),
        Action::Check(id, _) => {
            if v.facts.portal
                || !v
                    .book
                    .policy
                    .current(&v.facts)
                    .is_some_and(|r| r.id == id && v.queue().permits(r, false).is_ok())
            {
                v.note = Some("Review the connection and its data permissions before checking.");
                return;
            }
            let book = Arc::make_mut(&mut v.book);
            if let Some(row) = book.policy_mut().rows.iter_mut().find(|r| r.id == id) {
                row.echoes = [v.time.utc; 2];
                v.checked = Some((v.time.awake, ResultKind::Good));
                book.log(v.time.utc, Event::Calibrated, Some(id));
                v.note = Some("Simulated check complete. No traffic sent.");
            }
        }
        _ => (),
    }
    v.offer = None;
    v.status = if !v.book.policy.armed {
        Status::Paused
    } else if v.facts.link == Link::Unavailable {
        Status::Unavailable
    } else if v.facts.portal {
        let q = v.queue();
        if let (Some(current), Some(next)) = (q.policy.current(&v.facts), q.next()) {
            if q.permits(current, true).is_ok() {
                v.offer = Some(Offer {
                    target: next.id,
                    from: current.id,
                    revision: q.policy.revision,
                    epoch: 0,
                    reason: ResultKind::Captive,
                });
            }
        }
        Status::Portal
    } else if v.facts.link == Link::Down {
        Status::Waiting
    } else if v.book.policy.current(&v.facts).is_none() {
        Status::Outside
    } else if v.book.policy.hosts.is_some() {
        let r = v.book.policy.current(&v.facts).unwrap();
        if !r.calibrated(v.time.utc) {
            v.checked = None;
            Status::NeedCheck
        } else if v.queue().permits(r, true).is_err() {
            v.checked = None;
            Status::NeedConsent
        } else {
            if v.checked.is_none() {
                v.checked = Some((v.time.awake, ResultKind::Good));
                let id = r.id;
                Arc::make_mut(&mut v.book).log(v.time.utc, Event::Verified, Some(id));
            }
            Status::Healthy
        }
    } else {
        Status::Idle
    };
}
