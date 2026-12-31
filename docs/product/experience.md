# What the owner sees

[Product choices](concept.md) · [Interaction states](states.json) · [v0.1 rules](../plan/recovery.md)

The tray should answer three questions in order. **Am I online? What will happen if this fails? How do I stop it?** Keep the first window small enough to read next to a download. Open detailed settings only when the owner asks.

## First run · from install to a useful list

| Step | Visible choice | Result |
| --- | --- | --- |
| Install | **Start NetBruh when I sign in** is checked and easy to turn off. | A per-user installation opens once. No account, admin prompt, portal credential or remote monitoring. |
| Select Wi-Fi | Show the selected physical adapter. If Windows requires location permission, explain that it protects nearby network information. Offer **Open Windows settings** and **Continue without nearby access**. | A denied permission leaves a readable explanation and limited status. No repeated prompts or silent settings changes. |
| Check access | Explain the two test destinations, what they see, the 120-second schedule and consent. Offer **Check internet access** or **Link loss only**. | Verify both controls on each network while joined. A never-calibrated backup is skipped in verified mode. An unsupported path is labeled accurately. |
| Add current | **Add current Wi-Fi** displays the saved profile and observed security. A first run with no current connection offers **Connect in Windows**. | With consent, witness and test both destinations on this visit. Ask before adding the row. Never request a Wi-Fi password. |
| Pick backups | Other saved entries show **Ready to approve** or **Join once in Windows**. Each approved row shows type, cost, last observation and any blocker. | All choices, including open networks, need prior use and a saved profile. A missing backup stays in its position. |
| Preview | **Preview an outage** runs the current policy on a snapshot. | The owner can see why a stronger paid or open network would be skipped. No live network action. |
| Arm | **Turn on recovery** summarizes allowed connections, interruptions, metered exceptions, how to stop and coverage while awake. | No implied authority to use an unknown network. Explicitly disclose the optional policies for starting disconnected and unexplained drops. |

On **Turn on recovery**, show the number of ready backups and when each needs a fresh test. Offer **Retest while connected** seven days before the last tested backup expires. If it expires, show **No tested backup**. The owner can rejoin through Windows for a guided test or deliberately re-arm in link-only mode. Never interrupt the current network to refresh old evidence. **Forget approval** is available offline. Explain that a same-name replacement while NetBruh was closed can look identical to a trusted entry.

With only one entry, use **Reconnect to Cedar when it returns**. With no eligible entries, use **Nothing to try yet** and the most useful next action. Always show **Needs a test while connected** on uncalibrated choices in verified mode. A new owner should not need to know what an SSID, DHCP lease or network metric is.

## The ordinary day

A fictional snapshot follows. The nearby and saved counts overlap. In this example the two open choices include one saved guest entry, while one unsaved open choice is blocked. Three distinct choices can be tried. A fourth queue entry is currently away.

~~~text
NetBruh                                       Pause
Cedar
Internet verified · checked 32 seconds ago
Recovery on while this PC is awake and signed in

7 nearby    3 saved here    2 open    3 can try

Recovery order                               Edit
1  Cedar           Connected
2  Annex           Ready
3  My phone        Out of range · metered
4  Guest           Open Wi-Fi off

If Cedar fails, try Annex.
[Preview an outage]                [History]
~~~

Counts and rows must agree. For this example Cedar, Annex and Guest are saved, and Guest is also open. The fourth distinct choice, an unsaved open network, is blocked by Windows. That leaves Cedar, Annex and Guest manually tryable, one currently approved backup, and My phone outside the nearby count.

**Controls.** A standard tray click opens status. The shortcut menu offers Open, Pause or Resume, Recovery order, History and Exit NetBruh. **Exit** in basic mode ends coverage until relaunched. Closing the window leaves the tray running by default. **Exit when I close NetBruh** makes the close button and **Alt + F4** end the session. Start menu launch restores a missing window without a second worker. Later, **Close tray** and **Stop machine recovery** are explicitly different.

## Reordering without surprises

Drag a row or use its Move up and Move down buttons. Keyboard focus follows the moved entry and announces “Annex, position 1 of 4”. In Edit, show an unsaved draft and a live preview. Save commits one revision. Cancel preserves the prior order. Disabling an entry or pausing is immediate and cannot be undone by saving a stale draft. A revision conflict reloads and explains it.

If someone moves Annex above a healthy Cedar, show **Annex will be tried first next time. Cedar stays connected.** A user who wants to switch now can do it in Windows. If the owner removes a row during a pending attempt, show **Removed from future attempts. Windows may still finish connecting.** Do not conceal a late connection or claim credit for one Windows made itself.

“Allow open Wi-Fi” only unlocks approval for saved, previously used entries. It should read **Open networks can be impersonated. Choose each one separately.** Label encrypted, unauthenticated Enhanced Open distinctly. The metered setting separately explains that the whole PC can use data. Changing cost or disabling one of those permissions removes future eligibility immediately.

## Tell the owner what changed

| Situation | Tray text | Next action |
| --- | --- | --- |
| Checking after a join | **Wi-Fi connected · checking internet** | Show time until the next permitted check. |
| A scheduled round is inconclusive | **Couldn't verify this connection** | Show whether the path, an endpoint, a proxy or a permission prevented the check. |
| Both checks failed once | **Internet may be unavailable** | Show the scheduled confirmation time and Cancel. Preserve the association. |
| Windows might recover unaided | **Waiting for Windows to reconnect** | Show the grace period, then the next eligible name. Pause is always reachable. |
| Link still down | **Trying Annex · 2 of 4** | Show skipped reasons in the expanded view. No repeated toast. |
| Captive indication in v0.1 | **Sign-in may be required** | Offer Wi-Fi settings and **Try Annex now** if that is the next eligible backup. Never open or fill a portal. |
| Uncertain internet, including resolver failure | **Couldn't verify this connection** | Show the missing evidence. Offer the same one-shot named choice only when the uncertainty is the sole hold. A revised target needs a fresh click. |
| Working fallback | **Using Annex · internet verified** | Stay put. If it is a paid connection, show the cost prominently. |
| Empty list or all entries blocked | **No approved backup available** | Explain each skip, the next eligible retry and how to change the decision. |
| OS chose an unlisted profile | **Windows connected outside your order** | Observe only. Do not bring the owner back to the queue by force. |
| Owner deliberately disconnects | **Recovery paused** | Show Resume and the reason. Explicit radio off always wins. |
| Unattended service cannot authenticate at boot | **Hostel access needs you** | Later v0.x only. Explain the hold, offer safe re-enrollment and show whether a backup was usable. |

Keep interruptions scarce. One notification for a verified switch or a consequential issue, then update the existing incident. Summarize multiple failures when the owner returns. Keep network names off the lock screen and shared notification surfaces. A useful icon can indicate active, checking, paused or needs attention. Always provide accompanying text. Do not use an internet globe or a green light to imply an application survived.

## A useful incident history

The local owner may see display names resolved from the current private list. History stores rank and role, so a renamed or removed identity must become **Former choice** when it cannot be resolved safely. A shared copy omits names entirely. The following is an invented, redacted incident. Each row reports an observation, not a guessed cause.

| Elapsed | Evidence |
| --- | --- |
| 00:00 | Choice 1 still associated. Two permitted checks timed out on that Wi-Fi path. |
| 02:00 | Second complete negative round. No conflicting connection. Trial permitted. |
| 02:01 | Choice 2 within policy. Request sent. |
| 02:05 | Windows confirmed choice 2. |
| 02:09 | Internet control answered on choice 2. Original transfer status unknown. |

If the initial outage time is uncertain, say **First noticed**. An incident detected at 03:12 did not necessarily begin at 03:12. Keep the last seven days or 256 coarse events, whichever expires first, in the recent view. Store [redacted daily logs](../desktop.md#daily-history) separately in local JSON files of up to 100 logged dates each. Offer **Access all logs** on History and its clear dialog. **Clear today’s history** removes the current local date and keeps earlier days. Preview the redacted copy before sharing. Clearing display history must preserve safety limits, consent revocations and unresolved submissions.

## Later v0.x · check before leaving

Present an honest checklist, with **tested at**, **blocked**, **not yet tested** or **needs a person** on each row. The owner can have a working link with untested cold boot, a successful receiver ping with untested silence delivery, and working remote access with a stalled job. Surface those separately. A deliberate real test that could interrupt service requires an owner-initiated lab workflow and independent recovery access. Normal Preview never disconnects anything.

Vellore adds **Enroll this PC**, **Use another device**, **Resume hostel sign-in**, **Replace authorization** and **Forget this PC**. Show that boot mode may use the authorization before Windows sign-in. Never ask for a Windows password. Stop on uncertain submission or challenge. Only dedicated enrollment can request portal details. Keep them out of the installer, support export and queue editor.

### A dorm with just one computer

Keep the driver-evidence option as the conservative starting point. When the owner approves path-triggered repairs on a dedicated PC, present a choice. **Require a second device on this connection** needs evidence that the other machine can get out through the same uplink. **Try local repair even when the cause is unknown** permits the single-PC case after complete repeated failures and all safety checks. Show the consequence before enabling it.

> If your internet provider goes down, this PC may briefly switch Wi-Fi off and back on and later restart its Wi-Fi device even though the PC is fine. Only enable this if that interruption is acceptable.

Never select the second option automatically when a peer disappears. Keep separate controls for each hardware action and for outside alerts.

## Acceptance beyond the happy path

Test a keyboard-only user, Narrator, high contrast, large text, 200% scaling, very long Unicode display names, two networks rendered identically, invisible control characters, a missing notification area and a restarted shell. Ensure a person can stop recovery in one tray action, name the next attempted network without opening settings and tell a simulation from a measured connection. Test the opposite choice too. Someone who wants the Wi-Fi left alone must be able to do so.

## After v0.1 · Teach a sign-in page

Choose an approved Wi-Fi and open **Sign-in → Set up**. Confirm the actual site independently. Review the proposed fields or add your own and match them to the live page. The order belongs to you. A field may move on the site without becoming a different field. Confirm which action finishes the page. Preview stays offline. **Test with me present** uses the real site after review.

Start with **Use once**. **Remember on this PC** explains the file location and access limits before anything is saved. Show **Site accepted** and **Internet verified** separately. Saving values, assigning the completion control and enabling future automatic runs are three different decisions. If the page changes, ask for a review. Background mode is earned through visible success on the same site. The desktop flow stops on lock.

**Settings → Portal details** offers **Show file**, **Forget this portal** and **Delete all portal details** for the active owner. Surface boot authorization separately with **Forget this PC**. Show **Before-sign-in access may still be active** until confirmed withdrawn. See the [review screen and disclosure](../plan/portal-builder.md), [form evidence](../research/form-behavior.md) and [local protection limits](../research/local-vault.md).
