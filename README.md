# NetBruh

A small Windows tray app that tries your approved Wi-Fi networks in order when a connection fails. Windows keeps the passwords. You choose the backups, the order and when recovery is allowed.

**0.1.4** · Rust and Win32 · Windows x64 · Unsigned development build

[Windows guide](docs/desktop.md) · [Performance audit](docs/optimization.md) · [Launch animation](docs/product/desktop-launch.gif) · [Fullscreen](docs/product/desktop-fullscreen.png) · [Mascots](branding/README.md) · [Research and plans](docs/README.md)

![Offline preview with sample meter readings. Cedar is connected, Annex is ready and the other two backups need permission.](docs/product/desktop-preview.png)

## Explore without changing Wi-Fi

Open **`NetBruh-Preview.exe`** from your build folder. It uses fictional networks in memory and has no Wi-Fi worker. Closing the preview discards sample changes.

- Select **Offline preview** in the title bar for [first launch](docs/product/desktop-setup.png), an empty order, a dropped connection, a sign-in prompt or unavailable location access.
- Open [Recovery order](docs/product/desktop-order.png). Drag a row by its name or grip, use its arrows or press **Ctrl + ↑ / ↓**. The row follows the pointer and its neighbors slide aside. **Save order** applies your changes to the sample.
- Choose [Other saved profiles](docs/product/desktop-profiles.png) or press **Ctrl + F** in Recovery order. Search by name, scroll with the wheel or drag the yellow scrollbar. **Esc** clears a search.
- Open **Outage preview** to see which backup qualifies next. Each skipped choice shows its reason.
- In **Settings → Sample Wi-Fi settings**, change the fictional connection. **History** has a redacted clipboard preview.

Click the **Small NetBruh Head** or press **Ctrl + B** to switch between the [head alone](docs/product/desktop-collapsed.png) and the head beside **NetBruh**. Hover over an icon for its [section name](docs/product/desktop-tooltip.png). **F11** and **Alt + Enter** fill the available desktop while leaving room for the Windows taskbar. Both display options are also in **Settings**.

The version sits below the name in the expanded sidebar. At the bottom, the [CPU and RAM meters](docs/desktop.md#sidebar-and-windows-icons) show NetBruh’s own usage. All ten slashes light up at **2% CPU** or **1% RAM**. The numbers keep showing actual usage above those levels.

Three Wi-Fi bands light up in the **Big NetBruh Head** on first open. **Esc** skips the intro. The **Small NetBruh Head** identifies the app in Explorer, the taskbar and the hidden-icons panel.

## The live build

**`NetBruh.exe` can change the active connection once you authorize recovery.** First setup offers startup at sign-in. Recovery starts off for a new owner. The default mode handles link loss. Optional internet checks require two authorized HTTPS echo services and successful setup on each approved network. No check destinations are bundled.

Closing the live window leaves the tray running. **Pause recovery** stops new requests. **Exit NetBruh** ends the session. Windows may complete a request it already accepted.

The [v0.1.4 audit](docs/optimization.md) covers offline rendering, memory use and the limits of the measurements. Only the isolated preview was opened. Live recovery and startup remain unverified. [v0.1.4](https://github.com/Junaid2-7777/NetBruh/tree/v0.1.4) and [earlier tags](https://github.com/Junaid2-7777/NetBruh/tags) mark source snapshots. No installer or signed build has been distributed.

## Build locally

Install Rust for `x86_64-pc-windows-msvc`, the Visual C++ build tools and the Windows SDK. The [build script](build-dev.ps1) compiles both programs and copies them into the ignored `dist` folder without launching either one.

~~~powershell
.\build-dev.ps1
~~~

With cached dependencies, add `-Offline`. To keep a running build in place, choose another output folder.

~~~powershell
.\build-dev.ps1 -Offline -OutputDirectory dist\v0.1.4
~~~

A plain `cargo run` opens the isolated preview. To compile without copying, use `cargo build --locked --profile compact`. See [implementation and limits](docs/desktop.md) before using the live executable.

[MIT license](LICENSE) · [Lucide icon license](assets/lucide-license.txt)
