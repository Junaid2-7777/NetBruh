# NetBruh

A tiny Windows tray app that tries your approved Wi-Fi networks in order when a connection fails. Windows keeps the passwords. You choose the backups, the order and when recovery is allowed.

**0.1.0-dev** · Native Rust and Win32 · Windows x64 · Local development build

[Windows guide](docs/desktop.md) · [Compare the five mascots](branding/README.md) · [Product and research](docs/README.md) · [Recovery rules](docs/plan/recovery.md)

![NetBruh's native Windows dashboard showing the fictional Cedar network, one eligible backup and two choices blocked by their permissions](docs/product/desktop-preview.jpeg)

## Look around safely

Open **`dist\NetBruh-Preview.exe`** from a local build. It uses an in-memory example and has no Wi-Fi worker. The picture above is an actual preview window. Closing it discards the sample changes.

- Select **Offline preview** in the footer for first launch, an empty order, a dropped connection, a sign-in prompt or unavailable location access.
- Open **Edit** and drag a row. You can also use its arrows or press **Ctrl + ↑ / ↓** with the row focused. **Save order** commits the change to the sample.
- Open **Preview an outage** and try losing a second network. Each skipped choice shows its reason.
- Use **Settings → Sample Wi-Fi settings** to change the fictional connection. **History** has a redacted clipboard preview.

## The live build

**`dist\NetBruh.exe` can change the active connection once you authorize recovery.** First setup offers startup at sign-in. Automatic recovery starts off for a new owner. The default mode handles link loss. Optional internet checks require two authorized HTTPS echo services and successful setup on each approved network. No check destinations are bundled.

Closing the live window leaves the tray running. **Pause recovery** stops new requests. **Exit NetBruh** ends this session. Windows may complete a request it already accepted.

Both development executables compile. Only the isolated preview has been opened for visual review. Live wireless behavior, startup, checks, resource use and device compatibility remain untested. This is an unsigned development snapshot. There is no installer or release.

## Build locally

Use Rust for `x86_64-pc-windows-msvc` with the Visual C++ build tools and Windows SDK. The [build script](build-dev.ps1) compiles both programs and copies them into the ignored `dist` folder. It never launches them. Close running copies from that folder before replacing them.

~~~powershell
.\build-dev.ps1
~~~

Use `.\build-dev.ps1 -Offline` if dependencies are already cached. To build without copying, run `cargo build --locked --profile compact`. A plain `cargo run` opens the offline preview. See [implementation and limits](docs/desktop.md) before working with the live executable.

[MIT license](LICENSE)
