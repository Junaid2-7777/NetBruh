# NetBruh

**If your Wi-Fi stops working while you’re away, try the next network you approved and check that the internet came back.**

[Open the desktop guide](desktop.md) · [See the mascots](../branding/README.md) · [Try the earlier walkthrough](product/rehearsal.md) · [Read the research](research/README.md) · [Review the release plan](plan/releases.md) · [Resume the project](state.json)

The [v0.1.5 Windows development build](../README.md) includes a native tray app and an isolated [offline preview](product/desktop-preview.png) with invented networks. The [order editor](product/desktop-order.png) lets you drag a network into place. [Saved profile search](product/desktop-profiles.png) filters the list as you type. [UI size](product/desktop-settings.png) adjusts text and icons while the window stays put. The [desktop guide](desktop.md#getting-around) covers resizing, [daily logs](desktop.md#daily-history), the taskbar, sidebar meters and [keyboard shortcuts](product/desktop-shortcuts.png).

The [v0.1.4 performance audit](optimization.md) covers idle work, rendering, search and storage. The [earlier comparison](desktop.md#preview-memory) covers two preview runs each for v0.1.1 and v0.1.2. Live recovery remains untested. No installer or campus deployment is available. The [browser walkthrough](product/rehearsal.html) is an earlier planning artifact.

## Start with one bad night

Cedar is first in your list. Annex is second. Your phone is third and charges for data. Guest is open. You leave a large transfer running.

| What happens | Proposed v0.1 decision |
| --- | --- |
| Cedar disappears | Give Windows eight seconds to recover. Confirm the evidence, then request the first eligible saved profile. If Cedar has returned it can qualify again. |
| Cedar still has full bars but its upstream stops working | With consent, verify the selected Wi-Fi path. Two consecutive complete failures against both calibrated destinations can justify a trial of Annex. Allow roughly 2–4 minutes plus the last check and the join. |
| The phone is stronger | Honor the order. A paid choice needs its own grant. An open choice must be saved, previously used, listed and separately approved. |
| A single website fails, a VPN moves or the resolver stops responding | Keep the connection if the evidence is incomplete. For an uncertain current path, a present owner can approve one named alternative. |
| Windows connects elsewhere, you disconnect, or a sign-in page appears | Respect the current choice or hold. **No portal login in v0.1.** The app governs its own requests. Windows can still make independent choices. |
| Annex works and Cedar returns | Stay on Annex. Show who made the switch, what was checked and when. Existing transfers may still need to resume. |

The first decision is whether to trust the app while absent. Show which backups are usable **before** the owner leaves. The [interaction design](product/experience.md) separates nearby, saved, open, manually tryable and eligible backup counts. A saved profile does not guarantee a working password. [Preview](product/rehearsal.html) explains why a row is skipped without connecting to it.

## What the evidence changed

**There are close alternatives.** [wifi-fallback](https://github.com/FYJ2024/wifi-fallback/tree/0df6c6eb8d7718e1fd9c6e91eef7afd33b186169) already has an ordered Windows list. [Thunder](https://github.com/GunturThunder/Thunder-WiFi-Switcher/tree/5846a17e41aa486d2b3326d8ff824a9c2ef23acc) examines link quality. [Wifix](https://github.com/DukeAvi/Wifix/blob/b3c10d12c5e4a18cc20de3da76a706b500bb0f9d/README.md) tackles campus sign-in and recovery. [WiFi Web Login](https://www.wifiweblogin.com/guide.html) lets people teach a portal. The case for NetBruh depends on how reliably an owner can predict the next action, trust it on a metered or shared network and find out what happened afterward. Test those claims against Windows alone and the [closest tools](research/products.md).

**Rust on Windows.** The owner selected Rust and is focusing development on Windows. The first target is native Win32 on x64 MSVC. In [five small Windows worker experiments](research/language.md), the median private memory was about 1.50 MiB for C and C++ and 1.53 MiB for Rust. The C-to-Rust difference was 24 KiB. Measure the full Rust tray, callbacks, cancellation and probes on hardware. Test an idle ceiling of 12 MiB private commit and 0.1% of one logical core for v0.1. Those targets are unproven.

**A browser changes the budget.** The [offline browser exercise](research/browser-runtime.md) measured roughly 353 MiB for Chrome plus its driver and 469 MiB for Edge plus its driver on this PC. Run the later browser feature only on demand, then close its entire process tree. Keeping the driver alone would exceed the proposed tray budget. The [form tests](research/lab/forms.md) also caught two wrong predictions about password recognition. Require the native input type and owner-approved field evidence.

**Verification needs an operator.** A two-minute healthy schedule amounts to 720 control rounds per fully awake day. Disclose destinations and metadata, test on the actual adapter and budget the traffic. The [hosting model](research/probe-hosting.md) includes cost, failure and retirement cases. A public Wi-Fi indicator, a ping to the router and an outside heartbeat answer different questions.

## Release order

The current platform and language, v0.1 scope and overall v0.x outcomes are settled. Intermediate version numbers, budgets, timing and safeguards are proposals.

| When | Owner outcome | Where the decision lives |
| --- | --- | --- |
| **v0.1** | A small per-user Windows EXE starts at sign-in by default. The owner can turn startup off, reorder a private list, arm or pause recovery and see verified results. Works in an awake signed-in session, including lock. | [Exact recovery behavior](plan/recovery.md) · [Policy values](plan/policy.json) |
| v0.2–v0.4 | A separately enrolled PC can recover before sign-in, check in externally and perform guarded local repairs. | [Dorm watchdog](plan/watchdog.md) · [Windows architecture](plan/architecture.md) |
| v0.5 onward | Pick a network, map fields 1 through N, identify the final button or interaction, test visibly, inspect the website result and independently check internet. Gradually allow automatic use and optional headless Chromium. | [Portal builder and disclosure](plan/portal-builder.md) · [Form behavior](research/form-behavior.md) |
| v0.6 pilot | VIT Vellore hostel Wi-Fi can reauthenticate the enrolled owner while locked or after reboot **before anyone signs into Windows**. The owner has confirmed special permission. Older public policy material is historical. | [Pilot contract](plan/vellore.md) · [What remains unproven](research/vellore.md) |
| v0.x exit | Prove the combined claim on the same qualified installation, including independent evidence of remote access and new work. | [21 controlled campaigns](plan/device-lab.md) · [Case mappings](plan/device-lab.json) |
| Beyond beta | Explore resumable work, a phone as a scoped backup, outage rehearsal, a remote receipt for completed work and venue-assisted recovery. | [16 ideas and three rejected directions](product/futures.md) · [Six technical pilots](research/future-networks.md) |

### The dorm benchmark

The owner confirmed [@aidendjohnston’s Day 138 reel](https://www.instagram.com/p/Dg2E3GvTKAo/) as the reference. The [time-coded notes](research/watchdog.md) distinguish observed behavior from the proposed Windows adaptation. Evaluate every 120 awake seconds. On a sustained qualifying incident with no eligible alternative, try a local Wi-Fi cycle at failure three and one exact-device restart at failure six. Check in every two minutes with an independent observer that can notice silence even if the PC cannot send an alarm.

Keep this off in v0.1. Later, a dedicated PC owner can explicitly accept a potentially unnecessary local repair when there is no second machine and the cause remains unknown. A known shared outage, active protected work, sign-in or uncertain restoration still stops escalation. At 15 minutes from first confirmed failure, explain the problem and slow retries. Never reset a shared router. No uptime percentage is established.

### Remembering and forgetting

A one-way hash cannot refill a password field. Use an operator grant where available, otherwise offer **Use once** or an owner-scoped encrypted file at `%LOCALAPPDATA%\NetBruh\Portals\<opaque-id>.nbv`. Show the resolved location and deletion controls. The website can read entered values. A program acting as the owner can potentially read them too. [Six synthetic DPAPI round trips](research/lab/owner.md) confirmed same-context recovery only. The [boot enrollment](plan/connector.json) has separate consent, storage and revocation.

## First hardware checkpoint · pending

Use a disposable Windows 11 laptop, two controlled Wi-Fi networks with different exits, a visible decoy and an observer. Compare Windows alone with a small end-to-end build. Remove the first AP. Next leave the AP and name resolution working but interrupt its upstream. Finally break one control while useful work still succeeds. Measure time to a **new unit of work**, incorrect joins and needless interruptions. Stop claims that cannot survive the comparison.

The provisional [27-item build program](plan/roadmap.json) estimates **29–58 focused engineering days** for v0.1 with one experienced Windows engineer. The independent service study adds 2–4 days. External waits, field recruitment and platform rework are excluded. Re-estimate after the first three investigations. No calendar promise is implied.

## Evidence and project record

- [Research guide](research/README.md) links 38 product and platform entries, [time-coded notes from nine YouTube caption tracks](research/videos.json), social posts, guides, implementation reviews and the owner-confirmed reel. [The register](research/sources.json) groups 566 research URLs on 82 hosts. Multiple pages can come from one manual. This sample cannot establish demand, novelty or the frequency of a particular failure.
- [Product choices](product/concept.md), [decision record](product/decisions.json) and [proposed discovery study](product/discovery.md) separate the owner’s requirements from hypotheses to test with others.
- [Finite replay](plan/replay.md) checked 1,206,241 modeled comparisons with no mismatches. The [walkthrough tests](product/rehearsal.json) checked behavior in two browser channels. Actual network, boot, device, battery and portal trials remain open in the [risk register](plan/risks.json).
- [Validation and reproducibility](checks.md) · [Machine-readable status](state.json) · [Chronological log](log.md). For current decisions, use the owner’s latest scope in the [brief](research/brief.md) and the linked product and plan files. Research chapters preserve earlier alternatives.
