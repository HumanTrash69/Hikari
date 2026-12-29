<p align="center"><img src="assets/Hikari.png" width="76" alt=""></p>
<h1 align="center">Hikari</h1>

<p align="center">
  <a href="https://github.com/HumanTrash69/Hikari/releases/latest/download/HikariSetup.exe"><img src="assets/download.svg" width="284" alt="Download Hikari for Windows (.exe)"></a>
  &nbsp;
  <a href="https://apps.microsoft.com/store/detail/9PLK7CX4DMFC?cid=DevShareMCLPCS"><img src="https://get.microsoft.com/images/en-us%20dark.svg" height="46" alt="Get Hikari from the Microsoft Store"></a>
</p>

<p align="center">
  Hikari is a lightweight, multi-monitor brightness controller for Windows, written in Rust.<br>
  Adjust the brightness of your built-in display and external monitors from the system tray, individually or together.
</p>

<p align="center">
  Windows 10 &amp; 11 (x64) &nbsp;·&nbsp; 412 KiB installer &nbsp;·&nbsp; <a href="https://github.com/HumanTrash69/Hikari/releases/latest">Release notes</a>
</p>

## Get started

1. Install Hikari from the [Microsoft Store](https://apps.microsoft.com/store/detail/9PLK7CX4DMFC?cid=DevShareMCLPCS) and skip to step 3, or download **HikariSetup.exe** from [Releases](https://github.com/HumanTrash69/Hikari/releases/latest).
2. Run the installer for your Windows account. Choose whether to launch Hikari at start-up or add a desktop shortcut.

   > The installer is unsigned, so Windows SmartScreen may show “Unknown publisher.” If you downloaded **HikariSetup.exe** from the official release above and trust it, select **More info** → **Run anyway**.

3. Click the sun icon in the system tray. Drag a slider for one display or turn on **Link displays** to adjust them together.

<p align="center">
  <img src="assets/screenshots/flyout.png" width="44%" alt="Dark panel showing two monitors and a laptop screen at different brightness levels">
  &nbsp;
  <img src="assets/screenshots/light-flyout.png" width="44%" alt="The same three brightness sliders in light mode">
</p>

External monitors need DDC/CI support. If a monitor is missing, enable **DDC/CI** in its menu and click the refresh arrow. [More troubleshooting](GUIDE.md#missing-displays)

## Features

<table>
<tr>
<td width="42%" align="center">
  <img src="assets/screenshots/general.png" width="300" alt="General settings with a 5% brightness step and the system theme">
</td>
<td>
  <h3>General</h3>
  <p>Scroll over the tray icon to adjust all screens. Right-click it to <strong>Turn off displays</strong>.</p>
  <p>Set the step for scrolling and shortcuts from 1% to 25%.</p>
  <p>The optional <strong>overlay</strong> shows each screen’s brightness after you scroll or use a shortcut.</p>
  <p><img src="assets/screenshots/overlay.png" width="252" alt="Compact overlay showing the brightness of three screens"></p>
  <p>Launch Hikari with Windows and optionally restore your last brightness levels.</p>
</td>
</tr>
<tr>
<td align="center">
  <img src="assets/screenshots/keys.png" width="300" alt="Keys settings with shortcuts enabled for all displays">
</td>
<td>
  <h3>Keyboard shortcuts</h3>
  <p>Use the default shortcuts on all displays, even when the panel is closed.</p>
  <p><kbd>Ctrl</kbd> + <kbd>Alt</kbd> + <kbd>↑</kbd> &nbsp; Brighter</p>
  <p><kbd>Ctrl</kbd> + <kbd>Alt</kbd> + <kbd>↓</kbd> &nbsp; Dimmer</p>
  <p>In <strong>Keys</strong>, change either shortcut or assign a separate pair to each display.</p>
</td>
</tr>
<tr>
<td align="center">
  <img src="assets/screenshots/displays.png" width="300" alt="Display selector, name, position and minimum and maximum brightness sliders">
</td>
<td>
  <h3>Displays</h3>
  <p>Rename screens and reorder the sliders to match your desk.</p>
  <p>Set a <strong>minimum</strong> and <strong>maximum</strong> for each display. You can cap a bright monitor at 80% while keeping the full range on your laptop.</p>
</td>
</tr>
<tr>
<td align="center">
  <img src="assets/screenshots/schedule.png" width="300" alt="Daily schedule set to 75% at 07:00 and 30% at 20:00">
</td>
<td>
  <h3>Daily schedule</h3>
  <p>Set a time and brightness level for day and night.</p>
  <p>For example, brighten your screens to <strong>75%</strong> at 7 AM and dim them to <strong>30%</strong> at 8 PM.</p>
  <p>Turn on <strong>Smooth transitions</strong> to change brightness gradually. You can still adjust it manually at any time.</p>
</td>
</tr>
<tr>
<td align="center">
  <img src="assets/screenshots/theme.png" width="300" alt="Theme menu with System, Light and Dark options">
</td>
<td align="center">
  <h3>Appearance</h3>
  <p>Choose <strong>Light</strong> or <strong>Dark</strong>, or follow Windows with <strong>System</strong>.</p>
  <img src="assets/screenshots/light.png" width="215" alt="General settings in light mode">
</td>
</tr>
<tr>
<td align="center">
  <img src="assets/screenshots/about.png" width="300" alt="About page with the installed version, GitHub link and display control methods">
</td>
<td>
  <h3>About Hikari</h3>
  <p>Open <strong>General → About</strong> to check your version or visit the GitHub project.</p>
  <p>Hikari runs as a single native Windows app. It stores your settings locally and collects no telemetry.</p>
  <p><a href="ARCHITECTURE.md">How Hikari works and how to build it</a></p>
</td>
</tr>
</table>

## Build from source

Both editions share the brightness controls, settings and shortcuts. Choose the build that matches how you want to install Hikari.

| Distribution | Build instructions | Launch at start-up |
|---|---|---|
| GitHub | [Build HikariSetup.exe with NSIS](ARCHITECTURE.md#build-the-installer) | Current user's Windows Run key |
| Microsoft Store | [Build the MSIX package](installer/store/README.md) | Windows startup task declared in the package |

GitHub releases and Store updates ship independently. For the source of a specific GitHub installer, check out its [release tag](https://github.com/HumanTrash69/Hikari/releases).

[User guide](GUIDE.md) · [Changelog](CHANGELOG.md)

Hikari is **free and open source** under the [MIT license](https://github.com/HumanTrash69/Hikari/blob/main/LICENSE).
