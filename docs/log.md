# NetBruh work log

All entries use UTC. Each checkpoint names the work it adds. The next entry can cite its commit once Git assigns it. For the newest record, use `git log -1 -- docs`. [Machine-readable handoff](state.json)

## 30 December 2026

### 23:40–23:48 · Research intake

- Started with the MIT license on public `main` at `b5a2caf`. Recorded the [brief](research/brief.md) in `8816c4a`. Use NetBruh, matching the repository name, and treat the other spellings in the spoken brief as the same app.
- Reviewed public support conversations, product documentation and GitHub candidates. Collected nine time-coded YouTube caption tracks through the connected browser for analysis. A direct caption request was rate-limited. One exported track has poor language recognition.
- Initial findings worth preserving are a close Windows analogue with ordered fallback and portal hooks, competing campus clients, and two Windows constraints on location permission and sleep. Keep the raw transcripts and account context out of this public repository.
- Next, record field observations and compare the closest implementations. Finish researching the Windows API and implementation cost before selecting scope.

### 23:51 · Reports and caption review

- Added [field notes](research/field-notes.md) and [nine time-coded accounts](research/videos.json). Captions exposed a mix-up between routing metrics and wireless profile priority. A reconnect demo also illustrates the need to respect manual disconnects.
- A dorm founder’s Instagram reel about an internet watchdog is a primary inspiration to investigate. Treat its identity and behavior as unverified until matched.
- Checked the JSON count and the generated links in the first rows. Next, compare product claims with decision code and check the watchdog lead.

### 23:56 · Confirmed dorm watchdog reference

- The [Day 138 reel](https://www.instagram.com/p/Dg2E3GvTKAo/) was identified and confirmed as the minimum behavior for v0.x. [Source observations](research/reference.json) record the approximate playback positions.
- The three- and six-failure steps affect the local machine. Keep the remote heartbeat and the original 15-minute escalation question distinct.
- The field study reached GitHub in `de2b27a`. Next, verify the Windows equivalents, failure containment and the outside monitoring contract.

### 23:59 · Comparable products and implementation review

- Added [38 tools and native capabilities](research/products.md) with a [structured comparison](research/products.json). Inspected pinned selection code and tests for the closest cases.
- Queue order can be only a tiebreaker elsewhere. The proposed strict order needs a weaker-but-usable first choice test. A repeated third-miss action must never displace the sixth-miss restart.
- The watchdog baseline reached GitHub in `09b47e4`. Technical evidence and the idle experiment follow.

## 31 December 2026

### 00:08 · Feasibility checks across four research tracks

- The four contributors split Windows recovery, path verification, captive portals, and product and runtime research. Keep the [user-confirmed reference](research/watchdog.md) as the v0.x acceptance floor.
- Checked the [VIT policy, PDF pages 39–40 and 48](https://vit.ac.in/wp-content/uploads/2024/08/IT-Policy-Aug-2024-Ver5.0.pdf#page=40) against the actual document. Superseded for this project by the owner’s subsequent clarification. This document is historical. Do not apply it as a pilot restriction.
- Five [offline workers](research/lab/sources.md) passed the warm-up and eleven rounds of 4,096 decisions per worker. Keep idle cost, network traffic and repair effectiveness separate. A longer check and platform research are in progress.

### 00:10 · Five measured Windows workers

- [Method and results](research/language.md) include all 11 short trials and an independent 135-second run. All 245,760 measured replies matched. Long idle cycle counters moved even where CPU time did not.
- Median private memory after the shared loads and work was about 1.50 MiB for C and C++ and 1.53 MiB for Rust. The experiment leaves real WLAN, service, tray, TLS and battery costs unmeasured.
- Corrected the RFC 8908 link label in the field notes. Next, integrate the feasibility findings and review installation and outside recovery.

### 00:12 · Vellore hostel pilot and pre-sign-in recovery

- The owner confirmed special VIT permission, identified the older public rules as out of date and selected **Vellore hostel Wi-Fi**. The pilot must reauthenticate using the enrolled owner’s own authorization after reboot, before Windows sign-in. This is a project requirement, without a claim of general campus policy or endorsement.
- The [Windows review](research/windows-recovery.md) covers 19 capabilities. The service must prove privacy access, an unambiguous device binding and unattended association. The signed-in tray alone cannot deliver this.
- The runtime series and product work reached GitHub in `2a9411b`. Next, revise the portal evidence and research pre-sign-in credentials, safe sign-out and secret deletion.

### 00:14 · Reconnect-only v0.1 and the rest of v0.x

- The owner defined **v0.1** as prioritized Wi-Fi reconnection with no portal login. Preserve the broader requirements across v0.x. Explore ambitious post-beta options separately.
- Added [path evidence](research/connectivity.md), [portal findings](research/portals.md), [remote readiness](research/remote-readiness.md) and [ten tool-specific experiences](research/feedback.md). The companion JSON includes candidate cases. No live networks were changed.
- A working path and an outside alert are independent. A responsive check-in endpoint can ignore a request. Verify actual receipt, a missing-ping alert and subsequent recovery remotely.
- The service-specific pilot design and longer-range network options follow. The VIT project permission supersedes the earlier general reading of the old PDF.

### 00:19 · Reboot authentication, installer and timing analysis

- [Vellore research](research/vellore.md) distinguishes the Windows service identity and the portal identity. The [16 pilot cases](research/vellore.json) include an uncertain submission across restart. A VIT-specific alternative’s two reviewed installers use a startup entry that runs at sign-in.
- [Distribution](research/distribution.md) separates the per-user EXE from an optional machine component. [Timing](research/timing.md) quantifies delay, shared-failure assumptions and the limited evidence in a clean demonstration.
- The release boundary, portal, remote, connectivity and feedback checkpoint reached GitHub in `e86c3d6`. Finish the hosting and long-range research before selecting the design.

### 00:21 · Research synthesis and source index

- Finished [the evidence guide](research/README.md), [two-origin hosting model](research/probe-hosting.md) and [six future network experiments](research/future-networks.md). The [register](research/sources.json) indexes 441 URL keys across 68 hosts. These are references, not independent market observations.
- The four parallel tracks covered field work and runtimes, Windows and remote recovery, captive access and hosting, and path verification and future networks. Normalized the interactive and pre-sign-in distinction across documents.
- Research first pass is complete. Proceed to product choices and stress-test the proposed policy. The remaining OS, driver and Vellore evidence needs controlled future trials.

### 00:25 · Product direction and first policy draft

- Set the [product promise](product/concept.md) and [twelve decisions](product/decisions.json). v0.1 is an ordered recovery utility. Propose an offline rehearsal to help someone understand cost, missing choices and possible interruption before leaving.
- Published the research checkpoint at `e384051`. A separate HTTP verification of a subset of public documentation returned 200 on 316 distinct URLs. That check excluded social media, sign-in pages and raw account contexts.
- Draft [policy defaults](plan/policy.json) separate path evidence from hardware actions. Exact timings beyond the observed reference remain trial proposals. The device study, field study and later portfolio are proceeding in parallel.

### 00:27 · Turn the queue and dorm examples into tests

- The first [recovery contract](plan/recovery.md) specifies counting, identity, failover, competing Windows actions, edits, budgets and cancellation. The later [watchdog contract](plan/watchdog.md) separates a fresh local failure from missing evidence. A dedicated PC needs additional authorization and corroboration before a disruptive action.
- Added the [field study and blank records](product/discovery.md) and [19 physical lab campaigns](plan/device-lab.md). The qualification program separates an actual device recovery from a simulated transition. No human study or physical trials ran.
- Next, finish interaction design, architecture, the Vellore enrollment flow and release sequencing. Replay the rules offline before describing the plan as verified.

### 00:31 · Challenge the proposed behavior before implementation

- Independent review found a timing collision. Ordinary pass backoff could starve a driver watchdog of fresh votes. The revised [watchdog](plan/watchdog.md) aligns approved retries with scheduled slots and tests a post-radio nonvoting join. No synthetic miss is allowed.
- Added calibration lifetime, dual-family attempt timing, real receiver commissioning, a stable link-only outcome and a shared-outage negative control. Windows no-internet status alone cannot corroborate an adapter failure.
- [User experience](product/experience.md) and its [fictional inventory](product/states.json) give the behavior concrete copy. The [beyond-beta study](product/futures.md) contains 16 candidate experiments and three rejected directions.
- The recovery and lab specifications reached GitHub at `491997e`. Architecture, release planning and offline validation follow.

### 00:34 · Separate the machine service from personal sign-in

- [Architecture](plan/architecture.md) defines one action owner, explicit transfer of responsibility, callback lifetimes, privilege boundaries and operations. The [risk register](plan/risks.json) maps 18 failures to lab campaigns.
- The [Vellore flow](plan/vellore.md) defines distinct grants, the reboot case, one transaction per real expiry and withdrawal. A surviving session is a control, never proof of automatic reauthentication.
- At `c0cb610`, the experience, timing corrections and beyond-beta portfolio reached main. The next step is a sequenced build plan with measurable resource goals and an offline policy rehearsal.

### 00:38 · General portal builder added to the post-v0.1 scope

- The owner requested a polished configurable form workflow for authorized portals. Select a network, map 1–N fields, detect the intended completion control, submit once and inspect navigation or dynamic results. Start visible, then add optional headless Chromium.
- A one-way password hash cannot refill a third-party form. Study a local encrypted vault with explicit location, revocation and deletion. Same-user access and the active portal must be explained honestly.
- Keep the first release purely about Wi-Fi recovery. Revisit the earlier assumption that all sign-in requires a custom connector. The Vellore boot case remains distinct.

### 00:42 · Set the release boundaries and order the work

- Added a task and dependency map, conditional estimates, release tests and machine budgets. The service feasibility study can run independently of the first installer.
- Recorded the owner’s general field-by-field sign-in requirement in the brief. It extends the later sign-in plans. v0.1 remains limited to recovery inside the order.
- An independent pass identified stale scans, backup expiry, ambiguous drops, profile aliases and restart continuity as gaps to close in the v0.1 examples.

### 00:45 · Test browser cost and clarify how future sign-in works

- Compared form semantics, submitter overrides and deletion behavior. The decision log now includes the general field builder, proposed owner-scoped encrypted files and a disposable browser helper.
- An exact wrapped Group label timed out on the fictional form. After changing to a labeled selection control and a verified role, five recorded tests per installed Chromium channel passed. Median child private commit was 352.9 MiB in Chrome and 469.0 MiB in Edge, with a driver still present until the final teardown.
- All inputs were fictional. No login, portal, adapter or customer account was tested. The targeted research continues on competitor setup, profile replacement and DNS failure.

### 00:49 · Separate teaching a page from signing in at boot

- Specified a reusable visible sign-in builder, field types, button selection, page outcomes, safe retries, proposed owner-visible disclosure and deletion paths. A supervised success can qualify the exact form for automatic visible use, then optional background use.
- Added 20 interaction cases, 32 browser behavior cases and 13 vault cases to two new lab campaigns. Cross-checked references to all 164 planned evidence items in the 21-campaign matrix at this point.
- The proposal now has 27 work items. E1–E2 support the campus transaction, E3–E4 and H1–H2 support the general builder. v0.1 has no login component.

### 00:51 · Close recovery gaps found in review

- Added one shared discovery refresh before diagnosing an ambiguous disconnect. Recheck exact observable bindings after restart and disclose indistinguishable replacement. A working fallback remains in place.
- Backup readiness can expire. Test both controls on the enrollment visit, warn before the last standby expires, guide a retest and never silently relax checks. Permit one named and revalidated choice on a portal hint or internet uncertainty. Exclude aliases of the failed path.
- The resolver study keeps combined DNS-loss experiments observation-only. Five sign-in tools and five reports clarified review, rejection and deletion. The lab matrix links all 188 planned items across 12 collections. No live observations are claimed.
- Regenerated the research register. It groups 711 citation mentions into 560 URL keys on 82 hosts including subpages and project files.

### 00:55 · Exercise the priority and watchdog contracts offline

- The Python rehearsal embedded in docs/plan/replay.md used invented inputs only. Extracted the final block and verified the output exactly matched the stored JSON. The 1,206,227 comparisons include 139 named cases, 7 earlier counter examples, ordering grids, eight-slot sequences and boundary calculations.
- The example moves from a third-vote radio pair at 361 seconds to a sixth-vote device action at 721 seconds if restoration was confirmed. A missing confirmation stops the branch. Those timings come from a model, with no Windows operations.
- Checked public documentation and project links independently. 488 URL keys returned HTTP 200. An Apple news item returned HTTP 500 as noted in the research. Other social and institutional material was not automatically rechecked.

### 01:06 · Qualify a solo dorm PC without a compulsory second local machine

- A protected peer can corroborate the internet-only case. Added a separate off-by-default choice to accept bounded local actions after complete negative evidence on one dedicated PC. Never elect that mode when a peer disappears. Known shared outages still veto action.
- The single-PC branch may interrupt Wi-Fi unnecessarily during an indistinguishable ISP outage. Count the harm and never present such an action as a rescue. Fourteen new named cases bring the finite check count to 1,206,241 with zero mismatches, verified from the checked-in source text.
- Clarified that two distinct supervised visits are a proposed per-owner threshold. The first result never enables automation. Removing personal portal details does not revoke a separate pre-sign-in grant.

### 01:06 · Open the design as an offline rehearsal

- Built the standalone fictional walkthrough in docs/product with recovery, a 17-minute watchdog timeline and field mapping. No remote resource, account entry or system action is needed.
- Inspected desktop and mobile layouts and ran 2,673 browser checks each in Chrome and Edge. Checked all 24 queue orders, seven watchdog scenarios, explicit Enter targets, the stop after a spent attempt, one through 50 sample controls at the endpoints, and light and dark layouts at nine widths. The scripts are preserved as Markdown. No unexpected document requests or page errors were observed.

### 01:10 · Test synthetic local encryption and qualify Windows edge cases

- Six in-memory owner-scoped DPAPI round trips returned exact bytes, including 50 synthetic Unicode fields and a 65,536-byte boundary. The study supplies no other user context, real credentials, persistence or boot proof.
- Added explicit tests for a hidden preference versus a visible choice, scan expiry with no event, offline cost and coverage after a long power loss. A failed service trial must offer a controlled handback.
- Refreshed 724 citation mentions into 564 URL keys across 82 hosts. 492 selected public documentation and project links returned 200. The already noted Apple news item remained unavailable.

### 01:14 · Assemble the reading guide and independent checks

- The top-level docs guide gives the owner decisions and first lab protocol. The offline checker parsed 37 JSON files, checked 455 local links, recomputed costs and timing, and accounted for 193 pending checks across 21 planned campaigns.
- Reran the walkthrough directly from the embedded source. Both Chrome and Edge returned the same complete result. No login or personal account data was used.
- One final study will compare native completion behavior on inert invented pages against the proposed interaction rules.

### 01:18 · Verify form events and record the planning handoff

- Compared 20 fixed in-memory pages in each browser channel. The two mismatches from 40 checks were the same Playwright role prediction. A matched follow-up found that both empty plain and password inputs appeared as textboxes. Keep exact native type and owner-approved context in the field contract. Both runs reproduced from the Markdown blocks.
- The final guide now points to 566 URL keys on 82 hosts, including 494 public documentation and project links that returned HTTP 200. One indexed Apple guide was unavailable directly. Other materials include the confirmed Instagram reel, caption reviews and qualitative reports. No exhaustive coverage or independent-source count is implied.
- The owner-facing entry is docs/README.md. The live implementation, operator pilot, hardware, battery, installer and field trials belong to a future build. The walkthrough, physical trial plan, measurements, source index and reproducible checks have separate scopes. Use the latest main commit for the complete study.

### 01:34 · Rust selected for Windows

- Recorded the owner's choice in D08, the architecture and the release plan. The initial engineering target is stable Rust on x64 Windows MSVC with Win32.
- P2 now covers one Rust implementation and its Windows lifecycle tests. The earlier language benchmarks remain available for context.
- Documentation only. Implementation, live Wi-Fi testing and deployment remain future work.

### 02:37 · Build NetBruh 0.1.0-dev locally

- Added the [native Windows app](../README.md), a separate offline preview and a [desktop guide](desktop.md). Rust and Win32 handle the window, tray, per-user startup, protected settings, ranked recovery and optional owner-configured HTTPS checks. The preview is the default Cargo launch.
- Prepared [five transparent mascot proposals](../branding/README.md). Signal Fade is the provisional app icon and header image. The artwork and comparison page stay outside the executables. The browser blocked the local comparison page, so only its source was reviewed.
- Visually inspected the offline window on Windows with fictional networks. Refined clipping, button labels, the order editor, permission holds and the first-backup workflow. Saved a [native screenshot](https://github.com/Junaid2-7777/NetBruh/blob/b993989/docs/product/desktop-preview.jpeg).
- Compiled both local executables with the compact profile. The live binary is 514,560 bytes and the preview is 334,336 bytes. Those are file sizes only. The preview import table excludes Windows WLAN, DNS, socket and registry calls.
- The live build was never opened. No test suite, connection attempt, service installation, startup change, access-point change, endpoint deployment, push or release. Earlier research results do not qualify the new app.

### 12:12 · Integrate the two mascots and desktop navigation

- `b993989` records the native development app and five original studies. `ab73338` adds the two [selected designs](../branding/README.md), the collapsible sidebar, fullscreen, revised controls and a skippable native intro. `b58135a` defers the intro until a normal visible open after tray startup.
- The side view keeps the swept-back signal, red dot, lightning shades and laugh, with a small red J hanging from the ear. The front view carries the larger arcs in the Windows icon at eleven sizes. The two embedded resources total 77,771 bytes.
- Reviewed the [windowed dashboard](https://github.com/Junaid2-7777/NetBruh/blob/v0.1.1/docs/product/desktop-preview.jpeg), [compact sidebar in fullscreen](https://github.com/Junaid2-7777/NetBruh/blob/v0.1.1/docs/product/desktop-fullscreen.jpeg), [setup guide](https://github.com/Junaid2-7777/NetBruh/blob/v0.1.1/docs/product/desktop-setup.jpeg) and other pages in the isolated preview. Adjusted labels, portrait resampling, stripes, dialog spacing, keyboard focus and the handling of unsaved changes. The [intro loop](product/desktop-launch.gif) uses captured frames with a longer end pause. The app draws the sequence in 1.72 seconds.
- An existing copy can keep its files in use. The build script now checks the destination pair and accepts a separate output folder. Packaged both executables under `dist/desktop` without stopping the existing instance. The compact live EXE is 518,656 bytes and the preview is 347,136 bytes. The preview’s Windows imports omit WLAN, socket, DNS and registry operations.
- Prepared the development sources and guide for `main`. Build outputs stay local. No live build launch, wireless controls, startup changes, test suite, installer, release or deployment during this review.

### 12:25 · Mark the Windows desktop baseline as v0.1.1

- Tagged the desktop work merged in `ef90eb8` as `v0.1.1` with matching Cargo, Windows and UI version labels. The sidebar and About screen now use the package version.
- This checkpoint preserves the first desktop interface for comparison. Both programs remain unsigned local builds. No installer or public binary distribution.

### 13:12 · Polish navigation and reduce memory for v0.1.2

- The logo and Ctrl+B toggle the sidebar. Hovering over an icon reveals the section name. Replay lives in About. The foreground window paints labels, buttons and icons together so that switching pages no longer exposes separate white control backgrounds. The sidebar slides and each section lifts into place. Reduced motion and high contrast skip transitions.
- Rebalanced the Windows signal and face, exported 11 icon sizes and bundled 34 Lucide glyphs with their license. The in-app portrait keeps the swept signal and J earring. Common shell sizes load directly, and the in-app portrait uses a small palette with run lengths.
- Removed the long-lived full-window bitmap. Decoded artwork lasts only through a paint or an animation. The hidden window drops controls and fonts, and the worker and views share immutable lists and saved revisions.
- Built both Windows executables from the compact profile. The unsigned live EXE is 573,440 bytes. The isolated preview is 403,456 bytes. Confirmed the version fields, icon frames and embedded resources. Reviewed the preview at ordinary and extended animation timings, then captured the packaged interface in the [Windows guide](desktop.md).
- Across two runs per version, the [offline preview's private working set](desktop.md#preview-memory) averaged 2.96 MiB after navigation and 2.99 MiB after leaving fullscreen and minimizing. The same observations for v0.1.1 were 3.60 and 4.11 MiB. The measurements preceded a correction to the fallback symbol for missing signal on systems that block private fonts.
- Formatting and Clippy were clean. No test suite, live launch, wireless changes, startup changes, installer, binary publication or deployment. The v0.1.1 and v0.1.2 tags mark source checkpoints.

### 15:24 · Recovery order and the desktop sidebar in v0.1.3

- `60079e6` follows the v0.1.2 merge at `fb83312`. [Recovery order](https://github.com/Junaid2-7777/NetBruh/blob/v0.1.3/docs/product/desktop-order.jpeg) lifts the selected row, slides its neighbors and scrolls at the edges. The draft changes on drop. Saving remains a separate action.
- Added [Other saved profiles](https://github.com/Junaid2-7777/NetBruh/blob/v0.1.3/docs/product/desktop-profiles.jpeg) with local filtering, smooth wheel and keyboard scrolling and a draggable scrollbar. The preview includes sixteen extra fictional profiles. An uppercase search for “CAMPUS” showed two entries. Clearing restored all sixteen, and dragging to the bottom reached Workshop.
- Moved the version below the wordmark. The sidebar shows process CPU and RAM with ten slashes per percentage point and a link to Junaid. Grouped related text into nine native labels on Overview while keeping all 24 buttons. The visible preview was receiving frequent accessibility requests during inspection. Its instantaneous readings do not establish an idle performance baseline.
- [Fullscreen](https://github.com/Junaid2-7777/NetBruh/blob/v0.1.3/docs/product/desktop-fullscreen.jpeg) used the 1707 × 920 work area on a 1707 × 960 desktop. About now lists shortcuts. The launch animation remains on first open.
- Recorded [Big NetBruh Head and Small NetBruh Head](../branding/README.md). The live tray requests the Small NetBruh Head at the Windows small-icon size on creation and after Explorer restarts. Both executables contained all eleven icon sizes, the portrait and 36 Lucide glyphs with their license. Windows extracted identical 16 px icons. The actual live tray and hidden-icons panel remain unverified.
- Built both executables with the offline compact profile. The live file is 609,280 bytes and the preview is 440,320 bytes. The development, desktop and versioned copies match. Formatting and Clippy were clean. Only the isolated preview was opened. No test suite, Wi-Fi operation, startup change, installer or binary publication.

### 17:09 · Windows optimization and sidebar identity in v0.1.4

- Started from `69a2b20`. The implementation through `e6d122d` limits painting to smaller regions, compacts text, profile matches and artwork, shares unchanged recovery data and defers optional check libraries. The [audit](optimization.md) records the decisions and six pairs of renderer measurements.
- The [Small NetBruh Head](product/desktop-collapsed.png) stays in the top left. Click it to reveal [NetBruh and the version](product/desktop-preview.png). Retired the double slash. The [ten-segment meters](product/desktop-meters.png) reach full scale at 2% CPU and 1% RAM.
- Used the offline preview and rendered the final controls offscreen with fictional networks and sample meter readings. The temporary bitmap for portrait indices uses 225 KiB. Median peak commit in the isolated renderer fell from 16,270 to 10,114 KiB. Live memory and battery use remain unmeasured.
- The Windows app is 587,776 bytes and the preview is 403,968 bytes. Checked both compact builds, static imports, file versions, resource contents, formatting and Clippy. No test suite, live launch, wireless operation, startup change, deployment or binary publication.

### 19:09 · Independent UI sizing and daily history in v0.1.5

- Started at `420de04`. The implementation through `c58ab76` keeps [UI size](product/desktop-settings.png) separate from window size, opens with the sidebar expanded and rearranges [Overview](product/desktop-fullscreen.png) for wide windows. Added a choice of close behavior and four [About](product/desktop-about.png) sections. Privacy policy and terms remain placeholders.
- Measured all three sizes on the same 1048 × 706 preview window. The 36 px title bar reaches the right edge, with a continuous top line. Restore returned to a manually resized 929 × 645 window. The [desktop review](desktop.md#desktop-review) records caption measurements and the 858 offscreen layouts.
- [Daily JSON logs](desktop.md#daily-history) use up to 100 local dates per file. Both folder controls opened the isolated preview folder. Fictional records covered rotation at 101 dates, a restart, repeated events, an unreadable archive and clearing only the confirmed date.
- Built the live EXE at 655,872 bytes and the preview at 496,128 bytes. Checked formatting, Clippy, imports, icon extraction and all three sets of local binaries. Only the preview was launched for v0.1.5. No test suite, Wi-Fi operation, startup change, installer or binary publication.
