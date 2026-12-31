# NetBruh visual identity

The two official names are **Big NetBruh Head** and **Small NetBruh Head**. Use these names in design notes, screenshots and asset requests. They describe which drawing to use, independent of the exported pixel size.

| [Big NetBruh Head](NetBruh-portrait.png) | [Small NetBruh Head](NetBruh-compact.png) |
| --- | --- |
| <img src="NetBruh-portrait.png" width="320" alt="Laughing profile with lightning shades, three swept Wi-Fi bands in his hair and a red J earring"> | <img src="NetBruh-compact.png" width="240" alt="Front-facing grin and red lightning shades below three large signal arcs and a red dot"> |
| Launch animation, Overview, setup, About and large-format artwork | Sidebar, EXE file, taskbar, notification area and hidden-icons flyout |

[See the desktop](../docs/product/desktop-preview.png) · [Watch the launch animation](../docs/product/desktop-launch.gif) · [Compare the designs](index.html)

## Using the artwork

- Keep the three yellow cutouts in the outer sweep of the hair and the red dot above the ear. The small red **J** hangs from the earlobe. Keep that area clear of background stripes.
- Give the signal the top three fifths of the Small NetBruh Head. The face keeps the lightning shades and grin. The [tray code](../src/ui/tray.rs) uses this same head while recovery is on, paused or waiting for attention. Keep state information in the tooltip and menu. The grey pixel face with red pause bars is retired.
- The sidebar toggle uses the [Small NetBruh Head alone](../docs/product/desktop-collapsed.png) when collapsed. Opening it reveals **NetBruh** beside the fixed head and the build number beneath the name. Use the name without a trailing symbol. The two slashes are retired.
- On launch, the [native renderer](../src/ui/intro.rs) starts with the portrait in dark ink. Three short bursts reveal the signal from the ear outward. If the portrait geometry changes, align the band masks to the new master before rebuilding.

| Element | Color | Use |
| --- | --- | --- |
| Background | `#0E0E11` | Window canvas |
| Sidebar and panels | `#151518` and `#1C1C21` | Navigation, lists and grouped actions |
| Signal yellow | `#FFE019` | Portrait strip, selection, focus and primary actions |
| Red | `#FF5047` | J earring, reflections, warnings and destructive confirmations |
| Text | `#F5F5F4` | Segoe UI for controls, Consolas for numbers, italic Arial Black for the wordmark |

## Windows resources

The [Windows icon](../assets/NetBruh.ico) includes 16, 20, 24, 28, 32, 40, 48, 64, 96, 128 and 256 px frames. The seven frames through 48 px are 32-bit Windows bitmaps with alpha. The four larger frames use PNG. This lets Windows load the common tray and taskbar sizes directly.

The [480 px portrait](../assets/portrait.png) supplies the pixels for [one embedded copy](../assets/portrait.rle). The [exporter](export-icon.mjs) packs runs of color indices with a dictionary and four-bit codes. The [renderer](../src/ui/portrait.rs) blends its 64 palette entries with the four background colors and draws from a temporary 225 KiB bitmap. Keep these colors in sync when changing the header. The ICO occupies 57,047 bytes and the packed portrait 30,022 bytes. Only the compiled resources go into the executables.

The UI uses 33 [Lucide](https://lucide.dev/guide/static) glyphs for navigation, search, actions, signal levels and status. The process loads a [10,332-byte subset](../assets/lucide.ttf) while the window is visible and falls back to Windows symbols if private fonts are unavailable. The [license](../assets/lucide-license.txt) is embedded in both EXEs. The title bar uses Windows [Segoe MDL2 Assets](https://learn.microsoft.com/en-us/windows/apps/design/iconography/segoe-ui-symbol-font) for minimize, maximize, restore and close. The unit marks in the CPU and RAM meters, corner cuts and printed dots have separate drawing code.

### Updating the assets

Both exporters are optional. Run them from the repository root after changing the relevant sources, then rebuild.

- `.\branding\export-icon.ps1` uses Node and `sharp@0.34.5` in the ignored `target\icons` folder.
- `.\branding\export-glyphs.ps1` uses npm and FontTools’ `pyftsubset`. It checks the glyph names and code points in [icons.rs](../src/ui/icons.rs) against `lucide-static@1.98.0` before writing the subset and license.

Ordinary Rust builds use the checked-in resources. The apps need neither exporter at runtime.

## Original proposals

The [offline comparison board](index.html) opens with the current pair. Press **0** to return to it, **1–5** to select a study or use the arrow keys. The background buttons compare silhouettes on yellow, black and off-white. The lower strip previews icon sizes. The [artwork notes](PROMPTS.md) record the original studies and the selected edits.

| [01 · Signal Fade](01-signal-fade.png) | [02 · Hot Head](02-hot-head.png) | [03 · Lag Spike](03-lag-spike.png) | [04 · Dead Zone](04-dead-zone.png) | [05 · After Hours](05-after-hours.png) |
| --- | --- | --- | --- | --- |
| ![Smirking face with a Wi-Fi design shaved into a spiky fade](01-signal-fade.png) | ![Deadpan face with three signal arcs replacing the haircut](02-hot-head.png) | ![Pixel portrait in red glasses with a stepped mohawk](03-lag-spike.png) | ![Grinning profile with three signal arcs swept back from the ear](04-dead-zone.png) | ![Round spectacles with the Wi-Fi mark in a curly fringe](05-after-hours.png) |
| Shaved fade | Compact front view | Arcade treatment | Sticker silhouette | Front-facing alternative |
