# NetBruh

A small Windows tray app that tries your approved Wi-Fi networks in order when a connection fails. Windows keeps the passwords. You choose the backups, the order and when recovery is allowed.

**0.1.3** · Rust and Win32 · Windows x64 · Unsigned development build

[Windows guide](docs/desktop.md) · [Launch animation](docs/product/desktop-launch.gif) · [Fullscreen](docs/product/desktop-fullscreen.jpeg) · [Mascots](branding/README.md) · [Research and plans](docs/README.md)

![NetBruh running with fictional data. Cedar is connected, Annex is ready and the other two backups need permission.](docs/product/desktop-preview.jpeg)

## Explore without changing Wi-Fi

Open **`NetBruh-Preview.exe`** from your build folder. It uses fictional networks in memory and has no Wi-Fi worker. Closing the preview discards sample changes.

- Select **Offline preview** in the title bar for [first launch](docs/product/desktop-setup.jpeg), an empty order, a dropped connection, a sign-in prompt or unavailable location access.
- Open [Recovery order](docs/product/desktop-order.jpeg). Drag a row by its name or grip, use its arrows or press **Ctrl + ↑ / ↓**. The row follows the pointer and its neighbors slide aside. **Save order** applies your changes to the sample.
- Choose [Other saved profiles](docs/product/desktop-profiles.jpeg) or press **Ctrl + F** in Recovery order. Search by name, scroll with the wheel or drag the yellow scrollbar. **Esc** clears a search.
- Open **Outage preview** to see which backup qualifies next. Each skipped choice shows its reason.
- In **Settings → Sample Wi-Fi settings**, change the fictional connection. **History** has a redacted clipboard preview.

Click the **NetBruh logo** or press **Ctrl + B** to collapse or expand the sidebar. Hover over an icon for its [section name](docs/product/desktop-tooltip.jpeg). **F11** and **Alt + Enter** fill the available desktop while leaving room for the Windows taskbar. Both display options are also in **Settings**.

The expanded sidebar shows the version below the wordmark. At the bottom, the [CPU and RAM meters](docs/desktop.md#sidebar-and-windows-icons) show NetBruh’s own usage. All ten slashes light up at **2% CPU** or **1% RAM**. The numbers keep showing actual usage above those levels.

Three Wi-Fi bands light up in the **Big NetBruh Head** on first open. **Esc** skips the intro. The **Small NetBruh Head** identifies the app in Explorer, the taskbar and the hidden-icons panel.

## The live build

**`NetBruh.exe` can change the active connection once you authorize recovery.** First setup offers startup at sign-in. Recovery starts off for a new owner. The default mode handles link loss. Optional internet checks require two authorized HTTPS echo services and successful setup on each approved network. No check destinations are bundled.

Closing the live window leaves the tray running. **Pause recovery** stops new requests. **Exit NetBruh** ends the session. Windows may complete a request it already accepted.

Only the isolated preview was used for visual review. The [earlier memory comparison](docs/desktop.md#preview-memory) covers v0.1.1 and v0.1.2. Live wireless behavior, startup, checks, resource use and device compatibility await verification. [v0.1.1](https://github.com/Junaid2-7777/NetBruh/tree/v0.1.1), [v0.1.2](https://github.com/Junaid2-7777/NetBruh/tree/v0.1.2) and [v0.1.3](https://github.com/Junaid2-7777/NetBruh/tree/v0.1.3) are source snapshots. No installer or signed build has been distributed.

## Build locally

Install Rust for `x86_64-pc-windows-msvc`, the Visual C++ build tools and the Windows SDK. The [build script](build-dev.ps1) compiles both programs and copies them into the ignored `dist` folder without launching either one.

~~~powershell
.\build-dev.ps1
~~~

With cached dependencies, add `-Offline`. To keep a running build in place, choose another output folder.

~~~powershell
.\build-dev.ps1 -Offline -OutputDirectory dist\desktop
~~~

A plain `cargo run` opens the isolated preview. To compile without copying, use `cargo build --locked --profile compact`. See [implementation and limits](docs/desktop.md) before using the live executable.

[MIT license](LICENSE) · [Lucide icon license](assets/lucide-license.txt)
