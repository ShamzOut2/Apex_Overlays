# Third-party notices

Apex Overlays is proprietary software (see LICENSE.txt). It includes the third-party components below,
each under its own licence. The open-source Rust libraries built into the app, with their licence and
copyright texts, are listed in `THIRD_PARTY_LICENSES.txt` (installed with the app; regenerate with
`python tools/third_party_licenses.py`). Five of them are under the Mozilla Public License 2.0
(cssparser, cssparser-macros, dtoa-short, option-ext, selectors): they are used unmodified, and their
source code is available from crates.io.

## Twemoji Country Flags font
`ui/dist/assets/fonts/TwemojiCountryFlags.woff2` comes from the
[country-flag-emoji-polyfill](https://github.com/talkjs/country-flag-emoji-polyfill) package (MIT, © 2022 TalkJS).
The flag artwork is from [Twemoji](https://github.com/twitter/twemoji), © Twitter, Inc and other contributors,
licensed under [CC-BY 4.0](https://creativecommons.org/licenses/by/4.0/).

## Overlay fonts
The fonts offered under Theme → Overlay font are bundled in `ui/static/assets/fonts/overlay/` (Latin and
Latin Extended subsets, from Google Fonts, fetched with `tools/fetch-overlay-fonts.py`). Each is licensed
under the [SIL Open Font License 1.1](https://openfontlicense.org); the licence and copyright notice of each
font is in `ui/static/assets/fonts/overlay/licenses/`:
Antonio, Archivo Narrow, Barlow Condensed, Big Shoulders Display, Chakra Petch, Exo 2, Fira Sans Condensed,
IBM Plex Sans Condensed, Inter, Kanit, Montserrat, Orbitron, Oswald, Rajdhani, Roboto Condensed,
Saira Semi Condensed, Sora, Space Grotesk, Teko and Titillium Web.

## Car manufacturer logos
`ui/static/assets/makes/` contains the logos of the manufacturers that appear in iRacing, taken from the
[car-logos-dataset](https://github.com/filippofilip95/car-logos-dataset) (MIT License, © filippofilip95; thumbnails).
The Dallara, Oreca, Tatuus and Williams logos (not in that dataset) were supplied by the project owner.
The Ligier logo is Ligier Automotive's current one, from [Wikimedia Commons](https://commons.wikimedia.org/wiki/File:Ligier_Automotive_logo.png) (public domain: simple text and shapes), recoloured for dark overlays.
The logos themselves are trademarks of their respective owners and are shown only to identify each car's manufacturer.

## Class badges
`ui/static/assets/classes/badges.json` holds the iRacing class badges designed for Apex Overlays by the project owner,
stored as one SVG template per class plus the badge colour palette.

Badges made for other class names (`ui/static/assets/classes/glyphs.json`, from `tools/class_badge_glyphs.py`) are drawn with the letters of Poppins Bold, © 2020 The Poppins Project Authors, under the SIL Open Font License 1.1 (`ui/static/assets/classes/Poppins-OFL.txt`).

## OpenVR (SteamVR overlays)

`apps/desktop/vr/openvr_api.dll` is Valve's OpenVR API library from
https://github.com/ValveSoftware/openvr (`bin/win64`), used by the desktop app to show
overlays in VR. It is distributed under the BSD 3-Clause licence in
`apps/desktop/vr/OPENVR_LICENSE.txt` (Copyright (c) 2015, Valve Corporation).

## openxr-sys

The OpenXR layer (`apps/xr-layer`) uses the `openxr-sys` crate (https://github.com/Ralith/openxrs),
MIT or Apache-2.0, generated from the Khronos OpenXR registry (Apache-2.0).

## Le Mans Ultimate shared memory layout
The layout of Le Mans Ultimate's built-in shared memory (`crates/core/src/source/lmu/data.rs`) follows the mapping in
[pyLMUSharedMemory](https://github.com/TinyPedal/pyLMUSharedMemory) (MIT licence), itself based on the
SharedMemoryInterface header Studio 397 ships with the game. No code from it is included; the Rust structures were
written for this app and checked against the documented sizes and offsets.

## SimHub dashboards

The SimHub dashboards installed with the SimHub plugin come with Barlow Condensed (Medium, SemiBold, Bold, ExtraBold), © 2017 The Barlow Project Authors, under the SIL Open Font License 1.1 (`data/simhub/fonts/OFL.txt`, installed beside the fonts).

## Race engineer natural voices (downloaded on first use)
These are not installed with the app. The first time a natural voice is chosen for the race engineer, the
app downloads the voice engine and that voice from their publishers, checks each file against a pinned
SHA-256 checksum, and keeps them in the app's data folder (`piper/`). The engine runs as its own program.

- **Voice engine:** [Piper](https://github.com/rhasspy/piper) 2023.11.14-2 by Michael Hansen (MIT License),
  which includes [eSpeak NG](https://github.com/espeak-ng/espeak-ng) (GNU GPL v3; source code at that link)
  and [ONNX Runtime](https://github.com/microsoft/onnxruntime) (MIT License).
- **Voices**, from the [Piper voices library](https://huggingface.co/rhasspy/piper-voices):
  - Northern English (male) and Southern English (female): trained on the
    [OpenSLR 83](http://www.openslr.org/83/) recordings (Google), licensed under
    [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/).
  - Jenny (Dioco): trained on the [Jenny TTS dataset](https://github.com/dioco-group/jenny-tts-dataset) by Dioco;
    commercial use is permitted with attribution, as given here and in the app.
  - Cori, Kristin, Norman, Bryce and John: by [Bryce Beattie](https://brycebeattie.com/files/tts/), trained on
    [LibriVox](https://librivox.org) recordings (public domain).
