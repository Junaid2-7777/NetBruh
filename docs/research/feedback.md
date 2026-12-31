# Ten reports from Wi-Fi and watchdog users

[Feedback records](feedback.json) · [Product comparison](products.md) · [Other field reports](field-notes.md) · Reviewed 31 December 2026 UTC

One Wifinian user could get a headless PC online **after signing in**. They needed the PC to recover on its own after a power failure, even with a wired cable attached. Another user valued the manual reconnect button and wanted that one step automated. A sign-in startup test could pass while both needs remain unmet.

These are public reports selected for a specific sequence of events, a useful follow-up or a counterexample. A dated post establishes what someone reported. A closed ticket alone establishes no fix. Dates refer to posts and replies, not necessarily to the incident itself. The last column proposes controlled lab questions. No devices were changed and no cases were reproduced here.

## Windows and the unattended PC

| Public report | Experience | Follow-up and limits | Question for a controlled test |
| --- | --- | --- | --- |
| F01 · [Wifinian · issue 39](https://github.com/emoacht/Wifinian/issues/39) · 2025-04-07 | With LAN attached, Wi-Fi returned after login. The owner wanted a headless PC to reconnect before login after a power cut. | On 9 April the maintainer explained that the app controls the OS auto-connect setting. The issue closed on 17 May 2025. The discussion left the pre-login problem unresolved. | During a cold boot with Ethernet attached but no upstream access, does the approved Wi-Fi path become usable before sign-in? |
| F02 · [Wifinian · issue 45](https://github.com/emoacht/Wifinian/issues/45) · 2026-03-27 | After months of intermittent disconnects, an owner valued the manual connection UI and requested automatic retries on the same network. | The request was still open without replies at review. No adapter trace explains the interruptions. | When an access point returns, how long until Windows alone, a manual click and an approved retry each restore usable access? |
| F03 · [Wifinian · issue 12](https://github.com/emoacht/Wifinian/issues/12) · 2021-03-30 | After overnight sleep, a user reported crashes or a disappearing tray icon. | The maintainer investigated an exception and recommended 2.8.1. The reporter confirmed success on 2 April 2021. A short trial on one PC cannot explain every silent exit. | After repeated overnight resumes, do the tray, monitor and remote heartbeat all recover without a click? |
| F04 · [NetSetMan · support thread](https://www.netsetman.com/support/viewtopic.php?pid=4358) · 2021-05-12 | After docking, the switch back to wired sometimes ran only when someone interacted with the tray. A June follow-up described testing on ten Windows 10 laptops. | Support could not reproduce the symptom. On 16 July the reporter said it persisted on 5.0.6. All machines came from one fleet with onboard and dock Ethernet in use. | With the window hidden, compare docking, a direct cable and one omitted adapter event. Does the next scheduled check reconcile all interfaces without a UI refresh? |

## Monitors and outage records

| Public report | Experience | Follow-up and limits | Question for a controlled test |
| --- | --- | --- | --- |
| F05 · [Net Uptime Monitor · community post](https://www.reddit.com/r/HomeNetworking/comments/1ruwrr0) · 2026-03-16 | During a reported interruption, incoming call audio continued but others could no longer hear the user. Router administration often still worked while ping failed. | The reporter described effects across wired and Wi-Fi devices. The thread was marked unsolved. Buffered audio and different protocols leave the direction and cause of failure uncertain. | With ping blocked, then with brief upstream loss, can the report distinguish a failed test from a lost Wi-Fi association? |
| F06 · [Net Uptime Monitor · community reply](https://www.reddit.com/r/HomeNetworking/comments/1w3p3y8/comment/p71suoc/) · 2026-08-31 | A commenter recalled sharing a two-week log with the ISP after repeated unsuccessful calls. They reported over 70 interruptions longer than two minutes. | The commenter said the provider found a street-side fault, repaired it and the interruptions stopped. No raw log or provider records accompany the recollection. | Can support reconstruct start, end, duration, affected path and collection gaps from a redacted export without a claim of proven ISP fault? |
| F07 · [Healthchecks · issue 363](https://github.com/healthchecks/healthchecks/issues/363) · 2020-04-29 | In a self-hosted deployment, test messages arrived but actual check failures never produced notifications. | The reporter confirmed delivery the same day after keeping the alert worker running. This was a deployment error on a self-hosted instance. It says nothing about the hosted service’s reliability. | On an isolated test receiver, can one successful integration test hide a failed alert worker? Does a deliberately missed check reach the owner? |

## Hardware watchdogs

| Public report | Experience | Follow-up and limits | Question for a controlled test |
| --- | --- | --- | --- |
| F08 · [Keep Connect · seller-hosted review](https://www.johnson-creative.com/shop/keep-connect/keep-connect-auto-router-rebooter/) · 2024-04-07 | An owner used two units at separate locations, one prone to high winds and frequent outages. | The owner reported successful reconnection when service returned. The seller hosted the review. There was no action log or comparison against waiting. | With simulated upstream loss and delayed restoration, how often does recovery need local action at all? |
| F09 · [UniFi Smart Power Plug · community reply](https://www.reddit.com/r/Ubiquiti/comments/11bkacr/comment/ja2v4wa/) · 2023-02-26 | An operator using LTE backup reported repeated failover, modem restart and return to the primary link, followed by another interruption about a minute later. | The operator disabled the automatic feature. The suspected monitoring endpoint was never established as the cause. Firmware and topology matter. | When a backup works and the primary briefly returns, can the system avoid interrupting the backup or starting a new repair loop? |
| F10 · [MikroTik 951-2n · community thread](https://forum.mikrotik.com/t/router-fails-to-ping-next-hop-watchdog-reboot/169255) · 2023-09-01 | Two older devices reportedly lost Ethernet output and restarted when their watchdog could no longer ping upstream. A third similar unit on the same switch kept working. | The owner reported recurrence after replacing power adapters. No confirmed cause or cure appeared through 20 September. The account concerns aging hardware at one installation. | With a recurring local fault and a healthy control device, do action limits survive apparent recovery and leave enough history to identify recurrence? |

## Checks against product documentation

- [Wifinian’s README](https://github.com/emoacht/Wifinian) distinguishes the Windows profile flag from Engage, which can act on signal and order for eligible profiles. The two requests concern boot coverage and retries. They do not imply that the product lacks automation.
- [Net Uptime Monitor](https://netuptimemonitor.com/details/) documents timestamps and duration. Its [support page](https://netuptimemonitor.com/num-says-my-connection-is-down/) also describes slow responses and blocked probes on usable connections. A log can help a technician correlate events while leaving cause unresolved.
- [Healthchecks scheduling](https://healthchecks.io/docs/configuring_checks/) allows for lateness. In [issue 1247](https://github.com/healthchecks/healthchecks/issues/1247), a December 2025 request for near-instant alerts on silence ended in January 2026 with no plan to lower the minimum grace time. Explicitly reporting a failure and missing a check-in are separate tests. Measure notification delivery to a real test recipient as a third result.
- The [Keep Connect description](https://www.johnson-creative.com/shop/keep-connect/keep-connect-auto-router-rebooter/) distinguishes local power control from recovery messages sent after connectivity returns. A receipt on recovery gives no notice while the connection is still down.

## What the sample can justify

The first comparison worth running is a cold boot with an unusable wired route, followed by a working fallback that must survive a brief return of the original network. Record when the PC can reach a chosen service **and** when the remote owner learns the outcome. Compare with unchanged Windows under the same conditions.

Searches covered Wifinian, NetSetMan, Net Uptime Monitor, Healthchecks, Uptime Kuma, Keep Connect, UniFi plugs and router watchdogs. GitHub and support threads overrepresent problems and technically engaged users. A seller-hosted review can overrepresent positive outcomes. Older reports motivate tests of current builds. They cannot rank products, forecast reliability or estimate demand.
