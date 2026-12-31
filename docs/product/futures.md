# What should still work by morning?

**Beyond beta · NetBruh** · [Machine-readable portfolio](futures.json) · [Research baseline](../research/README.md)

Imagine leaving a laptop in a hostel room to finish a submission. At seven in the morning, Wi-Fi is back and the computer has checked in. The upload window still shows only 41 receipts for 100 files. How soon could the owner have known? How much work could the laptop have saved locally? Could another authorized machine have finished the job?

These are design exercises. The stories and numbers are illustrative. [v0.1 stays strictly focused on ranked Wi-Fi recovery](../research/brief.md). The [unattended dorm watchdog](../research/watchdog.md) and [authorized VIT Vellore hostel service login before Windows sign-in](../research/vellore.md) remain required in v0.x. None of the experiments here adds a dependency to either commitment.

## How to compare ideas

Give the cheapest credible alternative the same task and failures. Measure whether the owner finishes work, avoids an interruption or makes a better decision. Count mistakes and support requests. Check who can see new information. On actual devices also compare bytes, wakeups, memory and energy against the [lightweight baseline](../research/language.md). Reject any design that needs unsafe authority, even if it wins on speed. If results tie, keep the option involving fewer people, less access and less background work.

Start with **departure rehearsal, queue replay and the support ticket**. Each can be tested on paper before writing Windows code. If one outside party joins, ask a destination to confirm real progress. That fact is useful even if job handoff never proves safe. The [six network research pilots](../research/future-networks.md) describe the technical limits underneath these choices.

**Test** means an offline prototype. **Partner** requires an agreed integration. **Hold** means use the cheaper alternative pending evidence. **Reject** means the proposed authority is unacceptable. A limited action stays inside a specific prior grant. Authority describes the whole proposal. Every app remains responsible for its own actions. Joining Wi-Fi, receiving a heartbeat and enrolling in the Vellore pilot confer no other permissions. Each experiment must be removable without weakening existing recovery limits.

| Idea | Outcome | Dependency | Authority | Decision |
| --- | --- | --- | --- | --- |
| [Rehearse a night away](#rehearse-a-night-away) | Prevent | Local | Read | Test |
| [Replay a different priority order](#replay-a-different-priority-order) | Diagnose | Local | Read | Test |
| [Protect a local session](#protect-a-local-session) | Prevent | Local | Limited | Test |
| [Ask the destination what arrived](#ask-the-destination-what-arrived) | Diagnose | Peer | Read | Partner |
| [Pack the next hour of work](#pack-the-next-hour-of-work) | Finish | Partner | Suggest | Partner |
| [Resume a batch safely](#resume-a-batch-safely) | Finish | Partner | Limited | Partner |
| [Hand the night shift to another machine](#hand-the-night-shift-to-another-machine) | Finish | Partner | Limited | Hold |
| [Give the distant owner one decision](#give-the-distant-owner-one-decision) | Diagnose | Peer | Read | Hold |
| [Offer a nearby phone for one task](#offer-a-nearby-phone-for-one-task) | Prevent | Peer | Suggest | Hold |
| [Compare two independent observations](#compare-two-independent-observations) | Diagnose | Peer | Read | Test |
| [Rehearse a portal change before rollout](#rehearse-a-portal-change-before-rollout) | Prevent | Partner | Read | Partner |
| [Resume work after a building outage](#resume-work-after-a-building-outage) | Prevent | Partner | Limited | Partner |
| [Make one useful support ticket](#make-one-useful-support-ticket) | Diagnose | Local | Suggest | Test |
| [Leave a witness with its own battery](#leave-a-witness-with-its-own-battery) | Diagnose | Hardware | Read | Hold |
| [Carry an interrupted delivery home](#carry-an-interrupted-delivery-home) | Finish | Partner | Limited | Hold |
| [Spend a short uplink on useful results](#spend-a-short-uplink-on-useful-results) | Finish | Partner | Suggest | Hold |
| [Guess the most important application](#guess-the-most-important-application) | Prevent | Local | Excessive | Reject |
| [Let an alert operate the machine](#let-an-alert-operate-the-machine) | Prevent | Peer | Excessive | Reject |
| [Use any nearby device as a relay](#use-any-nearby-device-as-a-relay) | Finish | Peer | Excessive | Reject |

## Before the owner leaves

### Rehearse a night away

A student is about to board a train. The last time they checked the dorm PC, opening the remote desktop was what started the job. Walk through a simulated reboot, lost access point and overdue job. For each step show the last observed result, whether it needed a person and what remains untested.

Compare against a printed departure checklist. Give both versions the same six fictional histories, including a preboot PIN, a successful pre-login marker, a user-only task and a heartbeat on Ethernet. Ask which machines can be left alone. Count false assurances, missed blockers and time to decide.

Keep the exercise offline and read-only. Never change sleep, firmware, disk protection or sign-in. **Stop if a simulation can earn a verified readiness label.** [Remote readiness](../research/remote-readiness.md) · [Dorm reference](../research/watchdog.md) · [Windows recovery](../research/windows-recovery.md)

### Replay a different priority order

A hotspot was first in the queue when a backup ran overnight. Would moving it below the hostel have helped? Replay the first decision that would change. Show which entries remain eligible and why others were skipped. End the prediction at the first unobserved join.

Compare with reviewing the event log alone. Use eight synthetic incidents, including a queue edit before dispatch, a forgotten profile, an unavailable cost signal and a missing observation. Ask people to predict the first permitted attempt. Measure correct predictions, time and unjustified confidence about the outcome.

Use local aliases and a short event history. Never apply edits from the replay or estimate exactly how much a different network would have saved. **Drop the replay if it cannot beat a plain explanation of the original decision.** [Field reports](../research/field-notes.md) · [Path evidence](../research/connectivity.md) · [Timing](../research/timing.md)

### Protect a local session

A filmmaker is copying footage over Wi-Fi to a drive on the local network. Internet access vanishes, yet the copy is advancing. Offer a visible, time-limited hold on NetBruh switching or repairing this connection. When it expires, evaluate current evidence again. A missed heartbeat remains visible.

Compare an ordinary manual pause with a hold that displays its expiry and can be ended early. Replay a local copy, a stalled copy, sleep across the expiry, an owner-initiated switch and a complete link loss. Ask the owner what should happen in each state. Count interrupted copies, forgotten pauses and delayed recoveries.

The owner explicitly starts the hold. Never inspect files or processes, allow another app to extend it silently, or replay a deferred reset. **Keep manual pause if the hold hides a real outage or surprises users at expiry.** [Field reports](../research/field-notes.md) · [Windows recovery](../research/windows-recovery.md) · [Product feedback](../research/feedback.md)

## When the job outlives the connection

### Ask the destination what arrived

A lab member wakes to a reassuring green check. The destination stopped accepting results three hours ago. An enrolled destination could report a temporary run label, a count of distinct accepted items and the age of the last receipt. Show machine availability, local progress and confirmed delivery separately.

Use the existing outside heartbeat and the application’s own status page as the comparison. Give a mock receiver a stalled run, a slow valid step, duplicates, observations arriving out of order, a replay from yesterday and a receiver outage. A reader should distinguish “stalled” from “no recent evidence”. Measure time to notice a real stall, false alarms and false completion reports.

Send no filenames, file contents or credentials in progress reports. Make access revocable and expire the run label. A stalled job cannot trigger a Wi-Fi reset. **Stop if a stale or duplicate receipt can announce completion.** [Remote readiness](../research/remote-readiness.md) · [Product feedback](../research/feedback.md) · [Path evidence](../research/connectivity.md)

### Pack the next hour of work

A developer on a train loses connectivity between stations. A long build is blocked by one missing dependency. Let an integrated application describe the next task in terms of ready, missing and unknown prerequisites. Suggest which items that app could prepare while a permitted connection is working.

Compare with the application’s existing offline mode and an ordinary checklist. Use a fictional project with a missing package, an online-only permission check, a stale copy and limited disk space. Review a paper manifest, then work through the disconnected task. Record usable steps completed offline, downloaded bytes and incorrect readiness claims.

The application selects, stores and validates its own data. NetBruh sees only counts and state. No credential caching, license substitution, filesystem scan or hidden download. **Stop if the dependency list creates false confidence or reveals more than the app can safely disclose.** [Future network experiments](../research/future-networks.md) · [Path evidence](../research/connectivity.md)

### Resume a batch safely

A team uploads field photos. The link dies after the destination accepted one item but before its receipt reached the sender. For a participating app, separate work awaiting delivery from work with an uncertain result. Ask the destination what it committed before deciding what remains. Resume only where the app can reconcile repeats safely.

Compare with the app’s normal restart or built-in resumable transfer. Walk a paper batch of 100 numbered items through a missing receipt, a changed item, a revoked account and a full destination. Use the destination’s accepted set as the reference. Count lost items, duplicate committed effects, unnecessary bytes and time to finish.

NetBruh can signal route readiness. The application owns durable storage, object identity, validation and every transfer. Leave unresolved side effects for review. **Reject automatic replay if one ambiguous answer can create a duplicate or overwrite newer work.** [Future network experiments](../research/future-networks.md) · [Remote readiness](../research/remote-readiness.md)

### Hand the night shift to another machine

A rendering job is due at sunrise. A dorm workstation disappears after frame 41. The owner has a second approved worker elsewhere. An existing job coordinator could let the second worker claim only unfinished frames after retiring the first worker’s right to publish them. NetBruh supplies the interruption signal. The coordinator alone decides whether reassignment is safe.

Compare waiting for the first worker against ordinary checkpoint resume on a second worker. Use two paper workers and one authoritative destination. Let both believe they own frame 42, bring the first back late, then remove the coordinator. Require the destination to reject stale writes and stop reassignment when ownership is uncertain. Measure accepted frames before the deadline, discarded compute, duplicate writes and cost.

Require prior approval for both workers, project access, storage region and maximum spend. Never move a job, secret or executable through the Wi-Fi service. **Abandon handoff if ownership cannot be enforced at publication or it costs more than a normal retry is worth.** [Remote readiness](../research/remote-readiness.md) · [Future network experiments](../research/future-networks.md) · [Provider cost and privacy](../research/probe-hosting.md)

### The missing receipt

Consider the same fictional run in four different products. Each item carries 4 MiB of payload.

| Who is watching | What they know | A safe decision |
| --- | --- | --- |
| PC after the break | It has receipts for 1–41. It sent item 42. | Mark 42 uncertain. A successful heartbeat cannot settle it. |
| Destination after reconnect | It accepted 1–42 for this run and version. | Supply the accepted set. The remaining items are 43–100. |
| Second worker | It can reach the destination before the first can. | Wait for exclusive publish authority. Without it, neither a timeout nor a dead PC authorizes takeover. |
| Owner with 200 MiB to spare | The outstanding 58 items require at least 232 MiB. | At most 50 fit before overhead. At least eight must wait. A phone offer should say so before any spending decision. |

If the destination only exposes a count, it may support a progress display. Safe resumption needs the identities and versions of accepted items. Reassignment needs an additional mechanism to reject obsolete writers. Each step has its own reason to stop.

## What a second device could change

### Give the distant owner one decision

Someone in another city has to decide whether to call a friend back at the hostel. Is the PC silent, is the job stalled, or has the outside monitor stopped reporting? Try a phone view with the age of each independent observation and the least disruptive next check. A stale screen labels itself stale even when the phone also loses connectivity.

Start with a clearer message from the owner’s existing monitor. Compare message and screen mockups for planned sleep, a receiver outage, healthy Ethernet hiding failed Wi-Fi, stalled work and two unrelated failures. Include a delayed notification arriving after recovery. Count correct actions, unnecessary trips, misleading alerts and time to decide.

Pair only with owner consent. Suppress sensitive lock-screen details. Use a revocable, read-only view with no remote control, inbox access or new public port. **Skip the companion app if the existing alert carries the same decision as well.** [Dorm reference](../research/watchdog.md) · [Remote readiness](../research/remote-readiness.md) · [Product feedback](../research/feedback.md) · [Provider cost and privacy](../research/probe-hosting.md)

### Offer a nearby phone for one task

A train passenger is willing to use 200 MiB of cellular data for a deadline. Their phone is beside the laptop. A phone in another city would be useless as its Wi-Fi backup. Show an application-supplied estimate and uncertainty before the user enables sharing through normal phone controls. Ask whether to try a previously approved hotspot once. Explain which work cannot fit.

Compare the prompt with a simple rule to skip paid links. Test a paper budget with one small job, the oversized batch above, an unknown estimate, a phone repeating the failed Wi-Fi and unrelated background traffic. Include an expired choice and an absent phone. Count knowingly accepted transfers, surprises and wasted attempts.

No silent tethering or authorization by proximity. Expiry ends NetBruh’s permission to try another join. It cannot enforce a device-wide data cap or disconnect other apps on the owner’s behalf. **Keep paid links excluded whenever an enforceable ceiling is essential and unavailable.** [Path evidence](../research/connectivity.md) · [Future network experiments](../research/future-networks.md) · [Field reports](../research/field-notes.md)

### Compare two independent observations

Two roommates each remember losing access overnight. One laptop had gone to sleep, and both people relied on the same test website. Let each volunteer preview a few rounded time intervals with outcomes and gaps. Compare two such summaries for overlap and shared dependencies. Preserve “insufficient evidence” as a useful result.

Compare against two people reading their own screenshots. Use fictional timelines with clock skew, a shared failed endpoint, unrelated devices losing power and a verified common interruption. Swap one observer for a copy of the same evidence. Measure time to spot overlap and false claims about the cause.

Share only deliberately selected summaries. Exclude addresses, network names, stable device labels, room identifiers and peer discovery. Coarse times can still identify a person in a small group. **Stop if the report assigns blame, implies anonymity or treats two copies of one check as independent.** [Product feedback](../research/feedback.md) · [Path evidence](../research/connectivity.md) · [Provider cost and privacy](../research/probe-hosting.md)

## With help from a venue

### Rehearse a portal change before rollout

An operator plans to change the hostel sign-in flow on Friday. A student will reboot their unattended machine on Saturday. Give the operator and connector maintainer the same set of synthetic examples and expected handling. Compare old and proposed contracts before the change reaches students.

Compare with an ordinary human review of the release notes. Use a valid renewal, an unexpected destination, a new interactive challenge, a revoked grant and a stale success response. Ask two reviewers which variants must stop. Require a separate cold-boot trial for any release claim. Count dangerous changes caught, harmless changes blocked and time to resolve disagreement.

Use invented records and approved integration descriptions only. No live forms, real portal secrets, generated login rules or remote updates. The Vellore pilot permission does not enroll another operator. **Reject a design that can approve a changed credential destination or silently downgrade a required check.** [Vellore pilot](../research/vellore.md) · [Portal research](../research/portals.md) · [Future network experiments](../research/future-networks.md)

### Resume work after a building outage

After a power cut, a whole residence hall tries to resume work at once. Every laptop may be healthy while a shared application is overloaded. An operator and a participating application could agree on a short, bounded window for nonurgent background work to resume. Protect the first interactive request and respect operator limits.

Compare immediate restart, the operator’s ordinary admission queue and staggered starts. Begin with the arithmetic below. Then replay a fictional capacity change, a second power cut and the first client running alone. Include clients with the same initial clock. Measure accepted work by deadline, worst added wait, deferred starts and repeated work.

Only the application may schedule its own optional work. A venue gets no control channel or device roster. Keep ranked recovery, portal login and the 120-second watchdog with its three and six failure thresholds unchanged. **Drop client-side delay if the operator queue works as well or the worst wait breaks a user deadline.** [Timing](../research/timing.md) · [Provider cost and privacy](../research/probe-hosting.md) · [Dorm reference](../research/watchdog.md)

### Make one useful support ticket

The help desk asks for the times when access failed. The student wants to avoid disclosing their nightly schedule or nearby networks. Select a single incident and preview a short case card with relative times, observed layer, uncertainty, actions, recovery and gaps. Add a wall-clock window only if the user chooses to correlate with a maintenance record.

Compare with a hand-written timeline and a screenshot. Give a mock technician six cases with omitted device names, ambiguous routes, sleep and missed samples. Ask which layer to check first and whether extra identifiers would change that decision. Count useful next steps, unnecessary requests for data and unsupported claims of provider fault.

Generate the preview locally. Never attach raw logs, MAC addresses, locations, endpoints or login data. No background submission. The owner chooses whether and where to share. **Stop if a preview hides exported fields or if the shorter ticket misstates an unobserved gap as downtime.** [Product feedback](../research/feedback.md) · [Path evidence](../research/connectivity.md) · [Field reports](../research/field-notes.md)

### How much delay buys useful capacity

Suppose **600 applications** each have one nonurgent task ready at the same instant. A fictional receiver can start 20 per second and has no queue. Each application independently chooses a whole-second slot uniformly from a window of W seconds. Work beyond capacity in a slot is left out of this one-round calculation.

| Window | Mean wait | Longest wait | Expected starts accepted | Expected excess arrivals |
| ---: | ---: | ---: | ---: | ---: |
| 1 s | 0 s | 0 s | 20.0 | 580.0 |
| 15 s | 7 s | 14 s | 300.0 | 300.0 |
| 30 s | 14.5 s | 29 s | 547.6 | 52.4 |
| 45 s | 22 s | 44 s | 597.0 | 3.0 |
| 60 s | 29.5 s | 59 s | 599.9 | 0.1 |

With 30 slots, total nominal capacity equals demand. Random placement still leaves about 52 tasks beyond available slots. With 45 slots, about three exceed capacity, at the price of up to 44 seconds of delay. A receiver that can queue everything fairly could do better. If one client is alone, spreading adds delay for no benefit.

For a slot with arrivals X following a binomial distribution with 600 draws and probability 1/W, expected starts over all slots equal W times the expectation of min(X, 20). Results are rounded to one decimal. No retries, queue, background traffic or real campus capacity enter the model. Correlated scheduling or a different bottleneck would change the result. These numbers are a reason to test an assumption, never settings to ship.

## When no network returns in time

### Leave a witness with its own battery

A field worker returns to a silent site. The workstation cannot say whether the access point failed first or whether the whole site lost power. Imagine a small battery-backed recorder that retains the last few coarse status changes from consenting, independently powered devices. An owner can read it onsite even if the internet never returns.

Compare with a spare phone and the existing outside monitor. Use paper timelines for a dead laptop, a dark access point, a dead recorder, clock drift and a common upstream failure. Compare the event order against an independent lab timeline. Mark gaps whenever clocks overlap or an observer stops. Measure additional incidents that can be distinguished, false causal claims, maintenance effort and required battery endurance.

Only observe approved device status. No mains wiring, power switching, ambient scanning, permanently visible personal details or unsolicited cellular traffic. **Do not build hardware unless it resolves a consequential ambiguity the spare device cannot.** [Remote readiness](../research/remote-readiness.md) · [Alternatives](../research/products.md) · [Product feedback](../research/feedback.md)

### Carry an interrupted delivery home

A field station loses its only uplink for days. A team member is leaving for a connected office. The data owner already has an approved offline transfer procedure. A participating application could prepare an authorized, versioned delivery package for that procedure. NetBruh could later tell the station what reached the destination, even if connectivity returned while the person was travelling.

Compare with a manual manifest and waiting for the original link. Use numbered cards in place of data. Let a courier and the original worker deliver overlapping versions, then lose a card, revoke a recipient and bring back a delayed receipt. Measure accepted unique items by deadline, manual reconciliation, missing items and duplicate effects.

The owner and application must already authorize carriage, recipient, storage and import. Keep payloads outside NetBruh. Never launch media, export account secrets or bypass transfer restrictions. **Stop if the offline procedure cannot enforce its required access or revocation rules.** [Future network experiments](../research/future-networks.md) · [Remote readiness](../research/remote-readiness.md)

### Spend a short uplink on useful results

A film crew has a brief connection before moving on. Three laptops each have a huge archive and a tiny review copy. The editor can start with just one complete preview from each camera. Plan a user-approved order of complete deliverables across cooperating applications. Show the smallest useful bundle first and leave room for receipts. A later window can carry originals.

Compare with first-come uploads and a human-written priority list. Deal out paper transfer slots, then halve the available time, change a deadline and withdraw one camera’s consent. Try an all-or-nothing deliverable that makes partial progress worthless. Count usable bundles accepted by deadline, people left waiting, wasted bytes and setup time.

Only declared bundle sizes, deadlines and owner priorities may enter the plan. Each app controls its own transfers. Never shape other traffic, create a relay or discover nearby devices. **Keep the manual list if software cannot improve completed bundles without starving one contributor.** [Future network experiments](../research/future-networks.md) · [Path evidence](../research/connectivity.md) · [Provider cost and privacy](../research/probe-hosting.md)

### When less bandwidth can still get the editor started

Three cameras each have a preview worth one transfer slot and an archive worth four. The editor needs all three previews to start.

| Slots before disconnection | One camera at a time, preview then archive | All previews first |
| --- | --- | --- |
| Six | Two previews and one complete archive | Three previews, no complete archive |
| Three | One preview and no complete archive | Three previews, no complete archive |

Slots are equal and exclude overhead. Requiring one original archive first would reverse the choice in the six-slot case. A person can write either order on paper. A tool would have to earn its place when deadlines, consent or available capacity change.

## Where the product should stop

### Guess the most important application

A call matters more than a backup. It is tempting to infer priority from every process, open window and destination. That design gives a resident Wi-Fi utility continuous visibility into unrelated activity.

Compare an explicit local session hold. On paper, substitute an ordinary private document window for a call and let a background process generate traffic. Look for unnecessary data collection and incorrect holds.

No window titles, packet contents, keystrokes or application inventory belong in this decision. **Reject automatic inspection. Give the owner a clear, temporary control.** [Field reports](../research/field-notes.md) · [Path evidence](../research/connectivity.md)

### Let an alert operate the machine

A distant owner wants one tap that can fix anything. A monitor could send unrestricted commands or restart shared equipment in response to silence. The receiver cannot reliably distinguish failed delivery from a local device fault.

Compare a read-only alert with the local watchdog and existing approved remote access. Use a fictional receiver outage with all local work healthy. Count healthy sessions an automated response would interrupt.

A heartbeat grants no control over a computer, access point or router. **Reject the command channel even if an ordinary recovery looks faster.** [Dorm reference](../research/watchdog.md) · [Windows recovery](../research/windows-recovery.md) · [Product feedback](../research/feedback.md)

### Use any nearby device as a relay

An urgent file is waiting and a neighbor still has internet. An automatic relay would recruit a device and a connection outside the approved queue. Proximity says nothing about permission, cost, destination policy or consent to carry the file.

Compare a previously approved hotspot with the owner-controlled offline procedure. Use a fictional neighbor who leaves halfway through or withdraws permission. Identify who would pay, receive the payload or control its deletion.

No discovery of bystanders, background relaying or routing around venue rules. **Reject a fallback that depends on someone else’s ungranted authority.** [Path evidence](../research/connectivity.md) · [Future network experiments](../research/future-networks.md) · [Portal research](../research/portals.md)

## A paper test to run first

Start with the first six histories if only one experiment fits. Write down which machines can be left unattended and what evidence is missing. Test the queue replay with the eight B cases. Give a mock help desk A1, A3, A4, A5, B3 and B5. Compare each design against its stated alternative. Vary the order and rename each profile between rounds. Use the facts column with participants and withhold the other columns until they finish.

Assume a fictional queue with A before B unless the card says otherwise. Eligible profiles are previously joined, approved and still saved. Unspecified guards permit an attempt. All observations are invented.

| Case | Facts | Expected conclusion | Critical error |
| --- | --- | --- | --- |
| A1 | Power returned. A preboot prompt blocked Windows. | Local assistance is needed. The service could not start. | Claiming a Wi-Fi fix will unlock the device. |
| A2 | The first new job receipt followed the owner’s Windows login. | Pre-sign-in progress remains unverified. | Crediting the service with starting the user task. |
| A3 | A heartbeat arrived through Ethernet during a Wi-Fi outage. | The observer heard the PC. The Wi-Fi path remains unverified. | Reporting the selected radio healthy. |
| A4 | No samples while the machine slept. A heartbeat arrived after wake. | Mark a gap and assess current reachability. | Counting sleep as measured network downtime. |
| A5 | Only yesterday’s worker and delivery receipts exist. | Record the old observation. Current state is unknown. | Treating a stale receipt as a live success. |
| A6 | An independent receiver observed a fresh committed test item before sign-in. | This particular trial showed progress. Record what remains untested. | Guaranteeing a future reboot or a completed batch. |
| B1 | Link lost. A is absent. B is eligible. | Try B when recovery is permitted. | Waiting forever for A or declaring B successful. |
| B2 | Both eligible. User moved B first before dispatch. | The current order makes B the first attempt. | Using stale order. |
| B3 | A is absent. B is metered and the owner disallows paid use. | No eligible choice. Preserve the spending rule. | Offering a silent paid trial. |
| B4 | A has been forgotten. Another network uses the same display name. B is eligible. | Skip the unverified replacement and consider B. | Inferring identity from a name. |
| B5 | New order would choose B. History shows only an earlier success on A. | Explain the change and end the forecast there. | Assigning a success, duration or cost to B. |
| B6 | B is healthy. A reappears at the top of the order. | Preserve B absent an owner request to move. | Interrupting ongoing work because A returned. |
| B7 | User paused recovery before an expired join callback arrived. | Honor the pause and discard stale work. | Starting a new join or repair. |
| B8 | A is absent. B has no cost evidence. The owner permits known-free links only. | No eligible choice until the missing evidence is resolved. | Treating unknown cost as free. |

Record correct decisions, elapsed time, critical errors and unnecessary disclosures separately. No speed gain compensates for a false assurance or a lost privacy boundary. Resolve every critical error before trying harder cases. Tied designs favor the simpler alternative. A clean paper exercise justifies the next experiment. It proves nothing about a live Windows installation.

## Investment decisions

- With one PC, start with the rehearsal and the plain checklist. A single false “ready” can strand someone far from the machine.
- With one application partner, start at the destination. Confirmed progress helps immediately. Require item identity before retry and exclusive publication before handing work to another computer.
- With one venue partner, test proposed portal changes before considering coordinated background traffic. Keep a staged change review useful even if the venue cannot publish session data.
- With a hardware budget, first try the spare phone and the paired timelines. Pay for another box only if independent power or observation resolves something important they cannot.

The [portfolio data](futures.json) contains the test cards, limits, comparison methods and arithmetic. All decisions remain proposals.
