"""Draws the sign atlas the neon kit cuts its signs, screens, posters and holograms from.

    python tools/art/make_signs.py          (needs Pillow; fonts are the client's own)

Writes client/models/neon/materials/signs.png and signs.json (`{size, cells: {name: {x, y, w, h, does}}}`), which
`tools/blender/neon/nk.py` reads. `does` is how `nk_sign.gdshader` moves it: steady, flicker, scroll or screen. Every brand
and every glyph is ours. To add one, add a line in the right list below, then rebuild every kit that has signs, because the rest may have moved
(`studio art neon`).
"""

import json
import math
import random
from pathlib import Path

from PIL import Image, ImageChops, ImageDraw, ImageFilter, ImageFont

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "client" / "models" / "neon" / "materials"
FONTS = ROOT / "client" / "assets" / "third_party" / "fonts"
BOLD = str(FONTS / "barlow_condensed" / "BarlowCondensed-SemiBold.ttf")
MONO = str(FONTS / "ibm_plex_mono" / "IBMPlexMono-Regular.ttf")
SIZE = 2048
CYAN, GREEN, MAGENTA, AMBER, SODIUM = "#19E6DC", "#C7FF48", "#F05BCE", "#FF9D43", "#FF7A2A"
WARM, RED, WHITE, BLUE, VIOLET = "#FFD9A0", "#FF4A38", "#E6F0FF", "#4F8BFF", "#9A6BFF"
DARK = "#0B0E12"

drawn = []  # (name, image, does), packed tallest first at the end
LATE = {"way_grain": (924, 1812), "coop_emblem": (1312, 1812), "ministry_seal": (1412, 1812), "fill_cyan": (1512, 1812),
        "fill_pink": (1548, 1812), "sign_dream": (1584, 1812), "sign_ministry": (1024, 1964)}  # put in a gap by hand, so nobody else's cell moves


def put(name, image, does="steady"):
    drawn.append((name, image, does))


def pack():
    """Rows of like heights: `(atlas, cells, rows used)`."""
    atlas, cells = Image.new("RGB", (SIZE, SIZE), (0, 0, 0)), {}
    x = y = tall = 0
    for name, image, does in sorted(drawn, key=lambda one: (one[2] == "scroll", -one[1].size[1], -one[1].size[0])):
        w, h = image.size
        if name in LATE:
            continue
        if does == "scroll":  # `nk_sign.gdshader` runs these round, so each is half the atlas wide and starts at a half
            x = 0 if x == 0 else (1024 if x <= 1024 and tall == h else SIZE)
        if x + w > SIZE:
            x, y, tall = 0, y + tall + 4, 0
        if y + h > SIZE:
            raise SystemExit(f"the atlas is full at {name}")
        atlas.paste(image, (x, y))
        cells[name] = {"x": x, "y": y, "w": w, "h": h, "does": does}
        x, tall = x + w + 4, max(tall, h)
    for name, image, does in drawn:
        if name in LATE:
            (at_x, at_y), (w, h) = LATE[name], image.size
            if any(at_x < c["x"] + c["w"] and c["x"] < at_x + w and at_y < c["y"] + c["h"] and c["y"] < at_y + h for c in cells.values()):
                raise SystemExit(f"{name} no longer has its gap")
            atlas.paste(image, (at_x, at_y))
            cells[name] = {"x": at_x, "y": at_y, "w": w, "h": h, "does": does}
    return atlas, cells, y + tall


def font(size, path=BOLD):
    return ImageFont.truetype(path, size)


def fit(text, width, height, path=BOLD):
    size = height
    while size > 8:
        f = font(size, path)
        box = f.getbbox(text)
        if box[2] - box[0] <= width and box[3] - box[1] <= height:
            return f, box
        size -= 2
    return f, box


def lit(image, layer, glow=6, strength=0.8):
    """Lay a drawing over an image with its light spilling round it."""
    spill = layer.filter(ImageFilter.GaussianBlur(glow)).point(lambda v: min(255, int(v * strength)))
    return ImageChops.lighter(ImageChops.add(image, spill), layer)


def middle(d, text, box, colour, path=BOLD, pad=6):
    x0, y0, x1, y1 = box
    f, b = fit(text, x1 - x0 - pad * 2, y1 - y0 - pad * 2, path)
    d.text(((x0 + x1 - b[0] - b[2]) / 2, (y0 + y1 - b[1] - b[3]) / 2), text, font=f, fill=colour)


# -- our own letters: a made-up script, one shape a seed ----------------------------------------------------------------
def glyph(d, box, colour, seed, width=5):
    r = random.Random(seed)
    x0, y0, x1, y1 = box
    X = [x0, (x0 + x1) / 2, x1]
    Y = [y0, y0 + (y1 - y0) / 3, y0 + (y1 - y0) * 2 / 3, y1]
    d.line([(X[0], Y[r.choice((0, 1))]), (X[2], Y[r.choice((0, 1))])], fill=colour, width=width)
    d.line([(X[r.choice((0, 1))], Y[0]), (X[r.choice((0, 1))], Y[3])], fill=colour, width=width)
    for _ in range(r.choice((2, 3))):
        a = (r.choice(X), r.choice(Y))
        b = (r.choice(X), a[1]) if r.random() < 0.5 else (a[0], r.choice(Y))
        d.line([a, b], fill=colour, width=width)
    if r.random() < 0.45:
        cx, cy, k = X[1], Y[r.choice((1, 2))], (x1 - x0) * 0.2
        d.ellipse([cx - k, cy - k, cx + k, cy + k], outline=colour, width=width)
    if r.random() < 0.3:
        d.rectangle([X[2] - width, Y[3] - width, X[2] + 1, Y[3] + 1], fill=colour)


def glyphs(d, box, count, colour, seed, down=False, width=5):
    x0, y0, x1, y1 = box
    for i in range(count):
        if down:
            h = (y1 - y0) / count
            glyph(d, (x0, y0 + i * h + h * 0.12, x1, y0 + (i + 1) * h - h * 0.12), colour, seed * 31 + i, width)
        else:
            w = (x1 - x0) / count
            glyph(d, (x0 + i * w + w * 0.14, y0, x0 + (i + 1) * w - w * 0.14, y1), colour, seed * 31 + i, width)


ICONS = {}


def icon(name):
    def keep(f):
        ICONS[name] = f
        return f
    return keep


@icon("bowl")
def _(d, x, y, r, c, w):
    d.pieslice([x - r, y - r * 0.9, x + r, y + r], 0, 180, outline=c, width=w)
    d.line([(x - r * 1.1, y), (x + r * 1.1, y)], fill=c, width=w)
    for k in (-0.4, 0, 0.4):
        d.arc([x + k * r - r * .15, y - r, x + k * r + r * .15, y - r * .2], 90, 300, fill=c, width=w)


@icon("bolt")
def _(d, x, y, r, c, w):
    d.polygon([(x + r * .2, y - r), (x - r * .55, y + r * .15), (x - r * .05, y + r * .15), (x - r * .2, y + r), (x + r * .55, y - r * .2), (x + r * .05, y - r * .2)], fill=c)


@icon("cross")
def _(d, x, y, r, c, w):
    d.rectangle([x - r * .28, y - r, x + r * .28, y + r], fill=c)
    d.rectangle([x - r, y - r * .28, x + r, y + r * .28], fill=c)


@icon("eye")
def _(d, x, y, r, c, w):
    d.arc([x - r * 1.2, y - r * .9, x + r * 1.2, y + r * 1.3], 200, 340, fill=c, width=w)
    d.arc([x - r * 1.2, y - r * 1.3, x + r * 1.2, y + r * .9], 20, 160, fill=c, width=w)
    d.ellipse([x - r * .4, y - r * .4, x + r * .4, y + r * .4], outline=c, width=w)
    d.ellipse([x - r * .12, y - r * .12, x + r * .12, y + r * .12], fill=c)


@icon("gear")
def _(d, x, y, r, c, w):
    for a in range(0, 360, 45):
        t = math.radians(a)
        d.line([(x + math.cos(t) * r * .6, y + math.sin(t) * r * .6), (x + math.cos(t) * r, y + math.sin(t) * r)], fill=c, width=w * 2)
    d.ellipse([x - r * .7, y - r * .7, x + r * .7, y + r * .7], outline=c, width=w * 2)


@icon("hand")
def _(d, x, y, r, c, w):
    d.rounded_rectangle([x - r * .5, y - r * .1, x + r * .45, y + r], 6, outline=c, width=w)
    for i in range(4):
        fx = x - r * .5 + i * r * .25
        d.line([(fx + 2, y - r * .1), (fx + 2, y - r * (0.75 if i in (1, 2) else .55))], fill=c, width=w + 1)
    d.line([(x + r * .45, y + r * .45), (x + r * .85, y)], fill=c, width=w + 1)
    d.ellipse([x - r * .15, y + r * .3, x + r * .1, y + r * .55], fill=c)


@icon("moon")
def _(d, x, y, r, c, w):
    d.arc([x - r, y - r, x + r, y + r], 40, 320, fill=c, width=w * 2)
    d.arc([x - r * .3, y - r * .75, x + r * 1.2, y + r * .75], 100, 260, fill=c, width=w * 2)


@icon("fish")
def _(d, x, y, r, c, w):
    d.ellipse([x - r, y - r * .5, x + r * .55, y + r * .5], outline=c, width=w)
    d.polygon([(x + r * .5, y), (x + r * 1.1, y - r * .5), (x + r * 1.1, y + r * .5)], outline=c)
    d.ellipse([x - r * .65, y - r * .15, x - r * .45, y + r * .05], fill=c)


@icon("ring")
def _(d, x, y, r, c, w):
    d.ellipse([x - r, y - r, x + r, y + r], outline=c, width=w)
    d.ellipse([x - r * .55, y - r * .55, x + r * .55, y + r * .55], outline=c, width=w)


@icon("tower")
def _(d, x, y, r, c, w):
    for k, (a, b) in enumerate([(1.0, 1.0), (.72, .45), (.45, -.1), (.2, -.6)]):
        d.rectangle([x - r * a, y + r * (b - .5), x + r * a, y + r * b], fill=c)


def shop(name, text, colour, pic=None, second=None, seed=0, does="steady", face=DARK, border=True):
    w, h = 384, 96
    im = Image.new("RGB", (w, h), face)
    ly = Image.new("RGB", (w, h))
    d = ImageDraw.Draw(ly)
    x = 12
    if pic:
        ICONS[pic](d, 48, h // 2, 27, second or colour, 4)
        x = 88
    if border:
        d.rounded_rectangle([4, 4, w - 5, h - 5], 9, outline=second or colour, width=3)
    middle(d, text, (x, 6, w - 74 if seed else w - 10, h - 6), colour, pad=8)
    if seed:
        glyphs(d, (w - 66, 20, w - 14, h - 20), 2, second or colour, seed, width=4)
    put(name, lit(im, ly), does)


def blade(name, colour, second, seed, text=None, does="steady", pic=None, n=5):
    w, h = 96, 384
    im = Image.new("RGB", (w, h), DARK)
    ly = Image.new("RGB", (w, h))
    d = ImageDraw.Draw(ly)
    d.rounded_rectangle([4, 4, w - 5, h - 5], 10, outline=second, width=3)
    top = 16
    if pic:
        ICONS[pic](d, w // 2, 52, 26, second, 4)
        top = 92
    if text:
        step = (h - top - 14) / len(text)
        for i, ch in enumerate(text):
            middle(d, ch, (8, top + i * step, w - 8, top + (i + 1) * step), colour, pad=2)
    else:
        glyphs(d, (22, top, w - 22, h - 16), n, colour, seed, True, 6)
    put(name, lit(im, ly), does)


def poster(name, top, title, line, colour, ink, pic, seed):
    w, h = 192, 288
    im = Image.new("RGB", (w, h), top)
    d = ImageDraw.Draw(im)
    r = random.Random(seed)
    base = Image.new("RGB", (w, h), colour)
    ramp = Image.linear_gradient("L").resize((w, h))
    im = Image.composite(base, im, ramp)
    d = ImageDraw.Draw(im)
    for k in range(3):
        rr = 34 + k * 17
        d.ellipse([w / 2 - rr, 100 - rr, w / 2 + rr, 100 + rr], outline=ink, width=1)
    ICONS[pic](d, w // 2, 100, 40, ink, 5)
    middle(d, title, (8, 178, w - 8, 226), ink, pad=2)
    middle(d, line, (12, 228, w - 12, 250), ink, MONO, 1)
    glyphs(d, (20, 258, w - 20, 276), 9, ink, seed, width=2)
    d.rectangle([0, 0, w - 1, h - 1], outline=ink, width=2)
    put(name, im)


def board(name, title, line, a, b, ink, pic, seed, does="steady", size=(640, 320)):
    w, h = size
    im = Image.composite(Image.new("RGB", (w, h), b), Image.new("RGB", (w, h), a),
                         Image.linear_gradient("L").rotate(90).resize((w, h)))
    ly = Image.new("RGB", (w, h))
    d = ImageDraw.Draw(ly)
    cx, cy, r = int(h * .52), h // 2, int(h * .3)
    for k in range(5):
        rr = r + 10 + k * 13
        d.arc([cx - rr, cy - rr, cx + rr, cy + rr], 20 * k + seed * 40, 20 * k + seed * 40 + 210, fill=ink, width=2)
    ICONS[pic](d, cx, cy, int(r * .78), ink, 8)
    middle(d, title, (h + 6, h * .16, w - 20, h * .56), ink)
    middle(d, line, (h + 6, h * .58, w - 20, h * .7), ink, MONO, 2)
    glyphs(d, (h + 20, h * .78, w - 30, h * .9), 11, ink, seed, width=3)
    put(name, lit(im, ly, 10, .6), does)


def screen(name, colour, draw, w=192, h=144, does="screen"):
    im = Image.new("RGB", (w, h), "#071013")
    ly = Image.new("RGB", (w, h))
    draw(ImageDraw.Draw(ly), w, h, colour)
    put(name, lit(im, ly, 3, .5), does)


def ticker(name, text, colour):
    """A line of lamps that runs along: it must join itself, so the words are spread over exactly one cell."""
    w, h = 1020, 48
    im = Image.new("RGB", (w, h), DARK)
    ly = Image.new("RGB", (w, h))
    middle(ImageDraw.Draw(ly), text, (0, 0, w, h), colour, MONO, 7)
    put(name, lit(im, ly, 3, .7), "scroll")


def holo(name, colour, draw, w=256, h=256):
    im = Image.new("RGB", (w, h))
    ly = Image.new("RGB", (w, h))
    draw(ImageDraw.Draw(ly), w, h, colour)
    put(name, lit(im, ly, 7, .9), "steady")


def sticker(name, draw, w=64, h=64):
    im = Image.new("RGB", (w, h), "#15181C")
    draw(ImageDraw.Draw(im), w, h)
    put(name, im)


# ---- shop signs ----
for args in [
    ("shop_noodles", "NOODLES", RED, "bowl", WARM, 3), ("shop_broth", "HOT BROTH", AMBER, "bowl", RED, 4),
    ("shop_parts", "PARTS", CYAN, "gear", WHITE, 5), ("shop_repair", "REPAIR", AMBER, "gear", CYAN, 6),
    ("shop_clinic", "CLINIC", WHITE, "cross", CYAN, 7), ("shop_chrome", "CHROME", MAGENTA, "hand", CYAN, 8),
    ("shop_bank", "STRONGBOX", CYAN, "ring", WHITE, 9), ("shop_rooms", "ROOMS", VIOLET, "moon", MAGENTA, 10),
    ("shop_charge", "CHARGE", GREEN, "bolt", GREEN, 11), ("shop_fish", "CANAL FISH", BLUE, "fish", CYAN, 12),
    ("shop_optics", "OPTICS", CYAN, "eye", MAGENTA, 13), ("shop_loans", "LOANS", RED, None, WARM, 14),
]:
    shop(args[0], args[1], args[2], args[3], args[4], args[5])
shop("shop_bar", "LAST SHIFT", MAGENTA, "moon", BLUE, 0, "flicker")
shop("shop_general", "GENERAL", WARM, None, AMBER, 15)
shop("shop_signal", "SIGNAL", GREEN, "bolt", CYAN, 16, "flicker")
shop("shop_closed", "CLOSED", "#5A2620", None, "#3A1C18", 17)
shop("shop_open", "OPEN", GREEN, None, GREEN, 0, "flicker")
shop("shop_tea", "SLOW TEA", GREEN, "bowl", WARM, 18)
# ---- the Line, the tower and the street ----
shop("way_line", "THE LINE", WHITE, "ring", AMBER, 0, "steady", "#10243A")
shop("way_tower", "TOWER GATE", WHITE, "tower", RED, 0, "steady", "#2A1010")
shop("way_market", "MARKET", WHITE, "bowl", GREEN, 0, "steady", "#0F2A1C")
shop("way_concord", "CONCORD", WHITE, "tower", CYAN, 0)
# ---- blades ----
blade("blade_hotel", MAGENTA, CYAN, 1, "HOTEL")
blade("blade_loans", RED, WARM, 2, "LOANS", "flicker")
blade("blade_noodle", WARM, RED, 3, None, "steady", "bowl", 4)
blade("blade_parts", CYAN, AMBER, 4, "PARTS", "steady")
blade("blade_glyph_a", MAGENTA, VIOLET, 5)
blade("blade_glyph_b", CYAN, BLUE, 6, None, "flicker")
blade("blade_glyph_c", AMBER, RED, 7)
blade("blade_glyph_d", GREEN, CYAN, 8)
blade("blade_glyph_e", WHITE, RED, 9)
blade("blade_eye", CYAN, MAGENTA, 10, None, "steady", "eye", 4)
blade("blade_moon", VIOLET, BLUE, 11, None, "steady", "moon", 4)
# ---- posters ----
poster("poster_concord", "#0E2C3C", "HOME IS UP", "concord residences", "#2C8C94", "#EAF6F2", "tower", 1)
poster("poster_halcyon", "#1B1038", "SLEEP MORE", "halcyon. from 9 scrip", "#7A4A9C", "#F4E6FF", "moon", 2)
poster("poster_volt", "#23300A", "VOLT", "wake up twice", "#8CBF1E", "#101408", "bolt", 3)
poster("poster_kestrel", "#3A0E0C", "KESTREL", "we saw that", "#B8402C", "#FFEBDC", "eye", 4)
poster("poster_moss", "#10281A", "MOSS & CO", "grown, not found", "#4E8C54", "#EAF4DC", "fish", 5)
poster("poster_missing", "#B9B3A0", "MISSING", "last seen: floor 40", "#8E8874", "#2A2620", "eye", 6)
poster("poster_union", "#5A1E10", "HOLD THE LINE", "salvage union", "#C4602C", "#FFE8C8", "gear", 7)
poster("poster_tidewell", "#0A2038", "TIDEWELL", "water you can afford", "#2E74A8", "#E4F2FF", "ring", 8)
# ---- big boards ----
board("board_concord", "CONCORD", "everything you need is upstairs", "#0A2430", "#1C6A74", WHITE, "tower", 1)
board("board_halcyon", "HALCYON", "dream on someone else's time", "#160C30", "#5C2C7C", "#FFDDF6", "moon", 2, "flicker")
board("board_volt", "VOLT", "sleep is a design flaw", "#141C06", "#5E8410", GREEN, "bolt", 3)
board("board_chrome", "CHROME & SON", "hands, eyes, second thoughts", "#2A0A22", "#8A2A6C", "#FFE2F4", "hand", 4)
# ---- screens ----


def _text(lines):
    def draw(d, w, h, c):
        for i, line in enumerate(lines):
            d.text((8, 6 + i * 17), line, font=font(14, MONO), fill=c)
    return draw


def _wave(d, w, h, c):
    d.line([(x, h / 2 + math.sin(x * .09) * math.sin(x * .021) * h * .33) for x in range(8, w - 8)], fill=c, width=3)
    for x in range(8, w, 23):
        d.line([(x, h - 14), (x, h - 8)], fill=c, width=1)
    d.rectangle([4, 4, w - 5, h - 5], outline=c, width=1)


def _map(d, w, h, c):
    r = random.Random(4)
    for x in range(12, w - 10, 26):
        for y in range(12, h - 10, 22):
            if r.random() < .75:
                d.rectangle([x, y, x + r.randint(10, 20), y + r.randint(8, 16)], outline=c, width=1)
    d.line([(0, h * .6), (w * .5, h * .55), (w, h * .3)], fill=RED, width=3)
    d.ellipse([w * .5 - 5, h * .55 - 5, w * .5 + 5, h * .55 + 5], fill=WHITE)


def _bars(d, w, h, c):
    r = random.Random(9)
    for i in range(11):
        k = r.uniform(.15, .85) * (h - 20)
        d.rectangle([10 + i * 16, h - 8 - k, 20 + i * 16, h - 8], fill=c if i != 7 else RED)


def _cctv(d, w, h, c):
    d.polygon([(0, h), (w * .4, h * .35), (w * .6, h * .35), (w, h)], outline=c)
    d.rectangle([w * .43, h * .3, w * .5, h * .62], fill=c)
    d.ellipse([w * .44, h * .2, w * .49, h * .3], fill=c)
    d.text((6, 4), "CAM 04", font=font(13, MONO), fill=c)
    d.rectangle([w - 18, 6, w - 8, 16], fill=RED)


screen("screen_boot", GREEN, _text(["> resident?", "  not found", "> resident?", "  not found", "> resident?", "  _"]))
screen("screen_bank", CYAN, _text(["STRONGBOX v9", "balance  ----", "please hold", "your place in", "queue: 1", "> _"]))
screen("screen_wave", CYAN, _wave)
screen("screen_map", AMBER, _map)
screen("screen_bars", AMBER, _bars)
screen("screen_cctv", WHITE, _cctv)
screen("screen_error", RED, _text(["SUPPLY FAULT", "0x4C 0x49 0x4E", "call your", "administrator", "(deceased)"]))
screen("screen_trains", AMBER, _text(["EAST   delayed", "WEST   delayed", "CITY   02:14", "ALL    sorry"]))
screen("screen_med", CYAN, lambda d, w, h, c: (_wave(d, w, h * .7, c), d.text((10, h - 34), "98  61  ok-ish", font=font(18, MONO), fill=GREEN)))
# ---- running lights ----
ticker("ticker_news", "TOWER GATE OPEN TO SALVAGE  //  RAIN UNTIL FURTHER NOTICE  //  ", AMBER)
ticker("ticker_line", "NO SERVICE TO FLOORS 2-200  //  MIND THE DOORS  //  MIND THEM  //  ", RED)
ticker("ticker_trade", "SCRAP 4  WIRE 7  CELLS 22  FISH 3  HOPE N/A  //  SCRAP 4  WIRE 7  ", GREEN)
# ---- holograms ----


def _koi(d, w, h, c):
    body = [(w * .5 + math.sin(t * .1) * 34 + s * (30 * math.sin(min(t / 40, 1) * math.pi * .62) if t < 80 else 8), 26 + t * 1.9)
            for s, ts in ((1, range(0, 90)), (-1, range(89, -1, -1))) for t in ts]
    d.line(body + body[:1], fill=c, width=4)
    d.polygon([(w * .5 + 14, 196), (w * .5 - 30, 246), (w * .5 + 8, 226), (w * .5 + 50, 248)], outline=c)
    for y in range(60, 180, 16):
        d.arc([w * .36, y, w * .6, y + 22], 20, 160, fill=c, width=2)
    d.polygon([(w * .66, 92), (w * .9, 128), (w * .64, 124)], outline=c)
    d.polygon([(w * .36, 92), (w * .14, 128), (w * .4, 124)], outline=c)
    d.ellipse([w * .55, 42, w * .6, 54], fill=WHITE)


def _face(d, w, h, c):
    d.arc([w * .2, h * .06, w * .8, h * .8], 150, 390, fill=c, width=5)
    d.line([(w * .23, h * .56), (w * .36, h * .82), (w * .5, h * .9), (w * .64, h * .82), (w * .77, h * .56)], fill=c, width=5)
    for x in (.37, .63):
        ICONS["eye"](d, w * x, h * .46, 17, WHITE, 3)
    d.line([(w * .5, h * .46), (w * .47, h * .62), (w * .53, h * .63)], fill=c, width=3)
    d.arc([w * .4, h * .66, w * .6, h * .77], 20, 160, fill=RED, width=5)
    for k in range(6):
        d.line([(w * .22, h * (.2 + k * .05)), (w * .78, h * (.16 + k * .02))], fill=c, width=2)


def _lotus(d, w, h, c):
    for a in range(-75, 76, 25):
        t = math.radians(a - 90)
        x, y = w / 2 + math.cos(t) * 92, h * .8 + math.sin(t) * 120
        n = (-math.sin(t) * 24, math.cos(t) * 24)
        m = ((w / 2 + x) / 2, (h * .8 + y) / 2)
        d.line([(w / 2, h * .8), (m[0] + n[0], m[1] + n[1]), (x, y), (m[0] - n[0], m[1] - n[1]), (w / 2, h * .8)], fill=c, width=4)
    d.arc([w * .1, h * .72, w * .9, h * .96], 0, 180, fill=c, width=3)


def _ring(d, w, h, c):
    for k, n in ((110, 48), (84, 30), (58, 12)):
        for i in range(n):
            a = i * 360 / n
            d.arc([w / 2 - k, h / 2 - k, w / 2 + k, h / 2 + k], a, a + 230 / n, fill=c, width=7 if k == 84 else 3)
    ICONS["tower"](d, w / 2, h / 2 + 6, 30, WHITE, 4)


holo("holo_koi", AMBER, _koi)
holo("holo_face", MAGENTA, _face)
holo("holo_lotus", CYAN, _lotus)
holo("holo_ring", CYAN, _ring)
holo("holo_arrow", AMBER, lambda d, w, h, c: [d.line([(w * .25, y + 40), (w * .5, y), (w * .75, y + 40)], fill=c, width=14) for y in (40, 100, 160)], 128 * 2, 256)
# ---- stickers and paint ----
sticker("sticker_volt", lambda d, w, h: (d.polygon([(w / 2, 4), (w - 4, h - 6), (4, h - 6)], fill="#D8A020"), ICONS["bolt"](d, w / 2, h * .62, 17, "#15181C", 2)))
sticker("sticker_eye", lambda d, w, h: (d.ellipse([3, 3, w - 3, h - 3], fill="#B83A2A"), ICONS["eye"](d, w / 2, h / 2, 20, "#F4E8D8", 3)))
sticker("sticker_union", lambda d, w, h: (d.rectangle([2, 2, w - 3, h - 3], fill="#C4602C"), ICONS["gear"](d, w / 2, h / 2, 20, "#1A1410", 3)))
sticker("sticker_no", lambda d, w, h: (d.ellipse([3, 3, w - 3, h - 3], fill="#E8E4DA", outline="#B02A20", width=8), d.line([(14, 14), (w - 14, h - 14)], fill="#B02A20", width=8)))
sticker("hazard", lambda d, w, h: [d.polygon([(x, h), (x + 32, h), (x + 32 + h, 0), (x + h, 0)], fill="#C89A20") for x in range(-128, w, 64)], 256, 64)


def _tag(seed, colour):
    def draw(d, w, h):
        d.rectangle([0, 0, w, h], fill="#000000")
        r = random.Random(seed)
        last = (10, h * .6)
        for i in range(9):
            nxt = (10 + (i + 1) * (w - 20) / 9, r.uniform(.12, .88) * h)
            d.line([last, nxt], fill=colour, width=9, joint="curve")
            last = nxt
        ICONS["eye" if seed % 2 else "ring"](d, w * .5, h * .5, h * .28, colour, 5)
    return draw


for i, c in enumerate(("#B8327E", "#2AA8A0", "#C8A02A", "#C8C4B8")):
    sticker(f"graffiti_{i}", _tag(i, c), 192, 96)

# ---- Grainhold: the way in, and the co-op's emblem, painted long ago ----
shop("way_grain", "GRAINHOLD", WHITE, "bowl", GREEN, 0, "steady", "#0F2A1C")


def _emblem(d, w, h):
    r, faded, gold = random.Random(41), "#2F4A36", "#9A7A34"
    d.ellipse([8, 8, w - 9, h - 9], fill="#857E69", outline=faded, width=16)
    d.ellipse([34, 34, w - 35, h - 35], outline=gold, width=5)
    mid = w / 2
    d.line([mid, h * .2, mid, h * .78], fill=gold, width=9)
    for k in range(4):
        y = h * (.27 + .11 * k)
        for s in (-1, 1):
            d.polygon([(mid, y + 22), (mid + s * 44, y - 2), (mid + s * 36, y - 20), (mid + s * 8, y - 2)], fill=gold)
    for s in (-1, 1):
        d.arc([mid - 92, h * .3, mid + 92, h * .88], 90 - 70 * (s > 0), 90 + 70 * (s < 0), fill=faded, width=11)
    for _ in range(520):
        x, y, q = r.uniform(0, w), r.uniform(0, h), r.uniform(1, 5)
        if (x - mid) ** 2 + (y - h / 2) ** 2 < (mid - 10) ** 2:
            d.ellipse([x, y, x + q, y + q * r.uniform(1, 4)], fill=r.choice(("#68634F", "#564632", "#746E5C")))


_big = Image.new("RGB", (256, 256), "#4C4D4B")
_emblem(ImageDraw.Draw(_big), 256, 256)
put("coop_emblem", _big.resize((96, 96), Image.LANCZOS))

# ---- the City: the ministry's seal, flat colour for holograms, two shop signs ----
def _seal(d, w, h):
    d.ellipse([2, 2, w - 3, h - 3], fill="#10161C", outline="#D9E6F2", width=5)
    d.polygon([(w / 2, 14), (w - 20, h - 24), (20, h - 24)], outline="#D9E6F2", width=5)
    d.ellipse([w / 2 - 11, h * .48, w / 2 + 11, h * .48 + 22], fill="#FF8C38")
    d.line([14, h - 17, w - 14, h - 17], fill="#D9E6F2", width=4)


sticker("ministry_seal", _seal, 96, 96)
put("fill_cyan", Image.new("RGB", (32, 32), "#0B5E63"))
put("fill_pink", Image.new("RGB", (32, 32), "#66184F"))
shop("sign_dream", "DREAM PARLOUR", VIOLET, "moon", MAGENTA, 0, "steady", "#140A22")
_m = Image.new("RGB", (320, 80), "#0B0E12")
middle(ImageDraw.Draw(_m), "MINISTRY OF PLACE", (8, 6, 312, 74), "#D9E6F2", BOLD)
put("sign_ministry", _m)

atlas, cells, used = pack()
OUT.mkdir(parents=True, exist_ok=True)
atlas.save(OUT / "signs.png", optimize=True)
(OUT / "signs.json").write_text(json.dumps({"size": SIZE, "cells": cells}, indent=0) + "\n", newline="\n")
print(f"{len(cells)} signs, {used} of {SIZE} rows used")
