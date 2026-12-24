"""City kit: the capital's furniture and monuments. State power above, crowded shops below: concrete, black glass,
sodium, and a few huge cold screens. See nk.py.

Every builder works round the middle of its footprint (x in -W/2..W/2, y in -D/2..D/2, front at -y).

    blender -b --python tools/blender/neon/city.py -- [name ...]
"""

import math
import os
import sys
import zlib

from mathutils import Vector

sys.path.insert(0, os.path.dirname(__file__))
import nk  # noqa: E402

BUILDERS = {}
TAU = math.tau


def prop(w, d, grime=1.0, ao=True):
    def register(f):
        def build():
            m = nk.Model(f.__name__, zlib.crc32(f.__name__.encode()) % 10000, grime, ao)
            m.push(((w - 1) / 2, (d - 1) / 2, 0))
            f(m)
            return m
        BUILDERS[f.__name__] = build
        return f
    return register


def card(m, name, corners, power=1.6, does="steady", material="nk_sign"):
    """An atlas cell on any four corners (bottom left, bottom right, top right, top left of the picture)."""
    c = nk.ATLAS["cells"][name]
    size = nk.ATLAS["size"]
    u0, u1 = c["x"] / size, (c["x"] + c["w"]) / size
    v1, v0 = 1 - c["y"] / size, 1 - (c["y"] + c["h"]) / size
    how = {"steady": 1.0, "flicker": 0.75, "scroll": 0.5, "screen": 0.25}[does]
    m.face(list(corners), (min(power / 4, 1.0), m.rng.random(), how), None, True, material, [(u0, v0), (u1, v0), (u1, v1), (u0, v1)])


def sodium_pool(m, x, y, size=4.0, power=0.25, colour="sodium"):
    m.pool((x, y, 0.02), size, colour, power)


# -- the monument -------------------------------------------------------------------------------------------------------
@prop(6, 6)
def city_colossus(m):
    """A seated figure in a robe, twenty-two metres of poured concrete, with a screen where the face was."""
    for z, s, h in ((0.3, 5.9, 0.6), (0.9, 5.3, 0.6), (2.2, 4.6, 2.0)):
        m.box((0, 0, z), (s, s, h), "concrete_dark", 0.1)
    m.box((0, -2.32, 2.3), (2.6, 0.06, 1.0), "black", 0)
    m.sign("ministry_seal", (0, -2.36, 2.3), height=1.0, housing=None, power=0.7)
    # The throne's back, stepped, behind it all.
    m.box((0, 2.05, 10.2), (4.6, 0.8, 14.0), "concrete_dark", 0.12, taper=0.82)
    for x in (-2.45, 2.45):
        m.box((x, 1.9, 8.0), (0.5, 1.1, 9.6), "concrete", 0.08)
    # Feet, shins under the robe, lap.
    for x in (-0.9, 0.9):
        m.box((x, -1.95, 3.5), (1.0, 1.1, 0.6), "concrete", 0.18)
        m.box((x, -1.45, 5.6), (1.35, 1.2, 4.2), "concrete", 0.3, taper=0.86)
    m.box((0, -1.5, 5.5), (1.1, 0.7, 4.3), "concrete_dark", 0.1)
    m.box((0, -0.25, 8.3), (3.9, 3.4, 1.5), "concrete", 0.4)
    m.box((0, 1.0, 5.5), (3.8, 1.8, 4.6), "concrete_dark", 0.2)
    for x in (-2.1, 2.1):  # armrests and the arms on them, hands over the ends
        m.box((x, 0.1, 9.3), (0.85, 3.3, 0.7), "concrete_dark", 0.15)
        m.box((x, -0.55, 10.0), (0.75, 2.2, 0.75), "concrete", 0.25)
        m.box((x, -1.85, 9.95), (0.8, 0.55, 0.6), "concrete", 0.2)
        for k in range(3):
            m.box((x - 0.24 + k * 0.24, -2.15, 9.7), (0.17, 0.2, 0.55), "concrete", 0.06)
        m.rod((x * 0.96, 0.7, 10.0), (x * 0.78, 0.95, 13.9), 0.48, "concrete", 8, top=0.62)
    # Torso, folds, shoulders, neck, head.
    m.box((0, 0.95, 11.8), (2.8, 1.8, 5.6), "concrete", 0.4, taper=1.16)
    for k, x in enumerate((-0.95, -0.35, 0.3, 0.85)):
        m.box((x, 0.02 - 0.03 * (k % 2), 11.4), (0.16, 0.2, 4.6), "concrete_dark", 0.05, turn=(0, 9 - 6 * k, 0))
    m.box((0, 0.95, 14.6), (4.2, 1.9, 0.9), "concrete", 0.4, taper=0.8)
    m.cyl((0, 0.8, 15.5), 0.65, 1.0, "concrete_dark", sides=10)
    m.box((0, 0.65, 17.8), (3.0, 2.3, 3.7), "concrete", 0.5)
    m.box((0, 0.75, 20.1), (3.4, 2.5, 0.9), "concrete_dark", 0.2)
    for x in (-1.2, -0.4, 0.4, 1.2):
        m.box((x, 0.75, 21.1), (0.22, 0.5, 1.4 - abs(x) * 0.35), "concrete_dark", 0.05)
    for x in (-1.62, 1.62):
        m.box((x, 0.6, 17.2), (0.35, 1.5, 4.4), "concrete", 0.12)
    # The face: a screen, lit and broken.
    m.box((0, -0.54, 17.75), (2.4, 0.1, 2.9), "black", 0)
    card(m, "screen_error", ((-1.12, -0.61, 16.4), (1.12, -0.61, 16.4), (1.12, -0.61, 19.1), (-1.12, -0.61, 19.1)), 1.5, "screen")
    for a, b in (((-1.1, 18.9), (-0.25, 17.9)), ((-0.25, 17.9), (-0.45, 17.1)), ((-0.25, 17.9), (0.5, 17.5)),
                 ((0.5, 17.5), (1.12, 17.75)), ((0.5, 17.5), (0.35, 16.4))):
        m.rod((a[0], -0.64, a[1]), (b[0], -0.64, b[1]), 0.035, "black", 4)
    m.box((0.82, -0.63, 18.75), (0.55, 0.04, 0.6), "black", 0, turn=(0, 24, 0))
    m.halo((0, -0.9, 17.8), 4.6, "white", 0.14)
    # Floodlights in the plinth, and what they throw up the robe.
    for x in (-1.9, 1.9):
        m.box((x, -2.75, 0.75), (0.5, 0.35, 0.3), "gunmetal", 0.04, turn=(30, 0, 0))
        m.box((x, -2.82, 0.92), (0.38, 0.22, 0.05), "glow:sodium*6", 0, turn=(30, 0, 0))
        m.halo((x, -3.0, 1.0), 2.2, "sodium", 0.5)
        sodium_pool(m, x, -2.9, 4.5, 0.35)
    for x in (-2.95, 2.95):
        m.box((x, -0.2, 0.75), (0.1, 3.2, 0.1), "glow:sodium*4", 0)
    for _ in range(14):  # rain's streaks
        x, z = m.rng.uniform(-1.3, 1.3), m.rng.uniform(10.5, 13.6)
        m.box((x, -0.03, z), (m.rng.uniform(0.04, 0.1), 0.03, m.rng.uniform(0.7, 2.0)), "black", 0)
    m.light((0, -3.4, 2.5), "sodium", 4.0, 16.0)
    m.light((0, -3.2, 12.5), "white", 1.4, 9.0)


# -- the gate over the avenue ------------------------------------------------------------------------------------------
@prop(14, 3)
def city_arch(m):
    """Two concrete legs, one slab, and a light that reads everyone who walks under it. The legs cover x 0..2 and 11..13:
    place `city_leg_3x3` under each."""
    for s in (-1, 1):
        x = s * 5.55
        m.box((x, 0, 0.35), (2.95, 2.95, 0.7), "concrete_dark", 0.08)
        m.box((x, 0, 4.6), (2.5, 2.4, 8.6), "concrete", 0.12, taper=0.92)
        for dx in (-0.8, 0.0, 0.8):
            m.box((x + dx, -1.3, 4.4), (0.34, 0.45, 7.8), "concrete_dark", 0.05)
        # A scanning slot on the inner face.
        m.box((x - s * 1.24, 0, 3.0), (0.08, 0.5, 4.2), "black", 0)
        for z in (1.5, 2.6, 3.7, 4.8):
            m.box((x - s * 1.3, 0, z), (0.04, 0.4, 0.09), "pulse:red*4", 0)
        m.box((x, -1.24, 1.5), (1.1, 0.06, 1.9), "black", 0)
        m.sign("poster_union" if s < 0 else "poster_concord", (x, -1.29, 1.5), width=0.95, housing=None, power=0.7)
        m.box((x, -1.5, 7.2), (0.5, 0.3, 0.2), "gunmetal", 0.03)
        m.box((x, -1.5, 7.08), (0.4, 0.24, 0.05), "glow:sodium*6", 0)
        m.halo((x, -1.7, 7.0), 1.8, "sodium", 0.45)
        sodium_pool(m, x, -2.3, 4.0, 0.3)
    m.box((0, 0, 10.0), (13.9, 2.7, 2.4), "concrete", 0.15)
    m.box((0, 0, 11.45), (14.0, 2.95, 0.5), "concrete_dark", 0.08)
    m.box((0, 0, 12.1), (9.0, 2.2, 0.9), "concrete_dark", 0.12)
    for k in range(15):
        m.box((-6.3 + k * 0.9, -1.42, 10.0), (0.3, 0.2, 2.2), "concrete_dark", 0.02)
    m.box((0, -1.5, 10.0), (3.0, 0.12, 2.3), "black", 0.02)
    m.sign("ministry_seal", (0, -1.58, 10.0), height=2.0, housing=None, power=1.3)
    for s in (-1, 1):
        m.sign("sign_ministry", (s * 3.9, -1.56, 10.0), width=3.8, power=1.2)
    # The scanning bars under the slab.
    for y, c in ((-1.0, "white"), (0.0, "red"), (1.0, "white")):
        m.box((0, y, 8.74), (8.4, 0.22, 0.1), "gunmetal", 0)
        m.box((0, y, 8.66), (8.2, 0.12, 0.05), ("pulse:%s*5" if c == "red" else "glow:%s*3") % c, 0)
    for x in (-3.0, 0.0, 3.0):
        m.beam((x, 0, 8.6), 1.3, 7.0, "white", 0.035)
    for x in (-6.4, 6.4):
        m.rod((x, 0, 11.6), (x, 0, 14.0), 0.08, "gunmetal")
        m.ball((x, 0, 14.05), 0.14, "pulse:red*6", 8, 5)
    m.light((0, -0.5, 8.0), "white", 1.5, 11.0)


# -- screens and holograms ---------------------------------------------------------------------------------------------
def person(m, turn, height, lean=0.0):
    """A standing figure as one flat sheet of light, `height` tall, facing -y before `turn`."""
    k = height / 14.0
    half = [(0.55, 0.0), (0.95, 0.0), (0.85, 3.4), (0.95, 6.8)]
    parts = [
        [(-1.15, 0.2), (-0.25, 0.2), (-0.1, 6.4), (-1.25, 6.4)],              # legs
        [(0.25, 0.2), (1.15, 0.2), (1.25, 6.4), (0.1, 6.4)],
        [(-1.25, 6.5), (1.25, 6.5), (1.0, 8.2), (-1.0, 8.2)],                 # hips and waist
        [(-1.0, 8.25), (1.0, 8.25), (1.85, 11.3), (-1.85, 11.3)],             # chest
        [(-2.45, 7.0), (-1.95, 7.0), (-1.4, 10.9), (-1.95, 11.2)],            # arms
        [(1.95, 7.0), (2.45, 7.0), (1.95, 11.2), (1.4, 10.9)],
        [(-0.32, 11.35), (0.32, 11.35), (0.3, 11.9), (-0.3, 11.9)],           # neck
        [(-0.55, 11.95), (0.55, 11.95), (0.8, 12.9), (-0.8, 12.9)],           # head
        [(-0.8, 12.95), (0.8, 12.95), (0.45, 13.85), (-0.45, 13.85)],
    ]
    del half, lean
    a = math.radians(turn)
    for p in parts:
        pts = [(x * k * math.cos(a), x * k * math.sin(a), 1.2 + z * k) for x, z in p]
        card(m, "fill_cyan", pts, 0.75, material="nk_holo")


@prop(4, 4)
def city_holo_ad(m):
    """Somebody fourteen metres tall who is very glad about something, on a projector as big as a van."""
    m.box((0, 0, 0.35), (3.9, 3.9, 0.7), "concrete_dark", 0.1)
    m.cyl((0, 0, 0.85), 1.7, 0.4, "gunmetal", sides=16)
    m.cyl((0, 0, 1.1), 1.3, 0.14, "black", sides=16)
    for k in range(16):
        a = k * TAU / 16
        m.box((1.52 * math.cos(a), 1.52 * math.sin(a), 1.07), (0.22, 0.12, 0.05), "glow:cyan*5", 0, turn=k * 22.5 + 90)
    for x in (-1.6, 1.6):
        for y in (-1.6, 1.6):
            m.box((x, y, 1.0), (0.3, 0.3, 0.6), "gunmetal", 0.04)
            m.box((x, y, 1.33), (0.2, 0.2, 0.06), "glow:cyan*6", 0)
    person(m, 0, 14.0)
    person(m, 90, 14.0)
    for z, w in ((4.0, 5.2), (9.6, 5.8)):
        card(m, "holo_ring", ((-w / 2, -w / 2, z), (w / 2, -w / 2, z), (w / 2, w / 2, z), (-w / 2, w / 2, z)), 0.7, material="nk_holo")
    card(m, "holo_face", ((-1.4, -0.12, 13.6), (1.4, -0.12, 13.6), (1.4, -0.12, 16.4), (-1.4, -0.12, 16.4)), 0.9, material="nk_holo")
    m.beam((0, 0, 15.0), 2.2, 13.8, "cyan", 0.04)
    m.halo((0, -0.6, 7.0), 9.0, "cyan", 0.07)
    m.pool((0, 0, 0.02), 7.0, "cyan", 0.3)
    m.light((0, -1.0, 3.0), "cyan", 2.2, 10.0)


@prop(3, 3)
def city_screen_tower(m):
    """An advert mast: four faces, eighteen metres, never the same minute twice."""
    m.box((0, 0, 0.45), (2.9, 2.9, 0.9), "concrete_dark", 0.1)
    for x in (-1.15, 1.15):
        for y in (-1.15, 1.15):
            m.rod((x, y, 0.8), (x, y, 17.4), 0.09, "gunmetal", 6)
    m.box((0, 0, 9.3), (1.9, 1.9, 16.4), "black", 0)
    for z in (2.6, 8.0, 13.4, 17.5):
        m.box((0, 0, z), (2.55, 2.55, 0.22), "gunmetal", 0.03)
    ads = [("poster_concord", "poster_halcyon"), ("poster_volt", "poster_kestrel"), ("poster_moss", "poster_tidewell"),
           ("poster_halcyon", "poster_concord")]
    for i, turn in enumerate((0, 90, 180, 270)):
        m.push((0, 0, 0), turn)
        y = -1.19
        for name, z0, z1 in ((ads[i][0], 2.8, 7.8), (ads[i][1], 8.2, 13.2)):
            card(m, name, ((-1.05, y, z0), (0.62, y, z0), (0.62, y, z1), (-1.05, y, z1)), 1.5, "screen")
        # The words running down the edge: a ticker stood on end.
        for name, z0, z1 in (("ticker_news", 2.8, 13.2),):
            card(m, name, ((1.08, y, z1), (1.08, y, z0), (0.72, y, z0), (0.72, y, z1))[::1], 1.6, "scroll")
        card(m, "screen_boot", ((-1.05, y, 13.7), (1.05, y, 13.7), (1.05, y, 17.2), (-1.05, y, 17.2)), 1.2, "screen")
        m.pool((0, -3.0, 0.02), 4.5, "blue", 0.16)
        m.pop()
    m.rod((0, 0, 17.5), (0, 0, 19.6), 0.07, "galv")
    m.ball((0, 0, 19.65), 0.13, "pulse:red*6", 8, 5)
    m.light((0, -2.4, 5.0), "white", 1.6, 10.0)


# -- at street level ----------------------------------------------------------------------------------------------------
@prop(2, 2)
def city_kiosk(m):
    m.box((0, 0, 0.08), (1.9, 1.9, 0.16), "concrete_dark", 0.02)
    m.box((0, 0.2, 1.25), (1.8, 1.3, 2.3), "panels_dark", 0.06)
    m.box((0, -0.47, 1.55), (1.45, 0.06, 0.95), "black", 0)
    m.box((0, -0.49, 1.5), (1.35, 0.04, 0.8), "glow:warm*1.4", 0)
    for x in (-0.45, 0.0, 0.45):
        m.box((x, -0.53, 1.3), (0.24, 0.06, 0.32), "paint_blue", 0.03)
    m.box((0, -0.62, 1.0), (1.6, 0.35, 0.08), "steel", 0.02)
    m.box((0, -0.55, 2.12), (1.5, 0.12, 0.3), "corrugated", 0, turn=(-25, 0, 0))
    m.box((0, 0.2, 2.5), (2.0, 1.55, 0.2), "gunmetal", 0.05)
    m.sign("ticker_trade", (0, -0.6, 2.5), width=1.9, power=1.3, depth=0.08)
    m.sign("screen_map", (-0.91, 0.2, 1.5), width=0.8, facing="-x", power=1.0)
    m.sign("poster_missing", (0.915, 0.2, 1.4), width=0.7, facing="+x", housing=None, power=0)
    m.fan_unit((0.4, 0.87, 0.7), 0.6, "+y")
    m.pool((0, -1.3, 0.02), 2.4, "warm", 0.22)


@prop(4, 1)
def city_ration_gate(m):
    """Four turnstiles and a reader that decides."""
    for k in range(5):
        x = -1.95 + k * 0.975
        m.box((x, 0, 0.55), (0.2, 0.8, 1.1), "gunmetal", 0.04)
        m.box((x, -0.42, 0.9), (0.13, 0.04, 0.16), "screen:green*3" if k != 2 else "screen:red*3", 0)
        m.box((x, 0, 1.14), (0.22, 0.84, 0.05), "steel", 0.01)
    for k in range(4):
        x = -1.46 + k * 0.975
        for dz, dy in ((0.0, -0.28), (0.3, 0.14), (-0.3, 0.14)):
            m.rod((x - 0.36, 0, 0.85), (x + 0.36, dy, 0.85 + dz), 0.025, "galv", 5)
        m.box((x, 0, 0.015), (0.7, 0.5, 0.03), "paint_yellow" if k != 2 else "paint_red", 0)
    for x in (-1.95, 1.95):
        m.rod((x, 0, 1.1), (x, 0, 2.7), 0.05, "gunmetal")
    m.box((0, 0, 2.75), (4.0, 0.2, 0.34), "panels_dark", 0.03)
    m.sign("sign_ministry", (0, -0.13, 2.75), width=1.5, housing=None, power=1.1)
    for x in (-1.3, 1.3):
        m.box((x, 0, 2.55), (0.7, 0.12, 0.04), "glow:white*3", 0)


@prop(3, 1)
def city_planter(m):
    """A tree the city planted, and the lamp it gets instead of sun."""
    m.box((0, 0, 0.35), (2.95, 0.95, 0.7), "panels_dark", 0.08)
    m.box((0, 0, 0.72), (2.7, 0.72, 0.06), "soil", 0)
    for y in (-0.49, 0.49):
        m.box((0, y, 0.62), (2.7, 0.02, 0.05), "glow:violet*4", 0)
    trunk = [(0.0, 0.0, 0.7), (0.06, 0.02, 1.7), (-0.08, 0.0, 2.5), (0.02, 0.03, 3.2)]
    for i, (a, b) in enumerate(zip(trunk, trunk[1:])):
        m.rod(a, b, 0.11 - i * 0.028, "wood", 6, top=0.085 - i * 0.028)
    for start, end in ((1, (-0.85, 0.1, 2.6)), (1, (0.7, -0.15, 2.3)), (2, (0.75, 0.2, 3.35)), (2, (-0.65, -0.2, 3.3)),
                       (3, (0.35, 0.0, 3.8)), (3, (-0.3, 0.15, 3.75))):
        m.rod(trunk[start], end, 0.035, "wood", 4, top=0.008)
        m.rod(end, (end[0] * 1.25, end[1], end[2] + 0.28), 0.012, "wood", 3, top=0.004)
    for x in (-1.1, 1.1):
        m.box((x, 0, 0.8), (0.16, 0.16, 0.08), "glow:violet*5", 0)
        m.halo((x, -0.3, 1.0), 1.3, "violet", 0.25)
    m.pool((0, -0.9, 0.02), 3.4, "violet", 0.22)


@prop(1, 1)
def city_lamp(m):
    """The state's own lamp: taller than it needs to be."""
    m.cyl((0, 0, 0.25), 0.36, 0.5, "concrete_dark", sides=8)
    m.rod((0, 0, 0.4), (0, 0, 8.0), 0.17, "gunmetal", 8, top=0.09)
    for z in (1.6, 6.4):
        m.cyl((0, 0, z), 0.2, 0.18, "brass", sides=8)
    for s in (-1, 1):
        m.pipe([(0, 0, 7.2), (s * 0.55, 0, 8.0), (s * 1.25, 0, 8.05)], 0.06, "gunmetal", 6)
        m.box((s * 1.45, 0, 7.98), (0.75, 0.4, 0.2), "panels_dark", 0.05)
        m.box((s * 1.45, 0, 7.86), (0.6, 0.3, 0.05), "glow:sodium*6", 0)
        m.halo((s * 1.45, -0.25, 7.8), 1.8, "sodium", 0.45)
        sodium_pool(m, s * 1.45, 0, 5.0, 0.2)
    m.rod((0, 0, 8.0), (0, 0, 8.9), 0.05, "brass", 5, top=0.0)
    m.light((0, -0.4, 7.4), "sodium", 2.6, 12.0)


@prop(1, 1)
def city_lamp_cold(m):
    """The same lamp with a white head: the state's light over the people it is counting."""
    m.cyl((0, 0, 0.25), 0.36, 0.5, "concrete_dark", sides=8)
    m.rod((0, 0, 0.4), (0, 0, 8.0), 0.17, "gunmetal", 8, top=0.09)
    for z in (1.6, 6.4):
        m.cyl((0, 0, z), 0.2, 0.18, "brass", sides=8)
    for s in (-1, 1):
        m.pipe([(0, 0, 7.2), (s * 0.55, 0, 8.0), (s * 1.25, 0, 8.05)], 0.06, "gunmetal", 6)
        m.box((s * 1.45, 0, 7.98), (0.75, 0.4, 0.2), "panels_dark", 0.05)
        m.box((s * 1.45, 0, 7.86), (0.6, 0.3, 0.05), "glow:white*4", 0)
        m.halo((s * 1.45, -0.25, 7.8), 1.8, "white", 0.3)
        sodium_pool(m, s * 1.45, 0, 5.0, 0.13, "white")
    m.rod((0, 0, 8.0), (0, 0, 8.9), 0.05, "brass", 5, top=0.0)
    m.light((0, -0.4, 7.4), "white", 1.7, 11.0)


@prop(1, 1)
def city_bollard(m):
    m.cyl((0, 0, 0.45), 0.2, 0.9, "concrete_dark", sides=8, top=0.17)
    m.cyl((0, 0, 0.74), 0.19, 0.08, "glow:sodium*4", sides=8)
    m.cyl((0, 0, 0.93), 0.19, 0.08, "gunmetal", sides=8)


@prop(3, 2)
def city_stair_vent(m):
    """A stair down to the trains that no longer stop, breathing warm."""
    m.box((0.45, 0, 0.02), (2.0, 1.5, 0.04), "black", 0)
    for i in range(5):
        m.box((-0.35 + i * 0.4, 0, 0.19 - i * 0.04), (0.36, 1.45, 0.06), "concrete_dark", 0.01)
    for y in (-0.85, 0.85):
        m.box((0.4, y, 0.5), (2.2, 0.2, 1.0), "concrete", 0.04)
        m.rod((-0.6, y, 1.25), (1.5, y, 1.25), 0.04, "galv", 5)
        for x in (-0.6, 0.45, 1.5):
            m.rod((x, y, 1.0), (x, y, 1.25), 0.03, "galv", 4)
    m.box((1.38, 0, 0.6), (0.2, 1.9, 1.2), "concrete", 0.04)
    for y in (-0.85, 0.85):
        m.rod((-0.62, y, 0), (-0.62, y, 2.5), 0.05, "gunmetal")
    m.box((-0.62, 0, 2.55), (0.18, 1.9, 0.4), "panels_dark", 0.02)
    m.sign("way_line", (-0.73, 0, 2.55), width=1.6, facing="-x", power=1.4, back=True)
    m.box((-1.15, 0.55, 0.28), (0.55, 0.55, 0.56), "gunmetal", 0.04)
    m.vent((-1.15, 0.26, 0.3), (0.45, 0.4))
    for i, (z, s, p) in enumerate(((0.7, 0.9, 0.11), (1.35, 1.4, 0.08), (2.2, 2.0, 0.05))):
        m.halo((-1.15 + i * 0.2, 0.3, z), s, "white", p)
    m.pool((0.3, 0, 0.3), 2.2, "warm", 0.25)


@prop(16, 4)
def city_monorail(m):
    """A length of the overhead line. Its pillars stand at x 1 and x 14 of the footprint, on the second row: put
    `city_leg_1x1` there."""
    for x in (-6.5, 6.5):
        m.box((x, -0.5, 0.2), (0.95, 0.95, 0.4), "concrete_dark", 0.06)
        m.box((x, -0.5, 4.4), (0.7, 0.7, 8.4), "concrete", 0.08)
        m.box((x, 0, 8.8), (1.0, 2.6, 0.6), "concrete", 0.1)
        m.box((x, -0.88, 3.0), (0.4, 0.06, 1.4), "black", 0)
        m.sign("poster_volt" if x < 0 else "poster_halcyon", (x, -0.93, 3.0), width=0.55, housing=None, power=0.8)
        m.box((x, -0.87, 1.4), (0.08, 0.04, 1.4), "glow:sodium*4", 0)
    m.box((0, 0, 9.45), (16.0, 1.5, 0.75), "concrete_dark", 0.08)
    for y in (-0.55, 0.55):
        m.box((0, y, 9.95), (16.0, 0.16, 0.24), "gunmetal", 0.02)
        m.box((0, y * 1.5, 9.2), (16.0, 0.08, 0.1), "rust", 0)
    for k in range(9):
        m.box((-7.6 + k * 1.9, 0, 8.98), (0.16, 1.8, 0.2), "gunmetal", 0.02)
    for x in (-3.0, 3.0):
        m.box((x, 0, 9.04), (1.2, 0.3, 0.06), "glow:sodium*5", 0)
        m.halo((x, -0.2, 8.9), 1.6, "sodium", 0.35)
        sodium_pool(m, x, 0, 4.5, 0.2)
    m.cable((-8, -0.9, 9.1), (0, -0.9, 9.1), 0.35, 0.03, 2)
    m.cable((0, -0.9, 9.1), (8, -0.9, 9.1), 0.35, 0.03, 2)


@prop(16, 8)
def city_tram_shed(m):
    """The terminus roof: ribs, what glass is left, and lamps. Pillars stand on x 0, 5, 10 and 15 of the first and last
    rows: put `city_leg_1x1` there."""
    xs = (-7.5, -2.5, 2.5, 7.5)
    for x in xs:
        for y in (-3.5, 3.5):
            m.box((x, y, 0.2), (0.6, 0.6, 0.4), "concrete_dark", 0.05)
            m.rod((x, y, 0.3), (x, y, 5.6), 0.15, "gunmetal", 8)
            m.rod((x, y, 4.2), (x, y * 0.6, 5.6), 0.06, "gunmetal", 5)
        arc = [(x, -3.95, 5.4), (x, -3.0, 6.4), (x, -1.6, 7.15), (x, 0, 7.4), (x, 1.6, 7.15), (x, 3.0, 6.4), (x, 3.95, 5.4)]
        for a, b in zip(arc, arc[1:]):
            m.rod(a, b, 0.09, "gunmetal", 5)
        m.rod((x, -3.5, 5.6), (x, 3.5, 5.6), 0.05, "rust", 4)
    ys = [(-3.95, 5.4), (-3.0, 6.4), (-1.6, 7.15), (0, 7.4), (1.6, 7.15), (3.0, 6.4), (3.95, 5.4)]
    for y, z in ys:
        m.rod((-8, y, z), (8, y, z), 0.05, "gunmetal", 4)
    for (y0, z0), (y1, z1) in zip(ys, ys[1:]):
        for i in range(16):
            if m.rng.random() < 0.55 and not -1.7 < (y0 + y1) / 2 < -0.5:
                x = -8 + i
                m.quad((x + 0.05, y0, z0), (x + 0.95, y0, z0), (x + 0.95, y1, z1), (x + 0.05, y1, z1),
                       "glass" if m.rng.random() < 0.8 else "corrugated_rust", True)
    for x in (-5.0, 0.0, 5.0):
        m.rod((x, 0, 7.3), (x, 0, 4.9), 0.02, "black", 3)
        m.box((x, 0, 4.85), (1.1, 0.5, 0.16), "panels_dark", 0.04)
        m.box((x, 0, 4.74), (0.9, 0.36, 0.05), "glow:sodium*6", 0)
        m.halo((x, -0.3, 4.7), 2.0, "sodium", 0.4)
        sodium_pool(m, x, 0, 6.0, 0.25)
    m.sign("screen_trains", (-2.5, -3.7, 4.2), width=1.8, power=1.2, back=True)
    m.sign("way_line", (2.5, -3.72, 4.5), width=3.4, power=1.3, back=True)
    for x in (-3.4, 3.4):
        m.light((x, 0, 4.4), "sodium", 2.0, 9.0)


# -- the queue: what the gate square is for -----------------------------------------------------------------------------
@prop(1, 1)
def city_queue_rail(m):
    """One tile of queue rail on the tile's north edge: a post, a pale bar at the knee and a yellow one at the hip."""
    m.box((0, 0.5, 0.03), (0.3, 0.3, 0.06), "gunmetal", 0.01)
    m.box((0, 0.5, 0.56), (0.15, 0.15, 1.08), "galv", 0.02)
    m.box((0, 0.5, 0.55), (1.0, 0.08, 0.09), "galv", 0.01)
    m.box((0, 0.5, 1.08), (1.0, 0.13, 0.13), "paint_yellow", 0.02)


@prop(1, 1)
def city_queue_lamp(m):
    """A rail post with a cold strip lamp bent over the lane to the south, so whoever is counting can read faces."""
    city_queue_rail(m)
    m.rod((0, 0.5, 1.1), (0, 0.5, 2.55), 0.05, "gunmetal", 6)
    m.rod((0, 0.5, 2.55), (0, 0.0, 2.75), 0.045, "gunmetal", 6)
    m.box((0, -0.1, 2.75), (0.8, 0.2, 0.1), "panels_dark", 0.02)
    m.box((0, -0.1, 2.69), (0.72, 0.14, 0.03), "glow:white*3", 0)
    m.halo((0, -0.22, 2.66), 0.8, "white", 0.2)
    m.pool((0, -0.5, 0), 4.6, "white", 0.22)
    m.light((0, -0.5, 2.55), "white", 4.5, 7.5)


PAINT_Z = 0.095  # road paint sits above the map's puddles (town/puddle.tscn is at 0.085)


def lane_arrow(m, x, surface="glow:white*0.55"):
    """A painted arrow on the ground, pointing east, its tail at `x`."""
    m.box((x + 0.3, 0, PAINT_Z), (0.6, 0.26, 0.012), surface, 0)
    m.quad((x + 0.6, -0.42, PAINT_Z + 0.006), (x + 1.1, 0, PAINT_Z + 0.006), (x + 0.6, 0.42, PAINT_Z + 0.006), (x + 0.6, 0, PAINT_Z + 0.006), surface)


def lane_digit(m, bars):
    """A stencilled number, to be read walking east: (u, v, across, up) bars in the reader's own frame."""
    for u, v, w, h in bars:
        m.box((v * 1.6, -u * 1.6, PAINT_Z), (h * 1.5, w * 1.5, 0.012), "glow:sodium*0.9", 0)


@prop(1, 1)
def city_lane_arrow(m):
    lane_arrow(m, -0.55)
    m.pool((0, 0, 0), 3.2, "white", 0.07)


@prop(1, 1)
def city_lane_mark_1(m):
    lane_digit(m, ((0.0, 0.0, 0.1, 0.56), (-0.09, 0.22, 0.1, 0.1), (0.0, -0.26, 0.32, 0.08)))


@prop(1, 1)
def city_lane_mark_2(m):
    lane_digit(m, ((0.0, 0.24, 0.36, 0.09), (0.0, 0.0, 0.36, 0.09), (0.0, -0.24, 0.36, 0.09),
                   (0.135, 0.12, 0.09, 0.24), (-0.135, -0.12, 0.09, 0.24)))


@prop(1, 1)
def city_speaker(m):
    """A post that reads numbers out: three horns and a red eye."""
    m.cyl((0, 0, 0.18), 0.26, 0.36, "concrete_dark", sides=8)
    m.rod((0, 0, 0.3), (0, 0, 4.3), 0.07, "gunmetal", 8)
    for z, (dx, dy) in ((4.0, (1, 0)), (3.75, (-1, 0)), (3.5, (0, -1))):
        m.rod((0, 0, z), (dx * 0.3, dy * 0.3, z), 0.07, "galv", 8)
        m.rod((dx * 0.28, dy * 0.28, z), (dx * 0.55, dy * 0.55, z), 0.08, "paint_grey", 10, top=0.2)
    m.box((0, 0, 4.4), (0.16, 0.16, 0.12), "glow:red*3", 0.02)
    m.box((0, -0.1, 1.5), (0.26, 0.08, 0.36), "panels_dark", 0.02)


# -- the service streets ------------------------------------------------------------------------------------------------
@prop(8, 1)
def city_kerb(m):
    """Eight tiles of kerb stone on the north edge, one of them sunk and one replaced."""
    for i in range(16):
        x = -3.75 + i * 0.5
        high = 0.08 if i == 5 else 0.14
        stone = "concrete_dark" if i == 11 else "concrete"
        m.box((x, 0.5, high / 2), (0.47, 0.22, high), stone, 0.02)


@prop(1, 1)
def city_kerb_one(m):
    """One tile of kerb, for what is left beside a crossing."""
    for x in (-0.25, 0.25):
        m.box((x, 0.5, 0.07), (0.47, 0.22, 0.14), "concrete", 0.02)


def _crossing(m, width, seed, worn=0.0):
    """One tile's depth of a crossing: bars lying along the traffic, side by side from kerb to dropped kerb.
    `worn` is how much of the paint has gone and how much dirt has come."""
    half = width / 2
    for side in (-1, 1):  # the kerb brought down to the road
        m.box((side * (half - 0.17), 0, PAINT_Z), (0.34, 1.0, 0.016), "concrete", 0)
    across = -half + 0.95
    k = 0
    while across <= half - 0.9:
        gone = (k * 7 + seed * 3) % 11
        if worn and gone < 7:  # two scuffed stubs where a bar was
            m.box((across - 0.12, -0.27, PAINT_Z + 0.006), (0.26, 0.42, 0.012), "glow:white*0.05", 0)
            m.box((across + 0.1, 0.25, PAINT_Z + 0.006), (0.3, 0.32, 0.012), "glow:white*0.035", 0)
        elif gone == 2:
            m.box((across, -0.18, PAINT_Z + 0.006), (0.6, 0.64, 0.012), "glow:white*0.08", 0)
        else:
            m.box((across, 0, PAINT_Z + 0.006), (0.6 if gone != 6 else 0.46, 1.0, 0.012),
                  "glow:white*0.05" if worn else "glow:white*0.095", 0)
        if worn and gone % 2 == 0:
            m.box((across + 0.45, (seed % 3 - 1) * 0.25, PAINT_Z + 0.014), (0.55, 0.4, 0.004), "soil", 0, turn=k * 37)
        across += 1.15
        k += 1


@prop(10, 1)
def city_crossing(m):
    _crossing(m, 10, 1)


@prop(10, 1)
def city_crossing_b(m):
    _crossing(m, 10, 4)


@prop(9, 1)
def city_crossing_nine(m):
    _crossing(m, 9, 2)


@prop(10, 1)
def city_crossing_door(m):
    _crossing(m, 10, 3, 1.0)


@prop(10, 1)
def city_crossing_door_b(m):
    _crossing(m, 10, 8, 1.0)


@prop(6, 3)
def city_bay(m):
    """A painted loading bay: a yellow frame and the stripes that mean do not stand here."""
    paint = "paint_yellow"
    for y in (-1.35, 1.35):
        m.box((0, y, PAINT_Z), (5.7, 0.14, 0.012), paint, 0)
    for x in (-2.78, 2.78):
        m.box((x, 0, PAINT_Z), (0.14, 2.7, 0.012), paint, 0)
    for k in range(4):
        m.box((-1.95 + k * 1.3, 0, PAINT_Z), (0.12, 3.0, 0.012), paint, 0, turn=(0, 0, -38))


@prop(1, 1)
def city_tap(m):
    """A standpipe: one tap, one basin, one bucket waiting its turn."""
    m.box((0, 0.1, 0.1), (0.9, 0.7, 0.2), "concrete_dark", 0.03)
    m.box((0, 0.05, 0.205), (0.66, 0.46, 0.012), "glow:cyan*0.18", 0)
    m.rod((0, 0.34, 0.1), (0, 0.34, 1.25), 0.05, "galv", 8)
    m.rod((0, 0.34, 1.2), (0, 0.02, 1.2), 0.04, "galv", 8)
    m.rod((0, 0.02, 1.2), (0, 0.02, 1.06), 0.035, "brass", 6)
    m.box((0, 0.34, 1.32), (0.2, 0.05, 0.05), "paint_red", 0.01)
    m.cyl((0.28, -0.28, 0.2), 0.16, 0.36, "paint_blue", sides=10, top=0.2)
    m.pool((0, 0, 0), 1.8, "cyan", 0.08)


@prop(8, 1)
def city_road_line(m):
    """Eight tiles of a lane line, worn to dashes."""
    for i in range(4):
        m.box((-3.0 + i * 2.0, 0, PAINT_Z), (1.3 if i != 2 else 0.7, 0.14, 0.012), "glow:white*0.22", 0)


@prop(4, 1)
def city_trough(m):
    """A concrete trough down the middle of the road: what the city calls a garden, gone to straw."""
    for x in (-0.98, 0.98):
        m.box((x, 0, 0.22), (1.86, 0.8, 0.44), "concrete", 0.04)
        m.box((x, 0, 0.445), (1.66, 0.6, 0.012), "soil", 0)
    for x in (-1.93, 1.93):
        m.box((x, 0, 0.25), (0.1, 0.86, 0.5), "paint_yellow", 0.02)
    m.box((0, -0.42, 0.4), (3.76, 0.05, 0.1), "paint_white", 0.01)
    for _ in range(90):
        x, y = m.rng.uniform(-1.75, 1.75), m.rng.uniform(-0.22, 0.22)
        if abs(x) < 0.18:
            continue
        lean = (m.rng.uniform(-0.14, 0.14), m.rng.uniform(-0.14, 0.14))
        m.rod((x, y, 0.44), (x + lean[0], y + lean[1], 0.44 + m.rng.uniform(0.25, 0.75)), 0.022, "leaf_dry", 3, top=0.003)


@prop(2, 1)
def city_wash_cart(m):
    """A two-wheeled cart parked with the washing still on it."""
    m.box((-0.1, 0, 0.62), (1.5, 0.82, 0.08), "wood", 0.01)
    for y in (-0.5, 0.5):
        m.cyl((-0.15, y, 0.4), 0.4, 0.08, "gunmetal", axis="y", sides=12)
        m.cyl((-0.15, y * 1.1, 0.4), 0.09, 0.05, "galv", axis="y", sides=8)
        m.rod((0.6, y * 0.7, 0.62), (1.0, y * 0.55, 0.5), 0.03, "wood", 4)
    m.box((0.55, 0, 0.3), (0.07, 0.07, 0.6), "wood", 0)
    for x, y, z, surface in ((-0.55, -0.18, 0.86, "panels_white"), (-0.5, 0.22, 0.82, "plastic_blue"),
                             (0.02, -0.12, 0.88, "paint_white"), (0.12, 0.2, 0.84, "tarp_orange"),
                             (-0.25, 0.02, 1.2, "composite"), (0.45, -0.05, 0.82, "paint_teal")):
        m.box((x, y, z), (0.52, 0.4, 0.36), surface, 0.12, turn=(0, 0, m.rng.uniform(-14, 14)))


@prop(2, 1)
def city_wash_stack(m):
    """Washing crates stacked to be collected, folded work clothes in the open ones."""
    for x, high, surface in ((-0.55, 3, "plastic_blue"), (0.15, 2, "plastic_yellow"), (0.72, 1, "plastic_blue")):
        turn = (0, 0, m.rng.uniform(-9, 9))
        for i in range(high):
            z = 0.19 + i * 0.36
            m.box((x, 0, z), (0.6, 0.52, 0.32), surface, 0.03, turn=turn)
            m.box((x, 0, z + 0.165), (0.66, 0.58, 0.04), "gunmetal", 0.01, turn=turn)
        m.box((x, 0, 0.19 + high * 0.36 - 0.11), (0.46, 0.38, 0.14), "panels_white", 0.05, turn=turn)


@prop(15, 2)
def city_shut_door(m):
    """The Ministry's way east, welded shut: two leaves, a seam, two braces and a cross nobody needs to read."""
    for s in (-1, 1):
        m.box((s * 6.6, -0.15, 4.4), (1.6, 0.9, 8.8), "concrete", 0.08)
        m.box((s * 6.6, -0.15, 8.95), (1.9, 1.05, 0.3), "concrete_dark", 0.05)
        # A leaf: ribbed plate, a hazard kick rail, notices pasted over notices.
        m.box((s * 2.9, 0.1, 3.8), (5.75, 0.3, 7.6), "paint_grey", 0.02)
        for z in (0.95, 2.6, 4.3, 6.0, 7.45):
            m.box((s * 2.9, -0.09, z), (5.75, 0.1, 0.18), "gunmetal", 0.01)
        for k in range(8):
            m.box((s * (0.45 + k * 0.72), -0.16, 0.45), (0.36, 0.05, 0.62), "paint_yellow", 0, turn=(0, 35, 0))
        for k, (x, z, w, h) in enumerate(((1.4, 1.7, 0.55, 0.75), (2.05, 1.55, 0.5, 0.65), (2.6, 1.8, 0.6, 0.8), (3.7, 1.6, 0.5, 0.7))):
            m.box((s * x, -0.07 - k * 0.004, z), (w, 0.03, h), "panels_white" if k % 3 else "paint_white", 0, turn=(0, (k * 7 - 9) * s, 0))
        # The braces that cross the whole leaf, bolted at both ends.
        for t in (-1, 1):
            m.box((s * 2.9, -0.2, 3.9), (8.6, 0.08, 0.3), "rust", 0.01, turn=(0, t * 50, 0))
    for i in range(40):
        m.ball((m.rng.uniform(-0.04, 0.04), -0.1, 0.15 + i * 0.19), m.rng.uniform(0.07, 0.11), "rust", 6, 4)
    m.box((0, -0.1, 8.15), (14.8, 0.8, 0.9), "concrete_dark", 0.06)
    # The seal and the name, both left to go dark.
    m.sign("ministry_seal", (0, -0.55, 8.2), height=1.2, housing="gunmetal", power=0.16)
    for s in (-1, 1):
        m.sign("sign_ministry", (s * 3.6, -0.52, 8.15), width=3.4, housing="gunmetal", power=0.1)
    # The cross, in the paint they use for lanes.
    for t in (-1, 1):
        m.box((0, -0.27, 4.1), (7.4, 0.02, 0.42), "paint_white", 0, turn=(0, t * 38, 0))


@prop(2, 2)
def city_guard_post(m):
    """A guard's booth with the shutter down and the stool still outside."""
    m.box((0, 0, 0.08), (1.9, 1.9, 0.16), "concrete_dark", 0.02)
    m.box((0, 0.15, 1.35), (1.6, 1.4, 2.4), "panels_olive", 0.04)
    m.box((0, -0.05, 2.65), (1.95, 1.9, 0.2), "gunmetal", 0.03)
    for k in range(7):
        m.box((0, -0.57, 1.25 + k * 0.14), (1.2, 0.05, 0.12), "corrugated", 0.01)
    m.box((0, -0.66, 1.13), (1.35, 0.2, 0.06), "steel", 0.01)
    m.box((0.35, -0.62, 1.6), (0.32, 0.02, 0.42), "panels_white", 0, turn=(0, -6, 0))
    m.cyl((-0.62, -0.78, 0.6), 0.2, 0.08, "wood", sides=8)
    for dx in (-0.12, 0.12):
        m.rod((-0.62 + dx, -0.78, 0.16), (-0.62, -0.78, 0.58), 0.025, "gunmetal", 4)
    m.rod((0.7, 0.5, 2.7), (0.7, 0.5, 3.4), 0.04, "gunmetal", 6)
    m.ball((0.7, 0.5, 3.45), 0.1, "pulse:red*3", 6, 4)


def _mirror(line):
    return [(-u, v) for u, v in line]


# Stencil digits as strokes in a box 0.9 wide and 1.8 high; the breaks in them are the stencil's bridges.
_OVAL = [(-0.1, 0.9), (-0.32, 0.82), (-0.45, 0.55), (-0.45, -0.55), (-0.32, -0.82), (-0.1, -0.9)]
_EIGHT_TOP = [(-0.09, 0.9), (-0.3, 0.82), (-0.4, 0.62), (-0.4, 0.32), (-0.3, 0.14), (-0.09, 0.05)]
_EIGHT_LOW = [(-0.09, -0.08), (-0.33, -0.17), (-0.45, -0.38), (-0.45, -0.62), (-0.32, -0.82), (-0.09, -0.9)]
_NINE = [[(-0.09, 0.9), (-0.3, 0.82), (-0.45, 0.55), (-0.45, 0.28), (-0.3, 0.04), (-0.05, -0.05), (0.22, 0.0)],
         [(0.09, 0.9), (0.32, 0.82), (0.45, 0.55), (0.45, -0.2), (0.32, -0.65), (0.05, -0.88), (-0.3, -0.84)]]
GLYPHS = {
    "0": [_OVAL, _mirror(_OVAL)],
    "1": [[(-0.3, 0.52), (-0.08, 0.76)], [(0.08, 0.9), (0.08, -0.52)], [(-0.3, -0.78), (0.42, -0.78)]],
    "2": [[(-0.45, 0.52), (-0.32, 0.8), (-0.04, 0.9), (0.26, 0.83), (0.43, 0.6), (0.43, 0.36), (0.28, 0.14)],
          [(0.14, 0.0), (-0.38, -0.56)], [(-0.45, -0.78), (0.45, -0.78)]],
    "3": [[(-0.42, 0.72), (-0.12, 0.88), (0.22, 0.84), (0.42, 0.62), (0.42, 0.32), (0.18, 0.06), (-0.18, 0.04)],
          [(0.2, -0.1), (0.45, -0.34), (0.45, -0.6), (0.24, -0.83), (-0.1, -0.9), (-0.42, -0.74)]],
    "4": [[(0.02, 0.9), (-0.43, -0.2)], [(-0.45, -0.38), (0.45, -0.38)], [(0.2, 0.52), (0.2, -0.18)], [(0.2, -0.58), (0.2, -0.9)]],
    "5": [[(0.42, 0.78), (-0.4, 0.78)], [(-0.36, 0.56), (-0.4, 0.12)],
          [(-0.22, 0.16), (0.18, 0.16), (0.43, -0.08), (0.43, -0.54), (0.2, -0.82), (-0.14, -0.9), (-0.42, -0.72)]],
    "6": [[(-u, -v) for u, v in line] for line in _NINE],
    "7": [[(-0.45, 0.78), (0.3, 0.78)], [(0.38, 0.6), (-0.1, -0.9)]],
    "8": [_EIGHT_TOP, _mirror(_EIGHT_TOP), _EIGHT_LOW, _mirror(_EIGHT_LOW)],
    "9": _NINE,
}


def stencil(m, digit, at, scale, surfaces, thick=0.25):
    """Paint a stencil digit. `at(u, v)` maps the digit's own plane (u right, v up) to the model. The paint is worn:
    each stretch takes one of `surfaces` by turns."""
    half = thick / 2
    count = int(digit)
    for line in GLYPHS[digit]:
        pts = [Vector(p) for p in line]
        ways = [(b - a).normalized() for a, b in zip(pts, pts[1:])]
        left, right = [], []
        for k, p in enumerate(pts):
            a, b = ways[max(k - 1, 0)], ways[min(k, len(ways) - 1)]
            na, nb = Vector((-a.y, a.x)), Vector((-b.y, b.x))
            mitre = (na + nb).normalized()
            off = mitre * min(half / max(mitre.dot(na), 0.35), thick)
            left.append(p + off)
            right.append(p - off)
        for k in range(len(pts) - 1):
            count += 1
            corners = (right[k], right[k + 1], left[k + 1], left[k])
            m.quad(*[at(q.x * scale, q.y * scale) for q in corners], surfaces[count % len(surfaces)])


def wall_door(m, number):
    """A service door set against the outer wall (the wall is 0.68 behind the middle), its number over it."""
    m.box((0, 0.56, 1.7), (2.7, 0.24, 3.4), "concrete", 0.05)
    m.box((0, 0.42, 1.45), (1.7, 0.08, 2.8), "paint_grey", 0.02)
    m.box((0, 0.37, 0.3), (1.6, 0.03, 0.5), "gunmetal", 0)
    for k in range(5):
        m.box((0, 0.37, 2.1 + k * 0.12), (0.9, 0.03, 0.06), "black", 0)
    m.box((0.55, 0.35, 1.3), (0.08, 0.06, 0.34), "galv", 0.01)
    m.box((0, 0.25, 3.45), (2.3, 0.6, 0.14), "gunmetal", 0.03)
    m.box((0, 0.12, 3.36), (0.8, 0.18, 0.04), "glow:white*3", 0)
    m.halo((0, -0.02, 3.3), 0.9, "white", 0.2)
    m.pool((0, -0.9, 0), 3.4, "white", 0.16)
    for i, digit in enumerate(number):
        stencil(m, digit, lambda u, v, x=-0.95 + i * 1.9: (x + u, 0.66, 5.3 + v), 1.55,
                ("glow:white*0.13", "glow:white*0.13", "glow:white*0.09", "glow:white*0.13", "glow:white*0.11"))
    m.box((0, 0.66, 3.75), (3.4, 0.02, 0.16), "paint_yellow", 0)


@prop(3, 1)
def city_wall_door_07(m):
    wall_door(m, "07")


@prop(3, 1)
def city_wall_door_08(m):
    wall_door(m, "08")


@prop(3, 1)
def city_wall_door_09(m):
    wall_door(m, "09")


# -- the impound yard -----------------------------------------------------------------------------------------------

WORN_PAINT = ("#A98628", "#A98628", "#8C7230", "#B8942C", "#6F5E33")


@prop(7, 4)
def city_yard_bay(m):
    """One numbered bay: a painted frame, most of it still there."""
    bits = []
    for y in (-1.88, 1.88):
        bits += [(-3.4 + k * 1.36 + 0.68, y, 1.36, 0.13) for k in range(5)]
    for x in (-3.4, 3.4):
        bits += [(x, -1.88 + k * 0.94 + 0.47, 0.13, 0.94) for k in range(4)]
    for k, (x, y, w, d) in enumerate(bits):
        if k % 7 == 3:
            continue
        shrink = 0.62 if k % 5 == 1 else 1.0
        m.box((x, y, PAINT_Z), (w * (shrink if w > d else 1), d * (shrink if d > w else 1), 0.012),
              WORN_PAINT[k % len(WORN_PAINT)], 0)


def _yard_digit(digit):
    def build(m):
        stencil(m, digit, lambda u, v: (u, v, PAINT_Z + 0.004), 0.82, WORN_PAINT)
    build.__name__ = f"city_yard_digit_{digit}"
    return prop(1, 1)(build)


for _digit in "0123456789":
    globals()[f"city_yard_digit_{_digit}"] = _yard_digit(_digit)


@prop(9, 2)
def city_yard_tram(m):
    """A tram car as the yard keeps it: on blocks, no wheels, no glass, both doorways open."""
    for x in (-3.2, -1.0, 1.2, 3.2):
        for y in (-0.6, 0.6):
            m.box((x, y, 0.22), (0.55, 0.45, 0.44), "concrete_dark", 0.03, turn=x * 4)
    m.box((0, 0, 0.56), (8.6, 1.9, 0.24), "gunmetal", 0.03)
    doors = ((-2.5, 1.1), (1.9, 1.1))
    for y in (-0.93, 0.93):
        for x0, x1, surface in ((-4.3, -3.05, "rust"), (-1.95, 1.35, "paint_grey"), (2.45, 4.3, "rust")):
            mid, w = (x0 + x1) / 2, x1 - x0
            m.box((mid, y, 1.15), (w, 0.08, 0.95), surface, 0.02)
            m.box((mid, y * 1.04, 1.45), (w, 0.02, 0.12), "paint_yellow", 0)
        for x in (-4.26, -3.6, -3.05, -1.95, -1.1, -0.25, 0.6, 1.35, 2.45, 3.3, 4.26):
            m.box((x, y, 2.15), (0.1, 0.08, 1.05), "paint_grey", 0.01)
        m.box((0, y, 2.75), (8.6, 0.1, 0.2), "paint_grey", 0.02)
    for x in (-4.28, 4.28):
        m.box((x, 0, 1.15), (0.1, 1.9, 0.95), "rust", 0.02)
        m.box((x, 0, 2.75), (0.1, 1.9, 0.2), "paint_grey", 0.02)
        m.box((x, 0, 2.15), (0.06, 0.1, 1.05), "paint_grey", 0)
    m.box((0, 0, 0.72), (8.4, 1.75, 0.06), "black", 0)
    m.box((-0.5, 0, 2.95), (7.4, 1.8, 0.2), "paint_grey", 0.08)
    m.box((3.85, 0, 2.9), (0.9, 1.8, 0.1), "rust", 0.04, turn=(0, 9, 0))
    for x, turn in ((-3.3, 0), (-0.4, 7), (2.9, -5)):
        m.box((x, 0.3, 1.0), (0.5, 0.9, 0.12), "cloth_red", 0.02, turn=turn)
    m.box((-0.3, -0.98, 1.1), (0.55, 0.02, 0.4), "cloth_cream", 0)
    m.box((-0.3, -0.995, 1.1), (0.34, 0.01, 0.07), "cloth_red", 0)


@prop(5, 3)
def city_tarp_load(m):
    """Somebody's stock under a lashed tarpaulin, with the crates showing at one end."""
    xs = [-2.35, -2.15, -1.3, -0.35, -0.2, 0.6, 1.05, 1.2]
    tall = [0.45, 1.75, 1.95, 1.7, 1.25, 1.4, 1.2, 0.7]
    ys = [-1.3, -1.02, -0.35, 0.4, 1.02, 1.3]
    side = [0.18, 0.92, 1.0, 0.95, 0.9, 0.2]

    def at(i, j):
        sag = 0.07 * ((i * 7 + j * 3) % 4)
        return (xs[i], ys[j] * (1 + 0.04 * (i % 2)), max(0.12, tall[i] * side[j] - sag))

    for i in range(len(xs) - 1):
        for j in range(len(ys) - 1):
            cloth = "tarp_green" if (i, j) not in ((2, 1), (4, 3)) else "tarp_blue"
            m.quad(at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1), cloth, True)
    for i in (1, 3, 5):
        for j in range(len(ys) - 1):
            a, b = at(i, j), at(i, j + 1)
            m.rod((a[0], a[1], a[2] + 0.04), (b[0], b[1], b[2] + 0.04), 0.025, "black", 4)
    for k, (x, y, z, size) in enumerate(((1.75, -0.6, 0.45, 0.9), (1.8, 0.55, 0.4, 0.8), (1.7, -0.5, 1.2, 0.6),
                                         (2.15, 0.0, 0.25, 0.5))):
        m.box((x, y, z), (size, size, size), "rust" if k % 2 else "paint_grey", 0.04, turn=k * 13 - 12)
    m.box((-1.3, -1.33, 1.0), (0.5, 0.03, 0.34), "cloth_cream", 0)
    m.box((-1.3, -1.35, 1.0), (0.3, 0.02, 0.07), "cloth_red", 0)


def _dead_cart(m, x, y, z, turn, tip, surface):
    """A market cart as it was thrown down: tray, two wheels, handles."""
    rot = nk._turn((tip, 0, turn))

    def p(a, b, c):
        v = rot @ Vector((a, b, c))
        return (x + v.x, y + v.y, z + v.z)

    m.box(p(0, 0, 0), (1.5, 0.95, 0.12), surface, 0.02, turn=(tip, 0, turn))
    for b in (-0.46, 0.46):
        m.box(p(0, b, 0.22), (1.5, 0.06, 0.34), surface, 0.01, turn=(tip, 0, turn))
        m.rod(p(-0.35, b * 1.15, -0.2), p(-0.35, b * 1.32, -0.2), 0.3, "black", 9)
        m.rod(p(0.7, b * 0.8, 0.05), p(1.45, b * 0.8, 0.3), 0.035, "galv", 5)


@prop(5, 3)
def city_cart_heap(m):
    """Every market cart and shop sign the Ministry has taken, thrown in one bay."""
    for k, (x, y, z, turn, tip) in enumerate(((-1.5, -0.45, 0.45, 12, 0), (0.2, 0.4, 0.45, -28, 0), (1.55, -0.3, 0.5, 80, 8),
                                              (-0.7, 0.35, 0.95, 55, -18), (0.75, -0.35, 1.05, -60, 24),
                                              (-0.1, 0.05, 1.6, 20, -40), (-1.65, 0.6, 0.35, -75, 0))):
        _dead_cart(m, x, y, z, turn, tip, ("rust", "paint_blue", "paint_grey", "paint_teal", "rust", "paint_yellow", "paint_grey")[k])
    for k, (x, y, lean, height) in enumerate(((-2.0, -0.6, -28, 2.0), (-0.4, -1.05, 16, 1.7), (1.2, 0.8, -10, 2.4),
                                              (2.1, 0.3, 34, 1.8), (0.4, 0.9, 22, 2.1))):
        top = (x + height * math.sin(math.radians(lean)), y, height * math.cos(math.radians(lean)))
        m.rod((x, y, 0.1), top, 0.04, "galv", 5)
        m.box(top, (0.95, 0.05, 0.55), ("cloth_cream", "paint_blue", "paint_yellow", "cloth_red", "paint_teal")[k], 0.01,
              turn=(0, lean, k * 9 - 14))
        m.box((top[0], top[1] - 0.035, top[2]), (0.62, 0.01, 0.09), "black", 0, turn=(0, lean, k * 9 - 14))


# -- arrivals holding -----------------------------------------------------------------------------------------------

@prop(4, 1)
def city_pen_fence(m):
    """Four metres of holding pen: a tall mesh panel on concrete feet."""
    for x in (-1.6, 0.0, 1.6):
        m.box((x, 0, 0.17), (0.75, 0.6, 0.34), "concrete", 0.06)
    for x in (-1.94, 0.0, 1.94):
        m.box((x, 0, 1.75), (0.12, 0.12, 2.9), "galv", 0.02)
    for z in (0.45, 1.8, 3.15):
        m.box((0, 0, z), (4.0, 0.09, 0.12), "galv", 0)
    for k in range(15):
        m.box((-1.75 + k * 0.25, 0, 1.8), (0.035, 0.035, 2.75), "galv", 0)
    for k in range(6):
        m.box((0, 0, 0.7 + k * 0.42), (3.9, 0.025, 0.025), "galv", 0)
    m.box((0, 0, 3.24), (4.0, 0.12, 0.09), "paint_yellow", 0)


@prop(12, 8)
def city_pen_shell_01(m):
    pen_shell(m, "01")


@prop(12, 8)
def city_pen_shell_02(m):
    pen_shell(m, "02")


@prop(12, 8)
def city_pen_shell_03(m):
    pen_shell(m, "03")


def pen_shell(m, number):
    """What a pen is apart from its fences: a pale slab, a caged lamp frame over the back, cold light, and its number
    painted inside the gate. Nothing solid stands or hangs where it could hide somebody from either side."""
    m.box((0, 0, 0.045), (11.9, 7.7, 0.05), "concrete", 0)
    for x in (-3.0, 3.0):
        for y in (-2.0, 1.8):
            m.pool((x, y, 0.08), 7.0, "white", 0.55)
    for x in (-5.6, 0.0, 5.6):
        for y in (0.6, 3.7):
            m.box((x, y, 1.9), (0.16, 0.16, 3.8), "gunmetal", 0.02)
    for y in (0.34, 3.84):
        m.box((0, y, 3.86), (12.0, 0.14, 0.14), "gunmetal", 0.02)
    for k in range(9):
        m.box((-5.93 + k * 1.4825, 2.09, 3.9), (0.09, 3.6, 0.06), "galv", 0)
    m.box((0, 0.34, 3.76), (11.0, 0.12, 0.08), "glow:white*3", 0)
    for x in (-3.0, 3.0):
        m.box((x, 2.2, 3.84), (3.4, 0.14, 0.05), "glow:white*3", 0)
        m.halo((x, 0.2, 3.75), 1.5, "white", 0.25)
    for x in (-2.15, 2.15):
        m.box((x, -3.55, 1.6), (0.18, 0.18, 3.2), "galv", 0.02)
        m.box((x, -3.55, 3.24), (0.3, 0.3, 0.1), "paint_yellow", 0.02)
    # a black field over the lamps' pools, with the number large on it
    m.box((0, -2.45, 0.088), (4.7, 2.35, 0.012), "black", 0)
    for y in (-3.62, -1.28):
        m.box((0, y, 0.092), (4.7, 0.09, 0.012), "paint_yellow", 0)
    for i, digit in enumerate(number):
        stencil(m, digit, lambda u, v, x=-1.05 + i * 2.1: (x + u, -2.45 + v, 0.1), 1.25,
                ("glow:white*0.55", "glow:white*0.55", "glow:white*0.4"), 0.32)
    m.light((0, -0.6, 3.4), "white", 5.0, 9.0)


@prop(8, 2)
def city_decon_arch(m):
    """A wash frame over the way out: two legs, a beam with nozzles, a drain under it. People walk through."""
    for x in (-3.45, 3.45):
        m.box((x, 0, 1.75), (0.8, 1.3, 3.5), "paint_grey", 0.08)
        m.box((x, 0, 0.3), (0.9, 1.4, 0.6), "concrete_dark", 0.05)
        for k in range(3):
            m.box((x, -0.67, 0.85 + k * 0.3), (0.82, 0.02, 0.14), "paint_yellow", 0)
        inner = x - 0.42 if x > 0 else x + 0.42
        for z in (0.9, 1.6, 2.3):
            m.rod((inner, 0, z), (inner + (-0.16 if x > 0 else 0.16), 0, z), 0.07, "galv", 6)
        m.box((inner, -0.5, 1.9), (0.04, 0.08, 2.4), "glow:white*1.6", 0)
    m.box((0, 0, 3.75), (7.8, 1.1, 0.55), "paint_grey", 0.1)
    m.box((0, -0.57, 3.75), (3.2, 0.03, 0.3), "paint_yellow", 0)
    for k in range(5):
        m.box((-1.3 + k * 0.65, -0.59, 3.75), (0.18, 0.02, 0.3), "black", 0, turn=(0, 30, 0))
    for k in range(9):
        x = -2.6 + k * 0.65
        m.rod((x, 0, 3.5), (x, 0, 3.25), 0.06, "galv", 6)
    m.rod((-3.45, 0.45, 4.15), (3.45, 0.45, 4.15), 0.11, "rust", 7)
    for k in range(12):
        m.box((-2.75 + k * 0.5, 0, PAINT_Z), (0.12, 1.3, 0.014), "black", 0)
    m.light((0, -0.3, 3.1), "white", 1.6, 5.0)
    m.pool((0, 0, 0), 4.5, "white", 0.14)


@prop(6, 5)
def city_luggage_mountain(m):
    """Every bag nobody has been let come back for, in one heap taller than the people who left them."""
    cols = ("rust", "paint_blue", "paint_grey", "cloth_cream", "cloth_red", "paint_teal", "cloth_black", "paint_yellow")
    k = 0
    for layer, (rx, ry, n, z) in enumerate(((2.45, 1.9, 17, 0.0), (1.9, 1.45, 12, 0.5), (1.45, 1.1, 9, 1.0),
                                             (1.0, 0.75, 6, 1.5), (0.55, 0.4, 4, 2.0), (0.15, 0.1, 2, 2.5))):
        m.box((0, 0, z + 0.25), (rx * 1.5, ry * 1.5, 0.5), "cloth_black", 0.2, turn=layer * 17)
        for i in range(n):
            a = i * 2 * math.pi / n + layer * 0.7
            _case(m, rx * math.cos(a), ry * math.sin(a), z, 0.95 - (k % 4) * 0.08, 0.6, 0.42 + (k % 3) * 0.09,
                  math.degrees(a) + 90 + (k * 37 % 50) - 25, cols[(k * 3 + layer) % len(cols)])
            k += 1
    m.rod((-0.2, 0.1, 3.0), (0.55, 0.35, 3.3), 0.2, "cloth_cream", 8)
    m.pool((0, -0.8, 0.05), 8.0, "white", 0.3)
    for x, y in ((-0.25, -0.25), (0.15, -0.25), (-0.25, 0.15), (0.15, 0.15)):
        m.rod((x, y, 3.1), (x, y, 3.5), 0.03, "paint_yellow", 4)
    m.box((-0.05, -0.05, 3.52), (0.55, 0.55, 0.07), "paint_yellow", 0)
    m.box((-0.05, 0.22, 3.85), (0.55, 0.06, 0.55), "paint_yellow", 0)


def _case(m, x, y, z, w, d, h, turn, surface, strap="black"):
    m.box((x, y, z + h / 2), (w, d, h), surface, 0.05, turn=turn)
    m.box((x, y, z + h / 2), (w * 0.12, d + 0.02, h + 0.02), strap, 0, turn=turn)
    m.box((x, y, z + h + 0.04), (w * 0.3, 0.05, 0.07), "black", 0, turn=turn)


# -- the dead files ---------------------------------------------------------------------------------------------------

_BOXES = ("cloth_cream", "rust", "paint_grey", "cloth_cream", "rust")


def _file_box(m, x, y, z, k, turn=0):
    m.box((x, y, z + 0.27), (0.66, 0.72, 0.5), _BOXES[k % len(_BOXES)], 0.02, turn=turn)
    m.box((x, y, z + 0.55), (0.7, 0.76, 0.07), "paint_grey" if k % 3 else "rust", 0, turn=turn)
    if k % 4 != 1:
        m.box((x, y - 0.37, z + 0.3), (0.3, 0.02, 0.16), "cloth_cream" if k % 5 else "paint_yellow", 0, turn=turn)


def _rack(m, left, right, levels, seed, gap=11):
    """Steel shelving from `left` to `right`, its boxes facing -y."""
    count = int((right - left) / 2.0) + 1
    step = (right - left) / (count - 1)
    for i in range(count):
        for y in (-0.55, 0.55):
            m.box((left + i * step, y, levels * 0.5 * 0.82), (0.1, 0.1, levels * 0.82), "gunmetal", 0.01)
    for level in range(levels):
        z = 0.12 + level * 0.82
        m.box(((left + right) / 2, 0, z), (right - left, 1.15, 0.07), "galv", 0)
        x, k = left + 0.45, seed + level * 7
        while x < right - 0.35:
            if (k * 13 + level) % gap > (0 if gap > 3 else 1):
                _file_box(m, x, -0.1 + (k % 3) * 0.05, z + 0.04, k, (k % 5 - 2) * 3)
            x += 0.78
            k += 1


@prop(8, 2)
def city_file_rack(m):
    """Eight metres of the Ministry's memory, boxed, labelled once and left in the rain."""
    _rack(m, -3.9, 3.9, 4, 1)
    for x, w in ((-2.2, 2.6), (2.5, 1.8)):
        m.box((x, 0.05, 3.42), (w, 1.35, 0.06), "tarp_blue", 0, turn=(3, 2, 0))


@prop(8, 2)
def city_file_rack_bare(m):
    """The same shelves after the wind took the tarpaulin."""
    _rack(m, -3.9, 3.9, 4, 5)
    m.box((-1.7, -0.62, 3.0), (0.7, 0.03, 0.9), "tarp_blue", 0, turn=(0, 14, 0))


@prop(8, 2)
def city_file_rack_half(m):
    """Half of it has been taken out and not brought back."""
    _rack(m, -3.9, 3.9, 4, 3, gap=3)
    m.box((2.5, 0.05, 3.42), (1.8, 1.35, 0.06), "tarp_blue", 0, turn=(-3, -2, 0))


@prop(8, 2)
def city_file_rack_fallen(m):
    """A rack that has given up: one end stands, the rest has slid into the aisle."""
    _rack(m, -3.9, -0.6, 4, 9)
    _rack(m, 0.2, 3.9, 2, 4)
    for k, (x, y, z, turn) in enumerate(((-0.2, -0.3, 0, 20), (0.5, -0.75, 0, -35), (1.1, -0.2, 1.7, 14), (1.8, -0.7, 0, 62),
                                         (2.6, 0.1, 1.7, -18), (-0.4, 0.4, 0, -8), (0.3, -0.35, 0.55, 41), (3.3, -0.85, 0, 9))):
        _file_box(m, x, y, z, k + 2, turn)
    m.box((0.1, -0.1, 1.2), (0.1, 0.1, 2.7), "gunmetal", 0.01, turn=(0, 57, 0))


@prop(3, 3)
def city_file_spill(m):
    """Boxes split open and the paper that was in them."""
    for k, (x, y, z, turn) in enumerate(((-0.7, 0.4, 0, 25), (0.2, 0.7, 0, -15), (-0.2, 0.1, 0.55, 48), (0.8, -0.1, 0, 70),
                                         (-0.9, -0.5, 0, -40))):
        _file_box(m, x, y, z, k + 1, turn)
    for k in range(26):
        a, r = k * 2.4, 0.3 + (k % 9) * 0.14
        m.box((r * math.cos(a), r * math.sin(a) - 0.3, 0.085 + (k % 4) * 0.004), (0.28, 0.2, 0.006),
              "cloth_cream", 0, turn=k * 47)


@prop(1, 1)
def city_burn_drum(m):
    """Where the files that cannot be kept are kept warm."""
    m.rod((0, 0, 0.02), (0, 0, 0.95), 0.36, "rust", 10)
    for z in (0.3, 0.68, 0.94):
        m.rod((0, 0, z), (0, 0, z + 0.06), 0.39, "gunmetal", 10)
    for k in range(5):
        a = k * 1.26
        m.box((0.17 * math.cos(a), 0.17 * math.sin(a), 1.02), (0.2, 0.14, 0.1), "flicker:sodium*3", 0, turn=k * 40)
    m.halo((0, 0, 1.2), 0.9, "sodium", 0.35)
    m.pool((0, 0, 0.09), 3.4, "sodium", 0.3)


@prop(3, 2)
def city_file_hatch(m):
    """The one window still lit: collections. Nobody is inside and nobody comes."""
    m.box((0, 0.35, 1.6), (2.9, 1.2, 3.2), "panels_olive", 0.06)
    m.box((0, -0.27, 1.65), (1.7, 0.06, 1.15), "gunmetal", 0.02)
    m.box((0, -0.31, 1.65), (1.5, 0.03, 0.95), "glow:warm*2.4", 0)
    for x in (-0.5, 0.0, 0.5):
        m.box((x, -0.35, 1.65), (0.05, 0.03, 0.95), "black", 0)
    m.box((0, -0.55, 1.02), (1.9, 0.5, 0.1), "galv", 0.02)
    m.box((0, -0.3, 2.55), (2.2, 0.05, 0.34), "paint_yellow", 0)
    for k in range(6):
        m.box((-0.75 + k * 0.3, -0.34, 2.55), (0.16, 0.02, 0.2), "black", 0)
    m.box((0, 0.3, 3.3), (3.2, 1.7, 0.14), "gunmetal", 0.03)
    for k, x in enumerate((-1.15, 1.2)):
        _file_box(m, x, -0.7, 0, k + 3, 12 - k * 30)
    m.light((0, -1.0, 2.2), "warm", 2.2, 7.0)
    m.pool((0, -1.6, 0.09), 4.5, "warm", 0.3)


# -- where the water comes in -----------------------------------------------------------------------------------------

@prop(6, 5)
def city_cistern(m):
    """A banded tank on a concrete ring, with its ladder and the stain where it weeps."""
    m.rod((0, 0, 0.0), (0, 0, 0.55), 2.45, "concrete_dark", 16)
    m.rod((0, 0, 0.55), (0, 0, 4.2), 2.2, "rust", 16)
    for z in (0.9, 2.0, 3.1, 4.1):
        m.rod((0, 0, z), (0, 0, z + 0.14), 2.28, "gunmetal", 16)
    m.rod((0, 0, 4.2), (0, 0, 4.55), 1.7, "galv", 16)
    m.rod((0, 0, 4.55), (0, 0, 4.8), 0.5, "gunmetal", 10)
    for x in (-0.28, 0.28):
        m.rod((x, -2.36, 0.4), (x, -2.36, 4.5), 0.035, "galv", 5)
    for k in range(13):
        m.rod((-0.28, -2.36, 0.6 + k * 0.3), (0.28, -2.36, 0.6 + k * 0.3), 0.025, "galv", 4)
    m.rod((1.2, -2.0, 0.9), (1.2, -2.6, 0.9), 0.16, "gunmetal", 8)
    m.rod((1.2, -2.6, 0.9), (1.2, -2.6, 0.1), 0.16, "gunmetal", 8)
    m.box((-1.1, -1.97, 1.6), (0.9, 0.04, 0.6), "paint_teal", 0)


@prop(8, 2)
def city_water_main(m):
    """The old main on its trestles, high enough to live under."""
    m.rod((-4.0, 0, 3.35), (4.0, 0, 3.35), 0.55, "rust", 12)
    for x in (-3.9, -1.3, 1.3, 3.9):
        m.rod((x - 0.09, 0, 3.35), (x + 0.09, 0, 3.35), 0.63, "gunmetal", 12)
    m.rod((-4.0, 0.6, 3.9), (4.0, 0.6, 3.9), 0.14, "paint_teal", 7)
    for x in (-3.85, 3.85):
        for y in (-0.75, 0.75):
            m.rod((x, y, 0), (x, y * 0.7, 2.85), 0.09, "gunmetal", 6)
        m.box((x, 0, 2.82), (0.22, 1.5, 0.16), "gunmetal", 0.02)
    m.rod((1.3, -0.3, 2.9), (1.3, -0.3, 2.45), 0.05, "galv", 5)


@prop(6, 4)
def city_pipe_home(m):
    """A home put together under the main: tin, one lit window, a curtain for a door and somewhere to sit."""
    m.box((-0.5, 0.55, 1.2), (4.2, 2.3, 2.4), "corrugated", 0.04)
    m.box((-0.5, 0.45, 2.52), (4.9, 3.0, 0.1), "rust", 0.02, turn=(-7, 0, 0))
    m.box((-1.6, -0.63, 1.45), (1.1, 0.06, 0.8), "gunmetal", 0.01)
    m.box((-1.6, -0.66, 1.45), (0.95, 0.03, 0.66), "glow:warm*1.8", 0)
    m.box((-1.6, -0.69, 1.45), (0.05, 0.03, 0.66), "black", 0)
    m.box((0.5, -0.64, 0.95), (1.0, 0.05, 1.9), "cloth_red", 0.02)
    m.box((0.5, -0.69, 1.93), (1.2, 0.06, 0.07), "wood", 0)
    m.box((1.9, -0.9, 0.25), (1.3, 0.5, 0.12), "wood", 0.02)
    for x in (1.35, 2.45):
        m.box((x, -0.9, 0.1), (0.1, 0.4, 0.2), "wood", 0)
    for k, x in enumerate((-2.55, -2.2, 2.75)):
        m.rod((x, -0.9, 0), (x, -0.9, 0.55), 0.17, ("paint_blue", "paint_teal", "paint_blue")[k], 8)
    m.rod((1.0, -0.75, 2.2), (2.8, -0.75, 2.05), 0.012, "black", 3)
    for k, c in enumerate(("cloth_cream", "paint_blue", "cloth_red")):
        m.box((1.35 + k * 0.5, -0.75, 1.85 - k * 0.03), (0.34, 0.03, 0.55), c, 0)
    m.box((-1.4, 1.73, 1.45), (0.8, 0.04, 0.55), "glow:warm*1.4", 0)
    m.box((-1.4, 1.76, 1.45), (0.05, 0.03, 0.55), "black", 0)
    m.halo((0.5, -0.8, 2.25), 0.5, "warm", 0.5)
    m.pool((-0.6, -1.8, 0.09), 4.6, "warm", 0.35)


@prop(8, 6)
def city_pump_house(m):
    """Where the City's water comes in: brick, a flywheel, gauges, and somebody keeping it going."""
    m.box((0, 0.6, 2.0), (7.4, 4.4, 4.0), "brick", 0.06)
    m.box((0, 0.6, 4.1), (7.9, 4.9, 0.22), "concrete_dark", 0.04)
    for x in (-2.6, 2.6):
        m.box((x, -1.62, 2.3), (1.3, 0.06, 1.2), "gunmetal", 0.02)
        m.box((x, -1.66, 2.3), (1.1, 0.03, 1.0), "glow:warm*2", 0)
        for dx in (-0.2, 0.2):
            m.box((x + dx, -1.69, 2.3), (0.05, 0.03, 1.0), "black", 0)
    m.box((0, -1.62, 1.15), (1.5, 0.1, 2.3), "paint_teal", 0.03)
    m.box((0, -1.75, 2.5), (2.0, 0.4, 0.12), "gunmetal", 0.02)
    cx, cz = 1.5, 0.95
    for k in range(16):
        a, b = k * math.pi / 8, (k + 1) * math.pi / 8
        m.rod((cx + 0.85 * math.cos(a), -2.05, cz + 0.85 * math.sin(a)), (cx + 0.85 * math.cos(b), -2.05, cz + 0.85 * math.sin(b)), 0.1, "rust", 6)
    for k in range(3):
        a = k * math.pi / 3
        m.rod((cx - 0.85 * math.cos(a), -2.05, cz - 0.85 * math.sin(a)), (cx + 0.85 * math.cos(a), -2.05, cz + 0.85 * math.sin(a)), 0.05, "galv", 5)
    for x in (-1.6, -1.15):
        m.rod((x, -1.6, 1.7), (x, -1.72, 1.7), 0.19, "galv", 10)
    m.rod((-3.7, -1.9, 0.45), (-0.9, -1.9, 0.45), 0.24, "rust", 8)
    m.rod((-2.2, -1.9, 0.45), (-2.2, -1.9, 1.15), 0.09, "gunmetal", 6)
    m.light((0, -2.6, 2.8), "warm", 2.6, 9.0)
    m.pool((0, -3.0, 0.09), 7.0, "warm", 0.3)


@prop(2, 1)
def city_valve(m):
    """A standpipe with its wheel painted red, because people got it wrong."""
    m.rod((-0.9, 0, 0.3), (0.9, 0, 0.3), 0.2, "rust", 8)
    m.rod((0, 0, 0.3), (0, 0, 1.15), 0.1, "gunmetal", 8)
    for k in range(12):
        a, b = k * math.pi / 6, (k + 1) * math.pi / 6
        m.rod((0.4 * math.cos(a), 0.4 * math.sin(a), 1.2), (0.4 * math.cos(b), 0.4 * math.sin(b), 1.2), 0.045, "paint_red", 5)
    for a in (0, math.pi / 2):
        m.rod((-0.4 * math.cos(a), -0.4 * math.sin(a), 1.2), (0.4 * math.cos(a), 0.4 * math.sin(a), 1.2), 0.03, "paint_red", 4)


@prop(5, 3)
def city_drip_garden(m):
    """Beds under a leaking line, crowded to the edges: beans on sticks, greens, squash and somebody's tomatoes."""
    for y in (-0.75, 0.75):
        m.box((0, y, 0.22), (4.6, 1.05, 0.44), "wood", 0.04)
        m.box((0, y, 0.46), (4.4, 0.88, 0.05), "black", 0)
        for k in range(22):
            x = -2.05 + (k // 2) * 0.4 + (k % 2) * 0.17
            r = 0.17 + ((k * 5 + int(y > 0) * 3) % 4) * 0.04
            leaf = "leaf_dry" if k % 9 == 4 else "leaf"
            m.ball((x, y + (-0.22 if k % 2 else 0.2), 0.48 + r * 0.8), r, leaf, 6, 4)
            if k % 7 == 3:
                m.ball((x + 0.1, y - 0.3, 0.55 + r * 1.3), 0.075, "paint_red" if y < 0 else "paint_yellow", 6, 4)
    for k, x in enumerate((-2.0, -1.2, -0.4, 0.4, 1.2, 2.0)):
        m.rod((x, 0.95, 0.4), (x, 0.95, 1.7), 0.025, "wood", 4)
        for n, z in enumerate((0.8, 1.05, 1.3, 1.55)):
            m.ball((x + (0.09 if (n + k) % 2 else -0.09), 0.95, z), 0.17, "leaf", 6, 4)
    m.rod((-2.3, 0, 1.55), (2.3, 0, 1.55), 0.05, "paint_teal", 6)
    for x in (-2.25, 2.25):
        m.rod((x, 0, 0), (x, 0, 1.6), 0.04, "galv", 5)
    m.rod((1.0, -0.02, 0), (1.0, -0.02, 0.28), 0.18, "galv", 8)


@prop(6, 3)
def city_lit_awning(m):
    """A striped cloth on four poles with a lamp under it, a kettle, and room for whoever is passing."""
    for x in (-2.7, 2.7):
        m.rod((x, -1.25, 0), (x, -1.25, 2.3), 0.05, "wood", 5)
        m.rod((x, 1.1, 0), (x, 1.1, 2.95), 0.05, "wood", 5)
    for k in range(10):
        m.box((-2.7 + k * 0.6, -0.08, 2.64), (0.6, 2.75, 0.05), "cloth_red" if k % 2 else "cloth_cream", 0, turn=(15, 0, 0))
        m.box((-2.7 + k * 0.6, -1.43, 2.16), (0.5, 0.04, 0.24), "cloth_cream" if k % 2 else "cloth_red", 0)
    for k in range(9):
        x = -2.4 + k * 0.6
        m.ball((x, -1.47, 1.98 - 0.06 * (k % 2)), 0.09, "glow:warm*2.6" if k % 3 else "glow:sodium*2.6", 6, 4)
    m.box((-1.2, 0.35, 0.8), (2.2, 0.8, 0.1), "wood", 0.02)
    for x in (-2.1, -0.3):
        m.box((x, 0.35, 0.37), (0.12, 0.7, 0.74), "wood", 0)
    m.rod((-1.6, 0.3, 0.86), (-1.6, 0.3, 1.12), 0.18, "galv", 8)
    m.rod((-1.45, 0.3, 1.0), (-1.25, 0.3, 1.12), 0.035, "galv", 5)
    for k, x in enumerate((-1.0, -0.7, -0.4)):
        m.rod((x, 0.2 + 0.15 * (k % 2), 0.86), (x, 0.2 + 0.15 * (k % 2), 0.99), 0.07, ("paint_blue", "paint_teal", "paint_red")[k], 6)
    for x in (0.9, 1.9):
        m.rod((x, 0.0, 0), (x, 0.0, 0.42), 0.24, "rust", 8)
    m.halo((0, -0.4, 2.0), 1.2, "warm", 0.3)
    m.pool((0, -0.6, 0.09), 5.5, "warm", 0.4)
    m.light((0, -0.7, 1.9), "warm", 2.8, 8.0)


# -- the fronts: a ground floor to stand against the old buildings -----------------------------------------------------
# The footprint is 2 deep: the street face is at y -1, the back against the building at y +1.
def carcass(m, w, wall="concrete_dark", trim="concrete", roof=5.0):
    """Plinth, piers every four metres, the slab over the pavement and the band above it, with what hangs there."""
    half = w / 2
    m.box((0, 0.1, 0.06), (w, 1.8, 0.12), "concrete_dark", 0.02)
    m.box((0, 0.85, roof / 2), (w, 0.3, roof), wall, 0)
    for k in range(w // 4 + 1):
        x = max(-half + 0.22, min(half - 0.22, -half + k * 4))
        m.box((x, -0.55, 1.75), (0.42, 0.7, 3.5), trim, 0.05)
        m.box((x, -0.55, 0.3), (0.5, 0.8, 0.6), "concrete_dark", 0.05)
        m.box((x, 0.25, 1.75), (0.3, 0.9, 3.5), wall, 0)
        m.rod((x + 0.14, -0.93, 0.1), (x + 0.14, -0.93, 5.1), 0.035, "rust", 5)
    m.box((0, 0.0, 3.65), (w, 1.95, 0.3), trim, 0.04)
    m.box((0, 0.2, 4.4), (w, 1.3, 1.2), wall, 0.03)
    m.box((0, 0.1, roof + 0.08), (w, 1.7, 0.16), trim, 0.04)
    for y, z, r, what in ((-0.5, 3.95, 0.07, "galv"), (-0.55, 4.14, 0.035, "copper"), (-0.48, 4.9, 0.05, "black")):
        m.rod((-half, y, z), (half, y, z), r, what, 6)
    for k in range(w // 4):
        x = -half + 2 + k * 4
        m.fan_unit((x + m.rng.uniform(-1.4, 1.4), -0.88, 4.45 + m.rng.uniform(-0.1, 0.15)), m.rng.uniform(0.6, 0.85), "-y")
        m.window((x + m.rng.uniform(-0.6, 0.6), -0.47, 4.45), 1.1, 0.8, cells=(2, 1), lit=0.35,
                 light=m.rng.choice(["warm", "amber", "cyan", "white"]))
        m.cable((x - 2, -0.9, 5.05), (x + 2, -0.9, 4.95), 0.3, 0.015, 3)


def awning(m, x, width, surface, z=3.05):
    m.quad((x - width / 2, -0.65, z + 0.4), (x + width / 2, -0.65, z + 0.4), (x + width / 2, -1.5, z),
           (x - width / 2, -1.5, z), surface, True)
    m.box((x, -1.5, z - 0.12), (width, 0.03, 0.22), surface, 0)
    for s in (-1, 1):
        m.rod((x + s * width / 2, -0.65, z - 0.25), (x + s * width / 2, -1.48, z), 0.02, "gunmetal", 4)


def shutter(m, x, width, height=3.1, y=-0.35, surface="corrugated"):
    m.box((x, y, height / 2), (width, 0.08, height), surface, 0)
    for k in range(int(height / 0.22)):
        m.box((x, y - 0.06, 0.16 + k * 0.22), (width, 0.04, 0.05), "gunmetal", 0)
    m.box((x, y - 0.05, height + 0.14), (width + 0.1, 0.25, 0.28), "gunmetal", 0.03)


def tag(m, name, x, z, width=1.4, y=-0.46):
    m.sign(name, (x, y, z), width=width, housing=None, power=0)


def blade(m, name, x, z=2.7, power=1.4):
    m.rod((x, -0.9, z + 0.85), (x, -1.55, z + 0.85), 0.025, "gunmetal", 4)
    m.sign(name, (x, -1.3, z), height=1.6, facing="+x", power=power, depth=0.1, back=True)


def spill(m, x, colour="warm", width=3.2, power=0.25):
    m.pool((x, -1.6, 0.02), width, colour, power)


@prop(8, 2)
def city_front_shutter(m):
    """Three shops that did not make it and a hatch that still might."""
    carcass(m, 8)
    for x, what in ((-2.05, "corrugated"), (0.75, "corrugated_rust")):
        shutter(m, x, 2.75 if x < 0 else 2.3, surface=what)
    tag(m, "graffiti_0", -2.4, 1.6, 1.9)
    tag(m, "graffiti_2", 0.6, 1.1, 1.5)
    tag(m, "poster_missing", -1.1, 1.8, 0.55)
    tag(m, "poster_union", 1.35, 1.9, 0.6)
    m.box((2.85, -0.3, 1.55), (1.6, 0.1, 3.1), "panels_dark", 0.02)
    m.window((2.85, -0.38, 1.7), 1.1, 0.8, cells=(1, 1), lit=1.0, light="amber")
    m.box((2.85, -0.55, 1.2), (1.4, 0.35, 0.07), "steel", 0.01)
    m.sign("shop_loans", (2.85, -0.47, 2.65), width=1.5, power=1.1)
    m.sign("shop_closed", (-2.05, -0.62, 4.0), width=2.2, power=0.8, depth=0.1)
    m.junction_box((1.95, -0.42, 2.2))
    for x, r in ((-3.3, 0.38), (-2.75, 0.3), (1.9, 0.33)):
        m.ball((x, -0.75, 0.3), r, "cloth_black" if x > 0 else "plastic_black", 7, 4)
    blade(m, "blade_loans", 3.75, power=0.9)
    spill(m, 2.85, "amber", 2.6)


@prop(8, 2)
def city_front_noodle(m):
    """A counter, steam, stools, and a queue that knows each other."""
    carcass(m, 8)
    m.box((0, 0.6, 1.9), (7.2, 0.1, 3.0), "tiles_white", 0)
    for x in (-2.0, 2.0):
        m.box((x, 0.5, 2.0), (2.9, 0.05, 1.5), "glow:amber*1.1", 0)
        m.sign("shop_noodles" if x < 0 else "shop_broth", (x, -0.95, 3.5), width=2.9, power=1.5)
        m.box((x, -0.35, 0.55), (3.3, 0.5, 1.1), "wood", 0.03)
        m.box((x, -0.55, 1.13), (3.4, 0.45, 0.07), "steel", 0.01)
        for dx in (-1.1, 0.0, 1.1):
            m.cyl((x + dx, -1.05, 0.55), 0.2, 0.09, "paint_red", sides=8)
            m.rod((x + dx, -1.05, 0.1), (x + dx, -1.05, 0.55), 0.035, "gunmetal", 4)
        for dx in (-0.8, 0.5):
            m.cyl((x + dx, 0.15, 1.55), 0.28, 0.45, "steel", sides=10)
            m.halo((x + dx, -0.1, 2.15), 1.0, "white", 0.09)
        for dx in (-1.4, -0.7, 0.0, 0.7, 1.4):
            m.box((x + dx, -0.72, 2.75), (0.5, 0.02, 0.62), "cloth_red" if dx else "cloth_cream", 0)
        spill(m, x, "amber", 3.6, 0.35)
    for x in (-3.4, 0.0, 3.4):
        m.ball((x, -1.05, 3.05), 0.2, "glow:red*2.5", 8, 5)
        m.halo((x, -1.2, 3.05), 0.9, "red", 0.3)
    blade(m, "blade_noodle", -3.75)
    m.light((0, -1.2, 2.6), "amber", 2.0, 7.0)


@prop(8, 2)
def city_front_chrome(m):
    """Pawn on the left, the clinic that fits what was pawned on the right."""
    carcass(m, 8, wall="panels_dark")
    m.window((-2.0, -0.3, 1.75), 3.2, 2.3, cells=(2, 2), lit=0.8, light="amber")
    for k in range(9):
        m.rod((-3.55 + k * 0.39, -0.5, 0.55), (-3.55 + k * 0.39, -0.5, 2.95), 0.016, "black", 3)
    for z in (0.6, 1.8, 2.95):
        m.rod((-3.6, -0.5, z), (-0.4, -0.5, z), 0.02, "black", 3)
    m.box((-2.0, -0.3, 0.3), (3.4, 0.2, 0.6), "gunmetal", 0.02)
    m.sign("shop_loans", (-2.0, -0.95, 3.5), width=2.8, power=1.3)
    m.window((1.45, -0.3, 1.8), 1.9, 2.2, cells=(1, 1), lit=1.0, light="cyan")
    m.box((1.45, -0.36, 0.35), (2.0, 0.14, 0.7), "paint_white", 0.02)
    m.sign("shop_clinic", (1.6, -0.45, 1.4), width=1.2, power=0.9)
    m.box((3.1, -0.3, 1.45), (1.0, 0.1, 2.75), "steel", 0.03)
    m.box((3.1, -0.36, 1.9), (0.5, 0.03, 0.25), "pulse:cyan*3", 0)
    m.sign("shop_chrome", (2.0, -0.95, 3.5), width=2.9, power=1.5)
    awning(m, -2.0, 3.5, "cloth_black")
    blade(m, "blade_parts", 0.05)
    blade(m, "blade_eye", 3.75, power=1.2)
    spill(m, -2.0, "amber")
    spill(m, 2.0, "cyan")
    m.light((2.0, -1.2, 2.6), "cyan", 1.5, 6.0)


@prop(8, 2)
def city_front_dream(m):
    """Lie down, be somewhere else, pay by the hour. Curtains and no windows."""
    carcass(m, 8, wall="brick_dark", trim="panels_dark")
    m.box((0, 0.3, 1.7), (7.2, 0.1, 3.3), "black", 0)
    for k in range(34):
        x = -3.5 + k * 0.212
        if abs(x) > 0.85:
            m.box((x, -0.18 - 0.07 * (k % 2), 1.62), (0.2, 0.06, 3.1), "paint_purple" if k % 2 else "cloth_red", 0)
    for x in (-0.85, 0.85):
        m.box((x, -0.42, 1.55), (0.12, 0.2, 3.1), "brass", 0.02)
        m.box((x, -0.54, 1.55), (0.05, 0.03, 3.0), "glow:violet*5", 0)
    m.box((0, -0.42, 3.15), (1.85, 0.2, 0.12), "brass", 0.02)
    m.box((0, 0.2, 1.4), (1.5, 0.04, 2.7), "glow:violet*0.7", 0)
    m.sign("sign_dream", (0, -1.0, 3.55), width=3.6, power=1.6)
    for x in (-2.5, 2.5):
        m.sign("holo_lotus" if x < 0 else "blade_moon", (x, -0.62, 1.9), height=1.5, power=1.0, depth=0.08)
        m.box((x, -0.62, 0.45), (1.3, 0.35, 0.9), "panels_dark", 0.05)
        m.halo((x, -0.8, 1.9), 2.4, "violet", 0.14)
    blade(m, "blade_hotel", -3.75)
    spill(m, 0, "violet", 4.0, 0.35)
    m.light((0, -1.3, 2.4), "violet", 2.2, 7.0)


def counter_window(m, x, number):
    m.box((x, -0.4, 1.6), (1.7, 0.14, 2.6), "concrete", 0.03)
    m.window((x, -0.5, 1.75), 1.15, 0.95, cells=(1, 1), lit=1.0 if number != 2 else 0.0, light="white", frame="steel")
    for k in range(5):
        m.rod((x - 0.46 + k * 0.23, -0.6, 1.27), (x - 0.46 + k * 0.23, -0.6, 2.23), 0.012, "steel", 3)
    m.box((x, -0.62, 1.15), (1.4, 0.3, 0.07), "steel", 0.01)
    m.box((x, -0.5, 2.55), (0.55, 0.05, 0.26), "screen:red*3" if number == 2 else "screen:green*3", 0)
    for s in (-1, 1):
        m.rod((x + s * 0.75, -1.4, 0.0), (x + s * 0.75, -1.4, 1.0), 0.03, "galv", 5)
    m.rod((x - 0.75, -1.4, 0.95), (x - 0.75, -0.7, 0.95), 0.02, "cloth_red", 4)


@prop(8, 2)
def city_front_ministry(m):
    """Three windows. One is open."""
    carcass(m, 8, wall="concrete_dark", trim="concrete")
    for i, x in enumerate((-2.55, 0.0, 2.55)):
        counter_window(m, x, i + 1)
    m.box((0, -0.92, 3.6), (7.6, 0.2, 0.75), "black", 0.02)
    m.sign("sign_ministry", (-0.9, -1.04, 3.6), width=3.0, housing=None, power=1.4)
    m.sign("ministry_seal", (1.5, -1.04, 3.6), height=0.7, housing=None, power=1.2)
    m.sign("screen_cctv", (3.0, -1.0, 3.55), width=0.9, power=0.9, depth=0.08)
    for x in (-3.78, 3.78):
        m.box((x, -0.94, 2.3), (0.08, 0.04, 2.0), "glow:white*3", 0)
        m.ball((x, -0.9, 3.25), 0.12, "gunmetal", 8, 4)
    spill(m, -1.3, "white", 3.5, 0.18)
    spill(m, 2.55, "white", 2.5, 0.18)
    m.light((0, -1.3, 2.9), "white", 1.4, 7.0)


@prop(16, 2)
def city_front_arcade(m):
    """A sixteen-metre run of small trade: bar, parts, a shut one, and a hole that sells power."""
    carcass(m, 16)
    bays = (-6.0, -2.0, 2.0, 6.0)
    for x, (kind, sign, light) in zip(bays, (("glass", "shop_bar", "red"), ("stall", "shop_parts", "white"),
                                             ("shut", "shop_rooms", "amber"), ("glass", "shop_charge", "green"))):
        if kind == "shut":
            shutter(m, x, 3.4)
            tag(m, "graffiti_1", x - 0.4, 1.5, 2.0)
        elif kind == "glass":
            m.window((x - 0.45, -0.3, 1.75), 2.2, 2.0, cells=(2, 1), lit=0.9, light=light)
            m.box((x - 0.45, -0.34, 0.37), (2.35, 0.2, 0.74), "panels_dark", 0.02)
            m.box((x + 1.2, -0.3, 1.4), (0.9, 0.1, 2.8), "wood", 0.02)
            awning(m, x, 3.5, "tarp_orange" if light == "red" else "tarp_green")
        else:
            m.box((x, 0.55, 1.7), (3.4, 0.06, 2.9), "glow:white*0.55", 0)
            for z in (1.2, 1.9, 2.6):
                m.box((x, 0.35, z), (3.4, 0.35, 0.05), "steel", 0)
                for _ in range(9):
                    s = m.rng.uniform(0.15, 0.34)
                    m.box((x + m.rng.uniform(-1.55, 1.55), 0.32, z + s / 2), (s, 0.22, s),
                          m.rng.choice(["gunmetal", "paint_blue", "paint_yellow", "plastic_black", "copper"]), 0)
            m.box((x, -0.5, 0.5), (3.2, 0.55, 1.0), "panels_dark", 0.03)
            awning(m, x, 3.5, "tarp_blue")
        m.sign(sign, (x, -0.95, 3.5), width=2.6, power=1.4)
        spill(m, x, light, 3.2, 0.22)
    for x, name in ((-4.0, "blade_glyph_b"), (4.0, "blade_glyph_d")):
        blade(m, name, x)
    m.sign("board_volt", (-4.5, -0.62, 4.45), width=2.4, power=1.0)
    m.light((-4.0, -1.2, 2.6), "amber", 1.6, 7.0)
    m.light((4.0, -1.2, 2.6), "white", 1.4, 7.0)


@prop(16, 2)
def city_front_hall(m):
    """The noodle hall: one long room, one long counter, everybody's lunch."""
    carcass(m, 16, wall="brick_dark")
    m.window((0, 0.5, 2.0), 14.8, 2.2, cells=(12, 2), lit=0.95, light="amber", frame=None)
    m.box((0, -0.3, 0.55), (15.0, 0.45, 1.1), "tiles_teal", 0.03)
    m.box((0, -0.5, 1.13), (15.2, 0.42, 0.07), "steel", 0.01)
    for k in range(13):
        x = -6.6 + k * 1.1
        m.cyl((x, -1.05, 0.55), 0.2, 0.09, "paint_red", sides=8)
        m.rod((x, -1.05, 0.1), (x, -1.05, 0.55), 0.035, "gunmetal", 4)
        if k % 2 == 0:
            m.box((x + 0.3, -0.66, 2.8), (0.95, 0.02, 0.55), "cloth_red", 0)
    for x in (-6, -2, 2, 6):
        m.ball((x + 0.9, -1.05, 3.1), 0.2, "glow:red*2.5", 8, 5)
        m.halo((x + 0.9, -1.2, 3.1), 0.9, "red", 0.3)
        spill(m, x, "amber", 4.0, 0.3)
    m.sign("shop_noodles", (-4.0, -0.95, 3.55), width=4.2, power=1.6)
    m.sign("shop_broth", (4.0, -0.95, 3.55), width=4.2, power=1.6)
    m.sign("board_halcyon", (0, -0.62, 4.45), width=2.4, power=1.1)
    blade(m, "blade_noodle", -7.75)
    blade(m, "blade_glyph_a", 7.75)
    for x in (-4.0, 4.0):
        m.light((x, -1.2, 2.6), "amber", 2.0, 8.0)


if __name__ == "__main__":
    nk.run("city", BUILDERS)
