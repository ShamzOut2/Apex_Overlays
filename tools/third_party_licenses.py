"""Writes THIRD_PARTY_LICENSES.txt: every Rust library built into the Windows app, with its
licence and the licence and copyright files it ships (the notices MIT, BSD, Apache, MPL and the
other licences ask to be passed on with the app). Identical texts are written once.

Run from the repository root after the dependencies change:
    python tools/third_party_licenses.py
"""

import json
import os
import re
import subprocess

TARGET = "x86_64-pc-windows-msvc"
OUT = "THIRD_PARTY_LICENSES.txt"
NAMES = re.compile(r"^(licen[cs]e|copying|notice|copyright|authors)([-._].*)?$", re.I)


def main():
    meta = json.loads(subprocess.check_output(["cargo", "metadata", "--format-version", "1", "--filter-platform", TARGET], text=True))
    ours = set(meta["workspace_members"])
    # Libraries actually linked in: reachable from the workspace through normal dependencies.
    nodes = {n["id"]: n for n in meta["resolve"]["nodes"]}
    seen, todo = set(), list(ours)
    while todo:
        i = todo.pop()
        if i in seen:
            continue
        seen.add(i)
        for d in nodes[i]["deps"]:
            if any(k.get("kind") in (None, "normal") for k in d["dep_kinds"]):
                todo.append(d["pkg"])
    pkgs = sorted((p for p in meta["packages"] if p["id"] in seen and p["id"] not in ours), key=lambda p: (p["name"], p["version"]))
    texts = {}
    lines = [
        "Third-party software in Apex Overlays",
        "=====================================",
        "",
        "Apex Overlays includes the open-source libraries below, each under its own licence. Their licence",
        "and copyright notices follow the list (each distinct text once, with the libraries it belongs to).",
        "The MPL-2.0 libraries are used unmodified; their source code is available from crates.io.",
        "Fonts, images and data are listed in THIRD_PARTY_NOTICES.md.",
        "",
    ]
    for p in pkgs:
        lic = p.get("license") or "see licence file"
        url = p.get("repository") or f"https://crates.io/crates/{p['name']}"
        lines.append(f"{p['name']} {p['version']} — {lic} — {url}")
        folder = os.path.dirname(p["manifest_path"])
        for f in sorted(os.listdir(folder)):
            path = os.path.join(folder, f)
            if NAMES.match(f) and os.path.isfile(path):
                try:
                    t = open(path, encoding="utf-8", errors="replace").read().strip()
                except OSError:
                    continue
                if t:
                    texts.setdefault(t, []).append(f"{p['name']} {p['version']}")
    # Libraries that ship no licence file: their licence is the standard text of the one they name.
    covered = {w for ws in texts.values() for w in ws}
    bare = [f"{p['name']} {p['version']} ({p.get('license')})" for p in pkgs if f"{p['name']} {p['version']}" not in covered]
    if bare:
        lines += ["", "These ship no licence file of their own; each is under the standard text of the licence it names,", "as given below for the other libraries under it: " + ", ".join(bare) + "."]
    lines += ["", ""]
    for t, who in sorted(texts.items(), key=lambda kv: kv[1][0]):
        lines += ["-" * 100, "Applies to: " + ", ".join(who), "-" * 100, t, "", ""]
    with open(OUT, "w", encoding="utf-8", newline="\n") as f:
        f.write("\n".join(lines))
    print(f"{OUT}: {len(pkgs)} libraries, {len(texts)} licence texts")


if __name__ == "__main__":
    main()
