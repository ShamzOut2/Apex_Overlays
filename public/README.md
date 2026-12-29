# Apex Overlays

Lightweight, fully customisable overlays for **iRacing** and **Le Mans Ultimate**, by Apex Labs.

## Download

Get the latest version from **[Releases](../../releases/latest)**:

- **`Apex-Overlays_<version>_x64-setup.exe`**: the installer (Windows 10/11). Run it and follow the steps.
  Windows SmartScreen may warn because the app is not code-signed yet: click *More info → Run anyway*.
- **`Apex-Overlays-portable.exe`**: runs without installing (needs WebView2, included with Windows 10/11).
- **`apex-overlays-server.exe`**: for a streaming PC or OBS only.

## Updates

The app checks this page for new versions when it starts. When one is out, a pop-up shows
what's new and installs it with one click (or reminds you later). Every update is signed by
Apex Labs, and the app installs nothing else. You can also check under **Settings → General → Updates**.

What changed in each version: [CHANGELOG.md](CHANGELOG.md).

## Layout Market

Share your overlay layout with everyone: in the app, **Layout Market → Share my layout**. It opens a
"Share a layout" issue here; once submitted, it is checked and listed in the app in a minute or two.
Share only what you made or are allowed to share. To have a layout taken down, use **Report** on its
listing in the app (or a ["Report a layout"](../../issues/new?template=report-layout.yml) issue).

## Privacy

No accounts, no analytics, no tracking: your data stays on your PC. What the app does send, and to
whom, is in [PRIVACY.md](PRIVACY.md).

## Wheel buttons, SimHub and Stream Deck

- **Wheel and button box buttons**: every hotkey under **Settings → General → Hotkeys** has a 🎮 box next to it. Click it and press the button.
- **Pit stop controls (iRacing)**: hotkeys and buttons that set up your next stop without the black box: fuel (the Fuel calculator's amount, more, less, fill up, on / off), tyres (all, fronts, rears, sides, each one, pressures, compound), tear-off and fast repair.
- **SimHub**: **Settings → General → App → SimHub → Install the SimHub plugin**. Then start SimHub and enable *Apex Overlays*. Its actions are under *Controls and events*, its numbers are the `ApexOverlays.*` properties.
- **Stream Deck and other apps**: send `POST http://127.0.0.1:8182/api/action/<id>` (the ids: `http://127.0.0.1:8182/api/actions`). The numbers: `http://127.0.0.1:8182/api/external`.

## Licence

Apex Overlays is proprietary software, licensed, not sold: see [LICENSE.txt](LICENSE.txt). It may not be
sold, redistributed or modified, and its source code is not public. Third-party components and data are
listed in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).

© 2026 Apex Labs. All rights reserved.
