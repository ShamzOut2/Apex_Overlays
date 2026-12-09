"""Draws the SimHub race dashboard's images: the slanted shapes, the gear box and the fades
SimHub's own items cannot draw smoothly. Writes data/simhub/images/*.png, the zip SimHub reads
them from (data/simhub/race.ressources) and their list (data/simhub/images.json).

    python3 tools/simhub_images.py

Every image is drawn at twice its size on the dashboard (sharp on a bigger screen), three
times over that and scaled down, so its edges are smooth.
"""

import hashlib
import io
import json
import math
import os
import zipfile

from PIL import Image, ImageChops, ImageDraw, ImageFilter

ROOT = os.path.join(os.path.dirname(__file__), "..", "data", "simhub")
OUT = 2  # pixels per dashboard pixel
SS = 3  # supersampling

BG = (11, 12, 16)
PANEL = (18, 19, 24)
CELL = (27, 29, 35)
STRIPE = (22, 24, 29)

images = {}


def rgb(h):
    h = h.lstrip("#")
    return tuple(int(h[i : i + 2], 16) for i in (0, 2, 4))


def canvas(w, h):
    return Image.new("RGBA", (round(w * OUT * SS), round(h * OUT * SS)), (0, 0, 0, 0))


def pts(p):
    k = OUT * SS
    return [(x * k, y * k) for x, y in p]


def done(name, im):
    w, h = im.size
    images[name] = im.resize((w // SS, h // SS), Image.LANCZOS)


def shape(name, w, h, poly, color):
    im = canvas(w, h)
    ImageDraw.Draw(im).polygon(pts(poly), fill=color + (255,))
    done(name, im)


def outline_mask(w, h, poly, width):
    """The polygon's outline, `width` dashboard px, as a mask."""
    m = Image.new("L", canvas(w, h).size, 0)
    d = ImageDraw.Draw(m)
    p = pts(poly)
    d.line(p + [p[0], p[1]], fill=255, width=round(width * OUT * SS), joint="curve")
    return m


def gear_box(name, line, glow, fill=None, heat=None):
    # The box's corners inside the image (the image is the gear box's item, 324 x 218).
    w, h = 324, 218
    poly = [(59, 15), (309, 15), (267, 203), (15, 203)]
    im = canvas(w, h)
    k = OUT * SS
    if fill:
        f = Image.new("L", im.size, 0)
        ImageDraw.Draw(f).polygon(pts(poly), fill=255)
        layer = Image.new("RGBA", im.size, fill[:3] + (0,))
        layer.putalpha(f.point(lambda v: v * fill[3] // 255))
        im = Image.alpha_composite(im, layer)
    if heat:
        # A dark red glow in the middle, inside the box.
        f = Image.new("L", im.size, 0)
        ImageDraw.Draw(f).polygon(pts(poly), fill=255)
        r = Image.new("L", im.size, 0)
        cx, cy = 162 * k, 112 * k
        ImageDraw.Draw(r).ellipse((cx - 110 * k, cy - 80 * k, cx + 110 * k, cy + 80 * k), fill=heat[3])
        r = r.filter(ImageFilter.GaussianBlur(45 * k))
        r = ImageChops.multiply(r, f)
        layer = Image.new("RGBA", im.size, heat[:3] + (0,))
        layer.putalpha(r)
        im = Image.alpha_composite(im, layer)
    if glow:
        g = outline_mask(w, h, poly, 5).filter(ImageFilter.GaussianBlur(7 * k))
        layer = Image.new("RGBA", im.size, glow[:3] + (0,))
        layer.putalpha(g.point(lambda v: min(255, v * glow[3] // 140)))
        im = Image.alpha_composite(im, layer)
    o = outline_mask(w, h, poly, 2.2)
    layer = Image.new("RGBA", im.size, line + (0,))
    layer.putalpha(o)
    im = Image.alpha_composite(im, layer)
    done(name, im)


def fade(name, color):
    """Transparent on the left to `color` on the right: laid over a coloured block, the colour
    fades out to the right."""
    w, h = 256, 4
    im = Image.new("RGBA", (w, h), color + (0,))
    for x in range(w):
        t = x / (w - 1)
        a = round(255 * (1 - (1 - t) ** 1.7))
        for y in range(h):
            im.putpixel((x, y), color + (a,))
    images[name] = im


def main():
    # The rev bar's stripes, 14 wide, leaning 20 over 44 (each item is 34 x 44).
    for n, c in [("white", "E9ECF2"), ("green", "2EDB7A"), ("amber", "FFB020"), ("red", "FF4D4D"), ("off", "1C1E25")]:
        shape(f"rev_{n}", 34, 44, [(0, 44), (14, 44), (34, 0), (20, 0)], rgb(c))
    # The shift lights, 34 x 12 leaning 4.
    for n, c in [("green", "2EDB7A"), ("amber", "FFB020"), ("red", "FF4D4D"), ("blue", "3B82F6"), ("off", "1C1E25")]:
        shape(f"light_{n}", 38, 12, [(0, 12), (34, 12), (38, 0), (4, 0)], rgb(c))
    # The incidents bar's segments.
    for n, c in [("amber", "FFB020"), ("red", "FF4D4D"), ("dim", "23262E"), ("dimred", "3A1A20")]:
        shape(f"seg_{n}", 14, 12, [(0, 12), (10, 12), (14, 0), (4, 0)], rgb(c))
    # The gear box: running, ignition off, pit limiter.
    gear_box("gear_on", rgb("FF3B3B"), rgb("FF2A2A") + (150,), heat=rgb("E11D2E") + (120,))
    gear_box("gear_off", rgb("3A3F4A"), None)
    gear_box("gear_pit", rgb("93C5FD"), rgb("3B82F6") + (170,), fill=rgb("1D4ED8") + (235,))
    # The boxes either side and the chips along the bottom, their corners cut.
    shape("panel", 410, 244, [(14, 0), (410, 0), (410, 230), (396, 244), (0, 244), (0, 14)], PANEL)
    shape("chip", 138, 44, [(0, 0), (138, 0), (138, 34), (128, 44), (0, 44)], CELL)
    shape("chip_wide", 211, 44, [(0, 0), (211, 0), (211, 34), (201, 44), (0, 44)], CELL)
    # Fades, over a block of colour, on each background they sit on.
    fade("fade_cell", CELL)
    fade("fade_panel", PANEL)
    fade("fade_stripe", STRIPE)
    # The mark before a box's title: the panel with a slanted hole the accent shows through.
    im = canvas(14, 14)
    ImageDraw.Draw(im).rectangle((0, 0, im.size[0], im.size[1]), fill=PANEL + (255,))
    hole = Image.new("L", im.size, 255)
    ImageDraw.Draw(hole).polygon(pts([(1, 13), (7, 13), (12, 1), (6, 1)]), fill=0)
    im.putalpha(hole)
    done("slash_mask", im)
    # The car number badges: a slanted cut-out laid over a block of the class colour (and the
    # secondary class's), on each background a row has. 36 x 18, leaning 4; with a secondary
    # class, the badge ends at 26 (top) and a tab of the same lean follows, 4 on.
    for over, color in [("panel", PANEL), ("stripe", STRIPE)]:
        for split in (False, True):
            im = canvas(36, 18)
            ImageDraw.Draw(im).rectangle((0, 0, im.size[0], im.size[1]), fill=color + (255,))
            hole = Image.new("L", im.size, 255)
            d = ImageDraw.Draw(hole)
            if split:
                d.polygon(pts([(4, 0), (26, 0), (22, 18), (0, 18)]), fill=0)
                d.polygon(pts([(30, 0), (36, 0), (32, 18), (26, 18)]), fill=0)
            else:
                d.polygon(pts([(4, 0), (36, 0), (32, 18), (0, 18)]), fill=0)
            im.putalpha(hole)
            done(f"badge{'2' if split else ''}_{over}", im)
    # Flags for the track map: yellow, black, the meatball.
    for n in ["yellow", "black", "repair"]:
        im = canvas(16, 12)
        d = ImageDraw.Draw(im)
        k = OUT * SS
        d.rectangle((0, 0, 16 * k - 1, 12 * k - 1), fill=(0, 0, 0, 255))
        inner = (k, k, 15 * k - 1, 11 * k - 1)
        if n == "yellow":
            d.rectangle(inner, fill=rgb("FFD400") + (255,))
        elif n == "black":
            d.rectangle(inner, fill=(255, 255, 255, 255))
            d.rectangle((2 * k, 2 * k, 14 * k - 1, 10 * k - 1), fill=(0, 0, 0, 255))
        else:
            d.rectangle(inner, fill=(255, 255, 255, 255))
            d.rectangle((2 * k, 2 * k, 14 * k - 1, 10 * k - 1), fill=(0, 0, 0, 255))
            d.ellipse((5 * k, 3 * k, 11 * k, 9 * k), fill=rgb("FF7A00") + (255,))
        done(f"flag_{n}", im)

    os.makedirs(os.path.join(ROOT, "images"), exist_ok=True)
    listed = []
    buf = io.BytesIO()
    with zipfile.ZipFile(buf, "w", zipfile.ZIP_DEFLATED) as z:
        for name in sorted(images):
            b = io.BytesIO()
            images[name].save(b, "PNG", optimize=True)
            data = b.getvalue()
            with open(os.path.join(ROOT, "images", name + ".png"), "wb") as f:
                f.write(data)
            info = zipfile.ZipInfo(name + ".png", date_time=(2026, 1, 1, 0, 0, 0))
            info.compress_type = zipfile.ZIP_DEFLATED
            z.writestr(info, data)
            w, h = images[name].size
            listed.append(
                {"Name": name, "Extension": ".png", "Modified": False, "Optimized": False, "Width": w, "Height": h, "Length": len(data), "MD5": hashlib.md5(data).hexdigest()}
            )
    with open(os.path.join(ROOT, "race.ressources"), "wb") as f:
        f.write(buf.getvalue())
    with open(os.path.join(ROOT, "images.json"), "w") as f:
        json.dump(listed, f, indent=1)
        f.write("\n")
    print(len(listed), "images")


if __name__ == "__main__":
    main()
