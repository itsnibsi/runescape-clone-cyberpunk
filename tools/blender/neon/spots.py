"""Gathering spots: what stands or floats at the edge of one. The water itself is a shader (client/scripts/
spot_water.gdshader). One tile, origin in the middle, the water's surface at z 0; keep it low and round the rim, so the
stirred water in the middle stays in view.
"""

import math
import os
import sys

sys.path.insert(0, os.path.dirname(__file__))
import nk  # noqa: E402
import works  # noqa: E402

prop, ring = works.prop, works.ring
BUILDERS = {}


def spot(f):
    def build():
        m = nk.Model(f.__name__, len(f.__name__) * 131 + sum(map(ord, f.__name__)), 0.0)
        f(m)
        return m
    BUILDERS[f.__name__] = build
    return f


def floats(m, points, colour="paint_orange", rope="rubber"):
    """A line with corks on it, lying on the water."""
    for a, b in zip(points, points[1:]):
        m.rod((a[0], a[1], 0.045), (b[0], b[1], 0.045), 0.012, rope, 4)
    for i, (x, y) in enumerate(points):
        m.ball((x, y, 0.07), 0.085, colour if i % 2 == 0 else "paint_white", 8, 5, 0.8)


def reeds(m, at, n=7, tall=0.42, surface="leaf_dry"):
    for i in range(n):
        x = at[0] + m.rng.uniform(-0.13, 0.13)
        y = at[1] + m.rng.uniform(-0.10, 0.10)
        h = tall * m.rng.uniform(0.6, 1.0)
        m.rod((x, y, -0.02), (x + m.rng.uniform(-0.1, 0.1), y + m.rng.uniform(-0.08, 0.08), h), 0.014, surface, 4, 0.002)


def stake(m, at, tall=0.72, rag="cloth_red", lean=0.12):
    """A marker someone pushed into the mud, with a rag on it."""
    top = (at[0] + lean, at[1], tall)
    m.rod((at[0], at[1], -0.05), top, 0.028, "wood", 6)
    m.quad((top[0], top[1], tall - 0.02), (top[0] + 0.36, top[1] + 0.03, tall - 0.08),
           (top[0] + 0.29, top[1], tall - 0.25), (top[0] - 0.02, top[1], tall - 0.23), rag, both=True)


@spot
def canal(m):
    """The canal by the market: somebody's float line, a marker, a bottle and what has drifted against them."""
    floats(m, [(-0.74, 0.14), (-0.58, 0.48), (-0.24, 0.68), (0.16, 0.72), (0.5, 0.56)])
    stake(m, (0.66, 0.42), 1.05, lean=0.08)
    m.cyl((0.71, 0.42, 0.66), 0.07, 0.14, "galv", "z", 8)
    reeds(m, (-0.74, 0.02), 11, 0.6, "leaf")
    reeds(m, (-0.66, -0.4), 6, 0.36)
    m.box((0.68, -0.3, 0.02), (0.6, 0.16, 0.06), "wood", 0, turn=(3, 4, 62))
    m.rod((-0.3, -0.66, 0.05), (-0.08, -0.73, 0.05), 0.065, "#3C6B5A", 8)
    m.rod((-0.08, -0.73, 0.05), (0.02, -0.76, 0.05), 0.028, "paint_red", 6)


@spot
def silt(m):
    """Silt shoal: a mud bar, and a net strung on two sticks to dry over it."""
    for x, y, r in ((-0.55, 0.42, 0.34), (-0.2, 0.62, 0.26), (-0.75, 0.1, 0.2)):
        m.ball((x, y, -0.06), r, "#6B5A43", 10, 5, 0.3)
    for x in (0.2, 0.86):
        m.rod((x, 0.5, -0.05), (x + 0.04, 0.55, 0.85), 0.028, "wood", 6)
    m.cable((0.24, 0.55, 0.82), (0.9, 0.55, 0.82), 0.1, 0.014, 1, "#A08F6A")
    for i in range(8):
        x = 0.26 + i * 0.09
        m.rod((x, 0.55, 0.78), (x - 0.02, 0.5, 0.22), 0.007, "#8F8468", 4)
    for k in range(4):
        z = 0.68 - k * 0.13
        m.rod((0.24, 0.54 - k * 0.012, z), (0.9, 0.54 - k * 0.012, z), 0.007, "#8F8468", 4)
    for i in range(5):
        m.ball((0.28 + i * 0.14, 0.5, 0.2), 0.045, "paint_white", 6, 4)
    reeds(m, (-0.6, 0.45), 8, 0.5)
    reeds(m, (0.7, -0.4), 5, 0.3)


@spot
def cooling(m):
    """Cooling pond: the plant's warm outlet over a concrete lip, and the post that warns of it."""
    for x, turn in ((-0.62, 24), (-0.2, 6), (0.24, -6)):
        m.box((x, 0.66 - abs(x) * 0.12, 0.05), (0.42, 0.2, 0.2), "concrete", 0.03, turn=turn)
    m.cyl((-0.2, 0.72, 0.3), 0.17, 0.4, "rust", "y", 12)
    m.cyl((-0.2, 0.52, 0.3), 0.19, 0.05, "galv", "y", 12)
    m.cyl((-0.2, 0.515, 0.3), 0.13, 0.05, "black", "y", 12)
    m.rod((0.72, 0.3, -0.05), (0.74, 0.3, 0.9), 0.035, "galv", 6)
    m.box((0.74, 0.27, 0.86), (0.34, 0.03, 0.26), "paint_yellow", 0.01)
    m.box((0.74, 0.25, 0.9), (0.05, 0.01, 0.12), "paint_black", 0)
    m.box((0.74, 0.25, 0.8), (0.05, 0.01, 0.05), "paint_black", 0)
    reeds(m, (-0.72, -0.2), 7, 0.45, "leaf")


@spot
def lock(m):
    """Lock pool: the head of the old gate, its chain, and a crab pot lowered off a bollard."""
    for x in (-0.6, -0.36, -0.12, 0.12):
        m.box((x, 0.68, 0.22 + 0.04 * (x > -0.2)), (0.22, 0.16, 0.56), "wood", 0.02)
    m.box((-0.24, 0.62, 0.36), (1.0, 0.07, 0.08), "rust", 0.01)
    m.box((-0.24, 0.62, 0.1), (1.0, 0.07, 0.08), "rust", 0.01)
    m.rod((0.34, 0.68, -0.05), (0.34, 0.68, 0.78), 0.07, "wood", 8)
    m.cable((0.34, 0.66, 0.72), (-0.1, 0.62, 0.52), 0.22, 0.022, 1, "rust")
    m.cyl((0.7, 0.3, 0.16), 0.1, 0.36, "paint_black", "z", 10)
    m.cyl((0.7, 0.3, 0.36), 0.13, 0.07, "paint_yellow", "z", 10)
    # the pot, half out of the water
    for z, r in ((0.0, 0.24), (0.14, 0.2), (0.24, 0.1)):
        ring(m, (0.6, -0.4, z), r, 0.012, "galv", "z", 10, 4)
    for k in range(6):
        a = math.tau * k / 6
        m.rod((0.6 + 0.24 * math.cos(a), -0.4 + 0.24 * math.sin(a), 0.0),
              (0.6 + 0.1 * math.cos(a), -0.4 + 0.1 * math.sin(a), 0.24), 0.01, "galv", 4)
    m.cable((0.6, -0.4, 0.24), (0.7, 0.28, 0.3), 0.1, 0.01, 1, "#A08F6A")


@spot
def underpass(m):
    """Flooded underpass: the road sign still standing in it, the top of a kerb wall and a tyre."""
    for x in (-0.5, 0.2):
        m.rod((x, 0.62, -0.05), (x + 0.07, 0.64, 1.0), 0.035, "galv", 6)
    m.box((-0.1, 0.6, 0.86), (0.98, 0.05, 0.5), "paint_blue", 0.01, turn=(0, 5, 0))
    m.box((-0.2, 0.565, 0.86), (0.4, 0.01, 0.07), "paint_white", 0, turn=(0, 5, 0))
    for side, tilt in ((0.06, 40), (-0.06, -40)):
        m.box((0.02, 0.565, 0.855 + side), (0.2, 0.012, 0.06), "paint_white", 0, turn=(0, tilt, 0))
    m.box((-0.1, 0.57, 0.66), (0.98, 0.01, 0.05), "paint_white", 0, turn=(0, 5, 0))
    for x in (0.56, 0.86):
        m.box((x, 0.34 - (x - 0.56), 0.04), (0.28, 0.2, 0.16), "concrete_dark", 0.03, turn=-35)
    ring(m, (-0.66, -0.3, 0.02), 0.2, 0.07, "rubber", "z", 12, 6)


@spot
def basin(m):
    """Settling basin: the concrete rim round it, a level gauge and the rake left on the edge."""
    for k in range(7):
        a = math.radians(20 + k * 23)
        m.box((0.86 * math.cos(a), 0.86 * math.sin(a), 0.03), (0.16, 0.34, 0.18), "concrete", 0.03,
              turn=math.degrees(a))
    m.box((-0.74, 0.3, 0.4), (0.1, 0.04, 0.9), "paint_white", 0.005)
    for i in range(8):
        m.box((-0.74, 0.275, 0.08 + i * 0.1), (0.1 if i % 2 == 0 else 0.06, 0.01, 0.035), "paint_red", 0)
    m.rod((0.2, 0.86, 0.14), (0.78, -0.12, 0.2), 0.018, "galv", 6)
    m.box((0.8, -0.16, 0.2), (0.24, 0.05, 0.1), "rust", 0, turn=30)
    for x in (-0.3, 0.1):
        m.rod((x, 0.88, 0.1), (x, 0.88, 0.62), 0.022, "galv", 6)
    m.rod((-0.3, 0.88, 0.62), (0.1, 0.88, 0.62), 0.022, "galv", 6)


@spot
def atrium(m):
    """Flooded atrium: a broken marble column, the brass posts of a queue rope, a potted palm gone under."""
    m.cyl((-0.55, 0.5, 0.3), 0.17, 0.66, "panels_white", "z", 12)
    m.cyl((-0.55, 0.5, 0.02), 0.22, 0.1, "composite", "z", 12)
    m.box((-0.55, 0.5, 0.64), (0.28, 0.26, 0.05), "composite", 0.02, turn=(14, 8, 20))
    m.cyl((-0.66, -0.12, 0.03), 0.14, 0.5, "panels_white", "y", 12)
    posts = ((0.2, 0.74), (0.62, 0.48), (0.82, 0.04))
    for x, y in posts:
        m.rod((x, y, -0.04), (x, y, 0.56), 0.028, "brass", 8)
        m.ball((x, y, 0.6), 0.055, "brass", 8, 5)
    for a, b in zip(posts, posts[1:]):
        m.cable((a[0], a[1], 0.54), (b[0], b[1], 0.54), 0.14, 0.024, 1, "cloth_red")
    m.cyl((0.66, -0.55, 0.04), 0.14, 0.16, "brass", "z", 10, top=0.17)
    for i in range(7):
        a = math.tau * i / 7
        m.rod((0.66, -0.55, 0.1), (0.66 + 0.26 * math.cos(a), -0.55 + 0.26 * math.sin(a), 0.3), 0.035, "leaf", 4, 0.004)


@spot
def trench(m):
    """Sunken trench: a float with the sounding line knotted off its end, and nothing else near."""
    m.cyl((0.52, 0.5, 0.06), 0.2, 0.16, "paint_red", "z", 12)
    m.cyl((0.52, 0.5, 0.2), 0.2, 0.14, "paint_white", "z", 12, top=0.08)
    m.rod((0.52, 0.5, 0.26), (0.54, 0.5, 1.05), 0.018, "galv", 6)
    m.quad((0.54, 0.5, 1.04), (0.86, 0.52, 0.96), (0.8, 0.5, 0.82), (0.53, 0.5, 0.84), "paint_orange", both=True)
    m.ball((0.54, 0.5, 1.1), 0.05, "pulse:amber*3", 6, 4)
    for side in (-1, 1):
        m.rod((-0.66, 0.34 + side * 0.14, 0.0), (-0.66, 0.34, 0.5), 0.022, "wood", 6)
    m.cyl((-0.66, 0.34, 0.5), 0.13, 0.22, "#A08F6A", "x", 10)
    for x in (-0.79, -0.53):
        m.cyl((x, 0.34, 0.5), 0.17, 0.025, "wood", "x", 12)
    m.cable((-0.6, 0.34, 0.56), (0.5, 0.5, 0.2), 0.4, 0.009, 1, "#A08F6A")
    for i in range(1, 6):
        t = i / 6
        m.ball((-0.6 + 1.1 * t, 0.34 + 0.16 * t, 0.56 - 0.36 * t - 0.4 * 4 * t * (1 - t)), 0.024,
               "paint_red" if i % 2 else "paint_white", 6, 4)


@spot
def outfall(m):
    """Outfall: the pipe that feeds it, stained under its lip, on a footing of broken concrete."""
    m.box((0, 0.78, 0.16), (0.96, 0.26, 0.36), "concrete_dark", 0.04)
    m.cyl((0, 0.72, 0.5), 0.3, 0.42, "concrete", "y", 14)
    m.cyl((0, 0.5, 0.5), 0.33, 0.07, "concrete_dark", "y", 14)
    m.cyl((0, 0.49, 0.5), 0.23, 0.07, "black", "y", 14)
    m.box((0, 0.46, 0.3), (0.3, 0.05, 0.05), "#56604A", 0)
    # what comes out of it
    for dx, r in ((-0.06, 0.06), (0.04, 0.075)):
        m.rod((dx, 0.46, 0.34), (dx * 1.6, 0.3, 0.02), r, "#7F8A84", 8, r * 1.4)
    for x, y, t in ((-0.66, 0.56, 20), (0.64, 0.62, -30), (0.82, 0.24, 55)):
        m.box((x, y, 0.03), (0.3, 0.22, 0.14), "concrete", 0.03, turn=(8, -6, t))
    reeds(m, (-0.72, 0.1), 7, 0.45, "leaf")


@spot
def tide(m):
    """Tide gate: the foot of the sea grille between two piles, with weed and shell on them."""
    for x in (-0.72, 0.72):
        m.cyl((x, 0.56, 0.5), 0.12, 1.1, "wood", "z", 10)
        m.cyl((x, 0.56, 0.16), 0.135, 0.22, "#5E6B45", "z", 10)
        m.cyl((x, 0.56, 1.07), 0.14, 0.07, "rust", "z", 10)
    for z in (0.24, 0.8):
        m.box((0, 0.6, z), (1.34, 0.08, 0.09), "rust", 0.01)
    for i in range(9):
        x = -0.56 + i * 0.14
        m.rod((x, 0.6, -0.05), (x, 0.6, 0.94 if i != 6 else 0.5), 0.024, "rust", 6)
    for i in range(14):
        x = m.rng.uniform(-0.6, 0.6)
        m.ball((x, 0.56, m.rng.uniform(0.04, 0.3)), m.rng.uniform(0.02, 0.04), "#B9B4A2", 5, 3)
    for x, y in ((-0.66, -0.2), (0.6, -0.42), (0.74, -0.08)):
        for i in range(5):
            m.rod((x, y, 0.0), (x + m.rng.uniform(-0.2, 0.2), y + m.rng.uniform(-0.2, 0.2), 0.03), 0.02, "#4F6B3A", 4, 0.004)


@spot
def eels(m):
    """Eel run: two wicker traps staked in it, mouths upstream."""
    for at, turn in (((-0.5, 0.48, 0.1), 28), ((0.56, 0.34, 0.08), -40)):
        m.push(at, turn)
        for y, r in ((-0.3, 0.14), (-0.1, 0.16), (0.1, 0.13), (0.28, 0.06)):
            ring(m, (0, y, 0), r, 0.016, "#9C7B45", "y", 10, 4)
        for k in range(7):
            a = math.tau * k / 7
            m.pipe([(r * math.cos(a), y, r * math.sin(a)) for y, r in ((-0.3, 0.14), (-0.1, 0.16), (0.1, 0.13), (0.3, 0.05))],
                   0.01, "#8A6B3B", 4, False)
        m.pop()
        m.rod((at[0], at[1], -0.05), (at[0] + 0.06, at[1] + 0.02, 0.66), 0.024, "wood", 6)
    m.cable((-0.44, 0.5, 0.6), (0.62, 0.36, 0.6), 0.2, 0.01, 1, "#A08F6A")
    reeds(m, (-0.7, -0.1), 8, 0.42, "leaf")
    reeds(m, (0.72, -0.34), 5, 0.3)


@spot
def deep(m):
    """Deep water: one tarred post and the float on a line off it."""
    m.rod((-0.62, 0.4, -0.05), (-0.58, 0.4, 0.82), 0.065, "wood", 8)
    m.cyl((-0.585, 0.4, 0.66), 0.08, 0.1, "paint_white", "z", 8)
    m.cable((-0.6, 0.4, 0.5), (0.48, 0.52, 0.08), 0.16, 0.012, 1, "#A08F6A")
    m.ball((0.5, 0.52, 0.09), 0.13, "paint_orange", 10, 6, 0.9)
    m.ball((0.5, 0.52, 0.2), 0.05, "paint_white", 6, 4)
    ring(m, (0.5, 0.52, 0.05), 0.14, 0.018, "rubber", "z", 10, 4)


if __name__ == "__main__":
    nk.run("spots", BUILDERS)
