"""Writes ui/static/assets/classes/glyphs.json: Poppins Bold's letters as SVG paths, at the size
and spacing of the class badges in badges.json, so the app can make a badge for any class name in
the same style (ui/src/lib/classBadges.ts).

    python3 tools/class_badge_glyphs.py path/to/Poppins-Bold.ttf

Poppins: SIL Open Font License (ui/static/assets/classes/Poppins-OFL.txt).
"""

import json
import os
import sys

from fontTools.pens.boundsPen import BoundsPen
from fontTools.pens.svgPathPen import SVGPathPen
from fontTools.pens.transformPen import TransformPen
from fontTools.ttLib import TTFont

OUT = os.path.join(os.path.dirname(__file__), "..", "ui", "static", "assets", "classes", "glyphs.json")
# The badges' letters: capitals 95.6 high (Poppins' 700 units).
SCALE = 95.6 / 700
CHARS = (
    "ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789 -.,/+&!?'#():_"
    "ÀÁÂÃÄÅÆÇÈÉÊËÌÍÎÏÐÑÒÓÔÕÖØÙÚÛÜÝÞŒŠŽŸĆČĐĘŁŃŚŹŻŘŮĚĞİŞ"
)


def num(v):
    return f"{v:.1f}".rstrip("0").rstrip(".")


def main(font):
    f = TTFont(font)
    gs = f.getGlyphSet()
    cmap = f.getBestCmap()
    hmtx = f["hmtx"]
    glyphs = {}
    for c in CHARS:
        if ord(c) not in cmap:
            continue
        g = cmap[ord(c)]
        pen = SVGPathPen(gs, ntos=num)
        gs[g].draw(TransformPen(pen, (SCALE, 0, 0, -SCALE, 0, 0)))
        bp = BoundsPen(gs)
        gs[g].draw(bp)
        b = bp.bounds
        glyphs[c] = {
            "d": pen.getCommands(),
            "adv": round(hmtx[g][0] * SCALE, 2),
            # Ink from the glyph's origin (none for a space).
            "x0": round(b[0] * SCALE, 2) if b else None,
            "x1": round(b[2] * SCALE, 2) if b else None,
        }
    out = {
        # As the badges in badges.json: 160 high, the text's baseline at 128, its ink 62.9 in
        # from each end, the letters 1.78 closer than the font has them, the outline drawn
        # 4.22 wide (round joins), the ends slanted 44.8 across.
        "height": 160,
        "baseline": 128,
        "margin": 62.9,
        "spacing": -1.78,
        "stroke": 4.22,
        "slant": 44.8,
        "glyphs": glyphs,
    }
    with open(OUT, "w", encoding="utf-8") as fh:
        json.dump(out, fh, ensure_ascii=False, separators=(",", ":"))
    print(f"{len(glyphs)} glyphs, {os.path.getsize(OUT) // 1024} KB")


if __name__ == "__main__":
    main(sys.argv[1])
