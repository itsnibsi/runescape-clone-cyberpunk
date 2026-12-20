"""Pieces of a building: facades, windows, signs, roof clutter, shopfronts."""

from mathutils import Vector
import math
import numpy as np

from . import art


FLOOR = 3.2
GROUND_FLOOR = 4.0


def ac_unit(m, x, y, z, facing_sign=-1):
    m.box((x, y + facing_sign * 0.2, z), (0.9, 0.4, 0.55), "iron_grey")
    m.box((x, y + facing_sign * 0.41, z), (0.5, 0.02, 0.42), "black")
    m.rod((x + 0.4, y + facing_sign * 0.1, z - 0.27), (x + 0.4, y + facing_sign * 0.02, z - 1.6), 0.025, "black", 5)


def facade(m, w, y, floors, base, facing, lit_chance, wall, damage_from=99):
    """Windows, sills and the odd AC unit on one face. `y` is the face's plane; facing is front or back."""
    sign = -1 if facing == "front" else 1
    bays = max(2, int(w // 2.3))
    pitch = w / bays
    for f in range(floors):
        z = base + f * FLOOR + 1.75
        for b in range(bays):
            x = -w / 2 + (b + 0.5) * pitch
            lit = m.rng.random() < lit_chance and f < damage_from
            mat = m.rng.choice(["win_lit", "win_lit_b"]) if lit else m.rng.choice(["win_dark", "win_dark_b"])
            if f >= damage_from and m.rng.random() < 0.6:
                m.panel("black", (x, y + sign * 0.02, z), 1.3, 1.55, facing)
                m.box((x, y + sign * 0.03, z + 1.1), (1.5, 0.05, m.rng.uniform(0.4, 0.9)), "black")  # soot
                continue
            m.panel(mat, (x, y + sign * 0.02, z), 1.3, 1.55, facing)
            m.box((x, y + sign * 0.10, z - 0.84), (1.5, 0.2, 0.09), "concrete")
            m.box((x, y + sign * 0.06, z + 0.83), (1.46, 0.12, 0.12), wall)
            roll = m.rng.random()
            if roll < 0.16:
                ac_unit(m, x + 0.1, y, z - 1.17, sign)
            elif roll < 0.24:
                m.box((x, y + sign * 0.07, z + 0.35), (1.34, 0.04, 0.8), m.rng.choice(["tarp_blue", "tarp_ochre", "iron_red"]), tilt=sign * -6)


def balcony(m, x, y, z, width):
    m.box((x, y - 0.5, z), (width, 1.0, 0.14), "concrete")
    for i in range(int(width / 0.3) + 1):
        px = x - width / 2 + i * width / int(width / 0.3)
        m.rod((px, y - 0.98, z + 0.07), (px, y - 0.98, z + 1.0), 0.015, "rust", 4)
    m.rod((x - width / 2, y - 0.98, z + 1.0), (x + width / 2, y - 0.98, z + 1.0), 0.03, "rust", 5)


def roof_kit(m, w, d, top, seed_bias):
    for side, x, y, sx, sy in (("s", 0, -d / 2 + 0.12, w, 0.24), ("n", 0, d / 2 - 0.12, w, 0.24),
                               ("w", -w / 2 + 0.12, 0, 0.24, d - 0.48), ("e", w / 2 - 0.12, 0, 0.24, d - 0.48)):
        m.box((x, y, top + 0.4), (sx, sy, 0.8), "concrete")
    r = m.rng
    # stair head
    m.box((w / 2 - 1.6, d / 2 - 1.8, top + 1.25), (2.4, 2.6, 2.5), "panel", top="steel")
    m.panel("shutter", (w / 2 - 1.6, d / 2 - 3.11, top + 1.0), 0.9, 2.0)
    # water tank on legs
    tx, ty = -w / 2 + 1.7, d / 2 - 1.9
    for dx in (-0.7, 0.7):
        for dy in (-0.7, 0.7):
            m.rod((tx + dx, ty + dy, top), (tx + dx, ty + dy, top + 1.4), 0.06, "rust", 6)
    m.rod((tx, ty, top + 1.4), (tx, ty, top + 3.0), 1.0, "rust", 12)
    m.rod((tx, ty, top + 3.0), (tx, ty, top + 3.3), 0.55, "steel", 12)
    # solar, leaning south
    for i in range(r.randint(2, 4)):
        px = -w / 2 + 1.2 + i * 1.7
        if px < w / 2 - 1.0:
            m.box((px, -d / 2 + 1.6, top + 0.6), (1.5, 1.2, 0.06), "glass", tilt=22)
            m.rod((px, -d / 2 + 2.0, top), (px, -d / 2 + 2.0, top + 0.8), 0.04, "steel", 5)
    # mast, dish, loose cable
    mx = r.uniform(-1.0, 1.0)
    m.rod((mx, 0, top), (mx, 0, top + 4.5 + seed_bias), 0.05, "steel", 6)
    for k in (2.6, 3.4, 4.2):
        m.rod((mx - 0.5, 0, top + k), (mx + 0.5, 0, top + k), 0.02, "steel", 4)
    m.box((mx, 0, top + 4.6 + seed_bias), (0.14, 0.14, 0.14), "glow_red")
    m.rod((mx + 1.5, 0.4, top + 0.9), (mx + 1.5, -0.1, top + 1.3), 0.55, "iron_grey", 14)
    m.rod((mx + 1.5, 0.5, top), (mx + 1.5, 0.4, top + 0.9), 0.06, "steel", 6)


def shopfront(m, w, d, kind, ox):
    """One shop of the street level: what is behind the glass, the board over it and what stands out front."""
    y = -d / 2
    r = m.rng
    for x in (ox - w / 2 + 0.25, ox + w / 2 - 0.25):
        m.box((x, y - 0.06, GROUND_FLOOR / 2), (0.5, 0.14, GROUND_FLOOR), r.choice(["concrete", "panel", "steel"]))
    inner = w - 1.0
    door_w = 1.3
    door_x = ox - inner / 2 + door_w / 2 + 0.1
    m.panel("black", (door_x, y - 0.01, 1.2), door_w, 2.4)
    m.box((door_x, y - 0.05, 2.45), (door_w + 0.2, 0.12, 0.12), "steel")
    rest = inner - door_w - 0.5
    rx = door_x + door_w / 2 + 0.3 + rest / 2
    m.box((ox, y - 0.09, 3.45), (w - 1.1, 0.16, 0.8), "black")
    if kind == "shut":
        m.panel("shutter", (rx, y - 0.03, 1.45), rest, 2.9)
        m.panel("mural_tags", (rx, y - 0.05, 1.4), rest - 0.4, 2.2)
        m.box((rx, y - 0.08, 2.95), (rest + 0.2, 0.2, 0.3), "steel")
    else:
        inside = SHOPS[kind]
        m.panel("shop_" + inside, (rx, y - 0.02, 1.55), rest, 2.3)
        m.panel("board_" + kind, (ox, y - 0.19, 3.45), min(w - 1.3, 4.6), 0.82)
        if kind in ("noodle", "bar", "moss"):  # a counter, stools and lanterns
            m.box((rx, y - 0.35, 0.5), (rest, 0.7, 1.0), "rust" if kind == "noodle" else "black", top="steel")
            for i in range(3):
                sx = rx - rest / 2 + (i + 0.5) * rest / 3
                m.rod((sx, y - 1.05, 0.0), (sx, y - 1.05, 0.62), 0.05, "steel", 5)
                m.rod((sx, y - 1.05, 0.62), (sx, y - 1.05, 0.7), 0.2, "iron_red", 8)
                m.rod((sx, y - 0.9, 2.45), (sx, y - 0.9, 2.85), 0.17, "glow_warm" if kind == "moss" else "glow_red", 8)
        elif kind in ("pawn", "cells"):  # bars over the glass
            for i in range(9):
                gx = rx - rest / 2 + i * rest / 8
                m.rod((gx, y - 0.1, 0.35), (gx, y - 0.1, 2.75), 0.02, "black", 4)
            m.box((rx, y - 0.1, 0.22), (rest, 0.25, 0.44), "hazard")
        else:
            m.box((rx, y - 0.12, 0.22), (rest, 0.25, 0.44), "steel")
    style = r.choice(["flat", "flat", "curve", "none"])
    cloth = r.choice(["iron_grey", "iron_red", "tarp_blue", "tarp_ochre", "iron_green"])
    if style == "flat":
        m.box((ox, y - 0.6, 2.98), (w - 0.6, 1.2, 0.07), cloth, tilt=r.uniform(6, 16))
    elif style == "curve":
        for k, (off, z) in enumerate(((0.25, 3.0), (0.65, 2.88), (1.0, 2.66))):
            m.box((ox, y - off, z), (w - 0.7, 0.45, 0.06), cloth, tilt=10 + k * 18)
    m.box((ox, y - 0.15, 0.06), (w - 0.6, 0.4, 0.12), "paving")
    m.rod((ox + w / 2 - 0.55, y - 0.14, 1.0), (ox + w / 2 - 0.55, y - 0.14, 7.4), 0.03, "black", 5)


# what is behind the glass of each kind of shop
SHOPS = {"noodle": "noodle", "clinic": "clinic", "pawn": "goods", "optics": "screens", "moss": "goods",
         "cells": "goods", "sleep": "red", "bar": "red", "repair": "goods", "games": "screens"}
BAY, TILE = 19.2, 25.6  # metres covered by one facade texture, across and up


def skin(m, mat, cx, cy, w, d, z0, z1):
    """Four walls of facade between two heights, each face starting at its own bay so no two line up."""
    x0, x1, y0, y1 = cx - w / 2, cx + w / 2, cy - d / 2, cy + d / 2
    for a, b in (((x0, y0), (x1, y0)), ((x1, y0), (x1, y1)), ((x1, y1), (x0, y1)), ((x0, y1), (x0, y0))):
        u, v = m.rng.randrange(8) / 8, m.rng.randrange(8) / 8
        du, dv = math.dist(a, b) / BAY, (z1 - z0) / TILE
        m.quad(mat, [Vector((*a, z0)), Vector((*b, z0)), Vector((*b, z1)), Vector((*a, z1))],
               [(u, v), (u + du, v), (u + du, v + dv), (u, v + dv)])


def drum(m, mat, cx, cy, radius, z0, z1, sides=16):
    """A round tower: facade wrapped about it, and a lid."""
    ring = [(cx + math.cos(i / sides * math.tau) * radius, cy + math.sin(i / sides * math.tau) * radius) for i in range(sides)]
    u, dv = 0.0, (z1 - z0) / TILE
    for a, b in zip(ring, ring[1:] + ring[:1]):
        du = math.dist(a, b) / BAY
        m.quad(mat, [Vector((*a, z0)), Vector((*b, z0)), Vector((*b, z1)), Vector((*a, z1))],
               [(u, 0), (u + du, 0), (u + du, dv), (u, dv)])
        u += du
    m.rod((cx, cy, z1 - 0.1), (cx, cy, z1 + 0.5), radius + 0.25, "concrete", sides)


def screen(m, tex, x, y, z, w, h):
    m.box((x, y + 0.2, z), (w + 0.4, 0.3, h + 0.4), "steel")
    m.panel(tex, (x, y, z), w, h)
    for sx in (-w / 2, w / 2):
        m.rod((x + sx, y + 0.3, z + h / 2), (x + sx, y + 1.6, z + h / 2 + 1.0), 0.07, "steel", 5)


def on_side(m, tex, side, x, y, z, w, h):
    """A picture flat on an east (+1) or west (-1) face."""
    m.box((x + side * 0.2, y, z), (0.25, w + 0.3, h + 0.3), "black")
    m.panel(tex, (x + side * 0.34, y, z), w, h, "right" if side > 0 else "left")


def blade_sign(m, key, x, y, z, width=1.1):
    """A sign hung out from the wall on brackets, readable from both ways along the street. `z` is its foot."""
    word, _, _, mark, strange = art.BLADES[key]
    high = width * ((112 if mark else 24) + (5 if strange else len(word)) * 92 + 24) / 112
    out = width / 2 + 0.25
    m.box((x, y - out, z + high / 2), (0.16, width + 0.12, high + 0.15), "black")
    m.panel("blade_" + key, (x - 0.1, y - out, z + high / 2), width, high, "left")
    m.panel("blade_" + key, (x + 0.1, y - out, z + high / 2), width, high, "right")
    for k in (0.1, high - 0.1):
        m.rod((x, y, z + k), (x, y - 0.3, z + k), 0.05, "steel", 5)


def pipes(m, xs, y, z0, z1, mats=("rust", "steel")):
    for x in xs:
        m.rod((x, y, z0), (x, y, z1), m.rng.uniform(0.12, 0.3), m.rng.choice(mats), 8)
        z = z0 + 2.0
        while z < z1:
            m.box((x, y + 0.15, z), (0.75, 0.3, 0.14), "steel")
            z += m.rng.uniform(3.0, 6.0)


def cables(m, w, y, z0, z1, n):
    r = m.rng
    for _ in range(n):
        x, z = r.uniform(-w / 2, w / 2), r.uniform(z0, z1)
        m.rod((x, y, z), (x + r.uniform(-5, 5), y, z - r.uniform(0.5, 3)), 0.03, "black", 4)


def fire_stair(m, side, x, y, z0, floors):
    """A zig-zag stair up an east or west face."""
    for f in range(floors):
        z = z0 + f * FLOOR
        way = 1 if f % 2 else -1
        m.box((x + side * 0.65, y, z), (1.3, 6.0, 0.1), "steel")
        for k in range(8):
            m.box((x + side * 0.65, y + way * (-2.0 + k * 0.57), z + (k + 1) * FLOOR / 9), (1.1, 0.34, 0.08), "rust")
        m.rod((x + side * 1.28, y - 3.0, z + 1.0), (x + side * 1.28, y + 3.0, z + 1.0), 0.03, "rust", 4)
        for yy in (-3.0, 0.0, 3.0):
            m.rod((x + side * 1.28, y + yy, z), (x + side * 1.28, y + yy, z + 1.0), 0.025, "rust", 4)


def mast(m, x, y, z, high):
    m.rod((x, y, z), (x, y, z + high), 0.12, "steel", 6)
    for k in (0.45, 0.62, 0.8):
        m.rod((x - 0.7, y, z + high * k), (x + 0.7, y, z + high * k), 0.03, "steel", 4)
    m.box((x, y, z + high), (0.35, 0.35, 0.35), "glow_red")


def tank(m, x, y, z, radius, high):
    for dx in (-0.7, 0.7):
        for dy in (-0.7, 0.7):
            m.rod((x + dx * radius, y + dy * radius, z), (x + dx * radius, y + dy * radius, z + 1.4), 0.08, "rust", 6)
    m.rod((x, y, z + 1.4), (x, y, z + 1.4 + high), radius, "rust", 12)
    m.rod((x, y, z + 1.4 + high), (x, y, z + 1.8 + high), radius * 0.55, "steel", 12)


def street_level(m, w, d, shops):
    m.box((0, 0.3, GROUND_FLOOR / 2), (w - 0.2, d - 0.6, GROUND_FLOOR), "concrete", faces=("front", "back", "left", "right"))
    m.box((0, 0, GROUND_FLOOR + 0.2), (w, d, 0.4), "concrete")  # the lid the cutaway leaves
    if m.far:
        return
    bay = w / len(shops)
    for i, kind in enumerate(shops):
        shopfront(m, bay, d - 0.6, kind, -w / 2 + (i + 0.5) * bay)
    m.box((0, -d / 2 + 0.3, GROUND_FLOOR + 0.3), (w + 0.3, 1.6, 0.6), "concrete")
    # the flanks of the street level: painted over, and a vent
    for side in (-1, 1):
        x = side * (w / 2 - 0.08)
        for y in (-d / 4, d / 5):
            m.panel("mural_tags", (x + side * 0.02, y, 1.9), 6.0, 3.4, "right" if side > 0 else "left")
        m.box((x + side * 0.3, d / 2 - 4, 2.6), (0.6, 2.4, 1.2), "iron_grey")


def slab(m, mat, cx, cy, w, d, z0, z1):
    """A plain volume with a lid and a low parapet."""
    skin(m, mat, cx, cy, w, d, z0, z1)
    m.box((cx, cy, z0), (w + 0.3, d + 0.3, 0.35), "concrete")
    m.box((cx, cy, z1), (w + 0.2, d + 0.2, 0.6), "concrete")


OUTLINES = {
    "rect": [(-0.5, 0), (0.5, 0), (0.5, 1), (-0.5, 1)],
    "arch": [(-0.5, 0), (0.5, 0)] + [(0.5 * math.cos(a), 0.66 + 0.34 * math.sin(a)) for a in np.linspace(0, math.pi, 9)],
    "lancet": [(-0.5, 0), (0.5, 0), (0.5, 0.6), (0.3, 0.86), (0, 1), (-0.3, 0.86), (-0.5, 0.6)],
    "round": [(0.5 * math.cos(a), 0.5 + 0.5 * math.sin(a)) for a in np.linspace(0, math.tau, 17)[:-1]],
    "trapezoid": [(-0.5, 0), (0.5, 0), (0.28, 1), (-0.28, 1)],
}


def shaped_window(m, kind, x, y, z, w, h, lit, frame="paint"):
    """A window standing proud of a front wall, its glass and frame in its own shape. `z` is the sill."""
    pts = [(x + u * w, z + v * h) for u, v in OUTLINES[kind]]
    mat = m.rng.choice(["win_lit", "win_lit_b"]) if lit else m.rng.choice(["win_dark", "win_dark_b"])
    bm = m._bm(mat)
    face = bm.faces.new([bm.verts.new((px, y - 0.06, pz)) for px, pz in pts])
    layer = bm.loops.layers.uv.active
    for loop, (px, pz) in zip(face.loops, pts):
        loop[layer].uv = ((px - x) / w + 0.5, (pz - z) / h)
    for (ax, az), (bx, bz) in zip(pts, pts[1:] + pts[:1]):
        m.rod((ax, y - 0.09, az), (bx, y - 0.09, bz), 0.07, frame, 4)
    m.box((x, y - 0.14, z - 0.06), (w + 0.3, 0.26, 0.1), "concrete")


def shaped_floors(m, kind, w, y, base, floors, bays, ww, wh, lit_chance, frame="paint"):
    for f in range(floors):
        for b in range(bays):
            x = -w / 2 + (b + 0.5) * w / bays
            shaped_window(m, kind, x, y, base + f * FLOOR + 0.75, ww, wh, m.rng.random() < lit_chance, frame)
