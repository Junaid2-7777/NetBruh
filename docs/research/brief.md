# Research brief

**Opened 30 December 2026 UTC · NetBruh · Windows desktop**

A laptop is downloading something while its owner is away. When they come back, Windows still shows Wi-Fi bars, the download has stopped, and the phone hotspot that could have helped was sitting next to the laptop. What could a small, always-available application do safely, and how would the owner know what happened?

## Confirmed release boundaries

- **31 December 2026 · Stack decision.** The owner selected Rust for NetBruh and Windows as the sole development platform for now. Retain the earlier language comparison as evidence. No second implementation is required.

- **v0.1** handles prioritized Wi-Fi reconnection, including loss of useful internet with Wi-Fi still connected. No portal login or credentials in this release.
- **The v0.x line** must deliver the [confirmed dorm watchdog](watchdog.md) and authorized VIT Vellore hostel sign-in using the enrolled owner’s authorization, even after reboot before Windows sign-in. The project owner confirmed special VIT permission and identified older public documents as outdated.
- After v0.1, support general per-network sign-in recipes. Owners map one to N fields, confirm a detected submit control, test the result visibly, then optionally automate in an on-demand headless Chromium session. Explain local encrypted storage, its exact path, deletion and limits. The goal is broader than one curated campus integration.
- Plan beyond the beta as well. Keep ambitious ideas separate from what the first build must demonstrate.

## Questions to settle before choosing the design

1. How much of the job does Windows already do? Which other tools handle outages, preferred networks, captive portals or unattended recovery? Find the closest substitutes, including small open-source projects.
2. Where do people get stuck? Look for evidence of both missed reconnects and unwanted switching. Read actual video captions, support guides and public conversations. Distinguish anecdotes, repeatable symptoms and documented mechanisms.
3. What can a desktop application know about nearby networks, saved profiles, prior use and internet access? Which information depends on user consent or might come from a different adapter?
4. Can the owner change a private recovery order while a connection is pending? What happens to Windows preferences, intentionally disconnected networks, metered hotspots, open Wi-Fi and a healthy fallback?
5. Which sign-in pages can be identified, opened or automated with permission? What must happen to credentials on a mismatched site, a changed form, a locked desktop or a failed login?
6. What, if anything, should happen after 15 minutes? Separate the router, the PC's adapter, internet service and the app's own check.
7. How do C, C++ and Rust compare for a resident Windows utility? Compare with other credible delivery choices. Separate language overhead from scanning, wakeups, UI and network traffic.
8. What evidence would justify shipping, changing the defaults or dropping a feature?

## How to read the findings

- **Platform contract** comes from API, protocol or operating system documentation. A standard can describe an option without showing that Windows or a particular campus provides it.
- **Product behavior** is usually a vendor or maintainer's description. Credit what it says, mark gaps as unknown and separate source review from use on a device.
- **Reported experience** is a public post, support question, issue, guide or demonstration. It can motivate a test. It cannot establish market size, prevalence or a universal fix.
- **Local result** needs the measurement method, scope and limitations. No private network inventory, passwords, live portal submissions, driver changes or router experiments belong in this study.
- **Proposal** means a design choice or threshold to validate. Implementation details such as packaging, trial budgets and escalation defaults remain open to evidence within the confirmed Windows and Rust scope.

Start with research. Keep the original ideas, alternatives and grounds for decisions traceable through the plan. This stage ends with documents and reproducible research material, with no product installed or released.
