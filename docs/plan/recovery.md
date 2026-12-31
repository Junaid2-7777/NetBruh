# v0.1 · From failure to a verified connection

[Policy values](policy.json) · [Windows evidence](../research/windows-recovery.md) · [What a check proves](../research/connectivity.md) · [Why these intervals](../research/timing.md)

This specification chooses the initial behavior where research offered alternatives. The constants are proposed defaults for tests. **Only ranked, approved Wi-Fi reconnection belongs in v0.1.** No automatic portal activity, credentials, radio toggle, driver restart, router action, separate monitoring account or administrative daemon.

## What the owner is authorizing

One selected physical wireless adapter, one signed-in owner and a saved ordered list. The process may keep running while that session is locked and the PC is awake. Logoff ends coverage. Sleep pauses it. A different active console user cannot inherit the policy. Explain these boundaries before arming.

1. **Save** writes the order atomically and updates the preview. **Turn on recovery** authorizes automatic attempts and shows whether active internet checks will run. Startup at sign-in is a different setting. A blank list never connects.
2. A profile earns a prior-use record by matching a current, successful Windows association on this adapter. It must also be present in the accessible saved profile list. A staged profile alone does not qualify. To add an older unobserved network, join it normally through Windows once. Offer to record the current profile without interrupting it.
3. Capture the exact adapter GUID, case-sensitive Windows profile, SSID bytes with length, infrastructure type, observed authentication and cipher, profile scope and observation revision. Keep an opaque local ID for references. A readable label is never a key. Combine exact bytes with current security evidence. Even an identical tuple cannot prove the identity of an open access point.
4. On observed deletion, rename, independently detected replacement, relevant change or downgrade, mark **Needs confirmation**. Re-enroll. No exporting profile XML, reading Wi-Fi keys or asking for the Wi-Fi password. Windows handles credentials and enterprise provisioning. Require a currently visible, nonempty exact SSID. Never direct hidden discovery or include nonvisible profiles as candidates. A profile’s stored hidden preference is a [separate limitation](../research/windows-recovery.md). Exclude ambiguous security and policy-controlled profiles without an approved operating model.
5. NetBruh's order governs its **own requests**. Keep Windows AutoConfig, user priorities, automatic-switch flags, cost settings, routes and power policy intact. If Windows or the owner connects outside the list, stop directing that adapter and show **Connected outside your order**. Re-arm when the owner returns to an approved entry or explicitly restarts recovery while disconnected. Never evict a working connection to enforce exclusivity.

**What lasts across a restart.** Approval is for the [observable binding the owner used](../research/profile-continuity.md). Retain the protected witness, grants, stop state and spend. Discard live scan, connection and route evidence. Rebuild them, recheck the candidate's security and compare negotiated properties after the join. Temporary uncertainty holds the row. A confirmed mismatch retires it. A saved profile recreated with indistinguishable properties while the process was absent may match again. Tell the owner and provide **Forget approval** offline. Windows does not supply an immutable profile identity here. Never write a marker into the profile. Where stronger continuity is required, do not qualify automatic use.

## Count what Windows can actually tell us

Use a per-adapter snapshot. Deduplicate visible infrastructure choices by SSID bytes, BSS type and security, across multiple APs or matching profiles. Treat two different security configurations as different choices. Label the snapshot age. Never show zero from an unreadable or timed-out scan.

| Display | Set definition |
| --- | --- |
| Nearby | Distinct visible choices reported in this snapshot. Do not count out-of-range hidden rows or individual APs. |
| Saved nearby | Nearby choices with a matching accessible Windows profile. A password may be stale. |
| Open | Nearby choices with open authentication and no link encryption. Label Enhanced Open separately. |
| Can try | Connectable choices in the union of saved and open or Enhanced Open. Count a saved open choice once. Unknown security or a Windows block does not qualify. Manual connection may still require Windows interaction. |
| Approved here | Distinct choices meeting the standing queue, scope, security and cost guards in this snapshot. Can include the currently joined network. |
| Backups ready | Approved choices available for the next *different* join after excluding the current, failed, already attempted and cooling-down entries. |
| Internet checked | Last fresh result, time and tested path for the **current** connection only. The label never applies to every row in a list. |

Example. Seven choices include three saved and two open, with one overlap. One saved closed profile is blocked. Four distinct choices qualify before the block, three after it. One may be approved. Denied location access changes the display to **Nearby unknown** and a settings explanation. It can disable switching even while Windows itself remains online.

## Filter first, then preserve order

Evaluate each row against the latest authorized snapshot, never a cached list of commands. Do not score signal strength, latency, speed, popularity or remembered keys. An entry may leave and rejoin eligibility without losing its position.

| Check in order | When it fails |
| --- | --- |
| In current queue, enabled, saved, witnessed, exact identity still matches, accessible in the active session | Skip. Require confirmation after a binding change. |
| Present in a reliable, recent snapshot, Windows can attempt this connection | Skip for now. Do not convert a failed scan into absence. |
| In verified mode, both controls have valid calibration for this binding | Skip uncalibrated backups. Offer setup while joined or a clearly separate link-only mode. |
| No managed restriction, interactive credential prompt, security downgrade or prior access denial | Hold that entry until a new owner-confirmed successful Windows join or policy change. |
| For open and OWE, global open opt-in **and** per-entry confirmation | Skip. An arbitrary open network may be shown in Nearby, never tried. |
| Cost is known unrestricted, or this entry has explicit authorization for metered or unknown cost as applicable | Skip without consent. Roaming, near limit, over limit and congestion veto automatic trials. The user must understand that other apps may spend data after a join. |
| No cooldown, already-tried flag, unresolved operation or failed-current exclusion | Skip until the appropriate pass or deadline. |

Check cost before association and again before sending traffic. Compare [exact profile and uniquely mapped disconnected records](../research/windows-recovery.md) where available. Stale or conflicting records cannot confer free use. An owner-authorized hotspot exception covers only that exact entry and the disclosed traffic. A change to a more restrictive state suspends new app-initiated traffic immediately. Keep Windows in control of the existing association. Notify the owner and, if still in use after 30 minutes, remind them once. No app-wide data cap is implied.

## Two detectors, one writer

~~~mermaid
flowchart TD
    A[Observe adapter and session] --> B{Allowed to act?}
    B -->|No| H[Hold with a reason]
    B -->|Yes| C{What changed?}
    C -->|Link lost| D[Let Windows settle]
    C -->|Still joined| E[Verify selected path]
    D -->|Windows recovered| E
    D -->|Still disconnected| F[Read current recovery order]
    E -->|Usable| G[Stay and record result]
    E -->|Unknown or sign-in| H
    E -->|Two qualified path misses| F
    F -->|No candidate| I[Bounded wait]
    F -->|First eligible| J[One exact saved-profile request]
    J -->|Matched completion| E
    J -->|Definitive failure| F
    J -->|Uncertain result| H
    I -->|New evidence or due| A
    H -->|Owner or evidence changes| A
    G -->|Next observation| A
~~~

**A link disappeared.** Coalesce duplicate notifications for up to 1 second, measured inside the settling interval. Give Windows 8 seconds from confirmed loss. Use 20 seconds after startup or resume. If a permitted connection returns, verify it before considering any other candidate. Treat loss of a previously approved association with an enabled adapter plus fresh evidence that its AP disappeared, or a documented failed roam with the prior path gone, as a reason to start this path. An absence alone does not rule out user intent. A single generic driver disconnect or a missing notification is insufficient. Never wait two watchdog periods before reacting to a known link failure.

**Do not wait on an old scan.** A drop from an approved association invalidates its pre-drop visibility, even when the last list is only five seconds old. If Windows has not recovered, no deliberate stop is known and permissions allow, request one bounded discovery refresh during settling before deciding whether the AP is gone. Use a post-drop scan completion and a fresh list for the same generation. A cached read never resets age. Non-observation supports a lost-link decision only alongside the other evidence. It does not prove power loss. Use the same 60-second active-scan cooldown and four-second deadline as the recovery pass. Never charge or request a second scan solely to enter that pass. If the cooldown blocks discovery, listen for an updated list and schedule one deferred evaluation at eligibility. A timeout is **Nearby unknown**, never absence. Keep the next permitted refresh timer armed during recovery even if there are no change notifications. This also covers late AP arrival at startup and an associated adapter whose upstream failed. A fresh A-still-present result remains ambiguous unless a more specific qualifying cause is known. Neither this discovery step nor a missing AP authorizes ignoring an explicit owner action.

**Intent is ambiguous.** An ordinary disconnect may lack a reliable actor. Explicit Pause, manual disconnect evidence, a user-selected different network, radio off, airplane mode, a managed block or an intentionally local network always wins. Otherwise default to a visible hold on an unexplained drop. Offer “Retry unexplained drops” as a disclosed opt-in for owners who regularly leave the PC unattended. With it, wait 30 seconds from the ambiguous event, allow cancellation and recheck all guards. State plainly that an unidentifiable manual action may be retried. Starting already disconnected requires a separate owner opt-in. A service restart or lock event cannot silently override a prior pause.

**The link stayed up.** When the owner enables internet checks, calibrate both project- or owner-operated destinations on a known-good path in the actual process context. Calibration means both controls returned their valid fresh echoes while joined, for this approved binding, worker identity, control-pair version and qualified network-policy class within the last 30 days. Enrollment tests both before adding an automatic verified target. Refresh from normal successful observations of each origin. New association or route generations always discard live results. A stored calibration may survive those changes only within the same binding and approved path class. Requalify on an identity, security, policy or endpoint change. A stale calibration makes a row observation-only in verified mode. If B was never calibrated and C was, skip B and try C. In link-only mode a previously used B may be joined without any internet claim. Without functioning checks, offer clearly labeled link-only recovery. The full v0.1 release test includes silent upstream loss with real approved endpoints.

**Keep backups usable.** Obtain test consent before asking the owner to visit each network. Witness the current saved profile and test both controls on that same visit. Track the two last success times independently. The earlier of their 30-day expiries determines readiness. At arming, display the number of currently usable backups, earliest expiry and any skipped choices. Offer a local reminder seven days before the last configured tested backup expires, plus a single status at expiry. Provide **Retest while connected** with owner-directed switching in Windows. Never visit a backup simply to renew a test. Day 31 with a dead primary and no valid alternate means **No tested backup**. The owner can join in Windows and retest, or deliberately select link-only mode and re-arm after reviewing its limits. No automatic downgrade, paid trial or extra check on an unapproved path.

### What a scheduled result means

Use a stable, randomized initial phase and a 120-second awake-time period. Alternate the first destination. Spend at most one additional destination on a suspect result. Reserve one extra success-only verification per slot after a join or a meaningful state change. Reserve that verification for the join when recovery is in progress. An early success can end escalation. A failure in the extra slot adds **no vote**. If spent, show **Joined · checking next** and wait. Provisioning and an explicit user test are separately initiated and rate limited. No regular Wi-Fi scans.

| Evidence in the same current generation | Result and action |
| --- | --- |
| Expected, fresh HTTPS body over a proven Wi-Fi path | Verified for that destination. End escalation and clear the streak. If another family or host failed, show partial reachability. |
| A positive response alongside credible evidence of captivity, including a walled garden that admits test hosts | Conflicting. Preserve the connection, show the sign-in clue and never infer full internet access. |
| Both calibrated controls incur attributable transport failure across every usable family, with no contradictory signal | One path miss per scheduled slot. Two consecutive misses on the same binding permit an ordered trial of a different entry. An interruption can take about 2–4 minutes to qualify, plus the last round's deadline. |
| No address, missing route or resolver failure | Give addressing 15 seconds after association. Report the failing layer. A never-ready new candidate with confirmed address acquisition failure can be skipped after reconciliation. A known existing LAN, DNS-only failure, unsupported family or ambiguous policy is held, not diagnosed as a dead radio. |
| A failed Windows probe, gateway ping, application, TLS check, HTTP error, proxy challenge, uncertain interface, VPN transition, missing permission, stale result or partial negative coverage | Unknown or limited. A single missing reply never causes automatic switching. Keep observing and break the run. A stale callback is discarded and cannot overwrite a newer result. |
| Windows or an operator signal suggests sign-in | No automatic portal opening or submission. In v0.1 hold the current association. When present, the owner can choose **Try Annex now** for a named eligible backup. No hardware action. |

The supported direct-path probe is a fresh HTTPS POST to an approved origin with a random 16-byte challenge represented as 32 lowercase ASCII hex characters. Expect status 200, the exact same body, valid TLS, current matching source interface and peer. No cookies, credentials, redirects, query identifiers or client certificates. Apply no-store, an 8 KiB received header limit and 64-byte received body limit. At most one address per usable family per origin. Budget 6 seconds per origin, 12 seconds per round including DNS. Start A and AAAA resolution together for eligible families. Reserve up to two seconds for DNS, then start the next usable transport after at most a 250 ms stagger when available. Do not spend the full deadline on one family before trying the other. Prefer one request on the winning connection. A family not attempted in time makes a negative incomplete. A stalled transaction after a winning handshake also needs complete negative evidence on any untested family. If that would exceed the allowance, classify as unknown. Details and cost assumptions are in [connectivity](../research/connectivity.md) and [hosting](../research/probe-hosting.md).

### A deliberate way out of an uncertain connection

When a portal hint or inconclusive **current** path is the only hold, show **Try Annex now** to the unlocked owner, naming the actual next eligible different choice. Explain the possible interruption. Bind the one-shot offer to the owner, exact target, current association and route, policy revision and incident. Recalculate the first eligible backup on click. If identity, eligibility, order, evidence or budget changed, withdraw the offer and ask again. A new first choice needs a new click. If access is now verified or a join is still outstanding, issue nothing.

One confirmation releases only that original uncertainty or sign-in hold. Recheck authority, visibility, known security, calibration, cost, explicit per-row consent, quota and fresh evidence on the proposed target. Never use it to release a pause, credential refusal, active sign-in, managed hold or an ineligible candidate. Spend the offer before making at most one request. No implicit cascade if that request fails. Further automatic work requires a new independently qualifying event. A resolver failure breaks the negative run, so a user who is away may still need help when DNS fails along with the uplink. [Experiments for that blind spot](../research/offline-dns.md) are observation-only. Never bypass normal name policy using an old address.

## Running one recovery pass

1. Read the current adapter snapshot. If the list is older than 60 seconds or a material change invalidated it, request one permitted scan, at most once per 60 seconds. Await confirmation or a four-second deadline. If visibility cannot be established, wait. Keep current status separate from the freshness of nearby choices.
2. If disconnected, consider the original network too, in its saved position. On two qualified failures while still associated, exclude the current advertised choice and all aliases from this pass. Record a 300-second hold on that failed path while the same association survives. Recheck other choices first. An ordinary timer cannot reissue the current association. A fresh verified recovery or confirmed physical loss and subsequent return removes that association-specific exclusion. Open a fresh pass on a genuine new loss, keeping prior security, cost, refusal, outstanding operation and rate-limit constraints. A new label for the same advertised choice does not create an alternative.
   With **Retry this network when it is the only choice** explicitly enabled, a single refresh of the exact current profile is allowed **after** that 300-second hold, once per incident, only if the latest two scheduled results still qualify and no other choice is eligible. Override only the tried-current exclusion for this branch. Recheck every other guard and debit the rolling budget. This might be a no-op. Never force a disconnect.

3. Spend a join token and issue a single profile-mode request for the exact profile **and approved SSID bytes**. [A null SSID can try other names in the same profile](https://learn.microsoft.com/en-us/windows/win32/api/wlanapi/ns-wlanapi-wlan_connection_parameters). Do not let one row expand the list. At most three join commands in a rolling 120 seconds. No profile twice per pass. If more eligible entries remain, continue the unfinished pass when the budget allows.
4. Wait up to 20 seconds for a terminal result. Check a fresh binding and stable state, never the API return alone. Authentication denial parks that row. A definite failure can advance to the next current eligible row. On timeout, cancellation or ownership uncertainty, wait at least five quiet seconds and require positive evidence that no old request can still be in flight. Without it, hold with a reason. Do not issue an interface-wide disconnect as cancellation.
5. After a matching join, allow addressing to settle, then check the path. If the new association is usable, stay. An unverified candidate gets the same evidence standards as the previous one. A failed verification alone cannot race through the whole queue. Preserve tried choices across the handoff, including profiles representing the same visible choice. Reset live votes on the new association. For example, two misses on A can take the PC to B. B must have two new misses of its own before C is eligible as a path fallback. An unclear B result holds there. Stop on a manual choice or unapproved association.
6. When exhausted, wait 30, 60, 120 and then 300 seconds between passes. A genuinely new eligible observation can end a wait early but cannot bypass consent, per-entry holds or the rolling budget. While still failing after 15 awake minutes from the first confirmed failure, show one local explanation and wait at least five minutes between timer-driven retries. Do not reset equipment. Clear the incident after 240 seconds of stable verified access with no intervening break. A successful current result suspends the reminder immediately. Link-only mode uses 240 seconds of confirmed stable matching association with **Internet unchecked**. A later failure inside that window starts a fresh streak and keeps the previous action limits.

## Edits, sleep and failure during a request

Each operation carries an owner, adapter binding, configuration revision, association generation and route generation. Maintain a separate serialized action ledger. Re-read before spending and before committing an outcome. Do not pretend Windows events include an application request ID.

| Event | Immediate result | After reconciliation |
| --- | --- | --- |
| Move C ahead of B before dispatch | Invalidate the candidate. | Evaluate C first. Keep spent budgets and skip rows already attempted in the pass. |
| Remove B after Windows accepted its request | Stop follow-ups and surface **Windows may finish connecting**. | If B became current, observe it as an unlisted connection. Do not disconnect or connect somewhere else to hide the race. |
| Pause or explicit disconnect | Persist a stop, invalidate pending actions and stop checks. | Require explicit resume. Leaving the UI open cannot restart it. |
| Permission denied, simultaneous owner session, lost callback stream or queue overflow | Discard affected evidence and invalidate pending work. | Reopen subscriptions, reconcile both OS and policy, then resume only when the original authorization remains valid. |
| Sleep, service restart or device removal | No catch-up votes. Keep prior spend. | Re-resolve identity and cost, observe the startup grace and require fresh evidence. A replaced adapter needs enrollment. |
| Windows connects to a healthy backup while waiting | Cancel the proposed join. | Verify only if permitted, stay on the working connection and credit Windows. Do not claim a NetBruh repair. |

**First-release exit test.** With fictional Cedar, Annex and a paid phone in that order, reproduce actual loss, silent upstream loss, a stale success from the previous path, OS self-recovery, a working weaker candidate, a deliberate disconnect, a mid-flight removal and an unapproved open AP. Show which attempt came from whom. Every NetBruh-issued join must satisfy the saved order and current guards. A correct quiet hold is a separate outcome from a successful repair.
