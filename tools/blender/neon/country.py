"""The countryside kit: Grainhold's cottages and gardens, the Acres' tidy things, and the road's fallen concrete.

    blender -b --python tools/blender/neon/country.py -- [name ...]

Fronts face -Y; origin in the middle of the south-west tile (docs/design/neon-kit.md). A home is warm light, timber and
patched tin: nothing here glows that a farmer would not pay for.
"""

import math
import os
import sys

sys.path.insert(0, os.path.dirname(__file__))
import nk
import town
from town import done, door, new, win

nk.SURFACES.update({
    "board_cream": (nk.WOOD, ["#8C8263", "#827A5E"]),
    "board_sage": (nk.WOOD, ["#596B54", "#52634E"]),
    "board_blue": (nk.WOOD, ["#48626F", "#425A67"]),
    "board_ox": (nk.WOOD, ["#6E3D32", "#63372E"]),
    "tin_red": (nk.CORRUGATED, ["#7C3A2C", "#703427", "#865046"]),
    "tin_grey": (nk.CORRUGATED, ["#5E676E", "#566067"]),
    "tin_green": (nk.CORRUGATED, ["#3F574A", "#394F43"]),
    "straw": (nk.MATTE, ["#9C8548", "#8E7940", "#A89052"]),
    "bark": (nk.WOOD, ["#4A3B2F", "#423428"]),
    "orchard_leaf": (nk.CLOTH, ["#4F6B38", "#456030", "#5A7840"]),
    "apple": (nk.PLASTIC, ["#A8352A", "#B94A2E"]),
    "pear": (nk.PLASTIC, ["#B8973A", "#A6913A"]),
    "cabbage": (nk.CLOTH, ["#7C9A5A", "#88A862"]),
    "stone": (nk.MATTE, ["#63625C", "#585750", "#6C6A62"]),
    # the Acres paints nothing that can chip or rust
    "issue_white": (nk.MATTE, ["#B4B6AC"]),
    "issue_cream": (nk.WOOD, ["#A8A38C"]),
    "issue_roof": (nk.TILES, ["#3E5668"]),
    "issue_red": (nk.PLASTIC, ["#B0342C"]),
})


# -- roofs -----------------------------------------------------------------------------------------------------------
def gable(m, b, z, rise, roof, wall, out=0.28, ridge="rust"):
    """A pitched roof over the block b = (x0, y0, x1, y1), its ridge running along x."""
    x0, y0, x1, y1 = b
    mid = (y0 + y1) / 2
    lo, hi = z - 0.08, z + rise
    a, c = x0 - out, x1 + out
    m.quad((a, y0 - out, lo), (c, y0 - out, lo), (c, mid, hi), (a, mid, hi), roof, True)
    m.quad((c, y1 + out, lo), (a, y1 + out, lo), (a, mid, hi), (c, mid, hi), roof, True)
    # the two gable ends, and the boards along their edges
    for x, s in ((x0, -1), (x1, 1)):
        tri = [(y0, z - 0.02), (y1, z - 0.02), (mid, hi - 0.04)]
        m.prism(tri, 0.06, wall, (x - 0.03, 0, 0), axis="x")
        for yy in (y0 - out, y1 + out):
            m.rod((x + s * out, yy, lo), (x + s * out, mid, hi + 0.01), 0.05, "wood", 4)
    m.rod((a, mid, hi + 0.04), (c, mid, hi + 0.04), 0.09, ridge, 6)


def lantern_on(m, x, y, z, real=False, energy=1.1, reach=5.5):
    m.box((x, y - 0.06, z + 0.17), (0.04, 0.22, 0.04), "black", 0)
    m.cyl((x, y - 0.17, z), 0.08, 0.2, "glow:amber*4", sides=8)
    m.cyl((x, y - 0.17, z + 0.13), 0.11, 0.05, "black", sides=8, top=0.04)
    m.halo((x, y - 0.3, z), 0.7, "amber", 0.28)
    if real:
        m.light((x, y - 0.5, z), "amber", energy, reach)


def smoke_stack(m, x, y, z, h):
    town.chimney(m, x, y, z, h, 0.14, "brick_dark")


def plinth(m, b, h=0.3, surface="stone"):
    x0, y0, x1, y1 = b
    m.box(((x0 + x1) / 2, (y0 + y1) / 2, h / 2), (x1 - x0 + 0.16, y1 - y0 + 0.16, h), surface, 0.06)


def porch(m, x0, x1, y0, y1, z, roof, posts=3):
    """A plank floor, posts and a tin lean-to in front of the wall at y1."""
    m.box(((x0 + x1) / 2, (y0 + y1) / 2, 0.14), (x1 - x0, y1 - y0, 0.16), "wood", 0.02)
    for k in range(posts):
        x = x0 + 0.1 + (x1 - x0 - 0.2) * k / (posts - 1)
        m.box((x, y0 + 0.08, z / 2), (0.11, 0.11, z), "wood", 0.01)
    m.quad((x0 - 0.1, y0 - 0.14, z - 0.05), (x1 + 0.1, y0 - 0.14, z - 0.05), (x1 + 0.1, y1, z + 0.35), (x0 - 0.1, y1, z + 0.35),
           roof, True)


def flowerbox(m, u, z, w):
    town.planter(m, u, -0.16, z, w, "wood")
    for k in range(4):
        m.ball((u - w / 2 + w * (k + 0.5) / 4, -0.2, z + 0.24), 0.05, m.rng.choice(["apple", "cloth_cream", "pear"]), 5, 3)


# -- homes -----------------------------------------------------------------------------------------------------------
def home_cream():
    """Cream boards, a red tin roof, a porch somebody sits on."""
    m = new("home_cream", 301)
    b = (0.4, 1.5, 5.6, 4.6)
    plinth(m, b)
    town.block(m, b, 0.3, 2.9, "board_cream", 0.04)
    gable(m, b, 2.9, 1.55, "tin_red", "board_cream")
    with town.side(m, b, "s"):
        door(m, 2.6, "paint_teal", 1.0, 2.15, 0.22, lamp="amber")
        win(m, 0.95, 1.65, 1.0, 1.0, 1.0, cells=(2, 2), dress="shutter")
        win(m, 4.2, 1.65, 1.1, 1.0, 1.0, cells=(2, 2), dress="sill")
        flowerbox(m, 4.2, 0.98, 1.1)
        lantern_on(m, 3.45, -0.1, 2.0, True)
    porch(m, 0.4, 5.6, 0.45, 1.5, 2.35, "tin_grey", 4)
    with town.side(m, b, "w"):
        win(m, 1.5, 1.65, 0.8, 0.9, 0.7, dress="hood")
    with town.side(m, b, "e"):
        win(m, 1.5, 1.65, 0.8, 0.9, 0.0, dress="shutter")
    with town.side(m, b, "n"):
        win(m, 1.4, 1.65, 1.0, 0.9, 0.5, dress="box")
        win(m, 3.6, 1.65, 0.8, 0.9, 0.3, dress="sill")
    smoke_stack(m, 4.7, 3.5, 3.55, 1.1)
    town.barrel(m, 5.85, 1.3, 0, "plastic_blue", 0.95, 0.3)
    m.pipe([(5.62, 1.45, 2.8), (5.85, 1.3, 2.4), (5.85, 1.3, 0.95)], 0.05, "galv", 6)
    town.crate(m, 1.1, 0.95, 0.22, 0.4)
    town.cat(m, 4.9, 0.85, 0.22, 20)
    m.pool((2.8, 0.2, 0), 3.4, "amber", 0.16, 1.8)
    return done(m)


def home_sage():
    """Sage boards with a tin lean-to kitchen and panels on the south slope."""
    m = new("home_sage", 311)
    b = (0.3, 1.2, 4.6, 4.5)
    k = (4.6, 1.8, 6.6, 4.5)
    plinth(m, b)
    plinth(m, k, 0.22)
    town.block(m, b, 0.3, 2.8, "board_sage", 0.04)
    gable(m, b, 2.8, 1.35, "tin_grey", "board_sage")
    town.block(m, k, 0.22, 2.2, "corrugated_rust", 0.03)
    m.quad((4.55, 1.6, 2.18), (6.8, 1.6, 2.18), (6.8, 4.7, 2.62), (4.55, 4.7, 2.62), "tin_red", True)
    town.solar(m, 2.0, 1.95, 3.45, 3, 31)
    with town.side(m, b, "s"):
        door(m, 3.55, "paint_red", 0.95, 2.1, 0.2, lamp="amber")
        win(m, 1.15, 1.65, 1.3, 1.05, 1.0, cells=(3, 2), dress="hood")
        flowerbox(m, 1.15, 0.95, 1.3)
        lantern_on(m, 2.75, -0.1, 2.05, True)
    with town.side(m, k, "s"):
        win(m, 0.95, 1.4, 0.8, 0.7, 0.9, dress="sill")
    with town.side(m, b, "w"):
        win(m, 1.7, 1.65, 0.9, 0.9, 0.6, dress="shutter")
    with town.side(m, b, "n"):
        win(m, 1.3, 1.65, 0.9, 0.9, 0.4, dress="sill")
    with town.side(m, k, "e"):
        win(m, 1.3, 1.4, 0.8, 0.8, 0.2, dress="bars")
    smoke_stack(m, 5.9, 3.7, 2.4, 1.0)
    town.tank(m, 5.5, 2.7, 2.35, 0.42, 0.6, "galv", 0.2)
    m.box((3.55, 0.85, 0.12), (1.3, 0.7, 0.2), "stone", 0.05)
    town.barrel(m, 6.3, 1.4, 0, "rust", 0.9, 0.3)
    for x in (0.55, 0.95):
        town.pot(m, x, 0.95, 0, 0.9)
    m.pool((2.8, 0.2, 0), 3.0, "warm", 0.16, 1.8)
    return done(m)


def home_tall():
    """Two narrow floors, built upward when the family did."""
    m = new("home_tall", 321)
    b = (0.4, 1.0, 4.4, 4.2)
    plinth(m, b)
    town.block(m, b, 0.3, 2.9, "brick", 0.04)
    town.ledge(m, b, 2.95, "wood", 0.08, 0.14)
    town.block(m, b, 3.0, 4.9, "board_blue", 0.03)
    gable(m, b, 4.9, 1.6, "tin_green", "board_blue", 0.3)
    with town.side(m, b, "s"):
        door(m, 1.0, "wood", 1.0, 2.2, 0.2, lamp="amber")
        win(m, 2.9, 1.6, 1.2, 1.1, 1.0, cells=(2, 2), dress="sill")
        win(m, 1.1, 4.0, 0.8, 0.9, 0.0, dress="shutter")
        win(m, 2.9, 4.0, 1.0, 0.9, 1.0, cells=(2, 1), dress="box")
        lantern_on(m, 1.85, -0.1, 2.05, True)
        town.awning(m, 2.9, 2.55, 1.6, 0.7, ("cloth_cream", "tarp_green"), 0.28)
    with town.side(m, b, "w"):
        win(m, 1.6, 1.6, 0.9, 0.9, 0.5, dress="hood")
        win(m, 1.6, 4.0, 0.9, 0.8, 0.6, dress="sill")
        town.ladder(m, 2.6, 0, 3.0)
    with town.side(m, b, "n"):
        win(m, 1.0, 1.6, 0.9, 0.9, 0.3, dress="board")
        win(m, 2.8, 4.0, 0.9, 0.8, 0.5, dress="sill")
    smoke_stack(m, 1.1, 3.4, 5.5, 0.9)
    town.antenna(m, 3.9, 2.6, 6.45, 1.0, 3, False)
    town.crate(m, 3.7, 0.6, 0, 0.45)
    town.pot(m, 0.3, 0.7, 0, 1.0)
    m.pool((1.6, 0.2, 0), 2.6, "amber", 0.16, 1.6)
    return done(m)


def home_long():
    """A long low house of stone and ox-red boards, the veranda the width of it."""
    m = new("home_long", 331)
    b = (0.3, 1.5, 6.7, 4.4)
    plinth(m, b, 0.35)
    town.block(m, b, 0.35, 1.2, "stone", 0.05)
    town.block(m, b, 1.2, 2.75, "board_ox", 0.03)
    gable(m, b, 2.75, 1.25, "tin_grey", "board_ox", 0.3)
    with town.side(m, b, "s"):
        door(m, 3.2, "board_cream", 1.0, 2.1, 0.22, lamp="amber")
        win(m, 1.1, 1.75, 1.1, 0.85, 1.0, cells=(2, 1), dress="sill")
        win(m, 5.2, 1.75, 1.5, 0.85, 0.7, cells=(3, 1), dress="sill")
        lantern_on(m, 2.3, -0.1, 2.05, True)
    porch(m, 0.3, 6.7, 0.45, 1.5, 2.3, "tin_red", 5)
    with town.side(m, b, "w"):
        win(m, 1.4, 1.75, 0.9, 0.8, 0.8, dress="hood")
    with town.side(m, b, "n"):
        win(m, 1.5, 1.75, 0.9, 0.8, 0.4, dress="sill")
        win(m, 4.5, 1.75, 0.9, 0.8, 0.2, dress="board")
    smoke_stack(m, 6.0, 2.95, 3.0, 1.2)
    town.dish(m, 1.2, 3.6, 3.15, 0.4, 20)
    # a bench, boots, a basket
    m.box((5.0, 0.95, 0.55), (1.3, 0.4, 0.08), "wood", 0.01)
    for x in (4.45, 5.55):
        m.box((x, 0.95, 0.36), (0.08, 0.34, 0.3), "wood", 0)
    m.cyl((1.5, 0.9, 0.38), 0.24, 0.3, "straw", sides=10, top=0.3)
    for k in range(5):
        m.ball((1.5 + m.rng.uniform(-.13, .13), 0.9 + m.rng.uniform(-.13, .13), 0.55), 0.09, "apple", 6, 3)
    m.pool((3.2, 0.2, 0), 4.0, "warm", 0.14, 1.8)
    return done(m)


def shed_small():
    m = new("shed_small", 341)
    b = (0.1, 0.25, 1.9, 1.75)
    town.block(m, b, 0, 1.9, "corrugated_green", 0.03)
    m.quad((-0.05, 0.05, 1.9), (2.05, 0.05, 1.9), (2.05, 1.95, 2.35), (-0.05, 1.95, 2.35), "tin_grey", True)
    m.prism([(0.25, 1.9), (1.75, 1.9), (1.75, 2.28)], 0.05, "corrugated_green", (0.1, 0, 0), axis="x")
    m.box((0.75, 0.22, 0.85), (0.75, 0.05, 1.65), "wood", 0.01)
    m.box((0.75, 0.185, 0.85), (0.04, 0.02, 1.55), "black", 0)
    for x, lean in ((1.45, 8), (1.68, -6)):
        m.rod((x, 0.12, 0.05), (x + lean / 100, 0.2, 1.55), 0.025, "wood", 4)
    m.box((1.45, 0.11, 0.06), (0.3, 0.05, 0.1), "rust", 0)
    m.box((1.73, 0.14, 1.62), (0.16, 0.04, 0.3), "galv", 0)
    town.barrel(m, 0.1, 0.1, 0, "plastic_blue", 0.75, 0.22)
    return done(m)


# -- fences and gardens ------------------------------------------------------------------------------------------------
def _pickets(m, a, b, surface="board_cream", missing=()):
    n = max(2, int((b - a) / 0.2))
    for i in range(n):
        if i in missing:
            continue
        x = a + (b - a) * (i + 0.5) / n
        h = 0.82 + m.rng.uniform(-0.03, 0.03)
        m.box((x, 0.0, h / 2 + 0.05), (0.09, 0.035, h), surface, 0, turn=(0, m.rng.uniform(-2.5, 2.5), 0))
    for z in (0.3, 0.68):
        m.box(((a + b) / 2, 0.045, z), (b - a, 0.035, 0.07), surface, 0)


def picket_fence():
    m = new("picket_fence", 351)
    m.push((0, 0.5, 0))
    _pickets(m, 0.0, 3.0, missing=(9,))
    for x in (0.03, 1.5, 2.97):
        m.box((x, 0.05, 0.5), (0.11, 0.11, 1.0), "wood", 0.01)
    m.pop()
    return done(m)


def field_gate():
    """A five-bar gate, left open by someone who will hear about it."""
    m = new("field_gate", 361)
    m.push((0, 0.5, 0))
    for x in (0.08, 2.92):
        m.box((x, 0, 0.65), (0.18, 0.18, 1.3), "wood", 0.02)
    m.push((0.16, 0, 0), -38)
    for k in range(5):
        m.box((1.2, 0, 0.3 + k * 0.19), (2.35, 0.05, 0.08), "galv", 0)
    for x in (0.06, 1.2, 2.36):
        m.box((x, 0, 0.66), (0.07, 0.07, 0.9), "galv", 0)
    m.rod((0.06, -0.02, 0.28), (2.36, -0.02, 1.06), 0.03, "rust", 4)
    m.pop()
    m.pop()
    return done(m)


def veg_patch():
    m = new("veg_patch", 371)
    m.push((0.5, 0.5, 0))
    m.box((1.0, 0.5, 0.06), (2.8, 1.8, 0.12), "soil", 0.03)
    for y in (-0.22, 1.22 + 0.0):
        m.box((1.0, y if y < 0 else 1.42, 0.12), (2.9, 0.08, 0.2), "wood", 0.01)
    for r, y in enumerate((-0.05, 0.4, 0.85, 1.25)):
        for i in range(8):
            x = -0.2 + i * 0.34 + m.rng.uniform(-0.05, 0.05)
            if r == 0:  # cabbages
                m.ball((x, y, 0.22), m.rng.uniform(0.14, 0.19), "cabbage", 7, 4, 0.75)
            elif r == 1:  # beans up canes
                m.rod((x, y, 0.1), (x, y, 1.15), 0.015, "wood", 4)
                for k in range(3):
                    m.ball((x + m.rng.uniform(-.05, .05), y, 0.35 + 0.26 * k), 0.14, "orchard_leaf", 5, 3)
                m.ball((x + 0.08, y - 0.08, 0.55), 0.05, "apple", 5, 3)
            elif r == 2:  # carrots' tops, a few pulled
                if i != 5:
                    m.cyl((x, y, 0.24), 0.02, 0.24, "leaf", sides=5, top=0.11)
            else:  # squash
                if i % 2 == 0:
                    m.ball((x, y, 0.19), 0.15, "leaf", 6, 3, 0.45)
                    m.ball((x + 0.2, y - 0.05, 0.19), 0.09, "paint_orange", 7, 4, 0.8)
    m.pop()
    return done(m)


def _fruit_tree(name, seed, fruit, spread):
    m = new(name, seed)
    r = m.rng
    m.push((0.5, 0.5, 0))
    m.rod((0, 0, 0), (0.05, 0.0, 1.25), 0.13, "bark", 6, top=0.09)
    tips = []
    for a in (0.3, 2.3, 4.3, 5.4):
        tip = (math.cos(a) * 0.55 * spread, math.sin(a) * 0.55 * spread, 1.9 + r.uniform(-0.1, 0.25))
        m.rod((0.04, 0, 1.1), tip, 0.055, "bark", 4, top=0.03)
        tips.append(tip)
    tips.append((0, 0, 2.35))
    for x, y, z in tips:
        m.ball((x, y, z + 0.1), r.uniform(0.55, 0.72) * spread, "orchard_leaf", 7, 4, 0.72)
    for _ in range(14):
        a, t = r.uniform(0, math.tau), r.uniform(0.7, 1.0)
        m.ball((math.cos(a) * t * spread, math.sin(a) * t * spread, r.uniform(1.8, 2.5)), 0.075, fruit, 5, 3)
    for _ in range(3):
        m.ball((r.uniform(-.8, .8), r.uniform(-.8, .8), 0.06), 0.07, fruit, 5, 3)
    m.pop()
    return done(m)


def apple_tree():
    return _fruit_tree("apple_tree", 381, "apple", 1.0)


def pear_tree():
    return _fruit_tree("pear_tree", 391, "pear", 0.82)


def haystack():
    m = new("haystack", 401)
    m.push((0.5, 0.5, 0))
    m.lathe((0.5, 0.5, 0), [(1.0, 0), (1.12, 0.45), (0.95, 1.15), (0.6, 1.7), (0.15, 2.2)], "straw", 11)
    m.rod((0.5, 0.5, 2.0), (0.55, 0.5, 2.55), 0.035, "wood", 4)
    for _ in range(14):
        a, d = m.rng.uniform(0, math.tau), m.rng.uniform(1.0, 1.35)
        m.box((0.5 + math.cos(a) * d, 0.5 + math.sin(a) * d, 0.03), (0.35, 0.05, 0.03), "straw", 0, turn=m.rng.uniform(0, 180))
    m.rod((1.45, -0.05, 0.05), (1.0, 0.35, 1.5), 0.025, "wood", 4)
    for s in (-0.07, 0.0, 0.07):
        m.rod((1.0 + s, 0.35, 1.5), (0.92 + s, 0.42, 1.78), 0.012, "gunmetal", 4)
    m.pop()
    return done(m)


def woodpile():
    m = new("woodpile", 411)
    m.push((0.6, 0.5, 0))
    for row, n in enumerate((8, 8, 7, 5)):
        for i in range(n):
            x = -0.3 + row * 0.04 + i * 0.21 + (0.1 if row % 2 else 0) + (0.3 if row == 3 else 0)
            m.cyl((x, 0.02 + m.rng.uniform(-.04, .04), 0.11 + row * 0.19), 0.1, 0.75, m.rng.choice(["wood", "bark"]), axis="y", sides=6)
    for x in (-0.45, 1.45):
        m.box((x, 0, 0.45), (0.1, 0.1, 0.9), "wood", 0)
    m.quad((-0.55, -0.5, 1.0), (1.55, -0.5, 1.0), (1.55, 0.45, 1.12), (-0.55, 0.45, 1.12), "tin_red", True)
    m.cyl((1.85, -0.1, 0.18), 0.22, 0.36, "bark", sides=9)
    m.rod((1.85, -0.1, 0.36), (1.6, -0.3, 0.8), 0.025, "wood", 4)
    m.box((1.88, -0.08, 0.42), (0.08, 0.22, 0.1), "gunmetal", 0.01)
    m.pop()
    return done(m)


def hand_cart():
    m = new("hand_cart", 421)
    m.push((0.1, 0.5, 0))
    m.box((0.5, 0.0, 0.62), (1.5, 0.85, 0.07), "wood", 0.01)
    for y in (-0.42, 0.42):
        m.box((0.5, y, 0.8), (1.5, 0.05, 0.3), "board_ox", 0.01)
        m.cyl((0.35, y * 1.22, 0.42), 0.42, 0.08, "wood", axis="y", sides=12)
        m.cyl((0.35, y * 1.33, 0.42), 0.09, 0.05, "rust", axis="y", sides=8)
        m.rod((1.2, y * 0.8, 0.62), (1.85, y * 0.55, 0.4), 0.03, "wood", 4)
    m.box((1.2, 0, 0.3), (0.07, 0.07, 0.6), "wood", 0)
    for _ in range(9):
        m.ball((0.5 + m.rng.uniform(-.55, .5), m.rng.uniform(-.25, .25), 0.78 + m.rng.uniform(0, .15)), 0.16,
               m.rng.choice(["paint_orange", "leaf", "pear"]), 7, 4, 0.8)
    m.pop()
    return done(m)


def post_lantern():
    """The lane's light: a jar lamp on a post somebody cut down, one of them per neighbour willing to fill it."""
    m = new("post_lantern", 425)
    m.push((0.5, 0.5, 0))
    m.rod((0, 0, 0), (0.02, 0, 1.55), 0.07, "bark", 6, top=0.05)
    m.box((0.14, 0, 1.52), (0.36, 0.06, 0.06), "wood", 0)
    m.rod((0.27, 0, 1.5), (0.27, 0, 1.38), 0.008, "black", 3)
    m.cyl((0.27, 0, 1.25), 0.1, 0.22, "glow:amber*5", sides=8)
    m.cyl((0.27, 0, 1.39), 0.13, 0.05, "rust", sides=8, top=0.04)
    m.cyl((0.27, 0, 1.13), 0.11, 0.03, "rust", sides=8)
    m.halo((0.27, -0.14, 1.25), 0.9, "amber", 0.3)
    m.pool((0.27, 0, 0), 3.0, "amber", 0.2)
    m.pop()
    return done(m)


# -- the Acres ---------------------------------------------------------------------------------------------------------
def acres_lamp():
    """One of forty identical lamps, every one of them working, which is the eerie part."""
    m = new("acres_lamp", 431)
    m.grime = 0.1
    m.push((0.5, 0.5, 0))
    m.cyl((0, 0, 0.06), 0.18, 0.12, "issue_white", sides=10)
    m.cyl((0, 0, 1.15), 0.055, 2.2, "issue_white", sides=8)
    m.cyl((0, 0, 2.36), 0.17, 0.24, "glow:white*3", sides=12)
    m.cyl((0, 0, 2.52), 0.28, 0.1, "issue_white", sides=12, top=0.05)
    m.halo((0, -0.12, 2.36), 1.0, "white", 0.2)
    m.pool((0, 0, 0), 3.6, "white", 0.14)
    m.pop()
    return done(m)


def acres_home():
    """Model 4, the home. Every one is this one: the siding, the lamp, the two windows lit to the regulation warmth."""
    m = new("acres_home", 461)
    m.grime = 0.15
    b = (0.6, 1.9, 5.2, 5.8)
    g = (5.2, 2.5, 7.2, 5.6)
    plinth(m, b, 0.25, "concrete")
    plinth(m, g, 0.2, "concrete")
    town.block(m, b, 0.25, 3.0, "issue_cream", 0.02)
    gable(m, b, 3.0, 1.5, "issue_roof", "issue_cream", 0.3, "issue_white")
    town.block(m, g, 0.2, 2.5, "issue_cream", 0.02)
    m.box(((g[0] + g[2]) / 2, (g[1] + g[3]) / 2, 2.55), (2.15, 3.25, 0.1), "issue_roof", 0.02)
    with town.side(m, b, "s"):
        door(m, 2.3, "paint_blue", 1.0, 2.15, 0.2, lamp="amber")
        for u in (0.9, 3.7):
            m.window((u, -0.02, 1.7), 1.0, 1.1, cells=(2, 2), lit=1.0, light="warm", frame="issue_white")
            m.box((u, -0.1, 1.08), (1.2, 0.18, 0.08), "issue_white", 0)
            for side_ in (-1, 1):
                m.box((u + side_ * 0.68, -0.05, 1.7), (0.24, 0.05, 1.15), "paint_blue", 0)
        m.box((2.3, -0.4, 2.55), (1.6, 0.8, 0.09), "issue_white", 0.02)
        m.cyl((2.3, -0.45, 2.45), 0.16, 0.06, "glow:white*3", sides=10)
        m.halo((2.3, -0.6, 2.3), 0.9, "white", 0.2)
        m.light((2.3, -0.9, 2.2), "warm", 0.8, 5.0)
    with town.side(m, g, "s"):
        m.box((1.0, -0.04, 1.2), (1.6, 0.06, 1.95), "issue_white", 0.01)
        for k in range(4):
            m.box((1.0, -0.08, 0.55 + k * 0.45), (1.56, 0.02, 0.03), "steel", 0)
        m.box((1.82, -0.1, 1.7), (0.12, 0.08, 0.2), "black", 0)
    for face_, u in (("w", 1.9), ("n", 1.3), ("n", 3.3)):
        with town.side(m, b, face_):
            m.window((u, -0.02, 1.7), 0.9, 1.0, cells=(2, 2), lit=0.6, light="warm", frame="issue_white")
    town.chimney(m, 1.3, 4.6, 3.8, 0.7, 0.14, "issue_white")
    # the walk, and two identical shrubs cut to identical height
    for k in range(4):
        m.box((2.9, 0.15 + k * 0.42, 0.03), (1.0, 0.34, 0.05), "tiles_white", 0)
    for x in (1.0, 4.7):
        m.cyl((x, 1.45, 0.12), 0.24, 0.24, "issue_white", sides=10)
        m.ball((x, 1.45, 0.55), 0.34, "cabbage", 9, 6)
    m.pool((2.9, 0.4, 0), 3.2, "white", 0.1, 1.8)
    return done(m)


def acres_notice():
    """The residents' notice: a glazed case on two posts, a red heading, tidy lines and one approved green tick."""
    m = new("acres_notice", 473)
    m.grime = 0.1
    m.push((0.5, 0.5, 0))
    for x in (-0.36, 0.36):
        m.box((x, 0, 0.5), (0.08, 0.08, 1.0), "issue_white", 0.01)
    m.box((0, 0, 1.32), (0.96, 0.1, 0.78), "issue_white", 0.02)
    m.box((0, -0.06, 1.58), (0.84, 0.02, 0.16), "issue_red", 0)
    for k, w in enumerate((0.7, 0.62, 0.72, 0.4)):
        m.box((-0.36 + w / 2, -0.06, 1.39 - k * 0.11), (w, 0.02, 0.04), "paint_blue", 0)
    m.box((0.27, -0.065, 1.07), (0.14, 0.02, 0.05), "paint_green", 0, turn=(0, 45, 0))
    m.box((0.33, -0.065, 1.12), (0.22, 0.02, 0.05), "paint_green", 0, turn=(0, -45, 0))
    m.box((0, 0, 1.75), (1.08, 0.22, 0.07), "issue_roof", 0.02)
    m.pop()
    return done(m)


def acres_fence():
    """Regulation height, regulation white, no picket missing."""
    m = new("acres_fence", 471)
    m.grime = 0.1
    m.push((0, 0.5, 0))
    for i in range(15):
        x = 0.1 + 2.8 * i / 14
        m.box((x, 0, 0.38), (0.09, 0.035, 0.66), "issue_white", 0)
        m.box((x, 0, 0.73), (0.064, 0.035, 0.064), "issue_white", 0, turn=(0, 45, 0))
    for z in (0.24, 0.56):
        m.box((1.5, 0.045, z), (2.9, 0.035, 0.07), "issue_white", 0)
    m.pop()
    return done(m)


def acres_tulips():
    """Eight tulips, evenly spaced. A ninth was reported."""
    m = new("acres_tulips", 481)
    m.grime = 0.1
    m.push((0.5, 0.5, 0))
    m.box((0, 0, 0.09), (0.94, 0.6, 0.18), "issue_white", 0.02)
    m.box((0, 0, 0.19), (0.82, 0.48, 0.03), "soil", 0)
    for x in (-0.3, -0.1, 0.1, 0.3):
        for y in (-0.13, 0.13):
            m.rod((x, y, 0.19), (x, y, 0.45), 0.014, "leaf", 4)
            m.cyl((x, y, 0.49), 0.045, 0.1, "issue_red", sides=6, top=0.065)
    m.pop()
    return done(m)


# -- the dead highway ----------------------------------------------------------------------------------------------------
def _rebar(m, x, y, z, n, up=0.6, spread=0.25):
    for _ in range(n):
        a = (x + m.rng.uniform(-spread, spread), y + m.rng.uniform(-spread, spread), z)
        b = (a[0] + m.rng.uniform(-.3, .3), a[1] + m.rng.uniform(-.3, .3), z + m.rng.uniform(0.2, up))
        m.rod(a, b, 0.025, "rust", 4)


def highway_pier():
    """Two legs and what is left of the beam they carried."""
    m = new("highway_pier", 441)
    m.push((1.0, 1.0, 0))
    m.box((0, 0, 0.2), (1.9, 1.9, 0.4), "concrete_dark", 0.08)
    m.box((0, 0, 3.4), (1.25, 1.25, 6.4), "concrete", 0.12, taper=0.9)
    m.box((0, 0, 6.85), (1.7, 1.5, 0.55), "concrete", 0.08)
    m.box((-0.35, 0, 7.3), (1.6, 1.3, 0.35), "concrete_dark", 0.06, turn=(0, -5, 0))
    _rebar(m, 0.55, 0, 7.15, 9, 0.8, 0.3)
    for _ in range(5):
        m.ball((m.rng.uniform(-.6, .6), -0.62, m.rng.uniform(0.5, 4.2)), m.rng.uniform(0.18, 0.4), "leaf", 6, 3, 1.6)
    m.box((0, -0.68, 2.6), (0.75, 0.02, 0.5), "paint_yellow", 0)
    m.box((0, -0.7, 2.6), (0.6, 0.02, 0.07), "black", 0)
    for k in range(3):
        m.ball((m.rng.uniform(-1, 1), m.rng.uniform(-1.1, -0.7), 0.08), m.rng.uniform(0.15, 0.32), "concrete", 5, 3, 0.6)
    m.pop()
    return done(m)


def highway_span():
    """A whole deck that came down on one side and has been a field since."""
    m = new("highway_span", 451)
    # the slab, its far end still on a stump
    m.push((4.3, 2.0, 0.0))
    m.box((0, 0, 1.0), (7.4, 3.6, 0.45), "concrete", 0.08, turn=(0, -13, 0))
    m.box((0.02, 0, 1.25), (7.2, 3.2, 0.05), "asphalt", 0, turn=(0, -13, 0))
    for k in range(4):
        x = -2.6 + k * 1.7
        m.box((x * 0.975, 0, 1.29 + x * 0.231), (0.8, 0.14, 0.02), "paint_yellow", 0, turn=(0, -13, 0))
    for y in (-1.72, 1.72):
        m.box((0.4, y, 1.6), (5.6, 0.18, 0.5), "concrete_dark", 0.04, turn=(0, -13, 0))
    m.box((2.9, 0, 0.7), (1.2, 2.6, 1.4), "concrete_dark", 0.1)
    for y in (-1.4, -0.4, 0.6, 1.5):
        m.rod((-3.55, y, 0.22), (-4.1 - m.rng.uniform(0, .3), y + m.rng.uniform(-.2, .2), 0.05 + m.rng.uniform(0, .5)), 0.03, "rust", 4)
        m.rod((3.6, y, 1.86), (4.1, y, 1.8 + m.rng.uniform(-.3, .4)), 0.03, "rust", 4)
    for _ in range(12):
        m.box((m.rng.uniform(-4.2, -2.6), m.rng.uniform(-2.0, 2.0), 0.12), (m.rng.uniform(.2, .6), m.rng.uniform(.2, .5), 0.24),
              m.rng.choice(["concrete", "concrete_dark"]), 0.04, turn=(m.rng.uniform(-20, 20), m.rng.uniform(-20, 20), m.rng.uniform(0, 90)))
    for _ in range(10):
        x = m.rng.uniform(-3.4, 3.2)
        m.ball((x, m.rng.choice([-1.85, 1.85]), 0.15), m.rng.uniform(0.25, 0.5), m.rng.choice(["leaf", "leaf_dry"]), 6, 3, 0.8)
    m.pop()
    return done(m)


BUILDERS = [home_cream, home_sage, home_tall, home_long, shed_small, picket_fence, field_gate, veg_patch, apple_tree,
            pear_tree, haystack, woodpile, hand_cart, post_lantern, acres_lamp, acres_home, acres_notice, acres_fence, acres_tulips, highway_pier, highway_span]

if __name__ == "__main__":
    nk.run("country", {f.__name__: f for f in BUILDERS})
