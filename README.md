<p align="center"><img src="assets/Hikari.png" width="84" alt=""></p>
<h1 align="center">Hikari</h1>
<p align="center">Adjust the brightness of your laptop and external displays from the Windows system tray.</p>
<p align="center"><strong><a href="https://github.com/HumanTrash69/Hikari/releases/latest/download/HikariSetup.exe">Download Hikari for Windows</a></strong> &nbsp; · &nbsp; Windows 10 / 11 x64 &nbsp; · &nbsp; <a href="LICENSE">MIT</a></p>

<p align="center">
  <img src="assets/screenshots/flyout.png" width="350" alt="Dark tray panel with three independent brightness sliders">
  <img src="assets/screenshots/light-flyout.png" width="350" alt="The brightness panel in the light theme">
</p>

Hikari is **free and open source** under the [MIT license](LICENSE). Every feature is included without a subscription, account or paid upgrade.

Hikari runs as a single native Rust application. It draws the controls with the Windows API, so it needs no browser runtime or separate background service. It stores settings locally, collects no telemetry and waits for events between adjustments.

## Get started

1. Open [Releases](https://github.com/HumanTrash69/Hikari/releases/latest) and download **HikariSetup.exe** from the release assets. The installer is unsigned.
2. Run setup for your Windows account. Choose whether to launch at start-up or add a desktop shortcut.
3. Click the sun in the tray. Drag a slider for one display or turn on **Link displays** to adjust them together.

External monitors need DDC/CI support. If a monitor is missing, enable DDC/CI in its menu and click the refresh arrow. [More troubleshooting](GUIDE.md#missing-displays)

## Everyday controls

- **Scroll over the tray icon** to adjust all displays. Choose a step from 1 to 25 percentage points.
- **Press Ctrl + Alt + ↑ or ↓** to adjust all displays. Shortcuts are on by default. Assign a pair to each screen or turn them off in Settings → Keys.
- **Set display limits** to keep a bright screen comfortable. Rename and reorder displays to match your desk.
- **Schedule day and night levels** with optional smooth transitions. You can also restore saved levels at launch.
- **Choose System, Light or Dark** and turn the compact brightness overlay on or off.

<p align="center"><img src="assets/screenshots/overlay.png" width="252" alt="Brightness overlay with three percentages and level bars"></p>

<details>
<summary><strong>See all settings and the About page</strong></summary>

| General | Keyboard shortcuts |
|:--:|:--:|
| ![General](assets/screenshots/general.png) | ![Keys](assets/screenshots/keys.png) |
| **Display names, order and limits** | **Day and night schedule** |
| ![Displays](assets/screenshots/displays.png) | ![Schedule](assets/screenshots/schedule.png) |
| **Theme selection** | **Light appearance** |
| ![Theme](assets/screenshots/theme.png) | ![Light settings](assets/screenshots/light.png) |
| **About** | |
| ![About](assets/screenshots/about.png) | |

</details>

Screenshots marked **Preview** and the overlay use simulated displays.

## Performance

The x64 installer is **412 KiB**. Hikari batches brightness changes during slider drags and lets its hardware thread sleep between requests.

[User guide](GUIDE.md) · [Architecture and build](ARCHITECTURE.md) · [Changes](CHANGELOG.md) · [Contributing](CONTRIBUTING.md) · [Third-party notices](THIRD-PARTY.txt)
