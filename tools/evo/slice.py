"""Cuts the Apex Evo dash's picture layers (from tools/evo/extract.js) into the SimHub
dashboard's pictures (in a zip): the background of each variant, the rev band in slices (lit, lit with
the leading edge, redline zone), the boost arc in wedges, the fuel bar in steps, the shift
lights, indicators, telltales, the car and the gear chevrons. Writes data/simhub/evo/<size>.images.json, <size>.ressources and layout.json (where everything is).

    node tools/evo/extract.js && python3 tools/evo/slice.py
"""

import hashlib
import io
import json
import math
import os
import zipfile

from PIL import Image, ImageChops, ImageDraw, ImageFilter

HERE = os.path.dirname(__file__)
LAYERS = os.path.join(HERE, "..", "..", "target", "evo-layers")
OUT = os.path.join(HERE, "..", "..", "data", "simhub", "evo")
K = 2  # the layers are at 2x
BAND, BOOST, FUEL = 64, 60, 24


def crop(im, r, pad=0):
    """`r` (page px) grown by `pad`, cut from a 2x layer; and the page rect it covers."""
    x, y, w, h = r[0] - pad, r[1] - pad, r[2] + 2 * pad, r[3] + 2 * pad
    box = [round(v * K) for v in (x, y, x + w, y + h)]
    # Never past the page's edges.
    box = (max(0, box[0]), max(0, box[1]), min(im.size[0], box[2]), min(im.size[1], box[3]))
    return im.crop(box), [box[0] / K, box[1] / K, (box[2] - box[0]) / K, (box[3] - box[1]) / K]


def masked(im, mask):
    out = im.copy()
    out.putalpha(ImageChops.multiply(im.getchannel("A"), mask))
    return out


def tight(im, r):
    """Trim the clear edges off a cut, keeping its page rect right (on whole page pixels, so
    pictures side by side meet without a seam)."""
    bb = im.getchannel("A").getbbox()
    if not bb:
        return None, None
    bb = (bb[0] // K * K, bb[1] // K * K, min(im.size[0], -(-bb[2] // K) * K), min(im.size[1], -(-bb[3] // K) * K))
    return im.crop(bb), [r[0] + bb[0] / K, r[1] + bb[1] / K, (bb[2] - bb[0]) / K, (bb[3] - bb[1]) / K]


def main():
    layout = json.load(open(os.path.join(LAYERS, "layout.json")))
    out_layout = {}
    for size, variants in layout.items():
        d = os.path.join(LAYERS, size)
        L = lambda n: Image.open(os.path.join(d, n + ".png")).convert("RGBA")
        pics = {}
        place = {}
        a = variants["a-timing"]
        for v in variants:
            pics["bg_" + v[0]] = L("bg_" + v)
        # Shift lights: each lit (its colour) and blue (the shift point).
        lit, blue = L("pills"), L("pills_blue")
        place["pills"] = []
        for i, r in enumerate(a["pills"]):
            im, rr = crop(lit, r, 6)
            pics[f"pill{i}"] = im
            pics[f"pillb{i}"] = crop(blue, r, 6)[0]
            place["pills"].append(rr)
        # Indicators.
        ind = L("indicators")
        place["indicators"] = []
        for i, r in enumerate(a["indicators"]):
            im, rr = crop(ind, r, 18)
            pics[f"ind{i}"] = im
            place["indicators"].append(rr)
        # Telltales, lit.
        tl = L("tells")
        place["tells"] = []
        for i, r in enumerate(a["tells"]):
            im, rr = crop(tl, r, 8)
            # Only its own glow: cut off at halfway to the ones beside it in the row.
            m = Image.new("L", im.size, 255)
            md = ImageDraw.Draw(m)
            for j, o in enumerate(a["tells"]):
                if j == i or o[1] >= r[1] + r[3] or o[1] + o[3] <= r[1]:
                    continue
                if o[0] >= r[0] + r[2]:
                    cut = (r[0] + r[2] + o[0]) / 2
                    x = round((cut - rr[0]) * K)
                    if x < im.size[0]:
                        md.rectangle([max(0, x), 0, im.size[0], im.size[1]], fill=0)
                elif o[0] + o[2] <= r[0]:
                    cut = (o[0] + o[2] + r[0]) / 2
                    x = round((cut - rr[0]) * K)
                    if x > 0:
                        md.rectangle([0, 0, x - 1, im.size[1]], fill=0)
            im = masked(im, m)
            pics[f"tell{i}"] = im
            place["tells"].append(rr)
        # The car, over its tyres; the gear chevrons.
        im, rr = tight(*crop(L("car"), a["car"]["r"], 4))
        pics["car"], place["car"] = im, rr
        im, rr = tight(*crop(L("chevron"), a["chevron"], 3))
        pics["chev_up"], pics["chev_down"] = im, im.transpose(Image.FLIP_TOP_BOTTOM)
        place["chevron"] = rr
        # The rev band in slices across: lit, lit with the leading edge, redline zone.
        bl, br = L("band_lit"), L("band_red")
        bb = bl.getchannel("A").getbbox()
        x0, y0, x1, y1 = bb[0] / K, bb[1] / K, bb[2] / K, bb[3] / K
        # Slices on whole page pixels, side by side.
        xs = [round(x0 + (x1 - x0) * i / BAND) for i in range(BAND + 1)]
        place["band"] = {"x0": x0, "x1": x1, "slices": []}
        for i in range(BAND):
            r = [xs[i], int(y0), xs[i + 1] - xs[i], math.ceil(y1) - int(y0)]
            li, rr = crop(bl, r)
            li, r2 = tight(li, rr)
            if li is None:
                continue
            rd = crop(br, r2)[0]
            # The leading edge: a bright line at its right, with a soft glow before it.
            e = li.copy()
            w, h = e.size
            glow = Image.new("RGBA", e.size, (255, 255, 255, 0))
            gd = ImageDraw.Draw(glow)
            for x in range(w):
                t = x / max(1, w - 1)
                gd.line([(x, 0), (x, h)], fill=(255, 255, 255, int(255 * (0.15 + 0.85 * t ** 6))))
            e = Image.alpha_composite(e, masked(glow, li.getchannel("A")))
            k = len(place["band"]["slices"])
            pics[f"band{k}"], pics[f"bandr{k}"], pics[f"bande{k}"] = li, rd, e
            place["band"]["slices"].append({"r": r2, "f": (r2[0] + r2[2] - x0) / (x1 - x0)})
        # The boost arc in wedges round its centre (270°, from bottom left).
        bo = L("boost")
        c, rad, st = a["boost"]["centre"], a["boost"]["radius"], a["boost"]["stroke"]
        cx, cy = c[0] * K, c[1] * K
        place["boost"] = []
        for i in range(BOOST):
            a0, a1 = math.radians(135 + 270 * i / BOOST), math.radians(135 + 270 * (i + 1) / BOOST)
            m = Image.new("L", bo.size, 0)  # hard edges: the wedges meet exactly
            R = (rad + st) * K
            pts = [(cx, cy)] + [(cx + R * math.cos(a0 + (a1 - a0) * t / 8), cy + R * math.sin(a0 + (a1 - a0) * t / 8)) for t in range(9)]
            ImageDraw.Draw(m).polygon(pts, fill=255)
            im, rr = tight(masked(bo, m), [0, 0, bo.size[0] / K, bo.size[1] / K])
            if im is None:
                continue
            pics[f"boost{len(place['boost'])}"] = im
            place["boost"].append(rr)
        # The fuel bar in steps (from the bottom, or from the left).
        fu = L("fuel")
        t = a["fuel"]["track"]
        place["fuel"] = []
        for i in range(FUEL):
            if a["fuel"]["vertical"]:
                ys = [round(t[1] + t[3] * (FUEL - j) / FUEL) for j in (i, i + 1)]
                r = [math.floor(t[0]), ys[1], math.ceil(t[2]) + 1, ys[0] - ys[1]]
            else:
                xs2 = [round(t[0] + t[2] * j / FUEL) for j in (i, i + 1)]
                r = [xs2[0], math.floor(t[1]), xs2[1] - xs2[0], math.ceil(t[3]) + 1]
            im, rr = tight(*crop(fu, r))
            if im is None:
                continue
            pics[f"fuel{len(place['fuel'])}"] = im
            place["fuel"].append(rr)
        out_layout[size] = {"place": place, "a-timing": variants["a-timing"], "b-car": variants["b-car"]}
        # Write them, and the zip SimHub reads them from.
        pd = os.path.join(LAYERS, "pictures", size)
        os.makedirs(pd, exist_ok=True)
        for f in os.listdir(pd):
            os.remove(os.path.join(pd, f))
        listed, buf = [], io.BytesIO()
        with zipfile.ZipFile(buf, "w", zipfile.ZIP_DEFLATED) as z:
            for name in sorted(pics):
                b = io.BytesIO()
                pics[name].save(b, "PNG", optimize=True)
                data = b.getvalue()
                open(os.path.join(pd, name + ".png"), "wb").write(data)
                info = zipfile.ZipInfo(name + ".png", date_time=(2026, 1, 1, 0, 0, 0))
                info.compress_type = zipfile.ZIP_DEFLATED
                z.writestr(info, data)
                w, h = pics[name].size
                listed.append({"Name": name, "Extension": ".png", "Modified": False, "Optimized": False, "Width": w, "Height": h, "Length": len(data), "MD5": hashlib.md5(data).hexdigest()})
        open(os.path.join(OUT, size + ".ressources"), "wb").write(buf.getvalue())
        json.dump(listed, open(os.path.join(OUT, size + ".images.json"), "w"))
        print(size, len(listed), "pictures,", len(buf.getvalue()) // 1024, "KB")
    json.dump(out_layout, open(os.path.join(OUT, "layout.json"), "w"))


if __name__ == "__main__":
    main()
