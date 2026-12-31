# Windows architecture and boundaries

[Queue behavior](recovery.md) · [Unattended operation](watchdog.md) · [Platform evidence](../research/windows-recovery.md) · [Language trial](../research/language.md) · [Risk cases](risks.json)

**Build the policy once.** In v0.1 a single per-user process owns one selected Wi-Fi adapter. A later machine installation transfers action ownership to one service. The tray then displays state and submits bounded, authenticated requests. It never competes with a second reconnect loop.

## Rust on Windows

The owner selected Rust for NetBruh and Windows as the current platform. Start with stable **Rust for x64 MSVC** (`x86_64-pc-windows-msvc`), native Win32 controls and a small integration layer over the [Microsoft bindings](https://github.com/microsoft/windows-rs). Use typed projections for COM where useful, raw bindings only at audited edges and no asynchronous runtime unless it solves a measured problem. Avoid a long-lived browser, shell subprocess polling and a custom kernel driver.

Keep Windows handles, pointer conversions, callbacks and release functions in the Windows adapter. Keep selection and timing code safe and testable without a live radio. Use the same Rust implementation for the tray and later unattended service. Investigate a missed budget by measuring wakeups, scans, TLS, UI and dependencies separately. Only the Windows build is in scope for now.

## Start with one process

~~~mermaid
flowchart LR
    W[Windows notifications] --> A[Bounded event inbox]
    U[Tray and settings] --> A
    T[One-shot deadlines] --> A
    A --> R[Policy owner]
    R --> S[Read-only status]
    S --> U
    R --> J[Journal and budgets]
    R --> G[Final guard check]
    G --> Q[WLAN adapter]
    G --> P[Path checker]
    Q --> A
    P --> A
~~~

| Boundary | Owns | Must never own |
| --- | --- | --- |
| Policy | Immutable snapshot, revision counters, classification, eligibility, next intent and reason | Handles, threads, a live clock, GUI or network calls |
| Event owner | One serialized reducer per selected adapter, deadline queue, exclusive in-flight action, cancellation and incident IDs | A fresh event treated as proof of who caused it |
| Windows adapter | WLAN handles and copied notifications, enumeration, exact profile joins, mapping, session and power changes | Wireless passwords, OS priority edits, show-all-network history |
| Path checker | Bounded approved endpoint operations, proof of attribution, current cost and family-specific results | Browser state, external login, arbitrary addresses or a claim that all apps work |
| Desktop | One UI thread, accessible controls, tray icon, validated settings operations and a view of current state | Direct driver calls, service impersonation or blocking joins on the message pump |
| Store | Typed, bounded configuration, enrollment, recovery ledger and redacted rotating history | Raw responses, location history, crash upload, account passwords or an executable command template |

The policy interface can be as small as `reduce(state, event, awake_time) → next_state, effects`. Provide a synthetic clock and adapters in tests. Events include the source, observed time, worker epoch, binding revision, association and route generations and slot when applicable. Effects carry required preconditions and a local action ID. Only a verified result changes a claim of actual connectivity. Keep operation identity separate from the OS-observed association.

### Bringing up a worker

1. Establish single ownership. In v0.1 enforce one active owner session and one local process for the selected adapter. A restarted tray must discover the current owner before acting. During machine enrollment drain the basic worker, persist the owner-mode transition and enable service ownership only after the old writer is quiescent. During rollback remain read-only until the owner is unambiguous. A stopped service alone never authorizes a second writer.
2. Load the last committed policy, known enrollment revisions, pause intent and spent actions. On unsupported versions, ambiguous ownership or integrity failure enter observation-only mode. A default reconstructed configuration must have an empty queue, no credentials and all powerful options off.
3. Subscribe to WLAN ACM, interface, address, route, cost, power and session changes before taking a snapshot. Enable optional sources only if supported and consented. Reconcile the subscription and snapshot races. Initialize the relevant COM apartment on its worker and release it on the same thread. If WLAN AutoConfig restarts, invalidate generations, discard stale results and reopen with bounded backoff.
4. Validate the selected interface, profile tuple, fresh network evidence, current user and cost. Begin with the startup grace. A service can be running while its network dependencies are absent. Send no synthetic success while the worker is stuck initializing.
5. Wait on events or the nearest one-shot deadline. Coalesce low-priority bursts. Reserve immediate processing for pause, revocation, radio off and session changes. If the bounded queue overflows, latch a dirty state, stop dispatch and rebuild from fresh OS facts. Do not lose a stop or allow an old snapshot to authorize a join.

### A failed machine trial must leave the owner a way back

Start with a read-only preflight under the proposed service identity. Report separate results for location, current association, discovery, cost, route and selected profile access. Keep the personal policy private and usable. Installing a service binary does not transfer control.

For a real trial, ask for a deliberate handoff. Drain the signed-in owner, persist a transition with all stops and spend, and grant the trial service exclusive control. If discovery fails but Windows already associated, qualify the current binding and cost independently. With enough evidence the service can verify that path. It cannot choose a backup from an unknown list. Without current identity it cannot issue a ranked join or submit portal details. An authorized machine check-in on proven egress is a separate capability.

On failed qualification offer **Return to signed-in recovery**. Revoke and drain machine actions, resolve any restoration, retire boot authorization where requested, preserve budgets and unresolved sent actions, and commit exclusive desktop ownership. Ask the owner to review their original private list and resume. A stopped service alone never authorizes takeover. If the old writer cannot be accounted for, keep both read-only and explain what remains. Exercise the [handoff and expiry cases](device-lab.md).

### At the Windows boundary

Use the [notification and callback contracts](../research/windows-recovery.md). Validate size and discriminant before reading a payload. Copy approved fields while the callback data is valid. Treat SSIDs as length-delimited bytes and profile names as case-sensitive Windows strings. Render an escaped, directionally isolated label and distinguish collisions. Never interpret a label as markup or a command. Free caller-owned buffers with the matching Windows function. Keep cancellation objects and callback contexts valid until the documented final notification or subscription drain. No panic or exception may cross the ABI.

For an attempt, use profile mode with the exact enrolled SSID. A request returning success means it was accepted. Correlate fresh OS state with the request's immutable constraints. A timeout, owner edit or late completion goes through reconciliation. No unconditional disconnect to “undo” another process. For shutdown, stop creating effects, transfer any supervised restoration safely, unregister outside callbacks, drain without holding callback locks, release resources and then exit. Repeat lock, wake and shutdown during every callback stage in the lab.

### Choosing the HTTP implementation

Use [the attribution study](../research/connectivity.md) as the experiment plan. Keep the controls, heartbeat and portal in separate clients and sessions. A successful system-default WinHTTP request can be device evidence. Without evidence of the actual selected Wi-Fi path, a timeout is unusable for switching.

For direct eligible networks, compare an interface-bound Winsock transport using an established HTTP/TLS implementation with Schannel against a Windows-native alternative. Verify both address families, exact source and peer, no hidden fallback, current route, DNS policy and the overall deadline. Do not hand-roll TLS or a general HTTP parser. Reject authentication and certificate prompts on health checks. A forced proxy, VPN, ambiguous egress or inability to prove scope narrows the feature to observation or link recovery. Keep the owner's settings intact. Avoid relying on a DNS bind to constrain a later HTTP socket.

A release needs a published endpoint operator, approved wire contract, certificate rotation, quota controls, metadata disclosure, failure reporting and retirement procedure. [Hosting estimates](../research/probe-hosting.md) explain the service burden. Rate-limit bad input before execution, monitor aggregate outcome rates and deploy the two destinations independently. Keep configuration versioned and packaged. On either endpoint retiring, disable its authority before transferring or relinquishing the domain. Disable verified switching on loss of redundancy until the owner has an approved calibrated replacement.

## Later owner sign-in

The [general builder](portal-builder.md) has its own **owner-session** coordinator, protected local records and an on-demand signed browser helper. Basic recovery never needs the pack. The desktop presents trusted controls and obtains the one-shot lease. One transaction at a time may affect a given authorization. The ordinary recovery loop receives only a state and permission to continue or hold. It cannot enumerate portal contents, relay arbitrary browser commands or ask for field values.

A helper handles one authorized transaction in the same unlocked user session. Constrain it to an already verified binding, approved destinations, field purposes and outcome rules. Send the minimum required data over a private transient channel to that exact instance. No personal browser profile or retained browser transport. Close on terminal result, pause, lock, binding change or deadline. Keep the reservation across failure. Reconcile before another attempt. Measure startup and teardown with the [whole process tree](../research/browser-runtime.md). The first release carries none of these components.

Where machine mode is installed, a single arbitration record prevents overlap between the owner's flow and the Vellore connector. Use opaque references and lifecycle events only. On lock or a user switch, stop the owner helper, drain pending effects and preserve unresolved sends. Do not transfer the desktop grant to a different principal. An independently enrolled machine identity can proceed only after resolving the prior outcome and verifying fresh need.

## Later machine components

| Component | Minimum proposed identity and lifetime | Allowed operations |
| --- | --- | --- |
| Policy service | Automatic, own-process low-privilege service. Evaluate LocalService with service SID and minimal required privileges. | Evaluate machine policy, approved joins, attributed checks, outside check-ins and narrow requests. No owner vault, browser or interactive UI. |
| Device helper | On-demand isolated helper with the minimum demonstrated rights. A restricted administrative context only where proved necessary. | Supervise one enrolled radio pair or exact device restart. Recompute identity, spend and guards itself. No arbitrary targets, scripts, configuration writes, portal secrets or networking. |
| Vellore connector | Dedicated service identity with its own sealed enrollment. Start only for a required transaction or maintenance. | One [authorized Vellore flow](vellore.md), status, rotation, revocation and forgetting. No access to Windows logon or privileged device repair. |
| Signed-in UI | Current enrolled owner with normal privileges. | Show redacted status and request authorized policy changes. No other user's private list or secrets. |

Machine enrollment is an elevated, explicit step. On a shared PC establish one enrolled machine owner and require separate local authorization to replace or broaden machine policy. Another signed-in user gets a safe stop, never the prior user's details. Hold sensitive activity on an unexplained session change. A lock of the same owner and boot with no user are valid only under the machine policy. A local administrator or compromised OS remains outside the promised protection. Limit the exposure that compromise of any one ordinary component creates.

### Local messages and authorization

- Prefer separate local channels for owner status, settings, connector enrollment and fixed repair requests. Use explicit ACLs, service/logon identities, no remote clients, a protected first server instance, authenticated server identity and verified client tokens. Do not rely on a provided user name, PID, device string, process name or a pipe name for trust. [Windows service and installer evidence](../research/distribution.md) describes the traps.
- Version messages. Bound size, schema, queue and request lifetime. Use a fresh session identifier, policy revision, enrollment generation, action ID and one-use expiry. Reject stale, repeated, unexpected-type, malformed, mixed-version and unauthorized commands. No generic shell, filesystem access, arbitrary URL or pass-through device control. Never return stored credentials through IPC.
- A stop or revocation can reduce authority immediately. A destructive action, new service owner, broader network or cost exception requires trusted enrollment. The helper must check its own protected mapping, consent, current evidence and spend before acting. The desktop cannot submit an arbitrary reason and cause a reset. Long operations must not depend on an open UI.
- Keep one actor for each submitted transaction. Persist the reservation first, distinguish requested, accepted, independently observed, unresolved and closed. A crash after reservation can lose a permitted opportunity. It must never grant a second automatic credential attempt or create two concurrent repairs.

## Storage and failure behavior

| Logical record | Where it belongs | Lifetime and recovery |
| --- | --- | --- |
| Owner configuration and bindings | Per-user private application data with narrow file permissions. Encrypt sensitive bindings at rest using OS user protection. | Schema version, revision, ordered opaque IDs, consent and display preferences. Validate atomically before replace. Never export as a diagnostic. |
| Personal portal records after v0.1 | [Owner-scoped encrypted files and separate safety journal](../research/local-vault.md). | Show the location, allow owner deletion offline and stop on revision mismatch. No access for a machine service. |
| Machine grants and device mapping | Protected machine data writable only by the authorized enrollment and owning service identities as needed. | Explicitly separate boot permission, device, profile, cost, portal and outside grants. Owner revocation invalidates pending work. |
| Spent actions, unresolved sends and revocations | Bounded protected transactional journal, independent of optional display history. | Persist before dispatch. Preserve across reboot and rollback. Treat corrupt or untrusted records conservatively. Do not silently restore an old enrollment from backup. |
| Credential material or ping address | Separate OS-protected store per purpose and service identity. | Remove on withdrawal or teardown. Check residual state. Stale server authorization and local deletion are reported separately. |
| Recent history | Protected owner state. No network names or addresses, account IDs, URLs, payloads, browser content or raw WLAN data in events. | Earlier of 256 coarse events or seven days. Clearing today preserves quotas. No background upload. |
| [Daily archive](../desktop.md#daily-history) | Local plain JSON with local date, minute, fixed event description and rank. Informational only. | Up to 100 logged dates per file, with no automatic expiry. Clearing today also updates this archive. |
| Window preferences | Local two-byte file with text and icon size and close behavior. | Independent of recovery permissions. The sidebar starts expanded each session. |

Measure a bounded file plus atomic replace for basic settings against a small transactional store for the later action ledger. Include partial writes, disk full, locked files, invalid encodings, schema downgrades, changed owner, process death, suspend and time changes. Fail closed on ambiguous authority. If writing the reservation fails, do not act. Use awake time within a boot, persist conservative transition evidence across boots and freeze renewals on clock ambiguity. A safety journal must not become an unbounded activity log.

## Delivery and support

Keep the [per-user signed installer](../research/distribution.md) small. Never make a service trust files in a user-writable directory. Verify signature, publisher, version compatibility and data migration before upgrade. Withdraw action ownership, let any supervised restoration finish, stage the replacement and verify service health. If migration fails, revert only to compatible signed binaries with the latest stop, revocation and budget state intact. Startup and external consent must not re-enable themselves.

Support starts with a redacted incident preview. Show missing evidence, next safe local steps and build compatibility. Never silently gather the Windows wireless report. If uninstalling, revoke local grants, stop new work, drain owned operations, remove account-scoped secrets in the right context, stop and delete machine components, remove startup entries and verify no stale job or active repair remains. Report unfinished cleanup and a still-running receiver. Do not alter Windows profiles, routers, firewall, proxy, certificate stores or firmware.
