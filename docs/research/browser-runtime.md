# How much would a browser cost?

[Ten measured launches](lab/browser-results.json) · [Reproduce the experiment](lab/browser.md) · [How forms behave](form-behavior.md) · [Where saved values live](local-vault.md)

**Reserve the browser for sign-in.** The first release has no browser component. For later releases, ship the option separately. The selection, queue, monitoring and even the “sign-in may be required” state must still work with the browser pack missing, outdated or closed. An idle browser would dominate the proposed memory budget.

## What was measured on 31 December 2026

One Windows 11 host, Python 3.14.7, psutil 7.2.2 and Playwright 1.63.0. Two installed Chromium-based channels, both with explicit Chromium sandboxing and isolated contexts. No connection to a personal browser. One excluded warm-up per channel, then five starts each in alternating order. The driver stayed open across launches. Each browser was new. All data in the document was fictional.

| Median of five | Google Chrome 159.0.8154.113 | Microsoft Edge 159.0.4402.78 |
| --- | ---: | ---: |
| Start browser through local form ready | 412 ms | 453 ms |
| Blank validation, synthetic fill, click, delayed local confirmation | 641 ms | 787 ms |
| Private commit, driver plus browser descendants | 352.9 MiB | 469.0 MiB |
| Range of private commit | 350.3–373.4 MiB | 453.1–490.0 MiB |
| Sum of working sets | 535.1 MiB | 545.4 MiB |
| Descendant processes | 9 | 10 |

The first driver-only observation was **91.8 MiB** of private commit. Half a second after each browser closed, one child remained. After closing the driver as well, none remained at the final sample. The later design must tear down **both**, even if starting a fresh driver takes longer. Count the language host in a shipping build. Keep the browser off the ordinary two-minute schedule.

These are process-tree snapshots 500 ms after an action, **not** peaks, cold starts from disk, full login times, absolute resident memory, projected tray overhead or a browser ranking. They exclude the Python parent, include the automation driver and can overcount shared working-set pages. The [native experiment](language.md) did a different job. Do not subtract its values from these. Both branded channels may change independently. A distribution choice still needs measurements with the actual packaged version, representative portal content, weak hardware, download size and startup under a captive connection.

## What worked and what failed

The new browser context used offline mode, blocked service workers, refused downloads and aborted routed page requests. The form existed only in memory. It used browser validation and an asynchronous local result with no actual submission to a server. An empty click left the result pending. A supervised synthetic choice and click led to one local submit event, then an accepted message after a programmed delay. Two identically named completion buttons on the second page yielded two matches and **no click**. All ten samples recorded zero routed page requests. This measures the fixture, not independent Windows or browser update traffic.

An earlier trial timed out on an exact “Group” label wrapped around a select and its option text. Only that failed lookup was established. The final fixture used an explicit label association and an exact accessible role and name. Real portals cannot be rewritten. Offer an owner picker when recognition is uncertain. Revalidate the selected element on each run. Never choose the first approximate match or keep submitting because the first wait expired.

The exercise proves only these browser interactions on this local markup. No actual portal, remote response, Vellore deployment, field classifier, storage protection, desktop session or machine sign-in was exercised. The user experience should progress through visible teaching and testing before enabling any background attempt.

## Choose the smallest suitable surface

| Surface | Advantage | Cost or limit | Recommended use |
| --- | --- | --- | --- |
| Windows or the user's normal browser | Already familiar. Supports a person making a decision. | NetBruh cannot reliably inspect or clean that session. It can retest the access path. | First interactive handoff. No control of a personal tab. |
| Embedded WebView2 | Native host can show a focused sign-in page. [Evergreen and fixed distributions](https://learn.microsoft.com/en-us/microsoft-edge/webview2/concepts/distribution) have different servicing needs. | A [dedicated data folder](https://learn.microsoft.com/en-us/microsoft-edge/webview2/concepts/user-data-folder) still needs cleanup. [Origin checks](https://learn.microsoft.com/en-us/microsoft-edge/webview2/concepts/security) apply to every host interaction and navigation. A second engine for teaching raises parity costs. | Consider only if the visible experience merits a separate integration. Keep native host capabilities out of portal content. |
| Visible isolated Chromium via Playwright | [Role and label locators](https://playwright.dev/docs/locators), [actionability checks](https://playwright.dev/docs/actionability) and [isolated contexts](https://playwright.dev/docs/browser-contexts) fit teaching and replay on a shared engine. | Requires its own maintained browser, driver, policy checks, storage cleanup and an interactive desktop. | Preferred research route once the user wants field mapping. Keep the controls in a trusted native side panel. |
| Same Chromium, headless | [Modern Chrome shares browser code with its visible mode](https://developer.chrome.com/docs/chromium/headless). A window need not interrupt a user. | The [default shell and the full browser](https://playwright.dev/python/docs/browsers) can have different behavior. Hidden failures need immediate handoff. Headless still uses a full process tree. | Explicit final step per proven profile, after visible tests and independent result checks. |
| Vellore machine connector | Can be designed for boot without a desktop and a different security principal. | Depends on a supported, authorized noninteractive transaction and proof on that deployment. | Use the [separate campus plan](../plan/vellore.md). No desktop recipe or user browser in the system session. |

## Packaging and lifecycle experiment

[Playwright's supported languages](https://playwright.dev/docs/languages) include JavaScript/TypeScript, Python, Java and .NET. Rust is absent from that list. Keep the native worker independent. Compare a signed disposable .NET helper with a Node helper on extraction size, startup with no internet, semantic behavior, disk left behind and update burden. Python was convenient for a repeatable measurement. This does not select the shipping language for the helper.

1. Install one tested runner/browser pair **while online**. Record versions, verify distribution rights and signed integrity, stage updates and retire unsafe pairs. [Playwright browser versions](https://playwright.dev/docs/browsers) are tied to releases. Never require the captive connection to download its own remedy. Prefer the same full Chromium build in both modes. Branded installed browsers are a lab option, subject to enterprise policy and version drift.
2. Launch one owner-scoped process tree with a new profile, explicit sandboxing, no public control port and no access to personal browser state. The [launch option](https://playwright.dev/python/docs/api/class-browsertype) needs a deliberate sandbox decision. If launch is denied or policy cannot be honored, keep the visible manual option. No browser from a service.
3. Use a [new nonpersistent context](https://playwright.dev/python/docs/api/class-browser), exact enrolled destinations, browser TLS checks intact, no saved session export, downloads or arbitrary permissions. Browser cookies and headers [can grant account access](https://playwright.dev/python/docs/auth). Disable traces, HAR, screenshots and debug logs with live values. A new context does not guarantee zero OS artifacts.
4. Restrict navigation and requests before entering values. Block unsupported frames, popups, workers and unapproved dependencies. [Service workers can hide requests from routing](https://playwright.dev/python/docs/network). Routing alone does not isolate a hostile page. A trusted page and its scripts can read the values. Recheck session, binding and site before any interaction. Stop at a challenge.
5. Close the context, browser, transport and entire owned helper. Verify termination and attempt controlled cleanup of its own temporary data. On crash, recover only that owner’s isolated remnants. Keep the attempt spent if any interaction may have happened. Release tests must include cancellation, job termination, crash recovery and a stale helper after a version update.

Measure **no idle helper**, not a theoretical tiny browser. Require no browser or driver descendants after closure, no silent periodic restarts, no saved state outside the approved store, bounded residual cleanup and separate evidence for portal acceptance, Wi-Fi internet and actual work progress.
