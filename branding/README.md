# NETBRUH // Five faces for the tray

[Open the offline comparison board](index.html) from a local checkout. Pick a face with **1–5** or the arrow keys. Switch the background between yellow, black and off-white to compare silhouettes. The lower strip shows the portraits at 16, 24, 32, 48 and 64 pixels.

| [01 · Signal Fade](01-signal-fade.png) | [02 · Hot Head](02-hot-head.png) | [03 · Lag Spike](03-lag-spike.png) | [04 · Dead Zone](04-dead-zone.png) | [05 · After Hours](05-after-hours.png) |
| --- | --- | --- | --- | --- |
| ![Smirking face with a Wi-Fi design shaved into a spiky fade](01-signal-fade.png) | ![Deadpan face with three signal arcs replacing the haircut](02-hot-head.png) | ![Pixel portrait in red glasses with a stepped mohawk](03-lag-spike.png) | ![Grinning profile with three signal arcs swept back from the ear](04-dead-zone.png) | ![Round spectacles with the Wi-Fi mark in a curly fringe](05-after-hours.png) |
| Header and app icon in this build | Compact front view | Arcade treatment | Sticker silhouette | Front-facing alternative |

**Signal Fade** is the working choice. The Wi-Fi cut reads across the header, the glance points at the network name and the two red streaks repeat the slashes in the wordmark. At tray size, the [little pixel face](../src/ui/tray.rs) uses two eyes, a red stud and three bands. It can display a pause mark or turn red when it needs attention.

## Visual rules

| Use | Color | Detail |
| --- | --- | --- |
| Window | `#101012` | One dark field with thin dividers and raised graphite surfaces |
| Network and main action | `#FFE019` | Solid yellow behind black type and the face |
| Accent and warnings | `#FF5047` | Short slashes, earring, destructive confirmation and attention state |
| Text | `#F3F3F2` | Segoe UI for names and controls, Consolas for numbers, italic Arial Black for the wordmark |

Keep names and actions readable first. The slant, halftone and speed stripes live in the header. System high contrast replaces the graphics and custom colors there. Icons have adjacent labels or accessible names.

## Files

The [original prompts](PROMPTS.md) document the five transparent PNGs from the built-in image generator. Only the selected [multi-resolution icon](../assets/NetBruh.ico) goes into each EXE. The original files, board and [Windows screenshot](../docs/product/desktop-preview.jpeg) stay separate.

To try a different portrait in a future local build, run `.\branding\export-icon.ps1 -Source "02-hot-head.png"` from the project root, then rebuild. Run the exporter without arguments to restore Signal Fade. The dedicated tray mark is independent.
