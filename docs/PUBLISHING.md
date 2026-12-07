# Publishing without the source code

Apex Overlays is proprietary (see `LICENSE.txt`). The source code lives in a **private**
repository; everything users and the app need is published to a **public downloads
repository** that holds no source code:

| Public downloads repository | What it is for |
|---|---|
| Releases (installer, portable exe, server, `latest.json`) | Downloads, and the app's update check and update pop-up (`latest.json` carries the changelog) |
| `README.md`, `LICENSE.txt`, `CHANGELOG.md`, `THIRD_PARTY_*` | What users read |
| `data/iracing-track-maps.json`, `data/trackmaps/` | Track map index and shared outlines the app downloads |
| `market` branch, issue form, `.github/workflows/market.yml` + `.github/market/*.mjs` | Layout Market: sharing (issues), the layouts the app reads, preview images (rendered with the released server, not the source) |

The public downloads repository is **`ShamzOut2/Overlay-Releases`**. From 1.6.1 the app takes
its updates, track map data and Layout Market from there. 1.6.1 itself is also released in
this repository, so copies on older versions (which check here) update to it; after that,
this repository can be made private.

## One-time setup (repository owner)

1. Create the public repository `ShamzOut2/Overlay-Releases` (done).
2. A fine-grained token with **Contents: Read and write** on it, saved in this repository as
   the secret `RELEASES_TOKEN` (Settings → Secrets and variables → Actions). The variable
   `RELEASES_REPO` is optional (it defaults to `ShamzOut2/Overlay-Releases`).
3. In Overlay-Releases, Settings → Actions → General → Workflow permissions: *Read and write
   permissions* (the Layout Market workflow publishes layouts with it).
4. Release 1.6.1 (Actions → Release). It fills Overlay-Releases (README, licence, changelog,
   data files, Layout Market workflow and shared layouts) and publishes the release there and here.
5. Once installed copies have had a few days to update, make this repository private.

Keep the `TAURI_SIGNING_PRIVATE_KEY` secret here (see `docs/UPDATES.md`): only updates signed
with it install.

## After that

Each release (Actions → Release) builds here, then updates the downloads repository (README,
licence, changelog, notices, data files, Layout Market workflow) and publishes the release there.
Nothing else is copied: the source stays here.

`THIRD_PARTY_LICENSES.txt` lists the open-source libraries built into the app with their licence
texts; run `python tools/third_party_licenses.py` when dependencies change.
