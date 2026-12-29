# Inside Hikari

The application is written in Rust. Its interface uses the Win32 windowing API and GDI directly through `windows-sys`. There is no webview, JavaScript bundle or separate UI framework. NSIS builds the standalone installer. The Microsoft Store edition uses MSIX. Python and PowerShell are development tools only.

```mermaid
flowchart TD
    A[Tray, shortcuts and timers] --> B[Win32 message loop]
    B --> C[GDI panel and overlay]
    B <-->|JSON| D[Local preferences]
    B -->|Scan or set| E[Hardware worker]
    E -->|Posted notification and reply| B
    E --> F[WMI laptop panel]
    E --> G[Windows monitor API and DDC/CI]
```

## Code map

| File | Role |
|---|---|
| [main.rs](src/main.rs) | Entry point, range conversion, relative steps and daily periods |
| [ui.rs](src/ui.rs) | Window lifecycle, tray events, scheduling, display discovery and user input |
| [ui/paint.rs](src/ui/paint.rs) | Custom GDI rendering and themes |
| [ui/options.rs](src/ui/options.rs) | Settings, display ordering, selection menus and shortcut assignment |
| [ui/feedback.rs](src/ui/feedback.rs) | Tray wheel handling, overlay and transitions |
| [prefs.rs](src/prefs.rs) | Serde JSON model, defaults, validation and per-device mappings |
| [startup.rs](src/startup.rs) and [ui/login.rs](src/ui/login.rs) | Standalone startup state and current-user registry access |
| [ui/store_login.rs](src/ui/store_login.rs) | Store startup state and asynchronous Windows StartupTask requests |
| [hardware.rs](src/hardware.rs) | WMI, external monitor handles and queued brightness changes |
| [build.rs](build.rs) and [installer](installer) | Windows resources, icon sources and setup |

## Runtime behavior

The UI thread processes Win32 messages. A named mutex prevents duplicate instances in a session. The panel is drawn into temporary bitmaps and copied to the window. An independent overlay snapshot allows Windows to repaint it during a brightness change. The UI uses per-monitor DPI scaling. Custom controls currently provide limited screen reader support.

The hardware thread owns its WMI connection and physical monitor handles. It uses WmiMonitorBrightness and WmiSetBrightness in ROOT\\WMI for supported panels, and GetMonitorBrightness and SetMonitorBrightness for external screens. Hardware ranges are converted to percentages. The worker batches writes for up to 38 ms, keeping the most recent value per display. It blocks on a channel when idle. A failed write can restore the previous displayed value. Device handles are released on refresh and exit.

The tray wheel hook is active only while the pointer hovers over the icon. Global shortcuts use RegisterHotKey. The scheduler sets a timer for the next local day or night boundary. An optional transition has 20 steps spaced 150 ms apart. The overlay remains visible for two seconds and fades over 200 ms.

Settings live under %LOCALAPPDATA% in Hikari/preferences.json. They include monitor identifiers, labels and configured shortcut combinations. Startup registration is separate. No account, analytics service or update polling is used. The About page opens the project repository in the default browser on request. Its URL comes from the repository field in Cargo.toml.

## Build the installer

The tested build uses Rust 1.88.0, MinGW-w64 with the POSIX thread model, and NSIS 3.11 with amd64-unicode support. On Debian 13 with rustup, install gcc, gcc-mingw-w64-x86-64-posix and nsis. From the project root run

```sh
rustup target add x86_64-pc-windows-gnu
rustup component add rustfmt clippy
export CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER=x86_64-w64-mingw32-gcc-posix
cargo fmt --check
cargo test --locked
cargo clippy --locked --all-targets --target x86_64-pc-windows-gnu -- -D warnings
cargo build --release --locked --target x86_64-pc-windows-gnu
makensis installer/Hikari.nsi
sha256sum target/HikariSetup.exe
```

The installer is `target/HikariSetup.exe`. The program is `target/x86_64-pc-windows-gnu/release/Hikari.exe`. On a Windows development machine with the MSVC Rust toolchain, Windows SDK and rc.exe on PATH, use `cargo run -- --demo` for an interface preview. The installer script expects the GNU release path.

## Build the Microsoft Store package

Follow the [Store build instructions](installer/store/README.md) to install the packaging tools. From the repository root, run `python installer/store/build.py`. The script enables the `store` Cargo feature and writes the unsigned MSIX under `target/store/`. Using a separate output directory keeps the Store executable out of the NSIS installer.

To check the Store code on the GNU toolchain without packaging it, run

```sh
cargo test --locked --features store
cargo clippy --locked --all-targets --features store --target x86_64-pc-windows-gnu -- -D warnings
```

The Windows startup task requires package registration. Launch the installed app from Start to test **Launch at start-up**.

## Assets and testing

- Run `python3 installer/icons.py` from the root to rebuild the checked-in logo and eight-size ICO. Rust generates the pixel data, then Python packs the ICO with PNG compression at 128 and 256 pixels. Smaller entries have an alpha channel and a monochrome transparency mask.
- The About page uses the GitHub mark from Simple Icons. The source SVG and 64×64 grayscale mask live in src/ui. See [notices](THIRD-PARTY.txt).
- In `--demo` mode the app uses simulated displays, skips settings writes and disables startup editing. Shortcuts remain real and the display sleep command can still turn off the screen. The `--background` flag starts the normal app with the panel hidden.
- Test the installer, tray icon, startup, brightness controls and monitor detection on Windows hardware before publishing a release.
