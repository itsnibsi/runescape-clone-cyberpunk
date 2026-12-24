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


if __name__ == "__main__":
    nk.run("spots", BUILDERS)
