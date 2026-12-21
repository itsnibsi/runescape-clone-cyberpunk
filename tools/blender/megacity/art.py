"""Painted surfaces of the megacity prototype: brands, shop signs, advertising, facades and shop windows.

Pure numpy, no Blender, so `megacity_kit.py` can import it. Every image is rows x columns x RGB in 0..1, top row first.
Brand names are placeholders for the user.
"""

import numpy as np

# ------------------------------------------------------------------ a 5 x 7 capital alphabet

_ROWS = {
    "A": "01110 10001 10001 11111 10001 10001 10001", "B": "11110 10001 10001 11110 10001 10001 11110",
    "C": "01111 10000 10000 10000 10000 10000 01111", "D": "11110 10001 10001 10001 10001 10001 11110",
    "E": "11111 10000 10000 11110 10000 10000 11111", "F": "11111 10000 10000 11110 10000 10000 10000",
    "G": "01111 10000 10000 10111 10001 10001 01111", "H": "10001 10001 10001 11111 10001 10001 10001",
    "I": "11111 00100 00100 00100 00100 00100 11111", "J": "00111 00010 00010 00010 00010 10010 01100",
    "K": "10001 10010 10100 11000 10100 10010 10001", "L": "10000 10000 10000 10000 10000 10000 11111",
    "M": "10001 11011 10101 10101 10001 10001 10001", "N": "10001 11001 10101 10011 10001 10001 10001",
    "O": "01110 10001 10001 10001 10001 10001 01110", "P": "11110 10001 10001 11110 10000 10000 10000",
    "Q": "01110 10001 10001 10001 10101 10010 01101", "R": "11110 10001 10001 11110 10100 10010 10001",
    "S": "01111 10000 10000 01110 00001 00001 11110", "T": "11111 00100 00100 00100 00100 00100 00100",
    "U": "10001 10001 10001 10001 10001 10001 01110", "V": "10001 10001 10001 10001 10001 01010 00100",
    "W": "10001 10001 10001 10101 10101 11011 10001", "X": "10001 10001 01010 00100 01010 10001 10001",
    "Y": "10001 10001 01010 00100 00100 00100 00100", "Z": "11111 00001 00010 00100 01000 10000 11111",
    "0": "01110 10011 10101 10101 10101 11001 01110", "1": "00100 01100 00100 00100 00100 00100 01110",
    "2": "01110 10001 00001 00110 01000 10000 11111", "3": "11110 00001 00001 01110 00001 00001 11110",
    "4": "10010 10010 10010 11111 00010 00010 00010", "7": "11111 00001 00010 00100 01000 01000 01000",
    "9": "01110 10001 10001 01111 00001 00001 01110", "+": "00000 00100 00100 11111 00100 00100 00000",
    "&": "01100 10010 10100 01000 10101 10010 01101", " ": "00000 00000 00000 00000 00000 00000 00000",
}
FONT = {k: np.array([[c == "1" for c in row] for row in v.split()]) for k, v in _ROWS.items()}


def col(hex_colour):
    return np.array([int(hex_colour[i:i + 2], 16) / 255 for i in (1, 3, 5)])


def canvas(h, w, hex_colour):
    return np.ones((h, w, 3)) * col(hex_colour)


def text_size(s, scale):
    return (len(s) * 6 - 1) * scale, 7 * scale


def text(img, s, cx, cy, hex_colour, scale):
    """A line of capitals centred on (cx, cy)."""
    tw, th = text_size(s, scale)
    x, y = int(cx - tw / 2), int(cy - th / 2)
    c = col(hex_colour)
    for i, ch in enumerate(s):
        g = np.kron(FONT[ch], np.ones((scale, scale), dtype=bool))
        px = x + i * 6 * scale
        if px < 0 or y < 0 or px + g.shape[1] > img.shape[1] or y + g.shape[0] > img.shape[0]:
            continue
        img[y:y + g.shape[0], px:px + g.shape[1]][g] = c


def fit(s, w, h, most=40):
    return max(1, min(most, w // (len(s) * 6 - 1), h // 7))


def glyph(img, seed, x, y, w, h, hex_colour, stroke):
    """One character of a script nobody here reads."""
    r = np.random.default_rng(seed)
    c = col(hex_colour)
    for _ in range(int(r.integers(4, 7))):
        if r.random() < 0.55:
            yy = y + int(r.integers(0, h - stroke))
            x0 = x + int(r.integers(0, w // 3))
            img[yy:yy + stroke, x0:x + w - int(r.integers(0, w // 4))] = c
        else:
            xx = x + int(r.integers(0, w - stroke))
            y0 = y + int(r.integers(0, h // 3))
            img[y0:y + h - int(r.integers(0, h // 4)), xx:xx + stroke] = c


def _grid(img):
    y, x = np.mgrid[0:img.shape[0], 0:img.shape[1]]
    return x, y


def paint(img, mask, hex_colour, alpha=1.0):
    img[mask] = img[mask] * (1 - alpha) + col(hex_colour) * alpha


def disc(img, cx, cy, r, hex_colour, inner=0.0):
    x, y = _grid(img)
    d = np.hypot(x - cx, y - cy)
    paint(img, (d <= r) & (d >= inner), hex_colour)


def box(img, x0, y0, x1, y1, hex_colour, alpha=1.0):
    mask = np.zeros(img.shape[:2], dtype=bool)
    mask[max(0, int(y0)):max(0, int(y1)), max(0, int(x0)):max(0, int(x1))] = True
    paint(img, mask, hex_colour, alpha)


def poly(img, pts, hex_colour):
    x, y = _grid(img)
    inside = np.zeros(x.shape, dtype=bool)
    for (ax, ay), (bx, by) in zip(pts, pts[1:] + pts[:1]):
        if ay == by:
            continue
        crosses = ((ay > y) != (by > y)) & (x < (bx - ax) * (y - ay) / (by - ay) + ax)
        inside ^= crosses
    paint(img, inside, hex_colour)


def icon(img, kind, cx, cy, r, fg, bg):
    """A company's mark, told apart by its shape at a glance."""
    if kind == "orbit":
        disc(img, cx, cy, r, fg, r * 0.78)
        x, y = _grid(img)
        u, v = (x - cx) * 0.87 + (y - cy) * 0.5, -(x - cx) * 0.5 + (y - cy) * 0.87
        e = np.hypot(u / 1.25, v / 0.42)
        paint(img, (e < r) & (e > r * 0.8), fg)
        disc(img, cx + r * 0.62, cy - r * 0.5, r * 0.2, fg)
    elif kind == "wing":
        for k in range(3):
            o = k * r * 0.42
            poly(img, [(cx - r, cy - r * 0.7 + o), (cx, cy - r * 0.1 + o), (cx + r, cy - r * 0.7 + o),
                       (cx, cy + r * 0.2 + o)], fg)
    elif kind == "drop":
        disc(img, cx, cy + r * 0.3, r * 0.66, fg)
        poly(img, [(cx, cy - r), (cx + r * 0.6, cy + r * 0.05), (cx - r * 0.6, cy + r * 0.05)], fg)
        disc(img, cx - r * 0.2, cy + r * 0.42, r * 0.16, bg)
    elif kind == "sun":
        disc(img, cx, cy, r, fg)
        for k in range(5):
            box(img, cx - r, cy + r * (k * 0.22 - 0.05), cx + r, cy + r * (k * 0.22 + 0.04), bg)
    elif kind == "mushroom":
        disc(img, cx, cy - r * 0.1, r, fg)
        box(img, cx - r, cy - r * 0.05, cx + r + 1, cy + r + 1, bg)
        box(img, cx - r * 0.28, cy - r * 0.05, cx + r * 0.28, cy + r * 0.85, fg)
        disc(img, cx - r * 0.4, cy - r * 0.5, r * 0.16, bg)
        disc(img, cx + r * 0.3, cy - r * 0.65, r * 0.12, bg)
    elif kind == "cross":
        box(img, cx - r * 0.3, cy - r, cx + r * 0.3, cy + r, fg)
        box(img, cx - r, cy - r * 0.3, cx + r, cy + r * 0.3, fg)
    elif kind == "eye":
        x, y = _grid(img)
        lid = ((x - cx) / r) ** 2 + np.abs((y - cy) / (r * 0.6))
        paint(img, lid < 1, fg)
        disc(img, cx, cy, r * 0.4, bg)
        disc(img, cx, cy, r * 0.2, fg)
    elif kind == "hex":
        pts = [(cx + r * np.cos(a), cy + r * np.sin(a)) for a in np.linspace(0, 2 * np.pi, 7)[:-1]]
        poly(img, pts, fg)
        poly(img, [(cx - r * 0.45, cy - r * 0.45), (cx + r * 0.55, cy), (cx - r * 0.45, cy + r * 0.45)], bg)
    elif kind == "bowl":
        disc(img, cx, cy, r, fg)
        box(img, cx - r, cy - r, cx + r + 1, cy, bg)
        for k in (-0.45, 0.05, 0.55):
            box(img, cx + r * (k - 0.09), cy - r * 0.8, cx + r * (k + 0.05), cy - r * 0.15, fg)
    elif kind == "bolt":
        poly(img, [(cx + r * 0.25, cy - r), (cx - r * 0.55, cy + r * 0.15), (cx - r * 0.05, cy + r * 0.15),
                   (cx - r * 0.25, cy + r), (cx + r * 0.6, cy - r * 0.2), (cx + r * 0.05, cy - r * 0.2)], fg)


def scan(img, seed, dead=2):
    r = np.random.default_rng(seed)
    img = img * (1 - 0.16 * (np.arange(img.shape[0]) % 4 < 1))[:, None, None]
    for _ in range(dead):
        w, h = img.shape[1], img.shape[0]
        px, py = int(r.integers(0, w - w // 6)), int(r.integers(0, h - h // 12))
        img[py:py + int(r.integers(h // 40, h // 12)), px:px + int(r.integers(w // 12, w // 6))] *= 0.14
    return np.clip(img, 0, 1)


# ------------------------------------------------------------------ shop boards, wide

# name: (words, ground, ink, mark, framed)
BOARDS = {
    "noodle": ("HOT BROTH", "#3a0f0a", "#ffb14a", "bowl", True),
    "clinic": ("PATCH CLINIC", "#e6e4da", "#c8322b", "cross", False),
    "pawn": ("PAWN & LOAN", "#c99a2e", "#17191c", None, True),
    "optics": ("SECOND SIGHT", "#0b1420", "#6fe0ff", "eye", False),
    "moss": ("MOTHER MOSS", "#1d2a17", "#c7ff48", "mushroom", False),
    "cells": ("VOLT CELLS", "#16171b", "#ffe14a", "bolt", True),
    "sleep": ("SLEEP 40", "#201235", "#d58bff", None, True),
    "bar": ("LOW TIDE", "#061a1d", "#ff5fb4", "drop", False),
    "repair": ("WE MEND IT", "#4a5158", "#f0ede4", "hex", False),
    "games": ("ARCADE 9", "#2a0b3a", "#49f2d0", "hex", True),
    "grocer": ("DRY GOODS", "#2f3b26", "#f1e6b8", None, True),
    "barber": ("CLOSE SHAVE", "#e9e3d2", "#1f3f66", None, False),
    "laundry": ("SPIN CYCLE", "#0f2a3a", "#d9f4ff", "drop", False),
    "cloth": ("SECOND SKIN", "#3a1420", "#ffd9c2", None, True),
    "books": ("PAPER TRAIL", "#3b2b18", "#f3d79a", None, True),
    "pharmacy": ("DOSE", "#dfeee6", "#1d7a54", "cross", True),
    "tools": ("NUT & BOLT", "#b8461f", "#fff1dc", "hex", False),
    "dumpling": ("NINE FOLDS", "#f0d9a8", "#8a1f14", "bowl", False),
    "tea": ("SLOW KETTLE", "#14332b", "#c8f0c0", "drop", True),
    "gate": ("CITY TRANSIT TUNNEL", "#10151a", "#ffd257", None, True),
    "radio": ("STATIC", "#1a1a22", "#ff8a3d", "bolt", False),
    "pets": ("SMALL FRIENDS", "#20303f", "#ffe27a", "eye", False),
    "shoes": ("SOLE TRADER", "#5a3a22", "#ffe9c4", None, True),
}


def board(key):
    words, bg, ink, mark, framed = BOARDS[key]
    h, w = 96, 512
    img = canvas(h, w, bg)
    left = 0
    if mark:
        icon(img, mark, 52, h / 2, 32, ink, bg)
        left = 96
    s = fit(words, w - left - 28, h - 34, 9)
    text(img, words, left + (w - left) / 2, h / 2, ink, s)
    if framed:
        for b in ((0, 0, w, 6), (0, h - 6, w, h), (0, 0, 6, h), (w - 6, 0, w, h)):
            box(img, *b, ink)
    return img


# ------------------------------------------------------------------ blade signs, tall

# name: (word, ground, ink, mark, strange script)
BLADES = {
    "hotel": ("HOTEL", "#141b3a", "#8fd8ff", None, False),
    "noodle": ("NOODLE", "#5c130c", "#ffd08a", "bowl", False),
    "clinic": ("CLINIC", "#e6e4da", "#c8322b", "cross", False),
    "baths": ("BATHS", "#08302f", "#8dffe0", "drop", False),
    "loans": ("LOANS", "#c99a2e", "#17191c", None, False),
    "sleep": ("SLEEP", "#261343", "#e2a6ff", "sun", False),
    "script_red": ("", "#2a0608", "#ff5a4a", None, True),
    "script_white": ("", "#101316", "#f2efe6", None, True),
    "script_green": ("", "#0a1a0e", "#b6ff5a", "hex", True),
    "bar": ("BAR", "#10060f", "#ff5fb4", "eye", False),
}


def blade(key):
    word, bg, ink, mark, strange = BLADES[key]
    n = 5 if strange else len(word)
    w, cell = 112, 92
    top = 112 if mark else 24
    h = top + n * cell + 24
    img = canvas(h, w, bg)
    if mark:
        icon(img, mark, w / 2, 62, 38, ink, bg)
    for i in range(n):
        cy = top + i * cell + cell / 2
        if strange:
            glyph(img, sum(map(ord, key)) * 13 + i, 20, int(cy) - 34, 72, 68, ink, 9)
        else:
            text(img, word[i], w / 2, cy, ink, 11)
    box(img, 0, 0, 5, h, ink)
    box(img, w - 5, 0, w, h, ink)
    return img


# ------------------------------------------------------------------ advertising screens, 3 : 4

def ad(key):
    h, w = 512, 384
    seed = sum(map(ord, key))
    cx = w / 2
    if key == "orrery":
        img = canvas(h, w, "#05070d")
        for k in range(6):
            disc(img, cx, 200, 190 - k * 14, "#0d2038" if k % 2 else "#081222")
        icon(img, "orbit", cx, 196, 110, "#e9f4ff", "#081222")
        text(img, "ORRERY", cx, 388, "#e9f4ff", 10)
        text(img, "WE KEEP TIME", cx, 450, "#6fa8d8", 4)
    elif key == "tidewell":
        img = canvas(h, w, "#0a5c78")
        for k in range(12):
            x, y = _grid(img)
            paint(img, y > 300 + k * 20 + 9 * np.sin(x / 26 + k), "#0d7d97" if k % 2 else "#0a5c78")
        icon(img, "drop", cx, 160, 120, "#eafcff", "#0a5c78")
        text(img, "TIDEWELL", cx, 352, "#eafcff", 7)
        text(img, "99 PCT CLEAN", cx, 420, "#bfeef2", 4)
    elif key == "moss":
        img = canvas(h, w, "#d9d2b8")
        disc(img, cx, 190, 150, "#c4573a")
        icon(img, "mushroom", cx, 190, 110, "#f1ead2", "#c4573a")
        text(img, "MOTHER", cx, 370, "#2c3a1e", 9)
        text(img, "MOSS", cx, 444, "#2c3a1e", 12)
    elif key == "kestrel":
        img = canvas(h, w, "#0d0d0f")
        poly(img, [(0, 0), (w, 0), (w, 240), (0, 400)], "#b3121c")
        icon(img, "wing", cx, 170, 130, "#f2efe6", "#b3121c")
        text(img, "KESTREL", cx, 420, "#f2efe6", 8)
        text(img, "SECURITY", cx, 474, "#e0535a", 5)
    elif key == "eye":
        img = canvas(h, w, "#160a24")
        skin = "#c98d74"
        disc(img, cx, 250, 250, skin)
        icon(img, "eye", cx, 210, 165, "#f3ede6", "#2a1a18")
        disc(img, cx, 210, 58, "#19c7c0")
        disc(img, cx, 210, 26, "#07080a")
        disc(img, cx - 20, 190, 10, "#ffffff")
        box(img, cx + 56, 208, w, 214, "#ff5fb4")
        box(img, 0, 390, w, h, "#160a24")
        text(img, "SEE MORE", cx, 434, "#ff8fd0", 8)
        text(img, "SECOND SIGHT", cx, 482, "#f3ede6", 4)
    elif key == "halcyon":
        img = canvas(h, w, "#2b1452")
        for k, c in enumerate(("#4a1d6b", "#7c2a6e", "#b4406a", "#e2685a", "#f79a4c")):
            box(img, 0, 90 + k * 46, w, 90 + (k + 1) * 46, c)
        icon(img, "sun", cx, 250, 112, "#ffe08a", "#b4406a")
        box(img, 0, 320, w, h, "#12081f")
        for k in range(9):
            box(img, 18 + k * 40, 320 - (k * 37 % 90) - 20, 44 + k * 40, 320, "#12081f")
        text(img, "HALCYON", cx, 388, "#ffd9a0", 8)
        text(img, "LIVE ABOVE IT", cx, 450, "#ff9d7a", 4)
    elif key == "volt":
        img = canvas(h, w, "#f2c400")
        for k in range(-8, 16):
            poly(img, [(k * 60, 0), (k * 60 + 26, 0), (k * 60 - 170, h), (k * 60 - 196, h)], "#e0b200")
        icon(img, "bolt", cx, 190, 150, "#121316", "#f2c400")
        box(img, 0, 350, w, h, "#121316")
        text(img, "VOLT", cx, 400, "#f2c400", 14)
        text(img, "STAY ON", cx, 474, "#f2efe6", 6)
    else:  # a column of the other script
        img = canvas(h, w, "#a0121c")
        for i in range(4):
            glyph(img, seed + i, 130, 30 + i * 118, 124, 100, "#fff3e0", 14)
        for i in range(8):
            glyph(img, seed + 20 + i, 36, 40 + i * 56, 40, 42, "#ffd08a", 6)
            glyph(img, seed + 40 + i, 310, 40 + i * 56, 40, 42, "#ffd08a", 6)
    return scan(img, seed)


ADS = ["orrery", "tidewell", "moss", "kestrel", "eye", "halcyon", "volt", "script"]


# ------------------------------------------------------------------ murals: painted on a blank side, no light of their own

def mural(key, wall_noise):
    h, w = 512, 320
    seed = sum(map(ord, key))
    if key == "number":
        img = canvas(h, w, "#7d766a")
        box(img, 0, 40, w, 72, "#c9772e")
        box(img, 0, 440, w, 472, "#c9772e")
        text(img, "H", w / 2, 160, "#e4ded0", 22)
        text(img, "07", w / 2, 340, "#e4ded0", 24)
    elif key == "fish":
        img = canvas(h, w, "#1f3f4a")
        for cx, cy, s, c in ((130, 190, 1.0, "#e26a3a"), (200, 360, 0.75, "#e8e2d0")):
            x, y = _grid(img)
            paint(img, ((x - cx) / (105 * s)) ** 2 + ((y - cy - 20 * np.sin((x - cx) / 40)) / (48 * s)) ** 2 < 1, c)
            poly(img, [(cx - 90 * s, cy), (cx - 160 * s, cy - 60 * s), (cx - 160 * s, cy + 55 * s)], c)
            disc(img, cx + 66 * s, cy - 6, 9 * s, "#111417")
    elif key == "face":
        img = canvas(h, w, "#b4492f")
        disc(img, 160, 230, 130, "#e3c9a0")
        poly(img, [(20, 130), (300, 90), (300, 190), (20, 210)], "#1d2430")
        box(img, 66, 236, 130, 258, "#1d2430")
        box(img, 190, 236, 254, 258, "#1d2430")
        box(img, 120, 310, 200, 326, "#7a2f22")
        text(img, "WHO OWNS YOU", w / 2, 440, "#f0e6d0", 4)
    else:  # tags: layers of spray over layers of spray
        img = canvas(h, w, "#6a6d6c")
        r = np.random.default_rng(seed)
        inks = ["#d8437f", "#38b6a8", "#e0a532", "#dcdcd2", "#1c1e22", "#7f55c8"]
        for i in range(60):
            x0, y0 = int(r.integers(0, w - 90)), int(r.integers(150, h - 80))
            glyph(img, seed + i, x0, y0, int(r.integers(40, 90)), int(r.integers(36, 70)), inks[i % 6], int(r.integers(5, 12)))
    return np.clip(img * (0.62 + 0.75 * wall_noise[:h, :w])[:, :, None], 0, 1)


MURALS = ["number", "fish", "face", "tags"]


# ------------------------------------------------------------------ what is behind a shop's glass

def interior(key):
    h, w = 192, 320
    r = np.random.default_rng(sum(map(ord, key)))
    glow = {"noodle": "#ffb866", "goods": "#d8e6cf", "screens": "#1a2440", "red": "#8e1d38", "clinic": "#cdeee8",
            "produce": "#f4dca0", "clothes": "#e9c7b4", "barber": "#dfe8ee", "laundry": "#c4e4f2", "books": "#c9954f",
            "tools": "#d9c9a8"}[key]
    img = canvas(h, w, glow) * np.linspace(1.05, 0.55, h)[:, None, None]
    if key == "noodle":
        for x in range(20, w, 74):
            disc(img, x, 34, 17, "#e0432c")
        for x in (60, 165, 262):
            disc(img, x, 100, 17, "#2a1810")
            box(img, x - 24, 116, x + 24, 160, "#2a1810")
        box(img, 0, 140, w, h, "#5a3120")
    elif key == "goods":
        for y in (48, 98, 150):
            box(img, 8, y, w - 8, y + 5, "#2c3230")
            x = 14
            while x < w - 30:
                bw, bh = int(r.integers(10, 26)), int(r.integers(14, 36))
                box(img, x, y - bh, x + bw, y, ("#8a4a32", "#3f6f78", "#b99a3c", "#59604a", "#b8b8ae")[int(r.integers(0, 5))])
                x += bw + 5
    elif key == "screens":
        for y in (20, 100):
            for x in (16, 116, 216):
                box(img, x, y, x + 86, y + 64, ("#2fd8c8", "#e05ab0", "#e8c23a", "#5a8cff")[int(r.integers(0, 4))])
                glyph(img, int(r.integers(0, 999)), x + 22, y + 12, 42, 40, "#10141c", 6)
    elif key == "red":
        box(img, 0, 130, w, h, "#180710")
        for x in range(14, w, 22):
            box(img, x, 60 + int(r.integers(0, 14)), x + 8, 100, ("#e88a3a", "#46c2b4", "#d84a7a")[int(r.integers(0, 3))])
        for x in (70, 230):
            disc(img, x, 102, 20, "#12040a")
            box(img, x - 30, 122, x + 30, h, "#12040a")
    elif key == "produce":  # tiered crates of round things, sacks below
        for row, y in enumerate((70, 112, 154)):
            box(img, 10, y, w - 10, y + 10, "#6a4526")
            for x in range(26, w - 20, 22):
                disc(img, x, y - 8 - (x // 22) % 2 * 3, 10, ("#c8412b", "#e0a02c", "#6f9a3a", "#8a4a6a")[(x // 66 + row) % 4])
    elif key == "clothes":  # a rail of coats
        box(img, 8, 34, w - 8, 40, "#4a3a34")
        for x in range(20, w - 30, 30):
            colour = ("#34464f", "#5b3b34", "#6a5a34", "#1f4a48", "#5a3550", "#2f3238")[int(r.integers(0, 6))]
            box(img, x, 46, x + 22, 130 + int(r.integers(0, 30)), colour)
            disc(img, x + 11, 46, 7, colour)
    elif key == "barber":  # two chairs, two mirrors
        for x in (80, 236):
            disc(img, x, 62, 34, "#8fb4c4")
            box(img, x - 24, 112, x + 24, 138, "#8e2f2a")
            box(img, x - 7, 138, x + 7, 168, "#48565c")
        box(img, 0, 168, w, h, "#3a3f46")
    elif key == "laundry":  # a wall of drums
        for y in (56, 128):
            for x in range(40, w, 62):
                box(img, x - 28, y - 32, x + 28, y + 32, "#e8ecee")
                disc(img, x, y, 22, "#48565c")
                disc(img, x, y, 15, ("#6fa8c8", "#c8d8e0", "#3f6f88")[int(r.integers(0, 3))])
    elif key == "books":  # spines to the ceiling
        for y in (48, 94, 140, 186):
            box(img, 6, y - 2, w - 6, y + 3, "#3a2414")
            x = 10
            while x < w - 16:
                bw = int(r.integers(5, 12))
                box(img, x, y - int(r.integers(26, 40)), x + bw, y - 2,
                    ("#7a2f24", "#2f4a6a", "#3f5a34", "#b9973c", "#5a3550", "#d8d0ba")[int(r.integers(0, 6))])
                x += bw + 1
    elif key == "tools":  # a pegboard and a bench
        for x in range(24, w - 20, 40):
            top = 24 + int(r.integers(0, 24))
            box(img, x, top, x + 7, top + 62, "#2c3230")
            if x % 80 < 40:
                box(img, x - 10, top, x + 18, top + 15, "#4a5158")
            else:
                disc(img, x + 3, top + 4, 13, "#4a5158")
        box(img, 0, 128, w, 142, "#5a3120")
        for x in range(30, w - 30, 58):
            box(img, x, 106, x + 34, 128, ("#8a4a32", "#3f6f78", "#59604a")[int(r.integers(0, 3))])
    else:
        box(img, 30, 60, 130, 150, "#f4fbf9")
        icon(img, "cross", 80, 105, 30, "#c8322b", "#f4fbf9")
        box(img, 170, 110, 300, 126, "#48565c")
        box(img, 180, 126, 188, 180, "#48565c")
        box(img, 282, 126, 290, 180, "#48565c")
        disc(img, 236, 60, 20, "#38484e")
        box(img, 233, 0, 239, 48, "#38484e")
    for x in (0, w // 2 - 3, w - 6):
        box(img, x, 0, x + 6, h, "#14161a")
    box(img, 0, 0, w, 7, "#14161a")
    return np.clip(img, 0, 1)


INTERIORS = ["noodle", "goods", "screens", "red", "clinic", "produce", "clothes", "barber", "laundry", "books", "tools"]

# ------------------------------------------------------------------ facades: 19.2 m across by 25.6 m (eight storeys)

WARM = [(1.0, 0.72, 0.42), (1.0, 0.62, 0.28), (0.95, 0.85, 0.65), (0.45, 0.85, 0.85), (0.9, 0.4, 0.7)]
COOL = [(0.75, 0.9, 1.0), (0.55, 0.85, 0.95), (0.9, 0.95, 1.0), (0.45, 0.7, 1.0), (1.0, 0.8, 0.5)]


def shape(kind, w, h):
    """The outline of one window as a mask: what tells one building from the next at a glance."""
    y, x = np.mgrid[0:h, 0:w] + 0.5
    u, v = x - w / 2, y - h / 2
    full = np.ones((h, w), dtype=bool)
    if kind == "arch":  # round headed
        return np.where(y < w / 2, np.hypot(u, y - w / 2) <= w / 2, full)
    if kind == "lancet":  # pointed, as two arcs
        rise = w * 0.8
        head = (np.hypot(x - w, y - rise) <= w) & (np.hypot(x, y - rise) <= w)
        return np.where(y < rise, head, full)
    if kind == "round":
        return (u / (w / 2)) ** 2 + (v / (h / 2)) ** 2 <= 1
    if kind == "hex":  # points left and right
        return np.abs(u) / (w / 2) + np.abs(v) / h <= 1
    if kind == "octagon":
        return np.abs(u) / (w / 2) + np.abs(v) / (h / 2) <= 1.45
    if kind == "pill":
        r = min(w, h) / 2
        return np.hypot(np.maximum(np.abs(u) - (w / 2 - r), 0), np.maximum(np.abs(v) - (h / 2 - r), 0)) <= r
    if kind == "trapezoid":  # wider at the foot
        return np.abs(u) <= w / 2 * (0.5 + 0.5 * y / h)
    if kind == "tri_up":
        return np.abs(u) <= w / 2 * (y / h)
    if kind == "tri_down":
        return np.abs(u) <= w / 2 * (1 - y / h)
    return full


# name: (layout, wall, trim, share lit, tones)
FACADE_STYLES = {
    "facade_grey": ("octagon", "#62676b", "#33373b", 0.24, WARM),
    "facade_brick": ("arch", "#7a3f30", "#c2b094", 0.30, WARM),
    "facade_ochre": ("lancet", "#8c6a34", "#3d2f1f", 0.28, WARM),
    "facade_ribbon": ("ribbon", "#a7a596", "#565449", 0.24, COOL),
    "facade_slit": ("slit", "#4c4a48", "#2a2826", 0.20, WARM),
    "facade_capsule": ("round", "#b9b6aa", "#6b6458", 0.36, WARM),
    "facade_loft": ("loft", "#4a4440", "#1d1b19", 0.22, WARM),
    "facade_bronze": ("hex", "#4a3520", "#b08a48", 0.22, WARM),
    "facade_teal": ("tall_pill", "#1d4a50", "#8fb4b2", 0.22, COOL),
    "facade_black": ("diagrid", "#101218", "#566074", 0.14, COOL),
    "facade_white": ("wide_pill", "#c3c6c4", "#7d8488", 0.24, COOL),
    "facade_hive": ("mixed", "#6d5544", "#2e241e", 0.40, WARM),
    "facade_bunker": ("trapezoid", "#77736a", "#45423c", 0.22, WARM),
}


def facade(key, grime, streak):
    """(colour, light) of 512 x 512, eight storeys high: only the lit windows give light."""
    layout, wall, trim, lit_share, tones = FACADE_STYLES[key]
    r = np.random.default_rng(sum(map(ord, key)))
    n, c = 512, 64
    base = canvas(n, n, wall) * (0.8 + 0.4 * grime)[:, :, None] * (1 - 0.3 * streak)[:, :, None]
    emit = np.zeros((n, n, 3))

    def pane(x, y, w, h, kind="rect", frame=3, bars=(), dark=(0.06, 0.08, 0.1)):
        """A framed window of a shape, its bars as fractions: ("v", 0.5) is a mullion down the middle."""
        outer = shape(kind, w + frame * 2, h + frame * 2)
        inner = np.zeros_like(outer)
        inner[frame:frame + h, frame:frame + w] = shape(kind, w, h)
        ys, xs = slice(y - frame, y + h + frame), slice(x - frame, x + w + frame)
        if y - frame < 0 or x - frame < 0 or y + h + frame > n or x + w + frame > n:
            return
        base[ys, xs][outer & ~inner] = col(trim) * r.uniform(0.85, 1.15)
        if r.random() < lit_share:
            tone = np.array(tones[min(int(r.exponential(0.9)), 4)]) * r.uniform(0.45, 1.0)
            glass = np.tile(tone, (h + frame * 2, w + frame * 2, 1))
            glass[:frame + int(r.integers(0, max(1, h // 2)))] *= 0.35  # a half-drawn blind
            emit[ys, xs][inner] = glass[inner]
            base[ys, xs][inner] = tone * 0.5
        else:
            base[ys, xs][inner] = np.array(dark) * r.uniform(0.6, 1.7)
        for way, at in bars:
            line = np.zeros_like(inner)
            if way == "v":
                line[:, frame + int(w * at) - 1:frame + int(w * at) + 1] = True
            else:
                line[frame + int(h * at) - 1:frame + int(h * at) + 1, :] = True
            line &= inner
            base[ys, xs][line] = col(trim) * 0.8
            emit[ys, xs][line] = 0

    def band(x0, y0, x1, y1, shade=1.0):
        base[y0:y1, x0:x1] = col(trim) * shade * r.uniform(0.85, 1.1)

    for row in range(8):
        y = row * c
        if layout == "arch":
            for yy in range(y, y + c, 8):
                base[yy:yy + 1] *= 0.6
            band(0, y, n, y + 3)
            for k in range(6):
                pane(k * 85 + 22, y + 10, 40, 48, "arch", 6, (("v", 0.5), ("h", 0.45)))
        elif layout == "lancet":
            band(0, y, n, y + 2, 0.8)
            for k in range(5):
                for dx in (14, 52):
                    pane(k * 102 + dx + 4, y + 6, 26, 52, "lancet", 4)
        elif layout == "round":
            for k in range(8):
                band(k * c + 3, y + 3, k * c + 61, y + 61, 1.5)
                pane(k * c + 11, y + 11, 42, 42, "round", 5, (("h", 0.5),) if (k + row) % 3 == 0 else ())
        elif layout == "octagon":
            base[y:y + 3] *= 0.55
            for k in range(6):
                pane(k * 85 + 16, y + 10, 52, 46, "octagon", 4, (("v", 0.5),))
        elif layout == "hex":
            for k in range(5):
                x = k * 102 + (51 if row % 2 else 0)
                pane(x + 8, y + 5, 88, 54, "hex", 5)
        elif layout == "tall_pill":
            if row % 2 == 0:
                for k in range(8):
                    pane(k * c + 17, y + 10, 30, 108, "pill", 4, (("h", 0.5),))
        elif layout == "wide_pill":
            band(0, y, n, y + 4, 0.8)
            for k in range(4):
                pane(k * 128 + 12, y + 18, 104, 32, "pill", 5, (("v", 0.33), ("v", 0.66)))
        elif layout == "diagrid":
            for k in range(-1, 9):
                x = k * c + (32 if row % 2 else 0)
                pane(x + 5, y + 5, 54, 55, "tri_up", 3)
                pane(x + 37, y + 4, 54, 55, "tri_down", 3)
        elif layout == "trapezoid":
            base[y:y + 8] *= 0.6
            for k in range(4):
                pane(k * 128 + 30, y + 18, 68, 38, "trapezoid", 8, (("v", 0.5),))
        elif layout == "ribbon":
            band(0, y, n, y + 6, 0.7)
            x = 4
            while x < n - 40:
                span = min(int(r.integers(2, 6)) * 32, n - x - 4)
                pane(x, y + 20, span - 4, 24, "rect", 2)
                x += span
        elif layout == "slit":
            base[y:y + 2] *= 0.6
            for k in range(8):
                x = k * c + (row % 2) * 16
                pane(x + 8, y + 8, 10, 48, "rect", 2)
                if k % 2 == 0:
                    base[y:y + c, x + 34:x + 46] *= 0.55
        elif layout == "loft":
            band(0, y, n, y + 4)
            for k in range(4):
                pane(k * 128 + 12, y + 8, 104, 52, "pill" if row == 0 else "rect", 5,
                     (("v", 0.2), ("v", 0.4), ("v", 0.6), ("v", 0.8), ("h", 0.5)))
                for q in range(10, 30):  # the segmental brick arch over each
                    xx = k * 128 + 12 + int((q - 10) / 20 * 104)
                    lift = int(5 * np.sin((q - 10) / 19 * np.pi))
                    base[max(0, y + 6 - lift):max(1, y + 9 - lift), xx:xx + 6] = col(trim) * 1.8
        else:  # mixed: every flat put in whatever window it could get
            band(0, y, n, y + 3)
            x = 6
            while x < n - 50:
                kind = ("rect", "round", "arch", "octagon", "hex", "pill")[int(r.integers(0, 6))]
                w = int(r.integers(22, 46)) if kind != "round" else 34
                h = w if kind == "round" else int(r.integers(24, 42))
                if r.random() < 0.35:
                    base[y + 3:y + c, x - 4:x + w + 8] = np.array(((0.42, 0.22, 0.16), (0.2, 0.34, 0.36), (0.5, 0.4, 0.18),
                                                                   (0.3, 0.33, 0.25))[int(r.integers(0, 4))]) * r.uniform(0.7, 1.2)
                pane(x, y + int(r.integers(10, 16)), w, h, kind, 3)
                x += w + int(r.integers(10, 22))
    return np.clip(base, 0, 1), np.clip(emit, 0, 1)
