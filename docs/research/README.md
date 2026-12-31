# NetBruh evidence guide

**Research window · 30–31 December 2026 UTC** · [Original questions and release boundaries](brief.md) · [Source register](sources.json)

A person leaves a laptop running and returns to a dead transfer. Sometimes the Wi-Fi association failed. Sometimes a working access point is connected to a dead upstream. Sometimes the network wants a login, a VPN is moving or one download server is unavailable. Most existing tools address some part of this. The opportunity is to make *what happens next* predictable and verify the outcome from the right place.

## Read by decision

| Question | Start here | Evidence to inspect |
| --- | --- | --- |
| What does the inspiration actually do? | [Day 138](watchdog.md) | [Time-coded observations](reference.json) and what the headline cannot establish |
| Who has this problem? | [Field reports and guides](field-notes.md) · [Tool feedback](feedback.md) | [Nine YouTube caption tracks](videos.json) · [Ten user experiences](feedback.json) including contrary evidence |
| What can people already use? | [Alternatives and four pinned code reviews](products.md) | [38 product and platform entries](products.json) |
| Which Windows operations are real? | [Profiles, events and repair](windows-recovery.md) · [Release engineering](distribution.md) | [Capability matrix](windows-recovery.json) · [Installer tests](distribution.json) |
| What survives a restart or failed resolver? | [Observable profile continuity](profile-continuity.md) · [DNS failure and its limits](offline-dns.md) | [Eight identity cases](profile-continuity.json) · [Ten DNS experiments](offline-dns.json) |
| When should a backup be tried? | [Attributing a check to Wi-Fi](connectivity.md) · [Timing sensitivity](timing.md) | [Cases and timelines](connectivity.json) · [Delay and correlation model](timing.json) |
| Who runs the checks? | [Hosting, capacity and metadata](probe-hosting.md) | [Price assumptions and demand scenarios](probe-hosting.json) |
| How does real sign-in differ from Wi-Fi association? | [Captive access](portals.md) · [Vellore hostel boot access](vellore.md) | [Portal matrix](portals.json) · [Vellore qualification](vellore.json) |
| Which setup choices have worked or confused owners? | [Five sign-in tools and firsthand reports](portal-ux.md) | [Six proposed comparisons](portal-ux.json) |
| How can an owner teach NetBruh a sign-in page? | [Field and action behavior](form-behavior.md) · [Choosing a browser](browser-runtime.md) | [32 proposed cases](form-behavior.json) · [40 local event traces](lab/forms.md) · [Ten measured launches](lab/browser-results.json) · [Experiment source](lab/browser.md) |
| How can an owner remember and delete the values? | [Local storage and its limits](local-vault.md) | [Six synthetic round trips](lab/owner.md) · [Recorded sizes](lab/owner-results.json) · [13 proposed lifecycle checks](local-vault.json) |
| How does a remote owner know the job survived? | [Power, boot and remote access](remote-readiness.md) | [Trial worksheet](remote-readiness.json) |
| Is C materially lighter? | [Five-worker experiment](language.md) | [Measurements](lab/results.json) · [Reproduction sources](lab/sources.md) |
| What might eventually go beyond reconnecting? | [Roaming, multiple links and continuity](future-networks.md) | [Longer-range experiments](future-networks.json) |

## How evidence was collected

1. **Search by symptom and job.** Examples included Windows automatic reconnect after sleep, unattended headless machines, internet lost while still connected, priority list versus adapter metric, manual disconnect, lobby sign-in, stale campus sessions and phone handoff. Look for both requests for more intervention and requests to leave a working LAN alone.
2. **Search by implementation.** Compare product directories, extension stores, commercial utilities, hardware controllers, independent projects and Windows defaults. English and Chinese searches surfaced different implementations. Read the selection, cooldown or event code and tests for especially close cases. Preserve links to reviewed commits where available. A moving README describes a project's claims, not necessarily an installer a user has downloaded.
3. **Check primary experience.** Inspect public Reddit, X, Hacker News, specialist forums, product support threads and GitHub issues. Review YouTube caption tracks through the connected browser, including a Japanese demonstration. Use only time positions and original notes. One poor automatic transcript is explicitly low confidence. Review the public Instagram diagrams and captions separately. The project owner confirmed the exact post. No creator was contacted.
4. **Test claims against stronger sources.** Use Microsoft API and lifecycle references, standards, vendor operating guidance, research papers and current plan pages. Distinguish an available Windows API from a successful call under the intended service account. A standard does not demonstrate a particular campus deployment. The owner's special VIT permission and named pilot supersede an inference from an older public policy. No general endorsement is claimed.
5. **Quantify only what was observed or calculated.** Local experiments used isolated workers and synthetic inputs. Timing and hosting examples carry their assumptions. Test templates show expected behavior and remaining work. The team did not install a competitor, query nearby networks, sign into a portal, deploy a probe endpoint, interrupt connectivity or change startup, driver or router settings.

## Interpreting the register

[Sources in JSON](sources.json) index links cited in the research chapters. A record retains its labels, chapter names and any fragments, so a reader can return to the supporting passage. Counts refer to URL keys. They include subpages of the same manual, related project files, different publishers describing one event and alternate URLs for similar material. They are not counts of independent studies, people, installed tools or field trials.

The study is a deliberately broad, purposive sample. Search ranking, language, platform access, time and the tendency to post when something breaks affect it. Some sites present different content when signed in or block automated retrieval. Prices, availability and current branch links can change. The record does not claim a census of the web, market size, current campus topology, comparative reliability or a tested product. Do not copy signed-in page contents, private links, full transcripts, credentials or raw WLAN traces into this public repository.

## Findings that survived counterexamples

| Initial intuition | Counterexample | Consequence |
| --- | --- | --- |
| A saved network should work | A profile may be provisioned, expired, user-only or one of several profiles for the same name. | Count visible choices separately. Require prior-use evidence, an exact binding and a new result. |
| The strongest Wi-Fi should win | A user ranks a slower, unlimited connection above a paid hotspot. | Filter for eligibility and honor the first usable entry. |
| A failed request means the adapter needs a reset | A proxy filters that host, the laptop has local-only work, or both test sites share the same resolver. | Separate path failure, local device fault, cost and deliberate holds. |
| A green outside status means remote access works | A check-in can take Ethernet while the Wi-Fi is broken. Login itself can start the workload being checked. | Validate the path, receiver and work independently before first login. |
| A login page is just a URL and two fields | A valid but unrelated site can be advertised. A reboot may have no user desktop. | Teach a verified page visibly for an unlocked owner. Enroll the named boot pilot separately. |
| A tiny executable guarantees low overhead | All five worker types could sleep quietly. The network schedule varied by 24× between five seconds and two minutes. | Budget memory, CPU, wakeups, bytes and user-visible interruption separately. |
