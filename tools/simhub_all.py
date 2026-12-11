"""The all-in-one SimHub dashboards' pictures: the race dashboard's and the Evo dashboard's
together (their names never meet), one zip and list per size.

    python3 tools/simhub_images.py && python3 tools/evo/slice.py && python3 tools/simhub_all.py
"""

import io
import json
import os
import zipfile

ROOT = os.path.join(os.path.dirname(__file__), "..", "data", "simhub")


def main():
    race_list = json.load(open(os.path.join(ROOT, "images.json")))
    race_zip = zipfile.ZipFile(os.path.join(ROOT, "race.ressources"))
    for size in ["1280x400", "800x480", "854x480"]:
        evo_list = json.load(open(os.path.join(ROOT, "evo", size + ".images.json")))
        evo_zip = zipfile.ZipFile(os.path.join(ROOT, "evo", size + ".ressources"))
        names = [i["Name"] for i in race_list + evo_list]
        assert len(names) == len(set(names)), "a picture name in both"
        buf = io.BytesIO()
        with zipfile.ZipFile(buf, "w", zipfile.ZIP_DEFLATED) as z:
            for src in (race_zip, evo_zip):
                for info in src.infolist():
                    z.writestr(info, src.read(info.filename))
        os.makedirs(os.path.join(ROOT, "all"), exist_ok=True)
        open(os.path.join(ROOT, "all", size + ".ressources"), "wb").write(buf.getvalue())
        json.dump(race_list + evo_list, open(os.path.join(ROOT, "all", size + ".images.json"), "w"))
        print(size, len(names), "pictures")


if __name__ == "__main__":
    main()
