# Hikari for Microsoft Store

The `store` Cargo feature uses the declared Windows startup task instead of
registering a path under the user’s Run key. Startup defaults to on for new installs.
Windows can retain a previous user choice or enforce a policy. The
extension passes `--background` using `uap10:Parameters`, so this package
targets x64 desktop Windows 10 version 2004 (build 19041) or later. Keep the
task ID in sync with `src/ui/store_login.rs`. Standard NSIS releases build
without this feature.

## Build

Run `python installer/store/build.py` from the repository root with Python
3.11+ and Rust installed. Use a Windows x64 Developer Command Prompt with
the MSVC Rust target, Windows SDK, MakeAppx and rc.exe in PATH. On Linux
use the [GNU cross-build setup](../../ARCHITECTURE.md#build-the-installer)
with the Microsoft MSIX SDK's `makemsix` on PATH, built with packing and
schema validation enabled.

The script uses a separate `target/store` build directory. It verifies the
package contents and each block map hash. For future versions set the
manifest version to the Cargo version followed by `.0`. Keep the identity
and publisher unchanged for Store updates.

Upload only the resulting unsigned `.msix` in Partner Center under Packages.
`ListingLogo.png` is the optional 300 × 300 app tile. Microsoft signs the
Store package after certification. No developer certificate, private key
or account credential is included.

## Before release

Test on Windows with a separate account. Quit the desktop version so the
single-instance guard and global hotkeys do not interfere. Check display
detection, tray, hotkeys, schedules, and startup on and off across sign-in.
Check Windows Startup Apps overrides and confirm the app opens hidden at
sign-in. Test a Store-delivered build privately before broad release.
