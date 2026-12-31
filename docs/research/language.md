# How much does the language matter?

**Windows x64 experiment · 31 December 2026 UTC** · [Measured series](lab/results.json) · [Source and reproduction](lab/sources.md)

The smallest median private allocations came from C and C++. Rust was **24 KiB** higher. All three are credible for a resident utility. Choosing C solely to save memory would trade away useful safety checks for a difference smaller than the process variation a real UI, TLS session or second service could introduce. We have yet to measure any of those costs.

## Experiment

On one Windows 11 PC, I compiled five optimized workers. Each waits for a byte, loads the same six library modules through [LoadLibraryExW](https://learn.microsoft.com/en-us/windows/win32/api/libloaderapi/nf-libloaderapi-loadlibraryexw), and answers 4,096 synthetic network choices. A bit in the input means a candidate has already passed all eligibility checks. Return the first eligible position, or zero. The parent used a different algorithm to check every response.

- **Environment.** Windows 11 Home Single Language, build 26300, Ryzen 9 5900HX, 8 cores and 16 logical processors. MSVC 19.52, Rust 1.99, Go 1.27.4 and Roslyn 5.12 with .NET 10.0.16. Full flags and versions accompany the data.
- **Procedure.** Exclude one warm-up. Start the workers sequentially in seeded random order, run each batch, let them settle for 250 ms after the final batch, then observe all five waiting together for 12 seconds. Repeat 11 times. Run a separate round waiting 135 seconds. All **225,280** checked short-round decisions and **20,480** long-round decisions matched. They test only the simple priority operation.
- **Scope.** This is a starting footprint on a busy desktop. The OS loader maps libraries. The workers do not initialize COM, enumerate profiles, scan, query the network, register callbacks, show a window or run as a service. All five use operating system waits on pipes. No application timer is running in the workers. The machine and power conditions were not controlled for energy measurements.

## Memory

Values are medians across the 11 short trials. Binary sizes use KiB, memory uses MiB and ranges show observed minima and maxima. “Bare” measures private memory before the six explicit loads. The other columns use the end of the idle window.

| Worker | File KiB | Bare MiB | Private MiB | Private range | Working set MiB | Handles / threads |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| C | 106.0 | 0.91 | 1.50 | 1.50–1.51 | 7.65 | 119 / 5 |
| C++ | 106.5 | 0.91 | 1.50 | 1.50–1.52 | 7.65 | 119 / 5 |
| Rust | 213.5 | 0.93 | 1.53 | 1.52–1.54 | 7.71 | 119 / 5 |
| Go | 1458.5 | 12.29 | 12.86 | 12.54–12.86 | 9.48 | 161 / 9 |
| C# | 4.0¹ | 5.80 | 5.97 | 5.93–6.03 | 22.42 | 190 / 8 |

¹ Only the managed assembly. It depends on an installed host and runtime. A self-contained .NET installer would have different costs. The Rust file is about 108 KiB larger than the C executable. A disk footprint and a process footprint answer different questions.

[Private commit](https://learn.microsoft.com/en-us/windows/win32/api/psapi/ns-psapi-process_memory_counters_ex) is the memory for which Windows has made a private commitment. The [working set](https://learn.microsoft.com/en-us/windows/win32/memory/working-set) counts resident pageable memory, including shared DLL pages. Committed pages need not all be resident. Adding working sets overcounts shared physical memory. Compare total private bytes across the entire app and report memory residency separately.

## Responsiveness and idle work

| Worker | Ready ms | Batch ms | Batch range ms | 12 s idle cycles | 135 s idle cycles¹ | 135 s private MiB¹ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| C | 30.3 | 77.3 | 52.6–82.1 | 0 | 1,000,060 | 1.42 |
| C++ | 29.6 | 76.1 | 56.2–86.1 | 0 | 985,236 | 1.42 |
| Rust | 31.3 | 91.5 | 61.3–95.8 | 0 | 1,000,058 | 1.44 |
| Go | 33.0 | 85.2 | 58.3–96.5 | 0 | 1,430,584 | 12.69 |
| C# | 78.9 | 78.5 | 53.8–82.9 | 722,374 | 1,438,489 | 5.87 |

¹ One deliberately longer trial, excluded from all medians.

Startup ends at the first reply and includes child creation, Python's timer setup and pipe overhead. The timed batch sends and waits for each response individually. Pipe calls, buffering, scheduling, antivirus, other desktop work and the measurement parent all matter. The timings overlap. They cannot rank compiler quality, predict a Wi-Fi join deadline or tell us which language reconnects fastest.

[Process CPU time](https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/nf-processthreadsapi-getprocesstimes) in the idle windows did not advance at the reported resolution for **any** worker. Accounting steps of 15.625 ms appeared during batch work. The more sensitive [process cycle counter](https://learn.microsoft.com/en-us/windows/win32/api/realtimeapiset/nf-realtimeapiset-queryprocesscycletime) showed activity in all five over 135 seconds. End-of-window thread counts also changed. No conclusion of “zero CPU” follows. A cycle delta alone cannot measure wall time or battery energy.

## What the runtime buys

| Choice | Why it belongs in the comparison | Main work or risk |
| --- | --- | --- |
| C17 and Win32 | Smallest executable here. Direct access to the documented ABI. Excellent control over allocation. | Every callback lifetime, buffer length, encoding and handle has an owner to prove manually. Require a cleanup discipline, review, malformed-input tests and instrumented [AddressSanitizer builds](https://learn.microsoft.com/en-us/cpp/sanitizers/asan?view=msvc-180). |
| C++20 and Win32 | Almost identical footprint here. [Scoped lifetime management](https://learn.microsoft.com/en-us/cpp/cpp/object-lifetime-and-resource-management-modern-cpp) fits WLAN buffers, COM references, timer cancellation and handles. | Raw pointers still enter through Windows. Keep exceptions inside the ABI boundary, use value types in policy code and run the same boundary tests. |
| Rust and Win32 | [Microsoft's bindings](https://learn.microsoft.com/en-us/windows/dev-environment/rust/rust-for-windows) and the [windows-rs project](https://github.com/microsoft/windows-rs) cover Windows APIs. Safe Rust can express typed states, ownership and synchronization without asking callers to manage freed pointers. | Native calls and [asynchronous callbacks](https://doc.rust-lang.org/nomicon/ffi.html) still need narrow, reviewed unsafe wrappers. Test late callbacks and shutdown ordering. Tooling familiarity, build time and Windows integration are real selection criteria. |
| Go | Straightforward concurrency and distribution. More private memory in this small worker, still low CPU time when blocked. | Measure the cost of a second resident process, [allocation and garbage collection](https://go.dev/doc/gc-guide), callback bridging and COM apartment requirements on real work. |
| C# | Strong Windows tooling. A shared-runtime worker is plausible, particularly for an on-demand settings window. | JIT and managed runtime footprint here cannot be extrapolated to [Native AOT](https://learn.microsoft.com/en-us/dotnet/core/deploying/native-aot/?tabs=windows). AOT needs a separate trial for trimming, no built-in COM support on Windows and the interop strategy. |
| Web UI with any core | Rich UI is possible if the project later warrants one. | [WebView2 processes](https://learn.microsoft.com/microsoft-edge/webview2/concepts/process-model) can include multiple renderers. [Microsoft's performance guidance](https://learn.microsoft.com/en-us/microsoft-edge/webview2/concepts/performance) calls out memory and startup overhead. Include the entire process group. No Electron, Tauri, WebView or browser benchmark was run. |

## What should decide the language

Take **Rust with a native Windows UI** and **C++20 with scoped Win32 resources** to a comparable thin slice. Retain C as a size baseline and a viable option for a team experienced in defensive C. Rust has the strongest case if the Windows boundaries stay small, understandable and testable. C++ has a clear path if Windows interop consumes the implementation or maintenance budget. Decide only after a real comparison.

1. Build the same non-mutating tray, profile observation, callbacks, power events and timed local test endpoint in each candidate. Keep the same UI, compiler optimization, CRT policy, certificate checks, configuration, logging and endpoint behavior. Include a boot service trial separately. Compare fresh install size, cold start, developer time, dependencies and reviewable unsafe boundaries.
2. Deliver recorded synthetic event storms, late completions, malformed inputs and repeated shutdown. Check memory growth, message-loop responsiveness, handles, sanitizer results where supported, and whether cancellation leaves threads or timers behind. Record failures alongside footprint.
3. Capture whole-tree CPU, wakeups, allocation, disk and network activity with [Windows Performance Recorder](https://learn.microsoft.com/en-us/windows-hardware/test/wpt/introduction-to-wpr) and [Analyzer](https://learn.microsoft.com/en-us/windows-hardware/test/wpt/windows-performance-analyzer). Run Windows alone on the same hardware under the same conditions. Compare AC and battery, stable signal, loss, locked state and resume, with and without outside monitoring. Repeat on a lower-power machine before setting public claims.

The largest opportunity available without choosing a language is to **wait efficiently**. [Blocking waits](https://learn.microsoft.com/en-us/windows/win32/sync/wait-functions) and [infrequent one-shot timers](https://learn.microsoft.com/en-us/windows/win32/sync/waitable-timer-objects) fit a two-minute watchdog. [Active Wi-Fi scans](https://learn.microsoft.com/en-us/windows/win32/api/wlanapi/nf-wlanapi-wlanscan) can add latency. [WiScan research](https://www.microsoft.com/en-us/research/publication/low-power-pervasive-wi-fi-connectivity-using-wiscan/) illustrates the energy mechanism on mobile hardware, without establishing a Windows laptop cost. Separate checks from scans. A two-minute timer is 720 opportunities per day. A five-second loop has 17,280. The cadence changes by a factor of 24 before any compiler is involved.
