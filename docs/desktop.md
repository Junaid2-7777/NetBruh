# Windows desktop · 0.1.5

[Project](../README.md) · [Recovery contract](plan/recovery.md) · [Decision rules](plan/policy.json) · [Device work still pending](plan/device-lab.md) · [Visual identity](../branding/README.md)

This unsigned Windows x64 development build includes the live app and a separate offline preview. The [v0.1.4 performance audit](optimization.md) records the previous build’s measurements. See the [v0.1.5 desktop review](#desktop-review) for the new sizing and history work. Visual inspection used the isolated preview and offscreen Win32 rendering. The live executable, test suite, endpoint checks and startup registration were left untouched. There was no installer release or deployment.

## Which window to open

| | `NetBruh-Preview.exe` | `NetBruh.exe` |
| --- | --- | --- |
| Data | Fictional networks in memory | Your selected physical WLAN adapter and saved profiles |
| Changes | Session only. **Access all logs** creates separate temporary sample files. | Local per-user settings, explicit startup choice, authorized Wi-Fi actions |
| Settings | Sample network picker and simulated access | Windows Wi-Fi and Location settings links |
| Checks | Simulated | Off by default, requires setup |
| Close | Exits the preview | Defaults to the tray, or minimizes if unavailable. Can be set to exit. |

**Offline preview** in the title bar opens six starting points. Selecting one replaces the sample data. Under **Settings → Sample Wi-Fi**, choose Annex, My phone or Guest to see how the same order behaves. **Preview an outage** freezes the displayed snapshot and lets you mark successive candidates as failed. That page issues no connection request. In the live application the existing worker still follows its own armed policy in the background. Pause first if you want to suspend recovery.

## Getting around

[Overview](product/desktop-preview.png) · [Recovery order](product/desktop-order.png) · [Other saved profiles](product/desktop-profiles.png) · [Collapsed sidebar](product/desktop-collapsed.png) · [Sidebar tooltip](product/desktop-tooltip.png) · [Fullscreen](product/desktop-fullscreen.png) · [First launch](product/desktop-setup.png) · [Watch the intro](product/desktop-launch.gif)

[Settings](product/desktop-settings.png) · [About NetBruh](product/desktop-about.png) · [Shortcuts](product/desktop-shortcuts.png) · [History](product/desktop-history.png) · [Clear today’s history](product/desktop-clear-history.png)

The still images use the native offline renderer with fictional data and fixed meter readings. They illustrate the different scales at 1.00% CPU and 0.017% RAM.

**Workspace** contains Overview, Recovery order, Outage preview and History. **Preferences** contains Wi-Fi adapter, Internet checks, Recovery rules and Settings. During first launch a four-step guide takes the place of the normal sidebar. **Offline preview → First launch** opens that guide with sample data.

| Action | Control |
| --- | --- |
| Change text and icon size | Select **Small**, **Normal** (default) or **Large** under **Settings → UI size**. The window keeps its current dimensions and position. Large uses the original text scale. |
| Resize the window | Drag an edge or corner in windowed mode. **Esc** cancels the drag. The upper-right corner always belongs to **Close**. Drag the title bar to move the window. |
| Change what Close does | Enable **Settings → Exit when I close NetBruh** to quit the live app with **×** or **Alt + F4**. Recovery stops until you reopen the app. |
| Collapse or expand the sidebar | Click the top-left **Small NetBruh Head** or the name beside it, press **Ctrl + B** or use **Settings → Compact sidebar**. Hover over any sidebar icon to see its section name. |
| Enter or leave fullscreen | **F11**, **Alt + Enter**, the title-bar button or **Settings → Fullscreen**. The window fills the current monitor’s work area and leaves the taskbar available. Leaving restores the previous position when space allows. |
| Find a saved profile | Use **Ctrl + F** in Recovery order or Add current Wi-Fi. Type part of the name. **Esc** clears the query. |
| Go back | **Esc** first cancels a drag or clears a search. Otherwise it dismisses the current dialog, leaves fullscreen or goes back. On Overview it closes the window. |
| Move between controls | **Tab** and **Shift + Tab** move focus. **Enter** activates a button. **Page Up** and **Page Down** page through a list. |
| Skip the intro | Click or press **Esc**. **About NetBruh** shows the version and shortcuts. |

The sidebar starts expanded. The live app saves UI size and close behavior in `%LOCALAPPDATA%\NetBruh\window.cfg`. The preview keeps those settings in memory and always exits on close. On wide screens, [Overview](product/desktop-fullscreen.png) places recovery controls beside the connection and gives the order a full-width table with security, cost, signal and status. Narrower windows put the list beside the recovery controls. Very small windows scale down to fit.

[About NetBruh](product/desktop-about.png) has four collapsible headings. **What is NetBruh?** explains the app and links to [Junaid](https://junaidahamed.cv/) in your default browser. **Keyboard shortcuts** lists common actions. **Privacy policy** and **Terms of use** contain placeholder text.

The silent 1.72-second intro plays on the first normal open, including after a quiet tray startup. Notification and menu shortcuts go directly to the requested page. High contrast and Windows’ reduced motion setting disable automatic playback and navigation transitions. Otherwise the sidebar slides in about 0.19 seconds. Opening a page lifts the new content into place in about 0.16 seconds. The [recording](product/desktop-launch.gif) uses frames from the native offline window with a longer hold at the end of the loop.

### Recovery order and saved profiles

Grab a [network row](product/desktop-order.png) anywhere between the grip and the right chevron. The row follows your hand vertically. The other rows slide aside as you cross them. Hold at the top or bottom to reach more rows. Drop inside the window to update the draft. Press **Esc**, right-click or release outside the window to cancel the drag. A click without dragging opens network details.

The arrow buttons and **Ctrl + ↑ / ↓** move a focused row one place. **Save order** applies the draft. Moving an entry does not request a connection. The next eligible backup can differ from the top entry because the app also checks the current connection, availability and permissions.

**Other saved profiles** opens [the search field](product/desktop-profiles.png) on Add current Wi-Fi. Results update locally as you type and ignore capitalization. The current connection and profiles already in your order are excluded. The preview supplies sixteen additional fictional profiles, including two with “Campus” in their names.

- Use the wheel or touchpad, drag the yellow thumb or click the track to page. The thumb appears when the results exceed the number of visible rows. Taller windows can show more results.
- **↑ / ↓** move a row at a time. **Page Up / Down** move a screen at a time. Use **Home / End** in the list, or **Ctrl + Home / End** in the search field.
- **Enter** moves focus between search and results. The clear button or **Esc** restores the full list. Searching does not add or join a network.

### Sidebar and Windows icons

The [collapsed header](product/desktop-collapsed.png) shows the Small NetBruh Head. Click it to reveal **NetBruh** beside the head, with the version below the name. Click again to collapse. At the bottom, **Made By [Junaid](https://junaidahamed.cv/)** opens the site in your default browser. The compact sidebar keeps both meters and hides the author link.

The [ten slashes on each meter](product/desktop-meters.png) show NetBruh’s share of the computer’s capacity. **CPU fills at 2%**, with 0.2 percentage points per slash. **RAM fills at 1%**, with 0.1 percentage points per slash. At 1% usage the CPU meter shows five slashes and the RAM meter shows ten. Zero leaves both empty. The numbers keep showing actual usage above each scale. A dash means a reading is unavailable. CPU needs two samples to establish an interval.

| Meter | Calculation |
| --- | --- |
| CPU | Process kernel and user time over the elapsed interval, divided by the number of active logical processors. |
| RAM usage | Private resident bytes divided by total physical RAM. When the [Windows memory counters](https://learn.microsoft.com/en-us/windows/win32/api/psapi/ns-psapi-process_memory_counters_ex2) lack private resident bytes, NetBruh uses the full working set, which includes shared pages. |

The visible window samples about every two seconds after the intro on its existing message loop. A changed reading normally repaints only the meters. Hiding or minimizing the window stops sampling. The preview’s counters describe the preview process even though its networks are fictional.

The [Big NetBruh Head](../branding/README.md) is the side profile with the J earring. The front-facing **Small NetBruh Head** is shared by the sidebar, file, taskbar and notification area. The notification area uses the [Windows small icon size](https://learn.microsoft.com/en-us/windows/win32/api/commctrl/nf-commctrl-loadiconmetric), including in the hidden-icons panel. Pausing changes the tooltip and menu while the head stays the same. Both v0.1.5 executables yielded the same 16 px icon on extraction. The live notification area still needs visual verification.

## Using the live build later

1. **Start NetBruh when I sign in** is checked on first setup. Review it before continuing. The live app can add a quoted path to this copy with `--tray` under the current user's Windows Run key. The switch in Settings reads that specific entry. A conflicting registration is left alone. Turn startup off before moving or deleting a registered EXE. Windows can independently prevent startup.
2. Pick a physical Wi-Fi adapter. The Windows Location setting may restrict visible networks and connection details. The app provides a settings link and an offline path. Denial leaves nearby counts unknown. Try **Refresh** after changing permissions yourself. Changing adapters removes the previous adapter's approvals after confirmation.
3. Join a saved Wi-Fi normally in Windows. **Add current Wi-Fi → Review approval** records the connection on this adapter. Do this once per intended backup, up to 32 entries. Open networks and Enhanced Open require a global opt-in and a separate approval for each choice. Metered and unknown-cost permissions are separate. Other apps can use paid data after a switch.
4. Use **Edit** to reorder by dragging, the two arrows, or **Ctrl + ↑ / ↓** on a focused row. **Save order** applies the draft. **Cancel** returns to the previous order. Use **Tab**, **Shift + Tab**, **Enter**, **Esc** and **Page Up / Down** for navigation. Disabling an entry or forgetting approval applies independently of a draft. Forgetting never deletes a Windows profile.
5. Choose **Link loss only** or configure [internet verification](#optional-internet-checks). Review **Preview an outage** and **Turn on recovery**. A fresh setup cannot issue automatic joins until you arm it. Arming while disconnected explicitly authorizes a recovery attempt. A previously armed configuration can resume on relaunch.
6. **Pause recovery** stops new automatic work. An already accepted Windows request can still complete. If the result is uncertain, use Windows to establish a stable connection, then **Review request** after five quiet seconds. Acknowledgment keeps recovery paused. **Exit NetBruh** ends the current process. Launching another copy of the same build type brings the existing window forward in the current session.

### What can move the connection

- **A lost link** starts with a fresh look at nearby Wi-Fi after the drop. Give Windows eight seconds to recover. Startup and wake have a 20-second settling period. If the previous network is still visible, hold by default. The optional 30-second retry for unexplained drops could undo a manual disconnect that Windows did not identify. Starting disconnected at sign-in has its own opt-in.
- **A connected but unusable link** can qualify only in verified mode. Two consecutive scheduled rounds must both time out on both calibrated hosts across every eligible address family on the selected path. A missing address gets 15 seconds after joining. Missing addresses, DNS failures, route conflicts, incomplete coverage, HTTP or TLS errors and sign-in clues do not earn an automatic switch. The unlocked owner may get one named alternative on a qualifying uncertain path. Its confirmation cannot substitute a different target.
- **The first eligible choice wins.** Never rank by signal. Scans age out after 60 seconds, have a four-second deadline and share a one-per-minute active budget. Joins are limited to three per rolling 120 seconds. A 20-second timeout with no reliable outcome holds the queue. Exhausted passes back off by 30, 60, 120 and 300 seconds. After 15 awake minutes the app surfaces the problem and slows retries. Retrying the current profile alone, once after five minutes of qualified failure, is separately optional.
- **When Windows chooses a working backup, keep it.** A connection outside the order suspends direction of the adapter. A successful link alone does not establish internet access or the survival of an existing job. No Wi-Fi password prompt, profile XML, priority rewrite, explicit disconnect, radio toggle, device restart, router change or portal login is part of this build.

Windows supplies a [visible network list](https://learn.microsoft.com/en-us/windows/win32/api/wlanapi/ns-wlanapi-wlan_available_network). The UI counts distinct visible choices, with overlaps between saved and open. **Can try** is broader than unattended approval. NetBruh uses [profile-scoped requests](https://learn.microsoft.com/en-us/windows/win32/api/wlanapi/ns-wlanapi-wlan_connection_parameters) with exact SSID bytes. The [request result](https://learn.microsoft.com/en-us/windows/win32/api/wlanapi/nf-wlanapi-wlanconnect) is separate from [connection completion](https://learn.microsoft.com/en-us/windows/win32/api/wlanapi/ns-wlanapi-wlan_connection_notification_data). The worker reconciles both with a new snapshot. Windows does not attach an application request ID to these notifications.

### Optional internet checks

The app ships with **no hosts**. Enter two distinct authorized public DNS names under **Preferences → Internet checks**. Each operator sees your IP and request timing. The request body is a new random challenge. No profile name, credential, account or stable device ID is sent by NetBruh. Saving a different pair pauses recovery and clears old test records. Switching back to link-only mode is an explicit decision.

Use **Retest while connected** on each approved network, with the necessary cost and open-network grants. Both services must answer correctly for that network. Each success has a 30-day lifetime. The earlier expiration controls readiness. A stale backup stays in the order and is excluded from verified recovery until renewed.

A healthy schedule rotates hosts every 120 awake seconds. A suspect response can bring in the second host. A separate limited verification after a change cannot vote for a switch. A manual check has its own one-minute limit. This development implementation supports a narrow direct path. It holds with a proxy, automatic proxy detection, competing default routes, uncertain interface attribution or an incomplete family result. Keep existing network and security policy intact. Link-only mode is available independently.

An operator can use the [minimal echo handler](controls/echo.mjs) as source for an authorized HTTPS origin. No service has been provisioned or contacted. The two hosts should have independent failure modes.

| Wire detail | Contract |
| --- | --- |
| Request | HTTPS on port 443, HTTP/1.1 `POST /netbruh/v1/echo`, plain text, a fresh 16-byte random value as exactly 32 lowercase hex characters |
| Reply | Valid TLS for that host, status 200, `Cache-Control: no-store`, `Content-Length: 32`, exactly the same 32 bytes without a newline |
| Boundaries | No redirect, cookies, authentication, transfer encoding or compression. Limit headers to 8 KiB. Service operators must set their own abuse, logging, retention and cost limits. |
| Budget | Up to two seconds for DNS within six seconds per host and twelve seconds per round. One address per usable family, one POST per host. |

### Daily history

[History](product/desktop-history.png) shows up to seven days or 256 recent events, whichever limit comes first. **Access all logs** opens `%LOCALAPPDATA%\NetBruh\Logs` in Explorer. In the offline preview, the same button writes sample logs to a separate temporary folder and opens it. The preview never reads the live log directory.

The live app automatically saves a **plain, redacted JSON** archive. Each file is an array with one object per local date that has events. The filename tracks the first and last dates, for example `LOG_2026-12-31_to_2027-01-03.json`. The next logged date after 100 distinct dates starts a new file. Earlier files stay on disk until you delete them.

Each day has a `date` and an `events` array. Each event records local time to the minute, a fixed description and its rank at the time. Rank zero means no specific choice. The files omit Wi-Fi names, addresses and passwords. The clipboard preview uses UTC.

**Clear history** opens a [confirmation](product/desktop-clear-history.png). Choose **Cancel**, **Access all logs** or **Clear today’s history**. Clearing removes the current local date from recent history and the archive, updates the filename and removes an empty file. Earlier days, permissions and recovery limits stay intact. If the date changes while the dialog is open, reopen it before clearing.

The first upgrade without a Logs directory copies the remaining recent events. New writes follow saved changes. An archive failure shows a warning and leaves the recovery state independent of the archive. Pending entries can be retried on a later save in the same session. Keep the original files intact if you want NetBruh to keep appending to them.

### Storage and limits

The live app stores per-user DPAPI-protected recovery state at `%LOCALAPPDATA%\NetBruh\owner.nbd`. Atomic replacement protects the previous copy. A separate `paused` marker keeps an older armed snapshot from silently overriding a stop. The file contains the order and grants, exact adapter and profile bindings, control names, dated checks, action limits, unresolved request state and up to seven days or 256 coarse events. The separate JSON archives and two-byte window preferences are unencrypted.

Identity is based on observed adapter GUID, profile name and scope, exact SSID, infrastructure type, authentication and cipher. Supported personal choices are WPA2, WPA3, Open and Enhanced Open. Managed, enterprise, ambiguous, unrecognized and nonvisible entries stay out of automatic selection. Windows can recreate an indistinguishable profile while NetBruh is closed. The same visible details cannot authenticate an open access point. DPAPI does not protect against software running as the same user.

The live worker targets the signed-in active console owner, including lock while awake. It cannot cover sleep, sign-out or pre-sign-in boot. Signing, installer behavior, accessibility across devices, driver notifications, route attribution, credentials rejected by Windows, storage failure, resource budgets and full recovery qualification are still open. The [historical study](checks.md) measured different programs and models.

## Desktop review

At 100% Windows scaling the packaged offline preview stayed at 1048 × 706 px across all three UI sizes. Dragging an edge changed it to 929 × 645 px. Fullscreen used 1707 × 920 px, keeping 40 px for the taskbar. Restore returned to the resized window. Measurements below come from actual window captures at that scale.

| Control | v0.1.4 | v0.1.5 |
| --- | ---: | ---: |
| Title bar height | 60 px | 36 px |
| Minimize mark | 12 × 2 px | 12 × 1 px |
| Maximize mark | 15 × 15 px | 12 × 12 px |
| Close mark | 12 × 11 px | 12 × 12 px |

The overlapping restore squares also occupy 12 × 12 px. The three title buttons each occupy 46 × 36 px. The windowed top line continues above all three, and the last pixel at the upper-right highlights Close. Resizing limits intermediate paints to about 31 per second while dragging and applies the final size on release. It adds no idle timer. Accessibility queries during visual inspection preclude a reliable idle CPU comparison.

An offscreen Win32 review covered 22 views at 13 window and DPI combinations in each of the three sizes. The 858 rendered layouts had no clipped sample text, overlapping button pairs or out-of-bounds buttons. Long real network names and different fonts may behave differently.

An isolated archive exercise used fictional events across 101 logged dates. The resulting files held 100 dates and one date. With 24,000 fictional events, streaming the existing file cut the extra peak Rust heap for a same-day append from 2,155,254 to 8,289 bytes. Clearing the last date used 57,454 bytes and preserved 23,760 earlier events. These figures cover archive operations only. No live network or startup action was exercised.

## Preview memory

The table below compares **v0.1.1 and v0.1.2**. See the [v0.1.4 audit](optimization.md) for the newer measurements. The fullscreen layout now uses the work area. In the [example](product/desktop-fullscreen.png) it measures 1707 × 920 px, leaving 40 px of the 1707 × 960 desktop for the taskbar.

The earlier comparison used two fresh launches of each packaged **offline preview** on the same Windows desktop, 31 December 2026. Each run opened Overview, visited Recovery order and Internet checks, returned to Overview, entered fullscreen with F11, left with Esc and minimized. The window measured 1048 × 706 px and fullscreen measured 1707 × 960 px. The minimized samples were taken about 15 seconds after minimizing.

| Stage | v0.1.1 private KiB, runs 1 / 2 | v0.1.2 private KiB, runs 1 / 2 | Mean private MiB, old → new | Reduction | Mean total MiB, old → new |
| --- | ---: | ---: | ---: | ---: | ---: |
| Overview after the intro | 2788 / 2764 | 2648 / 2744 | 2.71 → 2.63 | 2.9% | 19.79 → 18.73 |
| Back on Overview | 3672 / 3704 | 3060 / 2996 | 3.60 → 2.96 | 17.9% | 21.17 → 19.52 |
| Fullscreen | 3888 / 4124 | 3108 / 3100 | 3.91 → 3.03 | 22.5% | 21.69 → 19.80 |
| Minimized after leaving fullscreen | 4084 / 4324 | 3104 / 3012 | 4.11 → 2.99 | 27.3% | 21.93 → 19.78 |

The private columns use the Windows process counter `WorkingSetPrivate`, which measures resident pages private to this process. Total working set includes shared pages and comes from `WorkingSet64`. Both were sampled by process ID. Percentages use the unrounded means. Timing, accessibility clients and Windows caching can change the readings. The live worker, tray, wireless drivers and HTTPS checks remain unmeasured. A subsequent symbol correction affects only the fallback used when Windows blocks the private icon font. These readings used Lucide.

The renderer paints labels and buttons together. v0.1.1 kept a window-sized bitmap between paints. v0.1.2 used temporary buffers sized to the damaged region. v0.1.4 divides large regions into horizontal bands and limits the reusable paint buffer to 192 × 1024 pixels, up to 768 KiB at 32 bits per pixel for typical displays. The portrait uses a separate 225 KiB index plane while drawing. The scaled artwork is released when motion ends. GDI allocations and process counters measure different things.

Minimizing or hiding the app stops UI timers, releases native controls, fonts and artwork, and asks the [Windows heap](https://learn.microsoft.com/en-us/windows/win32/api/heapapi/nf-heapapi-heapsetinformation) to return unused pages. Unsaved form data stays in memory. The live driver shares immutable lists and saved revisions across updates. An edit still works on a private draft.

## Developer map

| Source | Responsibility |
| --- | --- |
| [model.rs](../src/model.rs) · [view.rs](../src/view.rs) | Identity, candidate selection, permissions and revision-checked edits shared with the preview |
| [engine.rs](../src/engine.rs) · [book.rs](../src/book.rs) | Recovery decisions, time bounds, request accounting and fixed event categories |
| [worker.rs](../src/worker.rs) | Single owner thread, bounded inbox, invalidation and last-moment rechecks |
| [wlan.rs](../src/win/wlan.rs) · [probe.rs](../src/win/probe.rs) · [storage.rs](../src/win/storage.rs) | Windows WLAN, cost, routes, DNS, Schannel HTTPS, owner storage and startup |
| [logs.rs](../src/logs.rs) · [calendar.rs](../src/win/calendar.rs) | Local date conversion, daily JSON archives, rotation and clearing |
| [sizing.rs](../src/ui/sizing.rs) · [preferences.rs](../src/ui/preferences.rs) | Window edge dragging, text and icon size, and close behavior |
| [ui](../src/ui) · [demo.rs](../src/demo.rs) | Native windows, tray, keyboard controls, GDI drawing and fictional fixtures |
| [shell.rs](../src/ui/layout/shell.rs) · [intro.rs](../src/ui/intro.rs) | Shared sidebar, title bar, responsive layout and timed portrait reveal |
| [frame.rs](../src/ui/frame.rs) · [controls.rs](../src/ui/controls.rs) · [motion.rs](../src/ui/motion.rs) | Shared painting, keyboard and pointer targets, hover labels and transitions |
| [drag.rs](../src/ui/drag.rs) · [profiles.rs](../src/ui/profiles.rs) | Captured row dragging, local filtering, scrollbar and keyboard scrolling |
| [usage.rs](../src/ui/usage.rs) · [tray.rs](../src/ui/tray.rs) | Process samples, meter drawing and Windows notification icon |
| [icons.rs](../src/ui/icons.rs) · [portrait.rs](../src/ui/portrait.rs) | Embedded glyphs, fallback symbols and the in-app mascot |

Build with [build-dev.ps1](../build-dev.ps1) or `cargo build --locked --profile compact`. The custom size profile uses link-time optimization and stripped symbols. Both binaries embed a Windows manifest, a [multi-size front-facing icon](../assets/NetBruh.ico), one [portrait](../assets/portrait.rle) shared by the headers and intro, and [33 Lucide icons](../branding/README.md#windows-resources). The compact v0.1.5 build produced a 640.5 KiB live EXE and a 484.5 KiB preview. The development build uses the Microsoft Visual C++ x64 runtime. No WebView, JavaScript runtime, embedded browser, Node server or background service is part of either executable.
