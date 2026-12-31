# NetBruh

A small Windows tray app that tries your approved Wi-Fi networks in order when a connection fails. Windows keeps the passwords. You choose the backups, the order and when recovery is allowed.

**0.1.0-dev** · Rust and Win32 · Windows x64 · Unsigned development build

[Windows guide](docs/desktop.md) · [Launch animation](docs/product/desktop-launch.gif) · [Fullscreen](docs/product/desktop-fullscreen.jpeg) · [Mascots](branding/README.md) · [Research and plans](docs/README.md)

![NetBruh running with fictional data. Cedar is connected, Annex is ready and the other two backups need permission.](docs/product/desktop-preview.jpeg)

## Explore without changing Wi-Fi

Open **`NetBruh-Preview.exe`** from your build folder. It uses fictional networks in memory and has no Wi-Fi worker. Closing the preview discards sample changes.

- Select **Offline preview** in the title bar for [first launch](docs/product/desktop-setup.jpeg), an empty order, a dropped connection, a sign-in prompt or unavailable location access.
- Open **Recovery order**. Drag a network, use its arrows or press **Ctrl + ↑ / ↓** on a selected row. Choose **Save order** to apply the change to the sample.
- Open **Outage preview** to see which backup qualifies next. Each skipped choice shows its reason.
- In **Settings → Sample Wi-Fi settings**, change the fictional connection. **History** has a redacted clipboard preview.

Press **Ctrl + B** to collapse the sidebar and **F11** or **Alt + Enter** for fullscreen. Both options are in **Settings**. Click the NetBruh wordmark to replay the three Wi-Fi bands lighting up in the mascot’s hair. **Esc** skips the intro.

## The live build

**`NetBruh.exe` can change the active connection once you authorize recovery.** First setup offers startup at sign-in. Recovery starts off for a new owner. The default mode handles link loss. Optional internet checks require two authorized HTTPS echo services and successful setup on each approved network. No check destinations are bundled.

Closing the live window leaves the tray running. **Pause recovery** stops new requests. **Exit NetBruh** ends the session. Windows may complete a request it already accepted.

Only the isolated preview was used for visual review. Live wireless behavior, startup, checks, resource use and device compatibility await verification. There is no installer or release.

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

[MIT license](LICENSE)
