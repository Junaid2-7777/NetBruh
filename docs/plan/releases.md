# Build sequence and release gates

[27 work items and dependencies](roadmap.json) · [Lab program](device-lab.md) · [Risk register](risks.json) · [Owner decisions](../product/decisions.json)

**v0.1 must be useful on its own.** A signed Windows installer, startup, an ordered recovery list and real verification after a failure. Everything else must earn its way into a later build. The full v0.x goal still includes the dorm watchdog and the Vellore machine connector. All milestone numbers between v0.1 and the v0.x exit are proposed sequence markers, not delivery dates.

**Development target.** Use Rust on Windows. Start with native Win32 on x64 MSVC. Keep the first resource comparison against the same Windows machine with NetBruh disabled. Reserve P2 for the Rust implementation and its lifecycle tests.

## Development status · 31 December 2026

The [v0.1.5 snapshot](../desktop.md) adds independent window resizing and text and icon sizes, a choice of close behavior, a collapsible About page and [daily JSON logs](../desktop.md#daily-history). The [v0.1.4 performance audit](../optimization.md) separates earlier offline observations from the hardware targets below. The tags from v0.1.1 through v0.1.5 identify development source.

The default development launch is a fictional preview with no Wi-Fi worker. The second executable includes the owner thread and recovery implementation. Only the preview has been opened for visual review. P1, live portions of P2, P3 and the release gates below remain pending. The live app starts with link loss only. Verified mode needs two authorized destinations and per-network setup.

## The first hardware trial

Prepare one sacrificial Windows 11 test PC with one physical adapter, two approved saved networks on independently controlled upstreams, a third visible decoy and an observer on another link. Have a way to recover the PC locally. Before writing an installer, time Windows alone in three cases.

1. A disappears. B stays in range. Observe Windows' own timing and whether it chooses B.
2. A stays associated and retains DNS and addressing while its test upstream disappears. Observe whether Windows reports the loss and whether B is actually usable.
3. A remains usable while a single control fails. No interruption should occur. Repeat with a user-requested disconnect.

Then produce one end-to-end test build that can say **A failed, I chose B under rule 2, Windows completed the join, and the new Wi-Fi path answered**. The first durable artifact should be the redacted time series from that trial. Start the Vellore contract and cold-boot feasibility investigation separately so a platform constraint does not appear months later.

## Work to reach v0.1

The ranges below are initial planning allowances for one experienced Windows developer, in focused engineering days. They include the listed lab work. They exclude certificate procurement, waiting on infrastructure, field recruitment, support and rework if a platform assumption fails. They are estimates without historical team velocity. Re-estimate after P1–P3.

| ID | Work | Evidence of completion | Days |
| --- | --- | --- | ---: |
| P1 | Baseline two test networks and one Windows adapter. Check location grants, exact profile binding, delayed AP and owner intent. | Lab manifest, Windows-only times and denied-path trace. | 2–4 |
| P2 | Replay recovery decisions, timers and late events in Rust. Test read-only Windows callbacks, the native tray and shutdown. | Match the reviewed fixtures. Record clean callback teardown and Windows resource measurements. | 3–6 |
| P3 | Calibrate two authorized test controls under real policy. Establish path-specific negative evidence and dual-family timing. | Demonstrate working Ethernet cannot mask failed Wi-Fi. Include proxy and endpoint-down controls. | 3–7 |
| P4 | Early service-only feasibility spike on a test host, independent of v0.1 packaging. | Identify pre-login consent and authority gaps before designing the machine installer. | 2–4 |
| A1 | Inventory, witnessed binding, counts, private queue and serialized settings revisions. | Fixture and Windows counts match, including open overlap and repeated profile rows. | 3–5 |
| A2 | Event reducer, timers, passive reconciliation, notification loss, restart and intent latches. | Zero duplicate dispatches, stale effects or manual overrides in replay and lab. | 3–6 |
| A3 | Single-adapter profile join, address readiness, cost, failover and stable recovery. | Authorized drop, ordered attempts and healthy fallback. Include mobile hotspot vetoes. | 3–6 |
| A4 | Two-origin checks, real scope, endpoint operations, calibration and budget enforcement. | Silent failure qualifies, partial failures and unapproved costs hold. Publish metadata disclosure. | 4–8 |
| A5 | Onboarding, tray, status, keyboard ordering, preview, Pause and redacted incident view. | Owner predicts the next network and can stop it. Narrator and shell restart pass. | 4–7 |
| A6 | Per-user signed EXE, uninstall, update and field qualification against Windows. | Lab results, supported builds, diagnostics and rollback evidence. No later components present. | 4–9 |

P1–P3 plus A1–A6 give **29–58 engineering days**. P4 adds 2–4 days of early research for the later machine service. P4 is outside the v0.1 critical path. Begin A1 and A2 with recorded input. A3 and A4 converge on the first physical fallback. A5 can use simulated snapshots from the beginning. A6 needs the real package and the evidence. Do not promise a public release date from this range.

### v0.1 · What has to pass

- **Trust.** Every app-initiated connection matches the current enabled queue, exact witnessed binding, session and cost policy. No unknown or unapproved joins, secret reads, forced radio transitions, automatic portal actions or unapproved charges. A healthy fallback remains active. Mid-join cancellation and out-of-list Windows choices behave as [specified](recovery.md).
- **Proof of recovery.** Demonstrate link loss, silent upstream loss and return of a sole approved network. Include Windows alone, an unavailable first choice, stale and partial responses, a user action, a false alarm and a power transition. Require actual selected-path and test-workload recovery on supported positive cases and zero unsafe action on negative cases. If a single configuration fails, fix it or exclude it honestly. Exclusively link-only demonstrations cannot pass this milestone.
- **Supported failure classes.** Test a confirmed physical drop and a silent upstream failure with retained addressing, routing, name resolution and complete transport evidence. Loss of both upstream and DNS, unsupported proxies, unprovable routing, expired standby tests and unexplained manual-looking disconnects can require the owner. Publish these gaps next to the supported cases. Try a first eligible named backup only after deliberate review in the uncertainty case. Never imply automatic repair of every outage.
- **Timing.** On a ready, controlled fixture with B visible, already eligible and one attempt sufficient, aim for first validated Wi-Fi response within 60 seconds after a confirmed link drop. With no hints and complete upstream failure, aim for under 300 seconds, including two two-minute votes, verification and switching. Record misses, retries and slow cases separately. These are targets under stated conditions. Once a request is outstanding, correctness beats an attempt to make the stopwatch look better.
- **Value.** In the intended failure class, the matched trials must show either a reproducible recovery where Windows times out, or shorter time to new work without more unnecessary switches. Measure a predeclared number of pairs on more than one adapter family. Start with five W→N and five N→W pairs for each primary reproducible case on each candidate hardware combination. Publish all outcomes and uncertainty. If Windows already consistently solves the case, do not promote it as the reason to install.
- **Usability.** An owner can predict the next choice, stop recovery with one tray action, use the whole queue without a mouse, identify whether internet was tested, distinguish rehearsal from live activity, disable startup and remove everything. Use [the field study](../product/discovery.md) to check the claim with real people before wider rollout.

## Later milestones

| Milestone | Added capability and dependency | Stop here if… |
| --- | --- | --- |
| v0.2 · B1–B2 | Machine-owner enrollment and startup service. P4's reality check becomes a hard gate. Prove a matching join before login with a late AP. | The account cannot see the binding, there are two writers, or a private grant leaks across sessions. |
| v0.3 · C1–C2 | Outside check-ins, independent alert and departure checklist on a working boot service. | A paused or filtered receiver looks commissioned or opening a remote session is what starts the job. |
| v0.4 · D1–D3 | Guarded third- and sixth-failure actions. Require the service, receiver trial, physical mapping and hands-on rescue for commissioning. Test a solo setup separately from the peer case. | A veto is missed, restoration is uncertain, the sixth branch never fires, or only fabricated events demonstrate the claimed fix. |
| v0.5 · E1–E4 | Handoff, Vellore owner trial and [general 1..N sign-in builder](portal-builder.md). Teach and test visibly. Begin after v0.1 in parallel with machine work. | The endpoint or method is ambiguous, terms changed, or a rejected transaction can be automatically repeated. |
| v0.6 · F1–F2 | Combine Vellore enrollment and machine identity. Qualify locked and fresh cold-boot transactions with the owner absent. | Login needs a local user, a carried-over session is the only evidence or the grant cannot be revoked. |
| v0.7 · H1–H2 | Per-site visible automatic use, then a separate headless option on supported owner profiles. This work can overlap v0.6. | Hidden behavior differs, a challenge loops, a stale form can act, or a browser or driver stays resident. |
| v0.x exit · G1–G2 | Combine all supported components on the same qualified setup. Exercise [all 21 campaigns](device-lab.md), remote work, startup, upgrades, recovery and cleanup. | Any required positive demonstration is missing or safety, privacy or budget gates remain open. Mark the unproven claim plainly. |

E1–E2 are the interactive operator track required by F1–F2. E3–E4 and H1–H2 are the general owner's browser track. A delayed headless feature does not delay proof of the campus boot transaction. Including the general builder in the v0.x exit is a proposal. The owner requires it after v0.1 without specifying its final release number.

Do not combine a radio test on one PC, a Vellore login after local sign-in on a second PC and a staged alert on a third into one unattended success. Keep a public compatibility matrix of tested Windows edition, build, adapter family, driver, profile scope, accepted network topology and actual result. Leave device identifiers, private operator details and people out of it.

## A budget for an app people leave running

These are proposed **engineering ceilings to test**, not a result of the [tiny worker comparison](../research/language.md). Measure a healthy, awake PC with the main window closed, startup finished, validation enabled and the same baseline work. Count the entire relevant process tree, including a service, tray, helpers, any browser components and cleanup. Report open-window, repair and connector peaks separately.

| Measure | v0.1 | Machine mode with outside check-ins |
| --- | ---: | ---: |
| p95 private commit across the app | ≤12 MiB | ≤20 MiB |
| p95 sum of working sets, shared pages counted twice if present twice | ≤30 MiB | ≤50 MiB |
| CPU seconds per awake hour | ≤3.6 | ≤7.2 |
| Equivalent mean use of one logical core | ≤0.10% | ≤0.20% |
| Healthy two-way network traffic per awake hour | ≤0.75 MiB | ≤1.5 MiB |
| App-triggered healthy periodic scans | 0 | 0 |
| Healthy scheduled control rounds per awake hour | 30 | 30 |
| Additional remote check-ins per awake hour | 0 | 30 |

For time-aligned full hours and stable schedules count requests in half-open windows. Count DNS, TLS, certificate checks, provider retries and attributed platform work in wire and energy comparisons. CPU percentage is `100 × process CPU seconds ÷ awake wall seconds` on a one-core basis. A 16-thread Task Manager percentage can hide this cost. Identify blocked versus runnable threads. Compare actual wakeups with expected timers and investigate unplanned one-second polling.

**Measurement design.** Capture at least eight stable awake hours per configuration, a 24-hour soak, 100 repeat UI or reconnect cycles and three paired eight-hour battery blocks on representative hardware. Sample private memory and handles at a fixed interval from an external monitor. Compare first and last steady windows after the same settling period. Aim for ≤1 MiB retained growth per 24 hours, ≤5 extra handles after 100 cycles and ≤1 percentage point of full-charge additional drain per eight hours versus matched Windows alone. Repeat a battery result if environmental or measurement noise overlaps the proposed effect. Never report negligible impact from a single short desktop trace.

Trace CPU, wakeups, disk, packet totals and scheduling with Windows Performance Recorder and Analyzer. Inspect battery fill level, screen state, signal, power plan and workload without collecting private network identities. Alternate baseline order. Include at least a lower-power laptop and a second driver family. A test whose profiler overhead dominates needs a lighter measurement. Do not weaken endpoint trust, path attribution or lifecycle checks to save memory.

## Rollout and rollback

1. **Private fixture.** Use synthetic events and a controlled access point. Exercise denial and removal before any live trial. Keep the release package signed, reproducible and easy to uninstall.
2. **Opt-in pilot.** Provide the exact support matrix and limitations, owner-visible settings, redacted local reports and an independent recovery plan. No cloud account is required to use ranked recovery. Compare the owner's existing setup first. No campus failure injection.
3. **Widen by evidence.** Review paired outcomes, unnecessary interventions, active use, permission refusals, resource budgets and lifecycle failures. A wrong join, charge, unintended secret release, repeated harmful repair or missed stop freezes the affected rollout. Preserve evidence and disable the affected ability locally, then ship a signed fix with a regression case.
4. **Withdrawal.** Let users stop, export a redacted record and uninstall offline. Preserve Windows profiles and user choices. Verify pending operations are drained and grants, startup, device helper and connector are gone. Explain any remaining provider-side cleanup. Never let a rollback revive a revoked action.

The [future portfolio](../product/futures.md) stays independent. Bring one experiment into the product only after the smaller remedy fails in observed use and the owner accepts any new cost or trust boundary.
