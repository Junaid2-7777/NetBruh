# What it takes to teach a portal

[Comparison records](portal-ux.json) · [Browser behavior](form-behavior.md) · [Broader market](products.md) · Reviewed 31 December 2026 UTC

The strongest precedent for the owner’s **one-to-many field workflow** is Android’s WiFi Web Login. It offers a short form for simple portals and a recorder for complex ones. Its most instructive detail is what happens after deletion. **Deleting a recording can leave automatic sign-in enabled.** NetBruh should show exactly what it will do next when someone removes a mapping.

This comparison concerns the configurable helper **after v0.1**. It separates published instructions from user reports. No products were installed or run, no live portal was visited and no one was contacted. A documented result indicator tells us what a product promises to show. Its accuracy remains untested.

## What product guides describe

### WiFi Web Login · Android

- **First use.** The [guide](https://www.wifiweblogin.com/guide.html) starts from the currently joined network and offers four ordered values. For longer forms the owner can demonstrate a sign-in over multiple pages, watch a step counter, stop recording, inspect a readable list and edit individual steps even when away from that network.
- **Action and outcome.** The guide describes repeating captured choices and clicks and checking internet access. It says repeated unsuccessful recordings can be removed automatically, restoring the ordinary automatic mode. It also describes a manual mode per network. The reviewed guide does not establish how it distinguishes a rejected account from an outage.
- **Storage and removal.** The [product description](https://wifiweblogin.com/index.html) says passwords and steps remain in private storage on the phone, with references to saved credentials. The guide says it skips transient fields and distinguishes recording deletion from switching to manual use. The [privacy notice](https://www.wifiweblogin.com/privacy.html) lists collection of network names, whether login ran and its result by default. The reviewed material does not establish credential erasure when a recording is deleted.
- **Design consequence.** Show a running field count and a readable summary with values hidden. Never turn a recorded payment, new terms or other consent into standing permission. Keep diagnostics off the network by default.

### wifi_login · Windows 11

- **First use.** The [published setup](https://github.com/libook/wifi_login/blob/557071e4fde6fa9c609a3733b96a64e2c3703dae/README.md) starts in the tray. Each network has a name, two account fields, an optional page address and optional descriptions of the two inputs and submit button using CSS selectors. There is a saved-page test mode and a visible debugging option.
- **Action and outcome.** The guide describes WebView2 completing and clicking the form, then reporting a result. It distinguishes testing saved markup from a real connection. A passing rehearsal cannot establish that a remote account was accepted.
- **Storage and removal.** The same guide describes current-user DPAPI protection and confirmed removal of a network configuration. It does not demonstrate secure erasure of every copy or operation before Windows sign-in.
- **Design consequence.** Let an owner point to a field or choose its accessible label. A redesign should lead to a focused review of the changed row, without requiring the owner to understand selectors. Rehearse using synthetic forms.

### Bitwarden · browser extension

- **First use.** The [custom-field guide](https://bitwarden.com/help/auto-fill-custom-fields/) describes naming a field on a saved login to match the page control. A context menu can copy the name. A separate value can serve a third input, or a linked field can refer to the existing username or password. An owner chooses the matching item to fill.
- **Action and outcome.** [Filling on page load](https://bitwarden.com/help/auto-fill-browser/) is off by default. The guide establishes how to populate fields. It offers no test of whether a network has released a device from its captive state.
- **Storage and removal.** Bitwarden describes [encryption before vault storage](https://bitwarden.com/help/what-encryption-is-used/). A [deleted item](https://bitwarden.com/help/managing-items/) remains in trash for 30 days unless permanently deleted earlier. This describes an entire item. It says little about removing one row from a saved interaction.
- **Design consequence.** Make **Use a saved value** and **Add another value** distinct choices. Let the owner identify the destination on the page and see its purpose in the editor. Never require them to transcribe a technical field name.

### 1Password · browser extension

- **First use.** [Save and fill](https://support.1password.com/save-fill-passwords/) describes offering to save a login when a user signs in. It also supports [extra fields on saved items](https://support.1password.com/custom-fields/). The latter documents storage without guaranteeing that an arbitrary portal will accept those fields.
- **Action and outcome.** Choosing a login can submit the form automatically by default. The user can disable that per login or globally. [The vendor acknowledges](https://support.1password.com/browser-autofill-security/) that inconsistent page designs produce unexpected behavior. Even a completed website sign-in leaves network access unverified.
- **Storage and removal.** The vendor describes [encrypted storage and sync](https://support.1password.com/1password-security/). [Archive](https://support.1password.com/archive-delete-items/) retains an item and suppresses fill suggestions. Deletion permits recovery for 30 days unless the user chooses permanent removal sooner.
- **Design consequence.** Make approval for a supervised attempt distinct from approval to repeat it later. At the point of choice, say whether selecting an item can advance the page.

### Wi-Fi Login · iPhone and iPad

The [developer’s App Store description](https://apps.apple.com/us/app/wi-fi-login/id1372426307) offers a simpler alternative. Someone already on Wi-Fi can check access, resolve a sign-in prompt and receive background alerts on supported networks. The listing leaves the exact submission action, reusable field mapping, local credential storage and deletion unspecified. Its developer-supplied privacy label lists crash diagnostics and carries Apple’s verification caveat. Treat assisted sign-in and background notification as two independently testable features.

## What people reported

These are individual reports from support forums and storefronts. Their products, versions and operating systems differ. Storefront reviews can rotate, so dates identify the observations. No case estimates a failure rate, demonstrates current behavior or establishes demand for a Windows product.

| Public report | Experience and resolution | Question for NetBruh |
| --- | --- | --- |
| [WiFi Web Login, Google Play](https://play.google.com/store/apps/details?id=com.androidyou.wifiloginnew) · 17 March 2020 | Repeated session expiry made automatic reconnection useful. The reviewer also used another app to enable Wi-Fi. The contribution of each app and use of the current recorder are unknown. | Can an owner tell a lost radio link from an expired sign-in? |
| [Bitwarden, missing field identifier](https://community.bitwarden.com/t/custom-field-problem/36819/) · 8 January 2022 | Two fields worked. A separate third field lacked a usable name. The reporter confirmed a workaround using a separate saved item for the other page. | Can someone see where a second stage begins and leave an ambiguous field manual? |
| [Bitwarden, three-field form](https://community.bitwarden.com/t/how-to-autofill-3-fields/48730/) · 12–13 January 2023 | A Chrome user created a custom field, then reported incorrect filling and a 24-hour lockout during follow-up attempts. A participant reported success with a suggested mapping. The original reporter still had trouble the next day. The cause is unresolved. | Can an owner check the mapping with values hidden and stop after one uncertain attempt? |
| [Wi-Fi Login, App Store](https://apps.apple.com/us/app/wi-fi-login/id1372426307) · 28 July 2023 | The reviewer found sign-in quicker but did not receive expected alerts. The developer suggested reopening the app on 30 July. No fix was confirmed in that exchange. | If alerts never arrive, can someone still find out what happened? |
| [1Password, automatic submission](https://www.1password.community/1password-at-home-31/autofill-now-immediately-submits-enters-feature-becomes-bug-14266) · 26 June 2024 | A Brave user on macOS lost the opportunity to review a choice on a later screen. Support explained how to disable automatic submission. The exchange gives no reason to assume every later screen will remain predictable. | Can the owner predict whether the next action fills, advances, or asks for review? |

## A practical comparison to run next

Use fictional screens, isolated dummy values and an approved test profile. Compare a simple assisted sign-in prompt against an editable field list. Alternate which one people see first. Give them the same initial sign-in, returning visit, changed page and request to stop future use. Let them explain what each screen will do before acting. Record completion, elapsed time, corrections, requests for help and incorrect predictions as counts or durations. Collect no page contents, field values, network names or screenshots.

| Case | Give the owner this situation | What a safe, understandable design should do |
| --- | --- | --- |
| R1 | A form grows from one to three to five fields. Two use an existing value. | Let the owner add, move and remove rows by keyboard or pointer. Show which rows share a value. Require review of the complete mapping before the first entry. |
| R2 | A later page has an unnamed input or the same label twice. | Identify which stage needs attention. Keep it manual if the intended destination remains ambiguous. Retain unaffected rows for supervised review. |
| R3 | A returning visit adds a choice about future use of the device. | Stop before entry on the changed stage. Show what changed. Never accept a new choice automatically. |
| R4 | The page times out after an action. The app then restarts. | Keep automatic use paused. Explain that the previous action may have succeeded. A new visit or restart must never authorize another submission. |
| R5 | Show a lost link, an expired session and an accepted session whose internet check still fails. Suppress the alert. | The owner can distinguish all three from the local activity view and find a manual next step. Report website acceptance and same-path internet access separately. |
| R6 | The owner pauses, then forgets the interaction while another visit is pending. | Cancel pending work. Pause retains the plan. Forget removes it, revokes automatic use and shows what local data remains. No fallback sign-in can occur. Explain that removing local data cannot revoke an existing server session. |

For a later headless runner, repeat the same cases and require the same visible explanations in the tray. The [browser test matrix](form-behavior.json) covers technical behavior separately. A general mapping never authorizes [pre-sign-in use](vellore.md).

**Decision rule.** If assisted sign-in handles the actual recurring problem as well, keep the simpler path for those owners. Advance unattended use only when it saves repeat intervention and people can predict what the next visit will do. A mistaken disclosure, unnoticed change of consent, duplicate submission or automatic use after removal blocks that flow until corrected. These are proposed tests and decisions. No study has been run.
