# The dorm watchdog

[Day 138 by @aidendjohnston](https://www.instagram.com/p/Dg2E3GvTKAo/) · [Observations in JSON](reference.json) · Reviewed 30 December 2026 UTC

The owner confirmed this exact Instagram reel as the minimum capability reference for **NetBruh v0.x**. The [first release](brief.md) covers the queue portion only. The watchdog must be demonstrated later in the v0.x line. Someone in New York needs a computer in a Texas dorm to recover while nobody is there. Asking them to open Wi-Fi Settings on the stranded computer defeats the point.

I reviewed the visible diagrams, captions and illustrated log on repeat playback. Times are approximate. The reel shows a Linux watchdog alongside other machines and a Windows restart example. It does not supply Windows implementation details. This record separates observed behavior from engineering conclusions.

## What is visible

| Approximate point | Observation | What it establishes |
| --- | --- | --- |
| 0:06–0:20 | Remote machines, owners away, then Wi-Fi loss cuts the path back to a dorm computer. | Repair logic has to work locally without a command from the owner. |
| 0:20–0:26 | Two-minute checks. Three consecutive failures lead to cycling Wi-Fi on the machine. | The first escalation targets the local radio. |
| 0:29–0:32 | Six consecutive failures lead to a Wi-Fi driver restart. | The run of misses survives the first repair attempt. A successful API request alone cannot clear it. |
| 0:32–0:38 | A journal illustrates misses, an action and subsequent connectivity. | The recovery graphic says 25 seconds. The depicted action and success timestamps are 14 seconds apart. Neither figure measures the delay from the beginning of the outage. |
| 0:40–0:54 | Each machine reports every two minutes to **Healthchecks.io**, outside the dorm. The remote monitor can notice silence. | Connectivity checks, local repairs and outside alerts have separate jobs. Exact grace period and delivery channel are unconfirmed. |
| 0:54–1:20 | A power outage affects multiple machines. The sequence includes firmware power return, boot, access to the operating system and startup of other software. One PC restart shows remote access after 76 seconds. | Demonstrate recovery after Windows boots without a person at the console. Firmware behavior and external software are dependencies. One restart gives no population estimate. |

The headline advertises 99.99% uptime. There is no observation window, denominator or raw measurement series. Over 30 days that figure allows just **4 minutes 19.2 seconds** of downtime. A two-minute check with a three-miss threshold can take almost six minutes even to start its first disruptive repair. The headline cannot serve as an acceptance test.

## How to interpret three, six and fifteen

Assume checks start on a fixed 120-second schedule. If the last good check was at minute 0, sustained failure produces misses at 2, 4, 6, 8, 10 and 12. Depending on when the outage starts relative to the schedule, the third miss is about **4–6 minutes** after loss and the sixth **10–12 minutes**, plus check deadlines and scheduling delay. A notification can arrive immediately. Distinguish a quick saved-profile retry from a periodic failure vote.

The original fifteen-minute idea is a separate product question. Fifteen minutes after the **first confirmed failure** would be minute 17 in that example. Restarting a shared router would cut off other people and depends on access to equipment that the laptop may not own. [Microsoft describes that disruption](https://support.microsoft.com/en-us/windows/experience/connectivity-networking/fix-wi-fi-connection-issues-in-windows). The reel supplies no evidence for router administration.

## What Windows can do

| Layer | Evidence | Unresolved question for a test machine |
| --- | --- | --- |
| Rejoin a saved profile | [WlanConnect](https://learn.microsoft.com/en-us/windows/win32/api/wlanapi/nf-wlanapi-wlanconnect) takes a profile, can reject access and returns before completion. | Can a service use the selected all-user profile without interactive authentication, before sign-in and when locked? |
| Cycle a radio | [WlanSetInterface](https://learn.microsoft.com/en-us/windows/win32/api/wlanapi/nf-wlanapi-wlansetinterface) operates on software state per physical radio. [Radio state](https://learn.microsoft.com/en-us/windows/win32/api/wlanapi/ns-wlanapi-wlan_phy_radio_state) distinguishes the hardware switch. Related virtual radios can be affected. | Can the system reliably restore only the software state it changed after a crash or sleep? Can it exclude sharing and user actions? |
| Restart the selected device | [PnPUtil](https://learn.microsoft.com/en-us/windows-hardware/drivers/devtest/pnputil-command-syntax) exposes an administrative device restart by instance. [SetupAPI](https://learn.microsoft.com/en-us/windows/win32/api/setupapi/ns-setupapi-sp_propchange_params) describes a stop and restart on a property change, and [installer results](https://learn.microsoft.com/en-us/windows/desktop/api/setupapi/nf-setupapi-setupdicallclassinstaller) can demand reboot. [Restart-NetAdapter](https://learn.microsoft.com/en-us/powershell/module/netadapter/restart-netadapter) disables and enables an adapter. | Which Windows operation actually restores the supported device when it hangs? A property change, an adapter restart and a driver reload have different semantics. Verify enumeration, link, usability and side effects. |
| Resume after boot | [Service Control Manager](https://learn.microsoft.com/en-us/windows/win32/services/automatically-starting-services) starts automatic services during boot. [Interactive services guidance](https://learn.microsoft.com/en-us/windows/win32/services/interactive-services) requires a separate UI. A [Run entry](https://learn.microsoft.com/en-us/windows/win32/setupapi/run-and-runonce-registry-keys) runs at sign-in. | Test a cold boot with no user logged in. Do not count a tray launch as an unattended recovery. |
| Restore remote access | [Tailscale's Windows guidance](https://tailscale.com/docs/how-to/run-unattended?tab=tailscale+ui) describes unattended mode. Wi-Fi, the overlay network and the target workload can all have different states. | Independently verify a connection from an authorized second device using existing remote access. Do not infer that an application is running from a heartbeat. |

There is no local software remedy while power is absent, a device is stuck before Windows boots, or [desktop execution is suspended](https://learn.microsoft.com/en-us/windows-hardware/design/device-experiences/integrating-apps-with-modern-standby). An external observer can detect the missed check-ins. The product need not configure automatic Windows sign-in, modify firmware, change disk protection or expose a new remote administration port to deliver the watchdog capability.

## Outside monitoring options

- [Healthchecks.io](https://healthchecks.io/docs/) matches the reference. Each monitor has its own ping address and transitions through new, up, late, down or paused. [Period and grace](https://healthchecks.io/docs/configuring_checks/) determine when a missed check becomes an incident. Starting a monitor without testing the initial ping leaves a blind spot.
- Its [ping API](https://healthchecks.io/docs/http_api/) documents HTTP 200 responses for both unrecognized and throttled pings. Validate the documented success body too. Treat the address as a secret because someone with it can simulate liveness. An empty request avoids attaching a diagnostic report. The [privacy notice](https://healthchecks.io/privacy/) still describes metadata and ping history.
- [Self-hosted Healthchecks](https://github.com/healthchecks/healthchecks) gives the operator control if the host and its upstream are outside the failure domain. [Better Stack](https://betterstack.com/docs/uptime/cron-and-heartbeat-monitor/) documents a comparable expected-interval and grace model. [Uptime Kuma](https://github.com/louislam/uptime-kuma) is another self-hosted monitor supporting push checks. Hosting the receiver on the protected PC makes its silence unobservable when that PC loses power.

An external check establishes that a signal reached a service at a time. It cannot tell a crash from a dead battery, intentional sleep, failed ISP, filtered hostname, deleted check or an outage at the monitor. A healthy heartbeat over Ethernet also says little about Wi-Fi. Verify those claims separately.
