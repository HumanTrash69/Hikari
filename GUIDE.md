# Using Hikari

## Install and update

Choose one edition for your x64 PC. Both support Windows 11.

### Microsoft Store

Install [Hikari from the Microsoft Store](https://apps.microsoft.com/detail/9PLK7CX4DMFC) on Windows 10 version 2004 or later. Launch Hikari from Start. The Store handles updates according to your Store settings.

### GitHub installer

This edition requires Windows 10 version 1703 or later, including Windows 11. Download **HikariSetup.exe** from [Hikari’s GitHub releases](https://github.com/HumanTrash69/Hikari/releases/latest) and run it under your regular Windows account. No administrator access is required.

The installer is unsigned. If Windows SmartScreen says “Windows protected your PC,” select **More info** to see the app name. Choose **Run anyway** only if you trust the installer and downloaded **HikariSetup.exe** from the official release. If you're unsure, choose **Don’t run**. You can also [verify the download](#verify-your-download).

Setup installs to `%LOCALAPPDATA%\Programs\Hikari`. It adds a Start menu entry and offers a desktop shortcut. The downloaded installer can then be deleted. Quit Hikari from the tray before running setup again. Updates retain Hikari settings. To remove the app, quit it and use Windows Settings → Apps → Installed apps. The settings file stays in `%LOCALAPPDATA%\Hikari\preferences.json`.

### Verify your download

Open the [Hikari release](https://github.com/HumanTrash69/Hikari/releases) you downloaded and find `SHA256SUMS.txt` under **Assets**. In the folder containing `HikariSetup.exe`, open PowerShell and run this command.

```powershell
Get-FileHash .\HikariSetup.exe -Algorithm SHA256
```

Compare the full hash with the one in `SHA256SUMS.txt` for the same version. Uppercase and lowercase letters are equivalent. If the values differ, do not run the file. A matching hash confirms that your file is identical to the published release. It cannot verify the publisher or guarantee the software is safe.

## Adjust brightness

Click the sun to open the panel. Drag a slider, scroll over a display, or use Tab and the arrow keys. Linking makes dragging set the same target across displays. Wheel and arrow adjustments apply the same change to each display. Minimum and maximum limits always apply.

The refresh arrow reads the hardware again. The top-right sliders open Settings. Right-click the tray icon to refresh, put the displays to sleep, open settings or quit. The overlay stays visible for two seconds after the last shortcut or tray wheel adjustment, then fades.

## Settings

- **General** controls tray scrolling, the overlay, startup, restore, step size and theme. Keep the tray icon visible for wheel control. Restore is off by default. Use it if the monitor resets brightness at startup. Open About at the bottom for the version and [GitHub repository](https://github.com/HumanTrash69/Hikari).
- **Keys** enables Ctrl + Alt + ↑ and ↓ by default on new installs. Updating keeps your saved choice. If shortcuts were off, switch on **Enable shortcuts** here. Per-display mode allows a different pair for each selected screen. Click Brighter or Dimmer and hold Ctrl or Alt with a letter, digit, arrow or F1–F12. Shift is optional. Backspace clears a binding and Escape cancels. Link displays does not change shortcut targets.
- **Displays** lets you choose the screen, rename it, change its position or drag its brightness limits. Press Enter to save a name. An empty name restores the detected label. Device identifiers can change when switching docks or ports.
- **Schedule** uses local time with 15-minute increments. The daily schedule takes priority over brightness restore. A manual change stops the current transition. The next scheduled boundary still applies.

## Starting with Windows

Use **General → Launch at start-up** to start Hikari quietly in the tray when you sign in. The Microsoft Store edition uses a Windows startup task. The GitHub edition registers Hikari with the current user's Windows Run key. Windows controls startup approval and timing. If the switch says **Off in Windows**, follow it to Settings → Apps → Startup. If Windows approval is unclear, the switch shows registration and the note tells you to check Windows. Hikari never edits Windows approval flags.

If you use the GitHub installer, quit the Luma preview before installing. If you choose Launch at start-up, setup removes the previous preview's startup entry only when both its installation path and exact registered command match. Previous files and preferences stay in place. You can uninstall the preview separately.

## Missing displays

External monitors require working DDC/CI brightness support. Enable it in the monitor menu and try a direct cable if a dock, switch or adapter blocks commands. Built-in screens require a working Windows brightness driver. Displays without a readable brightness control are omitted. Refresh after changing connections. Hikari also retries discovery after startup, resume and display changes. A generic label such as Display 3 follows detection order and can differ from Windows numbering.

## Shortcut icon

The installer explicitly uses the icon embedded in Hikari.exe for both shortcuts. If an old pinned shortcut still points to a preview, unpin it and pin Hikari from Start. For a stale desktop shortcut, rerun setup with Desktop shortcut selected and check its target.
