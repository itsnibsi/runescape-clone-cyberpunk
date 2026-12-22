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


if __name__ == "__main__":
    nk.run("city", BUILDERS)
