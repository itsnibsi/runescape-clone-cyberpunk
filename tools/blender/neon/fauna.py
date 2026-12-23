"""Fauna kit: the small lives of the client's ambient wildlife (`client/scripts/wildlife.gd`). Looks only.

Chunky and a little large, so they read from a camera 14 to 24 m up. Head to -Y, feet at z = 0, wings modelled spread.
Each vertex says what it is in its UV, for `client/wildlife/creature.gdshader` to move it: x = 0 body, 1 wing, 2 head,
3 leg; y = how far out along a wing, or which half of the walking step a leg takes (0 or 1).

    blender -b --python tools/blender/neon/fauna.py -- [name ...]
"""

import math
import os
import sys

sys.path.insert(0, os.path.dirname(__file__))
import nk  # noqa: E402
from mathutils import Vector  # noqa: E402

BODY, WING, HEAD, LEG = 0, 1, 2, 3
TAU = math.tau


class Animal(nk.Model):
    def mark(self, kind, start, weight=None):
        """Says what every corner added since `start` is."""
        part = self._part("nk_main")
        for i in range(start, len(part["u"])):
            part["u"][i] = (float(kind), float(weight(part["v"][i])) if callable(weight) else float(weight or 0.0))

    def here(self):
        return len(self._part("nk_main")["u"])

    def hull(self, rings, colour, sides=6, kind=BODY, belly=None, weight=None):
        """A skin over ellipses `(y, z, half width, half height)` from head to tail, flat shaded."""
        start = self.here()
        ink = self.surface(colour)[0]
        low = self.surface(belly)[0] if belly else ink
        uv = (0.0, 0.0)
        loops = [[Vector((rx * math.cos(TAU * k / sides + TAU / 4), y, z + rz * math.sin(TAU * k / sides + TAU / 4)))
                  for k in range(sides)] for y, z, rx, rz in rings]
        for a, b in zip(loops, loops[1:]):
            for k in range(sides):
                n = (k + 1) % sides
                quad = [a[k], b[k], b[n], a[n]]
                mid_z = sum(p.z for p in quad) / 4 - (a[k].z + a[(k + sides // 2) % sides].z) / 2
                self.face(quad, low if mid_z < -0.01 else ink, uv)
        self.face(loops[0], ink, uv)
        self.face(loops[-1][::-1], ink, uv)
        self.mark(kind, start, weight)

    def flat(self, points, colour, kind=BODY, weight=None, under=0.75):
        """A thin two-sided plate."""
        start = self.here()
        ink = self.surface(colour)[0]
        self.face(points, ink, (0.0, 0.0))
        self.face(points[::-1], [c * under for c in ink], (0.0, 0.0))
        self.mark(kind, start, weight)

    def limb(self, a, b, r0, r1, colour, kind=LEG, weight=0.0, sides=4):
        start = self.here()
        self.rod(a, b, r0, colour, sides=sides, top=r1)
        self.mark(kind, start, weight)


def animal(name, seed=1):
    return Animal(name, seed=seed, grime=0.0)


def wings(m, z, root, span, chord, colours, tip_points=1, bar=None):
    """Two wings of an inner and an outer panel, leading edge to the front."""
    inner, outer = colours
    for side in (-1, 1):
        def p(t, y, lift=0.0):
            return (side * (root + span * t), y, z + lift)

        def weight(v, root=root, span=span):
            return max(0.0, min(1.0, (abs(v.x) - root) / span))

        def plate(points, colour):
            m.flat(points if side > 0 else points[::-1], colour, WING, weight)

        lead, trail = -chord * 0.55, chord * 0.55
        plate([p(0.0, lead), p(0.45, lead * 1.15), p(0.45, trail * 0.95), p(0.0, trail * 0.75)], inner)
        plate([p(0.45, lead * 1.15), p(0.75, lead * 0.75), p(0.75, trail * 0.75), p(0.45, trail * 0.95)], inner)
        if bar:
            for back in (0.12, 0.5):
                plate([p(0.04, trail * back, 0.004), p(0.62, trail * (back - 0.02), 0.004),
                       p(0.62, trail * (back + 0.2), 0.004), p(0.04, trail * (back + 0.2), 0.004)], bar)
        if tip_points > 1:  # spread primaries
            for i in range(tip_points):
                y0 = lead * 0.75 + (trail * 0.75 - lead * 0.75) * i / tip_points
                plate([p(0.75, y0), p(1.02 - 0.06 * i, y0 + chord * 0.12), p(1.0 - 0.07 * i, y0 + chord * 0.3),
                       p(0.75, y0 + chord * 0.27)], outer)
        else:  # a pointed tip, swept back
            plate([p(0.75, lead * 0.75), p(0.92, lead * 0.2), p(1.05, trail * 0.75), p(0.88, trail * 0.85),
                   p(0.75, trail * 0.75)], outer)


def legs(m, x, y, top, colour, toe=0.05, thick=0.012):
    for i, side in enumerate((-1, 1)):
        m.limb((side * x, y, top), (side * x, y - 0.005, 0.01), thick, thick * 0.8, colour, LEG, i)
        for turn in (-0.5, 0.0, 0.5):
            m.limb((side * x, y - 0.005, 0.012), (side * x + turn * toe, y - toe, 0.006), thick * 0.7, 0.003, colour, LEG, i)


def bird(name, body, belly, head, beak, wing, tip, leg="#3a3432", tail=None, bar=None, neck=None, eye="#e8c26a",
         size=1.0, fan=1, span=0.34, chord=0.17):
    m = animal(name)
    m.push(scale=size)
    m.hull([(-0.12, 0.19, 0.055, 0.06), (-0.05, 0.17, 0.095, 0.095), (0.05, 0.16, 0.092, 0.085), (0.14, 0.165, 0.05, 0.045),
            (0.19, 0.17, 0.028, 0.02)], body, 8, belly=belly)
    if neck:
        m.hull([(-0.165, 0.265, 0.046, 0.046), (-0.09, 0.2, 0.066, 0.07)], neck, 8, HEAD)
    m.hull([(-0.245, 0.29, 0.016, 0.018), (-0.215, 0.3, 0.05, 0.05), (-0.165, 0.29, 0.056, 0.056),
            (-0.115, 0.255, 0.038, 0.04)], head, 8, HEAD)
    m.hull([(-0.29, 0.278, 0.004, 0.004), (-0.238, 0.29, 0.022, 0.02)], beak, 4, HEAD)
    for side in (-1, 1):
        m.limb((side * 0.036, -0.205, 0.31), (side * 0.056, -0.205, 0.31), 0.011, 0.007, eye, HEAD)
    end = tail or tip
    m.flat([(-0.045, 0.13, 0.18), (0.045, 0.13, 0.18), (0.085, 0.31, 0.165), (0.0, 0.34, 0.165), (-0.085, 0.31, 0.165)],
           end)
    wings(m, 0.215, 0.072, span, chord, (wing, tip), fan, bar)
    legs(m, 0.04, 0.01, 0.11, leg)
    m.pop()
    return m


def pigeon():
    return bird("pigeon", "#7d8797", "#9aa0aa", "#525d73", "#3a3638", "#97a1b0", "#4a515e", "#c4695a", tail="#4a515e",
                bar="#343a46", neck="#4d7d6e", eye="#f08a3c", size=1.05, span=0.31, chord=0.17)


nk.run("fauna", {f.__name__: f for f in (pigeon,)})
