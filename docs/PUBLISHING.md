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

The app's addresses all use `github.com/ShamzOut2/Apex_Overlays`, so the public downloads
repository takes that name, and every copy already installed keeps finding its updates there.

## One-time setup (repository owner)

Do these in order. Installed copies keep working throughout; between steps 2 and 5 their update
check finds nothing new, which is harmless.

1. **Rename this repository** (Settings → General → Repository name), e.g. to
   `Apex_Overlays_Source`. Leave it public for now.
2. **Create the public downloads repository** named `Apex_Overlays` under the same account
   (public, empty: no README, licence or .gitignore).
3. **Make a token** that can write to it: GitHub → Settings → Developer settings → Fine-grained
   tokens → Generate new token. Repository access: *Only select repositories* → `Apex_Overlays`.
   Permissions: **Contents: Read and write**. Copy the token.
4. **In this (source) repository**, Settings → Secrets and variables → Actions:
   - Secrets → New repository secret: `RELEASES_TOKEN` = the token.
   - Variables → New repository variable: `RELEASES_REPO` = `ShamzOut2/Apex_Overlays`.
   Then **Actions → Set up the downloads repository → Run workflow**: it fills the downloads
   repository and copies the Layout Market's shared layouts to it.
5. **In the downloads repository**, Settings → Actions → General → Workflow permissions:
   *Read and write permissions* (the Layout Market workflow publishes layouts with it).
6. **Publish the next version** (Actions → Release → Run workflow with the version). It is built
   here and released to the downloads repository; installed copies offer it with the changelog
   pop-up as usual.
7. **Make this repository private** (Settings → General → Danger zone → Change visibility).

Keep the `TAURI_SIGNING_PRIVATE_KEY` secret here (see `docs/UPDATES.md`): only updates signed
with it install.

## After that

Each release (Actions → Release) builds here, then updates the downloads repository (README,
licence, changelog, notices, data files, Layout Market workflow) and publishes the release there.
Nothing else is copied: the source stays here.

`THIRD_PARTY_LICENSES.txt` lists the open-source libraries built into the app with their licence
texts; run `python tools/third_party_licenses.py` when dependencies change.
