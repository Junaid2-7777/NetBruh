# Unattended mode · prove the dorm case

[Observed behavior](../research/watchdog.md) · [Proposed constants](policy.json) · [Machine readiness](../research/remote-readiness.md) · [Qualification](device-lab.md)

**Required later in v0.x.** Install and commission this mode separately. Keep it off on a basic v0.1 installation. A service starts at boot, works through an awake lock or sign-out, rejoins approved machine profiles, runs the local watchdog and can check in to an outside observer. The original two-minute, third-miss and sixth-miss behavior is a capability floor. Timing, eligibility details and safety limits below are design choices. A configuration that cannot perform a step must say so.

## Before the owner can rely on it

1. Select one dedicated physical adapter. Verify profile scope, location/API permissions and noninteractive use **under the exact service account**. Approve the machine order explicitly and grant **Recover when this PC starts disconnected** for the boot test, including delayed AP arrival. Leaving it off limits coverage. Review **Retry unexplained drops** separately. Never infer these grants from user startup. Never import a private desktop queue into a boot service. Apply the [same eligibility filters](recovery.md). Pre-login requires a previously witnessed, machine-usable all-user profile and working cost evidence or a scoped owner exception.
2. Exercise the service with the console untouched. Record verified association, permission to use both internet controls, metering and any Vellore enrollment. If the service cannot establish which profile is current, report that restriction and disable actions needing it. A desktop consent prompt cannot solve an empty room.
3. Qualify the exact adapter, driver, build, power state and privilege boundary for each repair on a recoverable lab system. Exclude unresolved sharing, mobile hotspot, virtual radios, another user's activity and configurations where a reset could cut off a working control channel. Require independent confirmation of successful restoration. Separate **Allow radio recovery** and **Allow device restart** choices. Disable the latter without the former. Recheck both grants and budgets before the sixth action.
4. Enroll an optional outside receiver, deliberately miss check-ins on the actual enrolled check in a planned test, confirm an alert through the intended channel on a separate device and verify recovery. A staging check is useful for practice but cannot commission the real one. An owner can decline this feature. Show **Outside alerts off** in that case. Full reference qualification includes this test.
5. Verify a remote connection and actual job progress from an independent device. A real Windows restart, cold boot after power returns, an awake lock and a sleep/resume cycle need separate results. Firmware, disk unlock, remote access and starting the job remain outside NetBruh. Do not configure auto-logon, change BitLocker or keep the PC awake without the owner's knowledge.

Report each row as **Proven on this configuration**, **Not tested**, **Blocked** or **Needs a person**, with a last test date. A change of adapter, driver, relevant build, credential, endpoint or power plan invalidates affected evidence. Never summarize a local observation as an end-to-end pass.

## One clock, independent evidence

Use awake monotonic time, a boot identity and a schedule anchored when the worker becomes ready. Evaluate at fixed 120-second boundaries. A round can finish after its slot starts. Never schedule the next slot from its completion. Allow 15 seconds of start lateness for the trial. A later start, suspension, missing scheduled observation or stale token breaks the run. Begin a fresh assessment after resume and settling. No catch-up. An event may rejoin an eligible network or confirm recovery earlier, but cannot count as an extra missed check.

| Record | Evidence | What it can change |
| --- | --- | --- |
| Adapter and profile | Presence, power, identity, association, current Windows reason | Eligibility, fresh join attempts and local evidence |
| Path streak | Qualified failures on one association as defined in [v0.1](recovery.md) | After two, prefer an eligible different network. Clear on change of binding. |
| Local repair streak | Qualifying uninterrupted slots for the enrolled adapter below | At exactly 3 and 6, consider the corresponding authorized action. A real interruption breaks the run. |
| Incident ledger | Opaque episode, spent actions, unresolved operations, pause, protected rolling limits | Survives a worker restart. Limits cannot be cleared by editing order or relaunching. |
| Outside receipt | Last independently observed receiver time | Alerts on machine silence. Never increments or clears either local streak. |
| Workload | An authorized observer sees recent successful work | Determines whether the owner's job is back. A workload failure alone never resets Wi-Fi. |

### What counts toward three and six

A missed slot means there is no valid evaluation. A **qualifying failure** means the evaluation completed with current, sufficient evidence. Keep these distinct.

- **Driver evidence.** A fresh, matched terminal local driver operation failure during a legitimate join, on an enabled, identified device with an eligible AP present. Exhaust safe alternatives first. The concrete fixture is [a driver-operation failure reason](../research/connectivity.md). Normal disconnects, stale reason codes, access denial and missing APs do not establish this.
- **Dedicated-PC internet failure.** Separately permit the reference behavior for a commissioned machine whose owner accepts interruption. Both calibrated controls must fail on the intended path with complete family coverage. Require fresh, authenticated, independent evidence in this slot of a working same-uplink peer while this machine fails. Prove the peer used the very same exit with no alternative route. A Windows indication can agree with both failed checks during a common outage, so that combination alone is ineligible. Require no other eligible working option or untried backup. This agreement can still share an upstream cause. Label it **Connection unavailable · cause unknown**. Withhold the ground truth from the worker during a lab-wide upstream loss. Even one unnecessary reset fails qualification. Disable this path on configurations that cannot distinguish the required negative controls. A known common outage vetoes repair.
- **Hard vetoes.** Success on a permitted path, work or sharing to protect, another functioning management link, power or policy ambiguity, a conflicting result, unknown coverage, sign-in, manual intervention, uncertain cost, active handoff or another repair. A pending or ordinary policy hold breaks the local run. An in-flight authorized repair preserves its current count only through completion before the next usable slot. If still unverified at the next slot, break the run and reconcile.
- Keep a single class of evidence across a run. A switch from driver to path evidence or a new profile starts a new run. Preserve the logical adapter and target across a NetBruh-initiated radio pair only if both identity and restoration are confirmed. Refresh **all** actual handles, generation tags, costs and probes. A fresh result is required for each vote. A successful API invocation is never a path success.

The dedicated-PC case broadens the driver-only trial described in the research. It is the most important false-positive test. Compare the same sequence with the entire ISP down, a captive session, a stale Windows indication and an endpoint outage. If the tested signals cannot discriminate, ship narrower support, document the gap and leave that reference scenario unqualified. An all-purpose “internet down means driver broken” rule is unsupported.

### Keep the driver path executable

Ordinary 30, 60, 120 and 300 second pass backoff would eventually skip watchdog slots. After a matched terminal driver fault with alternatives exhausted, enter **scheduled driver reconciliation** in authorized unattended mode. Suspend the ordinary pass timer. At each eligible 120-second boundary before the 15-minute deadline, open a new supervised pass with at most one real, authorized join on the same eligible target. Consume its own fresh terminal failure once, in that slot only. The trigger event itself never votes. Re-evaluate the entire order and all guards first, including the three-joins-per-120-seconds rolling cap. If a backup becomes eligible, use normal priority recovery instead.

Example. An initial join fails at second 8. Scheduled joins begin at 120, 240 and 360. Assume immediate terminal results for illustration. The supervisor restores the radio and may use one additional budgeted **nonvoting** rejoin. If still failing, joins at 480, 600 and 720 supply new votes. A missing or late terminal result cannot be carried forward. On budget conflict, a disqualifying event, successful join, terminal repair or the 15-minute deadline, end this special schedule and reconcile. A gap breaks the run. No timer can create evidence that a join never provided.

### A full uninterrupted trace

Assume the last confirmed good evaluation was at 00:00. The selected device and authorization are stable, the PC is awake, no usable alternative exists, both actions are enabled and no guard changes. Times below are **nominal slot starts**, with real evaluation and operation time added.

| Elapsed | Consecutive failures | Expected action |
| --- | ---: | --- |
| 02:00 | 1 | Start an incident if one is not already open. No hardware action. |
| 04:00 | 2 | Continue bounded recovery. Give any newly eligible alternative priority over repair. |
| 06:00 | 3 | One local software Wi-Fi off/on pair. Verify state restoration immediately. This is not the internet-success test. |
| 08:00 | 4 | New evaluation after verified restoration. Keep the radio action spent. |
| 10:00 | 5 | New evidence only. Revalidate machine eligibility. |
| 12:00 | 6 | One exact device restart. Never run the radio branch at six. Observe actual lifecycle, association and path. |
| 14:00 and 16:00 | 7 and 8 | No repeated hardware actions. Observe, wait or retry within the approved budget. |
| About 17:00 | Separate deadline | Fifteen minutes since the first confirmed failure near 02:00. Record why recovery is incomplete and reduce retry frequency. |

If the outage is discovered earlier by an event, the 15-minute deadline can land earlier. Use first confirmed failure completion, not the first missed heartbeat. At an exact tie, the reminder can coexist with a qualifying action without granting one. The local two-minute observations and optional heartbeat continue. The five-minute floor is for timer-driven **join retries** after escalation. It does not authorize fabricating failed joins to keep a streak alive.

If access is verified at 06:25, stop escalation immediately. No restart is due at 12:00. Keep the incident open for 240 seconds of stable verified service to prevent rapid rearming. Require fresh confirming observations spanning that interval. An unknown observation breaks stability. A brief recovery clears streaks but keeps previously spent action limits. If an unknown slot follows the radio cycle, a new uninterrupted run of six can eventually qualify the restart only with a proven restoration and the same incident. Never count an old or unanswered request as a new failure.

## Repair as a bounded transaction

**Radio pair.** A separately supervised operation performs and owns both transitions on the verified physical layer. It checks that hardware and software began on, verifies the enrollment against fresh OS state, obtains exclusive action ownership and records the pre-state, boot, device, operation, phase and expiry before switching off. Arm the restorer **before** off. Aim to restore immediately within a 10-second pair deadline. Observe the actual on state and rejoin through the normal queue. A pause cancels new work but cannot abandon an unambiguously owned restoration. A fresh owner off request takes priority.

**Device restart.** At six, require recorded, confirmed restoration of the earlier pair in this incident. Re-enumerate the original physical instance. Authorize one exact-instance Windows operation selected by [the device comparison](../research/windows-recovery.md), never a class-wide command, adapter-name match, reinstall or system reboot. Stop on veto, reboot required, changed identity or a 60-second readiness deadline. Record an independently observed device lifecycle, then association, internet and remote outcomes separately. A property change or a return code does not prove a driver image reloaded. Until a supported equivalent restores the failed device in the target case, leave this milestone open.

**Failure and replay.** Spend each action durably before dispatch, including failures with uncertain outcome. At most one of each per incident, at most two radio pairs and one device restart in a rolling 24 hours. Require the corresponding higher action to be available before presenting full coverage. A known clock rollback or unreadable ledger disables disruptive action until reconciled. A stale off record after a double crash cannot identify owner intent. Never blindly turn the radio on. Mark **Restoration uncertain**, stop further changes and rely on the independent alarm. Report this as a failed recovery even if the product acted conservatively.

## The remote contract

The proposed receiver is a per-device [Healthchecks.io](../research/watchdog.md) ping address, or a compatible user-controlled receiver in a separate failure domain. It is a bearer secret, stored apart from campus credentials. One empty HTTPS POST per 120 seconds only after a current evaluation completed. Use approved egress and cost. Never send a name, identifier in the body, logs, URLs for other checks or credentials. Do not replay a backlog. A stalled decision loop must not be kept green by an independent timer.

An evaluated worker with Wi-Fi trouble may still check in over approved Ethernet. Describe this as **PC checked in**, never **Wi-Fi healthy**. Require the expected response and commission end to end. A 120-second period plus a proposed 180-second grace gives eligibility for a down alert at 5 minutes after last receipt. Delivery and grace in the source video are unknown. Test an outside alert before relying on it.

**Pause recovery** stops WLAN actions, portal work and active control probes. If outside monitoring stays on, the same decision loop still evaluates the pause state, critical ledger and authorized egress at each boundary. A hung worker cannot produce a fresh evaluation. **Pause all** also stops check-ins. Scheduling a pause at the receiver is separate. Display what will continue and the risk of a silence alert before sleep, uninstall or planned maintenance. Provide instructions for pausing the receiver separately without collecting a project-wide API key. If the PC has no route it cannot deliver an “I am down” message. An independent receiver can notice the gap.

If restoration becomes uncertain and an approved route such as Ethernet remains, replace the next normal success with a single [failure signal](https://healthchecks.io/docs/http_api/) on a compatible commissioned receiver. Persist the attempted signal and withhold success until reconciled. If unsupported or offline, withhold success and rely on the gap alert. Do not report a stranded adapter as healthy merely because the service is still evaluating. Test each route and recovery after the critical state clears.

**After 15 minutes**, show the last useful evidence, choices tried, policy holds and a short next step. The outside observer may already have alerted. No automatic router restart, factory reset, DHCP-stack reset, Windows reboot or change to other people's equipment. A remote desk, a shared campus router and a failed Wi-Fi device are separate responsibilities.
