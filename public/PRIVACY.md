# Apex Overlays privacy notice

Apex Overlays is made by Apex Labs. This page says what the app sends from your PC, to whom, and why.
In short: **there are no accounts in the app, no analytics, no tracking, no advertising and no
recording of what you do.** Your settings, laps, logs and layouts stay on your PC.

## What stays on your PC

Everything the app reads from the game (telemetry, laps, incidents, other drivers' names and
ratings), your settings, layouts, themes, lap and setup files, log files and the overlays
themselves. They are kept in the app's data folder and are never uploaded. Uninstalling the app and
deleting that folder removes them.

The overlays are served from your own PC (`http://127.0.0.1`). Only if you turn on **General → App →
Server → LAN access** can other devices on your home network open them.

## What is sent, and when

| What | Sent to | When | What is sent |
|---|---|---|---|
| Update check | GitHub (this repository) | When the app starts (can be turned off under **General → App → Updates**) | A normal download request for `latest.json`. Updates are signed by Apex Labs |
| Licence key (optional) | Apex Labs key service | Only if you enter a key; then at start and once a day | Your key, a random PC id made by the app (not linked to your hardware or Windows account), the app's name and version |
| Shared engine curves (on by default, **General → Racing data → Shift points**) | Apex Labs shift data service | After full-throttle pulls | The game, the car and how hard it pulled at each rpm. No name, iRacing ID, key, PC id, session or track |
| Shared pit stop times (off unless you turn it on, **General → Racing data → Pit stop times**) | Apex Labs pit data service | After a pit stop | The game, the car, tyres changed, litres added and four timings. No name, iRacing ID, key, PC id, session or track |
| Track maps, Layout Market | GitHub (this repository and the public track map library it builds on) | When a map or the market is opened | Normal download requests |
| Garage 61 (optional) | Garage 61 | Only once you connect it | Garage 61's own sign-in (OAuth). The app keeps the access token on your PC and asks Garage 61 for your laps and data. Garage 61's privacy policy applies to your account there |
| iRacing league import (optional) | iRacing | Only when you import a league | iRacing's sign-in. Your password and client secret are kept on your PC only in the scrambled (hashed) form iRacing's sign-in uses, never in plain text |

The Apex Labs shift data and pit data services store only the rows described above and the date they
arrived. They do not store IP addresses or request headers. Like any website, GitHub, Cloudflare (which runs the Apex
Labs services), Garage 61 and iRacing see your IP address when the app contacts them; their own
privacy policies apply to that.

**Getting a licence key** happens on the Apex Labs key page in your browser, with Discord sign-in, not
in the app. The key service keeps what it needs to issue and manage your key: the key, the Discord
account it was issued to and the PC ids it is used on.

## Layout Market

Sharing a layout is done on GitHub with your own GitHub account, in public: the layout, its name and
description and your GitHub username are visible to everyone. Share only what you made or are
allowed to share. To have a listed layout taken down (yours, or one that uses your work without
permission), use **Report a layout** on its listing in the app or open a
["Report a layout" issue](../../issues/new?template=report-layout.yml) here.

## Children

The app has no accounts and collects no personal information from anyone, of any age. The optional
Discord sign-in for a licence key follows Discord's own minimum age.

## Your rights and contact

Because the app keeps your data on your PC, you can see, change or delete it yourself. For anything
held by the Apex Labs services (a licence key and its PCs), or any privacy question, open an issue
in this repository. To stop sharing, turn the sharing settings off; to stop the update check, turn
off the automatic check under **General → App → Updates**.

Changes to this notice are listed in [CHANGELOG.md](CHANGELOG.md).
