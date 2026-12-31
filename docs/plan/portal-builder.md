# Teach a Wi-Fi sign-in once

[Field and result contract](portal-builder.json) · [What five tools teach us](../research/portal-ux.md) · [Browser study](../research/browser-runtime.md) · [Storage and deletion](../research/local-vault.md) · [Vellore before Windows sign-in](vellore.md)

**Later than v0.1.** The owner can configure an ordinary supported sign-in page for a network without asking NetBruh to ship a site-specific update. Choose the network, show the page once, add as many fields as the form needs, confirm the one finishing action and watch a test. If that reliably restores service, the owner can let NetBruh repeat the interaction. Hidden Chromium is the last step. This is a design and acceptance plan. No real credentials or site configuration belong in this repository.

## What the owner sees

In a fictional residence, **Annex** is connected but its browser sign-in has expired. A phone backup may cost money. The owner wants to restore Annex. One page asks for an ID, a password and a residence. The second visit moves “Residence” above “Password” without changing either control.

1. **Annex → Sign-in → Set up.** The approved saved Wi-Fi profile is preselected. Show the exact network and a separate **Where do you sign in?** row. Offer the known operator site or a site the owner enters and verifies against trusted instructions. A detected address is a suggestion. No credentials yet. If the site is uncertain, offer **Continue yourself**. The Windows sign-in window may already be handling it.
2. **Open with me.** Start an isolated visible browser. The trusted side panel belongs to NetBruh. It shows the expected and actual destinations, the verified network, a clear **Stop**, and any change requiring review. Highlight the chosen form. Never draw permission prompts inside untrusted page content.
3. **Match the fields.** Suggest one row per likely input. Each row shows a number, the page label, purpose, value source and an **Identify on page** button. Owners can start with a blank row, add another, remove it, change purpose or move it. Selecting the page control highlights the corresponding row and vice versa. Keyboard users can navigate the list and hear the label, purpose and position. Edits here change the map. Nothing gets typed on the page yet.
4. **Choose how to finish.** Show the one likely button by its real label and location. With several candidates, highlight each and ask the owner to choose one. A page that submits while typing or uses Enter needs confirmation of that exact behavior. If an action is unclear, allow full manual sign-in. No random clicks. Show the expected result and what NetBruh will independently test.
5. **Review and test once.** Collect the actual values in trusted local controls. Default to **Use once**. **Remember on this PC** reveals the exact file, recipients, limits of protection and deletion controls before consent. The review identifies the network, site, three field purposes, final action and what can happen during entry. No values in summaries. The owner can go back, cancel, or confirm the whole interaction.
6. **Watch the result.** Keep the window visible. Separate **Contacting the sign-in page**, **Site accepted**, **Checking internet on Annex** and **Internet verified**. Where a page says success but access is still uncertain, show the distinction. Offer **Check access again** without a second submission. A rejection, change or unclear response retains context for the person without storing page content.
7. **Choose next time.** Offer **Ask each time**, **Sign in automatically with the window shown**, and eventually **Run in the background**. Preset the first. After one confirmed session show **1 of 2 verified visits**. The proposed qualification is per owner, site and mapping. Wait for a distinct genuine need on a later visit. Never manufacture another submission to earn credit. After the second successful supervised visit, enable the option to opt in. Explain whether the session must be unlocked, when the permission expires, and how to interrupt. Remembering values alone never turns on automatic use.

### A possible review

~~~text
Sign in on Annex                                      Test once
Expected site       access.example.invalid            Confirmed
Page                Residence access                  One form

1  Account ID       Student identifier                Ask me
2  Password         Password                          Remember
3  Residence        Residence                         Remember
   + Add another field

Finish              Click “Done” on Residence access
Success             New signed-in panel, then check Annex
Next time           Ask each time                     Change

This site can read details as they are entered.
We may stop before clicking Done if entry already sends the form.

[Back]                  [Cancel]              [Test with me present]
~~~

With **Ask me** on any required field, automatic modes stay unavailable. Explain which field needs attention. The example domain is fictional and intentionally unusable. The first interactive test is itself a real attempt once values enter the page. **Preview** instead shows a local diagram with field purposes and invented data. It never touches the real form.

## Field 1 through field N

Treat numbering as the user's chosen interaction order. A DOM index is never the binding. Match each row in its expected form, document and step by purpose, accessible label, role and stable attributes. Reject two rows referring to the same control. Require one visible, editable match for every required entry. Show an expected optional row that disappeared as a review item unless the owner already allowed its absence. A newly required field pauses the flow. Never fill hidden, disabled, covered, unrelated or unrecognized fields.

| Purpose | What the user supplies | Behavior |
| --- | --- | --- |
| Identifier, email, room, organization, named text | Exact text or **Ask me** | Preserve spelling, Unicode, leading zeros and whitespace. Do not infer account data from Windows. |
| Password or other reusable secret | A masked value or **Ask me** | Mask the editor and review. Never copy into activity, page diagnostics or a command line. Verify the native password type at use time. A [generic role lookup returned the same result](../research/lab/forms.md) for plain and password controls. A change to plain text requires review. |
| Select or radio choice | One visible option confirmed on the page | Bind meaning **and** option identity. A reordered list is harmless if identity is unique. A different value under the same label needs review. |
| Optional preference | Explicit owner choice where its purpose is known | Leave it untouched by default. No accepting terms, privacy waivers, charges or device displacement on the owner's behalf. |
| One-time code, challenge, new terms, certificate choice, federated sign-in | A person or the operator's standard method | No saving a code or answering a challenge in the background. Pause and let the person finish. |
| Session token or hidden form state | Nothing | Leave it entirely to the live page. Never capture it into the mapping or restore a previous page snapshot. |

Use a repeatable list with **one or more** rows and a tested bound on the complete record, initially 64 KiB serialized before encryption. There is no two- or four-field assumption. Test 1, 2, 3, 8 and 50 small entries, a large multilingual label, an exact size boundary and overflow. Show which entry requires attention. Never truncate or split a secret. Start with one ordinary same-origin form and one finishing action. Later, permit a reviewed sequence of same-site steps only when the earlier step's effect and the next screen can both be identified. Gate a multi-step transaction separately. A new page cannot quietly acquire authority to read the next secret.

### Decide what “Done” means

Prefer a unique native submitter attached to the chosen form. Check the effective destination, method, frame and the specific button's overrides. “Submit”, “Continue”, “Login”, “Done” or the equivalent in another language helps a person recognize it. Text alone is insufficient. Show **Review these two buttons** for ambiguity. Reject reset, cancel, registration, payment or logout controls. Preserve the chosen control's own values and validation.

Support an explicitly learned **Enter in this field** only when browser behavior and the default control are stable. A keyboard hint does not prove the action. For **Completes on entry**, arm the result observer before the first field and expect a transition on the trained final interaction. A change earlier than expected immediately stops further entry. A single approved completion can be a button click, a keystroke or an observed page action. Never issue both Enter and a click. Never enable a disabled button, bypass validation or call a raw submission primitive. See [HTML and browser evidence](../research/form-behavior.md).

## One attempt, several possible outcomes

1. **Establish need.** A fresh sign-in requirement on the approved Wi-Fi path or an explicit owner test can open the review. Rule out an existing authorized session and a concurrent OS or owner flow. A missing internet probe alone is insufficient. Recheck costs and authority. An already usable session needs no values.
2. **Validate first.** Require the current owner and unlocked session, exact witnessed network binding, valid site approval, fresh document, expected controls, endpoint, normal HTTPS validation and an exclusive attempt. A local portal can use an operator-confirmed HTTPS hostname or an exact authenticated IP address. A redirection to a new origin, plain HTTP or unverifiable certificate needs human resolution. No automatic disclosure on an unrecognized, open or Enhanced Open network in the first general trial. A dedicated operator integration is its own decision.
3. **Reserve once.** Use one coordinator per enrolled site, network and account authorization. Prevent overlap with the machine connector, OS login or another session. Persist the attempt before decrypting remembered values or entering a new value into a page. Charge one reservation per genuine authorization incident and at most two per rolling hour, or a stricter operator limit. Use the same budget across UI and background. A refresh, lock, crash, reinstall, network switch or edit cannot itself demonstrate a new incident. Require an actual new expiry after confirmed access or a deliberate reconciliation of the previous result.
4. **Listen before acting.** Record only transient pre-action evidence of the current document, selected form and known result state. Subscribe to navigation, new documents at the same URL, changed status and the approved site's result. Do not persist response text. Recheck bindings and permission before each field. Clear the local value as soon as practical. If entry has already caused a transition, suppress every subsequent action. An observed send blocks a retry even if the response is lost.
5. **Wait for meaning.** For a proposed first trial allow 15 seconds for a usable form, 30 seconds after the first possible effect for a terminal result and one ordinary same-path verification round of up to 12 seconds. Human editing is outside those timers. A 60-second automated session ceiling covers the total. Do not extend it on each spinner or navigation. Qualify those numbers with slow portals. A disallowed redirect, changed binding, denial, logout, lock or challenge interrupts immediately. Leave interactive recovery available.
6. **Finish once.** Verify the new selected-path evidence independently. Use a permitted success-only check when available. If that slot is spent, close the helper, show **Waiting for the next access check** and verify later without refilling. Never wait indefinitely for “all network activity to stop”. Never treat a browser close, a successful HTTP response, a disappeared form or a green icon alone as acceptance.
7. **Close fully.** Stop the owned page, context, browser, driver and runner. Clean the isolated profile. Release the exclusive lease while preserving any unresolved reservation. Reconcile the same incident on restart. Keep the normal watchdog from treating a portal event as a reason to reset hardware.

| What changed after the action | Independent check | What to show and what comes next |
| --- | --- | --- |
| Recognized fresh landing page, same-address reload or new signed-in state in the current page | Current Wi-Fi verified | **Signed in · internet verified**. Count one qualifying supervised visit. Two distinct visits unlock an explicit automation choice. |
| Approved site confirms acceptance | Incomplete, blocked, still captive or delayed | **Signed in · access not verified**. Recheck access only. No new submission. |
| Old success text survived, browser closed or result unknown | Current Wi-Fi verified | **Internet verified · sign-in outcome unknown**. Do not claim credit or enable automatic replay. |
| New rejection, expired credentials or account conflict | Any | Show a safe category and offer **Review details** or **Use another device**. Stop until resolved. |
| Rate limit, fresh terms, extra verification or unexpected second step | Any | Respect the wait or hand off. Expiry of a timer alone does not clear the stop. |
| Timeout after possible entry, crash, changed network or uncertain page | Any | **We may have sent your details. Check access before trying again.** Keep the attempt spent. |
| Different route or usable Ethernet only | Positive elsewhere | Show the actual path. Never certify the Wi-Fi or grant future automatic use. |

The owner can teach a success cue by selecting a stable, non-personal status region on a successful visible run. Prefer an operator status signal where available. Observe the transition from a baseline, exclude banners present before submission, and keep only the necessary protected matching rule. For pages with no stable evidence, keep manual completion even if the internet happens to work afterward. Use short local categories for known errors and provide the visible operator page for detail. No learning from raw HTML archives or real passwords.

## Proposed disclosure before saving

> **Remember on this PC?**
>
> NetBruh will encrypt the details you choose to save, including your user ID and password, using your Windows account. The file will be shown here. NetBruh does not sync it to a NetBruh account.
>
> The sign-in page can read your details as soon as they are entered. Its operator and scripts may process them. A program running as you or someone who controls this PC might also read them. Use **Use once** on a shared PC.
>
> Choose **Show file** to see where this is saved. Choose **Forget this portal** to stop automatic use and remove its saved details. This does not change your password or sign you out of the website.

Show the actual resolved path in the owner’s window, with a masked-by-default preview for screen sharing. The proposed locations are below. If the owner saves only some fields, name the selected purposes accurately in the copy. Do not imply that **Use once** prevents the site, browser, crash handler or operating system from writing its own data.

| Item | Proposed location or control |
| --- | --- |
| Owner’s encrypted form, mappings and selected values | `%LOCALAPPDATA%\NetBruh\Portals\<opaque-id>.nbv`. One record per portal with independently protected contents. |
| Owner’s minimal attempt and revocation journal | `%LOCALAPPDATA%\NetBruh\State\portal-actions.nbj`. No field values, sites, labels or credentials. Deleting history cannot grant a new attempt. |
| Dedicated temporary browser data | An isolated, access-controlled, disposable directory per run. Show the actual location and any cleanup still needed. No personal browser profile, screenshots or exported session state. |
| Separate, optional Vellore boot authorization | `%ProgramData%\NetBruh\Connectors\Vellore\enrollment.nbv`. The connector identity owns it. Show **Forget this PC** and a separate outcome for revocation and server logout. |

**Why encryption.** A hash can check a supplied guess. It cannot give the page the original password. Prefer a revocable grant where supported. Otherwise protect the reusable values with [Windows DPAPI under the current owner](../research/local-vault.md). Do not use a machine-wide key as a shortcut. The owner’s general flow and the service use separate identities, records and grants. Support individual replacement or removal, no implicit cloud fallback, no plaintext export and no promise of perfect secrecy.

**Deletion.** In **Settings → Portal details**, include **Show file**, **Forget this portal** and **Delete all portal details** for this user. First invalidate every pending use and stop the helper. Then remove sealed data and owned temporary copies, including unfinished writes. If the PC is offline, local deletion must still work. Confirm exactly what was deleted, what is pending and whether a site session or separately enrolled machine grant remains. For a separate machine grant, show **Before-sign-in access may still be active** until the connector confirms withdrawal via **Forget this PC**. If deletion fails, keep use disabled and show a retry. Do not silently retrain or switch to a default guess. With NetBruh closed, manually deleting one owner file must make that enrollment unusable at the next launch. Deleting the owner folder affects only the owner. A journal cannot recreate a missing secret. Manual deletion during an operation cannot recall a value already released. File copies outside NetBruh, backups and active site sessions may still exist.

## Stages and proof

| Stage | What becomes possible | Proof required to move on |
| --- | --- | --- |
| 0 · v0.1 | Identify a possible sign-in, hold or try a different approved Wi-Fi with owner confirmation | No portal visits, storage or helper installed |
| 1 · Visible handoff | Open the confirmed page for a person and test access afterward | No competing OS login, no destination guessing, accurate path result |
| 2 · Teach | Map 1..N fields and a specific control, preview locally and change the map | Keyboard-only setup, accessible purpose labels, cancel before entry, no secrets in diagnostics |
| 3 · Test with me present | Confirm the interaction, fill values and let the owner complete it visibly. Then allow one expressly reviewed full run. | Correctly identify the result under real navigation and page updates. No second action on entry-triggered completion or timeout. Forget and replacement work offline. |
| 4 · Automatic, visible | Repeat only the proven interaction on a positive sign-in event, with a per-site switch | Two supervised successful trials on distinct sessions as an initial qualification target, plus controlled denial, layout change, network change and stop tests |
| 5 · Optional headless | Use the same browser build, mapping, permissions and outcome evaluation on demand | Match outcomes on the same synthetic cases and independent authorized sessions. Prove cancellation and teardown. A hidden failure never opens a second attempt. |
| Separate track · Vellore | Reauthenticate with no Windows sign-in | The [machine enrollment proof](vellore.md) must pass independently. Desktop headless mode does not establish this. |

Any change to the origin, required field set, completion semantics, identity, evidence of acceptance or permission disables automatic use until reviewed again. A cosmetic reordering with unambiguous matches may continue. If an update changes browser behavior, fall back to **Ask each time**. Keep manual sign-in and ranked recovery usable without browser installation.

Start with the [32 synthetic form cases](../research/form-behavior.json), [13 storage cases](../research/local-vault.json) and [the interaction scenarios](portal-builder.json). Preserve expected outputs before testing. In a usability pilot, measure time to first verified sign-in, wrong-field suggestions caught before entry, ability to predict recipients, false success, duplicate attempts, recovery without re-entry and ability to find and forget one record. A wrong recipient, unintended action, missing stop or automatic repeat fails that configuration. No live work has been done.
