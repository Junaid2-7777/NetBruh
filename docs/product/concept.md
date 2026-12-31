# Leave a job running

**NetBruh · product direction** · [Evidence](../research/README.md) · [Decision record](decisions.json)

A laptop is downloading a large build in a hostel room. The owner leaves for class. The laptop still shows Wi-Fi bars, the access point has lost its uplink and a phone hotspot in the room still has data. Should the laptop switch, wait, or ask?

**NetBruh lets the owner answer before leaving.** Choose the networks Windows already knows, put them in order, see which can be tried right now, and decide whether the laptop may interrupt a failed connection to reach a backup. On return, read one account of what the PC tried and what actually worked.

The first promise fits in a sentence. **When my connection fails, try only the Wi-Fi networks I chose, in my order, and tell me whether internet access came back.**

## Design from three different mornings

| Situation | What success looks like | What would break trust |
| --- | --- | --- |
| A student is away for an hour. The AP powers off. | Windows gets a chance to reconnect. If it cannot, the laptop joins the highest eligible saved choice and checks that path. | The app spends the phone's data allowance without consent or jumps to a stranger's open network. |
| Someone is halfway through a long transfer. Wi-Fi still shows Connected. | The app distinguishes a working Wi-Fi link from usable internet and from one failed site. A working approved backup stays put. | A blocked probe interrupts a working transfer. The app claims the transfer resumed without checking it. |
| A founder is away for a week. A dorm computer restarts overnight. | In later v0.x, a service recovers before sign-in. The owner can tell separately whether the PC checked in, whether remote access works, and whether the job progressed. | A green status after the first login hides the fact that login itself started the work. |

These are design scenarios. The [field reports](../research/field-notes.md), [feedback cases F01–F10](../research/feedback.md) and [confirmed reel](../research/watchdog.md) motivate them. They are not interviews or estimates of demand.

## Which product is worth building?

| Direction | Fits the first failure? | Fits an empty dorm after reboot? | New cost or risk | Decision |
| --- | --- | --- | --- | --- |
| Windows settings assistant | Helps if the profile was configured incorrectly | Only if Windows already handles the entire case | Minimal, but leaves silent upstream loss unresolved | Offer a way out during onboarding. Compare against Windows alone. |
| Strongest-signal switcher | Sometimes, especially for roaming | No assurance of boot or internet recovery | Can interrupt a usable link and ignore data preferences | Keep signal informational. The owner's order wins. |
| Strict queue with verified fallback | Yes, if a usable approved profile exists | Needs a boot service later | Probe operation, false positives and a single-radio interruption | **Build this first.** |
| General sign-in assistant | When a supported site requires a fresh login | Only on an unlocked desktop with separate opt-in | Ambiguous controls and result, local storage, disposable browser cost | Teach a visible form after v0.1 and graduate to background use per site. |
| Campus sign-in client | Only for an expired portal session | Yes with an approved service flow | Secrets, changed pages and session limits | A separately enrolled Vellore capability in v0.x, after the first release. |
| Full unattended watchdog | Covers the first case with more machinery | Yes on qualified machines | Elevated rights, outside monitoring and a real risk of stranding the PC | Required in the v0.x line. Qualify it separately. |
| Bonding or continuity service | Can help live sessions with independent paths | Still depends on power, boot and identity | Extra uplink, transport partner, privacy and ongoing cost | Try only when users have a measurable continuity problem. |

[Comparable tools](../research/products.md) already handle most individual steps. The most demanding substitutes to beat are Windows alone, wifi-fallback for ordered selection, Thunder for measured switching, a VIT-specific tool for captive sessions and a local watchdog paired with an external check. If correcting one Windows profile fixes the issue, tell the owner. A repeated problem after that correction is better evidence for keeping another process running.

## The useful surprise is a rehearsal

The most important button after **Save recovery order** is **Preview an outage**. On one adapter, testing a different SSID for real can drop the active session. Simulate the policy on a dated snapshot instead. Show the first eligible target, every skipped choice with a reason, and what would happen if that target also failed. Let a person discover a missing hotspot, cost approval or queue mistake before leaving.

Consider this fictional recovery order.

| Rank | In the saved order | In a rehearsal where Cedar loses internet |
| ---: | --- | --- |
| 1 | Cedar | Still joined. Both allowed checks failed twice. Set aside for this pass. |
| 2 | Annex | Visible, previously used and approved. Try first even with a weaker signal. |
| 3 | My phone | Visible, previously used, metered. Skip unless separately allowed. |
| 4 | Guest | Open. Skip without global open permission and explicit profile approval. |

If Annex works, stay there. If it disappears, re-evaluate the live order. If no fallback is authorized and Cedar is still joined, preserve it. “Can try” is an eligibility claim. No preview can promise that a phone will still be nearby in an hour.

Later, **Check before I leave** can add a witnessed cold boot, a missed check-in reaching a second device, the latest independent remote result, and the date of the last Vellore rehearsal. A simulated switch, a real verified connection and an untested boot must look different.

## Release contracts

### v0.1 · Ranked Wi-Fi recovery

One installed user, one selected physical adapter, one ordered queue, a small tray process while that owner is signed in. Support normal awake use and an awake locked session. A fresh sign-in can launch the app by default. Start with Windows-managed, previously used profiles. Handle real loss of association and loss of usable internet on a supported path. Include the minimum consent, status, pause, preview and history needed to trust those actions. Open and metered permissions only narrow the eligible queue.

**Leave out** portal launching, filling and credentials, before-login services, remote pings, router or local hardware resets, route rewriting, automatic return to a preferred network and a resident browser. A sign-in hint is a reason to avoid misdiagnosing a connection. It is never a login attempt in this release.

### Rest of v0.x · An empty room is the acceptance test

The line is incomplete until the following are demonstrated on a named supported configuration, even if earlier builds are useful.

- The [watchdog](../research/reference.json) runs locally on an awake machine without an interactive user. Two-minute checks, one local Wi-Fi cycle after three eligible consecutive failures, one selected-device restart after six, verified outcomes and separate two-minute check-ins to an outside observer. A real notification must arrive after silence.
- [General sign-in](../plan/portal-builder.md) lets an owner teach fields 1 through N and a completion action on an independently confirmed site. Start visible, test both site and internet outcomes, then offer optional background use. Show how to find and delete the encrypted record.
- [VIT Vellore hostel](../research/vellore.md) can reauthenticate the enrolled owner after expiry and after reboot before Windows sign-in under the confirmed project permission. Ordinary sign-in assistance elsewhere remains separate. A login that requires the returning owner fails this target.
- The [power-return test](../research/remote-readiness.md) shows what Windows, firmware, networking, an existing remote service and the actual job each restored. An external alarm can tell the owner when the local worker cannot run.

### Beyond beta · Protect the work

Treat the user's job as the next unit of recovery. Prove that a remote task is still advancing, tell a partner app it is safe to resume a transfer, or verify a spare connection before interrupting the main one. [Network capabilities](../research/future-networks.md) put real boundaries on each idea. A single Wi-Fi switch can change the IP address and break a session. Measure useful work, not just bars.

## What would change this direction?

- Windows alone matches the queue in representative failures. Narrow the audience to incidents Windows fails to resolve, or keep only the preparation and diagnostic tool.
- Users reject active checks. Support an explicitly limited link-only mode and be clear about silent upstream outages. Do not advertise complete verification for that mode.
- False switches interrupt useful work. Revert to showing a recommendation for the affected configuration until the evidence improves.
- Boot access or safe restoration cannot be qualified on common hardware. Publish the real support matrix, keep the useful lower tier and leave the v0.x goal open.
- An operator supplies a secure device enrollment that removes recurring login. Prefer it and retire the more fragile integration when it solves the job.

Start with a free local pilot and user-controlled external monitoring. Avoid a NetBruh account, ads, a network atlas or selling network data. Test whether a paid service would be valuable only where someone is actually operating independent infrastructure or supporting a fleet. Market evidence is still missing.
