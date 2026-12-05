"""Writes data/iracing-track-names.json: each indexed iRacing layout's track and layout name
("Road America", "Full Course"), as iRacing's session shows them (TrackDisplayName,
TrackConfigName). The app finds the earlier version of a track iRacing rebuilds under a new
id by these names. Read from the public catalogue of iRacing's tracks:

    python tools/track_names.py <iracing-tracks-metadata.json>
"""

import json
import re
import sys

src = json.load(open(sys.argv[1], encoding="utf-8-sig"))
index = json.load(open("data/iracing-track-maps.json"))
out = {}
for t in src["tracks"]:
    for c in t["configurations"]:
        tid = str(c["track_id"])
        if tid not in index:
            continue
        full = c.get("track_name_and_config") or t["track_name"]
        config = full[len(t["track_name"]):].lstrip(" -") if full.startswith(t["track_name"]) else ""
        # Older versions carry their year at the end ("Endurance - 2010").
        config = re.sub(r"\s*-\s*(19|20)\d\d$", "", config).strip()
        out[tid] = [t["track_name"], config]
json.dump(dict(sorted(out.items(), key=lambda kv: int(kv[0]))), open("data/iracing-track-names.json", "w"), separators=(",", ":"), ensure_ascii=False)
print(len(out), "layouts")
