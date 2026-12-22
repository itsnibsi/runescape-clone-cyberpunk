"""Street kit: what stands on, hangs over or litters a street: lamps, stalls, seats, tech, barriers, cables, power and
clutter. See nk.py."""

import math
import os
import sys

sys.path.insert(0, os.path.dirname(__file__))
import nk  # noqa: E402


def street_lamp():
    """A dead city lamp with somebody's own sodium head strapped to it."""
    m = nk.Model("street_lamp", 3)
    m.box((0, 0, 0.14), (0.52, 0.52, 0.28), "concrete", 0.05)
    m.lathe((0, 0, 0.28), [(0.17, 0), (0.17, 0.5), (0.11, 0.62), (0.085, 0.7)], "gunmetal", 8)
    m.rod((0, 0, 0.9), (0, 0, 4.9), 0.075, "gunmetal", 8, top=0.055)
    m.box((0, -0.12, 0.62), (0.22, 0.06, 0.34), "paint_yellow", 0.01)
    m.sign("sticker_volt", (0, -0.155, 0.64), width=0.15, housing=None, power=0)
    m.pipe([(0, 0, 4.85), (0, -0.25, 5.15), (0, -1.15, 5.3)], 0.045, "gunmetal")
    m.box((0, -1.3, 5.27), (0.36, 0.72, 0.13), "paint_grey", 0.03, turn=(6, 0, 0))
    m.box((0, -1.3, 5.19), (0.26, 0.56, 0.03), "glow:sodium*7", 0, turn=(6, 0, 0))
    m.cable((0.05, 0, 3.2), (0.03, -1.0, 5.28), 0.15, 0.014)
    m.box((0.1, 0, 3.1), (0.18, 0.2, 0.34), "plastic_black")
    m.box((0.16, -0.105, 3.2), (0.03, 0.01, 0.03), "pulse:green*4", 0)
    for z in (2.95, 3.25):
        m.cyl((0, 0, z), 0.085, 0.035, "galv", sides=8)
    m.box((0, 0.11, 2.2), (0.42, 0.02, 0.6), "paint_white", 0)
    m.sign("poster_missing", (0, -0.085, 1.75), width=0.3, housing=None, power=0)
    m.beam((0, -1.3, 5.18), 1.9, 5.0, "sodium", 0.05)
    m.halo((0, -1.3, 5.1), 1.5, "sodium", 0.5)
    m.pool((0, -1.3, 0), 6.5, "sodium", 0.13)
    m.light((0, -1.3, 4.7), "sodium", 1.5, 8.0)
    return m


def noodle_cart():
    """A cart that never moves: steam, stools, one very good sign."""
    m = nk.Model("noodle_cart", 5)
    m.push((0.5, 0.3, 0))
    m.box((0, 0, 0.55), (2.5, 1.0, 0.85), "corrugated_rust", 0.03)
    m.box((0, -0.12, 1.02), (2.7, 1.3, 0.07), "steel", 0.02)
    m.box((0, 0.42, 1.55), (2.4, 0.1, 1.0), "panels_dark")
    for x in (-1.2, 1.2):
        for y in (-0.55, 0.45):
            m.rod((x, y, 0.2), (x, y, 2.5), 0.035, "galv")
    m.box((0, -0.05, 2.52), (2.9, 1.8, 0.05), "corrugated_blue", 0.01, turn=(-7, 0, 0))
    m.quad((-1.45, -0.94, 2.15), (1.45, -0.94, 2.15), (1.45, -0.92, 2.42), (-1.45, -0.92, 2.42), "cloth_red", True)
    m.sign("shop_noodles", (0, -0.98, 2.68), width=2.2, power=1.6)
    for i, x in enumerate((-0.8, 0.1)):
        m.lathe((x, 0.1, 1.05), [(0.24, 0), (0.25, 0.3), (0.27, 0.31)], "steel", 12)
        m.cyl((x, 0.1, 1.33), 0.23, 0.02, "food", sides=12)
        m.halo((x, 0.1, 1.55), 0.8, "warm", 0.10)
    for x in (-0.95, -0.35, 0.3, 0.9):
        m.lathe((x, -0.5, 1.06), [(0.05, 0), (0.1, 0.08)], "paint_white", 8)
        m.cyl((x, -0.5, 1.12), 0.085, 0.01, "food", sides=8)
        m.cyl((x, -1.05, 0.55), 0.17, 0.06, "plastic_red", sides=10)
        m.rod((x, -1.05, 0), (x, -1.05, 0.53), 0.03, "steel")
        m.cyl((x, -1.05, 0.02), 0.15, 0.03, "steel", sides=10)
    for x in (-0.9, 0, 0.9):
        m.rod((x, -0.6, 2.4), (x, -0.6, 2.12), 0.01, "black")
        m.ball((x, -0.6, 2.04), 0.09, "glow:amber*5", 8, 5, 1.2)
        m.halo((x, -0.62, 2.04), 0.6, "amber", 0.35)
    m.cyl((1.05, 0.5, 0.35), 0.16, 0.6, "paint_orange", sides=10)
    m.sign("poster_volt", (-1.28, 0, 1.0), width=0.42, facing="-x", housing=None, power=0)
    m.pool((0, -1.2, 0), 5, "amber", 0.25)
    m.light((0, -0.9, 1.9), "amber", 1.6, 5.0)
    return m.pop()


def vending():
    m = nk.Model("vending", 7)
    m.box((0, 0.05, 1.0), (1.05, 0.8, 2.0), "paint_blue", 0.05)
    m.box((0, -0.36, 1.92), (1.0, 0.05, 0.22), "black")
    m.sign("shop_charge", (0, -0.4, 1.9), width=0.78, housing=None, power=1.5)
    m.box((-0.12, -0.35, 1.18), (0.66, 0.04, 1.1), "black", 0)
    for row in range(4):
        m.box((-0.12, -0.38, 0.72 + row * 0.27), (0.62, 0.03, 0.015), "glow:cyan*2", 0)
        for col in range(5):
            m.cyl((-0.36 + col * 0.12, -0.39, 0.83 + row * 0.27), 0.035, 0.14, m.rng.choice(["plastic_red", "plastic_yellow", "paint_teal", "paint_white"]), sides=6)
    m.box((0.36, -0.37, 1.35), (0.2, 0.03, 0.34), "steel")
    m.sign("screen_error", (0.36, -0.39, 1.42), width=0.17, housing=None, power=1.4)
    m.box((-0.1, -0.36, 0.36), (0.6, 0.05, 0.22), "black", 0)
    m.sign("graffiti_1", (0.53, 0.05, 0.9), width=0.6, facing="+x", housing=None, power=0)
    m.halo((0, -0.6, 1.3), 1.9, "cyan", 0.12)
    m.pool((0, -1.0, 0), 2.6, "cyan", 0.16)
    m.cable((0.45, 0.4, 0.3), (0.62, 0.48, 0.0), 0.1, 0.02)
    return m


# -- shared bits ------------------------------------------------------------------------------------------------------
def sag(a, b, drop, n):
    """`n + 1` points on a hanging line from a to b."""
    return [tuple(a[i] + (b[i] - a[i]) * (k / n) - (4 * drop * (k / n) * (1 - k / n) if i == 2 else 0) for i in range(3))
            for k in range(n + 1)]


def line(m, points, radius, surface, sides=4):
    for a, b in zip(points, points[1:]):
        m.rod(a, b, radius, surface, sides, cap=False)


def blob(m, centre, size, surface, sides=7, jitter=0.16):
    """A lumpy sack: flat at the bottom, pinched at the top, never twice the same."""
    cx, cy, cz = centre
    rx, ry, rz = size
    colour, uv, lit = m.surface(surface)
    rings = []
    for rad, h in ((0.72, 0.0), (1.0, 0.35), (0.85, 0.7), (0.3, 0.95)):
        ring = []
        for k in range(sides):
            t = k * math.tau / sides
            j = 1 + m.rng.uniform(-jitter, jitter)
            ring.append((cx + math.cos(t) * rx * rad * j, cy + math.sin(t) * ry * rad * j, cz + h * rz))
        rings.append(ring)
    for low, high in zip(rings, rings[1:]):
        for k in range(sides):
            n = (k + 1) % sides
            tone = m.rng.uniform(0.85, 1.15)
            m.face([low[k], low[n], high[n], high[k]], [min(c * tone, 1) for c in colour], uv, lit)
    m.face(rings[-1], colour, uv, lit)


def crate(m, centre, size, surface="wood", turn=0, slats=True):
    """A slatted crate standing with its foot at `centre`."""
    w, d, h = size
    m.push(centre, turn)
    m.box((0, 0, h / 2), (w - 0.04, d - 0.04, h - 0.03), surface, 0)
    if slats:
        for z in (0.04, h - 0.04):
            m.box((0, 0, z), (w, d, 0.07), surface, 0)
        for x in (-w / 2 + 0.035, w / 2 - 0.035):
            for y in (-d / 2 + 0.035, d / 2 - 0.035):
                m.box((x, y, h / 2), (0.07, 0.07, h), surface, 0)
        m.rod((-w / 2 + 0.06, -d / 2, 0.08), (w / 2 - 0.06, -d / 2, h - 0.08), 0.022, surface, 4)
    m.pop()


def stool(m, x, y, seat="plastic_red", h=0.5, r=0.17):
    m.cyl((x, y, h), r, 0.06, seat, sides=8)
    for k in range(3):
        a = k * math.tau / 3 + 0.3
        m.rod((x + math.cos(a) * r * 1.05, y + math.sin(a) * r * 1.05, 0), (x + math.cos(a) * r * 0.4, y + math.sin(a) * r * 0.4, h), 0.018, "steel", 4)


def lantern(m, at, colour, size=0.17, glow=0.3, cord=0.2):
    x, y, z = at
    m.rod((x, y, z + size), (x, y, z + size + cord), 0.008, "black", 3, cap=False)
    m.lathe((x, y, z), [(size * 0.45, -size), (size * 0.92, -size * 0.55), (size, 0), (size * 0.92, size * 0.55), (size * 0.45, size)], "glow:%s*2.6" % colour, 8)
    for zz in (-size, size):
        m.cyl((x, y, z + zz), size * 0.5, 0.05, "black", sides=6)
    if glow:
        m.halo((x, y - size, z), size * 4.5, colour, glow)


def candle(m, x, y, z, h=0.12, r=0.028):
    m.cyl((x, y, z + h / 2), r, h, "cloth_cream", sides=6)
    m.cyl((x, y, z + h + 0.03), 0.014, 0.055, "flicker:amber*6", sides=4, top=0)


def flame(m, x, y, z, r, h):
    m.lathe((x, y, z), [(r * 0.6, 0), (r, h * 0.25), (r * 0.4, h * 0.65), (0, h)], "flicker:amber*5", 5, turn=m.rng.uniform(0, 72))


def drum(m, x, y, surface, h=0.9, r=0.3, z=0.0, turn=None):
    m.push((x, y, z), 0 if turn is None else turn)
    m.cyl((0, 0, h / 2), r, h, surface, sides=12)
    for zz in (0.03, h * 0.34, h * 0.67, h - 0.02):
        m.cyl((0, 0, zz), r * 1.05, 0.035, surface, sides=12, cap=False)
    m.cyl((r * 0.45, 0, h + 0.012), 0.05, 0.025, "black", sides=6)
    m.pop()


def post_and_cap(m, x, y, h, surface="gunmetal", r=0.05):
    m.rod((x, y, 0), (x, y, h), r, surface, 6)


def awning(m, x0, x1, y_front, y_back, z_front, z_back, surfaces, strips=6, valance=0.22):
    """A striped sloping cloth with a hanging scalloped edge."""
    w = (x1 - x0) / strips
    for i in range(strips):
        a, b = x0 + i * w, x0 + (i + 1) * w
        s = surfaces[i % len(surfaces)]
        dip = 0.04
        mid = (y_front + y_back) / 2
        zm = (z_front + z_back) / 2 - dip
        m.quad((a, y_front, z_front), (b, y_front, z_front), (b, mid, zm), (a, mid, zm), s, True)
        m.quad((a, mid, zm), (b, mid, zm), (b, y_back, z_back), (a, y_back, z_back), s, True)
        if valance:
            m.quad((a, y_front, z_front - valance * (0.55 + 0.45 * (i % 2))), (b, y_front, z_front - valance * (0.55 + 0.45 * (i % 2))), (b, y_front, z_front), (a, y_front, z_front), s, True)


# -- lamps ------------------------------------------------------------------------------------------------------------
def lamp_double():
    """The corporation's lamp: sealed, symmetrical, cold, still working."""
    m = nk.Model("lamp_double", 11, grime=0.4)
    m.lathe((0, 0, 0), [(0.3, 0), (0.3, 0.08), (0.2, 0.16), (0.15, 0.9)], "composite", 10)
    m.lathe((0, 0, 0.9), [(0.11, 0), (0.075, 4.1)], "composite", 8)
    m.cyl((0, 0, 0.94), 0.16, 0.07, "gunmetal", sides=10)
    m.box((0, -0.125, 0.55), (0.05, 0.02, 0.5), "glow:cyan*2", 0)
    for side in (-1, 1):
        m.pipe([(0, 0, 4.7), (side * 0.25, 0, 5.3), (side * 0.75, 0, 5.52)], 0.05, "composite", 6)
        m.lathe((side * 1.0, 0, 5.4), [(0.2, 0), (0.36, 0.08), (0.3, 0.16), (0.08, 0.22)], "composite", 10)
        m.cyl((side * 1.0, 0, 5.39), 0.22, 0.03, "glow:white*5", sides=10)
        m.cyl((side * 1.0, 0, 5.56), 0.36, 0.02, "gunmetal", sides=10, cap=False)
        m.halo((side * 1.0, -0.05, 5.36), 1.1, "white", 0.35)
        m.pool((side * 1.1, 0, 0), 4.6, "white", 0.14)
    m.cyl((0, 0, 5.05), 0.09, 0.3, "gunmetal", sides=8)
    m.box((0, -0.095, 5.05), (0.03, 0.01, 0.16), "glow:cyan*3", 0)
    m.sign("sticker_eye", (0, -0.125, 1.45), width=0.18, housing=None, power=0)
    return m


def lamp_low():
    """A knee-high bollard light with a cyan strip."""
    m = nk.Model("lamp_low", 12, grime=0.6)
    m.cyl((0, 0, 0.04), 0.2, 0.08, "concrete", sides=8)
    m.box((0, 0, 0.55), (0.2, 0.18, 0.96), "gunmetal", 0.04)
    m.box((0, -0.095, 0.6), (0.06, 0.02, 0.72), "glow:cyan*3", 0)
    for side in (-1, 1):
        m.box((side * 0.102, 0, 0.82), (0.015, 0.1, 0.3), "glow:cyan*2", 0)
    m.box((0, 0, 1.08), (0.28, 0.26, 0.07), "composite", 0.025)
    m.box((0, 0, 1.125), (0.14, 0.12, 0.025), "black", 0)
    m.box((0.05, -0.1, 0.18), (0.08, 0.01, 0.07), "paint_yellow", 0)
    m.halo((0, -0.14, 0.62), 0.8, "cyan", 0.22)
    m.pool((0, -0.3, 0), 1.9, "cyan", 0.2)
    return m


def lamp_work():
    """A work floodlight on a tripod, run off whatever the cable finds."""
    m = nk.Model("lamp_work", 13)
    for foot in ((-0.45, -0.3), (0.45, -0.25), (0.02, 0.45)):
        m.rod((foot[0], foot[1], 0), (0, 0, 1.05), 0.025, "paint_yellow", 4)
        m.box((foot[0], foot[1], 0.02), (0.09, 0.09, 0.04), "rubber", 0)
    m.rod((0, 0, 0.7), (0, 0, 1.75), 0.032, "galv", 6)
    m.cyl((0, 0, 1.08), 0.06, 0.12, "black", sides=8)
    m.rod((-0.34, 0, 1.75), (0.3, 0, 1.75), 0.025, "paint_yellow", 4)
    for x, tz, tx in ((-0.26, -14, 16), (0.24, 22, 8)):
        m.push((x, -0.02, 1.86), (tx, 0, tz))
        m.box((0, 0.03, 0), (0.38, 0.14, 0.27), "paint_yellow", 0.025)
        m.box((0, -0.045, 0), (0.31, 0.02, 0.2), "glow:white*5", 0)
        for k in (-0.08, 0.02, 0.12):
            m.box((k - 0.02, -0.062, 0), (0.012, 0.012, 0.24), "black", 0)
        for zz in (-0.06, 0.04):
            m.box((0, 0.11, zz), (0.3, 0.02, 0.03), "black", 0)
        m.pop()
        m.halo((x, -0.2, 1.84), 0.85, "white", 0.3)
    line(m, [(0.02, 0.05, 1.72), (0.08, 0.1, 1.0), (0.16, 0.1, 0.35), (0.3, 0.15, 0.02), (0.1, 0.42, 0.02), (-0.3, 0.25, 0.02),
             (-0.15, -0.05, 0.02), (0.15, 0.02, 0.02), (0.36, 0.3, 0.02)], 0.022, "rubber")
    m.box((0.36, 0.34, 0.12), (0.22, 0.18, 0.22), "paint_orange", 0.025)
    m.box((0.36, 0.245, 0.17), (0.04, 0.01, 0.03), "pulse:green*4", 0)
    m.pool((0, -1.6, 0), 3.8, "white", 0.16)
    m.light((0, -0.45, 1.8), "white", 1.4, 6.0)
    return m


def lamp_dead():
    """Hit by something years ago and never cleared away."""
    m = nk.Model("lamp_dead", 14)
    m.box((0, 0, 0.1), (0.5, 0.5, 0.2), "concrete_dark", 0.05, turn=(0, 6, 12))
    m.pipe([(0, 0, 0.1), (-0.08, 0.02, 1.7), (0.0, -0.05, 2.45), (0.3, -0.2, 2.75), (0.5, -0.32, 2.45)], 0.075, "rust", 7)
    m.box((-0.03, -0.09, 0.7), (0.17, 0.05, 0.36), "rust", 0.01, turn=(0, -4, 25))
    m.box((-0.1, -0.16, 0.66), (0.17, 0.02, 0.36), "paint_grey", 0, turn=(0, -4, 60))
    m.cable((-0.06, -0.08, 0.85), (0.15, -0.3, 0.0), 0.0, 0.012, 2, "copper", 3)
    m.cable((0.5, -0.32, 2.45), (0.53, -0.34, 1.75), 0.05, 0.014, 2, "rubber", 4)
    m.push((0.54, -0.35, 1.55), (15, 68, 20))
    m.box((0, 0, 0), (0.6, 0.34, 0.14), "paint_grey", 0.035)
    m.box((-0.1, 0, -0.08), (0.28, 0.24, 0.03), "black", 0)
    m.box((0.13, 0.05, -0.085), (0.1, 0.1, 0.02), "glass", 0, turn=30)
    m.pop()
    m.box((0.5, -0.33, 1.5), (0.04, 0.04, 0.04), "pulse:amber*4", 0)
    for i in range(9):
        x, y = m.rng.uniform(0.15, 0.5), m.rng.uniform(-0.45, 0.3)
        m.face([(x, y, 0.012), (x + m.rng.uniform(0.05, 0.14), y + 0.02, 0.012), (x + 0.03, y + m.rng.uniform(0.05, 0.12), 0.012)],
               nk.linear("#6f8894"), ((nk.METAL + 0.5) / 16, 0.3))
    m.sign("sticker_no", (-0.045, -0.085, 1.3), width=0.16, housing=None, power=0)
    return m


def wall_light():
    """A caged bulkhead lamp on a gooseneck, bolted to whatever wall is behind it."""
    m = nk.Model("wall_light", 15, grime=0.0)
    m.box((0, 0.47, 2.62), (0.24, 0.06, 0.34), "rust", 0.015)
    m.bolts((0, 0.44, 2.62), 0.16, 0.26)
    m.pipe([(0, 0.44, 2.68), (0, 0.3, 2.88), (0, 0.08, 2.9), (0, 0.04, 2.8)], 0.028, "gunmetal", 6)
    m.lathe((0, 0.04, 2.6), [(0.26, 0), (0.2, 0.1), (0.07, 0.19), (0.05, 0.24)], "paint_teal", 10)
    m.cyl((0, 0.04, 2.605), 0.22, 0.012, "glow:amber*3", sides=10)
    m.ball((0, 0.04, 2.51), 0.085, "glow:warm*6", 8, 5, 1.15)
    for k in range(4):
        a = k * math.pi / 2 + 0.4
        dx, dy = math.cos(a) * 0.12, math.sin(a) * 0.12
        line(m, [(dx * 1.3, 0.04 + dy * 1.3, 2.6), (dx, 0.04 + dy, 2.45), (0, 0.04, 2.38)], 0.008, "black", 3)
    line(m, [(0.08, 0.46, 2.45), (0.14, 0.47, 2.1), (0.14, 0.47, 1.45)], 0.018, "galv")
    m.box((0.14, 0.45, 1.33), (0.14, 0.09, 0.22), "paint_grey", 0.012)
    m.box((0.14, 0.4, 1.38), (0.025, 0.01, 0.025), "pulse:green*3", 0)
    m.halo((0, -0.14, 2.52), 1.25, "amber", 0.42)
    m.halo((0, 0.43, 2.4), 1.9, "amber", 0.2)
    m.pool((0, -0.2, 0), 3.4, "amber", 0.24)
    return m


# -- stalls (3 x 2: x -0.5..2.5, y -0.5..1.5) -------------------------------------------------------------------------
def fish(m, at, length=0.42, surface="galv", turn=0, hanging=True):
    """A fish, nose up when it hangs."""
    k = length / 0.42
    m.push(at, turn)
    if hanging:
        m.push((0, 0, 0), (0, 90, 0))
    m.prism([(-0.21 * k, 0), (-0.08 * k, -0.075 * k), (0.08 * k, -0.055 * k), (0.15 * k, -0.012 * k), (0.23 * k, -0.09 * k),
             (0.21 * k, 0), (0.23 * k, 0.09 * k), (0.15 * k, 0.012 * k), (0.08 * k, 0.065 * k), (-0.08 * k, 0.085 * k)],
            0.05 * k, surface, centre=(0, 0.025 * k, 0), axis="y")
    m.box((-0.14 * k, -0.028 * k, 0.015 * k), (0.022 * k, 0.008, 0.022 * k), "black", 0)
    if hanging:
        m.pop()
    m.pop()


def stall_fish():
    """Live tanks out front, the morning's catch drying on a gantry, the water barrel that keeps it all alive."""
    m = nk.Model("stall_fish", 21)
    # the counter and its wet top
    m.box((1.0, 0.45, 0.45), (2.7, 0.5, 0.9), "tiles_teal", 0.03)
    m.box((1.0, 0.45, 0.93), (2.85, 0.66, 0.07), "galv", 0.02)
    for i in range(7):
        fish(m, (-0.05 + i * 0.3, 0.4 + 0.05 * (i % 2), 0.99), 0.34, "galv" if i % 3 else "copper", 75 + i * 4, False)
    # tanks
    for x, w, h, z in ((0.0, 0.85, 0.62, 0.22), (0.98, 0.95, 0.78, 0.12), (1.98, 0.8, 0.52, 0.3)):
        m.box((x, -0.18, z / 2), (w, 0.46, z), "gunmetal", 0.02)
        m.box((x, -0.18, z + h / 2), (w - 0.06, 0.38, h - 0.06), "glow:blue*0.35", 0)
        m.box((x, -0.385, z + 0.07), (w - 0.09, 0.014, 0.08), "soil", 0)
        for gx in (-0.3, 0.24):
            m.quad((x + gx * w, -0.388, z + 0.1), (x + gx * w + 0.05, -0.388, z + 0.1), (x + gx * w + 0.09, -0.388, z + h * 0.6), (x + gx * w + 0.04, -0.388, z + h * 0.45), "leaf", True)
        for ex in (-w / 2 + 0.025, w / 2 - 0.025):
            for ey in (-0.39, 0.03):
                m.box((x + ex, ey, z + h / 2), (0.05, 0.05, h), "black", 0)
        for zz in (z + 0.02, z + h):
            m.box((x, -0.39, zz), (w, 0.05, 0.05), "black", 0)
            m.box((x, 0.03, zz), (w, 0.05, 0.05), "black", 0)
        m.box((x, -0.375, z + h - 0.05), (w - 0.1, 0.02, 0.03), "glow:cyan*4", 0)
        for i in range(3):
            fish(m, (x + m.rng.uniform(-0.22, 0.22), -0.385, z + 0.14 + i * (h - 0.28) / 2), 0.24,
                 ["paint_orange", "black", "paint_white"][i], 0 if i % 2 else 180, False)
        for i in range(3):
            m.ball((x - w * 0.3 + i * 0.04, -0.39, z + 0.2 + i * 0.13), 0.018, "glow:white*2", 4, 3)
        m.halo((x, -0.55, z + h / 2), 1.3, "cyan", 0.1)
    # the gantry and the hanging catch
    for x in (-0.38, 2.38):
        m.rod((x, 0.95, 0), (x, 0.95, 2.6), 0.06, "wood", 6)
        m.rod((x, 0.95, 2.1), (x, 0.55, 2.55), 0.035, "wood", 4)
    m.rod((-0.48, 0.55, 2.55), (2.48, 0.55, 2.55), 0.05, "wood", 6)
    m.rod((-0.48, 0.95, 2.35), (2.48, 0.95, 2.35), 0.035, "wood", 4)
    for i, x in enumerate((-0.12, 0.22, 0.55, 1.45, 1.8, 2.12)):
        z = 2.0 + m.rng.uniform(-0.1, 0.08)
        m.rod((x, 0.55, 2.52), (x, 0.55, z + 0.22), 0.006, "black", 3, cap=False)
        fish(m, (x, 0.55, z), m.rng.uniform(0.38, 0.55), ["galv", "copper", "steel"][i % 3], m.rng.uniform(-25, 25))
    lantern(m, (1.0, 0.55, 2.2), "warm", 0.13, 0.3, 0.22)
    m.sign("shop_fish", (1.0, 0.92, 2.78), width=1.9, power=1.6)
    # water and ice
    drum(m, 2.1, 1.15, "plastic_blue", 1.5, 0.32)
    m.pipe([(2.1, 1.15, 1.5), (2.1, 1.15, 1.75), (1.4, 0.9, 1.75), (1.4, 0.75, 1.0)], 0.028, "copper", 5)
    m.box((0.05, 1.15, 0.22), (0.7, 0.45, 0.44), "paint_white", 0.04)
    m.box((0.05, 1.15, 0.45), (0.6, 0.36, 0.03), "composite", 0, turn=4)
    for i in range(3):
        fish(m, (-0.1 + i * 0.16, 1.13, 0.5), 0.3, "steel", 80 + i * 12, False)
    crate(m, (0.85, 1.2, 0), (0.5, 0.4, 0.32), "plastic_blue", 8)
    m.pool((1.0, -0.9, 0), 3.6, "cyan", 0.14)
    m.pool((1.0, 0.5, 0), 3.0, "warm", 0.1)
    return m


def wrench(m, x, y, z, k=1.0, turn=0, surface="galv"):
    m.push((x, y, z), (0, turn, 0))
    m.box((0, 0, 0), (0.045 * k, 0.025, 0.34 * k), surface, 0)
    for s in (-1, 1):
        m.box((s * 0.045 * k, 0, 0.19 * k), (0.035 * k, 0.025, 0.11 * k), surface, 0, turn=(0, s * 14, 0))
    m.box((0, 0, 0.155 * k), (0.11 * k, 0.025, 0.04 * k), surface, 0)
    m.box((0, 0, -0.19 * k), (0.085 * k, 0.025, 0.07 * k), surface, 0)
    m.pop()


def stall_parts():
    """Everything has a peg, and the pegs are a wall. Somebody's arm is being rebuilt on the bench."""
    m = nk.Model("stall_parts", 22)
    # the pegboard wall, built of three mismatched sheets
    for x, w, h, s in ((-0.02, 0.92, 2.55, "wood"), (0.92, 0.96, 2.85, "panels_olive"), (1.94, 1.08, 2.35, "corrugated_blue")):
        m.box((x, 1.2, h / 2), (w, 0.1, h), s, 0.02)
        m.box((x, 1.2, h + 0.02), (w + 0.04, 0.16, 0.05), "rust", 0)
    y = 1.11
    for i in range(5):
        wrench(m, -0.34 + i * 0.16, y, 2.05 - i * 0.02, 1.15 - i * 0.12, m.rng.uniform(-6, 6))
    for x, z, r, s in ((-0.2, 1.4, 0.17, "galv"), (0.22, 1.45, 0.12, "brass")):
        m.cyl((x, y, z), r, 0.025, s, "y", 12)
        m.cyl((x, y - 0.02, z), r * 0.28, 0.03, "black", "y", 8)
        for k in range(8):
            a = k * math.tau / 8
            m.box((x + math.cos(a) * r, y, z + math.sin(a) * r), (0.04, 0.02, 0.04), s, 0, turn=(0, -math.degrees(a), 0))
    for x, z, s in ((0.66, 2.2, "plastic_red"), (1.06, 2.28, "copper"), (1.08, 1.82, "rubber")):
        ring = [(x + math.cos(k * math.tau / 10) * 0.17, y - 0.02, z + math.sin(k * math.tau / 10) * 0.17) for k in range(11)]
        line(m, ring, 0.03, s)
    # a saw, a hammer, a spare hand
    m.prism([(0, 0), (0.55, 0.06), (0.55, 0.2), (0, 0.2)], 0.015, "steel", centre=(1.3, y, 1.55), axis="y")
    m.box((1.24, y, 1.65), (0.14, 0.05, 0.2), "wood", 0.015)
    m.rod((1.72, y, 2.15), (1.72, y, 1.75), 0.022, "wood", 5)
    m.box((1.72, y, 2.17), (0.2, 0.07, 0.09), "gunmetal", 0.01)
    m.box((2.18, y, 1.9), (0.13, 0.06, 0.15), "composite", 0.02)
    for k in range(4):
        m.box((2.135 + k * 0.032, y, 1.76), (0.024, 0.035, 0.14), "composite", 0, turn=(0, (k - 1.5) * 4, 0))
    m.sign("screen_bars", (2.08, y - 0.03, 1.35), width=0.42, power=1.4)
    m.sign("shop_parts", (0.9, 1.08, 2.66), width=1.6, power=1.6)
    # bench, drawers, the arm in the vice
    m.box((1.0, 0.25, 0.92), (2.75, 0.7, 0.09), "wood", 0.02)
    for x in (-0.3, 2.3):
        for yy in (-0.02, 0.52):
            m.box((x, yy, 0.45), (0.09, 0.09, 0.9), "gunmetal", 0)
    m.box((1.85, 0.25, 0.5), (0.85, 0.6, 0.76), "paint_red", 0.025)
    for i in range(4):
        m.box((1.85, -0.06, 0.2 + i * 0.19), (0.76, 0.02, 0.15), "paint_red", 0)
        m.box((1.85, -0.08, 0.23 + i * 0.19), (0.2, 0.02, 0.025), "galv", 0)
    m.box((0.62, 0.2, 1.03), (0.18, 0.22, 0.14), "gunmetal", 0.02)
    m.pipe([(0.62, 0.2, 1.1), (0.55, 0.15, 1.45), (0.86, 0.02, 1.6)], 0.055, "composite", 8)
    m.ball((0.55, 0.15, 1.45), 0.09, "gunmetal", 8, 5)
    m.box((0.95, -0.02, 1.62), (0.14, 0.09, 0.11), "composite", 0.02, turn=(0, -25, 0))
    m.box((0.67, 0.09, 1.54), (0.14, 0.02, 0.03), "glow:cyan*4", 0, turn=(0, -28, -18))
    for i, x in enumerate((-0.2, 0.15, 1.15, 1.42)):
        m.box((x, 0.2, 1.01), (0.26, 0.34, 0.1), ["plastic_blue", "plastic_yellow", "plastic_red", "plastic_black"][i], 0.02, turn=m.rng.uniform(-9, 9))
        for k in range(3):
            m.ball((x + m.rng.uniform(-0.07, 0.07), 0.2 + m.rng.uniform(-0.1, 0.1), 1.07), 0.035, m.rng.choice(["galv", "brass", "copper"]), 5, 3)
    # the work lamp on its own bent arm
    m.pipe([(-0.38, 1.12, 2.5), (-0.3, 0.7, 3.0), (0.3, 0.25, 2.75)], 0.025, "gunmetal", 5)
    m.lathe((0.3, 0.25, 2.55), [(0.2, 0), (0.09, 0.14), (0.04, 0.2)], "paint_green", 8)
    m.cyl((0.3, 0.25, 2.56), 0.14, 0.02, "glow:warm*5", sides=8)
    m.halo((0.3, 0.15, 2.5), 0.8, "warm", 0.3)
    m.pool((0.6, -0.7, 0), 3.2, "warm", 0.22)
    crate(m, (2.2, -0.2, 0), (0.45, 0.4, 0.4), "wood", -12)
    for k in range(4):
        m.rod((2.1 + k * 0.07, -0.2, 0.35), (2.02 + k * 0.11, -0.24, 0.75 + k * 0.05), 0.02, "rust", 4)
    return m


def coat(m, x, y, z, surface, wide=0.44, long=0.78, turn=0):
    m.push((x, y, z), turn)
    m.rod((0, 0, 0.14), (0, 0, 0.02), 0.008, "galv", 3, cap=False)
    m.rod((-wide * 0.4, 0, -0.03), (wide * 0.4, 0, -0.03), 0.018, "wood", 4)
    m.prism([(-wide * 0.55, -long), (wide * 0.55, -long), (wide * 0.36, -0.3), (wide * 0.46, -0.02), (-wide * 0.46, -0.02),
             (-wide * 0.36, -0.3)], 0.09, surface, centre=(0, -0.045, 0), axis="y")
    for s in (-1, 1):
        m.box((s * wide * 0.56, 0, -0.3), (wide * 0.2, 0.08, long * 0.62), surface, 0, turn=(0, -s * 14, 0))
    m.box((0, -0.05, -long * 0.5), (0.02, 0.012, long * 0.86), "black", 0)
    m.box((0, -0.048, -0.07), (wide * 0.4, 0.02, 0.09), "black", 0)
    m.pop()


def stall_cloth():
    """A patched ridge tent full of second-hand coats and one very loud jacket."""
    m = nk.Model("stall_cloth", 23)
    # ridge tent over the back half
    for x in (-0.4, 2.4):
        m.rod((x, 0.95, 0), (x, 0.95, 3.05), 0.04, "galv", 6)
        for y in (0.3, 1.45):
            m.rod((x, y, 0), (x, y, 2.3), 0.03, "galv", 4)
    m.rod((-0.55, 0.95, 3.05), (2.55, 0.95, 3.05), 0.04, "wood", 6)
    cols = ["tarp_orange", "cloth_cream", "tarp_orange", "tarp_blue", "tarp_orange", "cloth_cream"]
    for i, c in enumerate(cols):
        a, b = -0.5 + i * 0.5, i * 0.5
        m.quad((a, 0.3, 2.3), (b, 0.3, 2.3), (b, 0.95, 3.05), (a, 0.95, 3.05), c, True)
        m.quad((a, 0.95, 3.05), (b, 0.95, 3.05), (b, 1.5, 2.3), (a, 1.5, 2.3), c, True)
        m.face([(a, 0.3, 2.3), (a + 0.25, 0.29, 2.08), (b, 0.3, 2.3)], nk.linear("#8a5a30"), ((nk.CLOTH + 0.5) / 16, 0.5))
    m.box((1.55, 0.6, 2.67), (0.4, 0.02, 0.35), "tarp_green", 0, turn=(-41, 0, 0))
    m.sign("shop_general", (1.0, 0.24, 2.42), width=1.5, power=1.4)
    # the rail of coats at the back and the loud one out front
    m.rod((-0.4, 0.95, 1.95), (2.4, 0.95, 1.95), 0.025, "galv", 5)
    coats = ["paint_blue", "cloth_black", "tarp_green", "cloth_red", "paint_grey", "cloth_cream", "cloth_black"]
    for i, c in enumerate(coats):
        coat(m, -0.15 + i * 0.38, 0.95, 1.8, c, long=m.rng.uniform(0.75, 1.05), turn=m.rng.uniform(-18, 18))
    m.rod((2.28, -0.2, 0), (2.28, -0.2, 1.85), 0.025, "gunmetal", 5)
    m.cyl((2.28, -0.2, 0.02), 0.2, 0.04, "gunmetal", sides=8)
    coat(m, 2.22, -0.2, 1.72, "paint_pink", 0.5, 0.8, -10)
    m.box((2.21, -0.27, 1.48), (0.3, 0.012, 0.03), "glow:magenta*2", 0, turn=(0, 0, -10))
    # table of bolts and folded goods
    m.box((0.6, -0.05, 0.72), (1.9, 0.75, 0.07), "wood", 0.015)
    for x in (-0.25, 1.45):
        for y in (-0.35, 0.25):
            m.box((x, y, 0.35), (0.07, 0.07, 0.7), "wood", 0)
    rolls = ["cloth_red", "tarp_blue", "cloth_cream", "paint_teal", "paint_yellow", "paint_purple", "tarp_orange"]
    for i, c in enumerate(rolls[:5]):
        x = -0.18 + i * 0.22
        m.cyl((x, -0.05, 0.86), 0.095, 0.66, c, "y", 8)
        m.cyl((x, -0.385, 0.86), 0.03, 0.02, "wood", "y", 6)
    for i, c in enumerate(rolls[3:]):
        m.box((1.05 + (i % 2) * 0.36, -0.2 + (i // 2) * 0.34, 0.8), (0.32, 0.28, 0.07), c, 0.02, turn=m.rng.uniform(-10, 10))
        m.box((1.05 + (i % 2) * 0.36, -0.2 + (i // 2) * 0.34, 0.87), (0.29, 0.26, 0.06), rolls[i], 0.02, turn=m.rng.uniform(-14, 14))
    for i, c in enumerate(("paint_purple", "cloth_red", "tarp_green")):
        m.rod((-0.42 + i * 0.05, -0.3 + i * 0.15, 0), (-0.3 + i * 0.03, -0.3 + i * 0.15, 1.5 + i * 0.1), 0.07, c, 8)
    lantern(m, (0.25, 0.4, 2.0), "warm", 0.14, 0.3, 0.28)
    lantern(m, (1.75, 0.4, 2.05), "red", 0.11, 0.25, 0.25)
    m.pool((0.8, -0.3, 0), 3.4, "warm", 0.2)
    return m


def greenery(m, x, y, z, w, n, surfaces=("leaf",)):
    """A tray's worth of leaves along x."""
    colour = m.rng.choice(surfaces)
    for i in range(n):
        px = x - w / 2 + w * (i + 0.5) / n + m.rng.uniform(-0.04, 0.04)
        r = m.rng.uniform(0.095, 0.155)
        m.lathe((px, y + m.rng.uniform(-0.04, 0.04), z), [(r * 0.35, 0), (r, r * 0.7), (r * 0.55, r * 1.3), (0, r * 1.5)], colour, 5, turn=m.rng.uniform(0, 72))


def stall_greens():
    """A hoop house's bones round stepped racks of greens under their own lights."""
    m = nk.Model("stall_greens", 24, grime=0.6)
    for x in (-0.4, 1.0, 2.4):
        hoop = [(x, 0.45 - math.cos(a) * 0.93, math.sin(a) * 2.75) for a in (math.pi * k / 10 for k in range(11))]
        line(m, hoop, 0.035, "composite", 5)
    for a in (0.33, 0.5, 0.67):
        y, z = 0.45 - math.cos(math.pi * a) * 0.93, math.sin(math.pi * a) * 2.75
        m.rod((-0.45, y, z), (2.45, y, z), 0.022, "galv", 4)
    # a torn scrap of sheet over one end
    for k0, k1 in ((5, 6), (6, 7), (7, 8)):
        p0 = (0.45 - math.cos(math.pi * k0 / 10) * 0.93, math.sin(math.pi * k0 / 10) * 2.75)
        p1 = (0.45 - math.cos(math.pi * k1 / 10) * 0.93, math.sin(math.pi * k1 / 10) * 2.75)
        m.quad((1.0, p0[0], p0[1]), (2.4, p0[0], p0[1]), (2.4 - 0.2 * (k1 == 8), p1[0], p1[1]), (1.0, p1[0], p1[1]), "tarp_green", True)
    # three stepped racks, the lowest in front
    for i, (y, z) in enumerate(((-0.18, 0.55), (0.42, 1.0), (1.02, 1.45))):
        m.box((1.0, y, z), (2.6, 0.5, 0.12), "gunmetal", 0.02)
        m.box((1.0, y, z + 0.07), (2.45, 0.38, 0.03), "soil", 0)
        for k in range(3):
            greenery(m, 0.17 + k * 0.83, y, z + 0.07, 0.74, 5, [("#86b552",), ("#b4c25c",), ("#5f9460",)][(i + k) % 3])
        m.box((1.0, y - 0.255, z), (2.4, 0.012, 0.035), "glow:green*2.5", 0)
        for x in (-0.25, 2.25):
            m.box((x, y, z / 2), (0.08, 0.3, z), "galv", 0)
    for k in range(14):
        x = -0.02 + m.rng.uniform(0, 2.0)
        m.ball((x, -0.26 + m.rng.uniform(-0.1, 0.1), 0.72), 0.045, m.rng.choice(["plastic_red", "paint_orange", "plastic_yellow"]), 6, 3)
    # the grow tubes under the ridge
    for x in (0.3, 1.7):
        m.box((x, 0.55, 2.38), (1.1, 0.18, 0.08), "composite", 0.02)
        m.box((x, 0.55, 2.33), (1.0, 0.12, 0.025), "glow:green*4", 0)
        m.rod((x, 0.55, 2.42), (x, 0.45, 2.73), 0.008, "black", 3, cap=False)
        m.halo((x, 0.4, 2.25), 1.1, "green", 0.14)
    m.sign("poster_moss", (-0.3, 1.33, 1.95), width=0.55, power=0, housing="wood", depth=0.04)
    drum(m, -0.2, -0.3, "plastic_blue", 0.45, 0.18)
    m.cable((-0.2, -0.3, 0.45), (-0.3, 1.0, 1.5), 0.15, 0.02)
    crate(m, (2.2, -0.35, 0), (0.42, 0.32, 0.28), "wood", 15)
    greenery(m, 2.2, -0.35, 0.28, 0.34, 3)
    m.pool((1.0, -0.4, 0), 3.6, "green", 0.12)
    return m


def scrap_bits(m, x, y, z, r, n, surfaces):
    for _ in range(n):
        px, py = x + m.rng.uniform(-r, r), y + m.rng.uniform(-r, r)
        t = (m.rng.uniform(-40, 40), m.rng.uniform(-40, 40), m.rng.uniform(0, 180))
        m.box((px, py, z + m.rng.uniform(-0.03, 0.08)), (m.rng.uniform(0.08, 0.26), m.rng.uniform(0.04, 0.12), m.rng.uniform(0.03, 0.09)),
              m.rng.choice(surfaces), 0, turn=t)


def stall_scrap():
    """Where scrap turns into money: a beam scale on a tripod, a platform scale, bins sorted by what pays."""
    m = nk.Model("stall_scrap", 25)
    # the beam scale
    for fx, fy in ((-0.4, 0.15), (0.75, 0.15), (0.17, 1.4)):
        m.rod((fx, fy, 0), (0.17, 0.6, 2.9), 0.055, "rust", 6)
    m.rod((0.17, 0.6, 2.9), (0.17, 0.6, 2.45), 0.012, "black", 3, cap=False)
    m.rod((-0.42, 0.45, 2.3), (0.85, 0.45, 2.52), 0.035, "brass", 6)
    m.ball((0.17, 0.45, 2.4), 0.07, "brass", 8, 5)
    for x, z, drop in ((-0.38, 2.31, 1.15), (0.8, 2.51, 1.0)):
        zb = z - drop
        for dx, dy in ((-0.2, -0.12), (0.2, -0.12), (0, 0.2)):
            m.rod((x, 0.45, z), (x + dx, 0.45 + dy, zb), 0.008, "galv", 3, cap=False)
        m.lathe((x, 0.45, zb - 0.07), [(0.18, 0), (0.27, 0.08)], "brass", 10)
        m.cyl((x, 0.45, zb - 0.05), 0.2, 0.02, "brass", sides=10)
    scrap_bits(m, -0.38, 0.45, 1.16, 0.12, 8, ["copper", "brass"])
    for k in range(3):
        m.cyl((0.72 + k * 0.08, 0.45 + 0.04 * (k % 2), 1.5 + k * 0.03), 0.06, 0.1 + k * 0.03, "gunmetal", sides=8)
    # bins, each with its own metal and its own colour
    for x, s, stuff, tag in ((1.25, "paint_blue", ["copper"], "copper"), (2.1, "paint_yellow", ["galv", "steel"], "galv")):
        m.box((x, 1.05, 0.34), (0.74, 0.68, 0.66), s, 0.03, taper=1.08)
        for dx in (-0.36, 0.36):
            m.box((x + dx, 0.7, 0.34), (0.06, 0.05, 0.7), "gunmetal", 0)
        m.box((x, 0.69, 0.42), (0.3, 0.03, 0.22), "paint_white", 0)
        m.box((x, 0.67, 0.42), (0.14, 0.012, 0.09), tag, 0)
        scrap_bits(m, x, 1.05, 0.7, 0.26, 26, stuff)
    m.box((1.68, 0.2, 0.22), (0.72, 0.55, 0.44), "paint_green", 0.03, turn=-7)
    scrap_bits(m, 1.68, 0.2, 0.47, 0.2, 16, ["plastic_black", "plastic_red", "plastic_blue", "composite"])
    # platform scale with its readout on a post
    m.box((0.95, -0.2, 0.06), (0.72, 0.52, 0.12), "gunmetal", 0.02)
    m.box((0.95, -0.2, 0.125), (0.62, 0.42, 0.015), "galv", 0)
    m.cyl((0.95, -0.2, 0.28), 0.17, 0.28, "rust", sides=10)
    m.rod((1.4, -0.2, 0), (1.4, -0.2, 1.25), 0.035, "gunmetal", 5)
    m.box((1.4, -0.2, 1.38), (0.34, 0.14, 0.26), "paint_orange", 0.03)
    m.box((1.4, -0.28, 1.41), (0.26, 0.015, 0.12), "screen:amber*3", 0)
    m.halo((1.4, -0.34, 1.41), 0.5, "amber", 0.25)
    # a price board and a heap that nobody has sorted yet
    m.rod((2.38, 0.25, 0), (2.38, 0.25, 2.0), 0.03, "wood", 4)
    m.sign("ticker_trade", (1.9, 0.25, 2.05), width=1.15, height=0.2, power=1.8)
    m.sign("sticker_union", (2.33, 0.21, 1.6), width=0.22, housing=None, power=0)
    scrap_bits(m, -0.15, -0.2, 0.08, 0.3, 28, ["rust", "gunmetal", "corrugated_rust", "paint_grey"])
    m.cyl((-0.25, -0.15, 0.2), 0.17, 0.12, "rubber", "y", 10)
    lantern(m, (0.17, 0.6, 2.05), "amber", 0.12, 0.35, 0.3)
    m.pool((0.5, 0.0, 0), 3.4, "amber", 0.2)
    return m


def stall_tea():
    """A brass samovar as big as a child, four tiny seats and a red octagon of a roof."""
    m = nk.Model("stall_tea", 26)
    # octagonal parasol roof on one back mast, so the counter stays in view
    m.rod((0.5, 1.2, 0), (0.5, 1.2, 3.0), 0.06, "wood", 8)
    peak, r, zr = (0.5, 0.85, 3.2), 0.95, 2.6
    rim = [(0.5 + math.cos((k + 0.5) * math.tau / 8) * r, 0.85 + math.sin((k + 0.5) * math.tau / 8) * r, zr) for k in range(8)]
    for k in range(8):
        a, b = rim[k], rim[(k + 1) % 8]
        s = "cloth_red" if k % 2 else "paint_red"
        for pts in ([a, b, peak], [b, a, peak]):
            m.face(pts, nk.linear("#8A2F33" if k % 2 else "#6e2226"), ((nk.CLOTH + 0.5) / 16, 0.3))
        m.quad((a[0], a[1], zr - 0.14), (b[0], b[1], zr - 0.14), b, a, "cloth_cream", True)
        m.rod(a, peak, 0.012, "wood", 3, cap=False)
    m.rod((0.5, 1.2, 3.0), peak, 0.04, "wood", 5)
    m.ball((0.5, 0.85, 3.25), 0.07, "brass", 6, 4)
    for k in (4, 5, 6, 7):
        x, y, z = rim[k]
        lantern(m, (x, y, 2.18), "warm" if k % 2 else "amber", 0.1, 0.25, 0.3)
    # counter and samovar
    m.box((0.5, 0.55, 0.45), (1.6, 0.5, 0.9), "wood", 0.03)
    for x in (-0.05, 0.5, 1.05):
        m.box((x, 0.29, 0.45), (0.45, 0.02, 0.62), "paint_red", 0)
    m.box((0.5, 0.5, 0.93), (1.75, 0.68, 0.07), "wood", 0.02)
    m.lathe((0.2, 0.55, 0.96), [(0.2, 0), (0.12, 0.08), (0.27, 0.2), (0.3, 0.55), (0.17, 0.72), (0.2, 0.76), (0.07, 0.85), (0.07, 0.95), (0.11, 0.97), (0, 1.02)], "brass", 12)
    for s in (-1, 1):
        m.pipe([(0.2 + s * 0.28, 0.55, 1.5), (0.2 + s * 0.4, 0.55, 1.4), (0.2 + s * 0.28, 0.55, 1.25)], 0.022, "black", 4)
    m.pipe([(0.2, 0.27, 1.22), (0.2, 0.17, 1.2), (0.2, 0.17, 1.12)], 0.025, "brass", 5)
    m.box((0.2, 0.245, 1.34), (0.09, 0.02, 0.07), "flicker:amber*4", 0)
    m.halo((0.2, 0.2, 2.05), 0.55, "warm", 0.14)
    for k, (x, y) in enumerate(((0.62, 0.3), (0.82, 0.38), (1.02, 0.28), (0.92, 0.6))):
        m.lathe((x, y, 0.97), [(0.035, 0), (0.055, 0.1)], "paint_white" if k % 2 else "paint_teal", 6)
    m.lathe((1.15, 0.62, 0.97), [(0.08, 0), (0.14, 0.09), (0.11, 0.18), (0.04, 0.21), (0, 0.24)], "paint_teal", 10)
    m.rod((1.24, 0.62, 1.06), (1.36, 0.62, 1.17), 0.022, "paint_teal", 5)
    m.sign("shop_tea", (0.5, -0.02, 2.55), width=1.1, power=1.4)
    for x, y, c in ((-0.15, -0.15, "paint_teal"), (0.5, -0.25, "plastic_red"), (1.15, -0.12, "paint_yellow")):
        stool(m, x, y, c, 0.36, 0.15)
    m.box((1.25, 1.25, 0.25), (0.45, 0.4, 0.5), "panels_olive", 0.04)
    for k in range(3):
        m.cyl((1.1 + k * 0.14, 1.22, 0.6), 0.055, 0.2, ["brass", "paint_red", "paint_green"][k], sides=8)
    m.pool((0.5, -0.1, 0), 3.2, "warm", 0.24)
    return m


# -- seats and rest ---------------------------------------------------------------------------------------------------
def bench():
    """A city bench: cast ends, wooden slats, one of them replaced with a road sign."""
    m = nk.Model("bench", 31)
    for x in (-0.3, 1.3):
        m.prism([(-0.3, 0), (-0.2, 0), (-0.14, 0.36), (0.12, 0.36), (0.22, 0), (0.33, 0), (0.24, 0.46), (0.34, 1.0), (0.26, 1.02),
                 (0.15, 0.5), (-0.28, 0.46)], 0.09, "gunmetal", centre=(x - 0.045, 0, 0), axis="x")
    for i, y in enumerate((-0.22, -0.06, 0.1)):
        m.box((0.5, y, 0.49), (1.85, 0.13, 0.05), "#a8825a" if i != 1 else "#7d6247", 0.012, turn=(0, 0, m.rng.uniform(-0.8, 0.8)))
    m.box((0.5, 0.215, 0.72), (1.85, 0.05, 0.14), "#8f6f4e", 0.012, turn=(-12, 0, 0))
    m.box((0.14, 0.255, 0.92), (1.1, 0.05, 0.14), "#a8825a", 0.012, turn=(-12, 0, 0))
    m.box((1.02, 0.25, 0.9), (0.55, 0.035, 0.28), "paint_blue", 0.01, turn=(-12, 6, 0))
    m.sign("way_line", (1.02, 0.225, 0.9), width=0.48, housing=None, power=0, tilt=-12)
    m.lathe((1.08, -0.12, 0.52), [(0.035, 0), (0.05, 0.12)], "paint_white", 6)
    m.box((0.12, -0.08, 0.53), (0.3, 0.22, 0.015), "cloth_cream", 0, turn=24)
    return m


def bench_pipe():
    """A length of main nobody will miss, and a plank."""
    m = nk.Model("bench_pipe", 32)
    m.cyl((0.45, 0.12, 0.2), 0.2, 1.75, "paint_orange", "x", 10)
    for x in (-0.3, 0.55, 1.33):
        m.cyl((x, 0.12, 0.2), 0.225, 0.08, "rust", "x", 10)
    m.cyl((1.34, 0.12, 0.2), 0.13, 0.03, "black", "x", 8)
    for x in (-0.15, 1.0):
        for k in range(3):
            m.box((x, -0.17, 0.065 + k * 0.133), (0.34, 0.24, 0.125), ["brick", "brick_dark", "brick"][k], 0.015, turn=m.rng.uniform(-11, 11))
    m.box((0.45, -0.08, 0.44), (1.85, 0.34, 0.07), "#94744f", 0.015, turn=(0, 0, 3))
    m.box((0.95, -0.08, 0.49), (0.55, 0.3, 0.05), "cloth_red", 0.025, turn=8)
    m.lathe((0.05, -0.12, 0.475), [(0.04, 0), (0.04, 0.13), (0.016, 0.18), (0.016, 0.23)], "#3f7a63", 6)
    for x, z in ((-0.33, 0.035), (-0.2, 0.035)):
        m.cyl((x, -0.4, z), 0.035, 0.11, "paint_red", "x", 6)
    return m


def table_umbrella():
    """A cable-drum table under an umbrella with a lit rim."""
    m = nk.Model("table_umbrella", 33)
    cx, cy = 0.5, 0.5
    m.cyl((cx, cy, 0.04), 0.45, 0.07, "wood", sides=10)
    m.cyl((cx, cy, 0.4), 0.18, 0.66, "rust", sides=8)
    m.cyl((cx, cy, 0.76), 0.58, 0.07, "wood", sides=12)
    m.rod((cx, cy, 0.8), (cx, cy, 2.55), 0.03, "galv", 6)
    r, z, peak = 1.15, 2.2, (cx, cy, 2.6)
    for k in range(10):
        a, b = k * math.tau / 10, (k + 1) * math.tau / 10
        pa = (cx + math.cos(a) * r, cy + math.sin(a) * r, z)
        pb = (cx + math.cos(b) * r, cy + math.sin(b) * r, z)
        col = "#6b2a62" if k % 2 else "#2a5358"
        if k == 7:
            col = "#8b7b57"
        m.face([pa, pb, peak], nk.linear(col), ((nk.CLOTH + 0.5) / 16, 0.4))
        m.face([pb, pa, peak], [c * 0.6 for c in nk.linear(col)], ((nk.CLOTH + 0.5) / 16, 0.4))
        m.rod(pa, pb, 0.022, "glow:magenta*1.6" if k != 3 else "black", 4, cap=False)
        m.rod(pa, peak, 0.01, "galv", 3, cap=False)
        if k % 2 == 0:
            m.halo(((pa[0] + pb[0]) / 2, (pa[1] + pb[1]) / 2 - 0.05, z), 0.6, "magenta", 0.2)
    m.ball((cx, cy, 2.63), 0.05, "glow:magenta*4", 6, 4)
    m.cyl((cx, cy, 2.22), 0.09, 0.05, "glow:warm*4", sides=8)
    for a, c in ((195, "plastic_red"), (340, "plastic_yellow"), (80, "plastic_blue")):
        t = math.radians(a)
        stool(m, cx + math.cos(t) * 0.78, cy + math.sin(t) * 0.78, c, 0.48, 0.18)
    for x, y, c in ((0.3, 0.3, "paint_white"), (0.75, 0.55, "paint_teal")):
        m.lathe((x, y, 0.8), [(0.045, 0), (0.065, 0.11)], c, 6)
    m.lathe((0.5, 0.25, 0.8), [(0.08, 0), (0.14, 0.07)], "paint_white", 8)
    m.cyl((0.5, 0.25, 0.855), 0.12, 0.01, "food", sides=8)
    m.pool((cx, cy - 0.2, 0), 3.4, "magenta", 0.12)
    m.pool((cx, cy, 0.77), 1.2, "warm", 0.18)
    return m


def shrine():
    """A doll's head wired with lights, candles, and what people can spare."""
    m = nk.Model("shrine", 34)
    m.box((0, 0.05, 0.22), (0.86, 0.66, 0.44), "brick_dark", 0.03)
    m.box((0, 0.03, 0.47), (0.94, 0.74, 0.07), "concrete", 0.02)
    # the niche: an old appliance casing on its back wall
    m.box((0, 0.37, 1.0), (0.74, 0.08, 1.0), "tiles_teal", 0.01)
    for x in (-0.39, 0.39):
        m.box((x, 0.2, 0.98), (0.07, 0.4, 0.98), "rust", 0.015)
    for s in (-1, 1):
        m.box((s * 0.24, 0.17, 1.6), (0.56, 0.52, 0.05), "corrugated_rust", 0.01, turn=(0, s * 24, 0))
    # the head
    skin = "#b9a190"
    m.lathe((0, 0.18, 0.86), [(0.07, 0), (0.16, 0.08), (0.19, 0.2), (0.17, 0.31), (0.1, 0.38), (0, 0.4)], skin, 10)
    m.cyl((0, 0.18, 0.72), 0.06, 0.28, "gunmetal", sides=8)
    m.cyl((0, 0.18, 0.55), 0.13, 0.09, "brass", sides=10)
    m.box((-0.07, -0.005, 1.07), (0.06, 0.03, 0.035), "glow:red*5", 0)
    m.box((0.07, -0.005, 1.07), (0.055, 0.03, 0.012), "black", 0)
    m.box((0.01, -0.008, 0.96), (0.08, 0.02, 0.016), "#6b3b38", 0)
    for x, c in ((-0.14, "cyan"), (-0.02, "magenta"), (0.11, "green")):
        line(m, [(x, 0.12, 1.2), (x * 1.6, 0.18, 1.42), (x * 2.4, 0.33, 1.3)], 0.012, "black", 3)
        m.ball((x, 0.09, 1.2), 0.028, "pulse:%s*5" % c, 6, 3)
    m.cable((0.16, 0.22, 1.05), (0.36, 0.3, 0.52), 0.1, 0.012, 2, "copper", 4)
    m.halo((0, -0.02, 1.1), 0.9, "red", 0.14)
    # candles and offerings
    for x, y, h in ((-0.33, -0.2, 0.2), (-0.24, -0.27, 0.11), (-0.3, -0.06, 0.08), (0.34, -0.18, 0.16), (0.25, -0.28, 0.07), (0.33, -0.02, 0.23), (-0.12, -0.23, 0.05)):
        candle(m, x, y, 0.505, h)
    m.lathe((0.02, -0.18, 0.505), [(0.05, 0), (0.13, 0.07)], "brass", 8)
    for i, c in enumerate(("#c98a2e", "#9a3b2c", "#7e8f45")):
        m.ball((-0.03 + i * 0.05, -0.18 + (i % 2) * 0.04, 0.6), 0.038, c, 6, 3)
    m.sign("sticker_eye", (0.22, 0.32, 1.25), width=0.17, housing=None, power=0)
    for i in range(6):
        x = -0.34 + i * 0.136
        m.quad((x, -0.34, 0.36 - 0.03 * (i % 2)), (x + 0.09, -0.34, 0.36 - 0.03 * (i % 2)), (x + 0.09, -0.34, 0.46), (x, -0.34, 0.46),
               ["cloth_red", "cloth_cream", "tarp_orange"][i % 3], True)
    for x in (-0.35, 0.34):
        candle(m, x, -0.38, 0.0, 0.14)
    m.halo((-0.27, -0.36, 0.72), 0.8, "amber", 0.2)
    m.halo((0.3, -0.34, 0.72), 0.8, "amber", 0.2)
    m.pool((0, -0.4, 0), 2.0, "amber", 0.22)
    return m


def planter():
    """A concrete trough of dead stems, and one plant somebody refuses to give up on."""
    m = nk.Model("planter", 35)
    for y in (-0.33, 0.33):
        m.box((0.5, y, 0.28), (1.9, 0.12, 0.56), "concrete", 0.035, turn=(0, 0, 0.6 if y < 0 else 0))
    for x in (-0.39, 1.39):
        m.box((x, 0, 0.28), (0.13, 0.56, 0.56), "concrete", 0.035)
    m.box((0.5, 0, 0.42), (1.7, 0.56, 0.06), "soil", 0)
    m.box((0.15, -0.395, 0.3), (0.4, 0.012, 0.035), "concrete_dark", 0, turn=(0, 52, 0))
    m.box((0.33, -0.395, 0.18), (0.22, 0.012, 0.025), "concrete_dark", 0, turn=(0, -30, 0))
    m.sign("graffiti_2", (0.85, -0.396, 0.3), width=0.55, housing=None, power=0)
    for i in range(9):
        x, y = -0.25 + i * 0.1 + m.rng.uniform(-0.04, 0.04), m.rng.uniform(-0.18, 0.18)
        top = (x + m.rng.uniform(-0.14, 0.14), y + m.rng.uniform(-0.1, 0.1), 0.62 + m.rng.uniform(0, 0.28))
        m.rod((x, y, 0.44), top, 0.012, "leaf_dry", 3)
        m.rod(tuple((a + b) / 2 for a, b in zip((x, y, 0.44), top)), (top[0] + 0.1, top[1], top[2] - 0.02), 0.008, "leaf_dry", 3)
    px = 1.0
    m.rod((px, 0, 0.44), (px - 0.03, 0, 1.02), 0.025, "#4c6a35", 5)
    for i, (z, a) in enumerate(((0.6, 20), (0.72, 160), (0.82, 270), (0.92, 60), (1.02, 200), (1.04, 340))):
        m.push((px - 0.02, 0, z), (0, -22 - i * 4, a))
        m.face([(0, 0, 0), (0.18, -0.13, 0.03), (0.42, 0, 0), (0.18, 0.13, 0.03)], nk.linear("#b9ec6a" if i > 2 else "#80c056"), ((nk.CLOTH + 0.5) / 16, 0.2))
        m.face([(0.18, 0.13, 0.03), (0.42, 0, 0), (0.18, -0.13, 0.03), (0, 0, 0)], nk.linear("#4a7a38"), ((nk.CLOTH + 0.5) / 16, 0.2))
        m.pop()
    m.pipe([(1.33, 0.18, 0.4), (1.38, 0.18, 1.55), (1.05, 0, 1.58)], 0.025, "galv", 5)
    m.lathe((1.0, 0, 1.45), [(0.2, 0), (0.13, 0.09), (0.04, 0.13)], "composite", 8)
    m.cyl((1.0, 0, 1.455), 0.16, 0.015, "glow:violet*4", sides=8)
    m.beam((1.0, 0, 1.45), 0.36, 0.95, "violet", 0.14, 8)
    m.halo((1.0, -0.1, 1.42), 0.75, "violet", 0.25)
    m.pool((1.0, 0, 0.45), 0.8, "violet", 0.3)
    m.cable((1.33, 0.25, 0.9), (1.45, 0.3, 0.02), 0.05, 0.014)
    return m


def fire_barrel():
    """An oil drum with holes punched in it and something burning."""
    m = nk.Model("fire_barrel", 36)
    m.cyl((0, 0, 0.42), 0.32, 0.84, "rust", sides=12, cap=False)
    for z in (0.05, 0.3, 0.58, 0.83):
        m.cyl((0, 0, z), 0.34, 0.045, "rust" if z < 0.7 else "gunmetal", sides=12, cap=False)
    m.lathe((0, 0, 0.86), [(0.29, 0), (0.27, -0.14)], "black", 12)
    m.cyl((0, 0, 0.72), 0.27, 0.01, "flicker:sodium*3", sides=12)
    for a in (-90, -55, -125, 15, 165):
        t = math.radians(a)
        m.box((math.cos(t) * 0.33, math.sin(t) * 0.33, 0.2 if a % 2 else 0.18), (0.03, 0.09, 0.075), "flicker:sodium*4", 0, turn=a)
    for x, y, r, h in ((0, 0, 0.13, 0.55), (-0.14, 0.04, 0.08, 0.34), (0.13, -0.07, 0.09, 0.4), (0.04, 0.13, 0.07, 0.28), (-0.05, -0.13, 0.06, 0.24)):
        flame(m, x, y, 0.72, r, h)
    for x, a in ((-0.1, 35), (0.12, -28)):
        m.rod((x, 0.05, 0.7), (x + a / 120, -0.08, 1.18), 0.035, "black", 4)
    for i in range(7):
        m.box((m.rng.uniform(-0.3, 0.3), m.rng.uniform(-0.25, 0.25), m.rng.uniform(1.25, 2.0)), (0.022, 0.022, 0.022), "flicker:amber*6", 0, turn=(30, 40, 0))
    crate(m, (0.32, 0.34, 0), (0.28, 0.24, 0.18), "wood", 25)
    for k in range(3):
        m.rod((0.22 + k * 0.06, 0.32, 0.17), (0.3 + k * 0.07, 0.3, 0.3 + k * 0.04), 0.022, "wood", 4)
    m.halo((0, -0.3, 1.05), 1.6, "sodium", 0.28)
    m.pool((0, 0, 0), 4.2, "sodium", 0.28)
    m.light((0, 0, 1.3), "sodium", 1.8, 6.0, True)
    return m


def cot():
    """Where somebody sleeps: a frame, a sagging mattress, a blanket and their whole life underneath."""
    m = nk.Model("cot", 37)
    for y in (-0.36, 1.36):
        for x in (-0.36, 0.36):
            m.rod((x, y, 0), (x, y, 0.52 if y < 0 else 0.82), 0.028, "galv", 5)
        m.rod((-0.36, y, 0.5 if y < 0 else 0.8), (0.36, y, 0.5 if y < 0 else 0.8), 0.028, "galv", 5)
    for x in (-0.36, 0.36):
        m.rod((x, -0.36, 0.3), (x, 1.36, 0.3), 0.03, "galv", 5)
    m.box((0, 0.5, 0.36), (0.72, 1.68, 0.13), "cloth_cream", 0.05)
    m.box((0.02, 0.12, 0.445), (0.78, 0.98, 0.07), "tarp_green", 0.03, turn=4)
    m.box((0.38, 0.0, 0.33), (0.04, 0.7, 0.24), "tarp_green", 0.01, turn=(4, -8, 3))
    m.box((-0.02, 0.6, 0.47), (0.76, 0.16, 0.08), "cloth_red", 0.035, turn=-5)
    m.box((-0.02, 1.13, 0.47), (0.5, 0.3, 0.13), "paint_white", 0.06, turn=12)
    crate(m, (-0.08, 0.95, 0), (0.45, 0.36, 0.23), "plastic_red", 8)
    for y in (0.05, 0.3):
        m.box((0.3, y - 0.2, 0.08), (0.15, 0.3, 0.15), "cloth_black", 0.05, turn=m.rng.uniform(-10, 10))
    m.box((0.12, 0.25, 0.5), (0.2, 0.14, 0.025), "plastic_black", 0, turn=28)
    m.box((0.12, 0.25, 0.515), (0.17, 0.11, 0.006), "screen:cyan*3", 0, turn=28)
    m.halo((0.12, 0.2, 0.62), 0.45, "cyan", 0.14)
    lantern(m, (-0.36, 1.36, 0.99), "amber", 0.08, 0.3, 0.0)
    m.sign("poster_tidewell", (0.02, 1.38, 0.66), width=0.3, housing=None, power=0)
    return m


# -- tech -------------------------------------------------------------------------------------------------------------
def terminal():
    """A public terminal: scratched, stickered, still answering."""
    m = nk.Model("terminal", 41)
    m.box((0, 0.08, 0.06), (0.78, 0.62, 0.12), "concrete", 0.03)
    m.box((0, 0.16, 0.6), (0.6, 0.36, 1.0), "paint_teal", 0.04)
    m.box((0, -0.03, 0.98), (0.66, 0.34, 0.09), "gunmetal", 0.025, turn=(14, 0, 0))
    for r in range(3):
        for c in range(5):
            m.box((-0.18 + c * 0.09, -0.13 + r * 0.075, 1.015 + r * 0.019), (0.06, 0.05, 0.02), "plastic_black", 0, turn=(14, 0, 0))
    m.box((0.23, -0.08, 1.03), (0.08, 0.1, 0.03), "glow:amber*3", 0, turn=(14, 0, 0))
    m.box((0, 0.2, 1.42), (0.76, 0.34, 0.7), "paint_teal", 0.05)
    m.sign("screen_boot", (0, 0.035, 1.43), width=0.6, housing="black", depth=0.04, power=1.7)
    m.box((0, 0.09, 1.82), (0.84, 0.54, 0.08), "rust", 0.02, turn=(10, 0, 0))
    m.box((0, -0.1, 1.75), (0.5, 0.05, 0.025), "glow:cyan*3", 0)
    m.sign("sticker_union", (-0.18, -0.025, 0.66), width=0.19, housing=None, power=0)
    m.sign("sticker_no", (0.12, -0.028, 0.45), width=0.14, housing=None, power=0, tilt=4)
    m.sign("graffiti_3", (0.31, 0.16, 0.62), width=0.34, facing="+x", housing=None, power=0)
    m.vent((-0.02, -0.035, 0.24), (0.36, 0.16))
    m.pipe([(-0.24, 0.3, 1.75), (-0.24, 0.42, 2.0), (-0.24, 0.42, 0.12)], 0.028, "gunmetal", 5)
    m.cable((-0.2, 0.36, 1.77), (0.3, 0.45, 0.02), 0.2, 0.016, 2)
    m.rod((0.28, 0.3, 1.82), (0.32, 0.32, 2.35), 0.012, "galv", 4)
    m.ball((0.32, 0.32, 2.37), 0.028, "pulse:red*5", 6, 3)
    m.halo((0, -0.18, 1.43), 1.0, "cyan", 0.1)
    m.pool((0, -0.65, 0), 1.7, "cyan", 0.16)
    return m


def atm():
    """The bank's hole in the wall without the wall: armoured, dented, watched."""
    m = nk.Model("atm", 42)
    m.box((0, 0.06, 0.08), (0.92, 0.72, 0.16), "concrete_dark", 0.03)
    m.box((0, 0.14, 1.1), (0.84, 0.52, 1.9), "panels_dark", 0.05)
    for x in (-0.44, 0.44):
        m.box((x, -0.02, 1.15), (0.1, 0.56, 2.0), "composite", 0.035)
    m.box((0, -0.02, 2.2), (0.98, 0.6, 0.14), "composite", 0.04)
    m.sign("shop_bank", (0, -0.28, 2.42), width=0.94, power=1.5)
    m.sign("screen_bank", (0, -0.13, 1.52), width=0.56, depth=0.05, power=1.7)
    m.box((0, -0.19, 1.06), (0.7, 0.2, 0.07), "steel", 0.02, turn=(12, 0, 0))
    for r in range(3):
        for c in range(3):
            m.box((-0.2 + c * 0.075, -0.24 + r * 0.05, 1.09 + r * 0.011), (0.05, 0.035, 0.02), "galv", 0, turn=(12, 0, 0))
    m.box((0.16, -0.22, 1.1), (0.2, 0.09, 0.025), "black", 0, turn=(12, 0, 0))
    m.box((0.16, -0.265, 1.1), (0.14, 0.012, 0.012), "pulse:green*5", 0, turn=(12, 0, 0))
    m.box((0, -0.135, 0.72), (0.46, 0.04, 0.09), "black", 0)
    m.box((0, -0.16, 0.77), (0.5, 0.05, 0.02), "glow:amber*3", 0)
    for i in range(5):
        m.box((-0.3 + i * 0.15, -0.135, 0.36), (0.075, 0.015, 0.24), "paint_yellow", 0, turn=(0, 30, 0))
    m.box((-0.2, -0.13, 0.62), (0.24, 0.02, 0.18), "rust", 0.008, turn=(0, -9, 0))
    for x, z in ((-0.29, 0.69), (-0.11, 0.55)):
        m.ball((x, -0.14, z), 0.016, "galv", 6, 3)
    m.lathe((0, 0.0, 2.27), [(0.09, 0), (0.08, 0.05), (0.045, 0.09), (0, 0.1)], "glass", 8)
    m.box((0, -0.085, 2.31), (0.025, 0.02, 0.025), "glow:red*5", 0)
    m.sign("graffiti_0", (0.495, 0.14, 1.0), width=0.46, facing="+x", housing=None, power=0)
    m.halo((0, -0.3, 1.5), 1.1, "cyan", 0.1)
    m.pool((0, -0.8, 0), 2.0, "cyan", 0.14)
    return m


def departures():
    """The board for trains that mostly do not come."""
    m = nk.Model("departures", 43)
    for x in (-0.3, 1.3):
        m.box((x, 0.05, 0.08), (0.34, 0.5, 0.16), "concrete", 0.03)
        m.box((x, 0.05, 1.45), (0.12, 0.14, 2.75), "paint_green", 0.02)
        m.bolts((x, -0.02, 0.3), 0.08, 0.14)
    for a, b in (((-0.3, 0.4), (1.3, 1.1)), ((-0.3, 1.1), (1.3, 0.4))):
        m.rod((a[0], 0.07, a[1]), (b[0], 0.07, b[1]), 0.018, "rust", 4)
    m.box((0.5, 0.1, 2.0), (1.86, 0.18, 1.5), "gunmetal", 0.04)
    m.sign("screen_trains", (0.28, -0.02, 2.0), width=1.28, depth=0.05, power=1.7)
    m.box((1.19, -0.005, 2.22), (0.34, 0.03, 0.5), "glass", 0)
    m.box((1.19, -0.025, 2.22), (0.012, 0.008, 0.52), "galv", 0, turn=(0, 38, 0))
    m.box((1.12, -0.025, 2.34), (0.012, 0.008, 0.22), "galv", 0, turn=(0, -50, 0))
    m.sign("poster_union", (1.2, -0.01, 1.62), width=0.34, housing=None, power=0)
    m.sign("way_line", (0.5, -0.01, 2.97), width=1.7, power=1.4)
    m.sign("ticker_line", (0.5, -0.02, 1.16), width=1.75, height=0.16, power=1.9)
    m.box((0.5, 0.02, 3.25), (2.0, 0.4, 0.06), "corrugated", 0.01, turn=(-8, 0, 0))
    m.cyl((-0.3, 0.05, 3.42), 0.14, 0.12, "paint_white", "y", 10)
    m.box((-0.3, -0.015, 3.47), (0.015, 0.008, 0.09), "black", 0)
    m.box((-0.26, -0.015, 3.42), (0.08, 0.008, 0.015), "black", 0)
    m.cable((1.3, 0.15, 2.8), (1.45, 0.3, 0.02), 0.12, 0.02, 2)
    m.pool((0.5, -0.9, 0), 2.6, "amber", 0.14)
    return m


def phone_pod():
    """Half a shell to talk into, lined in something that used to be soft."""
    m = nk.Model("phone_pod", 44)
    m.cyl((0, 0.1, 0.04), 0.34, 0.08, "concrete_dark", sides=10)
    m.rod((0, 0.35, 0), (0, 0.35, 1.2), 0.07, "gunmetal", 6)
    # the shell: staves round the back and sides, open to the front
    n = 9
    for k in range(n):
        a = math.radians(-20 + 220 * (k + 0.5) / n)
        x, y = math.cos(a) * 0.5, math.sin(a) * 0.4 + 0.02
        turn = math.degrees(math.atan2(math.sin(a) / 0.4, math.cos(a) / 0.5)) - 90
        m.box((x, y, 1.58), (0.165, 0.07, 1.3 - 0.18 * (k in (0, n - 1))), "paint_orange", 0.015, turn=turn)
        m.box((x * 0.88, y * 0.88, 1.58), (0.14, 0.04, 1.05), "cloth_black", 0, turn=turn)
        m.box((x * 0.98, y * 0.98, 2.29), (0.19, 0.16, 0.1), "paint_orange", 0.03, turn=turn)
    m.lathe((0, 0.04, 2.33), [(0.5, 0), (0.36, 0.14), (0, 0.2)], "paint_orange", 10)
    m.box((0, 0.32, 1.5), (0.34, 0.1, 0.56), "steel", 0.03)
    m.sign("screen_wave", (0, 0.255, 1.65), width=0.26, depth=0.03, power=1.7)
    for r in range(3):
        for c in range(3):
            m.box((-0.07 + c * 0.07, 0.262, 1.43 - r * 0.06), (0.045, 0.02, 0.04), "composite", 0)
    m.pipe([(-0.21, 0.27, 1.72), (-0.24, 0.22, 1.6), (-0.22, 0.24, 1.45)], 0.035, "plastic_black", 6)
    line(m, sag((-0.22, 0.24, 1.44), (-0.05, 0.3, 1.22), 0.22, 6), 0.012, "black", 3)
    m.cyl((0, 0.1, 2.19), 0.16, 0.035, "glow:warm*4", sides=10)
    m.halo((0, 0.0, 2.0), 0.85, "warm", 0.2)
    m.sign("shop_signal", (0, -0.28, 2.42), width=0.82, power=1.5)
    m.sign("poster_missing", (-0.53, 0.12, 1.5), width=0.3, facing="-x", housing=None, power=0)
    m.pool((0, -0.4, 0), 1.9, "warm", 0.18)
    return m


def charge_post():
    """A charging post with somebody's extra sockets taped on."""
    m = nk.Model("charge_post", 45)
    m.cyl((0, 0, 0.05), 0.26, 0.1, "concrete", sides=8)
    m.box((0, 0, 0.75), (0.3, 0.22, 1.35), "composite", 0.06, taper=0.9)
    m.lathe((0, 0, 1.45), [(0.12, 0), (0.19, 0.08), (0.17, 0.2), (0.07, 0.27), (0, 0.28)], "paint_teal", 10)
    m.cyl((0, 0, 1.47), 0.2, 0.035, "glow:green*3", sides=10, cap=False)
    m.box((0, -0.11, 1.12), (0.16, 0.02, 0.24), "black", 0)
    for i in range(4):
        m.box((0, -0.124, 1.035 + i * 0.055), (0.11, 0.008, 0.035), "glow:green*4" if i < 3 else "gunmetal", 0)
    m.box((0, -0.115, 0.82), (0.11, 0.02, 0.11), "plastic_black", 0)
    m.box((0, -0.13, 0.82), (0.025, 0.02, 0.05), "black", 0)
    m.box((0.21, 0, 0.9), (0.14, 0.16, 0.38), "plastic_yellow", 0.02)
    for i in range(3):
        m.box((0.284, 0, 0.78 + i * 0.11), (0.012, 0.08, 0.06), "black", 0)
    m.box((0.2, 0, 0.92), (0.17, 0.19, 0.05), "rubber", 0)
    line(m, [(0.29, 0, 0.89), (0.42, -0.05, 0.6), (0.36, -0.2, 0.05), (0.1, -0.34, 0.02), (-0.2, -0.26, 0.02)], 0.022, "black")
    line(m, [(0, -0.13, 0.8), (-0.14, -0.24, 0.45), (-0.26, -0.2, 0.62), (-0.22, -0.02, 0.86)], 0.022, "plastic_black")
    m.box((-0.2, 0, 0.9), (0.11, 0.08, 0.14), "plastic_blue", 0.02)
    m.sign("sticker_volt", (0, -0.128, 0.52), width=0.18, housing=None, power=0)
    m.halo((0, -0.2, 1.5), 0.7, "green", 0.2)
    m.pool((0, -0.3, 0), 1.4, "green", 0.14)
    return m


def ad_pillar():
    """The column of posters on posters, with a lit drum of ads on top."""
    m = nk.Model("ad_pillar", 46)
    m.box((0, 0, 0.14), (0.9, 0.9, 0.28), "concrete", 0.05)
    m.box((0, 0, 1.45), (0.68, 0.68, 2.35), "paint_green", 0.035)
    faces = (("-y", 0, -0.345), ("+x", 0.345, 0), ("+y", 0, 0.345), ("-x", -0.345, 0))
    sets = (("poster_concord", "poster_volt"), ("poster_kestrel", "poster_missing"), ("poster_halcyon", "poster_union"), ("poster_tidewell", "poster_moss"))
    for (facing, x, y), (top, low) in zip(faces, sets):
        m.sign(top, (x, y, 1.95), width=0.56, facing=facing, housing=None, power=0.7)
        along = (0.06, 0) if facing in ("-y", "+y") else (0, 0.06)
        m.sign(low, (x * 1.008 + along[0], y * 1.008 + along[1], 1.03), width=0.46, facing=facing, housing=None, power=0, tilt=m.rng.uniform(-3, 3))
    m.box((0, 0, 2.66), (0.84, 0.84, 0.09), "brass", 0.025)
    for (facing, x, y), name in zip(faces, ("ticker_news", "ticker_trade", "ticker_line", "ticker_news")):
        m.sign(name, (x * 1.04, y * 1.04, 2.86), width=0.68, height=0.2, facing=facing, housing=None, power=1.8)
    m.box((0, 0, 2.86), (0.68, 0.68, 0.32), "black", 0)
    m.box((0, 0, 3.06), (0.88, 0.88, 0.09), "brass", 0.025)
    m.lathe((0, 0, 3.1), [(0.5, 0), (0.3, 0.18), (0.08, 0.3), (0.04, 0.46), (0, 0.48)], "paint_green", 4, turn=45)
    m.ball((0, 0, 3.6), 0.06, "glow:amber*4", 6, 4)
    for x in (-0.39, 0.39):
        for y in (-0.39, 0.39):
            m.box((x, y, 2.6), (0.07, 0.07, 0.04), "glow:warm*4", 0)
    m.halo((0, -0.48, 2.5), 1.1, "warm", 0.16)
    m.pool((0, -0.7, 0), 2.4, "warm", 0.18)
    return m


def ad_screen():
    """A framed board on two legs selling charge."""
    m = nk.Model("ad_screen", 47)
    for x in (-0.05, 2.05):
        m.box((x, 0.1, 0.12), (0.44, 0.6, 0.24), "concrete", 0.04)
        m.box((x, 0.12, 1.3), (0.16, 0.18, 2.3), "gunmetal", 0.02)
    m.rod((-0.05, 0.12, 0.4), (2.05, 0.12, 1.9), 0.025, "gunmetal", 4)
    m.sign("board_volt", (1.0, 0.04, 3.1), width=2.85, depth=0.18, power=1.3)
    for z in (2.32, 3.9):
        m.box((1.0, 0.04, z), (3.1, 0.3, 0.1), "paint_yellow", 0.02)
    for x in (-0.5, 2.5):
        m.box((x, 0.04, 3.1), (0.09, 0.26, 1.55), "paint_yellow", 0.02)
    for x in (0.3, 1.7):
        m.rod((x, -0.05, 3.95), (x, -0.45, 4.15), 0.022, "gunmetal", 4)
        m.box((x, -0.48, 4.14), (0.26, 0.14, 0.08), "black", 0.02)
        m.box((x, -0.48, 4.095), (0.2, 0.1, 0.015), "glow:white*4", 0)
        m.halo((x, -0.5, 4.08), 0.6, "white", 0.2)
    m.sign("poster_volt", (0.55, 0.0, 1.45), width=0.55, housing="rust", depth=0.04, power=0)
    m.sign("poster_volt", (1.2, 0.0, 1.45), width=0.55, housing="rust", depth=0.04, power=0, tilt=-3)
    m.junction_box((2.05, -0.02, 1.0))
    m.cable((2.1, 0.1, 0.8), (2.4, 0.35, 0.02), 0.08, 0.02, 2)
    m.pool((1.0, -1.1, 0), 3.8, "amber", 0.2)
    return m


def floodlamp(m, at, up_to, colour="white"):
    """A lamp on a stalk throwing light up at a board."""
    x, y, z = at
    m.rod(up_to, (x, y, z), 0.025, "gunmetal", 4)
    m.box((x, y, z), (0.3, 0.2, 0.14), "black", 0.02, turn=(-30, 0, 0))
    m.box((x, y + 0.02, z + 0.075), (0.22, 0.12, 0.02), "glow:%s*5" % colour, 0, turn=(-30, 0, 0))
    m.halo((x, y - 0.12, z + 0.12), 0.75, colour, 0.28)


def billboard_big():
    """Concord still sells itself from a scaffold as wide as a house."""
    m = nk.Model("billboard_big", 48)
    for x in (0.0, 2.35, 4.65, 7.0):
        m.box((x, 0.1, 0.12), (0.7, 0.9, 0.24), "concrete", 0.05)
        for y in (-0.15, 0.35):
            m.box((x, y, 2.55), (0.13, 0.13, 4.7), "rust", 0)
        for z in (0.6, 2.0, 3.4):
            m.rod((x, -0.15, z), (x, 0.35, z + 1.2), 0.025, "rust", 4)
            m.rod((x, 0.35, z), (x, -0.15, z), 0.025, "rust", 4)
    for a, b in ((0.0, 2.35), (4.65, 7.0)):
        m.rod((a, 0.35, 0.4), (b, 0.35, 4.2), 0.035, "gunmetal", 4)
        m.rod((b, 0.35, 0.4), (a, 0.35, 4.2), 0.035, "gunmetal", 4)
    m.sign("board_concord", (3.5, 0.02, 6.7), width=7.6, depth=0.2, power=1.15)
    for z in (4.68, 8.72):
        m.box((3.5, 0.04, z), (8.0, 0.34, 0.14), "panels_dark", 0.03)
    for x in (-0.38, 7.38):
        m.box((x, 0.04, 6.7), (0.16, 0.32, 4.1), "panels_dark", 0.03)
    # catwalk and its lamps
    m.box((3.5, -0.4, 4.45), (8.0, 0.55, 0.07), "galv", 0.01)
    for i in range(9):
        x = -0.4 + i * 0.975
        m.rod((x, -0.66, 4.48), (x, -0.66, 4.95), 0.018, "galv", 4)
    m.rod((-0.4, -0.66, 4.95), (4.5, -0.66, 4.95), 0.022, "galv", 4)
    m.rod((5.5, -0.66, 4.6), (7.4, -0.66, 4.92), 0.022, "galv", 4)
    for x in (0.9, 2.65, 4.4, 6.15):
        floodlamp(m, (x, -0.95, 4.55), (x, -0.45, 4.42))
    for x in (-0.12, 0.18):
        m.rod((x, -0.3, 0.2), (x, -0.3, 4.45), 0.02, "galv", 4)
    for i in range(12):
        m.rod((-0.12, -0.3, 0.5 + i * 0.34), (0.18, -0.3, 0.5 + i * 0.34), 0.012, "galv", 3)
    m.sign("graffiti_0", (3.5, -0.69, 4.45), width=1.2, height=0.5, housing=None, power=0)
    m.sign("poster_union", (4.65, -0.24, 1.6), width=0.7, housing="rust", depth=0.03, power=0)
    m.cable((7.0, 0.4, 4.6), (7.45, 0.6, 0.02), 0.25, 0.035, 3)
    m.junction_box((2.35, -0.24, 1.4), led="red")
    m.pool((3.5, -1.4, 0), 9.0, "white", 0.07, 3.5)
    return m


def billboard_chrome():
    """One fat mast, a board hung off centre, and a new arm that is bigger than the old one."""
    m = nk.Model("billboard_chrome", 49)
    m.cyl((1.6, 0.15, 0.3), 0.64, 0.6, "concrete", sides=10)
    for z, r in ((0.6, 0.42), (2.8, 0.34)):
        m.cyl((1.6, 0.15, z + 1.1), r, 2.2, "paint_grey", sides=10)
        m.cyl((1.6, 0.15, z), r + 0.09, 0.14, "rust", sides=10)
    m.cyl((1.6, 0.15, 5.35), 0.34, 0.7, "rust", sides=10)
    m.box((3.9, 0.2, 5.5), (6.4, 0.3, 0.34), "gunmetal", 0.05)
    m.rod((1.6, 0.15, 3.3), (5.4, 0.2, 5.35), 0.09, "gunmetal", 6)
    m.sign("board_chrome", (4.0, -0.05, 7.05), width=6.0, depth=0.24, power=1.25)
    for z in (5.5, 8.6):
        m.box((4.0, -0.05, z), (6.3, 0.36, 0.13), "composite", 0.03)
    for x in (0.92, 7.08):
        m.box((x, -0.05, 7.05), (0.13, 0.34, 3.15), "composite", 0.03)
    # the advertised arm, sticking out past the board
    m.pipe([(6.9, 0.05, 6.0), (7.35, -0.35, 7.3), (6.6, -0.5, 8.7)], 0.2, "composite", 8)
    m.ball((7.35, -0.35, 7.3), 0.3, "gunmetal", 8, 5)
    for k, dx in enumerate((-0.32, -0.08, 0.16)):
        m.pipe([(6.6, -0.5, 8.7), (6.35 + dx, -0.55, 9.05 + 0.06 * k), (6.2 + dx * 1.3, -0.62, 8.8)], 0.07, "composite", 6)
    m.box((7.14, -0.42, 6.65), (0.07, 0.05, 0.9), "glow:magenta*4", 0, turn=(0, 18, 0))
    m.halo((7.2, -0.6, 7.3), 1.3, "magenta", 0.22)
    for x in (2.0, 4.0, 6.0):
        floodlamp(m, (x, -0.8, 5.35), (x, -0.1, 5.4), "magenta")
    for i in range(14):
        m.rod((1.95, -0.22, 0.8 + i * 0.33), (2.25, -0.22, 0.8 + i * 0.33), 0.014, "galv", 3)
    for x in (1.95, 2.25):
        m.rod((x, -0.22, 0.6), (x, -0.22, 5.4), 0.02, "galv", 4)
    m.sign("graffiti_2", (1.6, -0.3, 1.6), width=0.8, housing=None, power=0)
    m.sign("hazard", (1.6, -0.49, 0.3), width=0.8, housing=None, power=0)
    m.cable((1.3, 0.4, 5.3), (0.0, 0.3, 0.05), 0.35, 0.035, 3)
    m.box((0, 0.3, 0.3), (0.55, 0.4, 0.6), "paint_grey", 0.04)
    m.box((0, 0.09, 0.45), (0.05, 0.01, 0.05), "pulse:green*4", 0)
    m.pool((4.0, -1.2, 0), 7.0, "magenta", 0.07, 3.0)
    return m


def projector(m, colour):
    """The scarred plinth every hologram stands on. Returns nothing; the light comes out at z = 1.0."""
    cx, cy = 0.5, 0.5
    m.cyl((cx, cy, 0.14), 0.95, 0.28, "concrete", sides=8)
    m.lathe((cx, cy, 0.28), [(0.74, 0), (0.6, 0.45), (0.66, 0.55), (0.56, 0.68)], "panels_dark", 8)
    m.cyl((cx, cy, 0.99), 0.4, 0.06, "black", sides=12)
    m.cyl((cx, cy, 1.025), 0.3, 0.02, "glow:%s*4" % colour, sides=12)
    for k in range(4):
        a = k * math.pi / 2 + math.pi / 4
        x, y = cx + math.cos(a) * 0.56, cy + math.sin(a) * 0.56
        m.rod((x, y, 0.9), (cx + math.cos(a) * 0.4, cy + math.sin(a) * 0.4, 1.22), 0.04, "gunmetal", 5)
        m.ball((cx + math.cos(a) * 0.4, cy + math.sin(a) * 0.4, 1.23), 0.05, "glow:%s*5" % colour, 6, 3)
    for a in (-112, -90, -68):
        t = math.radians(a)
        m.box((cx + math.cos(t) * 0.7, cy + math.sin(t) * 0.7, 0.52), (0.14, 0.02, 0.05), "pulse:%s*3" % colour, 0, turn=a + 90)
    m.box((cx - 0.55, cy - 0.42, 0.62), (0.3, 0.05, 0.28), "rust", 0.01, turn=(10, 14, -50))
    m.sign("sticker_no", (cx + 0.28, cy - 0.69, 0.6), width=0.2, housing=None, power=0, tilt=-16)
    m.cable((cx + 0.6, cy + 0.3, 0.55), (cx + 1.0, cy + 0.6, 0.02), 0.1, 0.035, 3)
    m.beam((cx, cy, 2.3), 0.01, 0.01, colour, 0.0, 6)
    for k in range(10):
        a, b = k * math.tau / 10, (k + 1) * math.tau / 10
        ink = [c * 0.16 for c in nk.linear(nk.LIGHTS[colour])]
        m.face([(cx + math.cos(a) * 0.28, cy + math.sin(a) * 0.28, 1.03), (cx + math.cos(b) * 0.28, cy + math.sin(b) * 0.28, 1.03),
                (cx + math.cos(b) * 0.95, cy + math.sin(b) * 0.95, 2.4), (cx + math.cos(a) * 0.95, cy + math.sin(a) * 0.95, 2.4)],
               ink, None, True, "nk_glow", [(0.5, 0.68), (0.5, 0.68), (0.5, 1.0), (0.5, 1.0)])
    m.halo((cx, cy - 0.45, 1.15), 1.4, colour, 0.3)
    m.pool((cx, cy - 0.4, 0), 3.8, colour, 0.14)


def holo_koi():
    """Two koi as long as a cart, swimming round each other above the street."""
    m = nk.Model("holo_koi", 51)
    projector(m, "sodium")
    for z, w, turn, power in ((3.0, 3.2, "-y", 1.7), (3.0, 3.2, "+x", 1.1), (4.35, 1.6, 45, 1.2)):
        m.sign("holo_koi", (0.5, 0.5, z), width=w, facing=turn, holo=True, power=power)
    m.sign("holo_ring", (0.5, 0.5, 1.75), width=1.5, holo=True, power=0.8)
    return m


def holo_face():
    """A face five metres high that looks at whoever walks by."""
    m = nk.Model("holo_face", 52)
    projector(m, "magenta")
    m.sign("holo_face", (0.5, 0.5, 3.35), width=3.7, holo=True, power=1.7)
    m.sign("holo_face", (0.5, 0.85, 3.35), width=3.7, holo=True, power=0.5)
    for z, w in ((1.55, 1.5), (5.15, 1.1)):
        m.sign("holo_arrow" if z > 3 else "holo_ring", (0.5, 0.45, z), width=w, facing=35, holo=True, power=0.9)
    return m


def holo_lotus():
    """A lotus that opens in three layers over its own lamp."""
    m = nk.Model("holo_lotus", 53)
    projector(m, "cyan")
    for turn in (0, 60, 120):
        m.sign("holo_lotus", (0.5, 0.5, 2.55), width=2.7, facing=turn, holo=True, power=0.9)
    for turn in (30, 120):
        m.sign("holo_lotus", (0.5, 0.5, 3.95), width=1.5, facing=turn, holo=True, power=1.1)
    m.sign("holo_ring", (0.5, 0.5, 4.75), width=0.9, holo=True, power=1.2)
    return m


def notice_board():
    """Work wanted, people missing, rooms to let, three years deep."""
    m = nk.Model("notice_board", 54)
    for x in (-0.3, 1.3):
        m.rod((x, 0.05, 0), (x, 0.05, 2.25), 0.06, "wood", 6)
    m.box((0.5, 0.08, 1.42), (1.82, 0.09, 1.25), "wood", 0.02)
    names = ["poster_missing", "poster_union", "poster_moss", "poster_tidewell", "poster_kestrel", "poster_halcyon"]
    for i, n in enumerate(names):
        m.sign(n, (-0.14 + i * 0.255, 0.022 - (i % 3) * 0.004, 1.42 + (0.14 if i % 2 else -0.16)), width=0.36, housing=None, power=0,
               tilt=m.rng.uniform(-9, 9))
    for i in range(10):
        x, z = m.rng.uniform(-0.3, 1.3), m.rng.uniform(0.9, 1.95)
        m.box((x, 0.004 - i * 0.0006, z), (m.rng.uniform(0.11, 0.2), 0.004, m.rng.uniform(0.09, 0.2)),
              m.rng.choice(["paint_white", "cloth_cream", "paint_yellow", "paint_white"]), 0, turn=(0, m.rng.uniform(-18, 18), 0))
        m.box((x, -0.008, z + 0.05), (0.02, 0.012, 0.02), "plastic_red", 0)
    for s in (-1, 1):
        m.box((0.5 + s * 0.5, 0.04, 2.27), (1.1, 0.42, 0.05), "corrugated_rust", 0.01, turn=(0, s * 13, 0))
    m.box((0.5, -0.1, 2.2), (0.6, 0.07, 0.05), "black", 0)
    m.box((0.5, -0.1, 2.17), (0.52, 0.04, 0.015), "glow:warm*5", 0)
    m.halo((0.5, -0.16, 2.0), 1.3, "warm", 0.14)
    m.quad((0.95, -0.02, 0.58), (1.2, -0.01, 0.62), (1.18, -0.0, 0.86), (0.96, -0.01, 0.84), "cloth_cream", True)
    m.pool((0.5, -0.6, 0), 2.2, "warm", 0.16)
    return m


def camera_pole():
    """Three eyes on a stick. One still follows you."""
    m = nk.Model("camera_pole", 55)
    m.box((0, 0, 0.1), (0.42, 0.42, 0.2), "concrete", 0.04)
    m.rod((0, 0, 0.2), (0, 0, 4.2), 0.065, "galv", 8, top=0.05)
    m.box((0, 0.1, 1.35), (0.28, 0.16, 0.42), "paint_grey", 0.02)
    m.sign("sticker_eye", (0, 0.0, 1.9), width=0.26, housing="paint_yellow", depth=0.03, power=0)
    for z, a, tilt, on in ((4.05, -20, 24, True), (3.75, 115, 30, False), (3.45, -135, 55, False)):
        m.push((0, 0, z), a)
        m.rod((0, 0, 0), (0, -0.3, 0.06), 0.025, "gunmetal", 5)
        m.push((0, -0.45, 0.06), (tilt, 0, 0))
        m.box((0, 0, 0), (0.18, 0.38, 0.16), "composite" if on else "paint_grey", 0.03)
        m.box((0, -0.04, 0.1), (0.21, 0.42, 0.025), "gunmetal", 0)
        m.cyl((0, -0.21, 0), 0.06, 0.06, "black", "y", 8)
        m.box((0, -0.245, 0), (0.035, 0.012, 0.035), "glow:red*6" if on else "glass", 0)
        if on:
            m.halo((0, -0.3, 0), 0.45, "red", 0.35)
        m.pop()
        m.pop()
    m.cable((0.04, 0, 3.4), (0.05, 0.1, 1.55), 0.12, 0.012, 2, "rubber", 6)
    m.cyl((0, 0, 4.25), 0.09, 0.08, "gunmetal", sides=8)
    for k in range(6):
        a = k * math.tau / 6
        m.rod((math.cos(a) * 0.08, math.sin(a) * 0.08, 2.75), (math.cos(a) * 0.3, math.sin(a) * 0.3, 2.55), 0.01, "gunmetal", 3)
    return m


# -- barriers and edges -----------------------------------------------------------------------------------------------
def bollard():
    """Cast iron, hit more than once."""
    m = nk.Model("bollard", 61)
    m.cyl((0, 0, 0.03), 0.2, 0.06, "concrete", sides=8)
    m.lathe((0, 0, 0.05), [(0.13, 0), (0.1, 0.08), (0.095, 0.68), (0.14, 0.74), (0.11, 0.86), (0, 0.9)], "gunmetal", 10, turn=4)
    m.cyl((0, 0, 0.62), 0.103, 0.1, "paint_yellow", sides=10, cap=False)
    m.cyl((0, 0, 0.775), 0.137, 0.035, "glow:amber*1.2", sides=10, cap=False)
    m.cyl((0, 0, 0.5), 0.101, 0.05, "paint_white", sides=10, cap=False)
    return m


def barrier():
    """A road block, striped, dented and dragged into place."""
    m = nk.Model("barrier", 62)
    profile = [(-0.34, 0), (0.34, 0), (0.34, 0.14), (0.15, 0.32), (0.12, 0.94), (-0.12, 0.94), (-0.15, 0.32), (-0.34, 0.14)]
    m.prism(profile, 0.98, "concrete", centre=(-0.46, 0, 0), axis="x")
    m.prism(profile, 0.82, "concrete", centre=(0.57, -0.02, 0), axis="x", turn=2.5)
    m.sign("hazard", (0.02, -0.142, 0.68), width=0.9, height=0.23, housing=None, power=0, tilt=-2)
    m.sign("hazard", (1.0, -0.163, 0.68), width=0.74, height=0.23, housing=None, power=0, tilt=-2)
    m.box((0.9, -0.2, 0.38), (0.22, 0.06, 0.14), "concrete_dark", 0.02, turn=(0, 30, 0))
    m.pipe([(0.45, 0, 0.9), (0.5, 0, 1.06), (0.62, 0, 0.9)], 0.014, "rust", 4)
    m.sign("graffiti_3", (-0.05, -0.152, 0.42), width=0.5, housing=None, power=0)
    m.box((-0.3, 0, 1.0), (0.16, 0.14, 0.12), "paint_yellow", 0.025)
    m.box((-0.3, -0.075, 1.0), (0.09, 0.012, 0.07), "pulse:amber*4", 0)
    m.halo((-0.3, -0.12, 1.0), 0.6, "amber", 0.3)
    return m


def sandbags():
    """Three courses of bags, one split."""
    m = nk.Model("sandbags", 63)
    tones = ["#8a7b59", "#77694c", "#948565", "#6d6a52"]
    for course, (n, x0) in enumerate(((4, -0.22), (3, 0.02), (3, -0.1))):
        for i in range(n):
            x = x0 + i * 0.48
            z = course * 0.2
            if course == 2 and i == 2:
                x, z = x + 0.12, z - 0.02
            blob(m, (x, m.rng.uniform(-0.05, 0.05) + course * 0.02, z), (0.27, 0.2, 0.24), tones[(course + i) % 4], 8, 0.08)
    blob(m, (1.3, -0.3, 0), (0.25, 0.17, 0.18), "#77694c", 8, 0.12)
    m.box((1.08, -0.38, 0.02), (0.26, 0.18, 0.04), "#b0a077", 0.01, turn=20)
    m.rod((0.3, 0, 0.4), (0.42, 0.05, 1.1), 0.02, "rust", 4)
    m.box((0.48, 0.05, 1.0), (0.2, 0.012, 0.13), "cloth_red", 0, turn=(0, 10, 0))
    return m


def mesh_fill(m, x0, x1, z0, z1, y, step, surface="galv", r=0.008):
    """Diamond mesh as thin diagonal wires clipped to a rectangle."""
    w, h = x1 - x0, z1 - z0
    for sign in (1, -1):
        c = step / 2
        while c < w + h:
            a, b = max(0.0, c - h), min(w, c)
            za, zb = c - a, c - b
            if sign > 0:
                m.rod((x0 + a, y, z0 + za), (x0 + b, y, z0 + zb), r, surface, 3, cap=False)
            else:
                m.rod((x1 - a, y, z0 + za), (x1 - b, y, z0 + zb), r, surface, 3, cap=False)
            c += step


def fence_panel():
    """Chain mesh, wire on top, and whatever was wedged into the holes."""
    m = nk.Model("fence_panel", 64)
    y = 0.46
    for x in (-0.47, 0.47):
        m.rod((x, y, 0), (x, y, 2.2), 0.035, "galv", 6)
    for z in (0.12, 2.05):
        m.rod((-0.5, y, z), (0.5, y, z), 0.022, "galv", 4)
    mesh_fill(m, -0.47, 0.47, 0.12, 2.05, y, 0.19)
    m.box((-0.18, 0.43, 0.55), (0.55, 0.035, 0.75), "corrugated_rust", 0.01, turn=(0, -9, 0))
    m.sign("sticker_no", (0.18, 0.425, 1.45), width=0.3, housing="paint_yellow", depth=0.02, power=0, tilt=5)
    coil = [(-0.5 + i / 24, y + math.sin(i * 1.7) * 0.07, 2.17 + math.cos(i * 1.7) * 0.07) for i in range(25)]
    line(m, coil, 0.008, "steel", 3)
    m.quad((0.2, 0.44, 1.75), (0.42, 0.43, 1.82), (0.36, 0.42, 2.12), (0.22, 0.44, 2.08), "plastic_blue", True)
    return m


def scrap_wall():
    """A wall made of everything: roofing, two car doors, a fridge side, mesh on top."""
    m = nk.Model("scrap_wall", 65)
    m.box((-0.24, 0.46, 1.05), (0.52, 0.07, 2.1), "corrugated_rust", 0.01)
    m.box((0.26, 0.45, 1.22), (0.5, 0.07, 2.44), "corrugated_blue", 0.01, turn=(0, 1.5, 0))
    for x, z, s in ((-0.16, 0.56, "paint_red"), (0.18, 1.46, "paint_teal")):
        m.push((x, 0.4, z), (0, -3 if x < 0 else 4, 0))
        m.prism([(-0.3, -0.45), (0.3, -0.45), (0.3, 0.12), (0.12, 0.46), (-0.22, 0.46), (-0.3, 0.12)], 0.07, s, axis="y", centre=(0, -0.035, 0))
        m.prism([(-0.22, 0.12), (0.22, 0.12), (0.09, 0.39), (-0.18, 0.39)], 0.012, "glass", axis="y", centre=(0, -0.047, 0))
        m.box((0.16, -0.055, 0.02), (0.14, 0.03, 0.035), "black", 0)
        m.box((0, -0.04, -0.2), (0.5, 0.012, 0.025), "rust", 0)
        m.pop()
    m.box((0.2, 0.39, 0.45), (0.55, 0.04, 0.8), "paint_white", 0.015, turn=(0, -6, 0))
    m.box((-0.24, 0.4, 1.6), (0.44, 0.04, 0.6), "corrugated_ochre", 0.008, turn=(0, 8, 0))
    m.sign("graffiti_1", (0.2, 0.362, 0.55), width=0.45, housing=None, power=0)
    for x in (-0.47, 0.47):
        m.rod((x, 0.42, 0), (x, 0.44, 3.0), 0.04, "rust", 6)
    mesh_fill(m, -0.47, 0.47, 2.45, 2.95, 0.45, 0.2, "steel", 0.011)
    m.rod((-0.5, 0.44, 2.97), (0.5, 0.44, 2.97), 0.022, "steel", 4)
    for i in range(6):
        x = -0.42 + i * 0.17
        m.rod((x, 0.44, 2.97), (x + m.rng.uniform(-0.05, 0.05), 0.4, 3.13), 0.012, "steel", 3, top=0.001)
    m.cyl((-0.22, 0.4, 2.18), 0.16, 0.1, "rubber", "y", 10)
    return m


def railing():
    """Pipe rail, one upright replaced with timber."""
    m = nk.Model("railing", 66)
    y = 0.46
    m.rod((-0.47, y, 0), (-0.47, y, 1.1), 0.035, "paint_green", 6)
    m.rod((0.0, y, 0), (0.0, y, 1.08), 0.035, "wood", 4)
    m.rod((0.47, y, 0), (0.47, y, 1.1), 0.035, "paint_green", 6)
    m.rod((-0.5, y, 1.1), (0.5, y, 1.1), 0.042, "paint_yellow", 6)
    line(m, [(-0.5, y, 0.62), (-0.2, y, 0.6), (0.05, y - 0.07, 0.5), (0.5, y, 0.62)], 0.024, "paint_green", 5)
    for x in (-0.47, 0.47):
        m.box((x, y, 0.02), (0.1, 0.1, 0.04), "rust", 0)
    m.quad((0.12, y - 0.05, 0.82), (0.34, y - 0.05, 0.8), (0.34, y - 0.02, 1.13), (0.12, y - 0.02, 1.13), "cloth_red", True)
    return m


# -- overhead: blocks nothing -----------------------------------------------------------------------------------------
def anchor(m, x, z, y=0.0):
    m.box((x, y, z), (0.08, 0.3, 0.34), "rust", 0)
    m.cyl((x, y, z + 0.08), 0.05, 0.14, "composite", "x", 6)
    m.cyl((x, y, z - 0.08), 0.05, 0.14, "composite", "x", 6)


def cable_run(m, length, lanterns_at, junk):
    x0, x1 = -0.5, length - 0.5
    mid = (x0 + x1) / 2
    drop = 0.55 + length * 0.04
    for a_z, b_z, d, y, r, s in ((5.05, 5.0, drop, -0.06, 0.045, "rubber"), (4.92, 5.08, drop * 1.25, 0.08, 0.04, "plastic_black"),
                                 (5.12, 4.9, drop * 0.75, 0.02, 0.032, "rubber")):
        line(m, sag((x0, y, a_z), (x1, y, b_z), d, int(length * 1.4)), r, s, 4)
    line(m, sag((x0, 0, 5.0), (mid + 0.5, 0, 5.0 - drop * 1.5), 0.3, 8), 0.022, "copper", 3)
    line(m, sag((mid + 0.5, 0, 5.0 - drop * 1.5), (x1, 0, 4.95), 0.2, 6), 0.022, "copper", 3)
    for x in (x0 + 0.05, x1 - 0.05):
        anchor(m, x, 5.0)

    def low(x):
        t = (x - x0) / (x1 - x0)
        return 5.0 - 4 * drop * 1.2 * t * (1 - t)

    for t, colour in lanterns_at:
        x = x0 + (x1 - x0) * t
        lantern(m, (x, 0.08, low(x) - 0.55), colour, 0.17, 0.25, 0.4)
    for t, what in junk:
        x = x0 + (x1 - x0) * t
        z = low(x)
        if what == "shoes":
            for dx, dz, turn in ((-0.11, -0.5, 25), (0.1, -0.38, -40)):
                m.rod((x, -0.05, z), (x + dx, -0.05, z + dz), 0.008, "cloth_cream", 3, cap=False)
                m.box((x + dx, -0.07, z + dz - 0.05), (0.1, 0.26, 0.09), "paint_white", 0.02, turn=(20, turn, 10))
                m.box((x + dx, -0.07, z + dz - 0.1), (0.11, 0.27, 0.03), "plastic_red", 0, turn=(20, turn, 10))
        elif what == "pennants":
            for k in range(8):
                px = x - 0.9 + k * 0.25
                pz = low(px) - 0.03
                col = ["cloth_red", "tarp_orange", "cloth_cream", "tarp_blue"][k % 4]
                pts = [(px, -0.06, pz), (px + 0.11, -0.06, pz - 0.36), (px + 0.22, -0.06, low(px + 0.22) - 0.03)]
                colour, uv, lit = m.surface(col)
                m.face(pts, colour, uv, lit)
                m.face(pts[::-1], colour, uv, lit)
        elif what == "box":
            m.box((x, 0, z - 0.16), (0.3, 0.22, 0.36), "paint_grey", 0.02)
            m.box((x, -0.115, z - 0.1), (0.05, 0.012, 0.05), "pulse:red*4", 0)


def cables_8():
    """Eight tiles of borrowed power: three bundles, two lanterns, somebody's shoes."""
    m = nk.Model("cables_8", 71, grime=0.0)
    cable_run(m, 8, ((0.3, "warm"), (0.72, "amber")), ((0.5, "shoes"), (0.85, "box")))
    return m


def cables_12():
    """The long span, with feast-day pennants nobody took down."""
    m = nk.Model("cables_12", 72, grime=0.0)
    cable_run(m, 12, ((0.16, "amber"), (0.56, "red"), (0.86, "warm")), ((0.34, "pennants"), (0.7, "shoes"), (0.46, "box")))
    return m


def lanterns_10():
    """Paper lanterns, warm and red, strung across the whole lane."""
    m = nk.Model("lanterns_10", 73, grime=0.0)
    a, b = (-0.5, 0, 4.25), (9.5, 0, 4.25)
    pts = sag(a, b, 0.65, 20)
    line(m, pts, 0.022, "black", 4)
    line(m, sag((-0.5, 0.04, 4.32), (9.5, 0.04, 4.32), 0.45, 14), 0.012, "rubber", 3)
    for x in (-0.45, 9.45):
        anchor(m, x, 4.27)
    for i in range(9):
        t = (i + 0.7) / 9.4
        x, z = -0.5 + 10 * t, 4.25 - 4 * 0.65 * t * (1 - t)
        red = i % 2
        size = 0.17 if red else 0.21
        lantern(m, (x, 0, z - size - 0.18), "red" if red else "warm", size, 0.24, 0.16)
        m.rod((x, 0, z - 2 * size - 0.22), (x, 0, z - 2 * size - 0.44), 0.02, "cloth_red" if red else "cloth_cream", 3, top=0.001)
    for x in (2.0, 5.0, 8.0):
        m.pool((x, 0, 0), 3.6, "amber", 0.1)
    return m


def tarp_6():
    """A patched sail over half the lane: enough to eat under when it rains."""
    m = nk.Model("tarp_6", 74, grime=0.0)
    nx, ny = 6, 5
    x0, x1, y0, y1 = -0.2, 5.2, -0.2, 4.2

    def at(i, j):
        u, v = i / nx, j / ny
        x = x0 + (x1 - x0) * u
        y = y0 + (y1 - y0) * v
        # corners at different heights, edges pulled inward between them, the middle bellying
        z = 3.75 * (1 - u) * (1 - v) + 3.4 * u * (1 - v) + 3.55 * (1 - u) * v + 4.0 * u * v
        z -= 0.55 * math.sin(math.pi * u) * math.sin(math.pi * v) + 0.12 * (math.sin(math.pi * u) + math.sin(math.pi * v))
        x += (0.5 - u) * 0.55 * math.sin(math.pi * v)
        y += (0.5 - v) * 0.55 * math.sin(math.pi * u)
        return (x, y, z + (0.05 if (i + j) % 2 else -0.02))

    patches = {(1, 1): "tarp_blue", (4, 2): "cloth_cream", (2, 3): "tarp_green", (4, 0): "tarp_blue", (0, 3): "cloth_cream"}
    holes = {(3, 1), (5, 4), (1, 4)}
    for i in range(nx):
        for j in range(ny):
            if (i, j) in holes:
                m.face([at(i, j), at(i + 1, j), at(i, j + 1)], nk.linear("#8a5130"), ((nk.CLOTH + 0.5) / 16, 0.6))
                m.face([at(i, j + 1), at(i + 1, j), at(i, j)], nk.linear("#6a3d24"), ((nk.CLOTH + 0.5) / 16, 0.6))
                continue
            m.quad(at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1), patches.get((i, j), "tarp_orange" if j != 2 else "#8d5a33"), True)
    for i in range(nx):
        for j in (0, ny):
            m.rod(at(i, j), at(i + 1, j), 0.022, "cloth_cream", 3, cap=False)
    for j in range(ny):
        for i in (0, nx):
            m.rod(at(i, j), at(i, j + 1), 0.022, "cloth_cream", 3, cap=False)
    for (i, j), end in (((0, 0), (-0.5, -0.5, 4.5)), ((nx, 0), (5.5, -0.5, 4.3)), ((0, ny), (-0.5, 4.5, 4.4)), ((nx, ny), (5.5, 4.5, 4.7))):
        m.rod(at(i, j), end, 0.016, "black", 3)
        m.box(end, (0.14, 0.14, 0.14), "rust", 0, turn=35)
    for i, j, c in ((2, 0, "warm"), (nx - 1, 0, "amber")):
        x, y, z = at(i, j)
        lantern(m, (x, y, z - 0.5), c, 0.15, 0.3, 0.32)
        m.pool((x, y + 0.8, 0), 3.2, c, 0.12)
    return m


def neon_arch():
    """The way into the market, welded from whatever was long enough."""
    m = nk.Model("neon_arch", 75)
    for x, s in ((-0.3, "paint_red"), (6.3, "paint_teal")):
        m.box((x, 0, 0.2), (0.4, 0.6, 0.4), "concrete", 0.05)
        for y in (-0.16, 0.16):
            m.rod((x, y, 0.3), (x, y, 5.0), 0.07, s, 6)
        for k in range(9):
            z = 0.6 + k * 0.5
            m.rod((x, -0.16 if k % 2 else 0.16, z), (x, 0.16 if k % 2 else -0.16, z + 0.5), 0.022, "rust", 4)
    top = [(-0.3, 0, 5.0), (0.8, 0, 5.75), (3.0, 0, 6.15), (5.2, 0, 5.75), (6.3, 0, 5.0)]
    under = [(-0.3, 0, 4.65), (1.2, 0, 4.72), (4.8, 0, 4.72), (6.3, 0, 4.65)]
    m.pipe(top, 0.085, "gunmetal", 7)
    m.pipe(under, 0.06, "gunmetal", 6)
    for a, b in ((0, 1), (1, 1), (2, 2), (3, 2), (4, 3)):
        m.rod(top[a], under[b], 0.035, "rust", 4)
    m.sign("way_market", (3.0, -0.1, 5.3), width=3.5, depth=0.18, power=1.7)
    tube = [(x, -0.13, z + 0.02) for x, _, z in top]
    for a, b in zip(tube, tube[1:]):
        m.rod(a, b, 0.032, "glow:magenta*3", 4)
    m.rod((-0.3, -0.25, 1.4), (-0.3, -0.25, 4.3), 0.028, "glow:cyan*3", 4)
    m.rod((6.3, -0.25, 2.6), (6.3, -0.25, 4.3), 0.028, "glow:cyan*3", 4)
    m.rod((6.3, -0.25, 1.4), (6.3, -0.25, 2.2), 0.028, "black", 4)
    for x in (0.6, 5.4):
        lantern(m, (x, 0, 4.2), "warm", 0.14, 0.3, 0.3)
    m.sign("blade_glyph_b", (6.62, 0, 3.6), height=1.8, power=1.5, back=True)
    m.cable((-0.3, 0.15, 4.9), (-0.45, 0.35, 0.05), 0.1, 0.03, 3)
    m.sign("sticker_union", (-0.3, -0.29, 1.0), width=0.22, housing=None, power=0)
    for y in (-0.5, 0.5):
        m.pool((3.0, y * 1.4, 0), 4.4, "magenta", 0.08)
    return m


def grain_arch():
    """The way into Grainhold: the market's arch, with the co-op's name and colours."""
    m = nk.Model("grain_arch", 75)
    for x, s in ((-0.3, "paint_red"), (6.3, "paint_teal")):
        m.box((x, 0, 0.2), (0.4, 0.6, 0.4), "concrete", 0.05)
        for y in (-0.16, 0.16):
            m.rod((x, y, 0.3), (x, y, 5.0), 0.07, s, 6)
        for k in range(9):
            z = 0.6 + k * 0.5
            m.rod((x, -0.16 if k % 2 else 0.16, z), (x, 0.16 if k % 2 else -0.16, z + 0.5), 0.022, "rust", 4)
    top = [(-0.3, 0, 5.0), (0.8, 0, 5.75), (3.0, 0, 6.15), (5.2, 0, 5.75), (6.3, 0, 5.0)]
    under = [(-0.3, 0, 4.65), (1.2, 0, 4.72), (4.8, 0, 4.72), (6.3, 0, 4.65)]
    m.pipe(top, 0.085, "gunmetal", 7)
    m.pipe(under, 0.06, "gunmetal", 6)
    for a, b in ((0, 1), (1, 1), (2, 2), (3, 2), (4, 3)):
        m.rod(top[a], under[b], 0.035, "rust", 4)
    m.sign("way_grain", (3.0, -0.1, 5.3), width=3.5, depth=0.18, power=1.7)
    tube = [(x, -0.13, z + 0.02) for x, _, z in top]
    for a, b in zip(tube, tube[1:]):
        m.rod(a, b, 0.032, "glow:violet*3", 4)
    m.rod((-0.3, -0.25, 1.4), (-0.3, -0.25, 4.3), 0.028, "glow:cyan*3", 4)
    m.rod((6.3, -0.25, 2.6), (6.3, -0.25, 4.3), 0.028, "glow:cyan*3", 4)
    m.rod((6.3, -0.25, 1.4), (6.3, -0.25, 2.2), 0.028, "black", 4)
    for x in (0.6, 5.4):
        lantern(m, (x, 0, 4.2), "warm", 0.14, 0.3, 0.3)
    m.sign("blade_glyph_b", (6.62, 0, 3.6), height=1.8, power=1.5, back=True)
    m.cable((-0.3, 0.15, 4.9), (-0.45, 0.35, 0.05), 0.1, 0.03, 3)
    m.sign("sticker_union", (-0.3, -0.29, 1.0), width=0.22, housing=None, power=0)
    for y in (-0.5, 0.5):
        m.pool((3.0, y * 1.4, 0), 4.4, "violet", 0.08)
    return m


# -- power ------------------------------------------------------------------------------------------------------------
def power_pole():
    """The settlement's nervous system, spliced by everybody."""
    m = nk.Model("power_pole", 81)
    m.cyl((0, 0, 0.12), 0.3, 0.24, "concrete", sides=8)
    m.rod((0, 0, 0.2), (0.04, 0, 7.0), 0.15, "wood", 8, top=0.1)
    for z, w, t in ((6.75, 1.7, 0), (6.15, 1.3, 4)):
        m.box((0.035, 0, z), (w, 0.1, 0.12), "gunmetal", 0, turn=(0, t, 0))
        for x in (-w / 2 + 0.08, -w / 2 + 0.38, w / 2 - 0.38, w / 2 - 0.08):
            m.cyl((x, 0, z + 0.11), 0.045, 0.11, "composite", sides=6)
            m.cyl((x, 0, z + 0.13), 0.065, 0.03, "composite", sides=6)
    # transformer on its bracket
    m.box((0.4, 0, 5.05), (0.7, 0.3, 0.09), "rust", 0)
    drum(m, 0.45, 0, "paint_grey", 0.78, 0.27, 5.1)
    for x in (0.33, 0.57):
        m.cyl((x, -0.05, 5.96), 0.035, 0.14, "composite", sides=6)
        m.cable((x, -0.05, 6.0), (x * 1.3, 0, 6.2), -0.12, 0.014, 1, "copper", 4)
    m.sign("sticker_volt", (0.45, -0.285, 5.48), width=0.3, housing=None, power=0)
    m.rod((0.02, 0, 4.6), (0.6, 0, 5.02), 0.03, "rust", 4)
    # the tangle
    for i in range(7):
        a = i * 0.9
        x0, y0 = math.cos(a) * 0.14, math.sin(a) * 0.14
        m.cable((x0, y0, 4.4 + (i % 3) * 0.3), (-x0 * 1.4, -y0 * 1.4, 3.5 + (i % 4) * 0.22), 0.3 + 0.05 * i, 0.02, 1, ["rubber", "plastic_black", "copper"][i % 3], 6)
    for x, z in ((-0.77, 6.85), (0.85, 6.85), (-0.6, 6.25), (0.68, 6.2)):
        m.cable((x, 0, z), (x * 0.3, 0.05, 4.3), 0.35, 0.018, 1, "rubber", 6)
    for x, y, z, tw in ((-0.02, -0.17, 1.7, 0), (-0.2, -0.04, 2.25, -70), (0.19, -0.02, 2.1, 80)):
        m.push((x, y, z), tw)
        m.box((0, 0, 0), (0.26, 0.11, 0.34), "paint_grey", 0.02)
        m.box((0, -0.06, 0.05), (0.14, 0.012, 0.09), "screen:green*3", 0)
        m.box((0, -0.06, -0.09), (0.035, 0.012, 0.035), "pulse:amber*4", 0)
        m.pop()
    m.pipe([(0.02, -0.14, 1.52), (0.02, -0.16, 0.6), (0.3, -0.25, 0.05)], 0.035, "galv", 5)
    m.box((0, -0.15, 0.95), (0.26, 0.03, 0.4), "paint_yellow", 0.008)
    m.sign("sticker_volt", (0, -0.172, 0.97), width=0.22, housing=None, power=0)
    m.sign("poster_union", (0.02, -0.17, 2.8), width=0.28, housing=None, power=0)
    for k in range(6):
        m.rod((-0.24 if k % 2 else 0.24, 0, 3.0 + k * 0.28), (0, 0, 3.0 + k * 0.28), 0.014, "galv", 3)
    m.box((-0.25, -0.05, 4.75), (0.26, 0.2, 0.14), "black", 0.02, turn=(-25, 0, -30))
    m.box((-0.3, -0.16, 4.68), (0.2, 0.02, 0.09), "glow:amber*4", 0, turn=(-25, 0, -30))
    m.halo((-0.32, -0.24, 4.64), 0.9, "amber", 0.35)
    m.pool((-0.6, -0.8, 0), 3.4, "amber", 0.2)
    return m


def junction_cabinet():
    """Door hanging open, fuses replaced with whatever conducts."""
    m = nk.Model("junction_cabinet", 82)
    m.box((0, 0.05, 0.08), (0.9, 0.5, 0.16), "concrete", 0.03)
    m.box((0, 0.2, 0.82), (0.8, 0.12, 1.32), "paint_green", 0.02)
    for x in (-0.385, 0.385):
        m.box((x, 0.04, 0.82), (0.05, 0.34, 1.32), "paint_green", 0.012)
    m.box((0, 0.02, 1.5), (0.9, 0.48, 0.07), "paint_green", 0.02, turn=(8, 0, 0))
    m.box((0, 0.02, 0.19), (0.8, 0.36, 0.06), "paint_green", 0)
    m.box((0, 0.13, 0.82), (0.72, 0.02, 1.2), "black", 0)
    for i in range(3):
        z = 1.25 - i * 0.3
        m.box((0, 0.1, z), (0.66, 0.02, 0.035), "galv", 0)
        for k in range(5):
            x = -0.24 + k * 0.12
            m.box((x, 0.07, z - 0.04), (0.075, 0.07, 0.15), "plastic_black" if (i + k) % 4 else "composite", 0)
            m.box((x, 0.03, z - 0.01), (0.022, 0.012, 0.022), "pulse:green*4" if (i * 2 + k) % 5 else "pulse:red*5", 0)
    m.box((0.14, 0.08, 0.38), (0.34, 0.09, 0.18), "brass", 0.01)
    for k, c in enumerate(("plastic_red", "plastic_blue", "plastic_yellow", "rubber", "copper")):
        x = -0.26 + k * 0.11
        line(m, [(x, 0.06, 1.18 - (k % 3) * 0.3), (x + m.rng.uniform(-0.12, 0.2), -0.05, 0.62), (x * 0.5, 0.02, 0.2)], 0.014, c, 3)
    # its two doors, never shut since
    for side, angle in ((-1, -112), (1, -62)):
        m.push((side * 0.4, -0.13, 0.82), angle if side < 0 else -180 - angle)
        m.box((-side * 0.18, 0, 0), (0.36, 0.035, 1.28), "paint_green", 0.01)
        if side < 0:
            m.sign("sticker_volt", (0.18, -0.022, 0.2), width=0.2, housing=None, power=0)
            m.sign("sticker_volt", (0.18, 0.022, 0.2), width=0.2, facing="+y", housing=None, power=0)
        m.pop()
    m.sign("hazard", (0, -0.221, 0.21), width=0.72, height=0.11, housing=None, power=0)
    m.pipe([(0.2, 0.1, 1.5), (0.2, 0.1, 1.8), (0.36, 0.35, 1.8), (0.36, 0.38, 0.0)], 0.035, "galv", 5)
    m.halo((0, -0.1, 1.0), 0.9, "green", 0.12)
    return m


def generator():
    """An amber lump that never quite stops, on skids, drinking."""
    m = nk.Model("generator", 83)
    for y in (-0.26, 0.3):
        m.box((0.5, y, 0.07), (1.9, 0.1, 0.14), "gunmetal", 0.02)
    m.box((0.14, 0.02, 0.55), (0.92, 0.66, 0.82), "paint_yellow", 0.07)
    m.box((0.14, 0.02, 0.99), (0.6, 0.4, 0.08), "gunmetal", 0.025)
    m.vent((-0.02, -0.315, 0.52), (0.42, 0.5), slats=6)
    m.box((0.4, -0.33, 0.68), (0.28, 0.04, 0.3), "panels_dark", 0.01)
    for k, c in enumerate(("glow:green*4", "glow:amber*4", "pulse:red*4")):
        m.box((0.32 + k * 0.08, -0.355, 0.76), (0.035, 0.012, 0.035), c, 0)
    m.cyl((0.4, -0.355, 0.63), 0.065, 0.02, "paint_white", "y", 10)
    m.box((0.415, -0.37, 0.645), (0.008, 0.006, 0.05), "black", 0, turn=(0, 40, 0))
    # engine block, flywheel and chimney
    m.box((1.0, 0.05, 0.42), (0.66, 0.46, 0.52), "gunmetal", 0.05)
    for i in range(4):
        m.box((0.82 + i * 0.12, 0.05, 0.74), (0.07, 0.4, 0.16), "galv", 0.012)
    m.cyl((1.38, 0.05, 0.42), 0.29, 0.1, "rust", "x", 12)
    m.cyl((1.435, 0.05, 0.42), 0.08, 0.06, "brass", "x", 8)
    for a in (20, 80, 140):
        m.box((1.438, 0.05, 0.42), (0.02, 0.5, 0.045), "black", 0, turn=(a, 0, 0))
    m.pipe([(0.9, 0.24, 0.8), (0.9, 0.3, 1.35), (0.72, 0.3, 1.62)], 0.065, "rust", 8)
    m.cyl((0.68, 0.3, 1.68), 0.085, 0.06, "black", sides=8)
    m.cyl((0.14, 0.02, 1.13), 0.16, 0.42, "paint_red", "x", 10)
    m.cyl((0.14, 0.02, 1.31), 0.05, 0.06, "black", sides=6)
    m.sign("sticker_volt", (-0.21, -0.322, 0.84), width=0.17, housing=None, power=0)
    for i, (end, c) in enumerate((((-0.42, -0.34, 0.02), "rubber"), ((-0.3, 0.45, 0.02), "plastic_black"), ((1.45, -0.38, 0.02), "rubber"))):
        line(m, [(-0.33, -0.05 + i * 0.1, 0.4), (-0.46, -0.1 + i * 0.2, 0.15), end], 0.03, c, 4)
    line(m, [(1.45, -0.38, 0.02), (0.7, -0.45, 0.02), (0.1, -0.4, 0.02)], 0.03, "rubber", 4)
    m.halo((0.68, 0.3, 1.85), 0.5, "amber", 0.12)
    m.halo((0.4, -0.45, 0.75), 0.6, "amber", 0.18)
    m.pool((0.5, -0.7, 0), 2.2, "amber", 0.14)
    return m


def battery_wall():
    """Twelve salvaged cells, three kinds, one of them dead."""
    m = nk.Model("battery_wall", 84)
    for x in (-0.42, 0.5, 1.42):
        m.box((x, 0.1, 0.95), (0.07, 0.6, 1.9), "rust", 0.01)
    for z in (0.14, 0.72, 1.3):
        m.box((0.5, 0.1, z), (1.86, 0.62, 0.05), "wood", 0)
        for i in range(4):
            x = -0.18 + i * 0.455
            kind = (i + int(z * 3)) % 3
            col = ["paint_blue", "plastic_black", "paint_grey"][kind]
            h = [0.4, 0.34, 0.44][kind]
            m.box((x, 0.05, z + 0.025 + h / 2), (0.38, 0.44, h), col, 0.035)
            m.box((x, -0.175, z + 0.025 + h * 0.6), (0.27, 0.012, 0.09), ["paint_yellow", "composite", "paint_orange"][kind], 0)
            dead = i == 2 and z == 0.72
            for k in range(3):
                m.box((x - 0.09 + k * 0.065, -0.185, z + 0.025 + h * 0.25), (0.045, 0.012, 0.045), "black" if dead else "glow:green*3", 0)
            for dx, c in ((-0.1, "plastic_red"), (0.1, "black")):
                m.cyl((x + dx, -0.05, z + h + 0.05), 0.028, 0.05, c, sides=6)
            if i < 3:
                m.cable((x + 0.1, -0.08, z + h + 0.07), (x + 0.36, -0.08, z + h + 0.07), -0.06, 0.016, 1, "copper", 4)
    m.box((0.5, 0.1, 1.98), (2.0, 0.74, 0.06), "corrugated_blue", 0.01, turn=(8, 0, 0))
    m.box((1.1, -0.22, 1.75), (0.32, 0.1, 0.2), "panels_dark", 0.02)
    m.box((1.1, -0.28, 1.76), (0.22, 0.012, 0.09), "screen:amber*3", 0)
    for x, c in ((-0.4, "copper"), (-0.35, "rubber"), (1.4, "rubber")):
        m.cable((x, -0.22, 1.7), (x + (0.1 if x > 0 else -0.05), -0.3, 0.02), 0.1, 0.022, 1, c, 6)
    m.sign("hazard", (0.5, -0.215, 0.14), width=1.0, height=0.1, housing=None, power=0)
    m.halo((0.5, -0.4, 0.95), 1.8, "green", 0.08)
    m.pool((0.5, -0.8, 0), 2.0, "green", 0.1)
    return m


# -- clutter ----------------------------------------------------------------------------------------------------------
def crates_a():
    """A stack of cargo, one crate open."""
    m = nk.Model("crates_a", 91)
    crate(m, (-0.02, 0.0, 0), (0.82, 0.72, 0.62), "wood", 4)
    crate(m, (0.92, 0.05, 0), (0.86, 0.76, 0.5), "#6c6a47", -6)
    crate(m, (0.12, 0.04, 0.62), (0.62, 0.56, 0.48), "#7a5b3c", -14)
    m.box((1.1, 0.0, 0.52), (0.5, 0.62, 0.05), "wood", 0.01, turn=(0, 9, 8))
    for k in range(6):
        m.cyl((0.66 + (k % 3) * 0.12, -0.1 + (k // 3) * 0.17, 0.52), 0.055, 0.14, "galv" if k % 2 else "paint_orange", sides=6)
    m.box((0.12, -0.255, 0.86), (0.3, 0.012, 0.18), "paint_white", 0, turn=-14)
    m.sign("sticker_union", (0.0, -0.376, 0.32), width=0.24, facing=4, housing=None, power=0)
    m.box((-0.05, -0.385, 0.5), (0.6, 0.012, 0.07), "paint_red", 0, turn=4)
    return m


def crates_b():
    """Two plastic totes and a case with the corp mark scraped off."""
    m = nk.Model("crates_b", 92)
    for z, c, t in ((0.0, "plastic_blue", 6), (0.3, "plastic_red", -9)):
        m.box((-0.06, 0.03, z + 0.145), (0.64, 0.52, 0.27), c, 0.03, turn=t, taper=1.1)
        m.box((-0.06, 0.03, z + 0.28), (0.74, 0.62, 0.035), c, 0, turn=t)
        m.box((-0.06, -0.26, z + 0.18), (0.22, 0.02, 0.06), "black", 0, turn=t)
    for k in range(3):
        m.ball((-0.2 + k * 0.14, 0.02, 0.62), 0.09, ["brass", "galv", "copper"][k], 6, 3)
    m.box((0.33, -0.22, 0.13), (0.34, 0.3, 0.26), "panels_white", 0.035, turn=22)
    m.box((0.33, -0.22, 0.268), (0.2, 0.05, 0.02), "black", 0, turn=22)
    m.box((0.36, -0.37, 0.15), (0.06, 0.012, 0.05), "pulse:cyan*4", 0, turn=22)
    return m


def pallet(m, z, turn, dx=0.0, wood="#9a7a54"):
    m.push((dx, 0, z), turn)
    for i in range(5):
        m.box((0, -0.36 + i * 0.18, 0.115), (0.9, 0.13, 0.03), wood, 0)
    for x in (-0.4, 0, 0.4):
        m.box((x, 0, 0.055), (0.1, 0.82, 0.09), wood, 0)
    m.pop()


def pallets():
    """Three pallets and one leaning."""
    m = nk.Model("pallets", 93)
    for k, (t, dx) in enumerate(((3, 0), (-7, 0.03), (9, -0.04))):
        pallet(m, k * 0.135, t, dx, ["#8a6b48", "#76593c", "#9a7a54"][k])
    m.push((0.08, -0.4, 0.4), (74, 0, 5))
    pallet(m, -0.06, 0, 0, "#a8875d")
    m.pop()
    m.sign("sticker_union", (0.12, -0.16, 0.44), width=0.2, housing=None, power=0, tilt=-80)
    return m


def drums():
    """Three drums, one leaking something green."""
    m = nk.Model("drums", 94)
    drum(m, -0.18, 0.12, "paint_blue", 0.95, 0.28)
    drum(m, 0.27, 0.04, "rust", 0.82, 0.26, 0, 40)
    m.push((0.02, -0.29, 0.2), (0, 0, -18))
    m.cyl((0, 0, 0), 0.2, 0.55, "paint_yellow", "x", 10)
    for x in (-0.27, 0, 0.27):
        m.cyl((x, 0, 0), 0.213, 0.03, "paint_yellow", "x", 10)
    m.pop()
    m.sign("sticker_no", (-0.18, -0.168, 0.66), width=0.22, housing=None, power=0)
    m.prism([(0, 0), (0.1, -0.09), (0.24, -0.05), (0.2, 0.05), (0.07, 0.07)], 0.012, "glow:green*1.2", centre=(0.24, -0.38, 0))
    m.halo((0.36, -0.42, 0.1), 0.5, "green", 0.2)
    return m


def drum_single():
    """One drum with its lid off, brimming with rainwater and a floating cup."""
    m = nk.Model("drum_single", 95)
    m.cyl((0, 0, 0.44), 0.3, 0.88, "paint_teal", sides=12, cap=False)
    for z in (0.03, 0.3, 0.6, 0.87):
        m.cyl((0, 0, z), 0.317, 0.035, "paint_teal" if z < 0.8 else "rust", sides=12, cap=False)
    m.cyl((0, 0, 0.82), 0.29, 0.01, "#2c4a5a", sides=12)
    m.box((0.05, -0.05, 0.84), (0.09, 0.07, 0.05), "plastic_red", 0, turn=(10, 20, 30))
    m.box((0, -0.308, 0.46), (0.28, 0.01, 0.2), "paint_orange", 0)
    m.sign("sticker_volt", (0, -0.317, 0.46), width=0.16, housing=None, power=0)
    m.cyl((0.4, 0.14, 0.02), 0.29, 0.04, "rust", sides=10, turn=(0, -5, 0))
    m.box((-0.3, 0.42, 0.8), (0.1, 0.1, 1.6), "wood", 0.015)
    m.push((-0.1, 0.22, 1.42), (0, 20, -40))
    m.box((0, 0, 0), (0.8, 0.16, 0.025), "galv", 0)
    for side in (-1, 1):
        m.box((0, side * 0.085, 0.045), (0.8, 0.02, 0.11), "rust", 0)
    m.pop()
    m.rod((-0.3, 0.42, 1.55), (-0.2, 0.3, 1.45), 0.02, "rust", 4)
    m.rod((0.17, -0.0, 1.27), (0.14, -0.02, 0.85), 0.008, "glow:blue*0.8", 3, cap=False)
    return m


def dumpster():
    """Overflowing. Something in there is looking back."""
    m = nk.Model("dumpster", 96)
    m.box((0.5, 0.05, 0.68), (1.76, 0.82, 0.92), "paint_green", 0.05, taper=1.06)
    for x in (-0.2, 0.5, 1.2):
        m.box((x, -0.375, 0.66), (0.09, 0.05, 0.84), "paint_green", 0)
    m.box((0.5, -0.4, 1.12), (1.92, 0.09, 0.09), "rust", 0.015)
    for x in (-0.22, 1.22):
        for y in (-0.25, 0.32):
            m.cyl((x, y, 0.12), 0.11, 0.09, "rubber", "x", 8)
    m.box((1.0, 0.5, 1.45), (0.9, 0.07, 0.75), "plastic_black", 0.02, turn=(-18, 0, 0))
    m.box((0.02, 0.02, 1.27), (0.86, 0.86, 0.06), "plastic_black", 0.02, turn=(0, -13, 0))
    for x, y, z, r, c in ((0.85, 0.1, 0.95, 0.3, "#232a31"), (1.2, -0.08, 0.98, 0.24, "#31402f"), (0.6, -0.12, 0.98, 0.22, "#3a3f46"),
                          (1.05, 0.22, 1.2, 0.2, "#1f2a3a")):
        blob(m, (x, y, z), (r, r * 0.85, r * 1.25), c, 7)
    m.box((0.55, -0.3, 1.25), (0.3, 0.05, 0.22), "#8a6c45", 0, turn=(15, 25, 10))
    m.rod((1.25, -0.1, 1.1), (1.45, -0.35, 1.65), 0.018, "galv", 4)
    # the cat, under the propped lid
    m.ball((0.2, -0.22, 1.16), 0.13, "#101216", 8, 5, 0.95)
    for s in (-1, 1):
        m.lathe((0.2 + s * 0.075, -0.22, 1.25), [(0.045, 0), (0, 0.09)], "#101216", 4)
        m.box((0.2 + s * 0.045, -0.352, 1.19), (0.033, 0.012, 0.022), "glow:green*5", 0)
    m.sign("graffiti_0", (0.15, -0.415, 0.68), width=0.6, housing=None, power=0)
    m.sign("sticker_no", (0.9, -0.412, 0.75), width=0.24, housing=None, power=0)
    blob(m, (1.3, -0.4, 0), (0.2, 0.18, 0.34), "#2a2f36")
    return m


def trash_bags():
    """Bags, split, with last week's noodles."""
    m = nk.Model("trash_bags", 97)
    for x, y, r, h, c in ((-0.14, 0.1, 0.27, 0.6, "#2b323a"), (0.2, -0.02, 0.24, 0.46, "#37463a"), (-0.12, -0.24, 0.19, 0.34, "#313c52"),
                          (0.23, 0.27, 0.17, 0.3, "#4a4850")):
        blob(m, (x, y, 0), (r, r, h), c)
        m.rod((x, y, h * 0.92), (x + 0.05, y - 0.02, h + 0.09), 0.035, c, 4, top=0.07)
    for x, y in ((0.12, -0.32), (0.28, -0.24), (0.02, -0.4)):
        m.box((x, y, 0.025), (0.09, 0.07, 0.05), m.rng.choice(["paint_white", "plastic_red", "cloth_cream"]), 0, turn=(m.rng.uniform(-30, 30), 0, m.rng.uniform(0, 90)))
    m.cyl((0.35, -0.1, 0.035), 0.035, 0.1, "galv", "x", 6)
    return m


def tyre(m, centre, turn=0, r=0.33):
    m.push(centre, turn)
    m.lathe((0, 0, 0), [(r * 0.58, 0), (r * 0.9, 0), (r, 0.05), (r, 0.13), (r * 0.9, 0.18), (r * 0.58, 0.18), (r * 0.52, 0.09), (r * 0.58, 0)], "rubber", 10)
    m.pop()


def tyres():
    """A lean stack with a wheel rim left on top."""
    m = nk.Model("tyres", 98)
    for k, (dx, dy) in enumerate(((0, 0), (0.04, 0.02), (-0.02, 0.05))):
        tyre(m, (-0.08 + dx, 0.06 + dy, k * 0.18), k * 17)
    m.cyl((-0.1, 0.11, 0.57), 0.19, 0.06, "galv", sides=10)
    m.cyl((-0.1, 0.11, 0.61), 0.07, 0.04, "rust", sides=8)
    tyre(m, (0.26, -0.24, 0.29), (68, 0, 32), 0.3)
    m.push((0.26, -0.24, 0.29), (68, 0, 32))
    m.cyl((0, 0, 0.09), 0.17, 0.05, "rust", sides=8)
    m.pop()
    return m


def cable_reel():
    """A drum of good cable somebody is guarding with a padlock."""
    m = nk.Model("cable_reel", 99)
    for y in (-0.26, 0.26):
        m.cyl((0, y, 0.45), 0.45, 0.08, "#9a7850", "y", 14)
        m.cyl((0, y * 1.2, 0.45), 0.09, 0.03, "gunmetal", "y", 8)
        for a in (30, 150, 270):
            t = math.radians(a)
            m.box((math.cos(t) * 0.28, y * 1.16, 0.45 + math.sin(t) * 0.28), (0.05, 0.02, 0.05), "black", 0)
    m.cyl((0, 0, 0.45), 0.29, 0.44, "paint_orange", "y", 14)
    for y in (-0.15, -0.07, 0.01, 0.09, 0.17):
        m.cyl((0, y, 0.45), 0.305, 0.035, "rubber", "y", 14)
    line(m, [(0.24, -0.1, 0.27), (0.42, -0.2, 0.04), (0.3, -0.42, 0.03), (-0.1, -0.42, 0.03), (-0.34, -0.36, 0.1)], 0.03, "rubber")
    m.box((-0.36, -0.36, 0.11), (0.08, 0.06, 0.09), "brass", 0.012)
    for x in (-0.3, 0.3):
        m.box((x, 0, 0.05), (0.12, 0.3, 0.1), "brick", 0.015, turn=(0, 0, x * 40))
    return m


def jerrycan(m, at, surface, turn=0):
    m.push(at, turn)
    m.box((0, 0, 0.23), (0.34, 0.17, 0.46), surface, 0.035)
    m.box((0, -0.09, 0.22), (0.035, 0.012, 0.36), surface, 0, turn=(0, 38, 0))
    m.box((0, -0.09, 0.22), (0.035, 0.012, 0.36), surface, 0, turn=(0, -38, 0))
    for x in (-0.09, 0.03):
        m.box((x, 0, 0.49), (0.035, 0.11, 0.07), surface, 0)
    m.box((-0.03, 0, 0.52), (0.155, 0.11, 0.025), surface, 0)
    m.cyl((0.11, 0, 0.49), 0.035, 0.07, "black", sides=6)
    m.pop()


def jerrycans():
    """Water and fuel, do not mix them up."""
    m = nk.Model("jerrycans", 100)
    jerrycan(m, (-0.2, 0.12, 0), "paint_red", 8)
    jerrycan(m, (0.2, 0.08, 0), "#5c6b45", -12)
    jerrycan(m, (-0.04, -0.14, 0), "plastic_blue", 3)
    m.push((0.18, -0.28, 0.085), (90, 0, 80))
    jerrycan(m, (0, -0.22, 0), "paint_yellow")
    m.pop()
    m.lathe((-0.3, -0.26, 0), [(0.02, 0), (0.03, 0.08), (0.13, 0.17)], "galv", 8)
    return m


def e_waste():
    """A heap of dead screens. One has not noticed."""
    m = nk.Model("e_waste", 101)
    def monitor(x, y, z, w, turn, case, face="glass"):
        m.push((x, y, z), turn)
        m.box((0, 0, 0), (w, w * 0.6, w * 0.75), case, 0.025)
        m.box((0, -w * 0.31, 0), (w * 0.82, 0.015, w * 0.58), face, 0)
        m.pop()
    monitor(-0.18, 0.14, 0.17, 0.46, (0, 0, 14), "plaster")
    monitor(0.24, 0.1, 0.14, 0.38, (0, 6, -28), "paint_grey")
    monitor(0.04, 0.2, 0.46, 0.42, (-12, 9, 6), "plastic_black")
    monitor(-0.22, -0.22, 0.1, 0.3, (-38, 20, 40), "cloth_cream")
    m.push((0.14, -0.14, 0.39), (8, -10, -14))
    m.box((0, 0, 0), (0.44, 0.24, 0.34), "composite", 0.03)
    m.sign("screen_cctv", (0, -0.135, 0.0), width=0.36, housing=None, power=1.8)
    m.pop()
    m.halo((0.14, -0.36, 0.4), 0.8, "cyan", 0.16)
    for k in range(9):
        x, y = m.rng.uniform(-0.38, 0.38), m.rng.uniform(-0.4, 0.05)
        m.box((x, y, 0.02), (m.rng.uniform(0.1, 0.24), m.rng.uniform(0.06, 0.14), 0.025), m.rng.choice(["#2f5a3c", "plastic_black", "paint_grey"]), 0, turn=m.rng.uniform(0, 180))
    for a, b, c in (((-0.3, 0.0, 0.3), (0.38, -0.3, 0.02), "plastic_red"), ((0.0, 0.1, 0.62), (-0.4, -0.35, 0.02), "rubber")):
        m.cable(a, b, 0.12, 0.014, 1, c, 6)
    m.pool((0.15, -0.6, 0), 1.3, "cyan", 0.14)
    return m


def cardboard():
    """Somebody's bedroom, or yesterday's delivery."""
    m = nk.Model("cardboard", 102)
    brown = ["#8f7048", "#7d6140", "#9c7e55"]
    def box3(x, y, z, size, turn, open_=False):
        m.push((x, y, z), turn)
        w, d, h = size
        m.box((0, 0, h / 2), (w, d, h), brown[m.rng.randrange(3)], 0)
        m.box((0, 0, h + 0.002), (w * 0.14, d + 0.004, 0.004), "#b9a57c", 0)
        if open_:
            m.box((0, 0, h + 0.005), (w - 0.05, d - 0.05, 0.004), "black", 0)
            m.box((-w / 2 - 0.08, 0, h + 0.05), (0.2, d, 0.012), brown[2], 0, turn=(0, 32, 0))
            m.box((w / 2 + 0.08, 0, h - 0.03), (0.2, d, 0.012), brown[0], 0, turn=(0, 26, 0))
        m.pop()
    box3(-0.14, 0.14, 0, (0.46, 0.4, 0.36), 9)
    box3(0.27, 0.0, 0, (0.3, 0.32, 0.24), -17, True)
    box3(-0.12, 0.16, 0.36, (0.3, 0.26, 0.22), -8)
    m.box((-0.05, -0.24, 0.012), (0.66, 0.44, 0.014), brown[1], 0, turn=-6)
    m.box((0.1, -0.3, 0.026), (0.3, 0.25, 0.01), brown[2], 0, turn=30)
    m.box((-0.3, -0.18, 0.04), (0.18, 0.24, 0.05), "cloth_black", 0.015, turn=20)
    return m


def food_crates():
    """Produce in the open: red, orange, green."""
    m = nk.Model("food_crates", 103)
    def tray(x, y, z, turn, goods, n=9):
        m.push((x, y, z), turn)
        m.box((0, 0, 0.03), (0.46, 0.38, 0.05), "wood", 0)
        for s in (-1, 1):
            m.box((s * 0.23, 0, 0.11), (0.03, 0.38, 0.2), "wood", 0)
            m.box((0, s * 0.19, 0.1), (0.46, 0.025, 0.09), "wood", 0)
        for k in range(n):
            m.ball((-0.13 + (k % 3) * 0.13 + m.rng.uniform(-0.02, 0.02), -0.1 + (k // 3) * 0.1, 0.17 + m.rng.uniform(-0.01, 0.03)),
                   0.07, goods, 6, 3)
        m.pop()
    crate(m, (-0.18, 0.18, 0), (0.48, 0.4, 0.34), "#6c5a3f", 3)
    tray(-0.18, 0.18, 0.34, 3, "#b5362c")
    tray(0.27, 0.02, 0.0, -12, "#d8862a")
    tray(-0.14, -0.25, 0.0, 9, "#6f9a3c")
    m.box((0.3, -0.33, 0.13), (0.2, 0.012, 0.14), "cloth_cream", 0, turn=(-14, 0, -12))
    m.box((0.3, -0.34, 0.13), (0.12, 0.006, 0.025), "black", 0, turn=(-14, 0, -12))
    for k in range(3):
        m.ball((0.3 + k * 0.05, -0.18 - k * 0.07, 0.04), 0.05, "#d8862a", 6, 3)
    return m


def gas_bottles():
    """Chained to a post, as the law once required."""
    m = nk.Model("gas_bottles", 104)
    for x, y, s, h, r in ((-0.2, 0.08, "paint_red", 1.0, 0.16), (0.15, 0.1, "paint_blue", 1.18, 0.15), (0.02, -0.2, "paint_orange", 0.66, 0.19)):
        m.lathe((x, y, 0), [(r * 0.9, 0), (r, 0.06), (r, h * 0.78), (r * 0.75, h * 0.9), (r * 0.25, h * 0.96), (r * 0.25, h)], s, 10)
        m.cyl((x, y, h + 0.03), 0.04, 0.08, "brass", sides=6)
        m.cyl((x, y, h + 0.08), r * 0.55, 0.035, "gunmetal", sides=8, cap=False)
    m.rod((-0.02, 0.36, 0), (-0.02, 0.36, 1.05), 0.035, "rust", 4)
    line(m, [(-0.02, 0.36, 0.85), (-0.34, 0.12, 0.7), (-0.2, -0.085, 0.68), (0.15, -0.055, 0.72), (0.31, 0.12, 0.7), (-0.02, 0.36, 0.85)], 0.012, "galv", 3)
    line(m, [(0.02, -0.2, 0.76), (0.22, -0.34, 0.7), (0.34, -0.3, 0.3), (0.3, -0.12, 0.02)], 0.018, "rubber")
    m.sign("sticker_no", (0.02, -0.392, 0.36), width=0.17, housing=None, power=0)
    return m


def bike(m, frame, lean):
    """A bicycle welded out of pipe, about the origin, along x."""
    def p(x, z):
        return (x, math.sin(lean) * z, math.cos(lean) * z)
    for x in (-0.52, 0.52):
        ring = [p(x + math.cos(k * math.tau / 12) * 0.32, 0.34 + math.sin(k * math.tau / 12) * 0.32) for k in range(13)]
        line(m, ring, 0.032, "rubber", 4)
        for k in range(3):
            a = k * math.pi / 3 + 0.3
            m.rod(p(x + math.cos(a) * 0.3, 0.34 + math.sin(a) * 0.3), p(x - math.cos(a) * 0.3, 0.34 - math.sin(a) * 0.3), 0.006, "galv", 3, cap=False)
    seat, crank, head = p(-0.2, 0.74), p(-0.06, 0.32), p(0.34, 0.76)
    for a, b in ((p(-0.52, 0.34), seat), (p(-0.52, 0.34), crank), (seat, crank), (seat, head), (crank, head), (head, p(0.52, 0.34)), (head, p(0.3, 0.98))):
        m.rod(a, b, 0.026, frame, 5)
    m.box(p(-0.22, 0.8), (0.22, 0.09, 0.05), "cloth_black", 0.015)
    m.rod(p(0.3, 0.98), p(0.2, 1.02), 0.02, "galv", 4)
    y = p(0.2, 1.02)[1]
    m.rod((0.2, y - 0.18, 1.0), (0.2, y + 0.18, 1.0), 0.018, "rubber", 4)
    m.rod((-0.06, crank[1] - 0.14, crank[2]), (-0.06, crank[1] + 0.14, crank[2]), 0.018, "gunmetal", 4)


def bikes():
    """Two pipe bicycles leaning on each other, one with a delivery box."""
    m = nk.Model("bikes", 105)
    m.push((0.38, -0.2, 0), -4)
    bike(m, "paint_teal", 0.14)
    m.pop()
    m.push((0.62, 0.22, 0), 7)
    bike(m, "paint_orange", -0.14)
    m.box((-0.56, -0.1, 0.84), (0.38, 0.32, 0.3), "plastic_yellow", 0.03)
    m.box((-0.56, -0.265, 0.86), (0.24, 0.012, 0.12), "black", 0)
    m.pop()
    return m


def laundry_line():
    """Four tiles of washing, including one pair of someone's better trousers."""
    m = nk.Model("laundry_line", 106, grime=0.0)
    for x in (-0.42, 3.42):
        m.cyl((x, 0, 0.05), 0.2, 0.1, "concrete", sides=8)
        m.rod((x, 0, 0), (x, 0, 2.35), 0.035, "galv", 6)
        m.rod((x, -0.22, 2.28), (x, 0.22, 2.28), 0.022, "galv", 4)
    for y, drop in ((-0.2, 0.1), (0.2, 0.14)):
        line(m, sag((-0.42, y, 2.28), (3.42, y, 2.28), drop, 12), 0.01, "cloth_cream", 3)

    def z_at(x, drop):
        t = (x + 0.42) / 3.84
        return 2.28 - 4 * drop * t * (1 - t)

    def hang(x, w, h, y, drop, surface):
        z0, z1 = z_at(x, drop), z_at(x + w, drop)
        wave = m.rng.uniform(-0.1, 0.1)
        m.quad((x, y + wave, z0 - h), (x + w, y - wave, z1 - h * 0.92), (x + w, y, z1), (x, y, z0), surface, True)
        for px, pz in ((x + 0.04, z0), (x + w - 0.04, z1)):
            m.box((px, y, pz + 0.01), (0.03, 0.035, 0.08), "wood", 0)

    hang(-0.2, 0.7, 0.95, -0.2, 0.1, "cloth_cream")
    hang(0.75, 0.44, 0.45, -0.2, 0.1, "cloth_red")
    hang(2.55, 0.6, 0.7, -0.2, 0.1, "tarp_blue")
    hang(0.1, 0.5, 0.6, 0.2, 0.14, "tarp_green")
    hang(1.75, 0.95, 1.1, 0.2, 0.14, "#8d5a6f")
    # a shirt and trousers
    x, z = 1.4, z_at(1.6, 0.1)
    m.prism([(0.08, -0.62), (0.44, -0.62), (0.44, -0.2), (0.56, -0.28), (0.66, -0.12), (0.46, 0), (0.06, 0), (-0.14, -0.12), (-0.04, -0.28), (0.08, -0.2)],
            0.02, "paint_teal", centre=(x, -0.21, z), axis="y")
    z = z_at(2.2, 0.1)
    for s in (0, 1):
        m.quad((2.04 + s * 0.2, -0.2, z - 0.95), (2.19 + s * 0.2, -0.2, z - 0.95), (2.22 + s * 0.17, -0.2, z - 0.28), (2.05 + s * 0.17, -0.2, z - 0.28), "cloth_black", True)
    m.quad((2.05, -0.2, z - 0.28), (2.39, -0.2, z - 0.28), (2.39, -0.2, z), (2.05, -0.2, z), "cloth_black", True)
    m.box((3.0, 0.0, 0.14), (0.45, 0.34, 0.26), "plastic_blue", 0.04, turn=14, taper=1.15)
    blob(m, (3.0, 0.0, 0.2), (0.19, 0.15, 0.2), "cloth_cream")
    return m


def manhole_steam():
    """A grate over something warm."""
    m = nk.Model("manhole_steam", 107, grime=0.0)
    m.cyl((0, 0, 0.012), 0.46, 0.024, "concrete_dark", sides=14)
    m.cyl((0, 0, 0.026), 0.38, 0.008, "glow:sodium*0.3", sides=14)
    for k in range(6):
        x = -0.3 + k * 0.12
        w = math.sqrt(max(0.39 ** 2 - x * x, 0.01)) * 2
        m.box((x, 0, 0.042), (0.065, w, 0.024), "gunmetal", 0)
    m.box((0, 0, 0.056), (0.74, 0.05, 0.012), "rust", 0)
    ring = [(math.cos(k * math.tau / 14) * 0.4, math.sin(k * math.tau / 14) * 0.4, 0.045) for k in range(15)]
    line(m, ring, 0.035, "rust")
    for x, y, z, r, p in ((0.02, 0.0, 0.35, 0.7, 0.09), (-0.12, 0.05, 0.75, 0.95, 0.065), (0.08, 0.1, 1.25, 1.2, 0.045)):
        m.halo((x, y, z), r, "warm", p)
    m.pool((0, 0, 0.04), 1.6, "sodium", 0.14)
    return m


def drain():
    """A gutter grate choked with leaves and one bottle cap."""
    m = nk.Model("drain", 108, grime=0.0)
    m.box((0, 0, 0.012), (0.82, 0.52, 0.024), "concrete", 0)
    m.box((0, 0, 0.027), (0.66, 0.36, 0.01), "black", 0)
    for k in range(7):
        m.box((-0.27 + k * 0.09, 0, 0.04), (0.035, 0.36, 0.018), "gunmetal", 0)
    for y in (-0.19, 0.19):
        m.box((0, y, 0.042), (0.7, 0.035, 0.022), "rust", 0)
    for k in range(6):
        x, y = m.rng.uniform(-0.4, -0.05), m.rng.uniform(0.02, 0.24)
        m.face([(x, y, 0.056), (x + 0.09, y - 0.03, 0.056), (x + 0.07, y + 0.06, 0.056)], nk.linear("#7b6a3a"), ((nk.CLOTH + 0.5) / 16, 0.3))
    m.cyl((0.3, -0.21, 0.06), 0.03, 0.012, "paint_red", sides=6)
    return m


def paper_litter():
    """Flyers trodden into the street."""
    m = nk.Model("paper_litter", 109, grime=0.0, ao=False)
    tones = ["#a9a698", "#8f8c80", "#b7a67c", "#a9a698", "#8e5a58", "#5f7f86"]
    for i in range(13):
        x, y = m.rng.uniform(-0.38, 0.38), m.rng.uniform(-0.38, 0.38)
        a, w, h = m.rng.uniform(0, math.tau), m.rng.uniform(0.05, 0.11), m.rng.uniform(0.035, 0.075)
        c, sn = math.cos(a), math.sin(a)
        z = 0.008 + i * 0.001
        lift = m.rng.uniform(0, 0.05) if i % 4 == 0 else 0
        pts = [(x + c * u - sn * v, y + sn * u + c * v, z + (lift if u > 0 and v > 0 else 0)) for u, v in ((-w, -h), (w, -h), (w, h), (-w, h))]
        m.face(pts, nk.linear(tones[i % len(tones)]), ((nk.MATTE + 0.5) / 16, 0.5))
    return m


def weeds():
    """Grass forcing up through a crack."""
    m = nk.Model("weeds", 110, grime=0.0, ao=False)
    tones = ["#56693f", "#6e7a45", "#8a8350", "#45603a"]
    for cx, cy, n in ((-0.12, 0.05, 13), (0.2, -0.16, 9), (0.14, 0.24, 7), (-0.28, -0.24, 5)):
        for i in range(n):
            a = m.rng.uniform(0, math.tau)
            x, y = cx + math.cos(a) * m.rng.uniform(0, 0.08), cy + math.sin(a) * m.rng.uniform(0, 0.08)
            h = m.rng.uniform(0.1, 0.1 + n * 0.02)
            lean = m.rng.uniform(0.04, 0.14)
            tip = (x + math.cos(a) * lean, y + math.sin(a) * lean, h)
            s = (-math.sin(a) * 0.022, math.cos(a) * 0.022)
            pts = [(x - s[0], y - s[1], 0.0), (x + s[0], y + s[1], 0.0), tip]
            colour = nk.linear(tones[(i + n) % 4])
            m.face(pts, colour, ((nk.CLOTH + 0.5) / 16, 0.4))
            if len(m.parts["nk_main"]["f"]) < 72:
                m.face(pts[::-1], colour, ((nk.CLOTH + 0.5) / 16, 0.4))
    return m


#STOP
if __name__ == "__main__":
    nk.run("street", {f.__name__: f for f in (
        street_lamp, noodle_cart, vending, lamp_double, lamp_low, lamp_work, lamp_dead, wall_light,
        stall_fish, stall_parts, stall_cloth, stall_greens, stall_scrap, stall_tea,
        bench, bench_pipe, table_umbrella, shrine, planter, fire_barrel, cot,
        terminal, atm, departures, phone_pod, charge_post, ad_pillar, ad_screen, billboard_big, billboard_chrome,
        holo_koi, holo_face, holo_lotus, notice_board, camera_pole,
        bollard, barrier, sandbags, fence_panel, scrap_wall, railing, cables_8, cables_12, lanterns_10, tarp_6, neon_arch, grain_arch,
        power_pole, junction_cabinet, generator, battery_wall,
        crates_a, crates_b, pallets, drums, drum_single, dumpster, trash_bags, tyres, cable_reel, jerrycans, e_waste, cardboard,
        food_crates, gas_bottles, bikes, laundry_line, manhole_steam, drain, paper_litter, weeds)})
