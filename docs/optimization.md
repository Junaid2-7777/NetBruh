# NetBruh v0.1.4 performance audit

[Windows guide](desktop.md) · [v0.1.3 source](https://github.com/Junaid2-7777/NetBruh/tree/v0.1.3) · [v0.1.4 source](https://github.com/Junaid2-7777/NetBruh/tree/v0.1.4)

The biggest saving came from painting the window in bands. **Median peak private commit fell 37.8% in an isolated Windows rendering comparison.** Memory left resident after drawing fell less. Live tray memory, recovery latency, battery use and long-term stability still need a device trial.

## What stays active

- The [worker](../src/worker.rs) waits on a bounded channel for Windows events, user actions and recovery deadlines. With no adapter selected or with Wi-Fi permission denied, it can wait for input without regularly asking Windows for access. A subscribed adapter still gets a fallback check within 120 awake seconds to catch missed notifications. Scan, join, probe and history expiry deadlines can wake it earlier.
- [Internet checks](desktop.md#optional-internet-checks) are off by default and include no bundled hosts. The [probe](../src/win/probe.rs) uses one socket per usable address family. A single-family path skips the extra racing thread and queue. A fragmented response body no longer causes repeated header parsing. The binding, route, proxy, cost, endpoint, consent and timeout checks remain.
- The [sidebar](../src/ui/usage.rs) samples only NetBruh’s own CPU and RAM on the existing UI thread about every two seconds. It stops while hidden or minimized. [Sample readings](product/desktop-meters.png) show a full scale of 2% CPU and 1% RAM in both sidebar widths. A full meter still shows the actual number in the expanded sidebar.
- The source and dependency audit found no analytics uploader, advertising ID, update poller or telemetry service. The live app keeps the user-visible history locally for at most seven days or 256 entries. Clearing the history preserves unresolved requests and safety limits. The preview uses fictional data in memory.

## Windows measurements

Both compact builds used Rust 1.99.0 for x86_64 MSVC with the locked dependencies. These are the local unsigned binaries. The files are excluded from Git.

| File | v0.1.3 | v0.1.4 | Reduction |
| --- | ---: | ---: | ---: |
| NetBruh.exe | 609,280 B | 587,776 B | 3.5% |
| NetBruh-Preview.exe | 440,320 B | 403,968 B | 8.3% |

For the renderer comparison, a separate local program compiled the corresponding Win32 UI and [sample data](../src/demo.rs) from each version. It included the matching icon resource and excluded the live driver, networking and storage modules. Each version ran in six fresh processes, alternating which went first.

Each process rendered one 1048 × 706 pass and three 1707 × 920 passes into a private 32-bit bitmap. Each pass covered Overview, Recovery order, saved profiles, a partly open sidebar, section entry, two intro frames and About. Each scene was drawn four times with a GDI flush. The output bitmap itself is part of the peak. The program dropped each pass’s canvas and output bitmap before the final reading.

| Median [Windows process counters](https://learn.microsoft.com/en-us/windows/win32/api/psapi/ns-psapi-process_memory_counters_ex2) | v0.1.3 KiB | v0.1.4 KiB | Reduction |
| --- | ---: | ---: | ---: |
| Peak private commit | 16,270 | 10,114 | 37.8% |
| Peak working set including shared pages | 23,304 | 17,104 | 26.6% |
| Private commit after drawing | 2,034 | 1,936 | 4.8% |
| Private working set after drawing | 1,516 | 1,416 | 6.6% |

<details>
<summary>Six runs per version, in KiB</summary>

| Round | Peak commit, old → new | Peak working set, old → new | Final private commit, old → new | Final private working set, old → new |
| --- | ---: | ---: | ---: | ---: |
| 1 | 16264 → 10116 | 23312 → 17196 | 2032 → 1936 | 1520 → 1420 |
| 2 | 16372 → 10116 | 23380 → 17104 | 2140 → 1940 | 1596 → 1416 |
| 3 | 16332 → 10112 | 23356 → 17104 | 2100 → 1932 | 1572 → 1416 |
| 4 | 16264 → 10108 | 23292 → 17104 | 2032 → 1932 | 1512 → 1416 |
| 5 | 16272 → 10112 | 23292 → 17104 | 1944 → 1936 | 1436 → 1416 |
| 6 | 16268 → 10120 | 23296 → 17108 | 2036 → 1944 | 1512 → 1420 |

</details>

The desktop preview was also opened for visual review. The offscreen comparison excludes the normal window, native child controls and shell interaction. It cannot establish an idle RAM or CPU figure for the live app. The measurement code was kept outside both binaries.

## What changed in the code

### Painting and motion

[Frame composition](../src/ui/frame.rs) reuses a single short bitmap during a repaint. At 32 bits per pixel the full-window scratch space dropped from 2.82 MiB to 724.6 KiB at 1048 × 706 and from 5.99 MiB to 766.8 KiB at 1707 × 920. These are buffer sizes. The final image, artwork tiles and Windows resources are separate. A five-second age update in the sample dashboard damaged 23,684 of 739,888 pixels, about 3.2% of the view.

The [intro](../src/ui/intro.rs) schedules 23 changes over 1.72 seconds. The old timer fired about 52 times over the same period. The [window](../src/ui/mod.rs) drops inactive controls, fonts and artwork on minimize or hide. It skips duplicate updates. The [tray](../src/ui/tray.rs) retains its icon across status changes. The same Small NetBruh Head stays in place as the [sidebar](../src/ui/layout/shell.rs) expands.

### Search, recovery and storage

[Saved profile search](../src/ui/profiles.rs) uses [Windows ordinal matching](https://learn.microsoft.com/windows/win32/api/libloaderapi/nf-libloaderapi-findstringordinal) on bounded UTF-16 display names. A bit per profile preserves Windows order. The first 64 bits live in the result object. The renderer formats only visible rows. Searches never substitute display names for the exact identities used to authorize connections.

The [model](../src/model.rs) groups radio observations by SSID without sorting the approved list. The [WLAN reader](../src/win/wlan.rs) shares unchanged names only after comparing the new Windows data. Stale observations cannot authorize joins. The [engine](../src/engine.rs) shares attempt history until it changes. The [book](../src/book.rs) shares unchanged policy and history across snapshots. [Storage](../src/win/storage.rs) avoids copying the output of DPAPI, retains the size bounds and clears the allocation on release. The 330-byte serialized fictional book matched the earlier fixture byte for byte.

### Allocation evidence

A temporary counting allocator around Rust’s system allocator measured one call after warming up each operation. Counts include allocations, zeroed allocations and reallocations at the full requested new size. Bytes are cumulative requests, excluding GDI, Windows allocations and stack data. The sample used the same fixed clock on both sides.

| Operation | v0.1.3 calls → v0.1.4 calls | Bytes requested, old → new |
| --- | ---: | ---: |
| Build the sample view | 88 → 56 | 4,583 → 3,253 |
| Lay out Overview | 159 → 37 | 35,175 → 8,573 |
| Lay out Recovery order | 134 → 23 | 31,777 → 8,358 |
| Lay out saved profiles | 115 → 15 | 26,048 → 6,831 |
| Lay out Internet checks | 94 → 16 | 26,131 → 6,969 |
| Lay out History | 95 → 25 | 26,276 → 6,832 |
| Lay out Settings | 98 → 22 | 25,215 → 7,130 |
| Lay out About | 80 → 7 | 17,226 → 5,848 |
| Lay out Outage preview | 92 → 17 | 25,595 → 9,629 |
| Lay out network details | 118 → 39 | 26,512 → 8,399 |
| Ten fresh sidebar layouts | 1,513 → 370 | 350,024 → 85,730 |
| Filter 20 profiles for `cam` | 75 → 1 | 905 → 72 |
| Filter 4,096 profiles for `ample 25` | 23,556 → 2 | 375,134 → 576 |
| Count networks, summarize the queue and validate policy | 11 → 0 | 716 → 0 |

The large list extends the sample to 4,096 entries with names of the form `Example 25 room`. Sidebar widths ran from 215 down to 72 logical pixels. Reusing the three drawing lists for the ten widths reduced requests further to **8,290 bytes** across 340 calls. With 32 approvals and 256 events, a ledger-only timestamp change went from 69 calls and 8,548 bytes in an intermediate build to one call and 152 bytes, then zero after moving the ledger inline. Adding a history event still needs a private copy when a previous view is using the history.

## Where another pass helped

- **Artwork.** The [portrait](../src/ui/portrait.rs) went from a 900 KiB intermediate bitmap to 675 KiB, then to 225 KiB. Each pixel uses two bits for background and six for portrait color. A regular heap buffer left 2,152 KiB of private commit after drawing in a five-run comparison. A temporary GDI bitmap brought that median to 1,940 KiB. The [exporter](../branding/export-icon.mjs) also reduced the embedded portrait from 44,182 to 30,022 bytes. Unpacking it reproduced the previous palette and runs exactly.
- **Scale.** A direct comparison found 12 differences among 104 artwork renders at high zoom. The prior [GDI stretch mode](https://learn.microsoft.com/en-us/windows/win32/api/wingdi/nf-wingdi-setstretchbltmode) combined colors while reducing large backgrounds. Sampling the centers keeps the original ink colors. The final result matched the 24-bit reference with explicit color-preserving sampling across four artwork sizes at 26 scales from 50% through 400%. All 34,510,815 RGB pixels matched.
- **Paint limits.** Smaller bands saved more memory but repeated more drawing work. The 192 × 1024 pixel limit kept the temporary bitmap under 768 KiB in the two layouts. Full and banded paints matched across 16 screen and animation samples. Switching the entire paint buffer to 24-bit slowed section entry, so only the portrait uses indexed color.
- **Windows icons.** All 11 decoded icon frames match v0.1.3. Moving every size to PNG cut file size further but loaded the Windows image codec in ordinary preview runs. Keeping native frames through 48 px avoided that cost on this display. The ICO went from 71,140 to 57,047 bytes. Larger display scales can still load the codec.
- **Loading and idle work.** The live [linker settings](../build.rs) [defer three optional DLLs](https://learn.microsoft.com/en-us/cpp/build/reference/linker-support-for-delay-loaded-dlls?view=msvc-170) for proxy, DNS and TLS operations. The [entry point](../src/main.rs) restricts [library lookup](https://learn.microsoft.com/en-us/windows/win32/api/libloaderapi/nf-libloaderapi-setdefaultdlldirectories) to the system directory. A loader-only experiment found about 100 KiB of private commit in those modules. The actual live saving depends on what Windows already loaded.
- **Heap choice.** Five paired offscreen runs ended at the same median private commit of 1,936 KiB with and without the [segment heap](https://learn.microsoft.com/en-us/windows/win32/sbscs/application-manifests#heaptype) during that experiment. The default heap stayed.

Formatting, Clippy, compact builds, file versions, resource extraction and imports were checked. The offline preview imports no WLAN, DNS or WinHTTP entry points. No test suite, device recovery trial, HTTPS probe or startup change was performed. [Hardware and release gates](plan/releases.md#a-budget-for-an-app-people-leave-running) remain open.
