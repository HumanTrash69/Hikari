# Contributing

For a bug report, include your Windows build, Hikari version, expected and observed behavior, monitor models and connection type. Mention whether a direct cable or Refresh displays changes the result. Remove device identifiers and personal paths before sharing logs.

Keep changes focused. Include regression tests for logic changes and screenshots for interface changes. Follow the [build checks](ARCHITECTURE.md#build-the-installer). Update [third-party notices](THIRD-PARTY.txt) when dependencies or assets change.

## Windows release checklist

- Install as a standard user, with and without a desktop shortcut. Check the app, setup, Start menu, desktop and tray icons against light and dark backgrounds at 100%, 125%, 150% and 200% scaling.
- Check startup registration on and off, a Windows Startup Apps override, a new sign-in, and launching a second copy. Confirm only one tray icon appears.
- Record the original screen levels. Verify independent and linked brightness, limits, hotkey conflicts, a per-screen binding, tray scrolling and overlay timing. Restore the original levels afterwards.
- Check external monitor detection after docking, unplugging, sleep and resume. Try an unsupported display. Check for unexpected writes to another monitor.
- Test scheduling, manual interruption and saved brightness. Verify one installation can be updated, uninstalled and reinstalled while retaining Hikari settings.

## Packaging

Use a matching version in Cargo.toml, Cargo.lock, the NSIS version string and numeric product version. Refresh the About screenshot, package sizes, notices and changelog. CI builds review artifacts on pull requests, manual dispatch and version tags. It has read-only repository permissions and never publishes a release. Review the installer, SHA256SUMS.txt and Windows test results before publishing.
