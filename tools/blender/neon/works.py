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


def stripes(m, c, width, height=0.16, facing="-y"):
    """Hazard paint in a band `height` high, tiled so the diagonals keep their slant."""
    n = max(1, round(width / (height * 4)))
    piece = width / n
    along = {"-y": (1, 0), "+y": (-1, 0), "+x": (0, 1), "-x": (0, -1)}[facing]
    for i in range(n):
        off = -width / 2 + piece * (i + 0.5)
        m.sign("hazard", (c[0] + along[0] * off, c[1] + along[1] * off, c[2]), width=piece, height=height, facing=facing,
               housing=None, power=0)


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
    mound(m, (0, 0, 0), 0.99, 0.95, 0.8 if live else 0.36, "black" if live else "concrete", 12, 3, 0.25)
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
        scatter(m, (0, 0, 0.08), 0.8, 0.8, 14, ["concrete_dark", "plaster", "rust"], (0.1, 0.28), (0.05, 0.12), 30, 0.22)
        m.rod((0.2, 0.1, 0.25), (0.75, -0.3, 0.7), 0.035, "rust", 5)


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
        for c, ax in (((-0.8, -0.55, 0.3), "x"), ((0.0, -0.7, 0.3), "x"), ((0.15, -0.55, 0.72), "y"), ((-0.5, -0.35, 1.05), "x")):
            spring(c, ax)
        for i in range(4):
            m.box((1.35, -0.68, 0.14 + i * 0.09), (1.4 - i * 0.25, 0.22, 0.07), "galv", 0.01, turn=12)
        glint(m, (0.0, -0.75, 1.15), size=1.0)
        rag(m, (-1.3, -0.82, 2.0), 0.55, wide=0.42)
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
        if cells:
            m.box((0, 0, 0), (1.55, 0.07, 1.05), "galv", 0.01)
            m.box((0, -0.04, 0), (1.45, 0.02, 0.95), "paint_blue", 0)
        else:
            for dx, dz, w, h in ((0, 0.49, 1.55, 0.07), (0, -0.49, 1.55, 0.07), (0.74, 0, 0.07, 1.05), (-0.74, 0, 0.07, 1.05),
                                 (-0.2, 0, 0.04, 1.0)):
                m.box((dx, 0, dz), (w, 0.07, h), "galv", 0)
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
    mound(m, (0, 0, 0), 0.95, 0.9, 0.5 if live else 0.16, "plastic_black" if live else "concrete_dark")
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
        scatter(m, (0, 0, 0.1), 0.8, 0.75, 14, ["paint_grey", "tarp_green", "galv"], (0.1, 0.26), (0.01, 0.05), 20, 0.1)
        for x, y, t in ((-0.3, 0.2, 20), (0.4, -0.25, -35)):
            m.box((x, y, 0.3), (0.5, 0.42, 0.04), "composite", 0, turn=t)
            for dx, dy, w, h in ((0, 0.2, 0.5, 0.04), (0, -0.2, 0.5, 0.04), (0.23, 0, 0.04, 0.42), (-0.23, 0, 0.04, 0.42)):
                c, q = math.cos(math.radians(t)), math.sin(math.radians(t))
                m.box((x + dx * c - dy * q, y + dx * q + dy * c, 0.4), (w, h, 0.18), "composite", 0, turn=t)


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
            case((x, y, 0.14), 0.4, m.rng.uniform(-30, 30), "paint_grey")
        scatter(m, (0, -0.5, 0.14), 0.7, 0.3, 8, ["gunmetal", "rust", "galv"], (0.08, 0.2), (0.02, 0.06), 10)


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
        m.box((2.98, -0.55, 1.7), (0.1, 0.8, 1.6), skin, 0.02, turn=(0, 0, -25))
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
        m.push((x - side * 0.1, -0.05, 0.98), side * (22 if side > 0 or live else 8))
        m.box((0, -0.3, 0), (0.06, 0.62, 1.45), "paint_grey", 0.01)
        m.sign("sticker_volt", (side * 0.04, -0.3, 0.25), width=0.3, facing="+x" if side > 0 else "-x", housing=None, power=0)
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
        m.box((0.3, -1.3, 0.48), (1.9, 0.14, 1.2), "composite", 0.3, turn=(-72, 0, 14))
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
    m.box((0.54, 0.15, 0.75), (0.18, 0.16, 1.45), "paint_green", 0.04)
    m.cyl((0.52, 0.08, 1.75), 0.46, 0.2, "brass", "y", 18)
    m.cyl((0.52, -0.03, 1.75), 0.39, 0.03, "glow:warm*1.4", "y", 18)
    for k in range(9):
        a = math.radians(-135 + k * 33.75)
        m.box((0.52 + 0.31 * math.sin(a), -0.05, 1.75 + 0.31 * math.cos(a)), (0.025, 0.012, 0.09), "black", 0,
              turn=(0, math.degrees(a), 0))
    m.box((0.6, -0.065, 1.86), (0.035, 0.015, 0.36), "paint_red", 0, turn=(0, 36, 0))
    m.cyl((0.52, -0.07, 1.75), 0.05, 0.03, "black", "y", 8)
    m.halo((0.52, -0.25, 1.75), 1.2, "warm", 0.18)
    m.cyl((0.52, 0.1, 2.28), 0.05, 0.16, "brass", sides=8)
    m.ball((0.52, 0.1, 2.4), 0.08, "brass", 8, 5)
    for i in range(3):
        m.cyl((0.72 + 0.09 * i, -0.25 + 0.03 * i, 0.07 + 0.02 * i), 0.1 - 0.02 * i, 0.14 + 0.04 * i, "black", sides=8)
    m.pool((0.4, -0.6, 0), 1.8, "warm", 0.15)


# =====================================================================================================================
# The Line.
# =====================================================================================================================
NOSE = [(-0.95, -2.2), (-0.82, -2.64), (-0.48, -2.91), (0.0, -3.0), (0.48, -2.91), (0.82, -2.64), (0.95, -2.2)]


@prop(2, 6, centred=False)
def tram_body(m):
    """A tram car, nose to -y: art-deco nose, patched flanks, an ad wrap, warm windows, a door hole each side.
    Origin: the middle of the car at rail level."""
    for y in (-2.0, 2.0):
        m.box((0, y, 0.33), (1.3, 1.25, 0.16), "black")
        for x in (-0.72, 0.72):
            for dy in (-0.38, 0.38):
                wheel(m, (x, y + dy, 0.24), 0.24, 0.12, "x", "gunmetal", "rust", 12)
    m.box((0, 0.1, 0.45), (1.86, 5.6, 0.1), "gunmetal", 0.02)
    m.box((0, 0.1, 0.505), (1.74, 5.4, 0.02), "wood", 0)
    # the nose: skirt, waist, chrome speed lines, visor and crown
    def cap(z0, z1, surface, grow=1.0):
        m.prism([(x * grow, -2.2 + (y + 2.2) * grow) for x, y in NOSE], z1 - z0, surface, (0, 0, z0))
    cap(0.4, 0.82, "paint_teal")
    cap(0.82, 1.3, "cloth_cream")
    for z in (0.82, 1.02, 1.12):
        cap(z, z + 0.035, "galv", 1.02)
    cap(2.02, 2.3, "paint_teal")
    cap(2.3, 2.45, "paint_grey", 0.92)
    cap(2.45, 2.54, "paint_grey", 0.72)
    for p, q in zip(NOSE, NOSE[1:]):
        mid = ((p[0] + q[0]) / 2 * 0.97, -2.2 + ((p[1] + q[1]) / 2 + 2.2) * 0.97)
        angle = math.degrees(math.atan2(q[1] - p[1], q[0] - p[0]))
        length = math.hypot(q[0] - p[0], q[1] - p[1])
        m.window((mid[0], mid[1], 1.66), length - 0.03, 0.7, facing=angle, light="warm", frame="gunmetal", lit=0.25)
    m.sign("way_line", (0, -3.01, 2.17), width=0.72, housing="black", depth=0.05, power=1.8)
    m.cyl((0, -3.02, 0.99), 0.14, 0.1, "galv", "y", 12)
    m.cyl((0, -3.08, 0.99), 0.1, 0.03, "glow:warm*6", "y", 12)
    m.halo((0, -3.18, 0.99), 0.8, "warm", 0.45)
    m.pool((0, -4.2, 0), 2.0, "warm", 0.16, 3.0)
    m.box((0, -3.02, 0.52), (0.9, 0.18, 0.14), "gunmetal", 0.04)
    # the flanks
    for side, facing in ((-1, "-x"), (1, "+x")):
        x = side * 0.91
        for y0, y1, paint in ((-2.2, -0.5, "paint_teal"), (0.5, 1.75, "paint_teal" if side < 0 else "paint_red"),
                              (1.75, 2.85, "rust" if side < 0 else "paint_teal")):
            mid, ln = (y0 + y1) / 2, y1 - y0
            m.box((x, mid, 0.83), (0.08, ln, 0.68), paint, 0.01)
            m.box((x + side * 0.01, mid, 1.23), (0.09, ln, 0.13), "cloth_cream", 0)
            m.box((x + side * 0.015, mid, 0.55), (0.09, ln, 0.05), "galv", 0)
            m.box((x, mid, 2.13), (0.08, ln, 0.22), "paint_teal", 0)
            m.window((side * 0.94, mid, 1.67), ln - 0.14, 0.68, facing=facing, cells=(max(2, round(ln / 0.55)), 1),
                     frame="gunmetal", lit=0.85)
        for y in (-2.2, -0.53, 0.53, 1.75, 2.83):
            m.box((x + side * 0.01, y, 1.65), (0.09, 0.09, 0.82), "gunmetal", 0)
        m.box((x, 0, 2.16), (0.09, 1.0, 0.16), "gunmetal", 0)
        m.sign("poster_volt" if side < 0 else "poster_moss", (side * 0.965, -1.35, 0.93), height=0.74, facing=facing,
               housing=None, power=0)
        m.sign("graffiti_0" if side < 0 else "graffiti_2", (side * 0.965, 1.15, 0.85), width=0.85, facing=facing,
               housing=None, power=0)
        m.sign("ticker_line", (side * 0.97, -1.32, 2.14), width=1.65, facing=facing, housing=None, power=1.6)
        m.sign("ticker_line", (side * 0.97, 1.62, 2.14), width=1.65, facing=facing, housing=None, power=1.6)
        m.box((side * 0.93, 0, 0.42), (0.1, 1.0, 0.06), "paint_yellow", 0)
    # the tail
    m.box((0, 2.9, 0.86), (1.86, 0.14, 0.86), "paint_teal", 0.04)
    m.box((0, 2.9, 2.13), (1.86, 0.14, 0.26), "paint_teal", 0.04)
    m.window((0, 2.95, 1.65), 1.5, 0.66, facing="+y", cells=(3, 1), lit=0.5)
    for x in (-0.88, 0.88):
        m.box((x, 2.9, 1.65), (0.1, 0.14, 0.75), "paint_teal", 0.01)
    for x in (-0.6, 0.6):
        m.box((x, 2.985, 0.85), (0.16, 0.03, 0.1), "glow:red*4", 0)
    # inside, seen through the doors
    for x, y in ((-0.55, -1.0), (0.55, 1.0), (-0.55, 1.0), (0.55, -1.0)):
        m.box((x, y, 0.72), (0.5, 0.35, 0.42), "cloth_red", 0.05)
    m.rod((0, 0, 0.5), (0, 0, 2.2), 0.025, "brass")
    m.box((0, 0, 2.2), (0.6, 0.16, 0.03), "glow:warm*3", 0)
    # the roof
    m.box((0, 0.35, 2.3), (1.9, 5.15, 0.12), "paint_grey", 0.05)
    m.box((0, 0.45, 2.42), (1.5, 4.7, 0.12), "corrugated", 0.05)
    m.box((0.1, -1.35, 2.62), (1.0, 1.1, 0.26), "paint_white", 0.07)
    for x in (-0.15, 0.35):
        m.cyl((x, -1.35, 2.76), 0.19, 0.03, "black", sides=10)
    m.box((-0.45, 2.2, 2.55), (0.45, 0.7, 0.16), "panels_dark", 0.03)
    for x in (-0.4, 0.4):
        m.rod((x, 0.5, 2.48), (x, 1.15, 2.95), 0.025, "gunmetal", 4)
        m.rod((x, 1.15, 2.95), (x, 0.55, 3.35), 0.02, "gunmetal", 4)
    m.box((0, 0.55, 3.37), (1.3, 0.14, 0.04), "galv", 0)
    m.pipe([(-0.7, -2.1, 2.45), (-0.7, -0.2, 2.55), (-0.7, 1.8, 2.5)], 0.035, "rubber", 5)


@prop(1, 1, grime=0.0, centred=False)
def tram_door(m):
    """One sliding leaf, 1.0 wide and 1.64 high, thin in x. Origin at its middle."""
    for z, h, surface in ((-0.46, 0.72, "paint_red"), (0.74, 0.16, "paint_red")):
        m.box((0, 0, z), (0.07, 0.99, h), surface, 0.01)
    for y in (-0.44, 0.44):
        m.box((0, y, 0.28), (0.07, 0.11, 0.78), "paint_red", 0)
    for s, facing in ((-1, "-x"), (1, "+x")):
        m.window((s * 0.01, 0, 0.28), 0.76, 0.76, facing=facing, cells=(2, 1), frame=None, lit=0.8)
        m.box((s * 0.045, 0.34, -0.15), (0.03, 0.05, 0.42), "brass", 0)
        for z in (-0.18, -0.26):
            m.box((s * 0.04, -0.05, z - 0.3), (0.012, 0.8, 0.03), "galv", 0)
    m.box((0, 0, 0.28), (0.08, 0.04, 0.78), "gunmetal", 0)


@prop(4, 3)
def platform_4(m):
    """A length of platform, 0.45 high, the yellow edge to the front."""
    m.box((0, 0.05, 0.2), (4.0, 2.9, 0.4), "concrete_dark", 0)
    for i in range(4):
        m.box((-1.5 + i, 0.1, 0.425), (0.985, 2.6, 0.05), "concrete", 0.008)
        m.box((-1.5 + i, -1.34, 0.425), (0.985, 0.28, 0.05), "paint_yellow", 0.008)
        for k in range(6):
            m.box((-1.9 + i + k * 0.16, -1.05, 0.455), (0.07, 0.07, 0.012), "concrete_dark", 0)
        m.box((-1.5 + i, -1.46, 0.2), (0.5, 0.03, 0.14), "black", 0)
    m.box((0, -1.47, 0.38), (4.0, 0.06, 0.06), "rust", 0)
    m.box((0.55, 0.4, 0.452), (0.7, 0.5, 0.008), "asphalt", 0, turn=17)
    m.box((-1.3, 0.8, 0.455), (0.5, 0.35, 0.012), "galv", 0)
    m.sign("graffiti_1", (-1.0, -1.47, 0.2), width=0.6, housing=None, power=0)
    # where the doors will stop, a drain, weeds in the joints and litter
    for y in (-0.72, -0.56):
        m.box((0, y, 0.453), (1.1, 0.07, 0.006), "paint_white", 0)
    for x in (-0.55, 0.55):
        m.box((x, -0.8, 0.453), (0.07, 0.34, 0.006), "paint_white", 0)
    m.box((1.35, 0.95, 0.455), (0.5, 0.34, 0.01), "black", 0)
    for i in range(4):
        m.box((1.17 + i * 0.12, 0.95, 0.465), (0.04, 0.34, 0.012), "rust", 0)
    for x, y in ((-1.0, -0.3), (-0.98, 0.0), (-1.02, 0.45), (1.0, 1.25), (1.9, -0.6), (0.0, 1.3)):
        for k in range(4):
            m.box((x + m.rng.uniform(-0.06, 0.06), y + m.rng.uniform(-0.12, 0.12), 0.49), (0.03, 0.11, 0.09),
                  "leaf" if k % 2 else "leaf_dry", 0, turn=(m.rng.uniform(-35, 35), m.rng.uniform(-35, 35), k * 47))
    scatter(m, (-0.3, 0.9, 0.45), 1.4, 0.4, 6, ["paint_white", "plastic_red", "cloth_cream"], (0.07, 0.15), (0.01, 0.03), 8)


@prop(8, 3)
def platform_canopy(m):
    """A butterfly roof on two Y pillars with lamps, the way sign and the train screen."""
    for x in (-2.7, 2.7):
        m.box((x, 0.15, 0.2), (0.42, 0.42, 0.4), "concrete", 0.05)
        m.cyl((x, 0.15, 1.4), 0.11, 2.4, "paint_green", sides=8)
        for y, z in ((-1.25, 3.42), (1.35, 3.42)):
            m.rod((x, 0.15, 2.5), (x, y, z), 0.08, "paint_green", 6)
        m.box((x, 0.15, 3.05), (0.14, 0.9, 0.08), "paint_green", 0.02)
        ring(m, (x, 0.15, 2.45), 0.16, 0.03, "brass", "z", 10, 4)
    for i, surface in enumerate(("corrugated", "corrugated_rust", "corrugated", "corrugated_green")):
        x = -3.0 + i * 2.0
        m.box((x, -0.65, 3.3), (1.98, 1.7, 0.07), surface, 0.01, turn=(-14, 0, 0))
        if i != 2:
            m.box((x, 0.95, 3.3), (1.98, 1.7, 0.07), surface, 0.01, turn=(14, 0, 0))
        else:
            for dx in (-0.6, 0.0, 0.6):
                m.rod((x + dx, 0.2, 3.1), (x + dx, 1.75, 3.5), 0.03, "rust", 4)
            m.box((x + 0.45, 1.1, 3.36), (0.9, 1.3, 0.03), "tarp_blue", 0, turn=(14, 0, 4))
    for y, z in ((-1.45, 3.51), (1.75, 3.51)):
        m.box((0, y, z), (8.0, 0.1, 0.12), "paint_green", 0.02)
    m.box((0, 0.15, 3.07), (8.0, 0.24, 0.14), "gunmetal", 0.02)
    for i, x in enumerate((-1.6, 1.6)):
        m.rod((x, -0.5, 3.15), (x, -0.5, 2.8), 0.015, "black", 4)
        m.lathe((x, -0.5, 2.66), [(0.24, 0), (0.14, 0.1), (0.05, 0.16)], "paint_green", 10)
        m.cyl((x, -0.5, 2.655), 0.19, 0.012, "%s*6" % ("glow:warm" if i else "flicker:warm"), sides=10)
        m.halo((x, -0.62, 2.62), 0.8, "warm", 0.3)
        m.pool((x, -0.5, 0.46), 2.6, "warm", 0.2)
    m.sign("way_line", (-0.2, -1.5, 3.05), width=1.7, power=1.6)
    m.sign("screen_trains", (1.3, -0.1, 2.35), width=0.95, power=1.5)
    m.rod((1.3, -0.04, 2.7), (1.3, 0.12, 3.05), 0.025, "black", 4)
    m.cable((-2.7, 0.3, 3.05), (2.7, 0.3, 3.05), 0.3, 0.02, 3)
    m.light((0, -0.6, 2.5), "warm", 1.6, 6.0)


@prop(1, 1)
def signal(m):
    """A working signal: green, a relay cabinet, a ladder."""
    m.box((0, 0.05, 0.1), (0.66, 0.66, 0.2), "concrete", 0.04)
    m.cyl((0, 0.1, 1.9), 0.075, 3.5, "galv", sides=8)
    ladder(m, 0, 0.27, 0.2, 3.0, "gunmetal", 0.28)
    m.box((0, -0.02, 3.35), (0.42, 0.3, 1.02), "paint_black", 0.08)
    for i, (z, lens) in enumerate(((3.68, "glass"), (3.36, "glass"), (3.04, "glow:green*6"))):
        m.cyl((0, -0.18, z), 0.12, 0.04, lens, "y", 12)
        m.box((0, -0.25, z + 0.14), (0.3, 0.2, 0.03), "paint_black", 0, turn=(-12, 0, 0))
    m.halo((0, -0.35, 3.04), 0.9, "green", 0.5)
    m.pool((0, -0.8, 0), 1.6, "green", 0.14)
    m.box((0.22, 0.02, 1.0), (0.3, 0.26, 0.5), "paint_grey", 0.03)
    m.box((0.22, -0.12, 1.12), (0.04, 0.02, 0.04), "pulse:amber*4", 0)
    stripes(m, (0, -0.29, 0.1), 0.6)
    m.cable((0.22, 0.1, 0.75), (0.1, 0.1, 0.2), 0.05, 0.02, 2)


@prop(1, 1)
def signal_dead(m):
    """Bent, dark and hanging by its wires, with something growing up it."""
    m.push((0.18, 0, 0))
    m.box((0, 0.05, 0.08), (0.66, 0.66, 0.16), "concrete_dark", 0.05, turn=(4, -3, 8))
    m.rod((0, 0.1, 0.1), (0.05, 0.1, 2.3), 0.075, "rust", 8)
    m.rod((0.05, 0.1, 2.3), (-0.28, -0.02, 3.0), 0.07, "rust", 8)
    m.ball((0.05, 0.1, 2.3), 0.09, "rust", 8, 4)
    m.box((-0.38, -0.12, 2.55), (0.4, 0.28, 0.95), "rust", 0.06, turn=(0, 28, 10))
    for x, z in ((-0.22, 2.83), (-0.37, 2.55), (-0.52, 2.27)):
        m.cyl((x, -0.29, z), 0.11, 0.03, "black", "y", 10)
    m.cable((-0.28, -0.02, 3.0), (-0.55, -0.1, 1.9), -0.02, 0.018, 2, "black")
    for k in range(14):
        t = k / 14
        m.box((0.1 * math.cos(k * 2.1) + 0.03, 0.1 + 0.1 * math.sin(k * 2.1), 0.2 + t * 1.9),
              (0.16, 0.12, 0.05), "leaf_dry" if k % 3 else "leaf", 0, turn=(m.rng.uniform(-30, 30), 20, k * 67))
    scatter(m, (0, -0.2, 0.0), 0.35, 0.25, 6, ["rust", "black"], (0.08, 0.2), (0.02, 0.05), 15)
    m.pop()


@prop(4, 1)
def crossing_barrier(m):
    """A red and white arm stuck not quite down, lamps still arguing."""
    m.box((-1.72, 0, 0.08), (0.5, 0.6, 0.16), "concrete", 0.04)
    m.box((-1.72, 0, 0.62), (0.3, 0.34, 0.96), "paint_yellow", 0.06)
    m.cyl((-1.72, -0.2, 0.95), 0.09, 0.06, "gunmetal", "y", 8)
    lift = math.radians(5)
    a, z = -1.72, 0.95
    for i in range(10):
        x0, x1 = a + i * 0.36, a + (i + 1) * 0.36
        m.rod((x0, -0.24, z + (x0 - a) * math.tan(lift)), (x1, -0.24, z + (x1 - a) * math.tan(lift)), 0.065,
              "paint_red" if i % 2 == 0 else "paint_white", 8)
    m.box((-1.98, -0.24, 0.93), (0.45, 0.2, 0.3), "gunmetal", 0.05)
    for x in (-0.2, 1.3):
        h = z + (x - a) * math.tan(lift) + 0.09
        m.cyl((x, -0.24, h), 0.07, 0.08, "pulse:red*5", sides=8)
        m.halo((x, -0.35, h + 0.03), 0.55, "red", 0.4)
    for i in range(9):
        x = -1.2 + i * 0.32
        m.rod((x, -0.24, z + (x - a) * math.tan(lift) - 0.05), (x, -0.24, 0.55), 0.012, "galv", 4)
    m.box((-1.72, 0.0, 1.35), (0.07, 0.07, 0.6), "galv", 0)
    m.box((-1.72, -0.02, 1.7), (0.4, 0.1, 0.22), "black")
    for x in (-1.82, -1.62):
        m.cyl((x, -0.09, 1.7), 0.065, 0.03, "flicker:red*5", "y", 8)
    m.box((1.82, -0.24, 0.45), (0.12, 0.14, 0.9), "rust", 0.02)
    m.box((1.82, -0.24, 0.05), (0.3, 0.36, 0.1), "concrete", 0.02)


@prop(2, 2)
def buffer_stop(m):
    """The end of the line: a sprung beam on braced rails, facing -x, a red lamp."""
    for y in (-0.72, 0.72):
        m.box((0, y, 0.1), (2.0, 0.09, 0.12), "rust", 0.01)
        m.rod((-0.15, y, 0.12), (-0.15, y, 1.05), 0.09, "gunmetal", 6)
        m.rod((0.85, y, 0.14), (-0.15, y, 0.98), 0.07, "rust", 6)
        m.rod((0.35, y, 0.14), (-0.15, y, 0.6), 0.05, "rust", 4)
        m.cyl((-0.42, y * 0.8, 0.92), 0.08, 0.4, "galv", "x", 8)
        ring(m, (-0.4, y * 0.8, 0.92), 0.11, 0.025, "black", "x", 8, 4)
        m.cyl((-0.66, y * 0.8, 0.92), 0.22, 0.1, "steel", "x", 12)
    for x in (-0.7, -0.2, 0.35, 0.8):
        m.box((x, 0, 0.03), (0.22, 1.85, 0.07), "wood", 0.01)
    m.box((-0.15, 0, 0.92), (0.24, 1.85, 0.34), "paint_red", 0.04)
    for y in (-0.45, 0.0, 0.45):
        m.box((-0.28, y, 0.92), (0.02, 0.22, 0.3), "paint_white", 0, turn=(30, 0, 0))
    m.box((-0.15, 0.0, 1.17), (0.16, 0.18, 0.16), "black")
    m.cyl((-0.25, 0.0, 1.18), 0.07, 0.04, "pulse:red*6", "x", 8)
    m.halo((-0.32, -0.1, 1.18), 0.7, "red", 0.4)
    m.pool((-1.1, 0, 0), 1.8, "red", 0.14)
    mound(m, (0.65, 0, 0), 0.35, 0.6, 0.35, "soil", 8, 2, 0.3)


@prop(8, 2, grime=0.0)
def rail_straight(m):
    """Eight metres of full-size track along x. Sleepers every half metre, so lengths butt together."""
    m.quad((-4, -0.98, 0.012), (4, -0.98, 0.012), (4, -0.8, 0.055), (-4, -0.8, 0.055), "concrete_dark")
    m.quad((-4, -0.8, 0.055), (4, -0.8, 0.055), (4, 0.8, 0.055), (-4, 0.8, 0.055), "soil")
    m.quad((-4, 0.8, 0.055), (4, 0.8, 0.055), (4, 0.98, 0.012), (-4, 0.98, 0.012), "concrete_dark")
    for i in range(16):
        x = -3.75 + i * 0.5
        m.box((x, m.rng.uniform(-0.02, 0.02), 0.078), (0.24, 1.82, 0.05), "rust" if i == 11 else "wood", 0.008,
              turn=m.rng.uniform(-1.5, 1.5))
        for y in (-0.72, 0.72):
            m.box((x, y, 0.108), (0.13, 0.2, 0.014), "gunmetal", 0)
    for y in (-0.72, 0.72):
        m.box((0, y, 0.122), (8.0, 0.12, 0.022), "rust", 0)
        m.box((0, y, 0.145), (8.0, 0.03, 0.03), "rust", 0)
        m.box((0, y, 0.175), (8.0, 0.07, 0.035), "galv", 0)
    for _ in range(90):
        s = m.rng.uniform(0.04, 0.1)
        m.box((m.rng.uniform(-3.9, 3.9), m.rng.uniform(-0.9, 0.9), 0.06), (s, s * 0.8, s * 0.6),
              m.rng.choice(["concrete", "concrete_dark", "rust"]), 0, turn=(0, 0, m.rng.uniform(0, 90)))


@prop(2, 2)
def handcar(m):
    """A pump trolley: a see-saw on an A-frame, a lamp, somebody's lunch."""
    for x in (-0.62, 0.62):
        m.cyl((x, 0, 0.3), 0.04, 1.6, "gunmetal", "y", 6)
        for y in (-0.72, 0.72):
            ring(m, (x, y, 0.3), 0.27, 0.05, "rust", "y", 12, 5)
            for a in range(0, 180, 60):
                m.box((x, y, 0.3), (0.5, 0.04, 0.035), "rust", 0, turn=(0, a, 0))
    for i in range(6):
        m.box((0, -0.62 + i * 0.25, 0.5), (1.75, 0.23, 0.07), "wood", 0.01)
    for y in (-0.16, 0.16):
        m.rod((-0.3, y, 0.53), (0, y, 1.15), 0.04, "paint_red", 6)
        m.rod((0.3, y, 0.53), (0, y, 1.15), 0.04, "paint_red", 6)
    m.rod((-0.75, 0, 0.98), (0.75, 0, 1.33), 0.05, "gunmetal", 6)
    for x, z in ((-0.75, 0.98), (0.75, 1.33)):
        m.cyl((x, 0, z), 0.035, 0.7, "galv", "y", 6)
    gear(m, (0, -0.22, 0.75), 0.18, 0.05, "steel", 10, "y")
    m.rod((0, -0.22, 0.75), (-0.35, -0.22, 1.05), 0.022, "steel")
    m.box((0.55, 0.45, 0.7), (0.4, 0.35, 0.32), "paint_green", 0.03, turn=12)
    m.box((-0.6, -0.45, 0.62), (0.3, 0.3, 0.18), "tarp_orange", 0.08)
    m.rod((0.82, -0.55, 0.53), (0.82, -0.55, 1.35), 0.025, "galv")
    m.box((0.82, -0.55, 1.42), (0.14, 0.14, 0.18), "glow:amber*5", 0)
    m.box((0.82, -0.55, 1.54), (0.2, 0.2, 0.05), "black")
    m.halo((0.82, -0.68, 1.42), 0.7, "amber", 0.4)
    m.pool((0.8, -0.9, 0), 1.6, "amber", 0.18)


def bogies(m):
    for x in (-2.35, 2.35):
        m.box((x, 0, 0.4), (1.5, 1.3, 0.2), "black")
        for dx in (-0.45, 0.45):
            for y in (-0.72, 0.72):
                wheel(m, (x + dx, y, 0.3), 0.3, 0.13, "y", "gunmetal", "rust", 12)
    m.box((0, 0, 0.66), (6.7, 1.6, 0.18), "gunmetal", 0.03)
    for x in (-3.42, 3.42):
        for y in (-0.55, 0.55):
            m.cyl((x, y, 0.66), 0.1, 0.14, "steel", "x", 8)
        m.box((x * 0.985, 0, 0.66), (0.14, 1.5, 0.2), "paint_red", 0.02)


@prop(7, 2)
def wagon_open(m):
    """A gondola heaped with scrap."""
    bogies(m)
    for y in (-0.82, 0.82):
        m.box((0, y, 1.25), (6.4, 0.09, 1.0), "corrugated_ochre", 0.02)
        for i in range(8):
            m.box((-3.15 + i * 0.9, y * 1.08, 1.28), (0.1, 0.08, 1.05), "rust", 0.01)
        m.box((0, y, 1.78), (6.55, 0.18, 0.09), "rust", 0.02)
    for x in (-3.22, 3.22):
        m.box((x, 0, 1.25), (0.1, 1.7, 1.0), "corrugated_rust", 0.02)
    for x, h in ((-2.0, 0.85), (0.1, 0.6), (2.0, 0.95)):
        mound(m, (x, 0, 1.25), 1.2, 0.75, h, "rust", 9, 2, 0.25)
    scatter(m, (0, 0, 1.75), 2.8, 0.6, 30, ["rust", "steel", "corrugated", "paint_teal", "paint_white"], (0.2, 0.7), lift=0.4)
    bars(m, (0.5, 0, 1.9), 2.6, 0.6, 9, "steel", (0.5, 1.1), 0.035, 0.6)
    wheel(m, (-1.0, -0.2, 2.15), 0.4, 0.22, "y")
    m.sign("graffiti_3", (1.35, -0.93, 1.25), width=1.25, housing=None, power=0)


@prop(7, 2)
def wagon_box(m):
    """A goods van: arched roof, its sliding door left open on a lamp."""
    bogies(m)
    for x0, x1 in ((-3.25, -0.7), (0.85, 3.25)):
        m.box(((x0 + x1) / 2, -0.8, 1.65), (x1 - x0, 0.1, 1.8), "paint_red", 0.02)
        for x in (x0 + 0.1, (x0 + x1) / 2, x1 - 0.1):
            m.box((x, -0.87, 1.65), (0.1, 0.05, 1.8), "rust", 0)
    m.box((0, 0.8, 1.65), (6.5, 0.1, 1.8), "paint_red", 0.02)
    for x in (-3.2, 3.2):
        m.box((x, 0, 1.65), (0.1, 1.7, 1.8), "paint_red", 0.02)
    m.box((0.05, -0.35, 2.2), (1.5, 0.05, 0.7), "black", 0)
    m.box((-0.15, -0.4, 1.05), (0.7, 0.6, 0.55), "wood", 0.02, turn=8)
    m.box((0.45, -0.3, 0.95), (0.4, 0.4, 0.38), "tarp_green", 0.08)
    m.box((-0.15, -0.45, 1.45), (0.12, 0.12, 0.2), "glow:amber*5", 0)
    m.halo((-0.15, -0.7, 1.45), 1.0, "amber", 0.3)
    m.box((1.55, -0.92, 1.6), (1.5, 0.07, 1.75), "corrugated_rust", 0.01)
    m.box((0.75, -0.9, 2.56), (3.3, 0.07, 0.09), "gunmetal", 0)
    m.sign("graffiti_1", (-1.95, -0.9, 1.5), width=1.35, housing=None, power=0)
    m.sign("poster_union", (1.55, -0.96, 1.75), height=0.8, housing=None, power=0)
    arc = [(-0.95, 2.52), (0.95, 2.52), (0.75, 2.82), (0.3, 2.98), (-0.3, 2.98), (-0.75, 2.82)]
    m.prism(arc, 6.65, "corrugated", (-3.325, 0, 0), axis="x")
    for x in (-2.0, 0.6):
        m.box((x, 0.1, 3.02), (0.6, 0.5, 0.14), "gunmetal", 0.04)
    ladder(m, 3.33, -0.5, 0.7, 2.7, "galv", 0.36, "y")


@prop(7, 2)
def wagon_tank(m):
    """A tanker: one great riveted barrel, domed ends, a walkway on top."""
    bogies(m)
    m.cyl((0, 0, 1.72), 0.9, 5.6, "paint_green", "x", 16)
    for x, end in ((-2.8, -3.15), (2.8, 3.15)):
        m.rod((x, 0, 1.72), (end, 0, 1.72), 0.9, "paint_green", 16, top=0.55)
    for x in (-2.1, -0.7, 0.7, 2.1):
        ring(m, (x, 0, 1.72), 0.92, 0.035, "rust", "x", 16, 4)
    for x in (-2.0, 2.0):
        m.box((x, 0, 0.92), (0.45, 1.5, 0.42), "gunmetal", 0.08)
    m.cyl((0, 0, 2.7), 0.42, 0.3, "paint_green", sides=12)
    m.cyl((0, 0, 2.88), 0.45, 0.07, "rust", sides=12)
    m.box((0, -0.2, 2.66), (3.4, 0.35, 0.05), "galv", 0)
    for x in (-1.65, -0.55, 0.55, 1.65):
        m.rod((x, -0.38, 2.66), (x, -0.38, 3.05), 0.02, "paint_yellow", 4)
    m.rod((-1.65, -0.38, 3.05), (1.65, -0.38, 3.05), 0.025, "paint_yellow", 4)
    ladder(m, 1.3, -0.96, 0.75, 2.65)
    stripes(m, (-0.4, -0.93, 1.72), 1.9)
    m.box((-0.4, -0.91, 1.72), (2.1, 0.03, 0.42), "paint_black", 0)
    m.sign("sticker_no", (-2.0, -0.93, 1.75), width=0.45, housing=None, power=0)
    m.pipe([(2.6, -0.5, 0.95), (2.6, -0.85, 0.95), (1.9, -0.85, 0.85)], 0.07, "copper")


@prop(7, 2)
def freight_engine(m):
    """The head of a freight that nobody drives: a black armoured wedge, nose to -x, no cab, one red eye."""
    bogies(m)
    side = [(-3.7, 0.75), (3.3, 0.75), (3.3, 2.75), (0.4, 2.95), (-1.6, 2.6), (-3.2, 1.55)]
    m.prism(side, 1.8, "paint_black", (0, -0.9, 0), axis="y")
    for x in (-0.6, 0.5, 1.6, 2.7):
        for y in (-0.93, 0.93):
            m.box((x, y, 1.75), (0.1, 0.07, 1.6), "gunmetal", 0.01)
            m.box((x + 0.5, y, 2.1), (0.55, 0.04, 0.5), "corrugated_rust", 0)
    for y in (-0.94, 0.94):
        m.box((-0.2, y, 1.02), (6.6, 0.03, 0.12), "paint_yellow", 0)
        m.box((-1.9, y, 1.32), (1.9, 0.03, 0.05), "glow:red*3", 0)
        m.sign("sticker_no", (-1.2, y * 1.02, 1.72), width=0.6, facing="-y" if y < 0 else "+y", housing=None, power=0)
    m.box((-3.55, 0, 1.38), (0.3, 1.1, 0.34), "gunmetal", 0.05)
    m.cyl((-3.74, 0, 1.38), 0.15, 0.06, "glow:red*8", "x", 12)
    m.halo((-3.95, 0, 1.38), 2.0, "red", 0.5)
    m.pool((-5.0, 0, 0), 3.2, "red", 0.22)
    m.box((-3.75, 0, 0.45), (0.25, 1.9, 0.5), "paint_yellow", 0.03)
    for x in (0.9, 2.1):
        m.cyl((x, 0, 2.95), 0.42, 0.16, "gunmetal", sides=12)
        m.cyl((x, 0, 3.05), 0.36, 0.03, "black", sides=12)
    m.rod((2.9, 0.5, 2.8), (2.9, 0.5, 4.0), 0.025, "gunmetal", 4)
    m.cyl((2.9, 0.5, 4.02), 0.05, 0.08, "pulse:red*6", sides=6)


@prop(1, 2)
def catenary(m):
    """A lattice mast beside the track with an arm reaching over it (to -y)."""
    m.box((0, 0.65, 0.18), (0.6, 0.6, 0.36), "concrete", 0.05)
    for x in (-0.12, 0.12):
        for y in (0.53, 0.77):
            m.rod((x, y, 0.3), (x * 0.6, 0.65 + (y - 0.65) * 0.6, 5.2), 0.028, "galv", 4)
    for i in range(10):
        z = 0.4 + i * 0.48
        m.rod((-0.11, 0.54, z), (0.1, 0.55, z + 0.45), 0.014, "galv", 4)
        m.rod((0.1, 0.76, z), (-0.09, 0.75, z + 0.45), 0.014, "galv", 4)
    m.rod((0, 0.65, 4.7), (0, -0.95, 4.55), 0.04, "gunmetal")
    m.rod((0, 0.65, 5.15), (0, -0.7, 4.6), 0.018, "gunmetal", 4)
    for y in (0.25, -0.75):
        m.lathe((0, y, 4.3), [(0.05, 0), (0.09, 0.05), (0.05, 0.08), (0.09, 0.13), (0.05, 0.17)], "tiles_teal", 8)
    m.rod((0, -0.75, 4.55), (0, -0.75, 4.15), 0.015, "black", 4)
    m.rod((-0.5, -0.75, 4.15), (0.5, -0.75, 4.15), 0.014, "copper", 4)
    m.box((0, 0.42, 1.7), (0.3, 0.04, 0.34), "paint_yellow")
    m.sign("sticker_volt", (0, 0.39, 1.7), width=0.22, housing=None, power=0)
    m.box((0, 0.65, 5.25), (0.14, 0.14, 0.1), "pulse:red*4", 0)
    m.halo((0, 0.5, 5.25), 0.6, "red", 0.3)


@prop(6, 4)
def crane(m):
    """A rail gantry crane, nine metres to the lamp: two A-frames, a lattice girder, a hook."""
    for x in (-2.65, 2.65):
        m.box((x, 0, 0.06), (0.16, 3.9, 0.12), "rust", 0)
        for y in (-1.6, 1.6):
            m.box((x, y, 0.38), (0.5, 0.7, 0.3), "paint_yellow", 0.08)
            for dy in (-0.22, 0.22):
                wheel(m, (x, y + dy, 0.22), 0.16, 0.2, "x", "gunmetal", "rust", 10)
            m.rod((x, y, 0.5), (x, y * 0.18, 7.8), 0.13, "paint_yellow", 6)
            stripes(m, (x, y - 0.36, 0.38), 0.5)
        for z in (2.6, 5.2):
            k = 1.6 - (z - 0.5) / 7.3 * 1.31
            m.rod((x, -k, z), (x, k, z), 0.06, "paint_yellow", 4)
        m.rod((x, -1.25, 2.6), (x, 0.8, 5.2), 0.035, "rust", 4)
    for y in (-0.4, 0.4):
        for z in (7.7, 8.55):
            m.box((0, y, z), (6.2, 0.12, 0.12), "paint_yellow", 0.02)
    for i in range(10):
        x = -3.0 + i * 0.6
        for y in (-0.4, 0.4):
            m.rod((x, y, 7.7), (x + 0.3, y, 8.55), 0.035, "paint_yellow", 4)
            m.rod((x + 0.3, y, 8.55), (x + 0.6, y, 7.7), 0.035, "paint_yellow", 4)
        m.rod((x, -0.4, 8.55), (x, 0.4, 8.55), 0.03, "paint_yellow", 4)
    m.box((0.7, 0, 7.5), (0.9, 1.0, 0.35), "gunmetal", 0.06)
    for x in (0.55, 0.85):
        m.rod((x, 0, 7.35), (x, 0, 3.6), 0.018, "black", 4)
    m.box((0.7, 0, 3.45), (0.5, 0.24, 0.36), "paint_orange", 0.08)
    m.pipe([(0.7, 0, 3.3), (0.7, 0, 2.95), (0.92, 0, 2.82), (1.04, 0, 3.0), (0.99, 0, 3.12)], 0.055, "steel", 6)
    # the cab
    m.box((-1.75, -0.05, 7.0), (1.15, 1.1, 1.1), "paint_orange", 0.08)
    m.window((-1.75, -0.62, 7.08), 0.9, 0.62, cells=(2, 1), lit=1.0)
    m.window((-1.14, -0.05, 7.08), 0.8, 0.62, facing="+x", cells=(2, 1), lit=1.0)
    ladder(m, -2.3, 0.45, 0.6, 7.0, "galv", 0.34)
    m.cable((0.7, 0.4, 7.6), (-1.75, 0.4, 7.6), 0.7, 0.03, 2)
    m.sign("ticker_line", (0, -0.49, 8.12), width=3.6, power=1.2, depth=0.05)
    for x in (-3.0, 3.0):
        m.box((x, 0, 8.72), (0.16, 0.16, 0.14), "pulse:red*6", 0)
        m.halo((x, -0.15, 8.75), 0.9, "red", 0.35)
    m.box((1.9, -0.45, 7.55), (0.34, 0.2, 0.2), "black", 0.04, turn=(30, 0, 0))
    m.box((1.9, -0.52, 7.45), (0.28, 0.12, 0.04), "glow:sodium*6", 0, turn=(30, 0, 0))
    m.halo((1.9, -0.65, 7.45), 0.9, "sodium", 0.4)
    m.beam((1.9, -0.55, 7.42), 1.5, 7.4, "sodium", 0.04)
    m.pool((1.7, -1.0, 0), 4.0, "sodium", 0.16)


def crate(m, c, size, surface="wood", turn=0, band="rust"):
    m.push(c, turn)
    x, y, z = size
    m.box((0, 0, z / 2), size, surface, 0.03)
    for sx in (-1, 1):
        m.box((sx * (x / 2 - 0.09), 0, z / 2), (0.1, y + 0.03, z + 0.03), band, 0)
    m.pop()


@prop(4, 3)
def cargo_stack_a(m):
    """Freight waiting: a small container, crates stepped up beside it, drums, a tag."""
    m.box((-0.95, 0.4, 0.85), (1.9, 1.7, 1.7), "corrugated_blue", 0.04)
    for x in (-1.88, -0.02):
        for y in (-0.43, 1.23):
            m.box((x, y, 0.85), (0.12, 0.12, 1.76), "gunmetal", 0.01)
    m.sign("graffiti_0", (-0.95, -0.47, 0.95), width=1.3, housing=None, power=0)
    crate(m, (-1.1, 0.5, 1.7), (1.1, 0.9, 0.7), "wood", 14)
    crate(m, (0.65, 0.55, 0.0), (1.15, 1.1, 1.0))
    crate(m, (0.55, 0.5, 1.0), (0.85, 0.85, 0.75), "panels_olive", -11, "gunmetal")
    crate(m, (1.45, -0.55, 0.0), (0.8, 0.8, 0.65), "paint_orange", 20, "black")
    for x, y, s in ((-1.55, -0.95, "paint_red"), (-0.95, -1.05, "paint_teal")):
        drum(m, (x, y, 0), s)
    for i in range(3):
        m.box((0.15, -0.85, 0.07 + i * 0.14), (1.0, 0.8, 0.07), "wood", 0.01, turn=4 * i - 5)
    for i in range(5):
        m.box((0.15 + (i % 2) * 0.12 - 0.06, -0.85 + (i % 3) * 0.08, 0.53 + i * 0.13), (0.65 - i * 0.05, 0.4, 0.16),
              "cloth_cream", 0.07, turn=25 * i)
    m.quad((0.9, 0.0, 1.95), (1.85, -0.1, 1.05), (1.9, 1.15, 1.1), (1.0, 1.15, 1.9), "tarp_green", True)
    m.sign("sticker_eye", (0.65, -0.02, 0.55), width=0.34, housing=None, power=0)
    m.box((1.45, -0.99, 0.45), (0.14, 0.02, 0.1), "pulse:amber*4", 0, turn=20)


@prop(3, 3)
def cargo_stack_b(m):
    """A netted, tarped heap on a sledge with a cable drum and long pipe on top."""
    for y in (-0.9, 0.0, 0.9):
        m.box((0, y, 0.09), (2.8, 0.25, 0.18), "wood", 0.02)
    mound(m, (-0.2, 0.1, 0.18), 1.25, 1.2, 1.55, "tarp_blue", 11, 3, 0.12)
    for x in (-0.95, -0.2, 0.55):
        h = 1.5 if x == -0.2 else 1.05
        m.pipe([(x, -1.15, 0.2), (x, -0.72, h), (x, 0.1, h + 0.3), (x, 0.8, h), (x, 1.3, 0.2)], 0.022, "cloth_cream", 4)
    for i, (y, z) in enumerate(((-1.15, 0.3), (-0.9, 0.3), (-1.02, 0.52))):
        m.cyl((0.55, y, z), 0.12, 1.6, ("galv", "rust", "copper")[i], "x", 8)
        m.cyl((-0.26, y, z), 0.085, 0.02, "black", "x", 8)
    for y in (-0.22, 0.22):
        m.cyl((1.0, 0.45 + y, 0.7), 0.52, 0.08, "wood", "y", 12)
    for i in range(3):
        ring(m, (1.0, 0.33 + i * 0.12, 0.7), 0.3, 0.06, "black", "y", 12, 4)
    crate(m, (0.85, -0.45, 0.18), (0.75, 0.65, 0.55), "paint_green", -15, "gunmetal")
    m.rod((-1.25, -0.9, 0.18), (-1.25, -0.9, 1.35), 0.03, "rust")
    m.box((-1.25, -0.93, 1.45), (0.42, 0.04, 0.3), "paint_yellow")
    m.sign("sticker_no", (-1.25, -0.96, 1.45), width=0.24, housing=None, power=0)


def shell(m, skin, doors="+x"):
    """A six metre container: frame, corners, roof."""
    for x in (-2.93, 2.93):
        for y in (-1.15, 1.15):
            m.box((x, y, 1.33), (0.16, 0.16, 2.66), "gunmetal", 0.02)
    for y in (-1.17, 1.17):
        for z in (0.1, 2.56):
            m.box((0, y, z), (5.95, 0.12, 0.16), "gunmetal", 0.02)
    m.box((0, 0, 0.12), (5.8, 2.3, 0.12), "gunmetal", 0)
    m.box((0, 0, 2.56), (5.8, 2.3, 0.08), skin, 0)


def door_end(m, skin, x):
    s = 1 if x > 0 else -1
    for y in (-0.56, 0.56):
        m.box((x, y, 1.33), (0.08, 1.08, 2.34), skin, 0.02)
        for dy in (-0.25, 0.25):
            m.rod((x + s * 0.07, y + dy, 0.25), (x + s * 0.07, y + dy, 2.4), 0.025, "galv", 6)
            m.box((x + s * 0.09, y + dy, 1.1), (0.04, 0.22, 0.05), "galv", 0)


@prop(6, 3)
def container_red(m):
    """Shut, stencilled, with a roof that somebody stores things on."""
    shell(m, "corrugated_rust")
    for y in (-1.13, 1.13):
        m.box((0, y, 1.33), (5.75, 0.08, 2.34), "#7E2F27", 0)
        for i in range(19):
            m.box((-2.7 + i * 0.3, y * 1.045, 1.33), (0.12, 0.05, 2.3), "paint_red", 0.02)
    m.box((-2.9, 0, 1.33), (0.08, 2.2, 2.34), "paint_red", 0)
    door_end(m, "paint_red", 2.9)
    m.sign("way_tower", (-1.2, -1.23, 1.75), width=1.7, housing=None, power=0)
    m.sign("graffiti_2", (1.4, -1.23, 0.85), width=1.5, housing=None, power=0)
    crate(m, (-1.8, 0.2, 2.6), (1.0, 0.9, 0.55), "wood", 10)
    drum(m, (-0.55, 0.45, 2.6), "paint_blue", 0.26, 0.7)
    m.box((1.3, 0.1, 2.72), (1.6, 1.2, 0.22), "tarp_green", 0.09, turn=-7)
    for i in range(3):
        m.rod((0.2, -0.7 + i * 0.16, 2.66), (2.6, -0.55 + i * 0.16, 2.66), 0.05, "galv", 6)
    m.box((2.6, -1.24, 2.1), (0.3, 0.06, 0.2), "black")
    m.box((2.6, -1.28, 2.1), (0.06, 0.02, 0.06), "pulse:red*5", 0)


@prop(6, 3)
def container_teal(m):
    """A working one: a solar lean-to, an AC on the wall, one door swung out."""
    shell(m, "corrugated_blue")
    m.box((0, 1.13, 1.33), (5.75, 0.08, 2.34), "paint_teal", 0)
    m.box((-0.45, -1.11, 1.33), (4.85, 0.08, 2.34), "paint_teal", 0)
    for i in range(16):
        m.box((-2.7 + i * 0.3, -1.17, 1.33), (0.13, 0.06, 2.3), "paint_teal", 0.02)
    m.box((-2.9, 0, 1.33), (0.08, 2.2, 2.34), "paint_teal", 0)
    m.box((2.45, -0.75, 1.33), (0.9, 0.05, 2.34), "black", 0)
    door_end(m, "paint_teal", 2.9)
    m.push((2.45, -1.2, 1.33), -38)
    m.box((0.02, -0.02, 0), (0.95, 0.07, 2.34), "paint_orange", 0.02)
    m.rod((0.2, -0.09, -1.1), (0.2, -0.09, 1.1), 0.025, "galv")
    m.pop()
    m.fan_unit((-1.9, -1.55, 1.85))
    for x in (-1.0, 0.45):
        m.box((x, 0.15, 2.98), (1.35, 1.6, 0.06), "plastic_blue", 0.01, turn=(24, 0, 0))
        for i in range(1, 4):
            m.box((x - 0.675 + i * 0.34, 0.15, 3.015), (0.025, 1.6, 0.01), "galv", 0, turn=(24, 0, 0))
        for dx in (-0.5, 0.5):
            m.rod((x + dx, 0.75, 2.6), (x + dx, 0.75, 3.22), 0.03, "galv", 4)
    m.box((1.8, 0.2, 2.82), (0.7, 0.8, 0.44), "panels", 0.04)
    m.box((1.8, -0.22, 2.88), (0.4, 0.02, 0.07), "pulse:green*4", 0)
    m.cable((1.5, 0.2, 2.9), (-2.0, -1.3, 2.15), 0.25, 0.028, 2)
    m.sign("shop_repair", (0.1, -1.24, 1.95), width=1.9, power=1.3, depth=0.05)
    ladder(m, -2.55, -1.3, 0.0, 2.75)
    m.pool((1.9, -1.7, 0), 1.8, "warm", 0.12)


@prop(6, 3)
def container_open(m):
    """Somebody's home and shop: the front cut out, an awning on props, a bed, a bench and a lamp."""
    m.push((0, 0.3, 0))
    shell(m, "corrugated_ochre")
    m.box((0, 1.13, 1.33), (5.75, 0.08, 2.34), "plaster", 0)
    for x in (-2.9, 2.9):
        m.box((x, 0, 1.33), (0.08, 2.2, 2.34), "corrugated_ochre", 0.01)
    m.box((-2.25, -1.13, 1.33), (1.25, 0.08, 2.34), "corrugated_ochre", 0.01)
    m.window((-2.25, -1.19, 1.5), 0.7, 0.7, cells=(2, 2), lit=1.0)
    m.box((2.55, -1.13, 1.33), (0.65, 0.08, 2.34), "corrugated_ochre", 0.01)
    m.box((0, 0, 0.19), (5.6, 2.2, 0.03), "wood", 0)
    # bed
    m.box((-2.0, 0.55, 0.45), (1.6, 0.85, 0.3), "wood", 0.02)
    m.box((-2.0, 0.55, 0.66), (1.55, 0.8, 0.14), "cloth_cream", 0.05)
    m.box((-1.7, 0.53, 0.75), (1.0, 0.86, 0.08), "cloth_red", 0.03)
    m.box((-2.6, 0.55, 0.8), (0.3, 0.55, 0.14), "paint_white", 0.05)
    # shelves and the back wall
    for z in (1.35, 1.85):
        m.box((0.2, 0.95, z), (1.8, 0.28, 0.05), "wood", 0)
        for i in range(7):
            x = -0.55 + i * 0.25
            m.cyl((x, 0.95, z + 0.14), 0.07 + 0.02 * (i % 2), 0.22, m.rng.choice(["plastic_red", "paint_teal", "brass", "composite"]), sides=8)
    m.sign("poster_tidewell", (-1.6, 1.08, 1.7), width=0.55, housing=None, power=0)
    m.sign("screen_wave", (1.7, 1.03, 1.55), width=0.65, power=1.4, depth=0.05)
    # the counter and a stool
    m.box((1.2, -0.85, 0.68), (1.9, 0.5, 0.95), "corrugated_rust", 0.02)
    m.box((1.2, -0.95, 1.19), (2.05, 0.72, 0.07), "wood", 0.01)
    m.lathe((1.75, -0.9, 1.22), [(0.14, 0), (0.17, 0.2), (0.1, 0.26)], "galv", 10)
    m.box((0.6, -0.95, 1.32), (0.3, 0.25, 0.2), "paint_red", 0.04)
    m.cyl((-0.15, -1.25, 0.55), 0.17, 0.06, "plastic_red", sides=10)
    m.rod((-0.15, -1.25, 0), (-0.15, -1.25, 0.53), 0.03, "steel")
    # light
    m.box((-0.4, -0.2, 2.45), (1.2, 0.12, 0.06), "glow:warm*5", 0)
    m.halo((-0.4, -1.2, 2.2), 1.8, "warm", 0.14)
    m.pool((-0.4, 0, 0.22), 3.2, "warm", 0.4, 2.0)
    m.pool((-0.2, -1.6, 0), 3.0, "warm", 0.2, 2.0)
    # awning
    m.box((0.15, -1.5, 2.55), (4.4, 0.75, 0.05), "tarp_orange", 0, turn=(11, 0, 0))
    for x in (-1.95, 2.25):
        m.rod((x, -1.8, 0), (x, -1.8, 2.47), 0.035, "galv", 6)
    for i in range(10):
        m.cable((-1.95 + i * 0.42, -1.84, 2.45), (-1.53 + i * 0.42, -1.84, 2.45), 0.09, 0.008, 1, "black", 3)
        m.ball((-1.74 + i * 0.42, -1.85, 2.33), 0.04, "glow:amber*5", 6, 4)
    m.cyl((2.2, 0.6, 2.95), 0.11, 0.8, "rust", sides=8)
    smoke(m, (2.2, 0.6, 3.5), 2, 0.4)
    m.box((-1.6, 0.2, 2.72), (0.8, 0.6, 0.26), "paint_grey", 0.05)
    m.rod((-0.9, 0.7, 2.6), (-0.9, 0.7, 3.5), 0.02, "galv", 4)
    m.rod((-1.25, 0.7, 3.3), (-0.55, 0.7, 3.3), 0.015, "galv", 4)
    m.pop()


# =====================================================================================================================
# Industry.
# =====================================================================================================================
def lattice(m, base, top, z0, z1, n, surface, leg=0.07, brace=0.028, c=(0, 0)):
    """A square tapering lattice from half-width `base` to `top`."""
    def corners(t):
        h = base + (top - base) * t
        z = z0 + (z1 - z0) * t
        return [(c[0] + sx * h, c[1] + sy * h, z) for sx, sy in ((-1, -1), (1, -1), (1, 1), (-1, 1))]
    for i in range(n):
        lo, hi = corners(i / n), corners((i + 1) / n)
        for k in range(4):
            j = (k + 1) % 4
            m.rod(lo[k], hi[k], leg, surface, 4, cap=False)
            m.rod(lo[k], hi[j], brace, surface, 4, cap=False)
            m.rod(hi[k], hi[j], brace, surface, 4, cap=False)


def railing(m, c, radius, z, surface="paint_yellow", n=16):
    ring(m, (c[0], c[1], z + 0.9), radius, 0.03, surface, "z", n, 4)
    for k in range(n):
        a = TAU * k / n
        m.rod((c[0] + radius * math.cos(a), c[1] + radius * math.sin(a), z),
              (c[0] + radius * math.cos(a), c[1] + radius * math.sin(a), z + 0.9), 0.025, surface, 4)


def valve(m, p, r=0.18, surface="paint_red", axis="y"):
    ring(m, p, r, 0.028, surface, axis, 10, 4)
    for a in (0, 90):
        size = {"y": (r * 2, 0.025, 0.025), "x": (0.025, r * 2, 0.025)}[axis]
        m.box(p, size, surface, 0, turn=(0, a, 0) if axis == "y" else (a, 0, 0))


@prop(5, 5)
def tank_large(m):
    """Eight metres of stored something: painted band, a caged ladder, pipes, a walkway."""
    m.cyl((0, 0, 0.25), 2.35, 0.5, "concrete", sides=18)
    m.cyl((0, 0, 3.7), 2.1, 6.4, "panels_olive", sides=18)
    for z, s, h in ((0.65, "rust", 0.3), (4.9, "cloth_cream", 0.85), (6.85, "rust", 0.14), (2.6, "rust", 0.08)):
        m.cyl((0, 0, z), 2.125, h, s, sides=18, cap=False)
    m.lathe((0, 0, 6.9), [(2.18, 0), (1.9, 0.35), (1.0, 0.7), (0.3, 0.85), (0.0, 0.88)], "paint_grey", 18)
    railing(m, (0, 0), 2.14, 6.92)
    m.cyl((0, 0, 7.95), 0.24, 0.5, "rust", sides=8)
    m.box((0, 0, 8.25), (0.16, 0.16, 0.14), "pulse:red*5", 0)
    m.halo((0, -0.2, 8.25), 0.9, "red", 0.35)
    ladder(m, -0.55, -2.22, 0.5, 7.8, "paint_yellow", 0.45)
    for z in range(3, 8):
        ring(m, (-0.55, -2.22, z), 0.34, 0.022, "paint_yellow", "z", 12, 4, 0.5)
    m.sign("way_concord", (0.75, -2.15, 4.9), width=1.8, housing=None, power=0, facing=19)
    m.sign("sticker_no", (0.75, -2.15, 3.8), width=0.8, housing=None, power=0, facing=19)
    m.pipe([(1.5, -1.5, 5.6), (1.8, -1.8, 5.6), (1.8, -1.8, 0.9), (2.3, -1.8, 0.9), (2.3, -2.3, 0.9), (2.3, -2.3, 0)],
           0.14, "paint_orange")
    valve(m, (1.8, -2.02, 1.7), 0.28)
    m.pipe([(-1.9, -1.0, 1.1), (-2.35, -1.3, 1.1), (-2.35, 1.5, 1.1), (-1.8, 1.4, 1.1)], 0.11, "galv")
    m.box((0.9, -2.18, 1.5), (0.5, 0.2, 0.7), "paint_grey", 0.03, turn=22)
    m.box((0.9, -2.3, 1.65), (0.08, 0.03, 0.08), "pulse:amber*4", 0, turn=22)
    for x, y in ((0.2, -2.18), (-1.55, -1.5)):
        m.box((x, y, 6.2), (0.3, 0.03, 1.3), "rust", 0, turn=math.degrees(math.atan2(x, -y)))
    m.pool((0.9, -2.9, 0), 2.4, "amber", 0.1)


@prop(3, 3)
def chimney_stack(m):
    """Twenty-two metres of brick with warning bands, still breathing."""
    m.box((0, 0, 0.6), (2.6, 2.6, 1.2), "concrete", 0.12)
    m.box((0, -1.32, 0.55), (0.85, 0.06, 0.9), "rust", 0.02)
    m.box((0, -1.36, 0.6), (0.4, 0.02, 0.08), "flicker:sodium*4", 0)
    radius = lambda z: 1.1 - (z - 1.2) / 20.6 * 0.45
    marks = [1.2, 8.0, 14.0, 16.0, 17.6, 19.2, 20.8, 21.8]
    for i, (z0, z1) in enumerate(zip(marks, marks[1:])):
        surface = "brick" if i < 2 else ("paint_white" if i % 2 else "paint_red")
        m.lathe((0, 0, z0), [(radius(z0), 0), (radius(z1), z1 - z0)], surface, 14)
    for z in (4.6, 8.0, 11.0, 14.0):
        ring(m, (0, 0, z), radius(z) + 0.02, 0.06, "rust", "z", 14, 4)
    m.lathe((0, 0, 21.8), [(0.67, 0), (0.78, 0.1), (0.78, 0.3), (0.55, 0.32)], "gunmetal", 14)
    m.cyl((0, 0, 22.13), 0.52, 0.02, "black", sides=14)
    for z in (10.0, 19.0):
        m.cyl((0, 0, z), radius(z) + 0.45, 0.1, "gunmetal", sides=14)
        railing(m, (0, 0), radius(z) + 0.42, z + 0.05, "galv", 12)
        for k in range(4):
            a = TAU * k / 4 + 0.4
            x, y = (radius(z) + 0.35) * math.cos(a), (radius(z) + 0.35) * math.sin(a)
            m.box((x, y, z + 1.05), (0.18, 0.18, 0.18), "pulse:red*6", 0)
            m.halo((x, y - 0.2, z + 1.05), 1.3, "red", 0.4)
    ladder(m, 0.0, -1.0, 1.2, 10.0, "galv", 0.4)
    ladder(m, 0.0, -0.84, 10.0, 19.0, "galv", 0.4)
    m.cable((0, -1.3, 10.0), (1.3, -1.3, 0.6), -0.1, 0.03, 2)
    m.sign("graffiti_2", (-0.6, -1.33, 0.75), width=0.9, housing=None, power=0)
    smoke(m, (0.1, 0, 22.8), 4, 1.3)


@prop(3, 3)
def silo(m):
    """A corrugated drum on four legs, hopper underneath, a chute to fill sacks."""
    for x in (-1.0, 1.0):
        for y in (-1.0, 1.0):
            m.box((x, y, 0.1), (0.4, 0.4, 0.2), "concrete")
            m.rod((x, y, 0.1), (x, y, 3.0), 0.1, "gunmetal")
    for x0, y0, x1, y1 in ((-1, -1, 1, -1), (1, -1, 1, 1), (1, 1, -1, 1), (-1, 1, -1, -1)):
        m.rod((x0, y0, 0.4), (x1, y1, 2.6), 0.035, "rust", 4)
        m.rod((x0, y0, 2.6), (x1, y1, 2.6), 0.05, "gunmetal", 4)
    m.lathe((0, 0, 1.5), [(0.22, 0), (0.3, 0.15), (1.36, 1.35), (1.36, 1.5)], "galv", 14)
    m.cyl((0, 0, 4.9), 1.36, 3.8, "corrugated", sides=16)
    for z in (3.1, 4.4, 5.6, 6.78):
        ring(m, (0, 0, z), 1.38, 0.05, "rust", "z", 16, 4)
    m.lathe((0, 0, 6.8), [(1.45, 0), (0.25, 0.75), (0.25, 0.95), (0.0, 1.0)], "corrugated_rust", 16)
    m.box((0.3, -1.34, 4.6), (0.9, 0.12, 1.4), "corrugated_ochre", 0.02, turn=13)
    m.sign("graffiti_3", (-0.15, -1.42, 5.95), width=1.6, housing=None, power=0)
    ladder(m, -0.75, -1.22, 1.7, 7.3, "paint_yellow", 0.36)
    m.pipe([(0, -0.1, 1.55), (0, -0.4, 1.25), (0, -1.2, 0.85)], 0.14, "rust")
    m.box((0, -0.28, 1.45), (0.55, 0.14, 0.18), "paint_red")
    for x, y in ((0.0, -1.22), (0.45, -1.1), (0.2, -1.18)):
        m.box((x, y, 0.13 if x != 0.2 else 0.36), (0.42, 0.34, 0.26), "cloth_cream", 0.09, turn=m.rng.uniform(-30, 30))
    mound(m, (-0.55, -1.15, 0), 0.4, 0.3, 0.3, "soil", 8, 2)
    m.box((0.95, -1.05, 1.5), (0.2, 0.14, 0.3), "paint_grey")
    m.box((0.95, -1.13, 1.56), (0.05, 0.02, 0.05), "pulse:green*4", 0)


@prop(8, 2)
def pipes_rack(m):
    """A run of lagged and painted pipes on frames, one leaking steam."""
    for x in (-3.4, 0.0, 3.4):
        for y in (-0.7, 0.7):
            m.box((x, y, 0.08), (0.34, 0.34, 0.16), "concrete")
            m.rod((x, y, 0.1), (x, y, 2.75), 0.07, "gunmetal", 4)
        for z in (1.35, 2.3):
            m.box((x, 0, z), (0.16, 1.65, 0.12), "gunmetal", 0.015)
        m.rod((x, -0.7, 0.2), (x, 0.7, 1.3), 0.03, "rust", 4)
    for y, z, r, s in ((-0.45, 1.6, 0.19, "paint_orange"), (0.05, 1.55, 0.14, "galv"), (0.5, 1.62, 0.21, "paint_green"),
                       (-0.3, 2.52, 0.14, "paint_blue"), (0.3, 2.62, 0.24, "cloth_cream")):
        m.cyl((0, y, z), r, 8.0, s, "x", 10)
        for x in (-2.6, -0.8, 1.6, 3.0):
            m.cyl((x + y * 0.3, y, z), r * 1.22, 0.09, "rust", "x", 10)
    m.pipe([(1.0, -0.45, 1.6), (1.0, -0.85, 1.6), (1.0, -0.85, 0)], 0.12, "paint_orange")
    valve(m, (1.0, -1.02, 1.1), 0.24, "paint_yellow")
    m.pipe([(-1.9, 0.3, 2.62), (-1.9, -0.75, 2.62), (-1.9, -0.75, 0.3), (-2.6, -0.75, 0.3)], 0.1, "cloth_cream")
    stripes(m, (2.3, -0.66, 1.6), 0.9)
    m.sign("sticker_volt", (0.0, -0.8, 1.95), width=0.34, power=0.6, depth=0.04)
    for i, (dx, dz, s) in enumerate(((0.0, 0.1, 0.45), (0.15, 0.45, 0.75), (0.35, 0.95, 1.1))):
        m.halo((-0.8 + dx, -0.6, 1.7 + dz), s, "white", 0.09 - i * 0.02)
    m.cable((-3.4, -0.75, 2.35), (3.4, -0.75, 2.35), 0.35, 0.025, 2)


@prop(3, 2)
def pump_unit(m):
    """A motor, a snail-shell pump and its gauges on a skid."""
    m.box((0, 0, 0.12), (2.85, 1.6, 0.24), "gunmetal", 0.04)
    stripes(m, (0, -0.81, 0.12), 2.4)
    m.cyl((-0.65, 0, 0.75), 0.44, 1.15, "paint_blue", "x", 14)
    for x in (-1.05, -0.9, -0.75, -0.6, -0.45):
        m.cyl((x, 0, 0.75), 0.49, 0.05, "paint_blue", "x", 14)
    m.cyl((-1.27, 0, 0.75), 0.36, 0.1, "black", "x", 12)
    m.box((-0.65, 0, 1.25), (0.4, 0.34, 0.2), "paint_grey", 0.03)
    m.cyl((0.12, 0, 0.75), 0.13, 0.45, "galv", "x", 8)
    m.cyl((0.65, 0, 0.82), 0.6, 0.4, "paint_red", "x", 16)
    ring(m, (0.44, 0, 0.82), 0.5, 0.04, "rust", "x", 16, 4)
    m.cyl((0.9, 0, 0.82), 0.22, 0.2, "galv", "x", 10)
    m.pipe([(1.0, 0, 0.82), (1.3, 0, 0.82), (1.3, 0, 0.2)], 0.18, "galv")
    m.pipe([(0.65, 0, 1.3), (0.65, 0, 2.0), (0.65, 0.65, 2.0), (0.65, 0.65, 0.2)], 0.16, "paint_red")
    for z in (1.45, 1.9):
        m.cyl((0.65, 0, z), 0.22, 0.07, "rust", sides=10)
    valve(m, (0.65, -0.28, 1.72), 0.27, "paint_yellow")
    m.rod((0.65, -0.28, 1.72), (0.65, 0, 1.72), 0.03, "galv")
    m.rod((0.05, -0.35, 0.2), (0.05, -0.35, 1.35), 0.04, "gunmetal")
    m.box((0.05, -0.4, 1.45), (0.55, 0.12, 0.36), "paint_grey", 0.03)
    for x in (-0.07, 0.17):
        m.cyl((x, -0.47, 1.49), 0.1, 0.03, "glow:warm*2", "y", 10)
        m.box((x, -0.49, 1.52), (0.015, 0.008, 0.09), "black", 0, turn=(0, 30, 0))
    m.box((0.05, -0.47, 1.34), (0.05, 0.02, 0.04), "pulse:green*5", 0)
    m.halo((0.05, -0.6, 1.45), 0.8, "warm", 0.18)
    m.cable((-0.65, 0.2, 1.3), (-1.3, 0.7, 0.2), 0.02, 0.04, 2)


@prop(4, 3)
def coke_oven(m):
    """Three doors in a brick battery. Two glow; one is only warm."""
    m.box((0, 0.3, 1.35), (3.9, 2.1, 2.7), "brick", 0.08)
    m.box((0, 0.3, 2.82), (4.0, 2.3, 0.26), "concrete_dark", 0.05)
    for x in (-1.93, -0.65, 0.65, 1.93):
        m.box((x, -0.82, 1.3), (0.22, 0.28, 2.6), "rust", 0.03)
    m.box((0, -0.84, 2.38), (4.0, 0.14, 0.18), "gunmetal", 0.02)
    for i, x in enumerate((-1.29, 0.0, 1.29)):
        arch = [(-0.45, 0.25), (0.45, 0.25), (0.45, 1.7), (0.28, 1.98), (-0.28, 1.98), (-0.45, 1.7)]
        m.prism(arch, 0.14, "gunmetal", (x, -0.88, 0), axis="y")
        lit = "flicker:sodium*4" if i < 2 else "glow:red*1.5"
        for s in (-1, 1):
            m.box((x + s * 0.47, -0.82, 0.98), (0.05, 0.06, 1.45), lit, 0)
        m.box((x, -0.82, 1.99), (0.56, 0.06, 0.05), lit, 0)
        m.box((x, -0.895, 1.25), (0.34, 0.02, 0.2), lit, 0)
        for z in (0.55, 0.9, 1.6):
            m.box((x, -0.92, z), (0.86, 0.04, 0.09), "rust", 0)
        ring(m, (x + 0.22, -0.95, 1.25), 0.11, 0.022, "galv", "y", 8, 4)
        if i < 2:
            m.halo((x, -1.2, 1.2), 1.4, "sodium", 0.2)
            m.pool((x, -1.6, 0), 2.0, "sodium", 0.22)
    m.box((0, -1.2, 0.06), (3.9, 0.5, 0.12), "gunmetal", 0.02)
    for y in (-1.38, -1.02):
        m.box((0, y, 0.15), (3.95, 0.07, 0.06), "galv", 0)
    for x in (-1.29, 0.0, 1.29):
        m.cyl((x, 0.2, 3.1), 0.22, 0.34, "rust", sides=10)
    m.pipe([(-1.29, 0.2, 3.25), (-1.29, 0.2, 3.55), (1.9, 0.2, 3.55)], 0.17, "galv")
    for x in (0.0, 1.29):
        m.rod((x, 0.2, 3.25), (x, 0.2, 3.55), 0.11, "galv")
    m.lathe((1.6, 1.0, 2.9), [(0.3, 0), (0.24, 2.2), (0.32, 2.25), (0.32, 2.45)], "brick_dark", 10)
    smoke(m, (1.6, 1.0, 5.6), 3, 0.7)
    for i in range(5):
        m.box((-1.75 + i * 0.1, -0.95 + (i % 2) * 0.08, 0.2 + i * 0.03), (0.2, 0.16, 0.14), "black", 0.02,
              turn=i * 37)
    m.light((0, -1.5, 1.4), "sodium", 2.2, 6.5, True)


@prop(6, 5)
def smelter(m):
    """The works' heart: a great vessel in a gantry pouring into moulds, fed by a belt, two stacks behind."""
    m.box((0, 0.1, 0.12), (5.9, 4.8, 0.24), "concrete_dark", 0.06)
    # the back hall
    m.box((-1.2, 1.7, 1.6), (3.3, 1.4, 2.9), "brick_dark", 0.08)
    for i in range(3):
        m.window((-2.3 + i * 1.1, 0.99, 2.3), 0.75, 0.75, cells=(2, 2), light="amber", lit=0.8)
    m.box((-1.2, 1.7, 3.2), (3.5, 1.7, 0.14), "corrugated_rust", 0.02, turn=(-10, 0, 0))
    m.fan_unit((-2.3, 0.97, 1.2), 0.85)
    for x, h in ((-2.4, 8.2), (-1.25, 6.6)):
        m.lathe((x, 1.9, 3.0), [(0.45, 0), (0.34, h - 3.0), (0.44, h - 2.9), (0.44, h - 2.6)], "gunmetal", 12)
        ring(m, (x, 1.9, h - 1.2), 0.39, 0.06, "rust", "z", 12, 4)
        m.cyl((x, 1.9, h + 0.41), 0.3, 0.02, "flicker:sodium*2", sides=12)
        smoke(m, (x, 1.9, h + 0.9), 3, 0.9)
    m.box((-1.25, 1.55, 6.4), (0.16, 0.16, 0.14), "pulse:red*5", 0)
    # the gantry
    for x in (-0.55, 2.55):
        for y in (-0.6, 1.1):
            m.rod((x, y, 0.2), (x, y, 4.4), 0.13, "paint_orange", 6)
        m.box((x, 0.25, 4.45), (0.28, 2.0, 0.22), "paint_orange", 0.03)
        m.rod((x, -0.6, 0.4), (x, 1.1, 2.2), 0.05, "rust", 4)
    for y in (-0.6, 1.1):
        m.box((1.0, y, 4.45), (3.4, 0.22, 0.22), "paint_orange", 0.03)
    stripes(m, (1.0, -0.73, 4.45), 2.4)
    for x in (-0.55, 0.45, 1.45, 2.55):
        m.rod((x, -0.65, 4.55), (x, -0.65, 5.3), 0.03, "paint_yellow", 4)
    m.rod((-0.55, -0.65, 5.3), (2.55, -0.65, 5.3), 0.035, "paint_yellow", 4)
    # the vessel, tipped to the front
    m.cyl((1.0, 0.3, 2.55), 0.14, 3.1, "galv", "x", 8)
    m.push((1.0, 0.3, 2.55), (24, 0, 0))
    m.lathe((0, 0, -1.25), [(0.7, 0), (1.05, 0.4), (1.15, 1.3), (1.05, 2.0), (0.82, 2.35), (0.66, 2.35)], "rust", 16)
    for z, r in ((-0.6, 1.14), (0.35, 1.18)):
        ring(m, (0, 0, z), r, 0.09, "gunmetal", "z", 18, 5)
    m.cyl((0, 0, 1.06), 0.72, 0.02, "flicker:sodium*1.8", sides=16)
    ring(m, (0, 0, 1.12), 0.74, 0.07, "glow:sodium*2.5", "z", 18, 5)
    m.box((0, -0.82, 1.08), (0.3, 0.4, 0.1), "gunmetal", 0.02)
    for x, z in ((-0.55, -0.15), (0.3, 0.05), (0.6, -0.5)):
        y = -math.sqrt(max(1.15 ** 2 - x * x, 0)) - 0.01
        m.box((x, y, z), (0.07, 0.04, 0.55), "flicker:sodium*4", 0, turn=(0, m.rng.uniform(-30, 30), 0))
    m.pop()
    # the pour and the ladle
    m.rod((1.0, -0.95, 3.2), (1.0, -1.35, 0.95), 0.06, "glow:amber*4", 8, top=0.09)
    m.halo((1.0, -1.35, 2.0), 1.4, "sodium", 0.14)
    m.lathe((1.0, -1.4, 0.24), [(0.4, 0), (0.56, 0.72), (0.6, 0.76), (0.48, 0.76)], "gunmetal", 14)
    m.cyl((1.0, -1.4, 0.93), 0.47, 0.02, "glow:amber*3", sides=14)
    m.halo((1.0, -1.7, 1.1), 1.7, "sodium", 0.2)
    m.pool((1.0, -2.1, 0.22), 4.5, "sodium", 0.35)
    # the mould line
    for i in range(5):
        x = -2.4 + i * 0.45
        m.box((x, -1.75, 0.38), (0.36, 0.9, 0.28), "gunmetal", 0.04)
        m.box((x, -1.75, 0.53), (0.2, 0.68, 0.02), ("glow:sodium*3", "glow:sodium*2", "glow:red*1.5", "steel", "steel")[4 - i], 0)
    m.pipe([(1.0, -1.4, 0.3), (0.2, -1.95, 0.6), (-0.3, -1.75, 0.55)], 0.07, "rust")
    # charging belt from the right
    m.box((2.45, 0.6, 2.2), (0.55, 3.0, 0.1), "rubber", 0, turn=(-42, 0, 14))
    for s in (-0.3, 0.3):
        m.rod((2.79 + s, -0.75, 1.15), (2.12 + s, 1.95, 3.3), 0.06, "paint_yellow", 4)
    for y, z in ((-0.2, 1.3), (1.1, 2.4)):
        m.rod((2.65, y, 0.2), (2.65, y, z), 0.07, "gunmetal", 4)
    scatter(m, (2.6, -0.2, 1.7), 0.15, 0.4, 5, ["rust", "black"], (0.15, 0.3), (0.1, 0.2), 30)
    mound(m, (2.4, -1.6, 0.22), 0.55, 0.65, 0.7, "rust", 9, 3, 0.3)
    scatter(m, (2.3, -1.6, 0.5), 0.4, 0.45, 8, ["rust", "steel", "galv"], (0.15, 0.4), (0.05, 0.15), 40, 0.2)
    m.pipe([(-2.7, 0.9, 0.3), (-2.7, -0.4, 0.3), (-2.7, -0.4, 1.5), (-2.7, 0.95, 1.5)], 0.14, "galv")
    m.box((-2.55, -1.0, 0.85), (0.55, 0.4, 1.2), "paint_grey", 0.04)
    m.sign("screen_bars", (-2.55, -1.21, 1.15), width=0.4, housing=None, power=1.3)
    m.box((-2.55, -1.22, 0.72), (0.08, 0.02, 0.06), "pulse:green*5", 0)
    m.light((1.0, -1.6, 2.0), "sodium", 2.8, 9.0, True)


@prop(6, 1)
def conveyor(m):
    """A sorting belt climbing on trestles, lumps riding it."""
    lift = lambda x: 0.55 + (x + 2.8) * 0.2
    slope = math.degrees(math.atan(0.2))
    m.box((0, 0, lift(0)), (5.7, 0.62, 0.07), "rubber", 0, turn=(0, -slope, 0))
    for y in (-0.37, 0.37):
        m.box((0, y, lift(0)), (5.75, 0.08, 0.22), "paint_yellow", 0.02, turn=(0, -slope, 0))
    for x in (-2.8, 2.8):
        m.cyl((x, 0, lift(x)), 0.19, 0.74, "galv", "y", 12)
    for x in (-2.3, -0.6, 1.1, 2.6):
        for y in (-0.34, 0.34):
            m.rod((x, y * 1.15, 0), (x, y, lift(x)), 0.045, "gunmetal", 4)
        m.rod((x, -0.38, 0.1), (x, 0.38, lift(x) - 0.1), 0.02, "rust", 4)
    for i in range(14):
        x = -2.6 + i * 0.39 + m.rng.uniform(-0.1, 0.1)
        s = m.rng.uniform(0.13, 0.27)
        m.box((x, m.rng.uniform(-0.15, 0.15), lift(x) + s * 0.4), (s, s * 0.9, s * 0.7),
              m.rng.choice(["rust", "steel", "copper", "plastic_blue", "black"]), 0.03,
              turn=(m.rng.uniform(-30, 30), m.rng.uniform(-30, 30), i * 57))
    m.box((-2.8, -0.42, 0.45), (0.5, 0.14, 0.42), "paint_green", 0.05)
    m.cyl((-2.8, -0.51, lift(-2.8) - 0.1), 0.09, 0.03, "pulse:green*5", "y", 8)
    m.halo((-2.8, -0.6, 0.45), 0.5, "green", 0.3)
    mound(m, (2.65, 0, 0), 0.34, 0.42, 0.45, "rust", 9, 2, 0.3)


@prop(3, 3)
def cooling_fan(m):
    """One huge fan in a square frame, turning over something that is still hot."""
    m.box((0, 0.1, 0.2), (2.9, 1.5, 0.4), "concrete", 0.06)
    z = 1.9
    for x in (-1.36, 1.36):
        m.box((x, 0.1, z), (0.24, 0.85, 3.0), "paint_grey", 0.05)
    for dz in (-1.38, 1.38):
        m.box((0, 0.1, z + dz), (2.96, 0.85, 0.24), "paint_grey", 0.05)
    m.box((0, 0.48, z), (2.5, 0.06, 2.55), "black", 0)
    for i in range(7):
        m.box((0, 0.42, z - 1.05 + i * 0.35), (2.5, 0.02, 0.05), "glow:sodium*1.2", 0)
    ring(m, (0, -0.2, z), 1.22, 0.09, "gunmetal", "y", 24, 6)
    for k in range(7):
        a = TAU * k / 7
        d, n = (math.cos(a), math.sin(a)), (-math.sin(a), math.cos(a))
        pts = [(d[0] * r + n[0] * w, y, z + d[1] * r + n[1] * w)
               for r, w, y in ((0.2, -0.1, -0.02), (1.14, -0.18, -0.18), (1.04, 0.42, 0.1), (0.2, 0.14, 0.08))]
        m.quad(*pts, "galv", True)
    m.cyl((0, -0.16, z), 0.3, 0.34, "paint_yellow", "y", 14)
    m.cyl((0, -0.36, z), 0.12, 0.08, "black", "y", 8)
    for r in (0.6, 0.95):
        ring(m, (0, -0.34, z), r, 0.016, "black", "y", 20, 4)
    for a in (0, 60, 120):
        m.box((0, -0.36, z), (2.5, 0.025, 0.03), "black", 0, turn=(0, a, 0))
    stripes(m, (0, -0.34, 0.56), 1.6)
    m.pipe([(1.36, 0.1, 3.3), (1.36, 0.1, 3.8), (0.4, 0.6, 3.8), (0.4, 0.6, 3.25)], 0.16, "galv")
    ladder(m, -1.36, -0.4, 0.4, 3.3, "paint_yellow", 0.3)
    m.box((1.15, -0.4, 0.9), (0.4, 0.16, 0.55), "paint_green", 0.04)
    m.box((1.15, -0.49, 1.02), (0.08, 0.02, 0.06), "pulse:amber*5", 0)
    m.halo((0, 0.2, z), 2.8, "sodium", 0.08)
    m.pool((0, -1.0, 0), 2.6, "sodium", 0.1)


def pv(m, c, turn, w=0.9, h=1.45, cells="#24466E"):
    m.push(c, turn)
    m.box((0, 0, 0), (w, h, 0.05), "galv", 0.008)
    m.box((0, 0, 0.03), (w - 0.07, h - 0.07, 0.012), cells, 0)
    for i in range(1, 3):
        m.box((-w / 2 + w * i / 3, 0, 0.039), (0.012, h - 0.07, 0.004), "galv", 0)
    for i in range(1, 5):
        m.box((0, -h / 2 + h * i / 5, 0.039), (w - 0.07, 0.012, 0.004), "galv", 0)
    m.pop()


@prop(3, 2)
def solar_table(m):
    """Three good panels on a welded frame, an inverter ticking underneath."""
    for x in (-1.3, 0.0, 1.3):
        m.box((x, -0.55, 0.06), (0.26, 0.26, 0.12), "concrete")
        m.box((x, 0.55, 0.06), (0.26, 0.26, 0.12), "concrete")
        m.rod((x, -0.55, 0.1), (x, -0.55, 0.65), 0.035, "galv")
        m.rod((x, 0.55, 0.1), (x, 0.55, 1.42), 0.035, "galv")
        m.rod((x, -0.55, 0.62), (x, 0.55, 1.4), 0.03, "rust", 4)
    for i, x in enumerate((-0.95, 0.0, 0.95)):
        pv(m, (x, -0.02, 1.08), (35.5, 0, (0, 0, 3)[i]))
    m.box((0.65, 0.3, 0.55), (0.6, 0.3, 0.45), "paint_white", 0.05)
    m.sign("screen_wave", (0.55, 0.14, 0.6), width=0.24, housing=None, power=1.4)
    m.box((0.83, 0.14, 0.6), (0.06, 0.02, 0.05), "pulse:green*5", 0)
    for x in (-0.65, -0.3):
        m.box((x, 0.25, 0.22), (0.3, 0.4, 0.34), "plastic_black", 0.04)
        m.box((x, 0.04, 0.34), (0.05, 0.02, 0.04), "glow:amber*4", 0)
    m.cable((-0.5, 0.2, 0.4), (0.4, 0.25, 0.55), 0.18, 0.025, 2, "plastic_red")
    m.cable((0.95, 0.3, 0.6), (1.4, 0.7, 0.03), 0.0, 0.025, 2)
    m.halo((0.65, 0.0, 0.6), 0.7, "green", 0.2)


@prop(3, 2)
def solar_broken(m):
    """A collapsed array: cracked glass, one panel on the ground, somebody's washing on the frame."""
    for x, h in ((-1.3, 1.3), (0.0, 0.8), (1.3, 0.35)):
        m.box((x, 0.55, 0.06), (0.26, 0.26, 0.12), "concrete_dark", turn=x * 14)
        m.rod((x, 0.55, 0.1), (x + 0.1, 0.55, h), 0.035, "rust")
    pv(m, (-0.85, 0.0, 0.85), (38, -12, 6), cells="#1A2633")
    pv(m, (0.25, 0.05, 0.45), (20, 24, -14), cells="#1A2633")
    pv(m, (1.0, -0.34, 0.07), (0, 4, 62), 0.85, 1.2, cells="#151D26")
    for a, b in (((-1.15, -0.4, 0.65), (-0.6, 0.2, 1.1)), ((-0.95, 0.15, 1.02), (-0.55, -0.3, 0.68))):
        m.rod(a, b, 0.008, "paint_white", 4)
    scatter(m, (0.2, -0.55, 0.0), 1.2, 0.35, 14, ["#2B4A6A", "galv", "black"], (0.07, 0.25), (0.008, 0.02), 6)
    m.quad((-1.4, 0.5, 1.28), (-0.55, 0.52, 1.05), (-0.62, 0.45, 0.45), (-1.38, 0.42, 0.6), "cloth_red", True)
    m.cable((0.6, 0.3, 0.6), (1.3, -0.1, 0.03), 0.02, 0.02, 3)
    for x, y in ((-1.2, -0.6), (1.35, 0.4)):
        for k in range(6):
            m.box((x + m.rng.uniform(-0.15, 0.15), y + m.rng.uniform(-0.15, 0.15), 0.12), (0.03, 0.12, 0.24),
                  "leaf_dry", 0, turn=(m.rng.uniform(-25, 25), m.rng.uniform(-25, 25), k * 60))


def dish(m, c, r, turn, surface="paint_white"):
    m.push(c, turn)
    m.cyl((0, 0, 0), r, r * 0.35, surface, "y", 14, r * 0.45)
    m.cyl((0, -r * 0.19, 0), r * 0.86, 0.02, "paint_grey", "y", 14)
    m.rod((0, -r * 0.18, 0), (0, -r * 0.65, 0), 0.025, "gunmetal", 4)
    m.ball((0, -r * 0.68, 0), 0.07, "black", 6, 4)
    m.pop()


@prop(3, 3)
def relay_mast(m):
    """Twenty metres of lattice carrying the district's calls, and copies of them."""
    m.box((0, 0, 0.12), (2.8, 2.8, 0.24), "concrete", 0.05)
    lattice(m, 0.95, 0.22, 0.2, 18.4, 13, "paint_grey", 0.06, 0.025)
    m.rod((0, 0, 18.4), (0, 0, 20.4), 0.05, "galv")
    for z, r in ((13.5, 0.55), (17.6, 0.4)):
        m.box((0, 0, z), (r * 2.6, r * 2.6, 0.08), "gunmetal", 0.01)
        railing(m, (0, 0), r * 1.3, z, "galv", 10)
    dish(m, (-0.55, -0.75, 11.6), 0.75, -22)
    dish(m, (0.7, -0.35, 14.6), 0.55, 40)
    dish(m, (-0.4, -0.55, 8.4), 0.4, -5, "rust")
    for a in (0, 120, 240):
        t = math.radians(a - 90)
        x, y = 0.52 * math.cos(t), 0.52 * math.sin(t)
        m.box((x, y, 17.6), (0.3, 0.14, 1.5), "composite", 0.05, turn=a)
        m.rod((0, 0, 17.6), (x, y, 17.6), 0.035, "galv", 4)
    for z, rr in ((20.45, 0.0), (13.6, 0.75), (6.8, 0.0)):
        x = rr
        m.box((x, -0.0 if z > 14 else -0.72 if z < 7 else -0.3, z), (0.2, 0.2, 0.2), "pulse:red*6", 0)
        m.halo((x, -0.3 if z > 14 else -0.95 if z < 7 else -0.55, z), 1.6, "red", 0.4)
    m.box((0.55, -1.0, 0.95), (1.0, 0.65, 1.42), "paint_white", 0.06)
    m.vent((0.35, -1.34, 0.9), (0.4, 0.7))
    m.box((0.8, -1.335, 1.35), (0.28, 0.02, 0.14), "screen:cyan*3", 0)
    m.box((0.8, -1.335, 1.12), (0.05, 0.02, 0.04), "pulse:cyan*5", 0)
    m.halo((0.8, -1.45, 1.3), 0.7, "cyan", 0.3)
    m.box((-0.75, -0.9, 0.6), (0.6, 0.5, 0.75), "panels_olive", 0.05, turn=12)
    ladder(m, 0, -0.82, 0.3, 9.0, "galv", 0.34)
    m.cable((0.1, -0.2, 17.5), (0.55, -0.8, 1.7), -0.15, 0.035, 2, "rubber", 14)
    for x, y in ((1.35, 1.35), (-1.35, 1.35), (1.35, -1.35), (-1.35, -1.35)):
        m.rod((x, y, 0.24), (x * 0.14, y * 0.14, 12.5), 0.012, "black", 4)


@prop(3, 3)
def pylon(m):
    """An eighteen metre transmission tower, three arms, its lines mostly cut."""
    for x in (-1.15, 1.15):
        for y in (-1.15, 1.15):
            m.box((x, y, 0.2), (0.5, 0.5, 0.4), "concrete", 0.08)
    lattice(m, 1.15, 0.42, 0.3, 11.0, 6, "galv", 0.08, 0.035)
    lattice(m, 0.42, 0.34, 11.0, 17.0, 6, "galv", 0.06, 0.028)
    for k, (sx, sy) in enumerate(((-1, -1), (1, -1), (1, 1), (-1, 1))):
        m.rod((sx * 0.34, sy * 0.34, 17.0), (0, 0, 18.0), 0.05, "galv", 4)
    for z, w in ((12.2, 2.4), (14.4, 1.95), (16.6, 1.55)):
        for s in (-1, 1):
            for y in (-0.3, 0.3):
                m.rod((s * 0.36, y, z), (s * w, 0, z), 0.045, "galv", 4)
            m.rod((s * 0.36, 0, z + 0.85), (s * w, 0, z), 0.035, "rust", 4)
            m.lathe((s * w, 0, z - 0.75), [(0.04, 0), (0.15, 0.1), (0.05, 0.2), (0.15, 0.32), (0.05, 0.42), (0.13, 0.52),
                                           (0.03, 0.72)], "tiles_teal", 8)
    m.cable((-2.4, 0, 11.45), (-2.6, -0.8, 3.0), -0.3, 0.035, 1, "black", 12)
    m.cable((1.95, 0, 13.65), (0.45, -0.5, 9.5), 0.6, 0.035, 2)
    m.cable((-1.55, 0, 15.85), (1.55, 0, 15.85), 1.1, 0.03, 1, "black", 10)
    m.box((0, -0.95, 3.0), (0.7, 0.05, 0.55), "paint_yellow", turn=(-4, 0, 0))
    m.sign("sticker_volt", (0, -0.99, 3.0), width=0.45, housing=None, power=0)
    m.box((0, 0, 18.1), (0.2, 0.2, 0.18), "pulse:red*6", 0)
    m.halo((0, -0.3, 18.1), 1.4, "red", 0.35)
    mound(m, (0.5, 0.4, 0), 0.5, 0.45, 0.45, "soil", 8, 2)


@prop(2, 2)
def server_chunk(m):
    """A torn-out corner of a data centre: raised floor, leaning racks, guts, one unit that still answers."""
    m.box((0.05, 0.1, 0.18), (1.85, 1.6, 0.16), "panels_dark", 0.02, turn=(3, -4, 5))
    for x, y in ((-0.7, -0.45), (0.7, -0.5), (-0.65, 0.65), (0.7, 0.6)):
        m.rod((x, y, 0), (x, y, 0.2), 0.05, "rust")
    def rack(at, turn, h, live=False):
        m.push(at, turn)
        m.box((0, 0, h / 2), (0.62, 0.66, h), "gunmetal", 0.04)
        m.box((0, -0.335, h / 2), (0.52, 0.02, h - 0.14), "black", 0)
        k = 0.18
        i = 0
        while k < h - 0.12:
            if live and i == 4:
                m.box((0, -0.39, k), (0.56, 0.14, 0.17), "composite", 0.02)
                m.box((-0.09, -0.47, k), (0.26, 0.01, 0.07), "screen:cyan*4", 0)
                m.box((0.19, -0.47, k), (0.05, 0.01, 0.05), "pulse:cyan*6", 0)
            elif i % 4 != 2:
                m.box((0, -0.355, k), (0.46, 0.035, 0.11), "panels", 0)
            k += 0.2
            i += 1
        for s in (-0.29, 0.29):
            m.box((s, -0.36, h / 2), (0.04, 0.04, h), "galv", 0)
        m.pop()
    rack((-0.3, 0.3, 0.22), (0, -5, 0), 1.75, True)
    rack((0.4, 0.42, 0.2), (0, 13, -8), 1.45)
    m.push((0.3, -0.5, 0.55), (0, 90, 18))
    m.box((0, 0, 0), (0.5, 0.55, 0.95), "rust", 0.04)
    m.pop()
    for i in range(7):
        m.cable((-0.4 + i * 0.16, 0.3, 1.9 - 0.12 * (i % 3)), (-0.75 + i * 0.27, -0.75, 0.04), 0.2 + 0.05 * i, 0.018, 1,
                ("plastic_blue", "black", "plastic_red", "black")[i % 4])
    m.box((-0.3, 0.3, 2.1), (0.8, 0.3, 0.08), "galv", 0, turn=(0, -5, 14))
    scatter(m, (0, -0.3, 0.3), 0.75, 0.45, 9, ["panels_dark", "panels", "composite"], (0.1, 0.3), (0.02, 0.05), 25)
    m.halo((-0.35, -0.3, 1.05), 1.2, "cyan", 0.22)
    m.pool((-0.3, -0.8, 0), 2.0, "cyan", 0.15)


# -- the Cokeworks: the work itself, where an arrival can see it (docs/world/cokeworks.md) -----------------------------
def glowing_coke(m, c, rx, ry, h, n=34):
    """Coke fresh from the oven: lumps white-orange at the heart and dull red where they have met the air."""
    mound(m, c, rx, ry, h, "glow:red*2.2", 10, 3, 0.2)
    r = m.rng
    for _ in range(n):
        a, q = r.uniform(0, TAU), math.sqrt(r.random())
        x, y = c[0] + rx * 0.92 * q * math.cos(a), c[1] + ry * 0.92 * q * math.sin(a)
        z = c[2] + h * (1 - q ** 1.4) * 0.9 + 0.04
        hot = r.choice(["flicker:sodium*4.5", "flicker:sodium*3", "glow:red*2.5", "black"])
        m.box((x, y, z), (r.uniform(0.14, 0.3), r.uniform(0.12, 0.26), r.uniform(0.09, 0.18)), hot, 0.02,
              turn=(r.uniform(-30, 30), r.uniform(-30, 30), r.uniform(0, 180)))


@prop(2, 3)
def coke_hot_car(m):
    """The quench car under an open door on its west side, the red cake still coming off the guide."""
    for x in (-0.4, 0.4):
        for y in (-0.85, 0.85):
            m.cyl((x, y, 0.2), 0.2, 0.14, "gunmetal", "x", 12)
    m.box((0.05, 0, 0.4), (1.25, 2.55, 0.18), "gunmetal", 0.03)
    for x, lean in ((-0.55, -10), (0.68, 12)):
        m.box((x, 0, 0.8), (0.1, 2.5, 0.68), "rust", 0.02, turn=(0, lean, 0))
    for y in (-1.27, 1.27):
        m.box((0.06, y, 0.82), (1.3, 0.12, 0.7), "rust", 0.02)
        stripes(m, (0.06, y - 0.07 if y < 0 else y + 0.07, 0.6), 1.2, 0.14, "-y" if y < 0 else "+y")
    glowing_coke(m, (0.05, 0, 0.72), 0.66, 1.22, 0.95, 58)
    # the guide from the door, and what is still on it
    m.box((-0.98, 0, 1.3), (0.9, 1.0, 0.08), "gunmetal", 0.02, turn=(0, 30, 0))
    for y in (-0.52, 0.52):
        m.box((-0.98, y, 1.45), (0.95, 0.07, 0.28), "rust", 0.02, turn=(0, 30, 0))
    for i in range(14):
        t = i / 13
        m.box((-1.36 + t * 0.85, m.rng.uniform(-0.36, 0.36), 1.62 - t * 0.47 + m.rng.uniform(0, 0.12)),
              (0.24, 0.22, 0.18), "flicker:sodium*5" if i % 3 else "glow:red*3", 0.03,
              turn=(m.rng.uniform(-40, 40), 30, m.rng.uniform(0, 90)))
    for x, y, z in ((-0.4, -1.45, 0.25), (0.5, -1.5, 0.12), (0.95, 0.4, 0.1), (-0.7, 0.95, 0.15), (0.85, -0.8, 0.1)):
        m.box((x, y, z), (0.13, 0.11, 0.09), "flicker:sodium*4", 0, turn=m.rng.uniform(0, 90))
    for p, size, power in (((-1.0, -0.3, 1.6), 2.1, 0.22), ((0.1, -0.4, 1.5), 2.6, 0.18), ((0.1, 0.7, 1.4), 2.0, 0.16)):
        m.halo(p, size, "sodium", power)
    m.pool((0.0, -0.3, 0.09), 5.0, "sodium", 0.34)
    smoke(m, (0.1, 0.3, 1.9), 3, 0.8)
    m.light((0.2, -0.6, 1.9), "sodium", 2.0, 7.0, True)


def _rails(m, length, along_y=True):
    """Narrow gauge, flat enough to walk over."""
    for side in (-0.34, 0.34):
        m.box((side, 0, 0.075) if along_y else (0, side, 0.075), (0.07, length, 0.05) if along_y else (length, 0.07, 0.05),
              "steel", 0)
    n = int(length / 0.45)
    for i in range(n):
        at = -length / 2 + (i + 0.5) * length / n
        m.box((0, at, 0.04) if along_y else (at, 0, 0.04), (0.98, 0.17, 0.05) if along_y else (0.17, 0.98, 0.05),
              "rubber" if i % 3 else "black", 0, turn=m.rng.uniform(-4, 4))


@prop(2, 2)
def coke_track(m):
    _rails(m, 2.0)


@prop(2, 1)
def coke_track_run(m):
    _rails(m, 2.0, False)


@prop(3, 3)
def quench_tower(m):
    """Four legs over the track, a timber throat and a tank: the car runs in from the west and the water comes down."""
    for x in (-1.3, 1.3):
        for y in (-1.3, 1.3):
            m.box((x, y, 1.25), (0.26, 0.26, 2.5), "concrete_dark", 0.03)
            m.box((x, y, 0.2), (0.45, 0.45, 0.4), "concrete", 0.05)
    # the back and the east side are walled low and streaked; the west and south stand open to show the car
    m.box((1.36, 0, 1.1), (0.14, 2.5, 1.9), "brick_dark", 0.03)
    m.box((0, 1.36, 1.1), (2.5, 0.14, 1.9), "brick_dark", 0.03)
    m.box((0, 0, 0.06), (2.5, 2.5, 0.12), "gunmetal", 0.02)
    # the car in the steam, its load going dull
    for x in (-0.55, 0.55):
        m.cyl((x, -0.4, 0.28), 0.18, 0.12, "gunmetal", "y", 10)
        m.cyl((x, 0.28, 0.28), 0.18, 0.12, "gunmetal", "y", 10)
    m.box((0, 0, 0.62), (1.9, 1.05, 0.45), "rust", 0.04)
    glowing_coke(m, (0, 0, 0.82), 0.86, 0.45, 0.36, 20)
    # the throat, boards with gaps, flaring up
    for i in range(4):
        z, w = 2.6 + i * 0.62, 2.9 - i * 0.24
        for y in (-w / 2, w / 2):
            m.box((0, y, z), (w, 0.1, 0.5), "rubber" if i % 2 else "wood", 0.02)
        for x in (-w / 2, w / 2):
            m.box((x, 0, z), (0.1, w, 0.5), "wood" if i % 2 else "rubber", 0.02)
    for x in (-1.1, 1.1):
        for y in (-1.1, 1.1):
            m.rod((x * 1.3, y * 1.3, 2.4), (x * 0.95, y * 0.95, 4.9), 0.06, "rust", 5)
    ring(m, (0, 0, 4.85), 1.12, 0.09, "gunmetal", "z", 16, 5)
    # the water: a tank beside the throat, its pipe, and the spray bar with its rose heads
    m.cyl((1.55, 1.2, 3.55), 0.55, 1.2, "galv", sides=12)
    m.rod((1.55, 1.2, 1.9), (1.55, 1.2, 2.95), 0.09, "gunmetal", 6)
    m.pipe([(1.55, 1.2, 4.15), (1.55, 1.2, 4.45), (0, 0.4, 2.35), (0, -0.5, 2.35)], 0.09, "rust")
    for y in (-0.4, 0.0, 0.4):
        m.beam((0, y, 2.3), 0.45, 1.4, "white", 0.09, 8)
    ladder(m, 1.46, -0.6, 0.2, 2.5, "galv", 0.4, "y")
    m.halo((0, -1.2, 1.2), 2.6, "sodium", 0.2)
    m.pool((-0.6, -1.0, 0.13), 4.6, "sodium", 0.26)
    stripes(m, (0, -1.46, 2.28), 2.8, 0.2)


@prop(3, 2)
def coke_wharf(m):
    """The quenched load, tipped on a sloped bench to drain: black, wet, and a few lumps that missed the water."""
    m.box((0, 0.1, 0.24), (2.95, 1.65, 0.14), "gunmetal", 0.02, turn=(14, 0, 0))
    for x in (-1.45, 0.0, 1.45):
        m.box((x, 0.6, 0.2), (0.16, 0.7, 0.4), "concrete_dark", 0.02)
    mound(m, (-0.2, 0.2, 0.3), 1.2, 0.68, 0.55, "black", 12, 3, 0.25)
    scatter(m, (0, -0.1, 0.3), 1.3, 0.75, 40, ["black", "black", "gunmetal", "concrete_dark"], (0.12, 0.26), (0.08, 0.16), 40, 0.3)
    for x, y, z in ((-0.6, -0.15, 0.7), (0.35, 0.3, 0.72), (0.9, -0.55, 0.42)):
        m.box((x, y, z), (0.14, 0.1, 0.07), "flicker:sodium*3.5", 0, turn=m.rng.uniform(0, 90))
    m.box((0, -0.86, 0.14), (3.0, 0.14, 0.18), "rust", 0.02)
    smoke(m, (-0.5, 0.2, 1.0), 2, 0.6)


@prop(1, 4)
def coke_belt(m):
    """A climbing belt, loaded: what was quenched goes up and over into the open wagon."""
    lo, hi = (-1.75, 0.45), (1.85, 2.55)
    tilt = math.degrees(math.atan2(hi[1] - lo[1], hi[0] - lo[0]))
    mid = (0, (lo[0] + hi[0]) / 2, (lo[1] + hi[1]) / 2)
    length = math.hypot(hi[0] - lo[0], hi[1] - lo[1])
    m.box(mid, (0.72, length, 0.1), "rubber", 0.02, turn=(tilt, 0, 0))
    for x in (-0.42, 0.42):
        m.box((x, mid[1], mid[2] + 0.07), (0.08, length, 0.2), "paint_orange", 0.02, turn=(tilt, 0, 0))
    for y in (-1.3, 0.1, 1.45):
        z = lo[1] + (y - lo[0]) / (hi[0] - lo[0]) * (hi[1] - lo[1])
        for x in (-0.38, 0.38):
            m.rod((x, y, 0), (x, y, z - 0.08), 0.05, "gunmetal", 5)
    r = m.rng
    for i in range(34):
        t = (i + r.random()) / 34
        y, z = lo[0] + t * (hi[0] - lo[0]), lo[1] + t * (hi[1] - lo[1]) + 0.14
        m.box((r.uniform(-0.24, 0.24), y, z), (r.uniform(0.18, 0.3), r.uniform(0.14, 0.24), r.uniform(0.1, 0.18)),
              "flicker:sodium*3.5" if i % 9 == 4 else r.choice(["black", "black", "gunmetal"]), 0.02,
              turn=(tilt + r.uniform(-20, 20), r.uniform(-20, 20), r.uniform(0, 90)))
    m.halo((0, 0.2, 2.1), 1.2, "warm", 0.14)
    m.box((0, lo[0] - 0.1, 0.28), (0.95, 0.5, 0.5), "rust", 0.04)


@prop(1, 1)
def coke_barrow(m):
    """A barrow loaded past what is sensible, its shovel stuck in."""
    m.box((0, 0.02, 0.5), (0.62, 0.8, 0.34), "rust", 0.04, taper=1.25)
    m.cyl((0, -0.46, 0.17), 0.17, 0.09, "black", "x", 12)
    for x in (-0.24, 0.24):
        m.rod((x, -0.46, 0.17), (x, 0.3, 0.34), 0.028, "gunmetal", 5)
        m.rod((x, 0.3, 0.42), (x * 1.15, 0.82, 0.62), 0.028, "wood", 5)
        m.rod((x, 0.3, 0.34), (x, 0.34, 0.02), 0.028, "gunmetal", 5)
    mound(m, (0, 0.02, 0.66), 0.34, 0.44, 0.3, "black", 9, 3, 0.25)
    scatter(m, (0, 0.02, 0.74), 0.24, 0.32, 9, ["black", "gunmetal"], (0.1, 0.17), (0.07, 0.11), 45, 0.1)
    m.box((0.05, -0.12, 0.93), (0.09, 0.06, 0.05), "flicker:sodium*3", 0, turn=24)
    m.rod((0.18, 0.14, 0.82), (0.42, 0.3, 1.5), 0.022, "wood", 5)


@prop(2, 1)
def works_shift_board(m):
    """The one honest sign: days counted in chalk since the last burn, under its own hood lamp."""
    for x in (-0.82, 0.82):
        m.box((x, 0.05, 0.9), (0.09, 0.09, 1.8), "gunmetal", 0.02)
    m.box((0, 0.02, 1.45), (1.85, 0.08, 1.05), "paint_black", 0.03)
    stripes(m, (0, -0.04, 1.9), 1.75, 0.13)
    r = m.rng
    for group, x in enumerate((-0.72, -0.34, 0.04)):
        for row, z in enumerate((1.62, 1.3)):
            if group == 2 and row == 1:
                continue
            for i in range(4):
                m.box((x + i * 0.065, -0.035, z + r.uniform(-0.01, 0.01)), (0.022, 0.012, 0.2), "paint_white", 0,
                      turn=(0, r.uniform(-6, 6), 0))
            m.box((x + 0.1, -0.045, z), (0.3, 0.012, 0.022), "paint_white", 0, turn=(0, 28, 0))
    # the flame, for whoever cannot read the rest
    for x, z, w, h, c in ((0.6, 1.4, 0.22, 0.34, "paint_orange"), (0.6, 1.36, 0.11, 0.18, "paint_yellow")):
        m.prism([(-w / 2, 0), (w / 2, 0), (w * 0.3, h * 0.6), (0.02, h), (-w * 0.2, h * 0.55)], 0.012, c,
                (x, -0.035, z - h / 2), axis="y")
    m.box((0, -0.14, 2.08), (0.7, 0.24, 0.07), "rust", 0.02, turn=(-16, 0, 0))
    m.box((0, -0.16, 2.02), (0.5, 0.08, 0.04), "glow:warm*3", 0)
    m.halo((0, -0.18, 1.85), 0.9, "warm", 0.2)


# -- the Cokeworks' other areas (docs/world/cokeworks.md) ------------------------------------------------------------
def _soot_roof(m, x, y, w, d, z, tilt=-9):
    """A sheet of blackened tin with rust showing at the seams: no rim, no colour, nothing lit."""
    n = max(2, round(w / 0.55))
    for i in range(n):
        m.box((x - w / 2 + w * (i + 0.5) / n, y, z + (i % 2) * 0.025), (w / n + 0.02, d, 0.04),
              ("rubber", "gunmetal", "rust")[(i * 2) % 3 if i % 4 else 2], 0, turn=(tilt, 0, 0))


@prop(3, 2)
def works_canteen(m):
    """One long counter, one warm lamp, one painted board: where the shift just off eats."""
    m.box((0, -0.2, 0.55), (2.85, 0.9, 0.85), "brick_dark", 0.04)
    m.box((0, -0.3, 1.02), (3.0, 1.2, 0.08), "wood", 0.02)
    for x in (-1.4, 1.4):
        m.rod((x, 0.45, 0), (x, 0.45, 2.85), 0.06, "gunmetal", 6)
        m.rod((x, -0.55, 1.0), (x, -0.55, 2.35), 0.045, "gunmetal", 5)
    # the tin goes back from the counter, so the cook and the seats stay in sight
    _soot_roof(m, 0, 0.2, 3.3, 1.5, 2.55, 12)
    m.box((0, 0.5, 2.95), (2.1, 0.07, 0.55), "paint_black", 0.02)
    # the board: a bowl, its steam, three tally strokes for the price
    m.prism([(-0.26, 0.13), (-0.16, -0.08), (0.16, -0.08), (0.26, 0.13)], 0.014, "paint_white", (-0.5, 0.455, 2.9), axis="y")
    for x in (-0.6, -0.5, -0.4):
        m.box((x, 0.455, 3.13), (0.028, 0.012, 0.11), "paint_white", 0, turn=(0, 18, 0))
    for i in range(3):
        m.box((0.3 + i * 0.16, 0.455, 2.95), (0.04, 0.012, 0.3), "paint_white", 0, turn=(0, 4 - 3 * i, 0))
    # pots and bowls
    for x in (-0.95, -0.15):
        m.lathe((x, 0.0, 1.05), [(0.24, 0), (0.25, 0.32), (0.27, 0.33)], "gunmetal", 12)
        smoke(m, (x, 0.0, 1.55), 2, 0.4)
    for x in (-1.45, -0.85, -0.2, 0.4):
        m.lathe((x, -0.7, 1.06), [(0.05, 0), (0.1, 0.08)], "paint_white", 8)
        m.cyl((x, -1.25, 0.55), 0.17, 0.06, "rust", sides=10)
        m.rod((x, -1.25, 0), (x, -1.25, 0.53), 0.03, "galv")
    # the one lamp
    m.rod((0.85, -0.35, 2.5), (0.85, -0.35, 2.28), 0.012, "black", 4)
    m.lathe((0.85, -0.35, 2.1), [(0.24, 0), (0.06, 0.16), (0.04, 0.2)], "gunmetal", 10)
    m.ball((0.85, -0.35, 2.09), 0.11, "glow:warm*6", 8, 5)
    m.halo((0.85, -0.45, 2.05), 2.6, "warm", 0.45)
    m.pool((0.0, -1.0, 0.09), 6.0, "warm", 0.55)
    m.light((0.5, -0.8, 2.0), "warm", 3.4, 7.0)


@prop(2, 2)
def works_tea(m):
    """The urn on a trestle under a scrap of black canvas; the flame under it is the only colour."""
    m.box((0, 0.05, 0.45), (1.6, 0.5, 0.9), "brick_dark", 0.03)
    m.box((0, 0.0, 0.93), (1.75, 0.68, 0.07), "wood", 0.02)
    m.lathe((-0.3, 0.05, 0.96), [(0.2, 0), (0.12, 0.08), (0.27, 0.2), (0.3, 0.55), (0.17, 0.72), (0.2, 0.76), (0.07, 0.85),
                                 (0.07, 0.95), (0.11, 0.97), (0, 1.02)], "brass", 12)
    smoke(m, (-0.3, 0.05, 2.1), 2, 0.35)
    for k in range(4):
        m.lathe((0.15 + k * 0.17, -0.15, 0.97), [(0.035, 0), (0.055, 0.1)], "paint_white" if k % 2 else "rust", 6)
    for x in (-0.8, 0.8):
        m.rod((x, 0.45, 0), (x, 0.45, 2.45), 0.035, "wood", 5)
    _soot_roof(m, 0, 0.55, 1.9, 0.8, 2.45, 8)
    m.box((-0.3, -0.22, 0.99), (0.14, 0.04, 0.05), "flicker:sodium*3", 0)
    for x in (-0.55, 0.35):
        m.cyl((x, -0.7, 0.44), 0.16, 0.06, "wood", sides=8)
        m.rod((x, -0.7, 0), (x, -0.7, 0.42), 0.04, "wood", 5)


@prop(2, 2)
def works_table(m):
    """A cable drum for a table and whatever will take a weight for seats. Nothing over it."""
    m.cyl((0, 0, 0.04), 0.45, 0.07, "wood", sides=10)
    m.cyl((0, 0, 0.4), 0.18, 0.66, "rust", sides=8)
    m.cyl((0, 0, 0.76), 0.58, 0.07, "wood", sides=12)
    for x, y in ((-0.72, -0.25), (0.68, 0.3), (0.15, -0.74)):
        m.box((x, y, 0.22), (0.34, 0.34, 0.44), "rubber", 0.04, turn=m.rng.uniform(0, 80))
    for x, y in ((-0.2, 0.1), (0.24, -0.16)):
        m.cyl((x, y, 0.85), 0.055, 0.11, "paint_white", sides=8)
    m.box((0.05, 0.25, 0.8), (0.3, 0.2, 0.02), "plaster", 0, turn=20)


@prop(1, 1)
def works_crane_lamp(m):
    """The lamp slung under the crane: the yard's one bright thing, over the wagon being loaded."""
    m.rod((0, 0, 7.6), (0, 0, 5.7), 0.02, "black", 4)
    m.lathe((0, 0, 5.4), [(0.5, 0), (0.22, 0.24), (0.1, 0.36)], "gunmetal", 12)
    m.cyl((0, 0, 5.39), 0.42, 0.02, "glow:white*5", sides=14)
    m.halo((0, -0.2, 5.3), 2.4, "white", 0.3)
    m.beam((0, 0, 5.35), 2.6, 4.6, "white", 0.07, 12)
    m.pool((0, 0, 0.1), 7.0, "white", 0.32)
    m.light((0, -0.3, 4.6), "white", 3.2, 9.0)


@prop(4, 3)
def works_coal_heap(m):
    """Taller than the people feeding it, with one lamp on a pole over the face being worked."""
    mound(m, (-0.2, 0.15, 0), 1.85, 1.35, 2.5, "black", 16, 5, 0.2)
    mound(m, (1.15, -0.45, 0), 0.85, 0.85, 1.2, "black", 11, 3, 0.25)
    scatter(m, (-0.1, -0.1, 0.05), 1.85, 1.35, 46, ["black", "black", "gunmetal"], (0.14, 0.34), (0.1, 0.22), 45, 0.35)
    for x in (-1.9, 1.9):
        m.box((x, 0.9, 0.45), (0.18, 1.1, 0.9), "concrete_dark", 0.03)
    m.rod((1.75, -1.2, 0), (1.75, -1.2, 3.5), 0.07, "gunmetal", 6)
    m.rod((1.75, -1.2, 3.45), (1.0, -0.85, 3.5), 0.04, "gunmetal", 5)
    m.lathe((0.95, -0.83, 3.22), [(0.3, 0), (0.1, 0.18), (0.05, 0.28)], "rust", 10)
    m.ball((0.95, -0.83, 3.22), 0.2, "glow:warm*9", 8, 5)
    m.halo((0.95, -0.95, 3.15), 3.0, "warm", 0.5)
    m.pool((0.3, -1.1, 0.1), 6.5, "warm", 0.45)
    m.box((-1.2, -1.25, 0.42), (0.04, 0.04, 0.85), "wood", 0, turn=(0, 22, 0))
    m.box((-1.05, -1.25, 0.08), (0.26, 0.2, 0.04), "steel", 0)
    m.light((0.6, -1.4, 2.9), "warm", 4.0, 9.0)


@prop(4, 1)
def works_washing(m):
    """Washing that was white, and a lamp left on over a door for whoever is still on shift."""
    for x in (-1.9, 1.9):
        m.rod((x, 0, 0), (x, 0, 2.2), 0.045, "wood", 5)
    m.cable((-1.9, 0, 2.15), (1.9, 0, 2.15), 0.14, 0.012, 1, "rubber", 8)
    r = m.rng
    for x, w, h, c in ((-1.45, 0.6, 0.85, "plaster"), (-0.75, 0.42, 0.6, "cloth_cream"), (-0.15, 0.55, 1.05, "paint_grey"),
                       (0.5, 0.3, 0.45, "plaster"), (1.2, 0.7, 0.9, "cloth_cream")):
        z = 2.0 - h / 2 - 0.06 * (1 - (x / 1.9) ** 2)
        m.box((x, 0, z), (w, 0.03, h), c, 0, turn=(0, r.uniform(-4, 4), 0))
        m.box((x + r.uniform(-0.1, 0.1), -0.022, z - h * 0.3), (w * 0.5, 0.006, h * 0.22), "gunmetal", 0)
    m.lathe((1.9, -0.12, 2.22), [(0.18, 0), (0.05, 0.13)], "gunmetal", 8)
    m.ball((1.9, -0.12, 2.2), 0.08, "glow:warm*5", 8, 5)
    m.halo((1.9, -0.22, 2.15), 1.2, "warm", 0.26)
    m.pool((1.3, -0.4, 0.09), 3.8, "warm", 0.3)
    m.light((1.7, -0.5, 2.0), "warm", 1.6, 5.5)


if __name__ == "__main__":
    nk.run("works", BUILDERS)
