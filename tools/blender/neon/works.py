"""Works kit: the Line, the industry and the skill objects. See nk.py.

Every builder works round the middle of its footprint (x in -W/2..W/2, y in -D/2..D/2, front at -y).
A salvage node is built twice from one function: live (the prize showing and a small light that says "use me") and
`_spent` (stripped, dark, the same footprint).
"""

import math
import os
import sys
import zlib

sys.path.insert(0, os.path.dirname(__file__))
import nk  # noqa: E402

BUILDERS = {}
TAU = math.tau


# -- registering ------------------------------------------------------------------------------------------------------
def _model(name, w, d, grime=1.0, centred=True):
    m = nk.Model(name, zlib.crc32(name.replace("_spent", "").encode()) % 10000, grime)
    if centred:
        m.push(((w - 1) / 2, (d - 1) / 2, 0))
    return m


def prop(w, d, grime=1.0, centred=True):
    def register(f):
        def build():
            m = _model(f.__name__, w, d, grime, centred)
            f(m)
            return m
        BUILDERS[f.__name__] = build
        return f
    return register


def salvage(w, d):
    def register(f):
        for name, live in ((f.__name__, True), (f.__name__ + "_spent", False)):
            def build(name=name, live=live):
                m = _model(name, w, d)
                f(m, live)
                return m
            BUILDERS[name] = build
        return f
    return register


# -- pieces -----------------------------------------------------------------------------------------------------------
def glint(m, p, colour="amber", size=0.7, power=0.4):
    """The small light that says "use me"."""
    m.ball(p, 0.055, "pulse:%s*5" % colour, 6, 4)
    m.halo((p[0], p[1] - 0.08, p[2]), size, colour, power)


def ring(m, c, radius, thick, surface, axis="z", n=12, sides=5, arc=1.0):
    pts = []
    for k in range(int(n * arc) + 1):
        a = TAU * k / n
        u, v = radius * math.cos(a), radius * math.sin(a)
        d = {"z": (u, v, 0), "x": (0, u, v), "y": (u, 0, v)}[axis]
        pts.append((c[0] + d[0], c[1] + d[1], c[2] + d[2]))
    for a, b in zip(pts, pts[1:]):
        m.rod(a, b, thick, surface, sides, cap=False)


def gear(m, c, radius, thick, surface, teeth=10, axis="z", turn=0, hub="black"):
    out = []
    for k in range(teeth):
        for f, r in ((0.0, 0.8), (0.18, 1.0), (0.45, 1.0), (0.63, 0.8)):
            a = TAU * (k + f) / teeth
            out.append((radius * r * math.cos(a), radius * r * math.sin(a)))
    m.push(c, turn)
    off = {"z": (0, 0, -thick / 2), "y": (0, -thick / 2, 0), "x": (-thick / 2, 0, 0)}[axis]
    m.prism(out, thick, surface, off, axis=axis)
    if hub:
        m.cyl((0, 0, 0), radius * 0.28, thick * 1.35, hub, axis, 8)
    m.pop()


def wheel(m, c, radius, width, axis="x", tyre="rubber", hub="steel", sides=14):
    m.cyl(c, radius, width, tyre, axis, sides)
    m.cyl(c, radius * 0.55, width * 1.08, hub, axis, 10)
    m.cyl(c, radius * 0.16, width * 1.3, "black", axis, 6)


def mound(m, c, rx, ry, h, surface, n=11, rings=3, jitter=0.18):
    """An irregular heap."""
    rows = []
    for j in range(rings):
        t = j / rings
        row = []
        for k in range(n):
            a = TAU * (k + 0.5 * (j % 2)) / n
            s = (1 - t ** 1.4) * (1 + (m.rng.uniform(-jitter, jitter) if j else m.rng.uniform(-jitter, 0)))
            row.append((c[0] + rx * s * math.cos(a), c[1] + ry * s * math.sin(a),
                        c[2] + h * t * (1 + m.rng.uniform(-jitter, jitter) * (j > 0))))
        rows.append(row)
    top = (c[0] + m.rng.uniform(-rx, rx) * 0.15, c[1] + m.rng.uniform(-ry, ry) * 0.15, c[2] + h)
    for lo, hi in zip(rows, rows[1:]):
        for k in range(n):
            q = (k + 1) % n
            for tri in ((lo[k], lo[q], hi[k]), (lo[q], hi[q], hi[k])):
                colour, uv, lit = m.surface(surface)
                m.face(list(tri), colour, uv, lit)
    for k in range(n):
        colour, uv, lit = m.surface(surface)
        m.face([rows[-1][k], rows[-1][(k + 1) % n], top], colour, uv, lit)


def scatter(m, c, rx, ry, n, surfaces, size=(0.15, 0.5), thick=(0.03, 0.14), tilt=35, lift=0.0):
    """Loose plates, offcuts and blocks."""
    r = m.rng
    for _ in range(n):
        a, q = r.uniform(0, TAU), math.sqrt(r.random())
        sx, sy, sz = r.uniform(*size), r.uniform(*size) * 0.6, r.uniform(*thick)
        m.box((c[0] + rx * q * math.cos(a), c[1] + ry * q * math.sin(a), c[2] + sz / 2 + r.uniform(0, lift)), (sx, sy, sz),
              r.choice(surfaces), 0, turn=(r.uniform(-tilt, tilt), r.uniform(-tilt, tilt), r.uniform(0, 180)))


def bars(m, c, rx, ry, n, surface="rust", length=(0.4, 1.1), radius=0.03, rise=0.5):
    """Girder ends and pipe offcuts poking out."""
    r = m.rng
    for _ in range(n):
        a = r.uniform(0, TAU)
        p = (c[0] + rx * 0.6 * r.uniform(-1, 1), c[1] + ry * 0.6 * r.uniform(-1, 1), c[2])
        q = r.uniform(*length)
        m.rod(p, (p[0] + q * math.cos(a), p[1] + q * math.sin(a), p[2] + r.uniform(0.05, rise)), radius, surface, 5)


def ladder(m, x, y, z0, z1, surface="galv", width=0.4, facing="x"):
    d = (width / 2, 0) if facing == "x" else (0, width / 2)
    for s in (-1, 1):
        m.rod((x + s * d[0], y + s * d[1], z0), (x + s * d[0], y + s * d[1], z1), 0.025, surface, 4)
    z = z0 + 0.3
    while z < z1:
        m.rod((x - d[0], y - d[1], z), (x + d[0], y + d[1], z), 0.016, surface, 4)
        z += 0.36


def stripes(m, c, width, height=None, facing="-y"):
    m.sign("hazard", c, width=width, facing=facing, housing=None, power=0)


def rag(m, p, drop=0.45, surface="tarp_orange", wide=0.3):
    """A salvager's claim rag tied to something: the low tiers' colour."""
    x, y, z = p
    m.quad((x, y, z - drop), (x + wide * 0.7, y - 0.05, z - drop * 0.8), (x + wide, y - 0.02, z - 0.04), (x, y, z), surface, True)


def legs(m, w, d, z, surface="gunmetal", r=0.045, inset=0.1, c=(0, 0)):
    for sx in (-1, 1):
        for sy in (-1, 1):
            m.rod((c[0] + sx * (w / 2 - inset), c[1] + sy * (d / 2 - inset), 0),
                  (c[0] + sx * (w / 2 - inset), c[1] + sy * (d / 2 - inset), z), r, surface, 6)


def drum(m, p, surface="paint_red", r=0.3, h=0.85):
    m.cyl((p[0], p[1], p[2] + h / 2), r, h, surface, sides=10)
    for z in (0.08, h * 0.5, h - 0.06):
        m.cyl((p[0], p[1], p[2] + z), r + 0.015, 0.04, "rust", sides=10, cap=False)
    m.cyl((p[0], p[1], p[2] + h + 0.005), r * 0.82, 0.01, "black", sides=10)


def smoke(m, p, n=3, size=0.5):
    for i in range(n):
        m.halo((p[0] + 0.12 * i, p[1], p[2] + i * size * 0.65), size * (1 + i * 0.4), "white", 0.035)


# =====================================================================================================================
# Salvage sources: rust and cloth at the bottom of the ladder, sealed, humming and lit at the top.
# =====================================================================================================================
@salvage(2, 2)
def slag_heap(m, live):
    """1: scrap steel. A rusty pile, girder ends, a car door, a claim rag."""
    mound(m, (0, 0.05, 0), 0.98, 0.92, 0.75 if live else 0.34, "rust")
    if live:
        mound(m, (0.25, 0.2, 0.3), 0.55, 0.5, 0.65, "concrete_dark")
        scatter(m, (0, 0, 0.35), 0.75, 0.7, 16, ["rust", "corrugated_rust", "steel", "paint_teal"], (0.2, 0.55), lift=0.35)
        bars(m, (0, 0, 0.45), 0.7, 0.7, 7, "steel", (0.45, 0.8), 0.035, 0.7)
        m.box((-0.45, -0.55, 0.45), (0.62, 0.09, 0.66), "paint_orange", 0.04, turn=(-24, 8, 14))
        m.box((-0.43, -0.63, 0.6), (0.4, 0.03, 0.24), "glass", 0, turn=(-24, 8, 14))
        m.rod((0.45, -0.15, 0.4), (0.62, -0.2, 1.55), 0.035, "rust", 6)
        rag(m, (0.62, -0.2, 1.55))
        glint(m, (0.1, -0.45, 0.82))
        m.pool((0, -0.5, 0), 2.2, "amber", 0.12)
    else:
        scatter(m, (0, 0, 0.02), 0.95, 0.9, 12, ["concrete_dark", "black", "rust"], (0.1, 0.3), (0.02, 0.06))
        m.rod((0.45, -0.15, 0), (0.55, -0.2, 0.8), 0.035, "rust", 6)


@salvage(6, 3)
def wreck_truck(m, live):
    """1: a Sunfield service truck on flat tyres."""
    body = "paint_yellow" if live else "rust"
    for x in (-2.0, 1.1, 2.0):
        for y in (-0.85, 0.85):
            if live or x == 2.0:
                wheel(m, (x, y, 0.42), 0.46, 0.34, "y", "rubber", "rust")
            else:
                m.cyl((x, y, 0.18), 0.2, 0.3, "rust", "y", 8)
    m.box((0, 0, 0.55), (5.4, 1.2, 0.22), "gunmetal")
    # cab, facing -x, leaning
    m.prism([(-2.85, 0.6), (-1.35, 0.6), (-1.35, 2.25), (-2.25, 2.25), (-2.55, 1.6), (-2.85, 1.45)], 1.9, body,
            (0, -0.95, 0), axis="y")
    m.box((-1.9, -0.965, 1.82), (0.8, 0.02, 0.55), "glass", 0)
    m.quad((-2.57, -0.82, 1.63), (-2.57, 0.82, 1.63), (-2.29, 0.82, 2.18), (-2.29, -0.82, 2.18), "glass", True)
    m.box((-1.9, -0.98, 1.15), (0.8, 0.04, 0.06), "gunmetal", 0)
    m.sign("sticker_volt", (-1.9, -0.975, 0.95), width=0.34, housing=None, power=0)
    m.box((-2.9, 0, 0.75), (0.14, 1.9, 0.24), "gunmetal")
    # the flatbed and its kit
    m.box((0.85, 0, 0.8), (3.8, 1.9, 0.14), "corrugated_rust")
    for y in (-0.93, 0.93):
        if live or y > 0:
            m.box((0.85, y, 1.12), (3.8, 0.07, 0.5), body, 0.02)
    if live:
        stripes(m, (1.6, -0.975, 1.12), 1.6)
        m.box((-0.4, 0.1, 1.45), (0.9, 1.3, 1.1), "paint_white", 0.05)
        m.vent((-0.4, -0.57, 1.45), (0.6, 0.6))
        for i in range(3):
            ring(m, (0.75 + i * 0.12, 0.2, 1.02 + i * 0.14), 0.42, 0.05, "copper", "z", 12)
        m.box((2.15, 0.1, 1.2), (1.0, 1.4, 0.65), "panels", 0.04, turn=8)
        bars(m, (1.5, 0, 1.3), 1.0, 0.6, 6, "rust", (0.6, 1.2), 0.04, 0.5)
        m.rod((0.2, 0.6, 0.9), (0.2, 0.6, 2.75), 0.05, "gunmetal")
        m.pipe([(0.2, 0.6, 2.75), (1.8, 0.5, 3.0)], 0.05, "paint_yellow")
        m.cable((1.8, 0.5, 3.0), (1.9, 0.1, 1.55), 0.1, 0.018)
        m.box((-1.75, 0, 2.33), (0.3, 0.9, 0.12), "black")
        m.box((-1.75, -0.2, 2.42), (0.2, 0.25, 0.1), "flicker:amber*5", 0)
        glint(m, (0.75, -0.85, 1.55), size=1.1)
        rag(m, (0.2, 0.55, 2.7))
        m.pool((0.5, -1.4, 0), 3.0, "amber", 0.1)
    else:
        for x in (-0.6, 0.6, 1.8):
            m.rod((x, -0.9, 0.85), (x, 0.9, 0.85), 0.05, "rust")
        scatter(m, (1.0, -0.8, 0.0), 1.8, 0.55, 10, ["rust", "black"], (0.2, 0.5), (0.02, 0.06), 12)


@salvage(1, 1)
def cable_spool(m, live):
    """5: copper wire. A great drum of it on its side."""
    for x in (-0.34, 0.34):
        m.cyl((x, 0, 0.55), 0.52, 0.09, "wood", "x", 14)
        m.cyl((x * 1.16, 0, 0.55), 0.13, 0.02, "rust", "x", 8)
        for a in range(0, 180, 60):
            m.box((x * 1.15, 0, 0.55), (0.02, 0.95, 0.06), "rust", 0, turn=(a, 0, 0))
    m.cyl((0, 0, 0.55), 0.17, 0.62, "wood", "x", 8)
    for y in (-0.36, 0.36):
        m.box((0, y, 0.05), (0.74, 0.12, 0.1), "concrete_dark")
    if live:
        for i in range(6):
            ring(m, (-0.23 + i * 0.092, 0, 0.55), 0.38, 0.052, "copper", "x", 14)
        m.cable((0.1, -0.3, 0.8), (0.4, -0.47, 0.04), -0.06, 0.04, 1, "copper")
        rag(m, (-0.4, -0.1, 1.06), 0.3, wide=0.24)
        glint(m, (0.05, -0.44, 0.78), size=0.6)
        m.pool((0, -0.4, 0), 1.5, "amber", 0.14)
    else:
        m.cable((0.1, -0.15, 0.45), (0.35, -0.45, 0.03), 0.05, 0.012, 1, "black")


@salvage(1, 1)
def combiner(m, live):
    """5: a solar combiner box forced open on its post."""
    m.box((0, 0.1, 0.08), (0.7, 0.55, 0.16), "concrete")
    for x in (-0.22, 0.22):
        m.rod((x, 0.18, 0.1), (x, 0.18, 1.55), 0.035, "galv")
    m.box((0, 0.12, 1.05), (0.72, 0.24, 0.85), "paint_grey", 0.03)
    m.box((0, -0.005, 1.05), (0.6, 0.02, 0.73), "black", 0)
    m.box((0, 0.1, 1.55), (0.82, 0.42, 0.06), "paint_yellow", 0.01, turn=(-10, 0, 0))
    door = (-0.55, -0.22, 1.05)
    m.box(door, (0.05, 0.48, 0.8), "paint_grey" if live else "rust", 0.01, turn=(0, 0, -28))
    m.sign("sticker_volt", (-0.585, -0.235, 1.2), width=0.18, facing=242, housing=None, power=0)
    if live:
        for i, c in enumerate(("plastic_red", "copper", "plastic_yellow", "copper")):
            x = -0.2 + i * 0.13
            m.box((x, -0.04, 1.28), (0.09, 0.07, 0.14), "composite", 0.01)
            m.cable((x, -0.06, 1.2), (x + 0.05, -0.14, 0.75), 0.12, 0.022, 1, c)
        m.cable((0.2, 0.1, 0.65), (0.42, -0.35, 0.03), 0.1, 0.03, 3, "copper")
        glint(m, (0.18, -0.08, 1.02), size=0.55)
    else:
        m.cable((0.0, -0.02, 0.9), (0.1, -0.1, 0.5), 0.05, 0.012, 2, "black")


@salvage(4, 3)
def tractor_wreck(m, live):
    """5: a dead tractor: two huge wheels, a long nose."""
    skin = "paint_red" if live else "rust"
    for y in (-0.85, 0.85):
        if live or y > 0:
            wheel(m, (0.9, y, 0.85), 0.88, 0.45, "y", "rubber", "paint_yellow" if live else "rust")
            wheel(m, (-1.35, y * 0.8, 0.45), 0.46, 0.28, "y", "rubber", "rust")
    if not live:
        m.box((0.9, -0.85, 0.2), (0.6, 0.4, 0.4), "concrete_dark")
        m.cyl((0.9, -0.85, 0.75), 0.35, 0.3, "rust", "y", 10)
    m.box((-0.2, 0, 0.62), (2.9, 0.62, 0.34), "gunmetal")
    m.prism([(-1.75, 0.75), (-0.1, 0.75), (-0.1, 1.55), (-1.45, 1.45), (-1.75, 1.2)], 0.7, skin, (0, -0.35, 0), axis="y")
    m.box((-1.77, 0, 1.0), (0.05, 0.52, 0.45), "black", 0)
    for z in (0.85, 1.0, 1.15):
        m.box((-1.8, 0, z), (0.03, 0.5, 0.04), "steel", 0)
    m.rod((-0.7, 0.15, 1.45), (-0.7, 0.15, 2.3), 0.07, "rust")
    for x, y in ((0.35, -0.5), (0.35, 0.5), (1.45, -0.5), (1.45, 0.5)):
        m.rod((x, y, 0.8), (x + (0.05 if x < 1 else -0.1), y, 2.35), 0.045, skin)
    if live:
        m.box((0.9, 0.0, 2.4), (1.4, 1.2, 0.1), skin, 0.03, turn=(3, -4, 0))
        m.box((0.9, 0.9, 1.75), (1.0, 0.1, 0.12), skin)
        m.box((-0.75, -0.39, 1.1), (0.75, 0.05, 0.5), "black", 0)
        for i in range(3):
            gear(m, (-0.98 + i * 0.24, -0.44, 1.06 + 0.12 * (i % 2)), 0.15, 0.06, "steel", 8, "y")
        m.pipe([(-0.5, -0.4, 1.3), (-0.2, -0.55, 1.45), (0.1, -0.45, 1.1)], 0.04, "copper")
        m.box((0.85, 0.1, 1.15), (0.5, 0.5, 0.18), "cloth_cream", 0.06)
        glint(m, (-0.6, -0.55, 1.42))
        rag(m, (0.35, -0.55, 2.2))
        m.pool((-0.7, -1.2, 0), 2.4, "amber", 0.11)
    else:
        m.box((-0.75, -0.37, 1.1), (0.75, 0.03, 0.5), "black", 0)
        scatter(m, (-0.8, -1.0, 0), 0.8, 0.4, 7, ["rust", "black"], (0.15, 0.4), (0.02, 0.06), 10)


@salvage(8, 4)
def combine_wreck(m, live):
    """10: a combine harvester: the wide toothed reel is the silhouette."""
    skin = "paint_green" if live else "rust"
    for y in (-1.0, 1.0):
        wheel(m, (-0.7, y * 1.05, 0.95), 0.95, 0.55, "y", "rubber", "paint_yellow" if live else "rust")
        wheel(m, (2.6, y * 0.9, 0.55), 0.55, 0.36, "y", "rubber", "rust")
    m.prism([(-1.6, 0.9), (3.4, 0.9), (3.6, 2.4), (1.4, 2.9), (-1.6, 2.6)], 1.7, skin, (0, -0.85, 0), axis="y")
    # cab
    m.box((-1.25, 0, 3.2), (1.2, 1.4, 1.1), "gunmetal", 0.04)
    m.box((-1.25, -0.715, 3.25), (1.0, 0.02, 0.8), "glass", 0)
    m.box((-1.87, 0, 3.25), (0.02, 1.2, 0.8), "glass", 0)
    m.box((-1.3, 0, 3.82), (1.45, 1.6, 0.14), skin, 0.04)
    # unloading auger
    m.pipe([(1.9, 0.5, 2.6), (1.9, 0.5, 3.4), (3.7, -0.9, 3.6)], 0.17, "paint_yellow" if live else "rust")
    # header reel across the front (-x)
    for y in (-1.85, 1.85):
        m.box((-3.25, y, 0.75), (1.1, 0.14, 0.8), "paint_yellow" if live else "rust", 0.02)
    m.box((-3.0, 0, 0.35), (1.0, 3.7, 0.14), "gunmetal")
    for i in range(15):
        m.rod((-3.45, -1.7 + i * 0.243, 0.33), (-3.95, -1.7 + i * 0.243, 0.2), 0.04, "steel", 4, top=0.005)
    m.cyl((-3.3, 0, 1.0), 0.09, 3.7, "gunmetal", "y", 8)
    for a in range(5 if live else 2):
        t = TAU * a / 5 + 0.3
        x, z = -3.3 + 0.55 * math.cos(t), 1.0 + 0.55 * math.sin(t)
        m.rod((x, -1.75, z), (x, 1.75, z), 0.05, "steel", 5)
        for y in (-1.7, 1.7):
            m.rod((-3.3, y, 1.0), (x, y, z), 0.035, "rust", 4)
    m.box((-2.0, 0, 1.2), (1.3, 0.8, 0.5), skin, 0.04, turn=(0, 24, 0))
    ladder(m, -1.9, -0.95, 0.4, 2.6)
    for x in (0.2, 1.3):
        m.box((x, -0.87, 1.85), (0.9, 0.04, 0.9), "black", 0)
    if live:
        gear(m, (0.2, -0.95, 1.85), 0.42, 0.08, "steel", 12, "y")
        gear(m, (1.2, -0.95, 1.7), 0.28, 0.08, "brass", 9, "y")
        ring(m, (1.2, -0.99, 1.7), 0.33, 0.03, "black", "y")
        m.cable((0.2, -0.95, 2.28), (1.2, -0.95, 2.0), 0.02, 0.03)
        m.box((2.5, -0.9, 1.7), (1.1, 0.07, 1.1), "corrugated_green", 0, turn=(0, 8, 0))
        m.sign("graffiti_2", (2.5, -0.945, 1.75), width=0.9, housing=None, power=0)
        glint(m, (0.75, -1.05, 2.25), size=1.2)
        rag(m, (-1.9, -1.0, 2.6), 0.6, wide=0.45)
        m.pool((0.6, -1.9, 0), 3.4, "amber", 0.11)
    else:
        scatter(m, (0.6, -1.45, 0), 1.8, 0.45, 10, ["rust", "black", "corrugated_rust"], (0.3, 0.8), (0.02, 0.07), 10)


@salvage(2, 2)
def coke_slag(m, live):
    """15: cold slag that disagrees in places: black clinker with embers in the cracks."""
    mound(m, (0, 0, 0), 0.99, 0.95, 0.8 if live else 0.4, "black", 12, 3, 0.25)
    if live:
        mound(m, (-0.3, 0.25, 0.3), 0.55, 0.5, 0.75, "concrete_dark", 9, 3, 0.3)
        scatter(m, (0, 0, 0.25), 0.75, 0.75, 16, ["black", "concrete_dark", "gunmetal"], (0.18, 0.4), (0.12, 0.25), 60, 0.3)
        for p in ((0.2, -0.6, 0.3), (-0.45, -0.45, 0.38), (0.55, -0.15, 0.32), (0.05, -0.25, 0.68)):
            m.box(p, (0.26, 0.08, 0.05), "flicker:sodium*4", 0, turn=(m.rng.uniform(-30, 30), 25, m.rng.uniform(-50, 50)))
            m.halo((p[0], p[1] - 0.15, p[2]), 0.55, "sodium", 0.3)
        bars(m, (0.2, 0.1, 0.55), 0.6, 0.6, 5, "steel", (0.4, 0.75), 0.03, 0.55)
        m.pool((0, -0.4, 0), 2.6, "sodium", 0.14)
        smoke(m, (-0.2, 0.2, 1.15))
    else:
        scatter(m, (0, 0, 0.05), 0.9, 0.9, 14, ["concrete", "concrete_dark"], (0.1, 0.25), (0.04, 0.1), 30, 0.12)


@salvage(7, 2)
def derailed_wagon(m, live):
    """15: spring steel. A goods wagon off its bogies, tipped, springs spilling."""
    m.push((0, 0.1, 0.1), (13, -4, 0))
    paint = "paint_teal"
    m.box((0, 0, 0.75), (6.2, 1.5, 0.18), "gunmetal")
    for x in (-3.05, 3.05):
        m.box((x, 0, 1.45), (0.14, 1.55, 1.25), paint)
    m.box((0, 0.72, 1.45), (6.1, 0.1, 1.25), "corrugated_rust")
    if live:
        for x in (-2.1, 2.2):
            m.box((x, -0.72, 1.45), (1.8, 0.1, 1.25), paint)
        for x in (-2.9, -1.3, 1.35, 2.95):
            m.box((x, -0.78, 1.45), (0.1, 0.08, 1.3), "rust", 0)
        m.sign("graffiti_3", (-2.1, -0.79, 1.4), width=1.3, housing=None, power=0)
    else:
        for x in (-2.9, -1.3, 1.35, 2.95):
            m.box((x, -0.75, 1.45), (0.1, 0.08, 1.3), "rust", 0)
    for x in (-2.0, -0.7, 0.6, 1.9):
        m.rod((x, -0.78, 2.05), (x + (0 if live else 0.25), 0.75, 2.1), 0.05, "rust", 5)
    if live:
        m.box((-1.9, 0.05, 2.17), (2.5, 1.65, 0.1), "corrugated", turn=(0, -3, 7))
    m.pop()
    for x in (-2.2, 2.2):
        for y in (-0.55, 0.45):
            wheel(m, (x, y, 0.3), 0.32, 0.14, "y", "rust", "gunmetal", 12)
        m.box((x, -0.05, 0.42), (1.2, 0.85, 0.16), "rust")
    def spring(c, axis):
        for i in range(5):
            p = list(c)
            p["xyz".index(axis)] += i * 0.11
            ring(m, p, 0.27, 0.055, "galv", axis, 9, 4)
    if live:
        for c, ax in (((-0.8, -0.65, 0.3), "x"), ((0.0, -0.95, 0.3), "x"), ((0.15, -0.55, 0.72), "y"), ((-0.5, -0.35, 1.05), "x")):
            spring(c, ax)
        for i in range(4):
            m.box((1.35, -0.8, 0.14 + i * 0.09), (1.4 - i * 0.25, 0.22, 0.07), "galv", 0.01, turn=12)
        glint(m, (0.0, -0.75, 1.15), size=1.0)
        rag(m, (-1.3, -0.95, 2.0), 0.55, wide=0.42)
        m.pool((0, -1.3, 0), 2.8, "amber", 0.12)
    else:
        scatter(m, (0, -0.75, 0), 1.3, 0.25, 8, ["rust", "black"], (0.2, 0.5), (0.02, 0.05), 10)


@salvage(2, 2)
def panel_stack(m, live):
    """20: panel cells. Solar panels stacked and leaning on a rack."""
    for x in (-0.8, 0.8):
        m.box((x, 0.1, 0.08), (0.18, 1.7, 0.16), "wood")
        m.rod((x, 0.8, 0.1), (x, 0.45, 1.6), 0.04, "galv")
    def panel(c, turn, cells=True):
        m.push(c, turn)
        m.box((0, 0, 0), (1.55, 0.07, 1.05), "galv", 0.01)
        m.box((0, -0.04, 0), (1.45, 0.02, 0.95), "paint_blue" if cells else "black", 0)
        if cells:
            for i in range(1, 4):
                m.box((-0.725 + i * 0.3625, -0.055, 0), (0.02, 0.01, 0.95), "galv", 0)
            m.box((0, -0.055, 0), (1.45, 0.01, 0.02), "galv", 0)
        m.pop()
    if live:
        for i in range(5):
            panel((m.rng.uniform(-0.06, 0.06), 0.55 - i * 0.14, 0.68 + i * 0.005), (-20, 0, m.rng.uniform(-3, 3)))
        for i in range(3):
            m.box((-0.25 + i * 0.04, -0.6, 0.06 + i * 0.09), (1.2, 0.7, 0.07), "galv", 0.01, turn=8 * i - 6)
        m.box((-0.17, -0.6, 0.34), (1.12, 0.62, 0.01), "paint_blue", 0, turn=10)
        m.box((0.7, -0.6, 0.2), (0.3, 0.3, 0.36), "plastic_black")
        glint(m, (0.7, -0.66, 0.45), size=0.7)
        rag(m, (-0.8, 0.35, 1.65))
    else:
        panel((0, 0.45, 0.62), (-22, 7, 0), False)
        scatter(m, (0, -0.4, 0), 0.8, 0.45, 9, ["galv", "black"], (0.1, 0.4), (0.01, 0.04), 8)


@salvage(2, 2)
def salvage_e_waste(m, live):
    mound(m, (0, 0, 0), 0.95, 0.9, 0.5 if live else 0.2, "plastic_black")
    if live:
        scatter(m, (0, 0, 0.2), 0.7, 0.65, 22, ["plastic_black", "composite", "paint_grey", "tarp_green"], (0.15, 0.42), (0.02, 0.1), 40, 0.3)
        for p, t in (((-0.3, -0.35, 0.5), (50, 0, 20)), ((0.45, 0.1, 0.55), (60, 20, -30))):
            m.box(p, (0.42, 0.03, 0.32), "paint_green", 0, turn=t)
            m.box((p[0], p[1] - 0.04, p[2]), (0.14, 0.03, 0.1), "gunmetal", 0, turn=t)
        m.box((0.1, 0.05, 0.75), (0.55, 0.45, 0.42), "composite", 0.05, turn=(8, -14, 25))
        m.sign("screen_error", (0.2, -0.2, 0.76), width=0.4, facing=25, housing=None, power=1.0, tilt=8)
        for i in range(4):
            m.cable((-0.5 + i * 0.3, 0.2, 0.55), (-0.8 + i * 0.5, -0.75, 0.02), 0.05, 0.025, 2, ("copper", "black", "plastic_red", "copper")[i])
        glint(m, (-0.5, -0.5, 0.45), "green", 0.55)
    else:
        scatter(m, (0, 0, 0.05), 0.9, 0.85, 14, ["black", "concrete_dark"], (0.08, 0.22), (0.01, 0.05), 20, 0.1)


@salvage(1, 1)
def salvage_broken_robot(m, live):
    """Sat down mid-job."""
    skin = "paint_orange" if live else "rust"
    for x in (-0.18, 0.18):
        m.rod((x, 0.0, 0.16), (x * 1.5, -0.42, 0.12), 0.09, "gunmetal")
        m.box((x * 1.55, -0.45, 0.1), (0.18, 0.14, 0.2), skin, 0.03)
    m.box((0, 0.08, 0.18), (0.55, 0.4, 0.26), "gunmetal")
    m.box((0, 0.12, 0.62), (0.62, 0.42, 0.58), skin, 0.08, turn=(-12, 0, 0))
    m.ball((-0.38, 0.08, 0.82), 0.13, "gunmetal", 8, 5)
    m.rod((-0.4, 0.06, 0.8), (-0.45, -0.2, 0.35), 0.055, "steel")
    m.rod((-0.45, -0.2, 0.35), (-0.3, -0.42, 0.12), 0.05, "gunmetal")
    if live:
        m.ball((0.02, -0.02, 1.08), 0.22, "composite", 10, 6, 0.85)
        m.box((0.02, -0.2, 1.08), (0.28, 0.08, 0.09), "black", 0, turn=(0, 9, 0))
        m.box((-0.03, -0.245, 1.08), (0.07, 0.02, 0.05), "flicker:amber*5", 0)
        m.box((0, -0.11, 0.62), (0.28, 0.03, 0.28), "black", 0, turn=(-12, 0, 0))
        m.ball((0, -0.12, 0.62), 0.07, "pulse:amber*5", 8, 5)
        m.halo((0, -0.22, 0.62), 0.55, "amber", 0.4)
        for i in range(3):
            m.cable((0.33, 0.1, 0.8 - i * 0.03), (0.42, -0.3, 0.05), 0.1, 0.018, 1, ("copper", "plastic_red", "black")[i])
    else:
        m.cyl((0, 0.1, 0.95), 0.09, 0.08, "black", sides=8)
        m.box((0, -0.1, 0.62), (0.34, 0.03, 0.34), "black", 0, turn=(-12, 0, 0))


# -- the tiers above 20 --------------------------------------------------------------------------------------------
@salvage(2, 2)
def gearbox_pile(m, live):
    """30: gear sets, stacked by someone who liked the sound."""
    m.box((0, 0, 0.07), (1.9, 1.8, 0.14), "wood", turn=3)
    def case(c, s, turn, surface):
        m.push(c, turn)
        m.box((0, 0, s / 2), (s * 1.2, s, s), surface, s * 0.18)
        m.cyl((0, -s / 2 - 0.02, s / 2), s * 0.32, 0.07, "steel", "y", 10)
        m.bolts((0, -s / 2, s / 2), s * 0.9, s * 0.7, radius=0.035)
        m.cyl((s * 0.66, 0, s / 2), s * 0.14, s * 0.3, "steel", "x", 8)
        m.pop()
    case((-0.45, 0.4, 0.14), 0.68, 8, "paint_green")
    case((0.45, 0.45, 0.14), 0.62, -12, "gunmetal")
    if live:
        case((-0.05, 0.4, 0.8), 0.55, 24, "paint_orange")
        case((0.55, -0.35, 0.14), 0.45, -30, "rust")
        gear(m, (-0.45, -0.45, 0.72), 0.6, 0.13, "brass", 14, "y")
        gear(m, (0.12, -0.55, 0.45), 0.3, 0.12, "galv", 9, "y")
        gear(m, (-0.02, 0.38, 1.45), 0.34, 0.1, "galv", 10, "z")
        gear(m, (0.65, 0.3, 0.82), 0.27, 0.09, "steel", 8, "z")
        for i, (x, y) in enumerate(((0.3, -0.8), (-0.8, -0.75), (0.8, -0.7))):
            gear(m, (x, y, 0.19 + 0.02 * i), 0.2, 0.08, "rust" if i else "steel", 8, "z")
        glint(m, (-0.45, -0.58, 0.72), size=0.9)
        rag(m, (-0.95, -0.3, 1.25), 0.4)
        m.rod((-0.95, -0.3, 0), (-0.95, -0.3, 1.25), 0.03, "rust")
        m.pool((0, -0.7, 0), 2.4, "amber", 0.14)
    else:
        for x, y in ((0.4, -0.4), (-0.5, -0.5)):
            case((x, y, 0.14), 0.4, m.rng.uniform(-30, 30), "black")
        scatter(m, (0, -0.5, 0.14), 0.7, 0.3, 8, ["black", "rust"], (0.08, 0.2), (0.02, 0.06), 10)


@salvage(6, 3)
def armoured_hulk(m, live):
    """40: armour plate. A cash-in-transit wagon: slab sides, slit windows, wedge nose."""
    skin = "panels_olive"
    for x in (-1.9, 0.9, 2.1):
        for y in (-0.95, 0.95):
            wheel(m, (x, y, 0.45), 0.5, 0.42, "y", "rubber", "gunmetal")
    m.prism([(-2.95, 0.6), (2.85, 0.6), (2.85, 2.6), (-1.55, 2.6), (-2.1, 1.85), (-2.95, 1.45)], 2.0, skin, (0, -1.0, 0), axis="y")
    m.box((-2.98, 0, 0.8), (0.14, 2.1, 0.3), "gunmetal")
    for y in (-0.6, 0.6):
        m.box((-2.96, y, 1.2), (0.05, 0.3, 0.14), "glass", 0)
    for y in (-0.5, 0.5):
        m.box((-1.83, y, 2.22), (0.06, 0.65, 0.22), "black", 0, turn=(0, 36, 0))
    m.box((-1.2, -1.01, 2.1), (0.7, 0.03, 0.2), "black", 0)
    m.box((0.4, -0.4, 2.68), (0.9, 0.9, 0.18), "gunmetal", 0.05)
    m.sign("sticker_no", (-1.2, -1.02, 1.3), width=0.45, housing=None, power=0)
    for x in (-0.55, 2.7):
        m.box((x, -1.02, 1.55), (0.1, 0.06, 1.9), "gunmetal", 0.01)
    stripes(m, (-2.0, -1.015, 0.85), 1.3)
    if live:
        for x, t in ((0.15, 0), (1.05, 0), (2.0, 4)):
            m.box((x, -1.06, 1.6), (0.82, 0.09, 1.55), "galv", 0.05, turn=(0, t, 0))
            m.bolts((x, -1.11, 1.6), 0.66, 1.35, radius=0.045, surface="brass")
        m.box((0.85, -1.2, 0.5), (1.1, 0.08, 0.8), "steel", 0.03, turn=(-32, 0, 8))
        m.box((1.5, 0.2, 2.7), (1.4, 1.5, 0.12), "steel", 0.03, turn=5)
        m.box((2.9, 0, 1.7), (0.06, 1.6, 1.5), "black", 0)
        m.box((3.05, -0.6, 1.7), (0.1, 0.8, 1.6), skin, 0.02, turn=(0, 0, -25))
        m.box((0.4, -0.86, 2.8), (0.22, 0.14, 0.1), "flicker:red*5", 0)
        glint(m, (0.6, -1.2, 1.9), size=1.2)
        rag(m, (-0.55, -1.1, 2.55), 0.5, wide=0.4)
        m.pool((0.8, -1.8, 0), 3.2, "amber", 0.12)
    else:
        for x in (0.15, 1.05, 2.0):
            m.box((x, -1.01, 1.6), (0.82, 0.02, 1.55), "black", 0)
            for z in (1.1, 1.9):
                m.box((x, -1.03, z), (0.82, 0.03, 0.08), "rust", 0)
        scatter(m, (0.8, -1.2, 0), 1.6, 0.25, 7, ["rust", "black"], (0.2, 0.5), (0.02, 0.05), 8)


@salvage(8, 4)
def crane_carcass(m, live):
    """50: servo motors. A fallen crane: a kinked lattice jib still reaching for the sky."""
    skin = "paint_yellow" if live else "rust"
    def truss(a, b, w, n):
        a, b = nk.Vector(a), nk.Vector(b)
        along = (b - a).normalized()
        side = nk.Vector((0, 1, 0))
        up = along.cross(side).normalized()
        rails = [(side * sy + up * su) * (w / 2) for sy, su in ((-1, -1), (1, -1), (1, 1), (-1, 1))]
        for r in rails:
            m.rod(a + r, b + r, 0.06, skin, 4)
        for i in range(n):
            p, q = a.lerp(b, i / n), a.lerp(b, (i + 1) / n)
            for k, (s, t) in enumerate(((0, 1), (1, 2), (2, 3), (3, 0))):
                m.rod(p + rails[s], q + rails[t], 0.03, skin, 4, cap=False)
                m.rod(p + rails[s], p + rails[t], 0.03, skin, 4, cap=False)
    # tracked base and toppled cab
    for y in (-0.95, 0.95):
        m.box((-2.6, y, 0.4), (2.4, 0.5, 0.7), "gunmetal", 0.3)
        for x in (-3.4, -2.6, -1.8):
            m.cyl((x, y * 1.28, 0.4), 0.24, 0.08, "rust", "y", 8)
    m.box((-2.6, 0, 1.05), (2.0, 2.0, 0.7), skin, 0.08)
    m.box((-3.0, -0.55, 1.95), (1.0, 0.9, 1.1), skin, 0.08, turn=(0, -8, 0))
    m.box((-3.0, -1.01, 2.0), (0.75, 0.02, 0.7), "glass", 0, turn=(0, -8, 0))
    m.box((-3.55, 0.3, 1.45), (0.5, 1.4, 1.0), "concrete_dark", 0.06)
    # the jib: up, then bent down
    truss((-2.0, 0.2, 1.5), (0.6, 0.2, 4.6), 0.7, 5)
    truss((0.6, 0.2, 4.6), (3.6, 0.2, 2.2), 0.55, 5)
    m.ball((0.6, 0.2, 4.6), 0.3, "gunmetal", 8, 5)
    m.rod((3.6, 0.2, 2.2), (3.7, 0.2, 0.4), 0.03, "black", 4)
    m.box((2.5, 0.6, 0.35), (1.6, 1.0, 0.7), "concrete_dark", 0.06, turn=15)
    m.cable((-2.9, 0.4, 1.9), (0.6, 0.4, 4.7), 0.15, 0.03, 2)
    def motor(c, s=1.0):
        m.cyl(c, 0.3 * s, 0.5 * s, "paint_teal", "y", 10)
        for d in (-0.2, -0.08, 0.04):
            m.cyl((c[0], c[1] + d * s, c[2]), 0.34 * s, 0.05 * s, "gunmetal", "y", 10)
        m.cyl((c[0], c[1] - 0.3 * s, c[2]), 0.12 * s, 0.14 * s, "brass", "y", 8)
    if live:
        motor((-1.9, -1.1, 1.35), 1.2)
        motor((0.6, -0.2, 4.6))
        motor((0.2, -0.9, 0.35), 1.1)
        motor((0.95, -1.3, 0.3), 0.8)
        m.box((-1.1, -0.8, 0.75), (0.8, 0.5, 0.8), "panels", 0.04, turn=-10)
        m.cable((-1.9, -1.1, 1.6), (0.2, -0.9, 0.55), 0.2, 0.035, 3, "copper")
        m.box((3.6, 0.2, 2.55), (0.18, 0.18, 0.14), "pulse:red*5", 0)
        m.halo((3.6, 0.0, 2.55), 0.9, "red", 0.3)
        glint(m, (-1.9, -1.5, 1.45), size=1.2)
        glint(m, (-1.1, -1.1, 1.3), size=0.8)
        m.pool((-0.6, -1.7, 0), 3.4, "amber", 0.14)
    else:
        m.cyl((-1.9, -1.05, 1.35), 0.3, 0.08, "black", "y", 10)
        m.cyl((0.6, -0.15, 4.6), 0.2, 0.08, "black", "y", 8)
        scatter(m, (0.2, -1.0, 0), 1.4, 0.45, 9, ["rust", "black"], (0.15, 0.5), (0.02, 0.06), 10)


@salvage(2, 2)
def substation_cabinet(m, live):
    """60: capacitor banks behind grey doors."""
    m.box((0, 0.1, 0.1), (1.95, 1.4, 0.2), "concrete")
    m.box((0, 0.35, 1.0), (1.8, 0.75, 1.6), "paint_grey", 0.05)
    m.box((0, 0.3, 1.88), (1.95, 1.0, 0.16), "paint_grey", 0.05, turn=(-6, 0, 0))
    for x in (-0.55, 0.0, 0.55):
        m.lathe((x, 0.4, 1.95), [(0.09, 0), (0.15, 0.07), (0.07, 0.12), (0.14, 0.2), (0.06, 0.26), (0.11, 0.33), (0.04, 0.4)], "tiles_white", 8)
    m.cable((-0.55, 0.4, 2.36), (0.55, 0.4, 2.36), 0.12, 0.022, 1, "copper")
    m.box((0, -0.035, 0.98), (1.66, 0.02, 1.42), "black", 0)
    for side in (-1, 1):
        x = side * 0.98
        m.push((x - side * 0.1, -0.05, 0.98), side * (68 if side > 0 or live else 40))
        m.box((-side * 0.0, -0.36, 0), (0.06, 0.74, 1.45), "paint_grey", 0.01)
        m.sign("sticker_volt", (side * 0.04, -0.36, 0.25), width=0.3, facing="+x" if side > 0 else "-x", housing=None, power=0)
        m.pop()
    if live:
        for row, z in enumerate((0.45, 1.2)):
            for i in range(4):
                x = -0.6 + i * 0.4
                m.cyl((x, -0.16, z), 0.15, 0.55, "plastic_blue", sides=10)
                m.cyl((x, -0.16, z + 0.3), 0.12, 0.05, "brass", sides=10)
                m.cyl((x, -0.16, z + 0.02), 0.156, 0.07, "glow:amber*4", sides=10, cap=False)
            m.rod((-0.65, -0.16, z + 0.38), (0.65, -0.16, z + 0.38), 0.025, "copper")
        m.halo((0, -0.45, 0.95), 2.0, "amber", 0.2)
        m.pool((0, -0.8, 0), 2.6, "amber", 0.2)
        m.box((0.75, -0.0, 1.78), (0.12, 0.04, 0.07), "pulse:red*5", 0)
    else:
        for z in (0.3, 1.05):
            m.rod((-0.7, -0.07, z), (0.7, -0.07, z), 0.025, "rust")
        for i in range(3):
            m.cable((-0.5 + i * 0.5, -0.06, 1.5), (-0.4 + i * 0.45, -0.3, 0.5 + 0.2 * i), 0.05, 0.015, 1, "black")


@salvage(8, 4)
def dead_transformer(m, live):
    """70: coil windings. A house-sized transformer with its side off: three fat copper coils."""
    m.box((0, 0, 0.15), (7.8, 3.6, 0.3), "concrete")
    m.box((0, 0.8, 1.7), (5.4, 1.6, 2.8), "paint_green", 0.12)
    for x in (-3.3, 3.3):
        for i in range(6):
            m.box((x, 0.2 + i * 0.24, 1.55), (0.8, 0.09, 2.3), "gunmetal", 0.02)
        m.cyl((x * 0.87, 0.8, 2.75), 0.12, 0.6, "rust", "x", 8)
    m.cyl((0, 1.0, 3.45), 0.4, 4.2, "paint_green", "x", 12)
    for i, x in enumerate((-1.8, 0, 1.8)):
        h = 1.35 if i != 1 else 1.6
        m.lathe((x, 0.4, 3.1), [(0.16, 0), (0.3, 0.12), (0.14, 0.22), (0.27, 0.36), (0.13, 0.46), (0.24, 0.6), (0.11, 0.7), (0.19, h - 0.5), (0.06, h)], "cloth_red" if live else "rust", 10)
        if live:
            m.cable((x, 0.4, 3.1 + h), (x * 1.6, -0.6, 3.0), 0.35, 0.035, 1)
    m.box((0, -0.03, 1.7), (5.0, 0.08, 2.4), "black", 0)
    for z in (0.45, 2.98):
        m.box((0, -0.2, z), (5.3, 0.5, 0.18), "gunmetal")
    for x in (-2.6, 2.6):
        m.box((x, -0.2, 1.7), (0.18, 0.5, 2.6), "gunmetal")
        stripes(m, (x * 0.82, -0.47, 0.45), 1.2)
    if live:
        for x in (-1.65, 0, 1.65):
            m.cyl((x, -0.45, 1.72), 0.4, 2.3, "gunmetal", sides=8)
            for i in range(9):
                ring(m, (x, -0.45, 0.9 + i * 0.2), 0.62, 0.095, "copper", "z", 14, 5)
            m.box((x, -1.05, 2.75), (0.3, 0.08, 0.12), "flicker:violet*5", 0)
            m.halo((x, -1.2, 1.7), 1.8, "violet", 0.14)
        m.box((0, -1.05, 2.98), (5.2, 0.12, 0.14), "brass", 0.02)
        m.pool((0, -1.8, 0), 5.0, "violet", 0.14)
        glint(m, (2.6, -0.55, 2.4), "violet", 1.2)
        m.box((-3.2, -1.2, 0.75), (1.1, 0.12, 1.5), "paint_green", 0.03, turn=(-38, 0, 22))
    else:
        for x in (-1.65, 0, 1.65):
            m.cyl((x, -0.12, 1.72), 0.09, 2.4, "rust", sides=6)
            m.cyl((x, -0.25, 0.65), 0.35, 0.15, "black", sides=8)
        m.cable((-1.6, -0.2, 2.9), (-0.7, -0.5, 0.35), 0.2, 0.03, 2, "black")
        scatter(m, (0.5, -1.3, 0.3), 2.6, 0.4, 10, ["rust", "black"], (0.15, 0.5), (0.02, 0.06), 10)


@salvage(3, 3)
def server_stack(m, live):
    """80: logic boards. Sealed racks stacked in a ziggurat, one row still waiting."""
    m.box((0, 0, 0.1), (2.9, 2.6, 0.2), "panels_dark")
    def rack(x, y, z, h, turn=0, rows=True):
        m.push((x, y, z), turn)
        m.box((0, 0, h / 2), (0.8, 0.8, h), "gunmetal", 0.06)
        m.box((0, -0.405, h / 2), (0.66, 0.02, h - 0.16), "black", 0)
        k = 0.2
        while rows and k < h - 0.15:
            m.box((0, -0.43, k), (0.58, 0.04, 0.12), "panels", 0)
            if live and m.rng.random() < 0.75:
                m.box((m.rng.uniform(-0.2, 0.1), -0.455, k), (0.14, 0.012, 0.04), "screen:cyan*4", 0)
                m.box((0.23, -0.455, k), (0.035, 0.012, 0.035), "pulse:green*4", 0)
            k += 0.24
        for s in (-0.38, 0.38):
            m.box((s, -0.44, h / 2), (0.05, 0.05, h), "galv", 0)
        m.pop()
    rack(-0.9, 0.5, 0.2, 2.2)
    rack(0.0, 0.65, 0.2, 2.75)
    rack(0.9, 0.5, 0.2, 1.9, -6)
    if live:
        rack(-0.95, -0.55, 0.2, 1.15, 10)
        rack(0.95, -0.6, 0.2, 0.9, -14)
        rack(0.0, 0.65, 2.95, 0.6, 12)
        m.box((0, -0.65, 0.45), (0.85, 0.6, 0.5), "composite", 0.08)
        m.box((0, -0.96, 0.48), (0.55, 0.03, 0.22), "black", 0)
        m.box((0, -0.98, 0.48), (0.45, 0.02, 0.05), "pulse:cyan*6", 0)
        glint(m, (0, -0.95, 0.85), "cyan", 0.9)
        for i in range(4):
            m.cable((-0.9 + i * 0.6, 0.15, 1.6), (-0.3 + i * 0.2, -0.5, 0.65), 0.4, 0.028, 2, "plastic_blue")
        m.halo((0, -0.2, 1.6), 2.6, "cyan", 0.12)
        m.pool((0, -0.9, 0), 3.4, "cyan", 0.15)
    else:
        for x, y in ((-0.9, -0.55), (0.3, -0.7), (1.0, -0.4)):
            m.box((x, y, 0.26), (0.7, 0.45, 0.1), "black", 0.02, turn=m.rng.uniform(-40, 40))
        for i in range(4):
            m.cable((-0.9 + i * 0.6, 0.08, 1.4), (-0.6 + i * 0.4, -0.4, 0.22), 0.1, 0.02, 1, "black")


@salvage(7, 2)
def turbine_casing(m, live):
    """90: turbine blades. A great ducted rotor facing you, and one long white blade on trestles."""
    cx, cz, radius = -1.9, 1.62, 1.36
    skin = "composite" if live else "panels"
    for k in range(18):
        a = TAU * k / 18
        m.box((cx + radius * math.cos(a), 0.0, cz + radius * math.sin(a)), (0.26, 1.15, 0.5), skin, 0.03,
              turn=(0, -math.degrees(a), 0))
    ring(m, (cx, -0.6, cz), radius, 0.1, "gunmetal", "y", 18, 6)
    ring(m, (cx, 0.6, cz), radius, 0.1, "gunmetal", "y", 18, 6)
    for x in (cx - 0.8, cx + 0.8):
        m.box((x, 0, 0.28), (0.35, 1.5, 0.56), "concrete", 0.04)
    for a in (-30, 90, 210):
        m.rod((cx, 0.35, cz), (cx + radius * math.cos(math.radians(a)), 0.35, cz + radius * math.sin(math.radians(a))), 0.08, "gunmetal")
    m.cyl((cx, 0.35, cz), 0.36, 0.8, "panels_dark", "y", 12)
    def vane(a, tip, surface):
        d, n = (math.cos(a), math.sin(a)), (-math.sin(a), math.cos(a))
        pts = [(cx + d[0] * r + n[0] * w, y, cz + d[1] * r + n[1] * w)
               for r, w, y in ((0.25, -0.1, -0.1), (tip, -0.08, -0.2), (tip * 0.93, 0.34, 0.05), (0.25, 0.13, 0.05))]
        m.quad(*pts, surface, True)
    if live:
        for k in range(10):
            vane(TAU * k / 10 + 0.2, 1.21, "galv")
        m.cyl((cx, -0.25, cz), 0.3, 0.4, "brass", "y", 12, 0.06)
        ring(m, (cx, -0.66, cz), radius - 0.14, 0.04, "glow:cyan*4", "y", 24, 5)
        m.halo((cx, -0.85, cz), 3.0, "cyan", 0.13)
        m.pool((cx, -1.4, 0), 3.4, "cyan", 0.15)
    else:
        for k in (1, 4):
            vane(TAU * k / 10 + 0.2, 0.75, "rust")
        m.cyl((cx, -0.1, cz), 0.2, 0.1, "rust", "y", 8)
        ring(m, (cx, -0.66, cz), radius - 0.14, 0.03, "black", "y", 24, 5)
    # trestles, and the spare blade
    for x in (0.55, 2.6):
        for y in (-0.55, 0.45):
            m.rod((x, y, 0), (x, y * 0.25, 0.85), 0.07, "rust")
        m.box((x, -0.02, 0.88), (0.22, 0.95, 0.14), "wood")
    if live:
        m.push((0, -0.05, 1.2), (24, 0, 0))
        m.prism([(-0.35, -0.3), (0.5, -0.55), (3.45, -0.1), (3.45, 0.02), (1.2, 0.3), (-0.35, 0.28)], 0.12, "composite")
        m.box((-0.3, 0, 0.06), (0.55, 0.42, 0.3), "gunmetal", 0.12)
        m.box((1.4, 0.02, 0.135), (1.8, 0.05, 0.03), "pulse:cyan*4", 0)
        for x in (2.5, 2.85):
            m.box((x, -0.06, 0.13), (0.16, 0.42, 0.02), "paint_red", 0)
        m.pop()
        glint(m, (0.55, -0.7, 1.35), "cyan", 1.0)
    else:
        scatter(m, (1.6, -0.1, 0), 1.4, 0.6, 8, ["composite", "black", "rust"], (0.2, 0.55), (0.02, 0.05), 10)


@salvage(8, 4)
def sealed_hulk(m, live):
    """99: a sealed core. A white armoured vault, welded shut, breathing light."""
    m.box((0, 0, 0.18), (7.8, 3.7, 0.36), "panels_dark")
    body = "panels_white" if live else "panels"
    m.prism([(-3.6, 0.36), (3.6, 0.36), (3.9, 1.4), (3.0, 3.0), (-3.0, 3.0), (-3.9, 1.4)], 2.7, body, (0, -1.2, 0), axis="y")
    for x in (-2.6, 2.6):
        for y in (-1.3, 1.6):
            m.box((x, y, 1.35), (0.45, 0.35, 2.3), "gunmetal", 0.1)
        m.box((x, 0.15, 3.1), (0.45, 3.2, 0.3), "gunmetal", 0.08)
    m.cyl((0, -1.26, 1.65), 1.3, 0.2, "gunmetal", "y", 16)
    m.cyl((0, -1.38, 1.65), 1.02, 0.1, "composite" if live else "black", "y", 16)
    for x in (-1.75, 1.75):
        stripes(m, (x, -1.215, 0.75), 1.1)
    m.box((0, 0.2, 3.12), (2.2, 1.4, 0.24), "gunmetal", 0.08)
    if live:
        ring(m, (0, -1.45, 1.65), 1.14, 0.06, "glow:cyan*5", "y", 24, 6)
        ring(m, (0, -1.46, 1.65), 0.62, 0.035, "glow:cyan*3", "y", 20, 5)
        for a in range(0, 360, 90):
            m.box((0.84 * math.cos(math.radians(a + 45)), -1.46, 1.65 + 0.84 * math.sin(math.radians(a + 45))),
                  (0.55, 0.09, 0.17), "brass", 0.02, turn=(0, -a - 45, 0))
        m.ball((0, -1.45, 1.65), 0.28, "pulse:cyan*6", 10, 6)
        m.halo((0, -1.75, 1.65), 3.0, "cyan", 0.22)
        for x in (-3.0, -2.2, 2.2, 3.0):
            m.box((x, -1.22, 2.1), (0.08, 0.05, 1.1), "glow:cyan*3", 0)
        m.box((0, 0.2, 3.27), (1.6, 0.14, 0.06), "pulse:cyan*4", 0)
        for x in (-1.6, 1.6):
            m.cable((x, -1.1, 2.9), (x * 2.2, -1.7, 0.36), 0.3, 0.07, 2)
        m.pool((0, -2.3, 0), 5.5, "cyan", 0.2)
    else:
        m.cyl((0, -1.42, 1.65), 0.35, 0.05, "rust", "y", 10)
        m.box((0.3, -2.0, 0.55), (2.1, 0.14, 1.9), "composite", 0.3, turn=(-72, 0, 14))
        for x in (-3.0, -2.2, 2.2, 3.0):
            m.box((x, -1.22, 2.1), (0.08, 0.03, 1.1), "black", 0)
        for i in range(5):
            m.cable((-0.5 + i * 0.25, -1.45, 1.4), (-0.8 + i * 0.4, -1.75, 0.38), 0.15, 0.03, 1)


# =====================================================================================================================
# Skill stations: one silhouette each, one light that says "use me".
# =====================================================================================================================
@prop(2, 1)
def workbench(m):
    """Vice, lamp, a half-built hand, a tool board; one leg is a car jack."""
    m.box((0, 0.02, 0.88), (1.9, 0.8, 0.1), "wood", 0.03)
    m.box((-0.1, 0.02, 0.94), (1.2, 0.7, 0.025), "galv", 0.005)
    for x, y in ((-0.83, -0.28), (-0.83, 0.3), (0.83, 0.3)):
        m.rod((x, y, 0), (x, y, 0.84), 0.045, "gunmetal", 6)
    # the jack
    m.box((0.82, -0.28, 0.04), (0.28, 0.24, 0.08), "paint_red")
    for z0, z1, s in ((0.08, 0.46, 1), (0.46, 0.84, -1)):
        m.rod((0.82 - 0.1 * s, -0.28, z0), (0.82 + 0.1 * s, -0.28, z1), 0.035, "paint_red", 4)
        m.rod((0.82 + 0.1 * s, -0.28, z0), (0.82 - 0.1 * s, -0.28, z1), 0.035, "paint_red", 4)
    m.box((0, 0.05, 0.35), (1.7, 0.6, 0.05), "corrugated_rust")
    m.box((-0.45, 0.05, 0.52), (0.5, 0.4, 0.28), "paint_teal", 0.03, turn=7)
    drum(m, (0.3, 0.1, 0.38), "paint_yellow", 0.16, 0.32)
    # tool board
    for x in (-0.9, 0.9):
        m.rod((x, 0.42, 0.85), (x, 0.42, 1.95), 0.03, "gunmetal", 4)
    m.box((0, 0.43, 1.55), (1.86, 0.05, 0.72), "paint_orange", 0.01)
    for i, x in enumerate((-0.68, -0.5, -0.32)):
        m.rod((x, 0.38, 1.3 + 0.06 * i), (x, 0.38, 1.78), 0.022, "galv", 5)
        ring(m, (x, 0.38, 1.82), 0.05, 0.018, "galv", "y", 8, 4)
    m.rod((0.02, 0.38, 1.35), (0.02, 0.38, 1.7), 0.025, "wood", 5)
    m.box((0.02, 0.38, 1.75), (0.22, 0.07, 0.1), "gunmetal")
    gear(m, (0.4, 0.38, 1.6), 0.17, 0.04, "galv", 9, "y")
    ring(m, (0.72, 0.37, 1.5), 0.13, 0.025, "black", "y", 10)
    m.box((0, 0.44, 1.96), (1.95, 0.14, 0.07), "rust")
    # vice
    m.push((-0.68, -0.24, 0.95), 12)
    m.box((0, 0, 0.06), (0.22, 0.24, 0.12), "paint_blue", 0.02)
    m.box((0, -0.09, 0.2), (0.3, 0.07, 0.18), "paint_blue", 0.02)
    m.box((0, 0.08, 0.2), (0.3, 0.07, 0.18), "paint_blue", 0.02)
    m.rod((0, -0.1, 0.11), (0, -0.28, 0.11), 0.025, "galv")
    m.rod((-0.13, -0.27, 0.11), (0.13, -0.27, 0.11), 0.016, "galv", 5)
    m.pop()
    # the hand
    m.push((0.05, -0.1, 0.96), -20)
    m.rod((-0.38, 0.02, 0.07), (-0.08, 0.0, 0.08), 0.07, "composite", 8)
    m.box((0.02, 0, 0.08), (0.2, 0.22, 0.08), "composite", 0.025)
    for i in range(3):
        y = -0.08 + i * 0.08
        m.rod((0.12, y, 0.09), (0.25, y, 0.17), 0.026, "steel", 5)
        m.rod((0.25, y, 0.17), (0.36, y, 0.12 + 0.01 * i), 0.021, "composite", 5)
    m.rod((0.06, -0.11, 0.08), (0.17, -0.22, 0.06), 0.028, "steel", 5)
    m.cable((-0.3, 0.02, 0.1), (-0.05, 0.3, 0.02), -0.12, 0.012, 2, "plastic_red")
    m.box((0.02, 0, 0.125), (0.05, 0.05, 0.012), "pulse:cyan*4", 0)
    m.pop()
    scatter(m, (0.55, -0.15, 0.95), 0.2, 0.18, 6, ["brass", "galv", "plastic_yellow"], (0.04, 0.12), (0.02, 0.04), 5)
    # lamp
    m.cyl((0.75, 0.2, 0.96), 0.09, 0.04, "black", sides=8)
    m.pipe([(0.75, 0.2, 0.96), (0.85, 0.25, 1.55), (0.4, -0.02, 1.72)], 0.022, "gunmetal", 6)
    m.cyl((0.34, -0.07, 1.64), 0.17, 0.16, "paint_green", sides=10, top=0.06, turn=(0, 0, 0))
    m.cyl((0.34, -0.07, 1.555), 0.14, 0.015, "glow:warm*6", sides=10)
    m.halo((0.34, -0.25, 1.52), 0.8, "warm", 0.35)
    m.pool((0.1, -0.05, 0.94), 1.2, "warm", 0.22)
    m.pool((0, -0.8, 0), 2.2, "warm", 0.13)


@prop(2, 2)
def furnace(m):
    """A brick belly with a white-hot mouth, a tall stack and a truck blower."""
    m.box((0, 0, 0.1), (1.9, 1.85, 0.2), "concrete", 0.04)
    m.lathe((0, 0.15, 0.2), [(0.72, 0), (0.8, 0.35), (0.76, 0.95), (0.55, 1.45), (0.32, 1.72)], "brick", 12)
    for z, r in ((0.42, 0.83), (1.22, 0.69)):
        m.lathe((0, 0.15, z), [(r, 0), (r, 0.1), (r - 0.06, 0.1)], "rust", 12)
    m.lathe((0, 0.15, 1.9), [(0.34, 0), (0.27, 0.1), (0.25, 1.35), (0.33, 1.4), (0.33, 1.55)], "gunmetal", 10)
    m.cyl((0, 0.15, 3.46), 0.21, 0.02, "flicker:sodium*3", sides=10)
    smoke(m, (0, 0.15, 3.7), 3, 0.55)
    # the mouth
    m.box((0, -0.62, 0.78), (0.86, 0.32, 0.8), "gunmetal", 0.06)
    m.box((0, -0.79, 0.76), (0.62, 0.02, 0.54), "black", 0)
    m.box((0, -0.805, 0.68), (0.56, 0.02, 0.36), "flicker:sodium*4", 0)
    m.box((0, -0.82, 0.57), (0.4, 0.02, 0.13), "flicker:amber*6", 0)
    for x in (-0.14, 0.02, 0.17):
        m.rod((x, -0.84, 0.48), (x, -0.84, 1.03), 0.018, "black", 4)
    m.box((0.62, -0.74, 0.8), (0.07, 0.5, 0.62), "rust", 0.02, turn=(0, 0, 32))
    m.halo((0, -1.0, 0.72), 1.5, "sodium", 0.3)
    m.pool((0, -1.35, 0), 2.8, "sodium", 0.3)
    stripes(m, (0, -0.82, 1.15), 0.7)
    # blower, ducted in from the side
    m.cyl((-0.72, -0.45, 0.48), 0.25, 0.2, "paint_blue", "y", 12)
    m.cyl((-0.72, -0.57, 0.48), 0.1, 0.06, "black", "y", 8)
    m.pipe([(-0.72, -0.4, 0.68), (-0.72, -0.1, 0.95), (-0.55, 0.1, 0.95)], 0.09, "galv")
    m.box((-0.72, -0.45, 0.26), (0.4, 0.3, 0.14), "gunmetal")
    # ingots
    for i in range(3):
        m.box((0.55 + i * 0.13, -0.72 + 0.02 * i, 0.26), (0.1, 0.32, 0.09), "brass" if i else "glow:sodium*2", 0.015)
    m.box((0.68, -0.7, 0.34), (0.1, 0.32, 0.08), "steel", 0.015, turn=8)
    m.rod((0.8, -0.2, 0.2), (0.62, -0.45, 1.45), 0.02, "rust")
    m.rod((0.92, -0.1, 0.2), (0.78, -0.35, 1.35), 0.02, "rust")
    m.light((0, -1.15, 0.85), "sodium", 2.0, 5.0, True)


@prop(1, 1)
def cookfire(m):
    """A ring of stones, three poles and a black pot."""
    for k in range(9):
        a = TAU * k / 9
        m.box((0.34 * math.cos(a), 0.34 * math.sin(a), 0.07), (0.19, 0.15, 0.15), "concrete_dark", 0.04,
              turn=math.degrees(a) + 90)
    for a in (20, 80, 140):
        m.box((0, 0, 0.07), (0.56, 0.08, 0.07), "wood", 0.01, turn=a)
    for k, (dx, dy, h, r) in enumerate(((0, 0, 0.42, 0.14), (-0.13, -0.06, 0.3, 0.09), (0.12, 0.05, 0.33, 0.09),
                                         (0.04, -0.14, 0.24, 0.08))):
        m.lathe((dx, dy, 0.1), [(r * 0.7, 0), (r, h * 0.3), (0.0, h)], "flicker:%s*%d" % (("sodium", 3) if k else ("amber", 4)), 6)
    for a in (90, 210, 330):
        t = math.radians(a)
        m.rod((0.46 * math.cos(t), 0.46 * math.sin(t), 0), (-0.04 * math.cos(t), -0.04 * math.sin(t), 1.35), 0.025, "rust", 5)
    m.rod((0, 0, 1.3), (0, 0, 0.84), 0.01, "black", 4)
    m.lathe((0, 0, 0.5), [(0.11, 0), (0.22, 0.08), (0.22, 0.24), (0.18, 0.3), (0.2, 0.33)], "black", 10)
    m.cyl((0, 0, 0.815), 0.17, 0.015, "food", sides=10)
    ring(m, (0, 0, 0.83), 0.19, 0.012, "galv", "y", 12, 4, 0.5)
    smoke(m, (0, 0, 1.45), 2, 0.4)
    m.halo((0, -0.3, 0.35), 1.1, "sodium", 0.35)
    m.pool((0, 0, 0), 2.4, "sodium", 0.3)
    m.light((0, -0.35, 0.75), "sodium", 1.4, 4.0, True)


@prop(2, 1)
def stove(m):
    """A hob made of a V8: rocker covers, a header pipe for a chimney, two pans."""
    for x in (-0.68, 0.68):
        m.box((x, 0, 0.2), (0.34, 0.8, 0.4), "concrete_dark", 0.04)
    m.box((0, 0.02, 0.58), (1.7, 0.7, 0.38), "gunmetal", 0.07)
    m.box((0, -0.34, 0.58), (1.55, 0.03, 0.22), "rust", 0)
    for i in range(5):
        m.cyl((-0.6 + i * 0.3, -0.37, 0.58), 0.05, 0.04, "galv", "y", 8)
    m.cyl((0.84, -0.05, 0.56), 0.2, 0.08, "steel", "x", 12)
    ring(m, (0.9, -0.05, 0.56), 0.21, 0.022, "black", "x", 12)
    m.box((0, 0.02, 0.8), (1.78, 0.78, 0.07), "steel", 0.015)
    m.box((0, 0.3, 0.92), (1.7, 0.16, 0.18), "paint_red", 0.05)
    m.sign("sticker_union", (-0.45, 0.215, 0.92), width=0.13, housing=None, power=0)
    for x, r in ((-0.45, 0.25), (0.33, 0.2)):
        ring(m, (x, -0.08, 0.855), r * 0.75, 0.022, "flicker:sodium*4", "z", 12, 4)
        m.halo((x, -0.3, 0.9), 0.6, "sodium", 0.22)
    m.lathe((-0.45, -0.08, 0.89), [(0.17, 0), (0.24, 0.3), (0.255, 0.32)], "galv", 12)
    m.cyl((-0.45, -0.08, 1.2), 0.22, 0.012, "food", sides=12)
    m.lathe((0.33, -0.08, 0.89), [(0.18, 0), (0.25, 0.08)], "black", 12)
    m.cyl((0.33, -0.08, 0.95), 0.21, 0.012, "food", sides=12)
    m.rod((0.52, -0.2, 0.96), (0.82, -0.42, 1.0), 0.025, "black")
    for i, x in enumerate((-0.6, -0.25, 0.1, 0.45)):
        m.pipe([(x, 0.34, 0.6), (x + 0.1, 0.45, 0.75), (0.75, 0.42, 0.95 + 0.02 * i)], 0.045, "rust", 6)
    m.pipe([(0.75, 0.4, 0.95), (0.78, 0.38, 2.05), (0.72, 0.3, 2.15)], 0.09, "rust")
    smoke(m, (0.7, 0.25, 2.35), 2, 0.4)
    m.cyl((-0.78, -0.32, 0.64), 0.14, 0.5, "paint_orange", sides=10)
    m.pool((0, -0.8, 0), 2.2, "sodium", 0.2)
    m.halo((0, -0.3, 1.2), 0.7, "white", 0.04)


@prop(2, 2)
def recycler(m):
    """A jaw crusher: an open hopper full of teeth, a flywheel, hazard paint, a chute of bits."""
    for x in (-0.66, 0.66):
        m.box((x, 0.15, 0.3), (0.3, 1.35, 0.6), "gunmetal", 0.04)
    m.box((0, 0.2, 0.95), (1.45, 1.15, 0.75), "paint_yellow", 0.09)
    stripes(m, (0, -0.385, 0.72), 1.3)
    # the hopper: four sloped walls, open top
    out, inn = ((-0.9, -0.62, 1.95), (0.9, -0.62, 1.95), (0.9, 0.9, 2.1), (-0.9, 0.9, 2.1)), (
        (-0.5, -0.25, 1.33), (0.5, -0.25, 1.33), (0.5, 0.55, 1.33), (-0.5, 0.55, 1.33))
    for k in range(4):
        j = (k + 1) % 4
        m.quad(inn[k], inn[j], out[j], out[k], "paint_yellow", True)
        m.rod(out[k], out[j], 0.055, "gunmetal", 6)
    m.quad(inn[0], inn[1], inn[2], inn[3], "black")
    for row, y in enumerate((-0.18, 0.48)):
        m.box((0, y + (0.08 if row else -0.08), 1.48), (0.95, 0.1, 0.34), "steel", 0.01)
        for i in range(6):
            x = -0.4 + i * 0.16 + row * 0.08
            m.cyl((x, y + (0.0 if row else 0.01), 1.66), 0.07, 0.22, "galv", sides=4, top=0.005)
    scatter(m, (0, 0.15, 1.45), 0.3, 0.2, 7, ["rust", "plastic_red", "copper", "composite"], (0.12, 0.3), (0.04, 0.1), 40, 0.25)
    # flywheel on the right
    ring(m, (0.9, 0.25, 0.95), 0.52, 0.08, "paint_red", "x", 14, 6)
    for a in range(0, 180, 45):
        m.box((0.9, 0.25, 0.95), (0.05, 1.0, 0.07), "paint_red", 0, turn=(a, 0, 0))
    m.cyl((0.93, 0.25, 0.95), 0.13, 0.16, "galv", "x", 8)
    m.cable((0.9, 0.7, 1.2), (0.55, 0.75, 0.35), -0.02, 0.035, 2)
    m.box((-0.45, 0.75, 0.42), (0.5, 0.35, 0.5), "paint_green", 0.08)
    # chute and what comes out
    m.box((-0.05, -0.62, 0.42), (0.6, 0.66, 0.06), "galv", 0.01, turn=(24, 0, 0))
    for x in (-0.36, 0.26):
        m.box((x, -0.62, 0.48), (0.04, 0.66, 0.14), "galv", 0, turn=(24, 0, 0))
    mound(m, (-0.05, -0.7, 0), 0.42, 0.24, 0.24, "steel", 9, 2, 0.3)
    m.box((-0.55, -0.39, 1.12), (0.24, 0.06, 0.34), "paint_grey")
    m.cyl((-0.55, -0.43, 1.2), 0.055, 0.04, "pulse:green*5", "y", 8)
    m.cyl((-0.55, -0.43, 1.04), 0.05, 0.04, "plastic_red", "y", 8)
    m.halo((-0.55, -0.55, 1.2), 0.55, "green", 0.35)
    m.pool((0, -1.1, 0), 2.0, "green", 0.09)


@prop(2, 2)
def fabricator(m):
    """The one clean machine: a white frame, a cyan bed, a printer arm over a half-made part."""
    m.box((0, 0.05, 0.38), (1.85, 1.7, 0.76), "composite", 0.12)
    m.box((0, -0.81, 0.4), (1.4, 0.03, 0.34), "panels_dark", 0)
    m.sign("screen_bars", (-0.4, -0.825, 0.4), width=0.42, housing=None, power=1.6)
    for i in range(3):
        m.box((0.15 + i * 0.18, -0.83, 0.4), (0.1, 0.02, 0.05), "glow:cyan*3" if i else "glow:green*3", 0)
    m.box((0, -0.82, 0.15), (1.7, 0.02, 0.03), "glow:cyan*3", 0)
    m.box((0, -0.05, 0.78), (1.4, 1.2, 0.05), "black", 0)
    m.box((0, -0.05, 0.81), (1.24, 1.04, 0.02), "glow:cyan*0.6", 0)
    for i in range(1, 6):
        m.box((-0.62 + i * 0.207, -0.05, 0.823), (0.012, 1.04, 0.004), "gunmetal", 0)
        m.box((0, -0.57 + i * 0.173, 0.823), (1.24, 0.012, 0.004), "gunmetal", 0)
    m.box((0, 0.74, 1.38), (1.85, 0.3, 1.25), "composite", 0.12)
    m.box((0, 0.58, 1.4), (1.3, 0.03, 0.8), "panels_dark", 0)
    for x in (-0.45, 0.0, 0.45):
        m.cyl((x, 0.54, 1.55), 0.17, 0.07, "composite", "y", 12)
        m.cyl((x, 0.53, 1.55), 0.13, 0.09, ("plastic_blue", "copper", "plastic_yellow")[int(x / 0.45) + 1], "y", 12)
    for x in (-0.82, 0.82):
        m.box((x, -0.4, 1.3), (0.13, 0.13, 1.1), "composite", 0.04)
        m.box((x, 0.1, 1.9), (0.16, 1.3, 0.14), "composite", 0.04)
        m.box((x * 0.9, -0.4, 1.35), (0.02, 0.05, 0.9), "glow:cyan*3", 0)
    m.box((0, -0.15, 1.86), (1.7, 0.14, 0.11), "galv", 0.02)
    m.box((0.18, -0.15, 1.7), (0.3, 0.26, 0.28), "composite", 0.06)
    m.rod((0.18, -0.15, 1.58), (0.1, -0.15, 1.3), 0.05, "gunmetal")
    m.rod((0.1, -0.15, 1.3), (0.1, -0.15, 1.1), 0.035, "steel", top=0.008)
    m.ball((0.1, -0.15, 1.09), 0.04, "glow:white*5", 6, 4)
    m.halo((0.1, -0.3, 1.09), 0.5, "cyan", 0.5)
    for k in range(5):
        ring(m, (0.1, -0.15, 0.86 + k * 0.045), 0.2 - (k % 2) * 0.01, 0.024, "composite" if k < 4 else "glow:cyan*3", "z", 12, 4,
             1.0 if k < 4 else 0.6)
    m.halo((0, -0.6, 1.1), 2.0, "cyan", 0.13)
    m.pool((0, -1.3, 0), 2.6, "cyan", 0.14)
    m.cable((-0.6, 0.85, 1.9), (-0.95, 0.9, 0.05), 0.02, 0.04, 2)


@prop(1, 1)
def anvil_press(m):
    """A C-frame press squatting over an anvil with a hot billet on it."""
    m.box((0, 0.05, 0.08), (0.86, 0.82, 0.16), "gunmetal", 0.03)
    stripes(m, (0, -0.37, 0.09), 0.8)
    m.prism([(0.12, 0.16), (0.42, 0.16), (0.42, 2.05), (-0.22, 2.05), (-0.22, 1.66), (0.12, 1.55)], 0.42, "paint_orange",
            (-0.21, 0, 0), axis="x")
    m.lathe((0, -0.12, 0.16), [(0.2, 0), (0.13, 0.18), (0.13, 0.42), (0.19, 0.5)], "black", 8)
    m.box((0, -0.12, 0.73), (0.56, 0.34, 0.15), "steel", 0.03)
    m.cyl((-0.38, -0.12, 0.74), 0.08, 0.22, "steel", "x", 8, 0.01)
    m.box((0.02, -0.13, 0.84), (0.34, 0.12, 0.08), "glow:sodium*4", 0.015)
    m.halo((0, -0.32, 0.86), 0.7, "sodium", 0.45)
    m.cyl((0, -0.1, 2.25), 0.2, 0.48, "gunmetal", sides=10)
    m.cyl((0, -0.1, 2.52), 0.14, 0.08, "galv", sides=10)
    m.cyl((0, -0.1, 1.48), 0.085, 0.42, "galv", sides=8)
    m.box((0, -0.11, 1.18), (0.42, 0.3, 0.24), "gunmetal", 0.04)
    m.pipe([(0.16, -0.1, 2.3), (0.36, 0.1, 2.3), (0.38, 0.3, 1.2), (0.3, 0.35, 0.2)], 0.035, "black")
    m.rod((0.23, -0.05, 1.0), (0.45, -0.35, 1.35), 0.022, "galv")
    m.ball((0.45, -0.35, 1.36), 0.06, "plastic_red", 8, 5)
    m.cyl((-0.1, -0.22, 1.86), 0.09, 0.05, "composite", "y", 10)
    m.box((0.0, -0.215, 1.86), (0.012, 0.012, 0.08), "black", 0, turn=(0, 35, 0))
    m.pool((0, -0.6, 0), 1.6, "sodium", 0.18)


@prop(2, 1)
def scales(m):
    """A weighbridge plate and a big round dial on a post: the needle never lies."""
    m.box((-0.2, -0.02, 0.07), (1.4, 0.88, 0.14), "gunmetal", 0.02)
    m.box((-0.2, -0.02, 0.15), (1.26, 0.76, 0.03), "galv", 0.005)
    stripes(m, (-0.2, -0.47, 0.07), 1.3)
    m.box((-0.45, 0.0, 0.42), (0.55, 0.5, 0.5), "wood", 0.02, turn=14)
    m.box((-0.45, 0.0, 0.42), (0.6, 0.1, 0.52), "rust", 0, turn=14)
    mound(m, (0.12, -0.05, 0.16), 0.3, 0.3, 0.3, "rust", 8, 2, 0.3)
    m.box((0.7, 0.15, 0.75), (0.18, 0.16, 1.45), "paint_green", 0.04)
    m.cyl((0.68, 0.08, 1.75), 0.46, 0.2, "brass", "y", 18)
    m.cyl((0.68, -0.03, 1.75), 0.39, 0.03, "glow:warm*1.4", "y", 18)
    for k in range(9):
        a = math.radians(-135 + k * 33.75)
        m.box((0.68 + 0.31 * math.sin(a), -0.05, 1.75 + 0.31 * math.cos(a)), (0.025, 0.012, 0.09), "black", 0,
              turn=(0, math.degrees(a), 0))
    m.box((0.76, -0.065, 1.86), (0.035, 0.015, 0.36), "paint_red", 0, turn=(0, 36, 0))
    m.cyl((0.68, -0.07, 1.75), 0.05, 0.03, "black", "y", 8)
    m.halo((0.68, -0.25, 1.75), 1.2, "warm", 0.18)
    m.cyl((0.68, 0.1, 2.28), 0.05, 0.16, "brass", sides=8)
    m.ball((0.68, 0.1, 2.4), 0.08, "brass", 8, 5)
    for i in range(3):
        m.cyl((1.05 + 0.1 * i, -0.25 + 0.03 * i, 0.07 + 0.02 * i), 0.1 - 0.02 * i, 0.14 + 0.04 * i, "black", sides=8)
    m.pool((0.4, -0.6, 0), 1.8, "warm", 0.15)


if __name__ == "__main__":
    nk.run("works", BUILDERS)
