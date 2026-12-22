"""Town kit: the buildings of the salvagers' settlement under the Dead Tower. See nk.py.

Each builder works in a frame whose origin is the SOUTH-WEST CORNER of the footprint (x 0..W, y 0..D, front at y = 0);
`new`/`done` shift it to the kit's origin (the middle of the south-west tile). Walls are dressed through `side`, which
turns any of a block's four faces into a "front wall": u along it, -y out of it, z up."""

import math
import os
import sys
from contextlib import contextmanager

sys.path.insert(0, os.path.dirname(__file__))
import nk  # noqa: E402
from mathutils import Vector  # noqa: E402


# Ribbed paint in the colours the shared list lacks: stacked boxes have to differ at a glance.
nk.SURFACES.update({"box_orange": (nk.CORRUGATED, ["#D87A34"]), "box_teal": (nk.CORRUGATED, ["#3FA09C"]),
                    "box_red": (nk.CORRUGATED, ["#C24A3A"]), "box_white": (nk.CORRUGATED, ["#CDD2CB"]),
                    "box_yellow": (nk.CORRUGATED, ["#E0B23C"]), "box_blue": (nk.CORRUGATED, ["#4C82BC"]),
                    "box_green": (nk.CORRUGATED, ["#74A066"])})


def new(name, seed):
    m = nk.Model(name, seed)
    m.push((-0.5, -0.5, 0))
    return m


def done(m):
    return m.pop()


# -- masses --------------------------------------------------------------------------------------------------------
@contextmanager
def side(m, b, face):
    """Frame on the `face` ("s", "e", "n", "w") of block b = (x0, y0, x1, y1); yields the wall's length."""
    x0, y0, x1, y1 = b
    at, turn, length = {"s": ((x0, y0, 0), 0, x1 - x0), "e": ((x1, y0, 0), 90, y1 - y0),
                        "n": ((x1, y1, 0), 180, x1 - x0), "w": ((x0, y1, 0), 270, y1 - y0)}[face]
    m.push(at, turn)
    yield length
    m.pop()


def block(m, b, z0, z1, surface, bevel=0.05, parapet=None, lip=0.3):
    """A storey or a stack of them, with a parapet round the roof."""
    x0, y0, x1, y1 = b
    m.box(((x0 + x1) / 2, (y0 + y1) / 2, (z0 + z1) / 2), (x1 - x0, y1 - y0, z1 - z0), surface, bevel)
    if parapet:
        t = 0.14
        for y in (y0 + t / 2, y1 - t / 2):
            m.box(((x0 + x1) / 2, y, z1 + lip / 2), (x1 - x0, t, lip), parapet, 0.02)
        for x in (x0 + t / 2, x1 - t / 2):
            m.box((x, (y0 + y1) / 2, z1 + lip / 2), (t, y1 - y0 - 2 * t, lip), parapet, 0.02)


def ledge(m, b, z, surface="concrete_dark", out=0.1, h=0.16):
    """A floor band round a block."""
    x0, y0, x1, y1 = b
    for y in (y0 - out / 2, y1 + out / 2):
        m.box(((x0 + x1) / 2, y, z), (x1 - x0 + 2 * out, out, h), surface, 0)
    for x in (x0 - out / 2, x1 + out / 2):
        m.box((x, (y0 + y1) / 2, z), (out, y1 - y0, h), surface, 0)


# -- things on walls (all in a wall's frame) -------------------------------------------------------------------------
def patch(m, u, z, w, h, surface, tilt=None):
    """A sheet nailed over a hole."""
    roll = m.rng.uniform(-5, 5) if tilt is None else tilt
    m.box((u, -0.035, z), (w, 0.05, h), surface, 0, turn=(0, roll, 0))
    m.push((u, -0.065, z), 0)
    m.bolts((0, 0, 0), w * 0.8, h * 0.8)
    m.pop()


def win(m, u, z, w=1.0, h=1.2, lit=0.55, cells=(1, 1), dress=None, light="warm", frame="gunmetal"):
    """A window somebody has done something to: hood, sill, shutter, bars, AC, boards, curtain or flower box."""
    r = m.rng
    dress = dress or r.choice(["sill", "hood", "sill", "ac", "shutter", "bars", "box", "hood", "board"])
    if dress == "board":
        m.box((u, -0.02, z), (w, 0.04, h), "black", 0)
        for k in (-0.28, 0.0, 0.3):
            m.box((u, -0.06, z + k * h), (w * 1.14, 0.05, h * 0.2), "wood", 0, turn=(0, r.uniform(-9, 9), 0))
        return
    m.window((u, -0.02, z), w, h, cells=cells, lit=lit, light=light, frame=frame)
    m.box((u, -0.08, z - h / 2 - 0.05), (w + 0.16, 0.16, 0.07), "concrete", 0)
    if dress == "hood":
        m.box((u, -0.22, z + h / 2 + 0.14), (w + 0.3, 0.46, 0.05),
              r.choice(["corrugated_rust", "corrugated", "corrugated_blue", "tarp_green", "tarp_orange"]), 0, turn=(22, 0, 0))
    elif dress == "ac":
        m.fan_unit((u + w * 0.15, -0.3, z - h / 2 - 0.34), 0.7, surface=r.choice(["paint_white", "paint_grey"]))
    elif dress == "shutter":
        for s in (-1, 1):
            m.box((u + s * (w / 2 + w * 0.2), -0.07, z), (w * 0.36, 0.05, h),
                  r.choice(["paint_teal", "paint_green", "paint_red", "wood"]), 0, turn=(0, 0, -s * 12))
    elif dress == "bars":
        for k in range(1, 5):
            m.box((u - w / 2 + w * k / 5, -0.1, z), (0.03, 0.03, h * 1.04), "rust", 0)
        m.box((u, -0.1, z), (w * 1.04, 0.03, 0.04), "rust", 0)
    elif dress == "box":
        planter(m, u, -0.18, z - h / 2 - 0.02, w)


def windows(m, z, us, w=1.0, h=1.2, lit=0.5, **kw):
    for u in us:
        win(m, u, z + m.rng.uniform(-0.05, 0.05), w, h, lit, **kw)


def planter(m, u, y, z, w, surface="rust"):
    m.box((u, y, z), (w, 0.2, 0.18), surface, 0)
    n = max(2, int(w / 0.25))
    for k in range(n):
        m.ball((u - w / 2 + w * (k + 0.5) / n + m.rng.uniform(-0.05, 0.05), y, z + m.rng.uniform(0.12, 0.2)),
               m.rng.uniform(0.11, 0.17), m.rng.choice(["leaf", "leaf", "leaf_dry"]), 6, 3, 0.9)


def pot(m, x, y, z, s=1.0):
    m.cyl((x, y, z + 0.16 * s), 0.14 * s, 0.32 * s, m.rng.choice(["rust", "plastic_blue", "brick", "galv"]), sides=8, top=0.18 * s)
    for k in range(3):
        m.ball((x + m.rng.uniform(-.1, .1) * s, y + m.rng.uniform(-.1, .1) * s, z + (0.38 + 0.13 * k) * s),
               (0.2 - 0.04 * k) * s, m.rng.choice(["leaf", "leaf_dry", "leaf"]), 6, 3)


def door(m, u, surface="paint_teal", w=1.1, h=2.35, z=0.0, lamp="amber"):
    m.box((u, -0.03, z + h / 2 + 0.05), (w + 0.2, 0.09, h + 0.12), "concrete_dark", 0)
    m.box((u, -0.07, z + h / 2), (w, 0.07, h), surface, 0.015)
    m.box((u, -0.11, z + h * 0.74), (w * 0.5, 0.02, h * 0.2), "black", 0)
    m.box((u + w * 0.34, -0.13, z + h * 0.48), (0.06, 0.06, 0.18), "galv", 0)
    m.box((u, -0.25, z + 0.06), (w + 0.4, 0.4, 0.12), "concrete", 0.02)
    if lamp:
        m.box((u, -0.14, z + h + 0.22), (0.34, 0.2, 0.1), "gunmetal", 0.02)
        m.box((u, -0.15, z + h + 0.155), (0.24, 0.12, 0.03), "glow:%s*4" % lamp, 0)
        m.halo((u, -0.26, z + h + 0.1), 0.7, lamp, 0.3)


def drain(m, u, z1, surface="galv", z0=0.0, y=-0.12):
    m.pipe([(u, 0.0, z1), (u, y, z1 - 0.25), (u, y, z0 + 0.35), (u + 0.18, y - 0.1, z0 + 0.12)], 0.065, surface, 6)
    for z in (z0 + 1.1, z1 - 1.0):
        m.box((u, y / 2, z), (0.2, abs(y), 0.06), "gunmetal", 0)


def conduit(m, u0, u1, z, n=3):
    """A bundle of wall cables with its boxes."""
    for k in range(n):
        dz = k * 0.085
        mid = m.rng.uniform(u0 + 0.3, u1 - 0.3) if u1 - u0 > 0.8 else (u0 + u1) / 2
        m.pipe([(u0, -0.05, z + dz), (mid, -0.05, z + dz), (mid + 0.15, -0.05, z + dz - 0.14), (u1, -0.05, z + dz - 0.14)],
               0.028, ["rubber", "copper", "gunmetal"][k % 3], 4, joints=False)
    m.junction_box((u0 + 0.1, -0.15, z), led=m.rng.choice(["green", "amber", "cyan"]))


def paper(m, name, u, z, w):
    m.sign(name, (u, -0.04 - m.rng.random() * 0.02, z), width=w, housing=None, power=0, tilt=0)


def balcony(m, u, z, w, d=0.9, cloth=True, plants=True, props=True):
    """A slab hung off the wall: rail, things on it, somebody's washing."""
    m.box((u, -d / 2, z), (w, d, 0.12), "concrete_dark", 0.02)
    rail = m.rng.choice(["rust", "paint_green", "gunmetal", "paint_white"])
    n = max(2, int(w / 0.45))
    for k in range(n + 1):
        m.box((u - w / 2 + 0.03 + (w - 0.06) * k / n, -d + 0.04, z + 0.52), (0.04, 0.04, 0.92), rail, 0)
    m.box((u, -d + 0.04, z + 1.0), (w, 0.07, 0.07), rail, 0)
    for s in (-1, 1):
        m.box((u + s * (w / 2 - 0.03), -d / 2, z + 1.0), (0.06, d, 0.06), rail, 0)
        m.box((u + s * (w / 2 - 0.03), -d / 2, z + 0.52), (0.04, 0.04, 0.92), rail, 0)
        if props:
            m.rod((u + s * (w / 2 - 0.15), 0, z - 0.75), (u + s * (w / 2 - 0.15), -d * 0.8, z - 0.05), 0.04, rail, 4)
    if m.rng.random() < 0.6:
        m.box((u + w * 0.1, -d + 0.01, z + 0.5), (w * 0.4, 0.03, 0.7),
              m.rng.choice(["tarp_blue", "tarp_green", "corrugated_rust", "tarp_orange"]), 0)
    if plants:
        pot(m, u - w / 2 + 0.28, -d + 0.3, z + 0.06, 0.8)
        m.box((u + w / 2 - 0.3, -d / 2, z + 0.28), (0.36, 0.36, 0.42), m.rng.choice(["plastic_blue", "plastic_red", "wood"]), 0.03)
    if cloth:
        washing(m, (u - w / 2, -d - 0.04, z + 0.95), (u + w / 2, -d - 0.04, z + 0.95), sag=0.03, h=0.6)


def washing(m, a, b, sag=0.25, h=0.75):
    a, b = Vector(a), Vector(b)
    m.cable(a, b, sag, 0.014, steps=6)
    along = (b - a).normalized()
    length = (b - a).length
    s = 0.15
    while s < length - 0.45:
        w = m.rng.uniform(0.28, 0.55)
        t = (s + w / 2) / length
        p = a.lerp(b, t) - Vector((0, 0, 4 * sag * t * (1 - t)))
        q, drop = along * (w / 2), Vector((0, 0, h * m.rng.uniform(0.6, 1.1)))
        swing = Vector((0, m.rng.uniform(-0.08, 0.08), 0))
        m.quad(p - q - drop + swing, p + q - drop + swing, p + q, p - q,
               m.rng.choice(["cloth_red", "cloth_cream", "tarp_blue", "tarp_green", "cloth_black", "tarp_orange"]), True)
        s += w + m.rng.uniform(0.06, 0.2)


def awning(m, u, z, w, d=1.1, surfaces=("cloth_red", "cloth_cream"), drop=0.4, struts=True):
    """A striped sheet on two arms, with a ragged valance."""
    n = max(3, int(w / 0.42))
    for i in range(n):
        a, b = u - w / 2 + w * i / n, u - w / 2 + w * (i + 1) / n
        s = surfaces[i % len(surfaces)]
        m.quad((a, -d, z - drop), (b, -d, z - drop), (b, 0, z), (a, 0, z), s, True)
        hang = 0.16 + m.rng.random() * 0.1
        m.quad((a, -d, z - drop - hang), (b, -d, z - drop - hang), (b, -d, z - drop), (a, -d, z - drop), s, True)
    m.rod((u - w / 2, -d, z - drop), (u + w / 2, -d, z - drop), 0.03, "gunmetal", 4)
    if struts:
        for x in (u - w / 2 + 0.05, u + w / 2 - 0.05):
            m.rod((x, 0, z - drop - 0.5), (x, -d, z - drop), 0.025, "gunmetal", 4)


def lantern(m, x, y, z, colour="amber", r=0.14, cap="black", glow=0.3):
    m.rod((x, y, z + r * 2.4), (x, y, z + r), 0.008, "black", 3)
    m.ball((x, y, z), r, "glow:%s*3" % colour, 8, 5, 1.2)
    m.cyl((x, y, z + r * 1.2), r * 0.55, 0.05, cap, sides=8)
    m.cyl((x, y, z - r * 1.2), r * 0.5, 0.05, cap, sides=8)
    m.halo((x, y - 0.03, z), r * 5.5, colour, glow)


def string_lights(m, a, b, n=6, sag=0.3, colour="warm"):
    a, b = Vector(a), Vector(b)
    m.cable(a, b, sag, 0.015, steps=max(8, n))
    for i in range(1, n + 1):
        t = i / (n + 1)
        p = a.lerp(b, t) - Vector((0, 0, 4 * sag * t * (1 - t) + 0.08))
        c = colour if isinstance(colour, str) else colour[i % len(colour)]
        m.ball(p, 0.065, "glow:%s*5" % c, 6, 3, 1.3)
        m.halo(p - Vector((0, 0.02, 0)), 0.4, c, 0.25)


def stair(m, u0, u1, z0, z1, d=1.0, y=0.0, surface="rust", rail="gunmetal", landing=True):
    """A flight up the wall from (u0, z0) to (u1, z1), `d` wide, standing out from y."""
    n = max(4, int((z1 - z0) / 0.24))
    du = (u1 - u0) / n
    for i in range(n):
        m.box((u0 + du * (i + 0.5), y - d / 2, z0 + (z1 - z0) * (i + 1) / n - 0.03), (abs(du) + 0.05, d, 0.06), surface, 0)
    for yy in (y - d + 0.04, y - 0.04):
        m.rod((u0, yy, z0 + 0.05), (u1, yy, z1 - 0.08), 0.05, rail, 4)
    m.rod((u0, y - d + 0.04, z0 + 1.0), (u1, y - d + 0.04, z1 + 0.95), 0.035, rail, 4)
    for i in range(0, n + 1, 3):
        x, z = u0 + du * i, z0 + (z1 - z0) * i / n
        m.box((x, y - d + 0.04, z + 0.5), (0.045, 0.045, 1.0), rail, 0)
    if landing:
        s = 1 if u1 > u0 else -1
        m.box((u1 + s * 0.5, y - d / 2, z1 - 0.05), (1.0, d, 0.1), surface, 0)
        m.box((u1 + s * 0.5, y - d + 0.04, z1 + 0.95), (1.0, 0.05, 0.05), rail, 0)
        for x in (u1 + s * 0.05, u1 + s * 0.97):
            m.box((x, y - d + 0.04, z1 + 0.47), (0.045, 0.045, 0.95), rail, 0)
        m.rod((u1 + s * 0.9, y - d + 0.1, 0 if z1 < 3.5 else z1 - 1.0), (u1 + s * 0.9, y - d + 0.1 if z1 < 3.5 else y, z1 - 0.1),
              0.05, rail, 4)


def ladder(m, u, z0, z1, y=-0.12, surface="galv"):
    for s in (-0.22, 0.22):
        m.box((u + s, y, (z0 + z1) / 2), (0.045, 0.045, z1 - z0), surface, 0)
    z = z0 + 0.3
    while z < z1:
        m.box((u, y, z), (0.44, 0.03, 0.03), surface, 0)
        z += 0.33


def cctv(m, u, z, turn=25):
    m.box((u, -0.08, z), (0.08, 0.16, 0.14), "gunmetal", 0)
    m.rod((u, -0.14, z), (u, -0.34, z - 0.02), 0.025, "gunmetal", 4)
    m.push((u, -0.42, z - 0.05), turn)
    m.box((0, 0, 0), (0.17, 0.36, 0.16), "composite", 0.03, turn=(14, 0, 0))
    m.cyl((0, -0.19, -0.047), 0.055, 0.05, "black", "y", 8)
    m.box((0.05, -0.19, 0.04), (0.03, 0.02, 0.03), "pulse:red*4", 0)
    m.pop()


def vine(m, u, z0, z1, spread=0.4):
    z = z0
    x = u
    while z < z1:
        x += m.rng.uniform(-0.18, 0.18)
        x = max(u - spread, min(u + spread, x))
        m.ball((x, -0.05, z), m.rng.uniform(0.1, 0.2), m.rng.choice(["leaf", "leaf", "leaf_dry"]), 6, 3, 0.8)
        z += 0.17


# -- things on roofs and ground ---------------------------------------------------------------------------------------
def tank(m, x, y, z, r=0.6, h=1.0, surface=None, legs=0.45):
    surface = surface or m.rng.choice(["paint_blue", "rust", "galv", "paint_teal", "plastic_blue", "paint_red"])
    for sx in (-1, 1):
        for sy in (-1, 1):
            m.box((x + sx * r * 0.6, y + sy * r * 0.6, z + legs / 2), (0.08, 0.08, legs), "gunmetal", 0)
    m.box((x, y, z + legs), (r * 1.7, r * 1.7, 0.08), "rust", 0)
    z += legs + 0.04
    m.lathe((x, y, z), [(r * 0.92, 0), (r, 0.08), (r, h - 0.08), (r * 0.92, h), (r * 0.25, h + r * 0.28), (0, h + r * 0.3)], surface, 12)
    for k in (0.28, 0.72):
        m.cyl((x, y, z + h * k), r + 0.025, 0.06, "rust", sides=12, cap=False)
    m.pipe([(x + r, y, z + 0.2), (x + r + 0.14, y, z + 0.15), (x + r + 0.14, y, z - legs)], 0.04, "copper", 6)


def dish(m, x, y, z, r=0.55, yaw=0, post=0.5, surface="paint_white"):
    m.rod((x, y, z), (x, y, z + post), 0.05, "gunmetal", 6)
    m.push((x, y, z + post), yaw)
    m.lathe((0, -0.05, 0.15), [(0.02, 0), (r * 0.6, r * 0.1), (r, r * 0.3), (r * 0.92, r * 0.3), (r * 0.55, r * 0.14), (0, r * 0.05)],
            surface, 12, turn=(55, 0, 0))
    m.rod((0, -0.1, 0.1), (0, -r * 0.9, r * 0.75), 0.015, "gunmetal", 3)
    m.box((0, -r * 0.9, r * 0.75), (0.09, 0.09, 0.09), "black", 0)
    m.pop()


def antenna(m, x, y, z, h=2.4, bars=4, top=True):
    m.rod((x, y, z), (x, y, z + h), 0.04, "galv", 5, top=0.02)
    for i in range(bars):
        zz = z + h * (0.5 + 0.45 * i / max(bars - 1, 1))
        w = 0.8 - 0.14 * i
        m.box((x, y, zz), (w, 0.03, 0.03), "galv", 0)
    for s in (-1, 1):
        m.rod((x, y, z + h * 0.7), (x + s * 0.55, y + 0.3, z), 0.008, "black", 3, cap=False)
    if top:
        m.box((x, y, z + h + 0.04), (0.08, 0.08, 0.08), "pulse:red*6", 0)
        m.halo((x, y - 0.06, z + h + 0.04), 0.5, "red", 0.3)


def solar(m, x, y, z, n=2, tilt=28, yaw=0):
    m.push((x, y, z), yaw)
    for i in range(n):
        u = (i - (n - 1) / 2) * 0.98
        m.box((u, 0, 0.42), (0.92, 1.1, 0.05), "galv", 0, turn=(tilt, 0, 0))
        m.box((u, -0.012, 0.448), (0.84, 1.02, 0.02), "panels_dark", 0, turn=(tilt, 0, 0))
        for k in (-0.21, 0.21):
            m.box((u + k, -0.02, 0.462), (0.02, 1.02, 0.008), "steel", 0, turn=(tilt, 0, 0))
        m.box((u, 0.36, 0.28), (0.05, 0.05, 0.56), "gunmetal", 0)
        m.box((u, -0.4, 0.1), (0.05, 0.05, 0.2), "gunmetal", 0)
    m.pop()


def chimney(m, x, y, z, h=1.0, r=0.12, surface="rust"):
    m.cyl((x, y, z + h / 2), r, h, surface, sides=8)
    m.cyl((x, y, z + h + 0.14), r * 1.7, 0.14, "gunmetal", sides=8, top=0.02)
    for s in (-1, 1):
        m.box((x + s * r, y, z + h + 0.04), (0.02, 0.02, 0.1), "gunmetal", 0)


def vent_box(m, x, y, z, w=0.9, d=0.7, h=0.5):
    m.box((x, y, z + h / 2), (w, d, h), m.rng.choice(["galv", "paint_grey", "paint_white"]), 0.03)
    m.cyl((x - w * 0.2, y, z + h + 0.03), min(w, d) * 0.32, 0.07, "black", sides=12)
    for a in (0, 60, 120):
        m.box((x - w * 0.2, y, z + h + 0.08), (min(w, d) * 0.62, 0.02, 0.015), "steel", 0, turn=a)
    m.pipe([(x + w * 0.5, y, z + h * 0.6), (x + w * 0.5 + 0.2, y, z + h * 0.6), (x + w * 0.5 + 0.2, y, z + 0.02)], 0.07, "galv", 6)


def table(m, x, y, z, parasol=True):
    m.cyl((x, y, z + 0.7), 0.42, 0.05, "wood", sides=10)
    m.rod((x, y, z), (x, y, z + 0.7), 0.04, "gunmetal", 4)
    for a in (0.6, 2.7, 4.6):
        cx, cy = x + math.cos(a) * 0.65, y + math.sin(a) * 0.65
        m.cyl((cx, cy, z + 0.42), 0.17, 0.08, m.rng.choice(["plastic_red", "plastic_blue", "paint_yellow"]), sides=8)
        m.rod((cx, cy, z), (cx, cy, z + 0.4), 0.03, "gunmetal", 4)
    m.cyl((x + 0.12, y - 0.08, z + 0.8), 0.05, 0.14, "plastic_yellow", sides=6)
    m.cyl((x - 0.14, y + 0.06, z + 0.76), 0.09, 0.05, "paint_white", sides=8)
    if parasol:
        m.rod((x, y, z + 0.7), (x, y, z + 2.0), 0.025, "galv", 4)
        m.cyl((x, y, z + 2.02), 0.95, 0.32, m.rng.choice(["tarp_orange", "cloth_red", "tarp_green"]), sides=8, top=0.04)


def crate(m, x, y, z, s=0.55, turn=None, surface=None):
    turn = m.rng.uniform(-18, 18) if turn is None else turn
    surface = surface or m.rng.choice(["wood", "wood", "plastic_blue", "paint_green", "rust", "plastic_red"])
    m.box((x, y, z + s / 2), (s, s, s), surface, 0.025, turn=turn)
    m.box((x, y, z + s + 0.015), (s * 0.8, s * 0.8, 0.03), "gunmetal" if surface != "wood" else "wood", 0, turn=turn)


def barrel(m, x, y, z, surface=None, h=0.9, r=0.3):
    surface = surface or m.rng.choice(["rust", "paint_blue", "paint_red", "paint_yellow", "plastic_blue"])
    m.cyl((x, y, z + h / 2), r, h, surface, sides=10)
    for k in (0.25, 0.75):
        m.cyl((x, y, z + h * k), r + 0.02, 0.05, "rust", sides=10, cap=False)


def shed(m, x, y, z, w=2.2, d=1.6, h=1.7, surface=None, lit=0.9, yaw=0, window=True):
    """A rooftop shanty."""
    surface = surface or m.rng.choice(["corrugated_rust", "corrugated_blue", "corrugated_green", "corrugated_ochre", "wood"])
    m.push((x, y, z), yaw)
    m.box((0, 0, h / 2), (w, d, h), surface, 0.02)
    m.box((0, -0.08, h + 0.08), (w + 0.24, d + 0.34, 0.07), m.rng.choice(["corrugated", "corrugated_rust", "tarp_blue"]), 0, turn=(7, 0, 0))
    m.box((w * 0.22, -d / 2 - 0.02, 0.75), (w * 0.3, 0.05, 1.45), "wood", 0)
    if window:
        m.window((-w * 0.22, -d / 2 - 0.02, h * 0.6), w * 0.32, h * 0.34, cells=(2, 1), lit=lit)
    chimney(m, -w * 0.3, d * 0.2, h, 0.55, 0.08)
    for k in (-0.25, 0.3):
        m.box((k * w, -0.05, h + 0.17), (0.18, 0.3, 0.14), "concrete", 0, turn=(7, 0, 25))
    m.pop()


def cat(m, x, y, z, turn=0):
    m.push((x, y, z), turn)
    m.box((0, 0, 0.11), (0.34, 0.18, 0.18), "plastic_black", 0.06)
    m.box((0.18, 0, 0.26), (0.15, 0.15, 0.14), "plastic_black", 0.04)
    for s in (-0.045, 0.045):
        m.box((0.2, s, 0.36), (0.035, 0.04, 0.07), "plastic_black", 0, taper=0.2)
        m.box((0.26, s * 0.7, 0.28), (0.008, 0.02, 0.02), "glow:green*3", 0)
    m.pipe([(-0.16, 0, 0.12), (-0.3, 0, 0.16), (-0.34, 0, 0.36)], 0.025, "plastic_black", 4)
    m.pop()


def flat_roof(m, b, z, surface="asphalt"):
    """Seams and patches, so a roof is never one blank slab."""
    x0, y0, x1, y1 = b
    r = m.rng
    m.box(((x0 + x1) / 2, (y0 + y1) / 2, z + 0.01), (x1 - x0 - 0.3, y1 - y0 - 0.3, 0.02), surface, 0)
    for i in range(int((x1 - x0) * (y1 - y0) / 6) + 2):
        w, d = r.uniform(0.5, 1.5), r.uniform(0.4, 1.2)
        m.box((r.uniform(x0 + w / 2 + 0.15, max(x0 + w / 2 + 0.16, x1 - w / 2 - 0.15)),
               r.uniform(y0 + d / 2 + 0.15, max(y0 + d / 2 + 0.16, y1 - d / 2 - 0.15)), z + 0.025 + i * 0.002), (w, d, 0.015),
              r.choice(["tarp_blue", "rust", "panels", "concrete", "corrugated", "tarp_green", "concrete_dark", "corrugated_rust"]), 0,
              turn=r.uniform(-8, 8))


def roof_cables(m, points):
    for a, b in zip(points, points[1:]):
        m.cable(a, b, 0.22, 0.022, 3, steps=6)


# -- shared shopfront -------------------------------------------------------------------------------------------------
def shop_window(m, u, w, z0=0.7, z1=2.5, light="warm", lit=0.95, shutter=None):
    m.window((u, -0.03, (z0 + z1) / 2), w, z1 - z0, cells=(max(1, int(w / 0.9)), 1), lit=lit, light=light, frame="gunmetal")
    m.box((u, -0.12, z0 - 0.06), (w + 0.2, 0.24, 0.1), "concrete", 0.02)
    m.box((u, -0.14, z1 + 0.16), (w + 0.24, 0.26, 0.28), shutter or "corrugated_rust", 0.02)


# ====================================================================================================================
def noodle_house():
    m = new("noodle_house", 11)
    W, D = 8, 6
    # ground floor: an open bar, the kitchen wall set back
    block(m, (0, 2.3, W, D), 0, 3.2, "brick_dark")
    block(m, (0, 0.5, 0.35, 2.3), 0, 3.2, "tiles_teal")
    block(m, (W - 0.35, 0.5, W, 2.3), 0, 3.2, "tiles_teal")
    m.box((W / 2, 1.25, 0.05), (W - 0.6, 2.2, 0.1), "wood", 0)
    m.box((W / 2, 2.26, 1.2), (W - 0.8, 0.06, 2.4), "tiles_white", 0)
    for z in (1.5, 2.05):
        m.box((3.0, 2.14, z), (3.8, 0.22, 0.06), "wood", 0)
        x = 1.3
        while x < 4.8:
            h = m.rng.uniform(0.16, 0.34)
            m.cyl((x, 2.12, z + 0.03 + h / 2), m.rng.uniform(0.05, 0.1), h, m.rng.choice(["food", "plastic_red", "glass", "paint_white", "brass", "paint_teal"]), sides=6)
            x += m.rng.uniform(0.2, 0.33)
    m.window((6.1, 2.22, 1.6), 1.5, 0.9, cells=(2, 1), lit=1.0)
    m.sign("screen_bars", (1.0, 2.2, 1.9), width=0.55, power=1.2)
    # counter
    m.box((W / 2, 0.75, 0.55), (W - 1.3, 0.55, 1.0), "wood", 0.04)
    m.box((W / 2, 0.66, 1.09), (W - 1.1, 0.85, 0.09), "steel", 0.02)
    for x in (1.2, 2.6, 4.0, 5.4, 6.8):
        m.box((x, 0.45, 0.55), (0.9, 0.04, 0.6), m.rng.choice(["corrugated_rust", "panels_olive", "paint_red", "corrugated_blue"]), 0)
    for x in (1.2, 2.2, 3.2, 4.3, 5.3, 6.5):
        m.cyl((x, 0.05, 0.62), 0.2, 0.08, "plastic_red", sides=10)
        m.rod((x, 0.05, 0), (x, 0.05, 0.6), 0.035, "steel", 4)
        m.cyl((x, 0.05, 0.03), 0.17, 0.05, "gunmetal", sides=8)
    for x in (1.4, 2.5, 3.9, 5.1, 6.6):
        m.lathe((x, 0.5, 1.13), [(0.08, 0), (0.17, 0.12), (0.15, 0.13)], "paint_white", 8)
        m.cyl((x, 0.5, 1.23), 0.13, 0.01, "food", sides=8)
    for x in (2.0, 5.8):   # the pots and their hoods
        m.lathe((x, 1.6, 0.1), [(0.45, 0), (0.45, 0.9)], "gunmetal", 10)
        m.lathe((x, 1.6, 1.0), [(0.34, 0), (0.38, 0.45), (0.42, 0.47)], "steel", 12)
        m.cyl((x, 1.6, 1.42), 0.33, 0.02, "food", sides=12)
        m.box((x, 1.6, 2.6), (1.3, 0.9, 0.5), "steel", 0.03, taper=0.55)
        m.cyl((x, 1.6, 2.98), 0.16, 0.35, "galv", sides=8)
        m.halo((x, 1.3, 1.75), 0.9, "warm", 0.13)
    for x in (0.7, 2.35, 4.0, 5.65, 7.3):
        lantern(m, x, -0.35, 2.3, "amber" if x != 4.0 else "red", 0.17, glow=0.25)
    for i in range(14):  # noren
        x = 0.45 + i * 0.51
        m.quad((x, 0.45, 2.66 + 0.06 * (i % 2)), (x + 0.46, 0.45, 2.66 + 0.06 * (i % 2)), (x + 0.46, 0.45, 2.95), (x, 0.45, 2.95), "cloth_red" if i % 3 else "cloth_cream", True)
    m.pool((W / 2, 0.2, 0.0), 7.5, "amber", 0.22, 3.0)
    m.light((2.4, 0.2, 2.2), "amber", 1.8, 6.0)
    m.light((5.8, 1.4, 2.1), "warm", 1.4, 4.5)
    # fascia and awning
    m.box((W / 2, 0.55, 3.2), (W + 0.1, 0.5, 0.5), "panels_dark", 0.04)
    m.box((W / 2, 0.08, 3.12), (W + 0.3, 0.7, 0.08), "corrugated_rust", 0, turn=(14, 0, 0))
    m.sign("shop_broth", (3.2, 0.16, 3.42), width=3.6, power=1.7, tilt=-6)
    for x in (1.7, 4.7):
        m.rod((x, 0.1, 3.1), (x, 0.22, 3.3), 0.03, "gunmetal", 4)
    m.sign("poster_volt", (0.17, 0.47, 1.6), width=0.3, housing=None, power=0)
    m.sign("poster_union", (7.83, 0.47, 1.65), width=0.3, housing=None, power=0)
    # second storey: overhangs to the left
    up = (-0.05, 0.6, 6.0, 5.8)
    block(m, up, 3.2, 6.2, "plaster_rose", parapet="rust", lip=0.18)
    ledge(m, up, 3.3)
    with side(m, up, "s"):
        windows(m, 4.75, [0.85], 1.0, 1.2, 0.8, dress="shutter")
        win(m, 3.3, 4.75, 1.9, 1.2, 0.9, cells=(3, 1), dress="hood")
        balcony(m, 3.3, 3.95, 2.5, 0.8)
        win(m, 5.35, 4.9, 0.7, 0.9, 0.4, dress="sill")
        patch(m, 1.9, 5.7, 1.1, 0.7, "corrugated_rust")
        conduit(m, 0.1, 5.9, 5.85)
    with side(m, up, "w") as L:
        windows(m, 4.8, [1.2, 3.8], 1.0, 1.1)
        drain(m, L - 0.3, 6.1, z0=0)
        patch(m, 2.5, 4.0, 1.4, 1.0, "corrugated_blue")
    with side(m, up, "n") as L:
        windows(m, 4.8, [1.0, 3.0, 5.0], 0.9, 1.0)
        conduit(m, 0.2, L - 0.2, 3.7)
    # the crooked room stuck on the right
    m.push((6.95, 3.5, 3.2), -5)
    block(m, (-1.0, -2.4, 0.95, 2.0), 0.02, 2.5, "corrugated_green")
    with side(m, (-1.0, -2.4, 0.95, 2.0), "s"):
        win(m, 0.95, 1.4, 1.1, 0.9, 0.95, cells=(2, 1), dress="hood")
    with side(m, (-1.0, -2.4, 0.95, 2.0), "e"):
        windows(m, 1.4, [1.0, 3.2], 0.8, 0.9)
        patch(m, 2.1, 1.0, 1.0, 1.2, "corrugated_rust")
    m.box((0, -0.2, 2.66), (2.3, 4.8, 0.09), "corrugated_rust", 0, turn=(0, 7, 0))
    for y in (-1.6, 0.8):
        m.box((0.1, y, 2.82), (0.25, 0.25, 0.18), "concrete", 0, turn=20)
    m.pop()
    # third storey: a shack on the roof, with a terrace left of it
    top = (2.6, 2.0, 5.8, 5.6)
    block(m, top, 6.2, 8.7, "corrugated_blue")
    m.box((4.2, 3.7, 8.86), (3.7, 4.2, 0.1), "corrugated_rust", 0, turn=(-7, 0, 0))
    with side(m, top, "s"):
        win(m, 0.9, 7.5, 1.1, 1.0, 0.95, cells=(2, 1), dress="box")
        m.box((2.4, -0.04, 7.2), (0.8, 0.07, 1.9), "wood", 0)
    with side(m, top, "w"):
        windows(m, 7.5, [1.8], 0.9, 0.9)
    with side(m, top, "n"):
        windows(m, 7.5, [1.6], 0.9, 0.9)
    flat_roof(m, (0, 0.65, 2.6, 5.7), 6.2)
    table(m, 1.2, 1.8, 6.22)
    tank(m, 1.0, 4.4, 6.2, 0.7, 1.1, "paint_blue")
    pot(m, 2.2, 0.95, 6.22)
    pot(m, 0.35, 1.0, 6.22, 0.8)
    washing(m, (0.1, 3.2, 7.9), (2.6, 2.9, 7.9))
    m.rod((0.1, 3.2, 6.2), (0.1, 3.2, 7.95), 0.035, "galv", 4)
    string_lights(m, (0.1, 0.7, 7.6), (2.65, 2.1, 8.4), 6, 0.3)
    m.rod((0.1, 0.7, 6.2), (0.1, 0.7, 7.6), 0.035, "galv", 4)
    solar(m, 3.7, 3.0, 8.92, 2)
    dish(m, 5.3, 4.8, 9.0, 0.5, 30)
    antenna(m, 3.0, 5.2, 9.0, 1.8)
    chimney(m, 5.3, 2.6, 8.8, 0.8)
    cat(m, 2.9, 2.2, 8.72, -30)
    # blade sign and the kitchen's smoke stack up the side
    m.sign("blade_noodle", (7.8, -0.35, 4.6), height=3.0, facing=38, power=1.8, back=True)
    for z in (3.4, 5.9):
        m.rod((7.8, -0.35, z), (6.9, 0.9, z), 0.035, "gunmetal", 4)
    m.pipe([(W - 0.1, 3.0, 2.6), (W + 0.12, 3.0, 2.9), (W + 0.12, 3.0, 7.4)], 0.16, "galv", 8)
    chimney(m, W + 0.12, 3.0, 7.4, 0.2, 0.17, "galv")
    with side(m, (0, 0.5, W, D), "e") as L:
        door(m, 4.0, "paint_red")
        m.fan_unit((2.4, -0.4, 2.4), 0.9)
        paper(m, "graffiti_2", 2.2, 1.0, 1.4)
    with side(m, (0, 0.5, W, D), "w"):
        m.fan_unit((3.6, -0.4, 2.3), 0.8)
        paper(m, "graffiti_0", 3.0, 1.0, 1.5)
    with side(m, (0, 0.5, W, D), "n") as L:
        door(m, 2.0, "wood")
        windows(m, 1.7, [4.5, 6.2], 0.9, 0.8, dress="bars")
    return done(m)


def strongbox():
    m = new("strongbox", 21)
    W, D = 8, 7
    body = (0.2, 0.55, 7.8, 6.8)
    block(m, body, 0, 3.6, "concrete", 0.18)
    m.box((4, 3.68, 0.3), (W, D - 0.45, 0.6), "concrete_dark", 0.08)
    for x in (0.35, 2.85, 5.0, 7.65):    # buttresses
        m.box((x, 0.55, 1.75), (0.55, 0.7, 3.5), "concrete_dark", 0.08, taper=0.8)
        for z in (0.9, 2.7):
            m.box((x, 0.2 + z * 0.02, z), (0.3, 0.06, 0.3), "steel", 0.01)
    for y in (2.1, 3.9, 5.7):
        for x in (0.15, 7.85):
            m.box((x, y, 1.75), (0.35, 0.6, 3.5), "concrete_dark", 0.06, taper=0.85)
    ledge(m, body, 3.7, "gunmetal", 0.22, 0.3)
    # the round vault door
    cx, cz = 1.62, 1.55
    m.cyl((cx, 0.5, cz), 1.18, 0.16, "gunmetal", "y", 20)
    m.cyl((cx, 0.38, cz), 0.98, 0.14, "steel", "y", 20)
    m.cyl((cx, 0.28, cz), 0.62, 0.1, "gunmetal", "y", 16)
    for k in range(12):
        a = k * math.tau / 12
        m.cyl((cx + math.cos(a) * 0.82, 0.29, cz + math.sin(a) * 0.82), 0.07, 0.08, "galv", "y", 8)
    for k in range(3):
        a = k * math.pi / 3 + 0.3
        d = Vector((math.cos(a), 0, math.sin(a))) * 0.52
        m.rod(Vector((cx, 0.16, cz)) - d, Vector((cx, 0.16, cz)) + d, 0.045, "brass", 6)
        for s in (-1, 1):
            m.ball(Vector((cx, 0.16, cz)) + d * s, 0.075, "brass", 6, 4)
    m.cyl((cx, 0.14, cz), 0.16, 0.12, "brass", "y", 10)
    for z in (cz - 0.55, cz + 0.55):
        m.box((cx + 1.2, 0.34, z), (0.28, 0.22, 0.3), "gunmetal", 0.04)
    m.sign("hazard", (cx, 0.12, 0.22), width=1.7, housing=None, power=0)
    # the teller: the one clean thing
    m.box((3.93, 0.46, 1.5), (1.6, 0.2, 2.1), "composite", 0.06)
    m.box((3.93, 0.34, 1.62), (1.24, 0.06, 0.9), "black", 0)
    m.window((3.93, 0.3, 1.82), 1.12, 0.42, cells=(1, 1), lit=1.0, light="cyan", frame="composite")
    m.box((3.93, 0.26, 1.34), (0.9, 0.05, 0.07), "glow:cyan*4", 0)
    m.box((3.93, 0.2, 1.08), (1.4, 0.4, 0.1), "steel", 0.02)
    m.sign("screen_bank", (3.6, 0.34, 0.66), width=0.5, power=1.6, depth=0.06)
    m.box((4.35, 0.32, 0.66), (0.3, 0.06, 0.34), "steel", 0.02)
    m.box((4.35, 0.28, 0.75), (0.04, 0.02, 0.04), "pulse:green*4", 0)
    for x in (3.14, 4.72):
        m.box((x, 0.34, 1.5), (0.05, 0.05, 1.9), "glow:cyan*3", 0)
    m.box((3.93, 0.15, 2.72), (2.0, 0.95, 0.18), "gunmetal", 0.05, turn=(10, 0, 0))
    m.halo((3.93, 0.1, 1.7), 1.6, "cyan", 0.14)
    m.pool((3.93, -0.3, 0), 2.6, "cyan", 0.2, 1.8)
    m.light((3.93, -0.25, 1.9), "cyan", 1.2, 3.5)
    m.sign("shop_bank", (3.9, 0.02, 3.35), width=3.9, power=1.8, depth=0.22)
    # right bay: a queue screen, a shutter and the guard's lamp
    m.box((6.33, 0.46, 1.3), (1.9, 0.2, 2.4), "corrugated", 0.02)
    m.sign("screen_cctv", (6.0, 0.3, 1.9), width=0.75, power=1.3)
    m.sign("poster_kestrel", (6.85, 0.33, 1.6), width=0.55, housing=None, power=0)
    m.box((6.3, 0.36, 2.72), (0.5, 0.25, 0.16), "gunmetal", 0.03)
    m.box((6.3, 0.34, 2.62), (0.34, 0.16, 0.05), "glow:amber*5", 0)
    m.halo((6.3, 0.15, 2.55), 0.9, "amber", 0.3)
    m.pool((6.3, -0.1, 0), 2.6, "amber", 0.18, 1.8)
    m.light((6.2, -0.4, 2.5), "amber", 1.0, 4.0)
    with side(m, body, "s"):
        cctv(m, 0.35, 3.25, -35)
        cctv(m, 7.3, 3.25, 35)
    for x in (2.9, 4.95):
        m.cyl((x, -0.15, 0.35), 0.13, 0.7, "paint_yellow", sides=8)
        m.cyl((x, -0.15, 0.6), 0.14, 0.1, "black", sides=8)
    for x, y, z in ((5.75, -0.1, 0), (6.45, -0.02, 0), (7.1, -0.1, 0), (6.1, -0.08, 0.26), (6.8, -0.06, 0.26)):
        m.box((x, y, z + 0.14), (0.68, 0.36, 0.26), "cloth_cream", 0.1, turn=m.rng.uniform(-8, 8))
    # upstairs: the dead server unit, set back
    unit = (1.0, 1.9, 7.0, 6.3)
    block(m, unit, 3.6, 6.3, "panels", 0.12)
    ledge(m, unit, 6.3, "gunmetal", 0.1, 0.2)
    with side(m, unit, "s") as L:
        for i in range(5):
            u = 0.65 + i * 1.18
            m.box((u, -0.06, 4.95), (1.0, 0.12, 2.2), ("paint_grey" if i % 2 else "panels_olive") if i != 3 else "panels_white", 0.02)
            for k in range(7):
                m.box((u - 0.1, -0.13, 4.1 + k * 0.28), (0.68, 0.03, 0.06), "gunmetal", 0)
                if m.rng.random() < 0.3:
                    m.box((u + 0.36, -0.13, 4.1 + k * 0.28), (0.07, 0.03, 0.05), m.rng.choice(["glow:green*3", "pulse:cyan*3", "pulse:amber*3"]), 0)
        conduit(m, 0.1, L - 0.1, 3.85)
        m.box((L / 2, -0.14, 6.1), (L - 0.3, 0.05, 0.05), "glow:cyan*2", 0)
    for f in ("e", "w", "n"):
        with side(m, unit, f) as L:
            for u in (L * 0.27, L * 0.73):
                m.vent((u, -0.06, 5.0), (1.2, 1.5), slats=7, surface="steel")
            conduit(m, 0.2, L - 0.2, 5.95, 2)
    for f in ("e", "w"):
        with side(m, body, f) as L:
            conduit(m, 0.6, L - 0.3, 2.9)
            win(m, L * 0.65, 2.2, 0.7, 0.4, 0.9, dress="bars")
            paper(m, "poster_concord" if f == "e" else "graffiti_3", L * 0.35, 1.5, 0.6 if f == "e" else 1.5)
    with side(m, body, "n") as L:
        door(m, 2.0, "gunmetal", lamp="red")
        for u in (4.2, 6.0):
            m.fan_unit((u, -0.45, 2.3), 1.0)
    # roof
    flat_roof(m, unit, 6.3)
    for x in (2.2, 3.9):
        m.cyl((x, 4.9, 6.6), 0.75, 0.55, "galv", sides=14)
        m.cyl((x, 4.9, 6.9), 0.62, 0.08, "black", sides=14)
        for a in (0, 45, 90, 135):
            m.box((x, 4.9, 6.96), (1.3, 0.05, 0.03), "steel", 0, turn=a)
    shed(m, 5.8, 4.8, 6.3, 1.9, 1.7, 1.6, "corrugated_ochre")
    antenna(m, 1.4, 5.9, 6.3, 2.8)
    dish(m, 6.4, 2.6, 6.3, 0.6, -40)
    table(m, 2.1, 3.0, 6.32, False)
    for x in (3.3, 3.9, 4.5):
        m.box((x, 2.1, 6.45), (0.6, 0.32, 0.22), "cloth_cream", 0.09, turn=m.rng.uniform(-8, 8))
    roof_cables(m, [(1.4, 5.9, 8.6), (5.8, 4.8, 8.2), (7.6, 6.6, 3.9)])
    # ledge roof round the unit
    vent_box(m, 0.75, 1.2, 3.6, 0.7, 0.6, 0.4)
    solar(m, 5.6, 1.15, 3.6, 2, 24)
    tank(m, 0.65, 5.6, 3.6, 0.42, 0.7, "rust", 0.25)
    pot(m, 2.0, 1.0, 3.6, 0.8)
    crate(m, 7.35, 4.8, 3.6, 0.5)
    crate(m, 7.3, 4.2, 3.6, 0.45)
    return done(m)


def clinic():
    m = new("clinic", 31)
    W, D = 8, 7
    body = (0, 0.6, 5.7, 6.8)
    block(m, body, 0, 3.2, "tiles_white")
    up = (0.15, 0.9, 5.4, 6.5)
    block(m, up, 3.2, 6.1, "corrugated_rust", parapet="rust", lip=0.22)
    ledge(m, body, 3.2, "rust", 0.14, 0.2)
    with side(m, body, "s"):
        door(m, 2.6, "paint_white", 1.5, lamp=None)
        m.box((2.6, -0.13, 1.6), (0.12, 0.02, 0.5), "glow:green*4", 0)
        m.box((2.6, -0.13, 1.6), (0.5, 0.02, 0.12), "glow:green*4", 0)
        shop_window(m, 0.85, 1.2, 0.9, 2.3, "white", 0.9, "tiles_teal")
        shop_window(m, 4.4, 1.2, 0.9, 2.3, "warm", 0.7)
        for u, z, w, h, s in ((0.5, 0.4, 0.9, 0.6, "plaster"), (4.95, 0.5, 1.0, 0.9, "brick"), (3.6, 2.75, 1.0, 0.6, "rust"), (1.4, 2.8, 0.7, 0.5, "tiles_teal")):
            patch(m, u, z, w, h, s)
        awning(m, 2.6, 3.05, 2.4, 0.9, ("tarp_green", "cloth_cream"), 0.25, False)
        for u in (0.45, 1.05):  # the queue's bench
            m.box((u + 0.1, -0.35, 0.45), (0.56, 0.4, 0.08), "paint_teal", 0.02)
            m.box((u + 0.1, -0.35, 0.22), (0.06, 0.3, 0.42), "gunmetal", 0)
        m.pool((2.6, -0.5, 0), 3.4, "warm", 0.22, 2.2)
        m.light((2.6, -0.6, 2.5), "warm", 1.4, 4.5)
    m.sign("shop_clinic", (2.6, -0.05, 3.6), width=3.3, power=1.8, depth=0.18)
    # the big cross on a post off the corner
    m.box((0.2, 0.2, 4.9), (0.9, 0.2, 0.9), "gunmetal", 0.04)
    for f, y in (("-y", 0.085), ("+y", 0.315)):
        m.box((0.2, y, 4.9), (0.68, 0.03, 0.22), "glow:green*2.4", 0)
        m.box((0.2, y, 4.9), (0.22, 0.03, 0.68), "glow:green*2.4", 0)
    m.halo((0.2, 0.0, 4.9), 1.5, "green", 0.09)
    m.rod((0.2, 0.9, 5.4), (0.2, 0.2, 5.36), 0.04, "gunmetal", 4)
    with side(m, up, "s"):
        windows(m, 4.7, [1.5, 3.1], 0.95, 1.1, 0.7)
        win(m, 4.6, 4.9, 0.6, 0.7, 0.3, dress="board")
        patch(m, 4.0, 3.75, 1.2, 0.7, "corrugated_blue")
        conduit(m, 0.1, 5.1, 5.55)
    with side(m, up, "w") as L:
        windows(m, 4.7, [1.3, 3.0, 4.6], 0.9, 1.0)
        drain(m, 0.35, 6.0)
        patch(m, 2.2, 3.9, 1.6, 0.9, "tarp_blue")
    with side(m, body, "w"):
        m.fan_unit((1.6, -0.42, 2.4), 0.9)
        paper(m, "graffiti_1", 3.6, 1.2, 1.7)
    with side(m, up, "n") as L:
        windows(m, 4.7, [1.2, 3.9], 1.0, 1.0)
        balcony(m, 2.6, 3.65, 3.6, 0.7, plants=False)
    with side(m, body, "n"):
        door(m, 1.4, "rust")
        windows(m, 1.8, [3.4], 1.2, 0.8, dress="bars")
    # THE MODULE: a sealed white ward that came down with the tower and was never taken out
    m.push((6.55, 3.2, 1.95), (0, -4, 0))
    L0, L1 = -2.5, 1.9   # along y
    octo = [(-1.45, -0.9), (-0.9, -1.45), (0.9, -1.45), (1.45, -0.9), (1.45, 0.9), (0.9, 1.45), (-0.9, 1.45), (-1.45, 0.9)]
    m.prism(octo, L1 - L0, "composite", (0, L0, 0), axis="y")
    for y in (L0 + 0.12, L1 - 0.5, 0.4):
        m.prism([(x * 1.04, z * 1.04) for x, z in octo], 0.16, "panels_white", (0, y, 0), axis="y")
    inner = [(x * 0.82, z * 0.82) for x, z in octo]
    m.prism(inner, 0.07, "steel", (0, L0 - 0.06, 0), axis="y")
    m.window((0, L0 - 0.075, 0.12), 1.7, 1.05, cells=(1, 1), lit=1.0, light="white", frame="composite")
    for x in (-0.95, 0.95):
        m.box((x, L0 - 0.08, 0.1), (0.05, 0.04, 1.3), "glow:cyan*4", 0)
    m.box((0, L0 - 0.08, -0.7), (1.5, 0.04, 0.05), "glow:cyan*4", 0)
    m.sign("screen_med", (0, L0 - 0.11, 0.92), width=0.62, power=1.5, depth=0.04)
    for z in (-0.2,):
        m.box((1.47, -0.3, z), (0.03, 3.6, 0.07), "glow:cyan*4", 0)
    for y in (-1.6, -0.55):
        m.window((1.47, y, 0.45), 0.7, 0.5, "+x", lit=1.0, light="white", frame="composite")
    m.box((0.2, -0.4, 1.52), (1.1, 1.4, 0.18), "panels_white", 0.06)
    m.cyl((0.2, -0.4, 1.66), 0.3, 0.1, "steel", sides=12)
    m.box((0.2, -0.4, 1.73), (0.3, 0.3, 0.04), "pulse:cyan*4", 0)
    m.halo((0, L0 - 0.3, 0.1), 2.4, "white", 0.1)
    m.halo((1.7, -0.3, -0.2), 2.2, "cyan", 0.14, "+x")
    m.pop()
    m.light((6.5, 0.1, 1.7), "white", 1.0, 4.0)
    m.pool((6.6, -0.1, 0), 2.6, "cyan", 0.16, 1.8)
    # what it broke, and what holds it up
    for y in (1.2, 4.4):
        m.box((6.7, y, 0.24), (1.9, 0.5, 0.48), "concrete_dark", 0.05)
        m.rod((7.5, y, 0.2), (7.9, y, 1.4), 0.09, "rust", 6)
    for i in range(16):
        s = m.rng.uniform(0.12, 0.38)
        x, y = m.rng.uniform(5.8, 7.9), m.rng.uniform(0.3, 1.0) if i < 7 else m.rng.uniform(5.3, 6.7)
        m.box((x, y, s * 0.3), (s, s * 0.8, s * 0.6), m.rng.choice(["concrete", "tiles_white", "rust", "brick"]), 0.02, turn=(m.rng.uniform(-25, 25), 0, m.rng.uniform(0, 90)))
    for i in range(12):   # torn sheet round the hole
        z = 0.5 + 2.9 * (i % 6) / 5
        y = 0.75 if i < 6 else 5.2
        m.box((5.65, y + m.rng.uniform(-0.1, 0.1), z), (0.55, 0.12, 0.6), m.rng.choice(["rust", "corrugated_rust", "brick"]), 0, turn=(m.rng.uniform(-25, 25), m.rng.uniform(-35, 35), 0))
    m.cable((5.4, 1.2, 5.8), (6.6, 2.4, 3.55), 0.35, 0.03, 3)
    m.cable((5.4, 5.8, 5.9), (6.9, 4.4, 3.5), 0.3, 0.03, 3)
    block(m, (5.7, 5.3, 7.8, 6.8), 0, 2.5, "corrugated_blue")
    m.box((6.75, 6.05, 2.6), (2.3, 1.7, 0.08), "corrugated_rust", 0, turn=(0, 6, 0))
    with side(m, (5.7, 5.3, 7.8, 6.8), "e"):
        windows(m, 1.5, [0.75], 0.8, 0.8)
    # roof
    flat_roof(m, up, 6.1)
    tank(m, 1.1, 5.4, 6.1, 0.65, 1.1, "paint_white")
    shed(m, 3.8, 5.2, 6.1, 2.2, 1.7, 1.6, "tiles_teal")
    solar(m, 2.0, 1.8, 6.1, 2)
    dish(m, 4.7, 1.6, 6.1, 0.55, -20)
    for x in (0.9, 1.6, 2.3):
        planter(m, x, 3.3, 6.2, 0.6)
        planter(m, x, 3.9, 6.2, 0.6)
    washing(m, (2.9, 2.6, 7.6), (5.3, 3.6, 7.6))
    for x, y in ((2.9, 2.6), (5.3, 3.6)):
        m.rod((x, y, 6.1), (x, y, 7.65), 0.035, "galv", 4)
    antenna(m, 0.5, 6.1, 6.1, 2.0)
    return done(m)


def general_store():
    m = new("general_store", 41)
    W, D = 7, 6
    body = (0.1, 1.0, 6.9, 5.85)
    block(m, body, 0, 3.2, "brick")
    up = (0.4, 0.75, 6.9, 5.6)
    block(m, up, 3.2, 6.0, "plaster_teal", parapet="corrugated_rust", lip=0.25)
    ledge(m, up, 3.25, "wood", 0.1, 0.2)
    with side(m, body, "s"):
        door(m, 3.4, "paint_red", 1.15, lamp=None)
        shop_window(m, 1.4, 2.0, 0.85, 2.3, "warm", 1.0, "corrugated")
        shop_window(m, 5.4, 2.0, 0.85, 2.3, "warm", 1.0, "corrugated_blue")
        for u in (0.25, 2.65, 4.15, 6.55):
            m.box((u, -0.05, 1.5), (0.2, 0.14, 3.0), "wood", 0.02)
    m.sign("shop_general", (3.5, 0.3, 3.5), width=4.2, power=1.7, depth=0.2)
    with side(m, body, "s"):
        awning(m, 1.5, 2.95, 2.9, 1.3, ("cloth_red", "cloth_cream"), 0.45)
        awning(m, 5.35, 2.95, 2.9, 1.3, ("tarp_green", "cloth_cream"), 0.45)
    # goods spilling out, both sides of the door
    for row, (y, z) in enumerate(((0.75, 0.62), (0.3, 0.38))):
        m.box((1.45, y, z), (2.3, 0.45, 0.06), "wood", 0)
        for x in (0.4, 2.5):
            m.box((x, y, z / 2), (0.08, 0.36, z), "wood", 0)
        x = 0.45
        while x < 2.45:
            s = m.rng.uniform(0.2, 0.36)
            kind = m.rng.random()
            if kind < 0.4:
                m.cyl((x + s / 2, y, z + 0.03 + s / 2), s / 2, s, m.rng.choice(["food", "galv", "paint_teal", "plastic_red", "brass"]), sides=8)
            elif kind < 0.75:
                m.box((x + s / 2, y, z + 0.11), (s, 0.36, 0.16), "wood", 0)
                for k in range(3):
                    m.ball((x + s * (0.25 + 0.25 * k), y - 0.05 + 0.06 * (k % 2), z + 0.22), 0.09, "food", 6, 3)
            else:
                m.box((x + s / 2, y, z + 0.03 + s / 2), (s, s, s), m.rng.choice(["plastic_yellow", "plastic_blue", "paint_white"]), 0.03, turn=12)
            x += s + 0.06
    barrel(m, 4.45, 0.45, 0, "paint_blue")
    barrel(m, 5.05, 0.65, 0, "rust")
    for x, y in ((5.65, 0.55), (6.35, 0.4), (6.0, 0.8)):
        crate(m, x, y, 0, 0.6)
    crate(m, 6.2, 0.5, 0.62, 0.45)
    for x in (4.5, 5.0, 5.5):
        m.lathe((x, 0.05, 0), [(0.2, 0), (0.25, 0.2), (0.18, 0.42), (0.07, 0.5), (0.11, 0.57)], "cloth_cream", 7, turn=(0, 0, x * 40))
    for x in (4.3, 4.6, 4.9):   # brooms and pipes leaning
        m.rod((x, 0.55, 0.1), (x + 0.15, 0.95, 2.1), 0.025, "wood", 4)
        m.box((x, 0.53, 0.16), (0.22, 0.1, 0.24), "leaf_dry", 0)
    for i, x in enumerate((0.55, 1.0, 1.5, 4.9, 5.5, 6.2)):  # hanging pans and lamps
        z = 2.05 + 0.15 * (i % 2)
        m.rod((x, -0.1, z + 0.35), (x, -0.1, z), 0.008, "black", 3)
        m.lathe((x, -0.1, z - 0.18), [(0.05, 0), (0.17, 0.05), (0.16, 0.14), (0.02, 0.18)], ["galv", "copper", "rust"][i % 3], 8)
    lantern(m, 2.75, 0.3, 2.3, "warm", 0.13)
    lantern(m, 4.1, 0.3, 2.3, "warm", 0.13)
    m.pool((3.5, 0.2, 0), 6.5, "warm", 0.2, 2.8)
    m.light((2.0, 0.1, 2.25), "warm", 1.4, 4.5)
    m.light((5.0, 0.1, 2.25), "warm", 1.4, 4.5)
    # upstairs: Bel's home
    with side(m, up, "s"):
        win(m, 1.2, 4.8, 1.2, 1.2, 0.9, cells=(2, 1), dress="shutter")
        win(m, 5.2, 4.8, 1.0, 1.1, 0.5, dress="box")
        win(m, 3.2, 4.85, 0.8, 0.9, 0.8, dress="hood")
        conduit(m, 0.2, 2.2, 5.7, 2)
        vine(m, 6.2, 3.4, 5.9, 0.3)
    with side(m, up, "e") as L:
        door(m, 1.3, "wood", 0.85, 2.0, 3.45, None)
        windows(m, 4.7, [3.5], 0.95, 1.1)
        balcony(m, 2.0, 3.45, 2.8, 0.7)
        drain(m, 0.25, 5.9)
        patch(m, 2.5, 5.4, 1.4, 0.7, "corrugated_rust")
    with side(m, up, "w") as L:
        windows(m, 4.7, [1.5, 3.4], 0.95, 1.1)
        patch(m, 2.6, 3.9, 1.8, 0.8, "corrugated_blue")
    with side(m, up, "n") as L:
        windows(m, 4.7, [1.4, 3.3, 5.2], 0.9, 1.0)
    with side(m, body, "w") as L:
        ladder(m, 3.9, 0.1, 5.9)
        for u in (0.9, 1.7, 2.5):
            crate(m, u, -0.22, 0, 0.4)
        paper(m, "poster_union", 1.7, 2.0, 0.6)
    with side(m, body, "e") as L:
        m.fan_unit((1.2, -0.42, 2.3), 0.9)
        paper(m, "graffiti_3", 3.0, 1.2, 1.6)
    with side(m, body, "n") as L:
        door(m, 1.5, "wood")
        windows(m, 1.8, [4.0, 5.4], 0.8, 0.7, dress="bars")
    # roof: washing day
    flat_roof(m, up, 6.0, "concrete_dark")
    tank(m, 5.9, 4.6, 6.0, 0.6, 1.0, "paint_red")
    shed(m, 1.9, 4.5, 6.0, 2.2, 1.6, 1.7, "corrugated_ochre", yaw=8)
    for y in (2.0, 2.9):
        washing(m, (0.7, y, 7.5), (4.6, y + 0.2, 7.5), 0.15)
        for x, yy in ((0.7, y), (4.6, y + 0.2)):
            m.rod((x, yy, 6.0), (x, yy, 7.55), 0.035, "galv", 4)
    for x in (0.8, 1.5, 2.2):
        pot(m, x, 1.1, 6.0, 0.8)
    solar(m, 5.6, 1.8, 6.0, 2, 26)
    crate(m, 4.2, 4.9, 6.0)
    crate(m, 4.3, 4.3, 6.0, 0.4)
    antenna(m, 3.6, 5.3, 6.0, 2.2, 3)
    return done(m)


def mannequin_arm(m, x, y, z, turn=0, surface="composite", bend=1):
    m.push((x, y, z), turn)
    m.cyl((0, 0, 0.04), 0.14, 0.08, "gunmetal", sides=8)
    m.rod((0, 0, 0.06), (0.04 * bend, 0, 0.5), 0.075, surface, 7, top=0.06)
    m.ball((0.04 * bend, 0, 0.53), 0.075, "steel", 7, 4)
    m.rod((0.04 * bend, 0, 0.55), (-0.1 * bend, -0.02, 0.95), 0.062, surface, 7, top=0.038)
    m.ball((-0.1 * bend, -0.02, 0.97), 0.045, "steel", 6, 3)
    m.box((-0.12 * bend, -0.02, 1.07), (0.13, 0.055, 0.14), surface, 0.02)
    for k in range(4):
        m.rod((-0.165 * bend + 0.03 * k * bend, -0.02, 1.13), (-0.18 * bend + 0.038 * k * bend, -0.03, 1.27), 0.014, surface, 4)
    m.rod((-0.06 * bend, -0.02, 1.04), (0.01 * bend, -0.04, 1.13), 0.016, surface, 4)
    m.pop()


def chrome_shop():
    m = new("chrome_shop", 51)
    W, D = 6, 6
    body = (0.1, 0.9, 5.9, 5.9)
    block(m, (0.1, 1.9, 5.9, 5.9), 0, 3.2, "panels_dark")
    block(m, (0.1, 0.55, 1.75, 1.9), 0, 3.2, "tiles_teal")
    m.box((3.85, 1.3, 0.3), (4.2, 1.5, 0.6), "panels", 0.04)
    m.box((3.85, 1.86, 1.75), (4.1, 0.08, 2.4), "paint_purple", 0)
    m.box((3.85, 1.2, 3.05), (4.2, 1.5, 0.3), "panels_dark", 0.04)
    m.box((5.82, 1.2, 1.8), (0.18, 1.4, 2.4), "panels", 0.02)
    # the window: an open lit niche with arms on stands
    for i, (x, h) in enumerate(((2.35, 0.0), (3.15, 0.25), (3.95, 0.05), (4.75, 0.3), (5.4, 0.0))):
        m.cyl((x, 1.1, 0.6 + (h + 0.1) / 2), 0.2, h + 0.1, "gunmetal", sides=8)
        m.cyl((x, 1.1, 0.6 + h + 0.11), 0.22, 0.03, "glow:%s*3" % ("magenta" if i % 2 == 0 else "cyan"), sides=10)
        m.push((x, 1.1, 0.72 + h), 0, 1.18)
        mannequin_arm(m, 0, 0, 0, -20 + 12 * i, "composite" if i != 3 else "brass", 1 if i % 2 else -1)
        m.pop()
    m.box((3.85, 0.62, 2.86), (4.1, 0.06, 0.07), "glow:magenta*4", 0)
    m.box((3.85, 0.56, 0.62), (4.1, 0.06, 0.05), "glow:cyan*3", 0)
    for x in (1.8, 3.2, 4.55, 5.88):
        m.box((x, 0.6, 1.75), (0.07, 0.07, 2.4), "gunmetal", 0)
    m.box((3.85, 0.56, 0.3), (4.25, 0.1, 0.62), "panels", 0.03)
    m.halo((3.8, 0.5, 1.7), 2.6, "magenta", 0.1)
    with side(m, (0.1, 0.55, 1.75, 1.9), "s"):
        door(m, 0.82, "panels_white", 0.95, lamp="cyan")
    m.sign("shop_chrome", (3.5, 0.34, 3.4), width=3.8, power=1.8, depth=0.2)
    m.pool((3.4, -0.1, 0), 4.6, "magenta", 0.2, 2.2)
    m.light((3.8, 0.0, 2.0), "magenta", 1.3, 4.5)
    m.light((1.0, -0.1, 2.6), "cyan", 0.8, 3.0)
    # second storey, pushed forward over the window
    two = (0.3, 0.7, 5.3, 5.7)
    block(m, two, 3.2, 6.4, "panels", 0.1)
    ledge(m, two, 3.3, "gunmetal", 0.12)
    with side(m, two, "s"):
        win(m, 1.9, 5.0, 2.8, 1.35, 0.8, cells=(4, 1), dress="sill", light="violet")
        m.box((1.9, -0.25, 5.9), (3.1, 0.5, 0.07), "composite", 0, turn=(18, 0, 0))
        patch(m, 4.2, 4.0, 1.0, 0.9, "corrugated")
        m.sign("poster_kestrel", (4.25, -0.04, 5.2), width=0.75, housing=None, power=0)
        conduit(m, 0.1, 4.0, 3.7)
    for f in ("w", "e", "n"):
        with side(m, two, f) as L:
            windows(m, 4.9, [L * 0.25, L * 0.68], 0.9, 1.2, light="warm")
            if f == "w":
                patch(m, 2.4, 3.95, 1.6, 0.8, "tarp_blue")
                drain(m, 4.7, 6.3)
            if f == "e":
                balcony(m, 2.4, 3.9, 2.6, 0.55)
            if f == "n":
                conduit(m, 0.2, L - 0.2, 5.9)
    with side(m, body, "e") as L:
        m.fan_unit((2.6, -0.42, 2.2), 0.9)
        paper(m, "graffiti_0", 3.6, 0.9, 1.4)
    with side(m, body, "w") as L:
        m.fan_unit((2.0, -0.42, 2.4), 0.8)
        paper(m, "poster_halcyon", 3.6, 1.7, 0.6)
    with side(m, body, "n") as L:
        door(m, 4.2, "rust")
        windows(m, 1.8, [1.6], 1.0, 0.8, dress="bars")
    m.sign("blade_eye", (5.6, -0.15, 5.0), height=2.9, facing=38, power=1.8, back=True)
    for z in (3.8, 6.2):
        m.rod((5.6, -0.15, z), (5.1, 0.8, z), 0.035, "gunmetal", 4)
    # third storey: set back, the surgeon's flat
    three = (0.9, 2.4, 4.6, 5.5)
    block(m, three, 6.4, 8.9, "composite", 0.25)
    ledge(m, three, 8.9, "gunmetal", 0.14, 0.2)
    with side(m, three, "s"):
        win(m, 1.3, 7.7, 1.7, 1.1, 0.95, cells=(2, 1), dress="sill", light="warm")
        m.box((2.95, -0.04, 7.35), (0.8, 0.07, 1.9), "paint_purple", 0.02)
        patch(m, 2.9, 8.5, 1.0, 0.5, "rust")
    for f in ("w", "e"):
        with side(m, three, f) as L:
            windows(m, 7.7, [L * 0.5], 1.0, 0.9)
    # the terrace and roofs
    flat_roof(m, (two[0], two[1], two[2], 2.4), 6.4, "concrete_dark")
    for y, x0, x1 in ((0.76, 0.35, 5.25),):
        for k in range(10):
            m.box((x0 + (x1 - x0) * k / 9, y, 6.85), (0.05, 0.05, 0.9), "gunmetal", 0)
        m.box(((x0 + x1) / 2, y, 7.3), (x1 - x0 + 0.06, 0.07, 0.07), "gunmetal", 0)
    m.sign("holo_face", (1.5, 1.35, 7.75), width=1.5, holo=True, power=1.6)
    m.cyl((1.5, 1.35, 6.55), 0.32, 0.3, "gunmetal", sides=12)
    m.cyl((1.5, 1.35, 6.72), 0.24, 0.04, "glow:magenta*4", sides=12)
    table(m, 3.9, 1.6, 6.42, False)
    pot(m, 5.0, 1.0, 6.42)
    string_lights(m, (0.4, 0.8, 7.35), (5.2, 2.4, 8.6), 7, 0.35, ["magenta", "cyan", "warm"])
    flat_roof(m, three, 8.9)
    dish(m, 1.7, 4.6, 8.95, 0.75, 20, 0.6)
    vent_box(m, 3.5, 3.2, 8.9)
    antenna(m, 4.1, 5.0, 8.9, 2.3)
    solar(m, 2.4, 3.0, 8.9, 2, 22)
    tank(m, 4.9, 4.9, 6.4, 0.38, 0.8, "paint_pink", 0.3)
    for x, y in ((0.55, 3.0), (0.55, 4.5)):
        vent_box(m, x, y, 6.4, 0.45, 0.6, 0.35)
    roof_cables(m, [(4.1, 5.0, 11.0), (5.2, 2.2, 7.4), (5.8, 0.9, 6.0)])
    return done(m)


def flying_car(m, at, turn):
    """A dead flyer, nose down where it landed."""
    m.push(at, turn)
    profile = [(-2.3, -0.25), (-1.7, -0.5), (1.5, -0.5), (2.35, -0.15), (2.3, 0.1), (1.0, 0.3), (-1.9, 0.38), (-2.35, 0.15)]
    m.prism(profile, 1.9, "paint_yellow", (0, -0.95, 0), axis="y")
    m.prism([(-0.9, 0.3), (0.95, 0.28), (0.35, 0.85), (-0.7, 0.88)], 1.45, "glass", (0, -0.72, 0), axis="y")
    for y in (-0.74, 0.74):
        m.rod((-0.9, y, 0.33), (-0.7, y, 0.9), 0.05, "paint_yellow", 4)
        m.rod((0.95, y, 0.3), (0.35, y, 0.87), 0.05, "paint_yellow", 4)
        m.rod((-0.15, y, 0.32), (-0.2, y, 0.89), 0.035, "gunmetal", 4)
    m.box((-0.18, 0, 0.9), (1.2, 1.55, 0.07), "paint_yellow", 0.02)
    for y in (-0.97, 0.97):
        m.box((-0.1, y, -0.08), (3.6, 0.03, 0.14), "paint_black", 0)
        for k in range(8):
            m.box((-1.2 + k * 0.28, y * 1.015, -0.08), (0.14, 0.02, 0.13), "paint_white" if k % 2 else "paint_black", 0)
    for x in (-1.55, 1.35):
        for y in (-1.2, 1.2):
            if x > 0 and y < 0:
                m.cable((x, y * 0.7, -0.2), (x + 0.4, y * 1.2, -0.6), 0.2, 0.035, 3)
                continue
            m.box((x, y * 0.85, -0.2), (0.45, 0.5, 0.16), "gunmetal", 0.03)
            m.cyl((x, y, -0.2), 0.45, 0.34, "paint_grey", sides=12)
            m.cyl((x, y, -0.02), 0.33, 0.04, "black", sides=12)
            m.box((x, y, 0.02), (0.64, 0.06, 0.03), "steel", 0, turn=35)
    for y in (-0.6, 0.6):
        m.box((-2.37, y, 0.06), (0.05, 0.4, 0.14), "pulse:red*4", 0)
        m.box((2.34, y, -0.05), (0.05, 0.34, 0.1), "paint_white", 0)
    m.halo((-2.5, -0.3, 0.06), 1.1, "red", 0.2)
    m.box((1.6, -0.3, 0.3), (1.1, 0.9, 0.06), "paint_yellow", 0, turn=(8, -38, 12))
    m.box((-0.2, 0, 1.0), (0.7, 0.28, 0.12), "glow:blue*3", 0.02)
    m.pop()


def last_shift_bar():
    m = new("last_shift_bar", 61)
    W, D = 8, 6
    body = (0.1, 0.8, 7.9, 5.9)
    block(m, body, 0, 3.0, "brick_dark")
    up = (0.1, 1.0, 7.9, 5.9)
    block(m, up, 3.0, 5.5, "plaster", parapet="brick", lip=0.3)
    ledge(m, body, 3.05, "concrete", 0.16, 0.26)
    # the way down: a deep hooded door, railings, basement lights at ankle height
    with side(m, body, "s"):
        m.box((2.3, -0.06, 1.2), (2.0, 0.1, 2.5), "black", 0)
        m.window((2.3, -0.12, 1.35), 1.2, 1.9, cells=(2, 1), lit=1.0, light="violet", frame="paint_blue")
        for s in (-1, 1):
            m.box((2.3 + s * 1.1, -0.4, 1.25), (0.35, 0.75, 2.5), "concrete_dark", 0.06, taper=0.9)
            m.box((2.3 + s * 0.88, -0.62, 1.35), (0.05, 0.05, 1.7), "glow:blue*4", 0)
        m.box((2.3, -0.45, 2.66), (2.9, 0.9, 0.35), "concrete_dark", 0.07)
        for k, z in enumerate((0.2, 0.13, 0.06)):
            m.box((2.3, -0.25 - 0.2 * k, z), (1.7, 0.2, 0.05), "steel", 0)
            m.box((2.3, -0.35 - 0.2 * k, z - 0.03), (1.7, 0.02, 0.025), "glow:violet*3", 0)
        for x in (4.3, 5.5, 6.7):
            m.box((x, -0.04, 0.55), (0.95, 0.1, 0.55), "black", 0)
            m.window((x, -0.1, 0.55), 0.8, 0.4, cells=(2, 1), lit=1.0, light="amber", frame="rust")
            for k in range(4):
                m.box((x - 0.3 + 0.2 * k, -0.2, 0.55), (0.03, 0.03, 0.58), "rust", 0)
            m.pool((x, -0.6, 0), 1.3, "amber", 0.2)
        win(m, 4.6, 1.9, 1.0, 0.75, 0.9, cells=(2, 1), dress="hood")
        paper(m, "poster_halcyon", 5.75, 1.75, 0.55)
        paper(m, "poster_volt", 6.4, 1.8, 0.55)
        paper(m, "poster_missing", 7.05, 1.7, 0.55)
        paper(m, "graffiti_2", 0.65, 1.3, 0.85)
        vine(m, 7.6, 0.2, 4.2, 0.25)
    m.sign("shop_bar", (3.0, 0.3, 3.35), width=4.2, power=1.8, depth=0.22)
    m.pool((2.4, -0.3, 0), 4.0, "violet", 0.25, 2.4)
    m.light((2.4, -0.2, 2.1), "violet", 1.6, 4.5)
    m.light((5.6, -0.3, 1.0), "amber", 0.9, 3.5)
    barrel(m, 7.3, 0.25, 0, "rust", 1.0, 0.28)
    m.cyl((7.3, 0.25, 1.03), 0.4, 0.06, "wood", sides=10)
    m.cyl((7.2, 0.2, 1.13), 0.045, 0.14, "plastic_yellow", sides=6)
    for x in (6.5,):
        m.cyl((x, 0.15, 0.55), 0.18, 0.08, "cloth_red", sides=8)
        m.rod((x, 0.15, 0), (x, 0.15, 0.55), 0.035, "gunmetal", 4)
    with side(m, up, "s"):
        windows(m, 4.3, [1.0, 2.5, 6.6], 0.9, 1.1, 0.7)
        win(m, 4.6, 4.3, 1.5, 1.1, 0.3, cells=(2, 1), dress="board")
        conduit(m, 0.1, 6.0, 5.15)
    for f in ("e", "w"):
        with side(m, up, f) as L:
            windows(m, 4.3, [1.2, 3.6], 0.9, 1.0)
            drain(m, L - 0.25, 5.4)
            patch(m, 2.4, 4.6, 1.0, 0.8, "corrugated_rust")
        with side(m, body, f) as L:
            if f == "e":
                door(m, 3.6, "paint_blue", lamp="violet")
                for u in (1.0, 1.6):
                    barrel(m, u, -0.2, 0, None, 0.8, 0.2)
            else:
                m.fan_unit((1.6, -0.42, 2.2), 1.0)
                paper(m, "graffiti_0", 3.4, 1.2, 1.8)
    with side(m, up, "n"):
        windows(m, 4.3, [1.5, 4.0, 6.2], 0.9, 1.0)
    with side(m, body, "n"):
        for u in (1.5, 2.6):
            m.fan_unit((u, -0.45, 2.0), 0.9)
        conduit(m, 3.2, 7.6, 2.4)
        windows(m, 1.5, [5.6], 1.0, 0.7, dress="bars")
    # roof: the thing that fell on it, and people who never moved it
    flat_roof(m, up, 5.5)
    flying_car(m, (4.9, 3.4, 6.15), (-12, 19, -14))
    for i in range(26):
        a, rr = m.rng.uniform(0, math.tau), m.rng.uniform(1.3, 2.3)
        x, y = 5.7 + math.cos(a) * rr * 0.9, 3.3 + math.sin(a) * rr
        x, y = min(max(x, 0.5), 7.6), min(max(y, 1.4), 5.6)
        s = m.rng.uniform(0.15, 0.5)
        m.box((x, y, 5.55 + s * 0.2), (s, s * 0.7, s * 0.3), m.rng.choice(["concrete", "brick", "rust", "corrugated_rust", "wood"]), 0.02,
              turn=(m.rng.uniform(-30, 30), m.rng.uniform(-30, 30), m.rng.uniform(0, 180)))
    for k in range(3):
        m.halo((6.8 + k * 0.25, 3.0 + k * 0.1, 6.7 + k * 0.55), 1.1 + k * 0.3, "white", 0.06)
    for x, y in ((3.4, 2.1), (6.9, 2.4)):
        m.rod((x, y, 5.5), (x + 0.1, y + 0.1, 6.0), 0.07, "wood", 6)
    tank(m, 1.0, 5.0, 5.5, 0.6, 1.0, "galv")
    table(m, 1.3, 2.2, 5.52)
    string_lights(m, (0.2, 1.1, 7.4), (3.6, 1.2, 7.0), 6, 0.25, ["amber", "blue", "amber"])
    string_lights(m, (0.2, 1.1, 7.4), (1.2, 4.8, 7.6), 6, 0.25)
    m.rod((0.2, 1.1, 5.5), (0.2, 1.1, 7.45), 0.04, "galv", 4)
    m.rod((3.6, 1.2, 5.5), (3.6, 1.2, 7.05), 0.04, "galv", 4)
    chimney(m, 2.6, 5.3, 5.5, 1.2, 0.17)
    antenna(m, 7.4, 5.4, 5.5, 2.4)
    crate(m, 0.6, 3.3, 5.5)
    cat(m, 2.0, 1.15, 5.8, -90)
    return done(m)


def porthole(m, u, z, r, lit, light="warm", y=-0.4, rim="composite"):
    """A round capsule window: an n-gon of the window glass in a ring."""
    n = 10
    ox, oz = m.rng.randrange(0, 60), m.rng.randrange(0, 60)
    ring = [(math.cos((k + 0.5) * math.tau / n), math.sin((k + 0.5) * math.tau / n)) for k in range(n)]
    m.face([(u + r * c, y, z + r * s) for c, s in ring], nk.linear(nk.LIGHTS[light]), None, True, "nk_window",
           [(ox + 0.5 + 0.5 * c, oz + 0.5 + 0.5 * s) for c, s in ring])
    m._window_lit_all(n, lit)
    for k in range(n):
        c, s = ring[k]
        c2, s2 = ring[(k + 1) % n]
        m.rod((u + r * c, y - 0.02, z + r * s), (u + r * c2, y - 0.02, z + r * s2), 0.07, rim, 4, cap=False)


def _window_lit_all(m, n, lit):
    part = m.parts["nk_window"]
    for i in range(-n, 0):
        part["c"][i] = (*part["c"][i][:3], max(lit, 0.004))


nk.Model._window_lit_all = _window_lit_all


def capsule_hotel():
    m = new("capsule_hotel", 71)
    W, D = 10, 6
    core = (0, 1.0, 8.5, 5.8)
    block(m, (0, 0.6, 8.5, 5.8), 0, 3.0, "concrete_dark")
    block(m, core, 3.0, 12.2, "panels", 0.1, parapet="gunmetal", lip=0.35)
    ledge(m, core, 3.1, "gunmetal", 0.3, 0.25)
    hexa = [(-0.95, 0), (-0.55, -0.72), (0.55, -0.72), (0.95, 0), (0.55, 0.72), (-0.55, 0.72)]
    shells = ["composite", "composite", "paint_orange", "composite", "paint_teal", "panels_white", "paint_grey"]
    with side(m, core, "s"):
        for row in range(5):
            z = 4.0 + row * 1.67
            us = [1.05, 3.15, 5.25, 7.35] if row % 2 == 0 else [2.1, 4.2, 6.3]
            for u in us:
                s = m.rng.choice(shells)
                d = m.rng.uniform(0.34, 0.5)
                m.prism(hexa, d, s, (u, -d, z), axis="y")
                porthole(m, u, z, 0.5, 1.0 if m.rng.random() < 0.55 else 0.0, m.rng.choice(["warm", "warm", "warm", "amber", "cyan"]), -d - 0.01,
                         "gunmetal")
                m.box((u + 0.68, -d - 0.02, z), (0.07, 0.03, 0.14), m.rng.choice(["glow:green*3", "glow:red*3", "glow:green*3"]), 0)
            if row % 2:
                for u in (0.5, 8.0):
                    m.fan_unit((u, -0.35, z - 0.1), 0.65)
    with side(m, core, "n") as L:
        for row in range(5):
            z = 4.0 + row * 1.67
            for u in (1.3, 3.3, 5.3, 7.2):
                m.box((u, -0.1, z), (1.3, 0.2, 1.2), m.rng.choice(["composite", "panels_white", "panels", "paint_grey"]), 0.1)
                porthole(m, u, z, 0.38, 1.0 if m.rng.random() < 0.4 else 0.0, "warm", -0.21, "gunmetal")
        drain(m, 0.3, 12.0)
        drain(m, 8.2, 12.0, "rust")
    with side(m, core, "w") as L:
        for row in range(4):
            z = 4.4 + row * 1.9
            for u in (1.2, 3.4):
                m.box((u, -0.12, z), (1.35, 0.24, 1.25), m.rng.choice(["composite", "panels_white", "paint_orange"]), 0.12)
                porthole(m, u, z, 0.4, 1.0 if m.rng.random() < 0.5 else 0.0, "warm", -0.25, "gunmetal")
        conduit(m, 0.2, L - 0.2, 11.6)
    # ground floor lobby
    with side(m, (0, 0.6, 8.5, 5.8), "s"):
        shop_window(m, 2.4, 3.0, 0.7, 2.4, "warm", 0.9, "paint_orange")
        door(m, 4.9, "panels_white", 1.3, lamp=None)
        m.sign("screen_boot", (6.15, -0.07, 1.6), width=0.7, power=1.4)
        m.box((7.4, -0.3, 1.0), (1.2, 0.55, 2.0), "paint_blue", 0.05)
        m.sign("shop_charge", (7.4, -0.57, 1.82), width=1.0, housing=None, power=1.4)
        for k in range(3):
            m.box((7.4, -0.585, 0.7 + 0.3 * k), (0.9, 0.02, 0.07), "glow:cyan*2", 0)
        paper(m, "poster_halcyon", 0.45, 1.6, 0.6)
    m.sign("shop_rooms", (3.6, -0.1, 3.05), width=3.8, power=1.8, depth=0.2)
    m.box((3.6, -0.15, 2.68), (5.4, 1.35, 0.1), "gunmetal", 0.03, turn=(6, 0, 0))
    m.box((3.6, -0.8, 2.56), (5.2, 0.05, 0.06), "glow:magenta*3", 0)
    m.pool((3.8, -0.3, 0), 6, "warm", 0.2, 2.6)
    m.light((2.4, -0.3, 2.2), "warm", 1.4, 4.5)
    m.light((5.0, -0.5, 2.4), "magenta", 0.9, 4.0)
    for f in ("w", "n"):
        with side(m, (0, 0.6, 8.5, 5.8), f) as L:
            windows(m, 1.7, [L * 0.3, L * 0.7], 1.0, 0.8, dress="bars")
            paper(m, "graffiti_1" if f == "w" else "graffiti_3", L * 0.5, 0.8, 1.3)
    # the blade and the outside stair
    m.sign("blade_hotel", (-0.1, -0.25, 7.2), height=5.0, facing=38, power=1.8, back=True)
    for z in (5.2, 9.2):
        m.rod((-0.1, -0.25, z), (0.3, 1.1, z), 0.05, "gunmetal", 4)
    with side(m, (8.5, 1.0, 8.5, 5.8), "e") as L:
        for i in range(4):
            z0, z1 = i * 3.0, (i + 1) * 3.0
            a, b = (0.3, 3.6) if i % 2 == 0 else (4.4, 1.1)
            stair(m, a, b, z0, z1, 1.2, 0.0, "rust", "gunmetal", True)
            win(m, 0.55 if i % 2 else 4.2, z1 + 1.1, 0.7, 0.9, 0.5, dress="sill") if i < 3 else None
    for y in (1.0, 5.7):
        m.box((9.85, y, 6.0), (0.12, 0.12, 12.0), "rust", 0)
    with side(m, core, "e"):
        for z in (4.5, 7.5, 10.5):
            m.box((2.4, -0.04, z - 0.4), (0.85, 0.06, 1.7), m.rng.choice(["paint_orange", "paint_teal", "paint_red"]), 0)
    # roof
    flat_roof(m, core, 12.2)
    tank(m, 1.2, 4.6, 12.2, 0.8, 1.3, "paint_white")
    tank(m, 3.1, 4.9, 12.2, 0.55, 0.9, "rust")
    for x, y in ((4.8, 4.7), (6.0, 4.7), (7.2, 4.7)):
        vent_box(m, x, y, 12.2, 0.8, 0.7, 0.55)
    solar(m, 2.0, 1.9, 12.2, 3, 25)
    shed(m, 6.7, 2.4, 12.2, 2.4, 1.7, 1.7, "corrugated_blue")
    washing(m, (3.6, 2.6, 13.8), (5.4, 3.6, 13.8))
    for x, y in ((3.6, 2.6), (5.4, 3.6)):
        m.rod((x, y, 12.2), (x, y, 13.85), 0.035, "galv", 4)
    dish(m, 4.4, 1.7, 12.2, 0.5, -15)
    antenna(m, 8.0, 5.3, 12.2, 2.8)
    roof_cables(m, [(8.0, 5.3, 14.8), (3.6, 2.6, 13.9), (0.2, 1.2, 12.6)])
    return done(m)


def container(m, at, yaw, L, D=2.4, H=2.75, paint="corrugated_blue", trim="rust", ends=True):
    """A shipping container about its own floor centre, long on x. Returns its block for `side`."""
    m.push(at, yaw)
    b = (-L / 2, -D / 2, L / 2, D / 2)
    m.box((0, 0, H / 2), (L - 0.06, D - 0.06, H), paint, 0.02)
    for x in (-L / 2, L / 2):
        for y in (-D / 2, D / 2):
            m.box((x, y, H / 2), (0.14, 0.14, H), trim, 0)
    for y in (-D / 2, D / 2):
        for z in (0.07, H - 0.07):
            m.box((0, y, z), (L, 0.14, 0.14), trim, 0)
    for x in (-L / 2, L / 2):
        for z in (0.07, H - 0.07):
            m.box((x, 0, z), (0.14, D, 0.14), trim, 0)
    for k in range(int(L / 1.1)):
        m.box((-L / 2 + 0.55 + k * 1.1, 0, H + 0.015), (0.12, D - 0.2, 0.03), trim, 0)
    if ends:
        for s in (-1, 1):
            x = s * (L / 2 + 0.04)
            for y in (-0.75, -0.3, 0.3, 0.75):
                m.rod((x, y * D / 2.4, 0.2), (x, y * D / 2.4, H - 0.2), 0.03, "galv", 4)
            for y in (-0.5, 0.5):
                m.box((x, y, 1.1), (0.05, 0.3, 0.05), "galv", 0)
    m.pop()
    return b


@contextmanager
def on_container(m, at, yaw, b, face):
    m.push(at, yaw)
    with side(m, b, face) as L:
        yield L
    m.pop()


def home_front(m, at, yaw, b, face, z, items):
    """Dress one face of a container: items of ("win", u, w), ("door", u), ("paper", name, u, w), ("ac", u), ("patch", u).
    `at` already lifts the frame to the box's floor, so everything here is measured from that floor."""
    z = 0
    with on_container(m, at, yaw, b, face):
        for it in items:
            if it[0] == "win":
                win(m, it[1], z + 1.55, it[2], 1.05, 0.75, cells=(max(1, int(it[2] / 0.6)), 1),
                    dress=m.rng.choice(["sill", "hood", "shutter", "box", "hood", "bars"]))
            elif it[0] == "door":
                door(m, it[1], m.rng.choice(["wood", "paint_red", "paint_white", "paint_yellow"]), 0.9, 2.1, z + 0.02, "amber")
            elif it[0] == "paper":
                m.sign(it[1], (it[2], -0.09, z + 1.4), width=it[3], housing=None, power=0)
            elif it[0] == "ac":
                m.fan_unit((it[1], -0.42, z + 1.6), 0.75)
            elif it[0] == "patch":
                patch(m, it[1], z + 1.4, 1.1, 1.0, m.rng.choice(["corrugated_rust", "tarp_blue", "corrugated", "wood"]))


def stack_homes_a():
    m = new("stack_homes_a", 81)
    # ground: two side by side; above: one across them; top: a small one, turned
    g1, g2 = (3.0, 2.2, 0), (2.75, 4.65, 0)
    b1 = container(m, g1, 0, 5.8, 2.4, 2.75, "box_orange")
    b2 = container(m, g2, 0, 5.2, 2.4, 2.75, "box_teal")
    home_front(m, g1, 0, b1, "s", 0, [("door", 1.2), ("win", 3.3, 1.5), ("paper", "poster_moss", 5.0, 0.6)])
    home_front(m, g1, 0, b1, "e", 0, [("win", 1.2, 0.9)])
    home_front(m, g2, 0, b2, "w", 0, [("ac", 1.2)])
    home_front(m, g2, 0, b2, "n", 0, [("win", 1.4, 0.9), ("door", 3.6), ("paper", "graffiti_0", 2.4, 1.2)])
    up = (1.65, 3.1, 2.8)
    bu = container(m, up, 87, 5.4, 2.6, 2.75, "box_blue")
    home_front(m, up, 87, bu, "s", 2.8, [("win", 1.3, 0.9), ("win", 3.8, 1.4), ("patch", 2.5)])
    home_front(m, up, 87, bu, "e", 2.8, [("win", 1.3, 1.0)])
    home_front(m, up, 87, bu, "w", 2.8, [("door", 0.75), ("win", 1.95, 0.8)])   # the short end that faces the street
    home_front(m, up, 87, bu, "n", 2.8, [("win", 1.3, 1.2), ("ac", 3.0), ("paper", "graffiti_2", 4.3, 1.2)])
    top = (2.6, 4.0, 5.6)
    bt = container(m, top, -6, 4.4, 2.3, 2.6, "box_yellow")
    home_front(m, top, -6, bt, "s", 5.6, [("door", 0.8), ("win", 2.6, 1.6)])
    home_front(m, top, -6, bt, "e", 5.6, [("win", 1.15, 0.8)])
    home_front(m, top, -6, bt, "w", 5.6, [("patch", 1.1)])
    home_front(m, top, -6, bt, "n", 5.6, [("win", 2.2, 1.2)])
    # terrace on the right over the ground pair, stair up the front
    flat_roof(m, (3.1, 1.1, 5.8, 5.8), 2.78, "rust")
    with side(m, (3.0, 1.0, 5.9, 5.9), "s"):
        stair(m, 2.8, 0.55, 0, 2.85, 0.85, 0.0, "rust", "paint_yellow", False)
    m.box((3.3, 0.6, 2.8), (0.9, 1.0, 0.1), "rust", 0)
    for x in (3.9, 4.55, 5.2, 5.85):
        m.box((x, 1.05, 3.33), (0.05, 0.05, 1.05), "paint_yellow", 0)
    m.box((4.85, 1.05, 3.85), (2.05, 0.06, 0.06), "paint_yellow", 0)
    for k in range(7):
        m.box((5.9, 1.05 + k * 0.78, 3.33), (0.05, 0.05, 1.05), "paint_yellow", 0)
    m.box((5.9, 3.4, 3.85), (0.06, 4.8, 0.06), "paint_yellow", 0)
    table(m, 4.7, 2.3, 2.8)
    pot(m, 5.45, 1.5, 2.8)
    pot(m, 5.4, 5.3, 2.8, 1.2)
    washing(m, (3.3, 4.9, 4.6), (5.8, 4.6, 4.6))
    m.rod((5.8, 4.6, 2.8), (5.8, 4.6, 4.65), 0.035, "galv", 4)
    string_lights(m, (3.2, 1.5, 5.3), (5.85, 1.1, 4.6), 5, 0.2)
    m.rod((5.85, 1.1, 3.8), (5.85, 1.1, 4.65), 0.03, "galv", 4)
    # the front left: the upper box's balcony, over the door
    m.box((1.55, 0.25, 2.82), (2.5, 0.75, 0.12), "wood", 0.02)
    with side(m, (0.3, 0.62, 2.8, 0.62), "s"):
        balcony(m, 1.25, 2.82, 2.5, 0.75)
    # roofs
    m.push(top, -6)
    flat_roof(m, (-2.2, -1.15, 2.2, 1.15), 2.6, "corrugated_rust")
    tank(m, 1.4, 0.3, 2.62, 0.55, 0.85, "plastic_blue")
    solar(m, -0.8, 0.0, 2.6, 2, 28)
    antenna(m, 0.35, 0.8, 2.6, 2.0, 3)
    m.pop()
    m.push(up, 87)
    dish(m, -1.9, 0.3, 2.78, 0.55, 90)
    vent_box(m, -2.0, -0.6, 2.78, 0.7, 0.6, 0.35)
    m.pop()
    crate(m, 0.8, 1.0, 5.55, 0.45)
    pot(m, 1.6, 0.9, 5.55)
    m.cable((5.0, 5.0, 8.4), (5.9, 1.0, 4.6), 0.4, 0.025, 3)
    m.pool((2.0, 0.3, 0), 3.0, "amber", 0.2, 1.6)
    barrel(m, 0.6, 0.65, 0)
    crate(m, 5.55, 0.55, 0, 0.6)
    return done(m)


def stack_homes_b():
    m = new("stack_homes_b", 91)
    # a tall crooked tower: five short boxes, each thrown a different way
    levels = [((3.0, 3.4, 0.0), 0, 5.0, 3.6, "box_blue"), ((2.6, 3.7, 2.8), 90, 4.6, 3.0, "box_white"),
              ((3.3, 3.1, 5.6), 6, 4.8, 2.6, "box_green"), ((2.3, 3.4, 8.4), 82, 4.4, 2.5, "box_red"),
              ((3.1, 3.6, 11.2), -10, 3.4, 2.4, "box_yellow")]
    boxes = []
    for at, yaw, L, D, paint in levels:
        boxes.append((at, yaw, container(m, at, yaw, L, D, 2.75, paint, "rust" if paint != "box_white" else "paint_grey")))
    a, y, b = boxes[0]
    home_front(m, a, y, b, "s", 0, [("win", 1.2, 1.3), ("door", 3.3), ("paper", "poster_tidewell", 4.4, 0.55)])
    home_front(m, a, y, b, "e", 0, [("win", 1.8, 1.0)])
    home_front(m, a, y, b, "w", 0, [("ac", 1.0), ("paper", "graffiti_3", 2.4, 1.3)])
    home_front(m, a, y, b, "n", 0, [("win", 1.5, 1.0), ("patch", 3.5)])
    for i, (a, y, b) in enumerate(boxes[1:], 1):
        front = "w" if y > 45 else "s"   # a box turned a quarter shows the street its west end
        others = [f for f in "senw" if f != front]
        L = (b[2] - b[0]) if front == "s" else (b[3] - b[1])
        home_front(m, a, y, b, front, a[2], [("win", L * 0.3, 1.1), ("door", L * 0.74)] if i != 2 else [("win", L * 0.35, 1.9), ("ac", L * 0.82)])
        for f in others:
            L = (b[2] - b[0]) if f in "sn" else (b[3] - b[1])
            home_front(m, a, y, b, f, a[2], [("win", L * 0.35, 0.9), m.rng.choice([("patch", L * 0.75), ("ac", L * 0.75), ("paper", "graffiti_1", L * 0.7, 1.1)])])
    # balconies on the front and ladders between
    with side(m, (0.4, 1.3, 4.2, 1.3), "s"):
        balcony(m, 1.6, 2.85, 2.6, 0.85)
        ladder(m, 3.3, 0.0, 3.8, -0.75)
    with side(m, (0.9, 1.5, 5.7, 1.75), "s"):
        balcony(m, 3.4, 5.6, 2.5, 0.8, cloth=False)
    with side(m, (0.8, 1.2, 3.8, 1.2), "s"):
        balcony(m, 1.4, 8.45, 2.4, 0.8)
    with side(m, (1.4, 2.0, 4.8, 2.0), "s"):
        balcony(m, 2.4, 11.2, 2.4, 0.7, plants=True, cloth=False)
    ladder(m, 5.5, 5.6, 11.2, 2.6)
    for z, x in ((5.6, 5.5), (8.4, 4.9)):
        m.box((x, 2.4, z), (1.0, 0.8, 0.08), "rust", 0)
    ladder(m, 0.9, 8.4, 11.3, 1.55)
    # props that keep it standing
    for x0, y0, x1, y1, z in ((5.7, 1.0, 5.4, 2.0, 5.6), (0.2, 0.9, 0.8, 1.8, 8.4)):
        m.rod((x0, y0, 0), (x1, y1, z), 0.09, "rust", 6)
        m.box((x0, y0, 0.08), (0.45, 0.45, 0.16), "concrete", 0.02)
    # roof
    m.push((3.1, 3.6, 13.95), -10)
    flat_roof(m, (-1.7, -1.2, 1.7, 1.2), 0, "rust")
    tank(m, -0.8, 0.2, 0, 0.55, 0.9, "paint_teal", 0.5)
    dish(m, 0.9, -0.3, 0, 0.55, 15)
    antenna(m, 0.9, 0.7, 0, 2.2)
    m.pop()
    # lower shelf roofs
    solar(m, 3.9, 5.0, 8.4, 1, 28, 6)
    pot(m, 5.0, 3.5, 8.4)
    pot(m, 4.8, 2.4, 2.85)
    table(m, 4.9, 4.1, 2.8, False)
    vent_box(m, 1.0, 5.3, 11.2, 0.7, 0.6, 0.4)
    washing(m, (4.6, 5.0, 4.8), (4.9, 2.0, 4.8))
    for x, y in ((4.6, 5.0), (4.9, 2.0)):
        m.rod((x, y, 2.75), (x, y, 4.85), 0.035, "galv", 4)
    string_lights(m, (5.6, 1.6, 8.3), (0.6, 1.0, 6.4), 7, 0.45, ["warm", "amber"])
    m.cable((3.2, 4.0, 14.5), (5.8, 5.8, 3.0), 0.8, 0.03, 3)
    m.pool((3.5, 0.6, 0), 3.0, "amber", 0.22, 1.6)
    barrel(m, 0.5, 0.9, 0)
    crate(m, 1.2, 0.7, 0, 0.55)
    return done(m)


def stack_homes_c():
    m = new("stack_homes_c", 101)
    # a U of boxes round a little court on the ground, bridged above
    a1, a2 = (1.3, 3.0, 0), (4.75, 3.4, 0)
    b1 = container(m, a1, 90, 5.6, 2.4, 2.75, "box_teal", "gunmetal")
    b2 = container(m, a2, 90, 4.8, 2.4, 2.75, "box_red")
    home_front(m, a1, 90, b1, "s", 0, [("win", 1.5, 1.2), ("paper", "poster_union", 3.0, 0.6), ("door", 4.4)])
    home_front(m, a1, 90, b1, "e", 0, [("win", 1.2, 1.1)])
    home_front(m, a1, 90, b1, "n", 0, [("win", 2.0, 1.0), ("ac", 4.0), ("paper", "graffiti_1", 3.0, 1.3)])
    home_front(m, a1, 90, b1, "w", 0, [("win", 1.2, 0.8)])
    home_front(m, a2, 90, b2, "s", 0, [("win", 1.3, 0.9), ("door", 3.2)])
    home_front(m, a2, 90, b2, "w", 0, [("door", 1.2)])
    home_front(m, a2, 90, b2, "n", 0, [("win", 2.4, 1.4)])
    home_front(m, a2, 90, b2, "e", 0, [("patch", 1.2)])
    # the court
    m.box((3.0, 2.4, 0.04), (1.1, 3.6, 0.08), "wood", 0)
    table(m, 3.0, 2.0, 0.08, False)
    pot(m, 2.75, 4.9, 0, 1.3)
    pot(m, 3.35, 5.3, 0)
    for k in range(3):
        lantern(m, 2.8 + 0.25 * k, 1.4 + 1.1 * k, 2.25, "amber", 0.11, glow=0.2)
    m.pool((3.0, 1.6, 0.1), 2.6, "amber", 0.3, 3.0)
    # the bridge box across the top, hanging out in front
    u = (3.2, 2.4, 2.8)
    bu = container(m, u, -4, 5.6, 2.5, 2.75, "box_yellow")
    home_front(m, u, -4, bu, "s", 2.8, [("win", 1.3, 1.6), ("door", 3.0), ("win", 4.6, 0.9)])
    home_front(m, u, -4, bu, "w", 2.8, [("win", 1.2, 0.9)])
    home_front(m, u, -4, bu, "e", 2.8, [("ac", 1.2)])
    home_front(m, u, -4, bu, "n", 2.8, [("win", 1.4, 1.2), ("patch", 3.8)])
    with side(m, (0.4, 1.1, 5.9, 0.9), "s"):
        balcony(m, 2.9, 2.85, 2.8, 0.8, cloth=False)
    back = (4.6, 4.6, 2.8)
    bk = container(m, back, 90, 2.8, 2.4, 2.6, "box_white")
    home_front(m, back, 90, bk, "s", 2.8, [("win", 1.2, 0.8)])
    home_front(m, back, 90, bk, "n", 2.8, [("win", 1.2, 1.0)])
    home_front(m, back, 90, bk, "e", 2.8, [("patch", 1.4)])
    # stair up the back left to the big terrace
    flat_roof(m, (0.15, 3.8, 3.3, 5.75), 2.78, "wood")
    ladder(m, 2.95, 0.0, 3.6, 5.0)
    # terrace garden
    for x in (0.5, 1.25, 2.0):
        planter(m, x, 5.4, 2.9, 0.65, "wood")
        m.rod((x, 5.4, 2.9), (x, 5.4, 3.7), 0.015, "wood", 3)
    table(m, 1.3, 4.5, 2.8)
    tank(m, 2.7, 5.2, 2.8, 0.4, 0.7, "galv", 0.3)
    washing(m, (0.25, 3.9, 4.6), (3.2, 4.1, 4.6))
    m.rod((0.25, 3.9, 2.8), (0.25, 3.9, 4.65), 0.035, "galv", 4)
    # top: a lean-to loft and the sign of who lives here
    shed(m, 1.9, 2.4, 5.55, 2.3, 2.0, 1.9, "corrugated_blue", yaw=-12)
    m.push(u, -4)
    flat_roof(m, (0.4, -1.2, 2.75, 1.2), 2.76, "corrugated_rust")
    solar(m, 1.6, 0.1, 2.76, 2, 25)
    m.pop()
    dish(m, 4.9, 4.9, 5.4, 0.65, -25)
    antenna(m, 4.2, 4.1, 5.4, 2.6)
    vent_box(m, 4.8, 3.9, 5.4, 0.6, 0.5, 0.35)
    m.push((4.4, 1.55, 5.6), -4)
    m.box((0, 0, 0.55), (0.06, 0.06, 1.1), "gunmetal", 0)
    m.sign("holo_lotus", (0, -0.1, 1.25), width=0.9, holo=True, power=1.2)
    m.pop()
    m.cable((4.2, 4.1, 8.0), (0.3, 0.4, 4.0), 0.6, 0.025, 3)
    m.pool((1.4, -0.1, 0), 2.6, "amber", 0.2, 1.4)
    return done(m)


def fire_escape(m, u, floors, z0=3.2, w=2.4, d=1.0, step=3.2):
    """Iron landings and zigzag flights down a front (wall frame)."""
    for i in range(floors):
        z = z0 + i * step
        m.box((u, -d / 2, z), (w, d, 0.07), "rust", 0)
        m.box((u, -d + 0.03, z + 0.95), (w, 0.05, 0.05), "gunmetal", 0)
        for k in range(6):
            m.box((u - w / 2 + 0.02 + (w - 0.04) * k / 5, -d + 0.03, z + 0.48), (0.035, 0.035, 0.95), "gunmetal", 0)
        for s in (-1, 1):
            m.rod((u + s * (w / 2 - 0.1), 0, z - 0.6), (u + s * (w / 2 - 0.1), -d * 0.8, z), 0.035, "rust", 4)
        if i < floors - 1:
            a, b = (-1, 1) if i % 2 == 0 else (1, -1)
            n = 10
            for k in range(n):
                t = (k + 0.5) / n
                m.box((u + (a + (b - a) * t) * (w / 2 - 0.3), -d / 2, z + step * t), (0.26, d * 0.6, 0.04), "rust", 0)
            m.rod((u + a * (w / 2 - 0.3), -d * 0.8, z + 0.95), (u + b * (w / 2 - 0.3), -d * 0.8, z + step + 0.95), 0.025, "gunmetal", 4)
            m.rod((u + a * (w / 2 - 0.3), -d * 0.8, z), (u + b * (w / 2 - 0.3), -d * 0.8, z + step), 0.035, "gunmetal", 4)
        if i % 2:
            pot(m, u + w / 2 - 0.3, -d + 0.3, z + 0.03, 0.7)
        else:
            crate(m, u - w / 2 + 0.3, -d + 0.35, z + 0.03, 0.36)
    ladder(m, u - w / 2 + 0.35, 1.9, z0, -d + 0.05)


def flats(m, us, z, w=1.0, h=1.35, lit=0.5, odds=0.16):
    """A tenement floor: a window a position, some of them now something else."""
    for u in us:
        r = m.rng.random()
        if r < odds * 0.45:
            patch(m, u, z, w * 1.15, h * 1.05, m.rng.choice(["corrugated_rust", "corrugated_blue", "corrugated", "corrugated_ochre"]))
        elif r < odds * 0.75:
            m.box((u, -0.03, z), (w, 0.04, h), "black", 0)
            m.quad((u - w / 2 - 0.05, -0.12, z - h * 0.55), (u + w * 0.4, -0.1, z - h * 0.3), (u + w / 2, -0.07, z + h / 2), (u - w / 2, -0.07, z + h / 2),
                   m.rng.choice(["tarp_blue", "tarp_green", "tarp_orange"]), True)
        else:
            win(m, u, z, w, h, lit, cells=(2, 2) if w > 0.9 else (1, 2),
                dress=m.rng.choice(["sill", "sill", "sill", "hood", "ac", "box", "sill", "shutter", "bars"]))


def tenement_a():
    m = new("tenement_a", 111)
    W, D = 10, 7
    low = (0, 0.85, 10, 6.85)
    block(m, low, 0, 12.8, "concrete", 0.08, parapet="concrete_dark", lip=0.4)
    for z in (3.2, 6.4, 9.6, 12.8):
        ledge(m, low, z, "concrete_dark", 0.12, 0.2)
    for x in (0.12, 5.55, 9.88):
        m.box((x, 0.82, 6.4), (0.3, 0.16, 12.8), "concrete_dark", 0.03)
    top = (3.6, 1.6, 10, 6.85)
    block(m, top, 12.8, 16.0, "plaster", 0.06, parapet="corrugated_rust", lip=0.3)
    with side(m, low, "s"):
        # ground floor: shutters, a shop, the stair door
        for u, w, s in ((1.5, 2.2, "corrugated_blue"), (8.3, 2.4, "corrugated_rust")):
            m.box((u, -0.06, 1.3), (w, 0.1, 2.3), s, 0)
            m.box((u, -0.12, 2.6), (w + 0.15, 0.25, 0.3), "rust", 0.02)
        paper(m, "graffiti_0", 1.5, 1.1, 1.8)
        paper(m, "poster_volt", 7.55, 1.7, 0.6)
        paper(m, "poster_volt", 8.2, 1.65, 0.6)
        paper(m, "poster_missing", 8.95, 1.75, 0.6)
        door(m, 3.4, "paint_red", 1.2, lamp="amber")
        shop_window(m, 5.9, 2.2, 0.8, 2.35, "amber", 0.9, "paint_teal")
        awning(m, 5.9, 3.05, 2.6, 1.1, ("tarp_orange", "cloth_cream"), 0.35)
        for z in (4.75, 7.95, 11.15):
            flats(m, [0.95, 2.25, 3.75, 4.85], z, 0.85)
            flats(m, [6.45, 7.75, 9.1], z, 1.0)
        fire_escape(m, 7.55, 4, 3.3, 2.7, 1.0)
        balcony(m, 1.6, 6.55, 2.3, 0.8)
        balcony(m, 4.3, 9.75, 2.0, 0.75)
        conduit(m, 0.3, 5.3, 3.55)
        drain(m, 5.6, 12.6, "rust", 0, -0.22)
        for u, z, w, h, s in ((2.9, 6.0, 1.4, 0.7, "brick"), (0.8, 12.1, 1.3, 0.9, "corrugated_rust"), (4.6, 7.0, 0.9, 1.5, "plaster"), (6.6, 9.4, 1.6, 0.6, "tarp_blue")):
            patch(m, u, z, w, h, s)
    with side(m, top, "s"):
        flats(m, [1.0, 2.6, 4.3, 5.6], 14.35, 0.9, 1.3, 0.7, 0.1)
    for f in ("e", "w"):
        with side(m, low, f) as L:
            for z in (1.7, 4.8, 8.0, 11.2):
                flats(m, [1.1, 3.0, 4.9], z, 0.85, 1.2, 0.45, 0.25)
            drain(m, L - 0.25, 12.6)
            conduit(m, 0.3, L - 0.4, 6.0 if f == "e" else 9.2)
            patch(m, 2.1, 9.6 if f == "e" else 3.3, 2.0, 1.2, "corrugated_blue" if f == "e" else "corrugated_ochre")
        with side(m, top, f) as L:
            flats(m, [1.3, 3.7], 14.4, 0.85, 1.2, 0.5)
    with side(m, low, "n") as L:
        for z in (1.7, 4.8, 8.0, 11.2):
            flats(m, [0.9, 2.4, 4.1, 5.9, 7.6, 9.1], z, 0.85, 1.2, 0.45, 0.3)
        m.pipe([(3.25, -0.2, 0), (3.25, -0.2, 12.9)], 0.14, "rust", 8)
        m.pipe([(6.75, -0.2, 0), (6.75, -0.2, 9.0), (8.5, -0.2, 9.4)], 0.09, "galv", 6)
    with side(m, top, "n"):
        flats(m, [1.2, 3.2, 5.2], 14.4, 0.85, 1.2, 0.5)
    # blade signs
    m.sign("blade_glyph_c", (0.15, 0.2, 9.0), height=4.6, facing=38, power=1.7, back=True)
    m.sign("blade_loans", (5.55, 0.2, 5.0), height=3.0, facing=38, power=1.7, back=True)
    for x, zs in ((0.15, (7.2, 10.8)), (5.55, (3.9, 6.1))):
        for z in zs:
            m.rod((x, 0.2, z), (x, 0.9, z), 0.05, "gunmetal", 4)
    # the ground-floor lights
    m.pool((5.9, 0.0, 0), 4.0, "amber", 0.24, 2.0)
    m.light((5.9, -0.1, 2.0), "amber", 1.4, 4.5)
    m.light((3.4, 0.0, 2.7), "warm", 0.9, 3.5)
    # the lower roof: a village
    flat_roof(m, (0, 0.85, 3.6, 6.85), 12.8, "concrete_dark")
    shed(m, 1.4, 5.2, 12.8, 2.3, 2.0, 2.0, "corrugated_green")
    shed(m, 2.5, 3.4, 12.8, 1.6, 1.3, 1.6, "corrugated_rust", yaw=90, window=False)
    tank(m, 0.9, 3.2, 12.8, 0.6, 1.0, "rust")
    table(m, 1.7, 1.9, 12.82)
    pot(m, 0.45, 1.3, 12.8)
    pot(m, 3.1, 1.3, 12.8, 1.2)
    washing(m, (0.25, 4.0, 14.7), (3.55, 2.4, 14.7))
    m.rod((0.25, 4.0, 12.8), (0.25, 4.0, 14.75), 0.04, "galv", 4)
    string_lights(m, (0.15, 1.0, 14.6), (3.6, 1.7, 15.2), 7, 0.35)
    m.rod((0.15, 1.0, 12.8), (0.15, 1.0, 14.6), 0.04, "galv", 4)
    # upper roof: the big board on its frame
    flat_roof(m, top, 16.0)
    for x in (4.6, 6.8, 9.0):
        m.box((x, 2.45, 17.3), (0.14, 0.14, 2.6), "rust", 0)
        m.rod((x, 3.7, 16.0), (x, 2.5, 18.2), 0.06, "rust", 4)
    m.rod((4.6, 2.45, 16.1), (6.8, 2.45, 17.0), 0.04, "rust", 4)
    m.rod((9.0, 2.45, 16.1), (6.8, 2.45, 17.0), 0.04, "rust", 4)
    m.sign("board_halcyon", (6.8, 2.2, 18.0), width=5.4, power=1.6, depth=0.18)
    for x in (5.0, 6.8, 8.6):
        m.rod((x, 2.1, 16.6), (x, 1.75, 16.8), 0.025, "gunmetal", 4)
        m.box((x, 1.7, 16.82), (0.3, 0.16, 0.1), "gunmetal", 0.02)
        m.box((x, 1.72, 16.88), (0.22, 0.1, 0.03), "glow:white*4", 0)
    tank(m, 8.8, 5.7, 16.0, 0.75, 1.2, "paint_blue", 0.7)
    for x in (4.6, 5.8):
        vent_box(m, x, 5.9, 16.0, 0.85, 0.7, 0.5)
    solar(m, 5.2, 4.3, 16.0, 2, 25)
    dish(m, 7.3, 4.6, 16.0, 0.7, 10, 0.6)
    antenna(m, 9.4, 3.4, 16.0, 2.6)
    antenna(m, 4.1, 3.3, 16.0, 1.8, 3, False)
    chimney(m, 7.0, 6.2, 16.0, 0.9)
    roof_cables(m, [(9.4, 3.4, 18.5), (8.8, 5.7, 18.0), (4.1, 3.3, 17.8), (1.4, 5.2, 14.9)])
    return done(m)


def tenement_b():
    m = new("tenement_b", 121)
    W, D = 9, 7
    back = (0, 3.0, 9, 6.85)
    lw, rw = (0, 0.7, 3.1, 3.0), (5.9, 1.0, 9, 3.0)
    block(m, back, 0, 19.2, "brick", 0.06, parapet="concrete", lip=0.35)
    block(m, lw, 0, 19.2, "plaster_teal", 0.06, parapet="concrete", lip=0.35)
    block(m, rw, 0, 12.8, "brick_dark", 0.06, parapet="corrugated_rust", lip=0.3)
    block(m, (5.9, 1.9, 9, 3.0), 12.8, 16.0, "corrugated_blue", 0.04)
    block(m, (3.1, 2.2, 5.9, 3.0), 0, 3.2, "concrete_dark")
    for z in (3.2, 9.6, 16.0):
        ledge(m, lw, z, "concrete", 0.1, 0.18)
        ledge(m, back, z, "concrete", 0.1, 0.18)
    ledge(m, rw, 3.2, "concrete", 0.12, 0.2)
    zs = [4.75, 7.95, 11.15, 14.35, 17.55]
    with side(m, lw, "s"):
        for z in zs:
            flats(m, [0.8, 2.3], z, 0.9, 1.3, 0.55)
        drain(m, 2.95, 19.0)
        balcony(m, 1.5, 6.55, 2.6, 0.75)
        balcony(m, 1.6, 12.95, 2.4, 0.7, cloth=False)
        shop_window(m, 1.5, 2.2, 0.8, 2.35, "warm", 0.9, "paint_red")
        patch(m, 1.6, 9.6, 1.9, 0.8, "corrugated_rust")
        patch(m, 0.7, 15.9, 1.0, 1.3, "corrugated_ochre")
    with side(m, rw, "s"):
        for z in zs[:3]:
            flats(m, [0.85, 2.25], z, 0.95, 1.3, 0.55, 0.2)
        fire_escape(m, 1.55, 4, 3.3, 2.6, 0.95)
        door(m, 0.9, "paint_teal", 1.1)
        m.box((2.25, -0.06, 1.3), (1.3, 0.1, 2.3), "corrugated", 0)
        paper(m, "graffiti_2", 2.25, 1.2, 1.2)
    with side(m, (5.9, 1.9, 9, 3.0), "s"):
        flats(m, [0.9, 2.2], 14.4, 0.85, 1.2, 0.8, 0.05)
        patch(m, 1.6, 13.3, 1.5, 0.6, "tarp_green")
    with side(m, (3.1, 3.0, 5.9, 6.85), "s"):  # the light well
        for z in zs:
            flats(m, [0.75, 2.05], z, 0.75, 1.2, 0.6, 0.2)
    with side(m, (3.1, 2.2, 5.9, 3.0), "s"):
        door(m, 1.4, "wood", 1.2, lamp="warm")
    for z in (6.2, 9.3, 12.6, 15.6):
        washing(m, (3.1, 1.2 + m.rng.random() * 1.2, z), (5.9, 1.3 + m.rng.random() * 1.4, z + 0.2), 0.25)
    for z, s in ((7.6, "rust"), (14.0, "rust")):   # planks across the well
        m.box((4.5, 2.6, z), (2.9, 0.7, 0.08), "wood", 0)
        m.box((4.5, 2.28, z + 0.9), (2.9, 0.05, 0.05), s, 0)
        for x in (3.4, 4.2, 5.0, 5.6):
            m.box((x, 2.28, z + 0.45), (0.04, 0.04, 0.9), s, 0)
    for z, c in ((5.9, "amber"), (9.0, "warm"), (12.4, "amber")):
        string_lights(m, (3.1, 1.3, z), (5.9, 2.0, z + 0.4), 5, 0.3, c)
    for z in (4.5, 10.9, 17.2):
        lantern(m, 4.5, 2.0, z, "red", 0.2, glow=0.25)
    m.pool((4.5, 1.6, 0), 2.6, "amber", 0.3, 2.0)
    m.sign("ticker_news", (4.5, -0.0, 3.35), width=9.0, power=1.6, depth=0.2)
    for x in (1.4, 4.5, 7.6):
        m.rod((x, 0.1, 3.4), (x, 0.9 if x < 3 else 2.2 if x < 6 else 1.1, 3.4), 0.05, "gunmetal", 4)
    with side(m, (0, 0.7, 9, 6.85), "w") as L:
        for z in [1.7] + zs:
            flats(m, [0.9, 2.3, 4.2, 5.4], z, 0.8, 1.2, 0.45, 0.25)
        drain(m, 3.3, 19.0, "rust")
        patch(m, 3.3, 8.0, 0.9, 2.2, "corrugated_blue")
    with side(m, rw, "e"):
        for z in [1.7] + zs[:3]:
            flats(m, [1.0], z, 0.8, 1.2)
    with side(m, back, "e"):
        for z in [1.7] + zs:
            flats(m, [1.0, 2.8], z, 0.8, 1.2, 0.45, 0.25)
        conduit(m, 0.3, 3.5, 9.0)
    with side(m, back, "n") as L:
        for z in [1.7] + zs:
            flats(m, [1.0, 2.7, 4.5, 6.3, 8.0], z, 0.85, 1.2, 0.4, 0.3)
        m.pipe([(3.6, -0.2, 0), (3.6, -0.2, 19.3)], 0.13, "galv", 8)
        ladder(m, 5.4, 12.0, 19.5, -0.14)
    m.sign("blade_glyph_e", (0.1, 0.0, 13.0), height=5.0, facing=38, power=1.7, back=True)
    m.sign("blade_parts", (8.9, 0.15, 6.6), height=3.4, facing=38, power=1.7, back=True)
    for x, zz, y1 in ((0.1, (11.0, 15.0), 0.75), (8.9, (5.4, 7.8), 1.05)):
        for z in zz:
            m.rod((x, 0.0, z), (x, y1, z), 0.05, "gunmetal", 4)
    m.pool((1.6, -0.1, 0), 3.4, "warm", 0.22, 1.8)
    m.light((1.6, 0.0, 2.0), "warm", 1.3, 4.5)
    m.light((6.8, 0.2, 2.6), "amber", 1.0, 4.0)
    # roofs
    flat_roof(m, back, 19.2)
    flat_roof(m, lw, 19.2, "concrete_dark")
    flat_roof(m, (5.9, 1.0, 9, 1.9), 12.8)
    pot(m, 6.4, 1.35, 12.8)
    crate(m, 8.4, 1.45, 12.8, 0.5)
    flat_roof(m, (5.9, 1.9, 9, 3.0), 16.0, "rust")
    solar(m, 7.5, 2.4, 16.0, 2, 30)
    block(m, (5.6, 4.0, 8.6, 6.4), 19.2, 21.6, "corrugated_ochre", 0.03)
    with side(m, (5.6, 4.0, 8.6, 6.4), "s"):
        win(m, 0.8, 20.5, 1.0, 1.0, 0.95, cells=(2, 1), dress="hood")
        m.box((2.2, -0.04, 20.15), (0.8, 0.07, 1.85), "wood", 0)
    with side(m, (5.6, 4.0, 8.6, 6.4), "w"):
        win(m, 1.2, 20.5, 0.8, 0.9, 0.9, dress="sill")
    m.box((7.1, 5.1, 21.75), (3.4, 2.9, 0.09), "corrugated_rust", 0, turn=(-8, 0, 0))
    tank(m, 1.4, 5.4, 19.2, 0.8, 1.3, "galv", 0.9)
    tank(m, 3.5, 5.8, 19.2, 0.55, 0.9, "paint_red", 0.5)
    shed(m, 1.4, 2.0, 19.2, 1.9, 1.5, 1.7, "corrugated_blue", yaw=-7)
    for x in (4.0, 4.7):
        vent_box(m, x, 4.0, 19.2, 0.6, 0.6, 0.45)
    dish(m, 4.6, 6.0, 19.2, 0.6, 40)
    antenna(m, 0.5, 3.8, 19.2, 3.4, 5)
    antenna(m, 7.9, 5.4, 21.8, 1.6, 3)
    for x in (3.4, 4.2, 5.0):
        planter(m, x, 3.3, 19.32, 0.7, "wood")
    washing(m, (2.9, 4.6, 20.8), (5.6, 5.4, 20.8))
    m.rod((2.9, 4.6, 19.2), (2.9, 4.6, 20.85), 0.04, "galv", 4)
    roof_cables(m, [(0.5, 3.8, 22.4), (5.6, 4.2, 21.7), (8.6, 3.2, 17.0), (8.9, 1.2, 13.0)])
    return done(m)


def workshop():
    m = new("workshop", 131)
    W, D = 9, 6
    block(m, (0, 4.4, 9, 5.9), 0, 4.4, "corrugated", 0.04)
    block(m, (0, 0.7, 0.4, 4.4), 0, 4.4, "brick", 0.04)
    block(m, (8.6, 0.7, 9, 4.4), 0, 4.4, "brick", 0.04)
    block(m, (6.6, 0.7, 8.6, 4.4), 0, 4.4, "brick_dark", 0.04)
    m.box((3.5, 2.6, 0.03), (6.2, 3.6, 0.06), "concrete_dark", 0)
    m.box((4.5, 3.4, 4.5), (9.2, 5.1, 0.22), "corrugated_rust", 0.02)
    for y in (0.9, 5.8):
        m.box((4.5, y, 4.75), (9.1, 0.18, 0.35), "rust", 0.02)
    # the office on the right
    with side(m, (6.6, 0.7, 9, 4.4), "s"):
        door(m, 1.6, "paint_green", 0.9, lamp=None)
        shop_window(m, 0.62, 0.8, 1.1, 2.3, "warm", 1.0, "rust")
        win(m, 1.2, 3.4, 1.5, 0.8, 0.8, cells=(3, 1), dress="hood")
    # inside: back wall of tools, the machine on its stand
    m.box((2.0, 4.35, 1.9), (2.8, 0.06, 1.5), "wood", 0)
    for i in range(12):
        x, z = 0.85 + (i % 6) * 0.45, 1.55 + (i // 6) * 0.7
        h = m.rng.uniform(0.3, 0.55)
        m.box((x, 4.28, z), (0.07, 0.05, h), m.rng.choice(["galv", "steel", "paint_red", "rust"]), 0, turn=(0, m.rng.uniform(-15, 15), 0))
        m.box((x, 4.28, z + h / 2), (0.18, 0.05, 0.1), "steel", 0)
    m.sign("screen_wave", (4.4, 4.3, 2.4), width=0.9, power=1.3)
    m.box((5.6, 3.9, 0.5), (1.4, 0.8, 0.1), "steel", 0.02)
    m.box((5.6, 3.9, 0.95), (1.4, 0.8, 0.8), "paint_red", 0.04)
    for k in range(3):
        m.box((5.6, 3.48, 0.7 + 0.24 * k), (1.2, 0.04, 0.03), "galv", 0)
    # a walker, half stripped, one leg off
    m.push((3.1, 2.4, 0), 18)
    for x in (-0.7, 0.7):
        m.box((x, 0, 0.3), (0.5, 0.9, 0.55), "rust", 0.04)
    m.box((0, 0, 0.7), (1.0, 0.5, 0.25), "gunmetal", 0.03)
    m.box((0, 0.05, 1.5), (1.45, 1.0, 1.0), "paint_yellow", 0.14)
    m.box((-0.35, -0.47, 1.55), (0.55, 0.06, 0.6), "black", 0)
    for k in range(4):
        m.pipe([(-0.55 + 0.12 * k, -0.5, 1.8), (-0.45 + 0.1 * k, -0.64, 1.45), (-0.3 + 0.08 * k, -0.5, 1.3)], 0.022, ["copper", "paint_red", "rubber", "plastic_blue"][k], 4, joints=False)
    m.window((0.32, -0.47, 1.7), 0.6, 0.35, lit=1.0, light="green", frame="gunmetal")
    m.sign("hazard", (0.2, -0.48, 1.18), width=1.0, housing=None, power=0)
    m.ball((0.85, 0, 1.75), 0.24, "gunmetal", 8, 5)
    m.rod((0.85, 0, 1.75), (1.1, -0.35, 1.2), 0.11, "paint_yellow", 8)
    m.rod((1.1, -0.35, 1.2), (1.05, -0.8, 0.95), 0.08, "gunmetal", 8)
    for s in (-0.1, 0.1):
        m.box((1.05 + s, -0.92, 0.95), (0.06, 0.26, 0.1), "steel", 0, turn=s * 140)
    m.ball((-0.85, 0, 1.75), 0.22, "gunmetal", 8, 5)
    m.cable((-0.95, -0.1, 1.7), (-1.2, -0.3, 0.9), 0.15, 0.025, 4)
    m.box((0.1, 0.1, 2.08), (0.6, 0.55, 0.2), "paint_grey", 0.05)
    m.cyl((0.4, -0.2, 2.1), 0.1, 0.12, "black", "y", 8)
    m.box((0.4, -0.27, 2.1), (0.06, 0.02, 0.06), "pulse:red*4", 0)
    m.pop()
    # the arm on the floor, welding
    m.rod((1.2, 1.6, 0.14), (2.0, 1.3, 0.14), 0.13, "paint_yellow", 8)
    m.ball((1.2, 1.6, 0.14), 0.17, "gunmetal", 7, 4)
    m.box((1.15, 1.56, 0.3), (0.1, 0.1, 0.1), "flicker:white*7", 0)
    m.halo((1.15, 1.3, 0.45), 1.4, "blue", 0.35)
    m.halo((1.15, 1.28, 0.4), 0.45, "white", 0.4)
    m.pool((1.3, 1.4, 0.06), 2.6, "blue", 0.3)
    for i in range(7):
        a = i * 0.9
        m.rod((1.15, 1.54, 0.33), (1.15 + 0.28 * math.cos(a), 1.5 + 0.1 * math.sin(a), 0.4 + 0.18 * math.sin(a * 2.3)), 0.006, "glow:amber*6", 3)
    for x, y in ((0.75, 3.7), (0.8, 3.1)):
        barrel(m, x, y, 0)
    # the gantry: a beam out over the street, a hoist, an engine on the hook
    for x in (0.25, 6.45):
        m.box((x, 0.55, 1.9), (0.22, 0.22, 3.8), "paint_yellow", 0.02)
        for k in range(5):
            m.box((x, 0.43, 0.25 + 0.22 * k), (0.23, 0.02, 0.1), "black", 0, turn=(0, 30, 0))
        m.box((x, 0.55, 0.06), (0.45, 0.45, 0.12), "concrete", 0.02)
    m.box((3.35, 0.5, 3.92), (6.5, 0.2, 0.34), "paint_yellow", 0.02)
    m.box((3.35, 0.5, 3.92), (6.5, 0.26, 0.07), "gunmetal", 0)
    m.box((4.9, 0.45, 3.62), (0.5, 0.4, 0.26), "gunmetal", 0.04)
    for s in (-0.07, 0.07):
        m.rod((4.9 + s, 0.45, 3.5), (4.9 + s, 0.4, 2.55), 0.018, "galv", 4)
    m.box((4.9, 0.4, 2.48), (0.22, 0.14, 0.18), "paint_orange", 0.03)
    for x in (4.65, 5.15):
        m.rod((4.9, 0.4, 2.42), (x, 0.4, 2.05), 0.014, "black", 4)
    m.box((4.9, 0.4, 1.85), (0.7, 0.55, 0.45), "gunmetal", 0.07, turn=(0, 8, 10))
    for x in (4.68, 4.9, 5.12):
        m.cyl((x, 0.4, 2.13), 0.09, 0.14, "rust", sides=8)
    m.cyl((4.9, 0.08, 1.85), 0.16, 0.12, "copper", "y", 10)
    for x in (1.6, 3.6, 5.6):
        m.rod((x, 1.4, 4.4), (x, 1.4, 3.95), 0.015, "black", 3)
        m.cyl((x, 1.4, 3.88), 0.28, 0.16, "paint_green", sides=8, top=0.06)
        m.cyl((x, 1.4, 3.79), 0.16, 0.04, "glow:warm*5", sides=8)
        m.halo((x, 1.3, 3.75), 0.8, "warm", 0.25)
    m.sign("shop_repair", (2.7, 0.15, 4.55), width=3.9, power=1.8, depth=0.2)
    m.pool((3.4, 1.2, 0.07), 5.0, "warm", 0.2, 3.4)
    m.light((3.4, 1.2, 3.3), "warm", 1.8, 5.5)
    m.light((1.3, 1.0, 0.9), "blue", 1.0, 3.5, True)
    # yard clutter, sides and back
    crate(m, 8.3, 0.35, 0, 0.55)
    for k in range(3):
        m.cyl((7.0 - 0.02 * k, 0.3, 0.14 + 0.24 * k), 0.36, 0.22, "rubber", sides=12)
        m.cyl((7.0 - 0.02 * k, 0.3, 0.14 + 0.24 * k), 0.17, 0.23, "black", sides=8)
    with side(m, (0, 0.7, 9, 5.9), "w"):
        windows(m, 2.8, [1.4, 3.6], 1.0, 0.8, dress="bars")
        paper(m, "graffiti_3", 2.4, 1.1, 1.8)
        drain(m, 0.25, 4.4)
    with side(m, (0, 0.7, 9, 5.9), "e"):
        m.fan_unit((1.4, -0.42, 3.0), 1.0)
        patch(m, 3.4, 2.4, 1.8, 1.4, "corrugated_blue")
        conduit(m, 0.3, 4.8, 3.9)
        for u in (2.0, 2.8, 3.6):
            m.box((u, -0.18, 0.7 + u * 0.05), (0.14, 0.14, 1.4), "rust", 0, turn=(8, u * 3, 0))
    with side(m, (0, 0.7, 9, 5.9), "n") as L:
        windows(m, 3.0, [1.5, 3.5, 5.5], 1.1, 0.7, dress="sill")
        conduit(m, 0.4, 8.0, 2.0)
        door(m, 7.4, "rust")
        patch(m, 4.0, 1.0, 1.8, 1.0, "corrugated_rust")
    # roof
    flat_roof(m, (0.1, 1.1, 9, 5.7), 4.62, "corrugated")
    for x in (2.0, 4.0):  # skylights
        m.box((x, 3.0, 4.72), (1.3, 1.7, 0.16), "gunmetal", 0.02)
        for k in (-0.3, 0.3):
            m.window((x + k, 3.0, 4.81), 0.5, 1.5, cells=(1, 3), lit=1.0, light="warm", frame="gunmetal", tilt=-90)
    tank(m, 8.1, 4.7, 4.6, 0.6, 1.0, "paint_orange", 0.35)
    solar(m, 6.6, 2.2, 4.62, 2, 26)
    vent_box(m, 6.0, 4.6, 4.62, 1.0, 0.8, 0.5)
    chimney(m, 0.8, 5.1, 4.62, 1.3, 0.2)
    crate(m, 0.8, 2.0, 4.62, 0.6)
    crate(m, 0.9, 2.7, 4.62, 0.45)
    for k in range(5):
        m.box((5.6 + k * 0.08, 1.6 + k * 0.05, 4.68 + k * 0.06), (2.2, 0.14, 0.08), "rust", 0, turn=4 * k)
    antenna(m, 4.9, 5.4, 4.62, 2.0, 3)
    return done(m)


def low_shack_a():
    m = new("low_shack_a", 141)
    b = (0.1, 0.55, 3.6, 3.85)
    block(m, b, 0, 2.35, "corrugated_blue", 0.04)
    m.box((1.85, 2.2, 2.4), (3.75, 3.55, 0.12), "rust", 0.02)
    with side(m, b, "s"):
        door(m, 2.6, "paint_yellow", 0.95, 2.05, lamp="amber")
        win(m, 0.95, 1.35, 1.1, 0.85, 0.9, cells=(2, 1), dress="hood")
        patch(m, 1.0, 0.45, 1.3, 0.6, "corrugated_rust")
        paper(m, "sticker_union", 1.8, 1.7, 0.25)
    with side(m, b, "w"):
        win(m, 1.6, 1.35, 0.9, 0.8, 0.6, dress="bars")
        paper(m, "graffiti_1", 2.4, 0.8, 1.0)
    with side(m, b, "n"):
        win(m, 1.0, 1.35, 0.8, 0.7, 0.4, dress="sill")
        patch(m, 2.5, 1.2, 1.3, 1.4, "tarp_green")
    # lean-to kitchen on the right
    for y in (0.7, 3.6):
        m.box((4.4, y, 0.95), (0.1, 0.1, 1.9), "wood", 0)
    m.box((4.05, 2.15, 2.0), (1.1, 3.4, 0.08), "corrugated_rust", 0, turn=(0, 20, 0))
    m.box((4.05, 3.6, 0.9), (0.9, 0.1, 1.8), "wood", 0)
    m.box((4.05, 2.7, 0.45), (0.7, 1.2, 0.9), "paint_white", 0.04)
    m.cyl((4.05, 2.5, 0.99), 0.24, 0.16, "gunmetal", sides=10)
    m.cyl((4.05, 2.5, 1.08), 0.2, 0.02, "food", sides=10)
    m.box((4.05, 2.5, 0.91), (0.3, 0.3, 0.03), "glow:amber*5", 0)
    m.halo((4.05, 2.4, 1.3), 0.9, "amber", 0.2)
    barrel(m, 4.1, 1.2, 0, "plastic_blue", 0.9, 0.32)
    m.pipe([(3.65, 0.8, 2.3), (4.1, 0.9, 2.1), (4.1, 1.15, 0.95)], 0.05, "galv", 6)
    # roof: somebody's evening
    z = 2.46
    flat_roof(m, (0.1, 0.55, 3.6, 3.85), z - 0.03, "concrete_dark")
    for k in range(3):
        planter(m, 0.65 + 0.8 * k, 0.75, z + 0.1, 0.65, "wood")
    m.cyl((2.6, 2.0, z + 0.45), 0.35, 0.05, "wood", sides=10)
    m.rod((2.6, 2.0, z), (2.6, 2.0, z + 0.45), 0.04, "gunmetal", 4)
    m.lathe((2.6, 2.0, z + 0.47), [(0.05, 0), (0.09, 0.16), (0.02, 0.22)], "brass", 8)
    for x, s in ((1.9, "cloth_red"), (3.25, "tarp_blue")):
        m.box((x, 2.0, z + 0.2), (0.42, 0.42, 0.14), s, 0.05)
        m.box((x + (0.2 if x > 2.6 else -0.2), 2.0, z + 0.45), (0.08, 0.42, 0.5), s, 0.03)
    washing(m, (0.25, 2.9, z + 0.82), (3.4, 2.7, z + 0.82), 0.06, 0.55)
    for x, y in ((0.25, 2.9), (3.4, 2.7)):
        m.rod((x, y, z), (x, y, z + 0.86), 0.03, "galv", 4)
    tank(m, 0.75, 3.35, z, 0.34, 0.38, "plastic_blue", 0.12)
    solar(m, 2.3, 3.4, z - 0.05, 2, 20)
    cat(m, 1.1, 1.6, z, 40)
    crate(m, 1.0, 2.2, z, 0.35)
    m.pool((2.6, 0.2, 0), 2.6, "amber", 0.22, 1.4)
    return done(m)


def low_shack_b():
    m = new("low_shack_b", 151)
    # half a tram's front end and a brick room, roof garden under grow light
    a = (0.1, 0.8, 2.3, 3.85)
    block(m, a, 0, 2.55, "brick", 0.04, parapet="concrete", lip=0.2)
    with side(m, a, "s"):
        door(m, 1.1, "paint_teal", 0.95, 2.05, lamp="warm")
        patch(m, 0.35, 0.6, 0.55, 0.9, "plaster")
        paper(m, "poster_moss", 1.92, 1.3, 0.4)
    with side(m, a, "w"):
        win(m, 1.5, 1.4, 1.0, 0.8, 0.7, cells=(2, 1), dress="shutter")
        drain(m, 2.8, 2.6)
    with side(m, a, "n"):
        win(m, 1.1, 1.4, 0.8, 0.7, 0.4, dress="board")
    # the tram end, rounded
    nose = [(2.3, 0.75), (4.0, 0.6), (4.45, 1.0), (4.45, 3.5), (4.1, 3.85), (2.3, 3.85)]
    m.prism(nose, 1.0, "paint_red", (0, 0, 0))
    m.prism(nose, 1.05, "paint_white", (0, 0, 1.0))
    m.prism([(x + (0.06 if x > 3 else -0.06), y + (-0.06 if y < 2 else 0.06)) for x, y in nose], 0.14, "rust", (0, 0, 2.05))
    for x in (2.8, 3.6):
        m.window((x, 0.66 - (0.03 if x > 3 else -0.03), 1.55), 0.65, 0.75, lit=0.95, frame="gunmetal")
    for y in (1.5, 2.5, 3.2):
        m.window((4.47, y, 1.55), 0.7, 0.75, "+x", lit=0.6, frame="gunmetal")
    m.window((3.3, 3.87, 1.55), 1.4, 0.7, "+y", cells=(2, 1), lit=0.5)
    m.box((3.2, 0.6, 0.55), (1.5, 0.08, 0.1), "brass", 0)
    for x in (2.7, 3.7):
        m.cyl((x, 0.62, 0.3), 0.11, 0.08, "galv", "y", 10)
    m.box((3.2, 0.62, 2.35), (1.0, 0.14, 0.26), "gunmetal", 0.02)
    m.sign("shop_tea", (3.2, 0.5, 2.36), width=1.35, power=1.5, depth=0.08)
    z = 2.22
    flat_roof(m, (2.3, 0.75, 4.4, 3.8), z - 0.02, "galv")
    for y in (1.3, 2.0, 2.7):   # the garden
        m.box((3.35, y, z + 0.1), (1.6, 0.42, 0.18), "wood", 0.02)
        m.box((3.35, y, z + 0.2), (1.5, 0.32, 0.03), "soil", 0)
        for k in range(6):
            m.ball((2.73 + k * 0.25, y + m.rng.uniform(-.06, .06), z + 0.3), m.rng.uniform(0.09, 0.15), "leaf", 6, 3)
    for x in (2.55, 4.2):
        m.rod((x, 3.3, z), (x, 3.3, z + 0.95), 0.03, "galv", 4)
    m.rod((2.55, 3.3, z + 0.95), (4.2, 3.3, z + 0.95), 0.03, "galv", 4)
    m.rod((3.35, 3.3, z + 0.95), (3.35, 1.3, z + 0.95), 0.025, "galv", 4)
    m.box((3.35, 1.9, z + 0.9), (0.14, 1.3, 0.06), "gunmetal", 0)
    m.box((3.35, 1.9, z + 0.865), (0.09, 1.2, 0.02), "glow:violet*4", 0)
    m.halo((3.35, 1.6, z + 0.6), 1.5, "violet", 0.14)
    z = 2.57
    flat_roof(m, a, z, "rust")
    tank(m, 0.75, 3.1, z, 0.42, 0.45, "galv", 0.12)
    dish(m, 1.75, 3.2, z, 0.35, -20, 0.3)
    solar(m, 1.15, 1.6, z - 0.08, 2, 16)
    chimney(m, 1.9, 2.4, z, 0.5, 0.09)
    cat(m, 0.5, 2.4, z + 0.02, -50)
    barrel(m, 0.4, 0.4, 0, "rust", 0.8, 0.27)
    pot(m, 2.0, 0.45, 0)
    pot(m, 4.25, 0.35, 0, 0.8)
    m.pool((2.0, 0.0, 0), 3.4, "warm", 0.2, 1.4)
    return done(m)


def low_shack_c():
    m = new("low_shack_c", 161)
    # a round grain-bin hut with a box porch, under a patched cone
    m.cyl((1.7, 2.2, 1.1), 1.65, 2.2, "corrugated_ochre", sides=14)
    for z in (0.2, 2.15):
        m.cyl((1.7, 2.2, z), 1.69, 0.14, "rust", sides=14, cap=False)
    m.cyl((1.7, 2.2, 2.45), 1.82, 0.5, "corrugated_rust", sides=14, top=0.8)
    m.cyl((1.7, 2.2, 2.74), 0.8, 0.1, "gunmetal", sides=14)
    block(m, (0.6, 0.25, 2.2, 1.1), 0, 2.15, "wood", 0.03)
    m.box((1.4, 0.55, 2.24), (1.85, 1.2, 0.09), "tarp_green", 0.01, turn=(10, 0, 0))
    with side(m, (0.6, 0.25, 2.2, 1.1), "s"):
        door(m, 0.6, "paint_red", 0.85, 1.9, lamp=None)
        m.window((1.32, -0.02, 1.35), 0.34, 0.5, lit=1.0)
    lantern(m, 0.45, 0.05, 1.75, "amber", 0.12)
    m.push((1.7, 2.2, 0), 55)
    m.window((0, -1.67, 1.35), 0.7, 0.6, cells=(2, 1), lit=0.9)
    m.box((0, -1.82, 1.02), (0.9, 0.22, 0.07), "wood", 0)
    m.pop()
    m.push((1.7, 2.2, 0), 180)
    m.window((0, -1.67, 1.3), 0.7, 0.6, lit=0.5)
    m.pop()
    m.push((1.7, 2.2, 0), -75)
    m.sign("poster_tidewell", (0, -1.68, 1.25), width=0.55, housing=None, power=0)
    m.pop()
    # on top: a little deck, a turbine and a solar leaf
    solar(m, 1.3, 2.2, 2.6, 1, 22)
    m.rod((2.3, 2.5, 2.7), (2.3, 2.5, 3.06), 0.035, "galv", 5)
    m.ball((2.3, 2.45, 3.06), 0.08, "paint_white", 6, 4)
    for a in (90, 210, 330):
        r = math.radians(a)
        m.box((2.3 + 0.14 * math.cos(r), 2.38, 3.06 + 0.14 * math.sin(r)), (0.3, 0.02, 0.07), "paint_white", 0, turn=(0, -a, 0))
    chimney(m, 2.1, 3.0, 2.55, 0.5, 0.09)
    m.box((1.9, 1.3, 2.56), (0.5, 0.4, 0.05), "tarp_blue", 0, turn=(20, 0, 30))
    # yard
    barrel(m, 3.1, 0.55, 0, "paint_blue", 1.0, 0.33)
    m.pipe([(2.8, 1.3, 2.25), (3.1, 0.7, 1.9), (3.1, 0.6, 1.05)], 0.05, "galv", 6)
    crate(m, 2.55, 0.35, 0, 0.45)
    crate(m, 3.15, 1.25, 0, 0.4)
    for y in (2.5, 3.1):
        planter(m, 3.45, y, 0.12, 0.3, "wood")
    for k in range(5):
        m.box((0.1 + 0.02 * k, 2.6 + 0.0 * k, 0.1 + 0.16 * k), (0.2, 1.3, 0.14), "wood", 0, turn=(0, 0, m.rng.uniform(-5, 5)))
    cat(m, 2.6, 0.35, 0.47, 200)
    m.pool((1.2, -0.1, 0), 2.6, "amber", 0.24, 1.4)
    return done(m)


def line_office():
    m = new("line_office", 171)
    W, D = 8, 5
    b = (0.1, 0.65, 6.6, 4.85)
    block(m, b, 0, 3.1, "brick", 0.05)
    ledge(m, b, 0.2, "concrete", 0.14, 0.4)
    with side(m, b, "s"):
        for u in (1.3, 2.9):   # ticket windows
            m.box((u, -0.05, 1.55), (1.3, 0.1, 1.5), "paint_green", 0.03)
            m.window((u, -0.11, 1.7), 0.95, 0.85, lit=1.0, light="warm", frame="brass")
            for k in range(1, 6):
                m.box((u - 0.475 + 0.19 * k, -0.17, 1.7), (0.022, 0.022, 0.85), "brass", 0)
            m.box((u, -0.25, 1.17), (1.15, 0.35, 0.08), "wood", 0.02)
        door(m, 4.7, "paint_green", 1.1, lamp=None)
        m.sign("screen_trains", (5.95, -0.08, 1.75), width=0.85, power=1.5)
        paper(m, "poster_union", 0.35, 1.6, 0.4)
        for u in (0.6, 3.6):
            m.box((u, -0.1, 2.55), (0.3, 0.2, 0.12), "gunmetal", 0.02)
            m.box((u, -0.11, 2.47), (0.2, 0.12, 0.03), "glow:amber*5", 0)
            m.halo((u, -0.3, 2.45), 0.7, "amber", 0.25)
        # bench
        m.box((0.9, -0.5, 0.45), (1.4, 0.4, 0.08), "wood", 0.02)
        m.box((0.9, -0.3, 0.85), (1.4, 0.07, 0.3), "wood", 0.02)
        for u in (0.3, 1.5):
            m.box((u, -0.45, 0.22), (0.07, 0.4, 0.44), "gunmetal", 0)
    m.sign("way_line", (2.5, 0.2, 2.82), width=3.0, power=1.7, depth=0.18)
    m.pool((2.4, -0.1, 0), 4.6, "warm", 0.22, 2.0)
    m.light((2.0, -0.2, 2.2), "warm", 1.4, 4.5)
    m.light((5.8, -0.2, 2.2), "amber", 0.8, 3.5)
    # the signal room, overhanging on brackets
    up = (-0.1, 0.1, 5.6, 4.7)
    m.box((2.75, 2.4, 3.2), (6.0, 4.9, 0.22), "wood", 0.03)
    for x in (0.3, 2.1, 3.9, 5.4):
        m.rod((x, 0.65, 2.55), (x, 0.0, 3.1), 0.06, "rust", 4)
    block(m, up, 3.3, 3.9, "wood", 0.03)
    block(m, up, 5.35, 5.75, "wood", 0.03)
    x0, y0, x1, y1 = up
    for x in (x0 + 0.08, x1 - 0.08):
        for y in (y0 + 0.08, y1 - 0.08):
            m.box((x, y, 4.62), (0.16, 0.16, 1.45), "paint_green", 0.02)
    with side(m, up, "s") as L:
        for i in range(4):
            m.window((0.16 + 1.345 * (i + 0.5), -0.0, 4.62), 1.29, 1.4, cells=(2, 1), lit=0.95 if i != 2 else 0.0, frame="paint_green", tilt=8)
        m.box((L / 2, -0.14, 3.88), (L + 0.1, 0.2, 0.08), "paint_green", 0)
    for f, n in (("e", 3), ("w", 3), ("n", 4)):
        with side(m, up, f) as L:
            for i in range(n):
                m.window((0.14 + (L - 0.28) / n * (i + 0.5), -0.0, 4.62), (L - 0.28) / n - 0.06, 1.4, cells=(2, 1), lit=0.5, frame="paint_green")
    # hipped roof
    m.box((2.75, 2.4, 6.05), (6.3, 5.2, 0.6), "corrugated_green", 0.03, taper=0.74)
    m.box((2.75, 2.4, 6.45), (2.6, 1.5, 0.24), "gunmetal", 0.03, taper=0.7)
    flat_roof(m, (0.7, 0.8, 4.8, 4.0), 6.34, "rust")
    for x in (0.9, 1.7):
        vent_box(m, x, 3.2, 6.36, 0.6, 0.6, 0.3)
    for a, x in ((-30, 4.0), (30, 4.6), (150, 4.3)):
        m.push((x, 1.5, 6.9), a)
        m.cyl((0, -0.2, 0), 0.08, 0.4, "galv", "y", 10, top=0.3)
        m.pop()
    m.rod((4.3, 1.5, 6.35), (4.3, 1.5, 6.9), 0.05, "gunmetal", 6)
    antenna(m, 1.2, 1.4, 6.36, 2.0, 4)
    dish(m, 2.6, 3.4, 6.55, 0.4, 25, 0.35)
    solar(m, 2.5, 1.6, 6.36, 2, 20)
    # side yard: stair to the signal room, signal post
    with side(m, (5.6, 0.65, 6.6, 4.85), "e"):
        stair(m, 4.0, 0.6, 0.0, 3.3, 1.0, 0.0, "rust", "gunmetal", True)
    with side(m, up, "e"):
        m.box((0.6, -0.04, 4.35), (0.8, 0.06, 2.1), "wood", 0)
    m.rod((7.3, 0.2, 0), (7.3, 0.2, 5.6), 0.09, "gunmetal", 8)
    for z, c in ((5.35, "pulse:red*5"), (4.9, "black")):
        m.box((7.3, 0.15, z), (0.32, 0.3, 0.38), "paint_black", 0.04)
        m.cyl((7.3, -0.02, z), 0.1, 0.05, c, "y", 10)
    m.halo((7.3, -0.15, 5.35), 1.0, "red", 0.3)
    m.box((7.3, -0.05, 3.9), (0.9, 0.08, 0.28), "paint_red", 0.01, turn=(0, -35, 0))
    ladder(m, 7.3, 0.0, 4.5, 0.36)
    with side(m, b, "w"):
        windows(m, 1.7, [1.3, 3.0], 0.9, 1.0, dress="bars")
        drain(m, 0.3, 3.1)
    with side(m, b, "n"):
        windows(m, 1.7, [1.2, 2.9, 4.8], 0.9, 1.0)
        conduit(m, 0.3, 6.0, 2.6)
        paper(m, "graffiti_0", 3.8, 0.8, 1.4)
    return done(m)


def bus(m, at, yaw, L, paint, lit=0.5, wheels=True):
    """A bus or coach shell, long on x, floor at `at`; front face -y is a side."""
    m.push(at, yaw)
    m.box((0, 0, 0.7), (L, 2.4, 1.0), paint, 0.18)
    m.box((0, 0, 1.6), (L - 0.12, 2.3, 0.85), "gunmetal", 0.05)
    m.box((0, 0, 2.3), (L, 2.4, 0.55), "paint_white", 0.24)
    n = int(L / 0.95)
    for y, f in ((-1.17, "-y"), (1.17, "+y")):
        for i in range(n):
            x = -L / 2 + 0.2 + (L - 0.4) / n * (i + 0.5)
            if m.rng.random() < 0.2:
                m.box((x, y * 1.01, 1.6), ((L - 0.4) / n - 0.1, 0.04, 0.75), m.rng.choice(["corrugated_rust", "wood", "corrugated_blue"]), 0)
            else:
                m.window((x, y * 1.008, 1.6), (L - 0.4) / n - 0.12, 0.7, f, lit=lit, frame="gunmetal")
        m.box((0, y * 1.03, 0.92), (L - 0.3, 0.03, 0.1), "paint_white", 0)
    for x in (-L / 2 - 0.01, L / 2 + 0.01):
        for y in (-0.75, 0.75):
            m.box((x, y, 0.65), (0.04, 0.3, 0.18), "brass", 0)
    if wheels:
        for x in (-L / 2 + 0.75, L / 2 - 0.75):
            for y in (-1.15, 1.15):
                m.cyl((x, y, 0.3), 0.42, 0.28, "rubber", "y", 12)
                m.cyl((x, y * 1.13, 0.3), 0.18, 0.04, "rust", "y", 8)
    m.pop()


def gatehouse():
    m = new("gatehouse", 181)
    W, D = 11, 3
    # two legs of stacked wrecks; tiles 3..7 stay open, five metres clear
    bus(m, (1.45, 1.5, 0.05), 0, 2.85, "paint_orange", 0.8, False)
    container(m, (1.45, 1.5, 2.65), 0, 2.9, 2.5, 2.6, "corrugated_blue")
    container(m, (9.55, 1.5, 0), 0, 2.9, 2.6, 2.75, "corrugated_rust")
    bus(m, (9.55, 1.5, 2.75), 0, 2.85, "paint_teal", 0.6, False)
    for x in (0.12, 2.88, 8.12, 10.88):
        for y in (0.14, 2.86):
            m.box((x, y, 2.9), (0.2, 0.2, 5.8), "rust", 0.02)
    for x in (2.92, 8.08):
        for k in range(8):
            m.box((x, 0.02, 0.2 + 0.2 * k), (0.16, 0.05, 0.1), "paint_yellow" if k % 2 == 0 else "paint_black", 0)
    # guard window and door in the legs
    with side(m, (0, 0.28, 2.9, 2.75), "s"):
        m.sign("screen_cctv", (2.2, -0.08, 1.65), width=0.7, power=1.3)
    with side(m, (0, 0.25, 2.9, 2.75), "s"):
        win(m, 0.9, 4.0, 1.2, 0.9, 0.9, cells=(2, 1), dress="hood")
        paper(m, "poster_missing", 2.2, 4.0, 0.7)
        patch(m, 1.4, 4.95, 1.6, 0.5, "corrugated_rust")
        vine(m, 2.7, 2.7, 4.8, 0.15)
    with side(m, (8.1, 0.2, 11, 2.8), "s"):
        door(m, 0.8, "paint_grey", 0.95, lamp="red")
        win(m, 2.1, 1.55, 1.2, 0.8, 0.95, cells=(2, 1), dress="hood")
    with side(m, (8.1, 0.2, 11, 2.8), "e"):
        paper(m, "graffiti_1", 1.3, 1.2, 1.8)
        ladder(m, 0.5, 0.0, 5.4)
    with side(m, (0, 0.28, 2.9, 2.72), "w"):
        paper(m, "poster_concord", 0.8, 1.5, 0.65)
        paper(m, "poster_union", 1.6, 1.45, 0.65)
    with side(m, (0, 0.2, 11, 2.8), "n"):
        paper(m, "graffiti_2", 1.4, 1.1, 1.8)
    # the gantry: lattice girders, a deck, a coach laid across
    for y in (0.25, 2.75):
        for z in (5.15, 5.75):
            m.box((5.5, y, z), (11.0, 0.18, 0.18), "rust", 0.02)
        for i in range(12):
            x0, x1 = i * 11 / 12, (i + 1) * 11 / 12
            m.rod((x0, y, 5.15 if i % 2 else 5.75), (x1, y, 5.75 if i % 2 else 5.15), 0.05, "rust", 4)
    m.box((5.5, 1.5, 5.82), (11.0, 2.7, 0.08), "panels_dark", 0.01)
    bus(m, (5.6, 1.6, 5.9), 0, 6.4, "paint_red", 0.75, True)
    m.sign("way_tower", (5.5, -0.05, 5.68), width=4.8, power=1.8, depth=0.22)
    for x in (3.4, 4.6, 6.4, 7.6):
        m.cable((x, 0.25, 5.14), (x + 0.3, 0.3, 5.14), 0.07, 0.025, 2)
    # floodlights on stalks, shining down into the arch
    for x, s in ((2.75, 1), (8.25, -1)):
        m.pipe([(x, 0.2, 5.8), (x, -0.35, 6.5), (x + s * 0.2, -0.75, 6.45)], 0.06, "gunmetal", 6)
        m.box((x + s * 0.2, -0.8, 6.35), (0.6, 0.45, 0.35), "gunmetal", 0.06, turn=(35, 0, 0))
        m.box((x + s * 0.2, -0.9, 6.17), (0.46, 0.3, 0.05), "glow:white*5", 0, turn=(35, 0, 0))
        m.halo((x + s * 0.2, -1.0, 6.15), 1.2, "white", 0.3)
        m.beam((x + s * 0.25, -0.85, 6.15), 1.2, 6.0, "white", 0.035)
        m.pool((x + s * 0.8, -0.5, 0), 3.2, "white", 0.07)
        m.light((x + s * 0.5, -0.8, 4.6), "white", 1.6, 7.0)
    # up top
    for x in (0.9, 2.0):
        m.box((x, 1.5, 5.95), (0.8, 2.2, 0.3), "cloth_cream", 0.12)
    shed(m, 10.0, 1.6, 5.86, 1.7, 1.7, 1.8, "corrugated_ochre")
    z = 5.86
    for k in range(8):
        m.box((0.3 + k * 0.33, 0.35, z + 0.45), (0.3, 0.1, 0.9), m.rng.choice(["corrugated_rust", "corrugated", "rust", "corrugated_blue"]), 0, turn=(0, m.rng.uniform(-5, 5), 0))
    antenna(m, 1.0, 2.3, 6.0, 2.6)
    dish(m, 2.0, 1.9, 6.1, 0.5, -30)
    m.push((5.6, 1.6, 8.47), 0)
    solar(m, -1.6, 0.0, 0, 2, 22)
    tank(m, 1.0, 0.1, 0, 0.45, 0.7, "galv", 0.2)
    crate(m, 2.4, -0.3, 0, 0.45)
    crate(m, 2.3, 0.3, 0, 0.55)
    m.rod((-3.0, 0, 0), (-3.0, 0, 1.5), 0.04, "galv", 4)
    m.quad((-3.0, 0, 0.8), (-2.1, 0.1, 0.9), (-2.15, 0.1, 1.4), (-3.0, 0, 1.45), "tarp_orange", True)
    m.pop()
    return done(m)


def insulator(m, x, y, z, h=0.55):
    m.rod((x, y, z), (x, y, z + h), 0.04, "galv", 5)
    for k in range(4):
        m.cyl((x, y, z + 0.08 + k * h / 4.5), 0.11 - 0.01 * k, 0.05, "tiles_teal", sides=8)
    m.cyl((x, y, z + h + 0.03), 0.05, 0.08, "copper", sides=6)


def fence(m, a, b, h=2.0, surface="galv"):
    a, b = Vector(a), Vector(b)
    L = (b - a).length
    n = max(1, round(L / 1.4))
    up = Vector((0, 0, 1))
    for i in range(n + 1):
        p = a.lerp(b, i / n)
        m.rod(p, p + up * (h + 0.1), 0.045, "gunmetal", 5)
    for z in (0.15, h * 0.55, h):
        m.rod(a + up * z, b + up * z, 0.022, surface, 4, cap=False)
    k = max(1, int(L / 0.35))
    for i in range(k):
        p, q = a.lerp(b, i / k), a.lerp(b, min(1, (i + 3) / k))
        m.rod(p + up * 0.15, q + up * h, 0.008, surface, 3, cap=False)
        m.rod(q + up * 0.15, p + up * h, 0.008, surface, 3, cap=False)
    m.rod(a + up * (h + 0.16), b + up * (h + 0.16), 0.015, "rust", 3, cap=False)


def substation():
    m = new("substation", 191)
    W, D = 7, 5
    m.box((3.5, 2.5, 0.06), (6.9, 4.9, 0.12), "concrete_dark", 0.03)
    fence(m, (0.1, 0.15, 0.1), (2.6, 0.15, 0.1))
    fence(m, (4.0, 0.15, 0.1), (6.9, 0.15, 0.1))
    fence(m, (6.9, 0.15, 0.1), (6.9, 4.85, 0.1))
    fence(m, (6.9, 4.85, 0.1), (0.1, 4.85, 0.1))
    fence(m, (0.1, 4.85, 0.1), (0.1, 0.15, 0.1))
    m.push((2.6, 0.15, 0.1), 38)  # the gate, left ajar
    fence(m, (0, 0, 0), (1.35, 0, 0), 1.9, "paint_yellow")
    m.pop()
    for x in (0.7, 6.3):
        m.sign("hazard", (x + 0.1, 0.06, 1.2), width=1.1, housing=None, power=0)
    m.sign("sticker_volt", (4.6, 0.06, 1.3), width=0.5, housing=None, power=0.5)
    # two transformers
    for x, y, s in ((1.7, 2.6, 1.0), (4.6, 2.9, 1.15)):
        m.push((x, y, 0.12), 0, s)
        m.box((0, 0, 0.12), (1.9, 1.5, 0.24), "concrete", 0.03)
        m.box((0, 0, 0.95), (1.3, 1.0, 1.4), "paint_green" if s == 1 else "paint_grey", 0.08)
        for sx in (-1, 1):
            for k in range(6):
                m.box((sx * 0.78, -0.4 + 0.16 * k, 0.9), (0.24, 0.05, 1.1), "gunmetal", 0)
        m.cyl((0, 0.15, 1.82), 0.2, 1.1, "paint_green" if s == 1 else "paint_grey", "x", 10)
        for bx in (-0.4, 0.0, 0.4):
            insulator(m, bx, -0.25, 1.65)
        m.box((0, -0.515, 1.2), (0.5, 0.03, 0.3), "black", 0)
        for k in range(4):
            m.box((-0.15 + 0.1 * k, -0.54, 1.2), (0.05, 0.02, 0.05), ["glow:green*3", "glow:green*3", "pulse:amber*4", "pulse:red*5"][k], 0)
        m.sign("sticker_volt", (0, -0.52, 0.65), width=0.34, housing=None, power=0.4)
        m.pop()
    # busbar gantry and the mast behind
    for x in (0.6, 6.2):
        m.box((x, 3.9, 1.6), (0.14, 0.14, 3.1), "galv", 0)
    m.box((3.4, 3.9, 3.15), (5.9, 0.14, 0.14), "galv", 0)
    for x in (1.3, 1.9, 2.5, 4.2, 4.8, 5.4):
        insulator(m, x, 3.9, 3.2, 0.35)
    mx, my = 3.3, 4.2
    for sx in (-1, 1):
        for sy in (-1, 1):
            m.rod((mx + sx * 0.45, my + sy * 0.45, 0.1), (mx + sx * 0.12, my + sy * 0.12, 6.6), 0.045, "gunmetal", 4)
    for i in range(7):
        z0, z1 = 0.3 + i * 0.9, 0.3 + (i + 1) * 0.9
        r0, r1 = 0.45 - 0.33 * z0 / 6.6, 0.45 - 0.33 * z1 / 6.6
        for k, (ax, ay, bx, by) in enumerate(((-1, -1, 1, -1), (1, -1, 1, 1), (1, 1, -1, 1), (-1, 1, -1, -1))):
            m.rod((mx + ax * r0, my + ay * r0, z0), (mx + bx * r1, my + by * r1, z1), 0.02, "gunmetal", 3, cap=False)
            m.rod((mx + ax * r1, my + ay * r1, z1), (mx + bx * r1, my + by * r1, z1), 0.02, "gunmetal", 3, cap=False)
    for z, w in ((5.6, 2.2), (6.4, 1.6)):
        m.box((mx, my, z), (w, 0.1, 0.1), "galv", 0)
        for s in (-1, 1):
            insulator(m, mx + s * w / 2 * 0.9, my, z + 0.04, 0.3)
            m.cable((mx + s * w / 2 * 0.9, my, z + 0.36), (mx + s * 3.3, my - 0.6 * s, 4.9), 0.45, 0.028, 1)
    m.box((mx, my, 6.75), (0.16, 0.16, 0.18), "pulse:red*7", 0)
    m.halo((mx, my - 0.15, 6.75), 1.4, "red", 0.4)
    for s, (x, z) in ((1.0, (1.7, 2.45)), (1.15, (4.6, 2.75))):
        for k, bx in enumerate((-0.4, 0.0, 0.4)):
            m.cable((x + bx * s, 2.6 - 0.25 * s + (0.3 if x > 3 else 0), z), (x + 0.3 + bx, 3.9, 3.55), 0.2, 0.025)
    # relay cabinet, cable trench, one working lamp
    m.box((6.25, 1.2, 0.75), (0.8, 0.55, 1.3), "paint_grey", 0.05)
    m.sign("screen_wave", (6.25, 0.9, 1.0), width=0.45, power=1.2, depth=0.03)
    m.box((6.25, 1.2, 1.46), (0.95, 0.7, 0.08), "corrugated_rust", 0, turn=(8, 0, 0))
    for k in range(4):
        m.pipe([(1.0 + 0.1 * k, 0.6, 0.15), (2.6 + 0.08 * k, 1.1 + 0.1 * k, 0.15), (5.8, 1.0 + 0.09 * k, 0.15)], 0.04, ["rubber", "copper", "rubber", "paint_yellow"][k], 4, joints=False)
    m.rod((0.55, 0.6, 0.1), (0.55, 0.6, 3.0), 0.05, "gunmetal", 6)
    m.box((0.65, 0.6, 3.05), (0.4, 0.26, 0.14), "gunmetal", 0.03)
    m.box((0.68, 0.6, 2.97), (0.26, 0.18, 0.04), "glow:amber*5", 0)
    m.halo((0.68, 0.45, 2.9), 1.0, "amber", 0.3)
    m.pool((1.4, 1.0, 0.13), 3.2, "amber", 0.22)
    m.halo((3.2, 2.0, 1.4), 2.6, "cyan", 0.06)
    return done(m)


def lattice(m, cx, cy, z0, z1, r0, r1, bays, leg=0.08, brace=0.028, surface="rust"):
    corners = ((-1, -1), (1, -1), (1, 1), (-1, 1))
    for sx, sy in corners:
        m.rod((cx + sx * r0, cy + sy * r0, z0), (cx + sx * r1, cy + sy * r1, z1), leg, surface, 6)
    for i in range(bays):
        ta, tb = i / bays, (i + 1) / bays
        ra, rb = r0 + (r1 - r0) * ta, r0 + (r1 - r0) * tb
        za, zb = z0 + (z1 - z0) * ta, z0 + (z1 - z0) * tb
        for k in range(4):
            (ax, ay), (bx, by) = corners[k], corners[(k + 1) % 4]
            m.rod((cx + ax * ra, cy + ay * ra, za), (cx + bx * rb, cy + by * rb, zb), brace, surface, 4, cap=False)
            m.rod((cx + bx * ra, cy + by * ra, za), (cx + ax * rb, cy + ay * rb, zb), brace, surface, 4, cap=False)
            m.rod((cx + ax * rb, cy + ay * rb, zb), (cx + bx * rb, cy + by * rb, zb), brace * 1.3, surface, 4, cap=False)


def painted_eye(m, cx, cy, z, r):
    """Brushed round the front of a tank: white almond, orange iris, a lid line and runs of paint."""
    def at(a, h, out=0.0):
        return (cx + (r + out) * math.sin(a), cy - (r + out) * math.cos(a), z + h)

    def band(a0, a1, low, high, surface, out, n=14):
        for i in range(n):
            a, b = a0 + (a1 - a0) * i / n, a0 + (a1 - a0) * (i + 1) / n
            m.quad(at(a, low(a), out), at(b, low(b), out), at(b, high(b), out), at(a, high(a), out), surface)

    half = 0.72

    def lid(a):
        return 0.55 * max(0.0, 1 - (a / half) ** 2)

    def disc(radius):
        return lambda a: math.sqrt(max(0.0, radius ** 2 - (a * r) ** 2))

    band(-half, half, lambda a: -lid(a), lid, "paint_white", 0.012)
    iris, pupil = disc(0.42), disc(0.2)
    band(-0.224, 0.224, lambda a: -iris(a), iris, "paint_orange", 0.024, 10)
    band(-0.106, 0.106, lambda a: -pupil(a), pupil, "paint_black", 0.036, 8)
    m.box(at(0.04, 0.09, 0.05), (0.08, 0.02, 0.08), "glow:white*3", 0)
    for s in (-1, 1):
        band(-half - 0.06, half + 0.06, lambda a: s * lid(a * 0.92) - 0.05, lambda a: s * lid(a * 0.92) + 0.07, "paint_black",
             0.03 + 0.002 * s)
    for a, drop in ((-0.4, 0.55), (-0.08, 0.3), (0.33, 0.75)):
        band(a, a + 0.035, lambda t: -lid(a) - drop, lambda t: -lid(a), "paint_black", 0.02, 1)
    band(-half, half, lambda a: lid(a) + 0.22, lambda a: lid(a) + 0.34, "paint_red", 0.02)


def water_tower():
    m = new("water_tower", 201)
    cx, cy = 2.0, 2.0
    lattice(m, cx, cy, 0.1, 6.6, 1.8, 1.35, 3, 0.11, 0.035)
    for sx in (-1, 1):
        for sy in (-1, 1):
            m.box((cx + sx * 1.75, cy + sy * 1.75, 0.15), (0.5, 0.5, 0.3), "concrete", 0.04)
    # platform, tank
    m.box((cx, cy, 6.7), (3.8, 3.8, 0.18), "gunmetal", 0.03)
    m.lathe((cx, cy, 6.8), [(1.3, 0), (1.72, 0.3), (1.85, 1.3), (1.85, 2.5), (1.7, 3.2), (0.8, 3.75), (0.16, 3.95), (0, 3.97)], "paint_teal", 18)
    for z, r in ((7.6, 1.86), (9.95, 1.73)):
        m.cyl((cx, cy, z), r + 0.02, 0.12, "rust", sides=18, cap=False)
    for k in range(14):
        a = k * math.tau / 14
        x, y = cx + math.cos(a) * 1.92, cy + math.sin(a) * 1.92
        m.box((x, y, 7.25), (0.05, 0.05, 0.95), "paint_yellow", 0)
        b = (k + 1) * math.tau / 14
        m.rod((x, y, 7.72), (cx + math.cos(b) * 1.92, cy + math.sin(b) * 1.92, 7.72), 0.03, "paint_yellow", 4)
    # the eye that watches the street, and the answer to it
    painted_eye(m, cx, cy, 8.55, 1.875)
    m.sign("graffiti_1", (cx + 1.93, cy, 8.4), width=2.0, facing="+x", housing=None, power=0)
    m.sign("graffiti_2", (cx - 1.93, cy, 8.7), width=1.8, facing="-x", housing=None, power=0)
    m.sign("graffiti_0", (cx, cy + 1.93, 8.5), width=2.0, facing="+y", housing=None, power=0)
    m.box((cx + 0.4, cy - 0.3, 10.62), (0.7, 0.7, 0.2), "rust", 0.04)
    antenna(m, cx + 0.5, cy - 0.2, 10.6, 0.9, 2)
    ladder(m, cx - 0.9, 6.8, 10.3, cy - 1.95)
    ladder(m, cx + 1.3, 0.0, 6.7, cy - 1.75)
    # the home slung underneath
    h = (cx - 1.15, cy - 0.95, cx + 0.95, cy + 0.95)
    block(m, h, 3.35, 5.5, "corrugated_ochre", 0.04)
    m.box((cx - 0.1, cy, 3.3), (2.4, 2.4, 0.1), "wood", 0)
    m.box((cx - 0.1, cy - 0.1, 5.62), (2.45, 2.35, 0.09), "corrugated_rust", 0, turn=(6, 0, 0))
    for x in (h[0] + 0.1, h[2] - 0.1):
        for y in (h[1] + 0.1, h[3] - 0.1):
            m.rod((x, y, 5.5), (x, y, 6.65), 0.04, "gunmetal", 4)
    with side(m, h, "s"):
        win(m, 0.65, 4.55, 0.8, 0.75, 1.0, cells=(2, 1), dress="box")
        m.box((1.55, -0.04, 4.3), (0.6, 0.06, 1.7), "paint_red", 0)
    with side(m, h, "e"):
        win(m, 0.95, 4.5, 0.8, 0.7, 1.0, dress="hood")
    with side(m, h, "w"):
        win(m, 0.95, 4.5, 0.6, 0.6, 0.5, dress="sill")
    lantern(m, cx + 0.95, cy - 1.15, 4.9, "amber", 0.13, glow=0.35)
    washing(m, (cx - 1.6, cy - 1.5, 3.3), (cx + 1.6, cy - 1.5, 3.4), 0.2, 0.6)
    m.pipe([(cx, cy + 1.2, 6.7), (cx, cy + 1.4, 5.8), (cx, cy + 1.4, 0.4), (cx + 0.4, cy + 1.7, 0.3)], 0.12, "rust", 8)
    m.cyl((cx + 0.4, cy + 1.7, 0.45), 0.2, 0.05, "paint_red", "y", 10)
    barrel(m, cx - 0.9, cy - 0.3, 0)
    crate(m, cx + 0.2, cy + 0.2, 0, 0.6)
    m.cable((cx - 1.0, cy + 0.9, 5.4), (cx - 1.7, cy + 1.7, 0.2), 0.3, 0.025, 3)
    m.pool((cx, cy - 1.6, 0), 3.0, "amber", 0.18, 2.0)
    return done(m)


def skybridge():
    m = new("skybridge", 211)
    W, D = 14, 2
    # legs at both ends only
    for x in (0.45, 13.55):
        lattice(m, x, 1.0, 0.1, 4.7, 0.36, 0.36, 4, 0.07, 0.025)
        m.box((x, 1.0, 0.12), (0.95, 0.95, 0.24), "concrete", 0.04)
    m.sign("hazard", (0.45, 0.58, 0.9), width=0.8, housing=None, power=0)
    m.sign("poster_volt", (13.55, 0.58, 1.6), width=0.6, housing=None, power=0)
    ladder(m, 13.55, 0.2, 5.0, 0.4)
    # deck and trusses
    for y in (0.12, 1.88):
        m.box((7.0, y, 4.75), (14.0, 0.16, 0.24), "rust", 0.02)
        m.box((7.0, y, 5.98), (14.0, 0.09, 0.09), "gunmetal", 0)
        for i in range(12):
            x0, x1 = i * 14 / 12, (i + 1) * 14 / 12
            m.box((x0 + 0.03, y, 5.45), (0.07, 0.07, 1.05), "gunmetal", 0)
            if y > 1:
                m.rod((x0, y, 4.9), (x1, y, 5.95), 0.03, "rust", 4)
        m.box((13.97, y, 5.45), (0.07, 0.07, 1.05), "gunmetal", 0)
    x = 0.0
    while x < 13.9:
        w = m.rng.uniform(0.5, 1.3)
        w = min(w, 14 - x)
        m.box((x + w / 2, 1.0, 4.9), (w - 0.03, 1.85, 0.08), m.rng.choice(["wood", "wood", "panels", "corrugated", "rust"]), 0)
        x += w
    for i, (x, w, s) in enumerate(((1.6, 1.4, "corrugated_blue"), (4.0, 0.9, "tarp_green"), (6.2, 1.1, "paint_red"), (11.3, 1.6, "corrugated_rust"), (12.9, 1.0, "tarp_blue"))):
        m.box((x, 0.09, 5.43), (w, 0.04, 0.8 + 0.1 * (i % 2)), s, 0, turn=(0, m.rng.uniform(-4, 4), 0))
    m.pipe([(0.1, 1.0, 4.69), (6.0, 1.0, 4.69), (6.3, 0.5, 4.69), (13.9, 0.5, 4.69)], 0.07, "galv", 6)
    # the stall in the middle
    for x in (7.6, 10.0):
        for y in (0.7, 1.8):
            m.box((x, y, 6.0), (0.07, 0.07, 2.2), "wood", 0)
    m.box((8.8, 1.05, 7.12), (2.8, 1.8, 0.07), "tarp_orange", 0, turn=(10, 0, 0))
    m.box((8.8, 0.85, 5.4), (2.3, 0.5, 0.9), "wood", 0.03)
    m.box((8.8, 0.8, 5.88), (2.5, 0.65, 0.07), "steel", 0.01)
    for k in range(7):
        x = 7.85 + k * 0.32
        m.cyl((x, 0.75, 6.02), 0.1, 0.18, m.rng.choice(["food", "plastic_red", "paint_teal", "brass", "plastic_yellow"]), sides=8)
    m.box((8.8, 1.75, 5.9), (2.0, 0.2, 0.06), "wood", 0)
    for k in range(5):
        m.box((8.1 + k * 0.35, 1.75, 6.05), (0.24, 0.16, 0.24), m.rng.choice(["plastic_blue", "rust", "paint_white"]), 0)
    m.sign("shop_tea", (8.8, 0.15, 6.85), width=1.8, power=1.5, depth=0.1)
    for x in (7.7, 9.9):
        lantern(m, x, 0.3, 6.35, "amber", 0.14, glow=0.3)
    # posts, lanterns, laundry
    for x in (0.1, 3.5, 7.3, 10.4, 13.9):
        m.box((x, 0.14, 6.3), (0.07, 0.07, 2.6), "gunmetal", 0)
    for a, b, n in ((0.1, 3.5, 4), (3.5, 7.3, 5), (10.4, 13.9, 4)):
        string_lights(m, (a, 0.12, 7.55), (b, 0.12, 7.55), n, 0.35, ["amber", "red", "warm"])
    washing(m, (0.6, 1.8, 6.9), (6.8, 1.8, 6.9), 0.25, 0.8)
    for x in (0.6, 6.8):
        m.box((x, 1.82, 6.4), (0.06, 0.06, 1.1), "gunmetal", 0)
    for x in (2.2, 2.9):
        crate(m, x, 1.5, 4.94, 0.45)
    pot(m, 12.4, 1.5, 4.94)
    pot(m, 0.6, 0.5, 4.94, 0.8)
    barrel(m, 11.3, 1.5, 4.94, "paint_blue", 0.75, 0.26)
    cat(m, 5.0, 0.12, 6.03, 0)
    m.cable((0.2, 0.2, 4.72), (13.8, 0.3, 4.75), 0.05, 0.025, 3)
    m.pool((8.8, 0.3, 4.93), 2.6, "amber", 0.25, 1.4)
    m.light((8.8, 0.3, 6.4), "amber", 1.2, 4.5)
    return done(m)


def watch_mast():
    m = new("watch_mast", 221)
    cx, cy = 1.5, 1.5
    for sx in (-1, 1):
        for sy in (-1, 1):
            m.box((cx + sx * 1.25, cy + sy * 1.25, 0.15), (0.45, 0.45, 0.3), "concrete", 0.04)
    lattice(m, cx, cy, 0.2, 10.6, 1.25, 0.55, 7, 0.075, 0.026, "rust")
    ladder(m, cx, 0.1, 10.7, cy - 0.3)
    # crow's nest
    m.box((cx, cy, 10.7), (2.8, 2.8, 0.14), "wood", 0.02)
    for x in (-1.3, 1.3):
        m.rod((cx + x * 0.5, cy, 9.7), (cx + x, cy, 10.65), 0.04, "rust", 4)
        m.rod((cx, cy + x * 0.5, 9.7), (cx, cy + x, 10.65), 0.04, "rust", 4)
    for k in range(4):
        m.push((cx, cy, 10.77), k * 90)
        for i in range(5):
            m.box((-1.35 + i * 0.675, -1.35, 0.5), (0.06, 0.06, 1.0), "gunmetal", 0)
        m.box((0, -1.35, 1.0), (2.76, 0.08, 0.08), "gunmetal", 0)
        if k != 1:
            m.box((0.3, -1.37, 0.42), (1.5, 0.04, 0.65), ["corrugated_rust", "", "corrugated_blue", "tarp_green"][k], 0)
        m.pop()
    for sx in (-1, 1):
        m.box((cx + sx * 1.0, cy + 1.0, 11.8), (0.08, 0.08, 2.1), "gunmetal", 0)
    m.box((cx, cy + 0.55, 12.9), (2.7, 1.8, 0.07), "corrugated_rust", 0, turn=(-9, 0, 0))
    lattice(m, cx, cy + 0.8, 12.9, 13.9, 0.18, 0.08, 2, 0.035, 0.015, "galv")
    m.box((cx, cy + 0.8, 14.0), (0.16, 0.16, 0.18), "pulse:red*7", 0)
    m.halo((cx, cy + 0.65, 14.0), 1.5, "red", 0.4)
    dish(m, cx + 0.95, cy + 0.6, 12.9, 0.6, 60, 0.2)
    dish(m, cx - 0.9, cy + 0.8, 13.0, 0.4, -110, 0.2)
    m.push((cx, cy, 8.4), 200)
    dish(m, 0, -0.75, 0, 0.55, 0, 0.25)
    m.pop()
    # the watcher's things
    crate(m, cx + 0.8, cy + 0.8, 10.77, 0.45)
    m.box((cx - 0.75, cy + 0.6, 11.05), (0.5, 0.5, 0.08), "cloth_red", 0.02)
    m.box((cx - 0.75, cy + 0.85, 11.35), (0.5, 0.08, 0.55), "cloth_red", 0.02)
    m.cyl((cx - 0.2, cy + 0.9, 10.95), 0.06, 0.34, "plastic_yellow", sides=6)
    # the spot lamp and its beam into the street
    m.rod((cx - 0.8, cy - 1.35, 11.77), (cx - 0.8, cy - 1.45, 12.05), 0.05, "gunmetal", 5)
    m.cyl((cx - 0.8, cy - 1.6, 12.05), 0.24, 0.42, "paint_black", sides=10, turn=(58, 0, 0))
    m.cyl((cx - 0.8, cy - 1.78, 11.94), 0.19, 0.03, "glow:white*6", sides=10, turn=(58, 0, 0))
    m.halo((cx - 0.8, cy - 1.95, 11.9), 0.8, "white", 0.2)
    for k in range(10):
        a, b = k * math.tau / 10, (k + 1) * math.tau / 10
        c = [v * 0.028 for v in nk.linear(nk.LIGHTS["white"])]
        top, foot = Vector((cx - 0.8, cy - 1.8, 11.93)), Vector((cx - 0.8, cy - 6.0, 0.05))
        m.face([foot + Vector((1.5 * math.cos(a), 1.5 * math.sin(a), 0)), foot + Vector((1.5 * math.cos(b), 1.5 * math.sin(b), 0)),
                top + Vector((0.08 * math.cos(b), 0.08 * math.sin(b), 0)), top + Vector((0.08 * math.cos(a), 0.08 * math.sin(a), 0))],
               c, None, True, "nk_glow", [(0.5, 1.0), (0.5, 1.0), (0.5, 0.62), (0.5, 0.62)])
    m.pool((cx - 0.8, cy - 6.0, 0), 3.4, "white", 0.09)
    # base: a shut box of relays
    m.box((cx + 0.4, cy + 0.3, 0.7), (0.8, 0.6, 1.3), "paint_grey", 0.05)
    m.sign("screen_boot", (cx + 0.4, cy - 0.02, 0.95), width=0.45, power=1.2, depth=0.03)
    m.sign("shop_signal", (cx, cy - 1.0, 3.0), width=1.7, power=1.4, depth=0.1)
    m.cable((cx + 0.4, cy + 0.6, 1.3), (cx + 0.3, cy + 0.6, 10.6), 0.1, 0.035, 3)
    return done(m)


BUILDERS = (noodle_house, strongbox, clinic, general_store, chrome_shop, last_shift_bar, capsule_hotel, stack_homes_a,
            stack_homes_b, stack_homes_c, tenement_a, tenement_b, workshop, low_shack_a, low_shack_b, low_shack_c,
            line_office, gatehouse, substation, water_tower, skybridge, watch_mast)

if __name__ == "__main__":
    nk.run("town", {f.__name__: f for f in BUILDERS})
