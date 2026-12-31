# Vellore hostel · a computer that can sign back in

[Technical findings](../research/vellore.md) · [Transaction outline](connector.json) · [Test cases V01–V16](../research/vellore.json) · [Limits](policy.json)

**Owner-confirmed requirement.** NetBruh has special permission for a VIT Vellore hostel pilot. The enrolled owner's PC needs automatic reauthentication after session expiry, during an awake lock and after a reboot before Windows sign-in. This is a later v0.x deliverable. **v0.1 contains no portal login, credential store or automatic browser launch.**

The [general sign-in builder](portal-builder.md) can support an owner's interactive pages independently. This chapter addresses the additional requirement of acting before anyone signs into Windows. A saved desktop form alone grants no such authority.

## Prove the right problem

A machine may fail to join Wi-Fi, join without a usable address, reach an operator sign-in page, finish sign-in without a route to the internet or reach the internet while a specific job is down. Each requires a different response. Treating a missing download as an expired session risks locking an account or switching another device off.

**Integration preference.** First test a revocable device authorization the operator can issue for the user's account. Support the owner's own portal username and password when that is the approved noninteractive method. In a documented web-form workflow, the dedicated connector obtains the current form state from the provisioned HTTPS origin, verifies the expected version and destination, supplies only the approved fields and evaluates the operator's result. It does not automate arbitrary pages. An ordinary desktop sign-in assistant can still open a verified site, and where the operator supports it fill the enrolled details with user consent. A manual-only challenge remains an explicit limitation of unattended use.

### Operator integration record

Keep the live configuration in a reviewed, versioned package outside this public plan. No private addresses, account details, request bodies, session identifiers or captured pages are needed to discuss the design.

| Required input before a real trial | Why it matters |
| --- | --- |
| Supported sites and profiles, security type, approved tenant, origin, HTTPS identity and network scope | A lookalike SSID or a redirect can point at a completely different site. A legitimate IP-literal destination needs a trusted exact IP identity. |
| Non-mutating status response, authorization method and approved success result | Distinguish “already has access”, “can authenticate”, “human needed” and “unknown” without submitting first. |
| Credentials or grant lifecycle, revocation, device count and deliberate sign-out signal | Avoid taking over another device's session, retrying old credentials or undoing an owner's logout. |
| Time, trust, DNS, proxy and identity-provider dependencies reachable while captive | A renewal flow that requires the internet it is meant to restore cannot pass cold boot. |
| Limits, expiry events, maintenance response, version rollout and operator test identities | Keep rate limits below the actual allowance. Reproduce failures without trying incorrect credentials on live accounts. |

The owner has supplied the authorization decision. These are technical inputs for the implementing team. Public listings suggest a portal family but do not identify the current deployed protocol. An old policy or a third-party extension must never be used to configure the connector.

## Enrollment with the owner present

1. Show the selected saved profile, operator identity and proposed rights. Explain what will happen while locked, after reboot, during expiry and on another-device conflict. Offer **Interactive only**, **Automatic while signed in and unlocked** and a distinct **Allow while locked or before Windows sign-in** grant. Only the latter can pass the full pilot. Default to no storage and no automation.
2. Verify the initial join and operator destination. The operator's secure login flow establishes a grant where possible. For a password-based method, provide a dedicated enrollment surface. No Windows logon password, autofill from a browser, credential import or entry inside the installer. Keep the queue editor and unprivileged status path free of secrets.
3. The owner authenticates the enrollment to the dedicated connector. Verify the service identity, enrollment version, approver and exact binding. Use a protected local exchange and an authenticated channel for secret-bearing material. The general watchdog may ask for status or request an evaluation but has no API for retrieving a credential. A separate approved machine profile is needed for the boot join.
4. The connector stores the minimum operator grant or user-supplied portal credential under its own dedicated account. Pilot current-identity DPAPI without impersonation and a dedicated ACL. Test service profile persistence, integrity, rotation, expiry, machine-account loss and deletion. If that fails, evaluate [the service-scoped key option](../research/vellore.md). Never silently fall back to a machine-wide readable secret or to Windows auto-logon.
5. Verify the initial transaction with the user present, confirm access and calibrate the controls **after** sign-in. Then run a separate controlled reboot. Mark the PC **Tested before sign-in** only after actual reauthentication, independent internet verification and required workload progress predate the first interactive login. A session that survived reboot is a useful control, not this test.

### A machine that has been off for a month

List the expiry of the operator grant and the 30-day test evidence independently. Display the earliest date that limits unattended operation and offer supervised renewal seven days before it. On day 31 after a fully offline month, a still-valid account cannot establish current access. In the initial pilot, allow Windows to associate normally. Report **Boot access needs a new test** if the path calibration expired. Do not claim automatic portal recovery, silently relax the join guard or loop waiting for two blocked test destinations.

The owner can complete the verified interactive flow, recheck both controls under the connector's intended machine context and re-arm. A future operator contract could allow non-mutating status and a narrowly approved renewal on an already-associated, independently proven binding without relying on historical internet checks. Compare that proposal on a controlled fixture before changing the current gate. Record time outside coverage in the availability report.

## Runtime transaction

~~~mermaid
flowchart TD
    A[Approved Wi-Fi joined] --> B{Current status}
    B -->|Already authorized| V[Verify selected path]
    B -->|Unknown or changed| H[Hold and explain]
    B -->|Needs authorization| C{Binding and grants current?}
    C -->|No| H
    C -->|Yes| D[Reserve one attempt durably]
    D --> E[One approved transaction]
    E -->|Accepted| V
    E -->|Denied or uncertain| H
    V -->|Verified| G[Close incident and clear transient state]
    V -->|Still limited| F[Recheck status without submitting]
    F -->|Unresolved| H
    F -->|Confirmed usable| G
~~~

- **Preconditions.** The correct machine authorization, approved queue row, current cost grant, exact Wi-Fi binding, consent generation, service identity, operator version, trusted origin and fresh positive evidence of captivity must all hold. Treat prior calibration as a requirement for verified automatic recovery. A newly enrolled machine first calibrates under supervision. Missing network permission, changed origin, unsafe transport, an unresolved prior send, competing Windows flow or untrusted route prevents secret release.
- **Single writer.** Obtain an exclusive per-enrollment transaction lease. A UI handoff, startup, unlock and timeout can all signal the same incident. A signed-in owner and machine connector must never compete. Revalidate immediately before release and before submission. Cancel stale completions on a session or network change. A committed request cannot be unsent.
- **Attempt limits.** One automatic submission per authorization incident. Propose no more than two per rolling hour, further reduced by operator constraints. Count reservations, including uncertain sends, across boots. A new incident requires a distinct genuine expiry following confirmed service, or deliberate owner reconciliation. A poll, disconnect, clock change, browser close or process restart is insufficient. No timer overrides a stop.
- **Response.** On acceptance, discard transient transaction state and verify non-mutating session status plus fresh internet access over this Wi-Fi path. If the provider accepted and internet stayed down, distinguish site access from upstream failure. Avoid another login. Return to ranked recovery only after policy reconciliation. Neither a portal failure nor an expired session is a hardware failure vote.
- **Crash boundary.** A reservation persisted before the power loss might or might not have reached the site. On restart, reconcile through status without sending another credential. If status confirms access, verify it. Otherwise keep an unresolved hold for the owner. Do not let rollback or a different UI session erase this fact.

### When to do less

| Event | Owner-facing result | Automatic action |
| --- | --- | --- |
| Known signed-out state and unused valid authorization | **Signing in to hostel Wi-Fi** | One approved operation. No user desktop required for the machine grant. |
| Explicit logout, phone handoff or another device owns the session | **Hostel sign-in paused** | Durable stop, even across restart. Never evict the other session. |
| Password refusal, rate limit, ambiguous reply or failed trust | **Review hostel authorization** | Preserve the stop. No retries on a timer. |
| MFA, CAPTCHA, payment, new terms or a changed flow | **A person needs to continue** | No hidden acceptance or automatic bypass. Offer the approved sign-in route when the owner returns. |
| Verified Wi-Fi internet but job still unavailable | **Internet restored · job unverified** | Do not submit again or reset the adapter. |
| Owner away with the connector blocked | **Hostel access needs you** | Only a separately approved, calibrated, non-conflicting backup can be used. No alternate credentials, portal retries or automatic new site. |

## Stop, rotate and remove

**Use another device** suspends this enrollment until explicit resumption. **Replace authorization** retires the previous generation and repeats verification without clearing an unresolved prior transaction by accident. **Forget this PC** first latches local revocation, invalidates pending work and destroys the service-held authorization. Delete owner-context copies in the proper context. Report deletion failures. If remote revocation is unavailable while offline, separate **Removed here** from **Operator revocation pending**. Direct a lost-device owner to the supported operator controls. A remote grant and the PC's copy have different lifetimes.

Keep only bounded, redacted outcome events. Never store a password in the plan, configuration, installer answer files, command lines, browser scripting, support bundle or outside heartbeat. Explain that a compromised machine can misuse a machine-held grant. Do not promise to protect against a compromised OS or administrator.

**Release evidence.** Complete [L15–L18](device-lab.md) on synthetic fixtures, then observe the enrolled owner's approved Vellore flow. Use private test data for refusal, rotation, stale certificate and crash cases. A browser popping up after a local or remote sign-in, an already active session, working Ethernet or an alert from the outside receiver cannot satisfy the unattended Vellore acceptance test.
