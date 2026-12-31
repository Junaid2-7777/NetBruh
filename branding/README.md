# NetBruh visual identity

One grin, two silhouettes. The portrait suits a wide strip of yellow. The compact face keeps the Wi-Fi signal clear on a crowded taskbar.

| [In-app portrait](NetBruh-portrait.png) | [Windows icon](NetBruh-compact.png) |
| --- | --- |
| <img src="NetBruh-portrait.png" width="320" alt="Laughing profile with lightning shades, three swept Wi-Fi bands in his hair and a red J earring"> | <img src="NetBruh-compact.png" width="240" alt="Front-facing grin and red lightning shades below three large signal arcs and a red dot"> |
| Launch animation, Overview, setup, About and large-format artwork | EXE file, taskbar, notification area and hidden icons |

[See the desktop](../docs/product/desktop-preview.jpeg) · [Watch the launch animation](../docs/product/desktop-launch.gif) · [Compare the designs](index.html)

## Using the artwork

- Keep the three yellow cutouts in the outer sweep of the hair and the red dot above the ear. The small red **J** hangs from the earlobe. Keep that area clear of background stripes.
- Let the three thick arcs take the upper half of the Windows icon. In the tray, the tooltip describes recovery status and the menu offers the available actions. The silhouette stays clear at small sizes.
- On launch, the [native renderer](../src/ui/intro.rs) starts with the portrait in dark ink. Three short bursts reveal the signal from the ear outward. If the portrait geometry changes, align the band masks to the new master before rebuilding.

| Element | Color | Use |
| --- | --- | --- |
| Background | `#0E0E11` | Window canvas |
| Sidebar and panels | `#151518` and `#1C1C21` | Navigation, lists and grouped actions |
| Signal yellow | `#FFE019` | Portrait strip, selection, focus and primary actions |
| Red | `#FF5047` | Wordmark slashes, warnings and destructive confirmations |
| Text | `#F5F5F4` | Segoe UI for controls, Consolas for numbers, italic Arial Black for the wordmark |

## Windows resources

The [icon](../assets/NetBruh.ico) contains 16, 20, 24, 28, 32, 40, 48, 64, 96, 128 and 256 px frames. The [portrait](../assets/portrait.png) is a single 480 px PNG. Together they total 77,771 bytes. The source images, gallery, GIF and screenshots stay outside the executables.

Both resources are checked in. To regenerate them after an artwork change, run `.\branding\export-icon.ps1` at the project root and then rebuild. This optional step uses Node and installs `sharp@0.34.5` under the ignored `target\icons` folder if needed. Normal Rust builds and the Windows apps have no Node dependency.

## Original proposals

The [offline comparison board](index.html) opens with the current pair. Press **0** to return to it, **1–5** to select a study or use the arrow keys. The background buttons compare silhouettes on yellow, black and off-white. The lower strip previews icon sizes. The [artwork notes](PROMPTS.md) record the original studies and the two edits.

| [01 · Signal Fade](01-signal-fade.png) | [02 · Hot Head](02-hot-head.png) | [03 · Lag Spike](03-lag-spike.png) | [04 · Dead Zone](04-dead-zone.png) | [05 · After Hours](05-after-hours.png) |
| --- | --- | --- | --- | --- |
| ![Smirking face with a Wi-Fi design shaved into a spiky fade](01-signal-fade.png) | ![Deadpan face with three signal arcs replacing the haircut](02-hot-head.png) | ![Pixel portrait in red glasses with a stepped mohawk](03-lag-spike.png) | ![Grinning profile with three signal arcs swept back from the ear](04-dead-zone.png) | ![Round spectacles with the Wi-Fi mark in a curly fringe](05-after-hours.png) |
| Shaved fade | Compact front view | Arcade treatment | Sticker silhouette | Front-facing alternative |
