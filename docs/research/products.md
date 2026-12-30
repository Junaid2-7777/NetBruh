# Existing tools and where they overlap

**Market review · 30 December 2026 UTC** · [38 entries in JSON](products.json) · [Reported failures](field-notes.md) · [Dorm reference](watchdog.md)

**The closest substitute depends on the job.** Try wifi-fallback as the comparison for an ordered Windows queue, Wifix for campus recovery, Thunder for switching on a bad link, and a local watchdog paired with Healthchecks.io for a machine in an empty room. A Windows tray icon, a priority list, an online check and portal automation all have precedents.

The stronger opportunity to test is whether someone can leave a laptop alone, predict exactly where it may connect and learn what happened if it disappears. That requires a controlled comparison against Windows and credible alternatives. The search establishes overlap, not novelty or demand.

## Closest alternatives

“Unknown” means the material reviewed did not establish a capability. A blank in a feature table would be easy to mistake for proof of absence. Documentation can also describe future behavior. No third-party package was run.

| Alternative | Selection rule | Evidence beyond association | Action when it fails | Remaining question |
| --- | --- | --- | --- | --- |
| [Windows](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/netsh-wlan) | Profile preferences, connection mode and system policy | [NCSI](https://learn.microsoft.com/en-us/windows-server/networking/ncsi/ncsi-overview) | Windows can connect automatically and display a sign-in experience | How often does the normal OS path solve the same case before a helper could act? |
| [wifi-fallback](https://github.com/FYJ2024/wifi-fallback/tree/0df6c6eb8d7718e1fd9c6e91eef7afd33b186169) | Ordered candidates within a time window, configurable preemption | Optional response check | Portal hook or next candidate, failure cooldown | How does a single failing test endpoint affect selection? |
| [Thunder](https://github.com/GunturThunder/Thunder-WiFi-Switcher/tree/5846a17e41aa486d2b3326d8ff824a9c2ef23acc) | Signal qualification with order breaking near-ties | Quality samples including loss | Debounce, switch, skip failed joins and back off | What if a much weaker, but usable, preferred network must always come first? |
| [Wifix](https://github.com/DukeAvi/Wifix/blob/b3c10d12c5e4a18cc20de3da76a706b500bb0f9d/README.md) | One configured campus network in the guide | Frequent connectivity checks and portal classification | Login or open browser, reconnect, escalate on adapter | What is the minimum system change needed for similar recovery? |
| [WiFi Sentinel](https://github.com/Mefamex/wifisentinel/tree/730da0c889703f721fe3989f7dcf532694393c32) | Saved fallback and return policy | Link, IP, DNS and internet states | Staged, limited retries | How well does the experimental Windows path work after boot? |
| [Loqin](https://github.com/notaayushsrivastava/Loqin) | Campus-specific | Event monitoring and expiry fallback | Local credential-backed reauthentication | Does the target portal permit unattended use? |
| [LinkManager](https://github.com/misaalanshori/LinkManager) | Order between adapters | HTTP and ICMP per adapter | Alters route preference with hold-downs | Can the user make two paths available concurrently? |
| [Healthchecks.io](https://healthchecks.io/docs/) | Outside observer | Receipt of a ping from each machine | Alerts on silence | Who tries the repair when nobody can reach the PC? |

## Four implementation findings that changed the questions

1. **A queue with portal recovery already exists.** The Windows [wifi-fallback defaults](https://github.com/FYJ2024/wifi-fallback/blob/0df6c6eb8d7718e1fd9c6e91eef7afd33b186169/WifiFallback.ps1#L315-L335) make internet verification optional. Its [selection logic](https://github.com/FYJ2024/wifi-fallback/blob/0df6c6eb8d7718e1fd9c6e91eef7afd33b186169/WifiFallback.ps1#L798-L852) separates a sole unusable candidate from a case with an alternative. The [post-connect path](https://github.com/FYJ2024/wifi-fallback/blob/0df6c6eb8d7718e1fd9c6e91eef7afd33b186169/WifiFallback.ps1#L1096-L1125) can run a command and retest. [Tests](https://github.com/FYJ2024/wifi-fallback/blob/0df6c6eb8d7718e1fd9c6e91eef7afd33b186169/tests/WifiFallback.Tests.ps1#L163-L180) exercise different outcomes with one or two candidates. A safer consumer workflow must handle the same cases without an unrestricted command hook.
2. **“Priority” can mean two very different things.** Thunder [leaves unselected connections alone](https://github.com/GunturThunder/Thunder-WiFi-Switcher/blob/5846a17e41aa486d2b3326d8ff824a9c2ef23acc/crates/thunder-core/src/rules.rs#L51-L74). Its [selection rule](https://github.com/GunturThunder/Thunder-WiFi-Switcher/blob/5846a17e41aa486d2b3326d8ff824a9c2ef23acc/crates/thunder-core/src/rules.rs#L102-L136) prefers the strongest eligible signal group and uses list order within 3 dB. Its [test suite](https://github.com/GunturThunder/Thunder-WiFi-Switcher/blob/5846a17e41aa486d2b3326d8ff824a9c2ef23acc/crates/thunder-core/tests/scenarios.rs#L320-L458) covers staying on a healthy fallback, pause, wake grace and disabled profiles. NetBruh needs an explicit example in which the first eligible network has much lower signal and still wins.
3. **The event model has working precedents in source.** Loqin's [Wi-Fi callbacks](https://github.com/notaayushsrivastava/Loqin/blob/754828dd4377a7565f033be197f1db592f15e272/network_monitor.py#L136-L178) and [network listener](https://github.com/notaayushsrivastava/Loqin/blob/754828dd4377a7565f033be197f1db592f15e272/network_monitor.py#L182-L223) receive different events. The [wifi_login monitor](https://github.com/libook/wifi_login/blob/557071e4fde6fa9c609a3733b96a64e2c3703dae/WifiAutoLogin/Services/NetworkMonitor.cs#L16-L53) waits two seconds after an address change and cancels superseded work. Test both event storms and a quiet upstream outage that produces no link event.
4. **Escalation order is testable.** WiFi Sentinel's [recovery notes](https://github.com/Mefamex/wifisentinel/blob/730da0c889703f721fe3989f7dcf532694393c32/docs/features/recovery-ladder.md#L12-L52) call out an action shadowed by another at the same count. Six is divisible by three. A naive “every third miss” branch can swallow the sixth-miss restart indefinitely. Test both the chosen action and the absence of every other action at each boundary.

These are observations about selected code or test definitions at the linked revisions. They are not assessments of the projects' security or confirmation that released binaries match their repositories.

## Full comparison

### Windows

| Source | What the source describes | Lesson for NetBruh |
| --- | --- | --- |
| [Windows Connection Manager](https://learn.microsoft.com/en-us/windows-hardware/drivers/mobilebroadband/understanding-and-configuring-windows-connection-manager) · platform docs | Mediates Wi-Fi, Ethernet and mobile connectivity. Policy and manual actions affect its decisions. | Compare outcomes with Windows alone. Let it settle first. |
| [Wireless profiles](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/netsh-wlan) · platform docs | Per-interface preference order, automatic connection and optional switching are built in. Group Policy profiles have precedence. | Keep the user's recovery order private to NetBruh. Explain the limits on exclusivity. |
| [NCSI](https://learn.microsoft.com/en-us/windows-server/networking/ncsi/ncsi-overview) · platform docs | Active HTTP checks and passive traffic observations inform connectivity. | Useful input. Avoid treating one result as a diagnosis. |
| [Wireless network report](https://support.microsoft.com/en-gb/windows/experience/connectivity-networking/analyze-the-wireless-network-report) · support guide | Three days of wireless events, profiles and system information. | Make a smaller, redacted incident summary the normal export. |

### Recovery

| Source | What the source describes | Lesson for NetBruh |
| --- | --- | --- |
| [wifi-fallback](https://github.com/FYJ2024/wifi-fallback/tree/0df6c6eb8d7718e1fd9c6e91eef7afd33b186169) · source and tests | Windows UI and scheduling, ranked saved networks, optional verification, a portal hook and cooldowns. | The closest match for the queue. Avoid arbitrary commands and takeover of unrelated networks. |
| [Thunder WiFi Switcher](https://github.com/GunturThunder/Thunder-WiFi-Switcher/tree/5846a17e41aa486d2b3326d8ff824a9c2ef23acc) · source and tests | Signal and internet quality affect switching. List priority breaks close signal ties. The README describes pre-1.0 builds as for testers. | Make the user's order decisive among eligible profiles. Test short dips and wake grace. |
| [Wifix](https://github.com/DukeAvi/Wifix/blob/b3c10d12c5e4a18cc20de3da76a706b500bb0f9d/README.md) · maintainer | Windows campus reconnect, portal automation, browser fallback, wake handling, DHCP and adapter restart. Describes a five-second online check and settings changes. | Compare failure recovery, permission scope, and actual traffic. Give manual control over disruptive actions. |
| [WiFi Sentinel](https://github.com/Mefamex/wifisentinel/tree/730da0c889703f721fe3989f7dcf532694393c32) · project design | Layered failures, portal awareness, bounded recovery and fallbacks. Maintainer labels Windows experimental and Linux verified. | Differentiate DNS-only failure. Make threshold ordering explicit. |
| [WifiAutoSwitcher](https://github.com/GustavoMFreitas/WifiAutoSwitcher) · maintainer | Windows console tool scores known, visible networks by radio type and signal. Claims post-switch ping and rollback. | Plan for a worse backup. A single ping is weak evidence. |
| [Windows WiFi Watchdog](https://github.com/pengfeiu/windows-wifi-watchdog/blob/main/README.md) · maintainer | PowerShell watchdog reconnects one saved profile and logs checks. | A low-complexity baseline for simple link loss. |
| [WiFi Watchdog for a headless PC](https://github.com/jtgcyber/wifi-watchdog/blob/8b117fa49bacdb08dce6c9c9b77286c459f8f094/README.md) · maintainer case | A remote astrophotography machine can stay busy after losing its only management link. | Preserve workloads and report the reason for action. Test a hung USB adapter. |
| [WiFiManager](https://github.com/calanchenlins/WiFiManager) · maintainer | Windows CLI offers gateway ping or a target BSSID and reconnect. | Local gateway and upstream access answer different questions. Avoid locking to an AP by default. |
| [Wifinian](https://github.com/emoacht/Wifinian) · maintainer | Windows profile management, fast rescans and switching by signal, order and flags. | Offer simple reordering. Treat signal as context rather than internet proof. |
| [WifiFlip](https://github.com/Aftab-Raza/WifiFlip-Automatic-WiFi-switching-for-Computers/blob/b7b30dc89036336322db9d02d185e7faaf335a27/README.md) · maintainer | Windows browser extension uses the active page, a default network and ranked hotspots to trigger fallback and return. | Avoid observing browsing. Make continued hotspot use visible. |

### Profiles and routing

| Source | What the source describes | Lesson for NetBruh |
| --- | --- | --- |
| [NetSetMan AutoSwitch](https://www.netsetman.com/en/help) · vendor | Event-based profile rules use order and support skipping a cancelled match. | Cancellation needs durable semantics. Distinguish settings profiles from WLAN profiles. |
| [Mobile Net Switch](https://mobilenetswitch.com/) · vendor | Location changes can reconfigure printers, IP, Wi-Fi, proxy settings and drives. | Avoid managing unrelated system settings. |
| [Chameleon](https://varo-industries.com/tools/chameleon) · vendor | Connects or switches back in response to docking and an external monitor. | Changing context alone is a poor reason to interrupt a healthy network. |
| [LinkManager](https://github.com/misaalanshori/LinkManager) · maintainer | Adjusts multiple adapters' route priority with per-adapter tests, hysteresis and hold-downs. | Useful timing precedent. One radio cannot continuously test the unjoined backup. |
| [Net Switch](https://github.com/kekawia/net-switch) · maintainer | Per-application connection selection and multi-line failover. | An alternative for PCs already connected through several interfaces. |
| [UplinkAutoSwitch](https://github.com/giuliohome/UplinkAutoSwitch) · maintainer | A Windows service with wired primary, Wi-Fi backup and Internet Connection Sharing. | Treat a shared connection as a reason to inhibit resets. |
| [Speedify](https://support.speedify.com/article/273-how-speedify-works) · vendor | A bonding VPN with a virtual interface that can use simultaneous connections. | Address expectations for seamless calls. Changing SSIDs does not provide a stable tunnel. |

### Portals

| Source | What the source describes | Lesson for NetBruh |
| --- | --- | --- |
| [Loqin PC](https://github.com/notaayushsrivastava/Loqin) · source and readme | VIT hostel tray client describes event monitoring, expiry checks and Credential Manager. Code uses WLAN and network events. | A direct campus alternative. Minimize credential scope and make expiry visible. |
| [wifi_login](https://github.com/libook/wifi_login) · source and readme | A Windows 11 tray project describes multiple SSIDs, WebView2 form handling and periodic checks. Its monitor debounces address changes. | Measure the complete browser process tree when comparing memory. |
| [CampNet Auto Login](https://github.com/KrishGarg/campnet_autologin) · maintainer | Manual logout pauses login and manual sign-in can resume it. | Make switching to a phone a first-class reason to pause. |
| [Campus WiFi Guard](https://github.com/VivrerviV/campus-wifi-guard) · maintainer | Separates a resident Python monitor from on-demand sign-in. Describes human CAPTCHA handling, current-user storage and backoff. | Keep interactive sign-in out of the always-running component. |
| [Auto WiFi Connector](https://github.com/kumaranurag00748-byte/Auto_Wifi_Connector) · maintainer | A college-specific Windows script combines reconnection, ping and Edge for Sophos authentication. | Validate one supported deployment before generalizing beyond it. |
| [Captive Portal Assistant](https://github.com/branhill/captive-portal-assistant) · maintainer | The Windows UWP project reports a website-association obstacle to Store publication. | Do not take over an OS connectivity-test domain. |
| [VIT-Connect](https://addons.mozilla.org/en-US/firefox/addon/vit-connect/) · firefox listing | Vellore hostel login extension for a named portal family. | Ask which campus and identity system are in use. |
| [Pronto Auto Login](https://chromewebstore.google.com/detail/pronto-auto-login/khoooekfjeadpjimigdbbalnbdcbapbm?hl=en-US) · chrome listing | Vellore-oriented extension offers saved credentials and a login control. | A browser helper may suffice for someone who only wants repeated sign-in. |
| [WiFi Web Login](https://play.google.com/store/apps/details?hl=en-GB&id=com.androidyou.wifiloginnew) · play listing | Android app markets saved sign-in for guest networks. | Useful user expectation, with different OS constraints. |
| [CaptivePortalLogin](https://f-droid.org/en/packages/com.juliansparber.captiveportallogin/) · f-droid listing | Android app records a sign-in procedure for later replay. | Changed forms, fresh challenges and changed terms need human handling. |

### Monitoring

| Source | What the source describes | Lesson for NetBruh |
| --- | --- | --- |
| [WifiDiagnosticsView](https://www.nirsoft.net/utils/wifi_diagnostics_view.html) · vendor | Displays current wireless service events and failure codes in Windows. | Offer precise events in a support view, redacted by default. |
| [WifiHistoryView](https://www.nirsoft.net/utils/wifi_history_view.html) · vendor | Reads Windows WLAN event history, including external event logs. | A past event can be evidence of a join. History may have rolled over. |
| [Net Uptime Monitor](https://netuptimemonitor.com/) · vendor | Multiple external checks, chosen interval, alerts and an outage log. | Keep duration and chronology. Avoid promising that multiple endpoints eliminate false positives. |
| [Keep Connect](https://www.johnson-creative.com/shop/keep-connect/keep-connect-auto-router-rebooter/) · vendor | A plug-in power controller cycles a modem or router and can notify on recovery. | Separate hardware job. A shared router is outside the local device boundary. |
| [Healthchecks.io](https://healthchecks.io/docs/) · service docs | A remote receiver tracks check-ins and alerts after grace expires. | The exact external monitor shown in the reference. |
| [Better Stack](https://betterstack.com/docs/uptime/cron-and-heartbeat-monitor/) · service docs | Missed heartbeat incidents use an expected frequency and grace period. | Possible future provider. Test first check-in and alert delivery separately. |
| [Uptime Kuma](https://github.com/louislam/uptime-kuma) · maintainer | Self-hosted uptime monitor supports push checks. | Keep the receiver on separate infrastructure. |

## Where another product might be enough

- For one reliable home network, try Windows automatic connection and a corrected profile first. A user who only wants to adjust preferences has capable tools already.
- For a computer whose remote service must stay reachable across **simultaneous** independent uplinks, include a bonding product in the evaluation. A single Wi-Fi adapter usually has to leave one network to try another. Existing sessions may drop.
- For one institution, a supported sign-in client or browser extension can be a better fit. A general utility inherits the cost of every page change and authentication method.
- For a modem used by an entire house, an operator-controlled router watchdog can observe and recover a different part of the system. A laptop failing to reach one destination cannot assign fault to the router.

## What remains commercially unknown

The sample includes free scripts, listings, platform capabilities, paid services and hardware. It is not a count of distinct businesses. Searches in English and Chinese and a Japanese tutorial surfaced small projects that broad app directories missed. Documentation quality, active installations, long-term maintenance, permission to automate individual portals, willingness to pay and failure rates remain unverified. Verify those with trials and interviews before estimating a market or charging for a second monitoring service.
