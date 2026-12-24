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


def crow():
    return bird("crow", "#1d212c", "#262a34", "#1a1d27", "#48443f", "#2b3348", "#141720", "#2c2a2a", size=1.12,
                fan=4, span=0.38, eye="#c9d2da")


def pigeon():
    return bird("pigeon", "#7d8797", "#9aa0aa", "#525d73", "#3a3638", "#97a1b0", "#4a515e", "#c4695a", tail="#4a515e",
                bar="#343a46", neck="#4d7d6e", eye="#f08a3c", size=1.05, span=0.31, chord=0.17)


def gull():
    return bird("gull", "#d5d9da", "#e4e6e4", "#dde0e0", "#e0a63a", "#98a6b2", "#2b2f36", "#d9a15a", tail="#d5d9da",
                size=1.25, fan=3, span=0.44, chord=0.15, eye="#23252a")


def heron():
    m = animal("heron")
    m.hull([(-0.2, 0.74, 0.07, 0.09), (-0.05, 0.72, 0.13, 0.15), (0.14, 0.68, 0.115, 0.12), (0.3, 0.64, 0.045, 0.04),
            (0.42, 0.6, 0.015, 0.012)], "#7f97ab", 8, belly="#b9c4c8")
    m.hull([(-0.26, 1.02, 0.035, 0.035), (-0.14, 0.9, 0.04, 0.045), (-0.17, 0.77, 0.06, 0.07)], "#c3ccd0", 6, HEAD)
    m.hull([(-0.3, 1.12, 0.033, 0.035), (-0.26, 1.02, 0.035, 0.035)], "#c3ccd0", 6, HEAD)
    m.hull([(-0.42, 1.12, 0.012, 0.015), (-0.37, 1.15, 0.045, 0.045), (-0.29, 1.14, 0.04, 0.045), (-0.25, 1.1, 0.02, 0.02)],
           "#dde2e2", 8, HEAD)
    m.flat([(-0.022, -0.37, 1.195), (0.022, -0.37, 1.195), (0.012, -0.16, 1.15), (-0.012, -0.16, 1.15)], "#262b35", HEAD)
    m.hull([(-0.66, 1.09, 0.003, 0.003), (-0.41, 1.125, 0.022, 0.024)], "#dba23c", 4, HEAD)
    for side in (-1, 1):
        m.limb((side * 0.038, -0.37, 1.155), (side * 0.053, -0.37, 1.155), 0.012, 0.008, "#22242a", HEAD)
    for i, side in enumerate((-1, 1)):
        m.limb((side * 0.06, 0.04, 0.64), (side * 0.065, 0.1, 0.34), 0.022, 0.017, "#8a7440", LEG, i)
        m.limb((side * 0.065, 0.1, 0.34), (side * 0.065, 0.04, 0.02), 0.017, 0.016, "#8a7440", LEG, i)
        for turn in (-0.6, 0.0, 0.6):
            m.limb((side * 0.065, 0.04, 0.022), (side * 0.065 + turn * 0.12, -0.1, 0.01), 0.012, 0.004, "#8a7440", LEG, i)
    wings(m, 0.82, 0.1, 0.78, 0.36, ("#6d87a0", "#2e3848"), 4)
    return m


def rabbit():
    m = animal("rabbit")
    fur, pale = "#8d7357", "#cdbfa8"
    m.hull([(-0.12, 0.2, 0.07, 0.08), (-0.02, 0.18, 0.11, 0.11), (0.12, 0.19, 0.14, 0.15), (0.22, 0.17, 0.08, 0.09)],
           fur, 8, belly=pale)
    m.hull([(-0.3, 0.28, 0.022, 0.022), (-0.26, 0.31, 0.062, 0.062), (-0.17, 0.32, 0.075, 0.08), (-0.09, 0.26, 0.05, 0.06)],
           fur, 8, HEAD)
    for side in (-1, 1):
        start = m.here()
        m.hull([(-0.16, 0.36, 0.02, 0.012), (-0.115, 0.47, 0.035, 0.014), (-0.07, 0.56, 0.008, 0.006)], fur, 4, HEAD)
        part = m._part("nk_main")
        for i in range(start, len(part["v"])):
            v = part["v"][i]
            part["v"][i] = Vector((v.x + side * (0.035 + (v.z - 0.36) * 0.2), v.y, v.z))
        m.limb((side * 0.07, -0.2, 0.33), (side * 0.085, -0.2, 0.33), 0.012, 0.008, "#1b1614", HEAD)
        m.limb((side * 0.06, -0.08, 0.15), (side * 0.065, -0.14, 0.02), 0.03, 0.02, fur, LEG, 0)
        m.push((side * 0.1, 0.0, 0.0))
        m.hull([(0.02, 0.035, 0.022, 0.028), (0.1, 0.05, 0.03, 0.05), (0.2, 0.09, 0.02, 0.03)], fur, 4, LEG, weight=1)
        m.pop()
    m.hull([(0.2, 0.22, 0.025, 0.025), (0.25, 0.23, 0.058, 0.058), (0.3, 0.23, 0.02, 0.02)], "#e9e4d8", 6)
    return m


def quadruped(m, body, belly, back, chest, hip_y, leg_colour, thick, hoof=None, width=0.11):
    """Four legs; diagonal pairs step together."""
    for i, (y, z) in enumerate(((chest, back), (hip_y, back))):
        for j, side in enumerate((-1, 1)):
            beat = (i + j) % 2
            knee = (side * width, y + (0.02 if i else -0.01), z * 0.45)
            m.limb((side * width * 0.85, y, z), knee, thick * 1.5, thick * 0.85, body, LEG, beat, 6)
            m.limb(knee, (side * width, y - 0.02, 0.0), thick * 0.85, thick * 0.6, leg_colour, LEG, beat, 6)
            if hoof:
                m.limb((side * width, y - 0.02, 0.05), (side * width, y - 0.03, 0.0), thick * 0.75, thick, hoof, LEG, beat, 6)


def fox():
    m = animal("fox")
    red, pale, dark = "#b4602a", "#d8cbb6", "#2b211d"
    m.hull([(-0.28, 0.42, 0.07, 0.09), (-0.18, 0.41, 0.115, 0.13), (0.04, 0.4, 0.095, 0.11), (0.2, 0.41, 0.11, 0.115),
            (0.3, 0.41, 0.06, 0.06)], red, 8, belly=pale)
    m.hull([(-0.36, 0.55, 0.075, 0.075), (-0.28, 0.48, 0.07, 0.08), (-0.2, 0.42, 0.08, 0.09)], red, 8, HEAD, belly=pale)
    m.hull([(-0.56, 0.52, 0.016, 0.014), (-0.47, 0.545, 0.043, 0.04), (-0.42, 0.57, 0.095, 0.075), (-0.33, 0.57, 0.08, 0.07),
            (-0.3, 0.55, 0.05, 0.05)], red, 8, HEAD, belly=pale)
    m.hull([(-0.585, 0.522, 0.008, 0.008), (-0.555, 0.522, 0.02, 0.018)], dark, 4, HEAD)
    for side in (-1, 1):
        m.flat([(side * 0.025, -0.37, 0.63), (side * 0.09, -0.36, 0.62), (side * 0.085, -0.34, 0.76)][::side], dark, HEAD,
               under=1.6)
        m.limb((side * 0.066, -0.43, 0.58), (side * 0.085, -0.435, 0.58), 0.012, 0.009, "#e3a93a", HEAD)
    m.hull([(0.27, 0.43, 0.04, 0.04), (0.42, 0.39, 0.09, 0.09), (0.56, 0.34, 0.085, 0.085), (0.66, 0.31, 0.055, 0.055)],
           red, 8)
    m.hull([(0.66, 0.31, 0.055, 0.055), (0.76, 0.29, 0.004, 0.004)], "#e9e2d0", 8)
    quadruped(m, red, pale, 0.38, -0.19, 0.2, dark, 0.032, width=0.08)
    return m


def deer():
    m = animal("deer")
    tan, pale, dark = "#8c6647", "#c9b598", "#43322a"
    m.hull([(-0.45, 0.92, 0.11, 0.15), (-0.3, 0.9, 0.18, 0.22), (0.05, 0.88, 0.155, 0.19), (0.36, 0.92, 0.17, 0.2),
            (0.5, 0.93, 0.09, 0.11)], tan, 8, belly=pale)
    m.hull([(-0.63, 1.38, 0.065, 0.075), (-0.52, 1.16, 0.075, 0.11), (-0.38, 0.95, 0.11, 0.16)], tan, 8, HEAD, belly=pale)
    m.hull([(-0.87, 1.37, 0.025, 0.025), (-0.74, 1.42, 0.055, 0.06), (-0.66, 1.45, 0.085, 0.085), (-0.56, 1.42, 0.06, 0.065)],
           tan, 8, HEAD, belly=pale)
    m.hull([(-0.9, 1.37, 0.015, 0.015), (-0.86, 1.372, 0.03, 0.028)], dark, 5, HEAD)
    for side in (-1, 1):
        m.flat([(side * 0.05, -0.6, 1.49), (side * 0.2, -0.56, 1.58), (side * 0.09, -0.58, 1.44)][::side], tan, HEAD)
        m.limb((side * 0.064, -0.73, 1.45), (side * 0.085, -0.735, 1.45), 0.014, 0.01, "#17120f", HEAD)
        # antlers
        a = (side * 0.04, -0.62, 1.51)
        b = (side * 0.16, -0.55, 1.73)
        c = (side * 0.24, -0.62, 1.93)
        m.limb(a, b, 0.022, 0.018, "#cdbb94", HEAD)
        m.limb(b, c, 0.018, 0.006, "#cdbb94", HEAD)
        m.limb(b, (side * 0.19, -0.73, 1.8), 0.014, 0.005, "#cdbb94", HEAD)
        m.limb(a, (side * 0.07, -0.75, 1.6), 0.014, 0.005, "#cdbb94", HEAD)
    m.hull([(0.45, 0.96, 0.09, 0.11), (0.54, 0.96, 0.06, 0.08), (0.58, 1.02, 0.02, 0.03)], "#e6ddc8", 6)
    quadruped(m, tan, pale, 0.8, -0.3, 0.36, dark, 0.045, "#201a17", width=0.12)
    return m


def rat():
    m = animal("rat")
    fur, skin = "#55483f", "#a5776b"
    m.hull([(-0.13, 0.09, 0.045, 0.05), (-0.03, 0.095, 0.075, 0.075), (0.07, 0.1, 0.085, 0.085), (0.14, 0.085, 0.045, 0.045)],
           fur, 8, belly="#8a7b6c")
    m.hull([(-0.27, 0.07, 0.008, 0.008), (-0.2, 0.09, 0.038, 0.035), (-0.13, 0.1, 0.05, 0.052)], fur, 6, HEAD)
    m.hull([(-0.28, 0.07, 0.006, 0.006), (-0.265, 0.07, 0.012, 0.012)], skin, 4, HEAD)
    for side in (-1, 1):
        m.flat([(side * 0.02, -0.16, 0.13), (side * 0.065, -0.14, 0.175), (side * 0.055, -0.13, 0.12)][::side], skin, HEAD)
        m.limb((side * 0.034, -0.21, 0.11), (side * 0.046, -0.21, 0.11), 0.008, 0.006, "#15100f", HEAD)
    tail = [(0.0, 0.14, 0.075), (0.03, 0.23, 0.035), (0.0, 0.32, 0.018), (-0.05, 0.4, 0.014)]
    for i, (a, b) in enumerate(zip(tail, tail[1:])):
        m.limb(a, b, 0.018 - i * 0.004, 0.014 - i * 0.004, skin, BODY, 0)
    for i, y in enumerate((-0.09, 0.08)):
        for j, side in enumerate((-1, 1)):
            m.limb((side * 0.045, y, 0.07), (side * 0.065, y - 0.025, 0.005), 0.018, 0.01, skin, LEG, (i + j) % 2)
    return m


def fish():
    m = animal("fish")
    m.hull([(-0.22, 0.0, 0.008, 0.012), (-0.14, 0.0, 0.045, 0.07), (0.02, 0.0, 0.05, 0.085), (0.16, 0.0, 0.018, 0.028)],
           "#6f8f96", 8, belly="#d8d6c6")
    m.flat([(0.0, 0.14, 0.0), (0.0, 0.27, 0.085), (0.0, 0.23, 0.0), (0.0, 0.27, -0.085)], "#b58b4a")
    m.flat([(0.0, -0.05, 0.075), (0.0, 0.08, 0.14), (0.0, 0.1, 0.06)], "#54737c")
    return m


def bat():
    m = animal("bat")
    fur, skin = "#2d2533", "#3d3046"
    m.hull([(-0.09, 0.0, 0.02, 0.02), (-0.04, 0.0, 0.045, 0.05), (0.04, 0.0, 0.04, 0.042), (0.1, 0.0, 0.01, 0.01)], fur, 6)
    for side in (-1, 1):
        m.flat([(side * 0.015, -0.08, 0.02), (side * 0.05, -0.085, 0.09), (side * 0.04, -0.055, 0.025)][::side], skin)

        def weight(v):
            return max(0.0, min(1.0, (abs(v.x) - 0.03) / 0.33))

        for a in ([(0.03, -0.05), (0.18, -0.09), (0.16, 0.035), (0.11, 0.015), (0.08, 0.07), (0.03, 0.05)],
                  [(0.18, -0.09), (0.36, -0.03), (0.27, 0.005), (0.25, 0.065), (0.2, 0.03), (0.16, 0.035)]):
            points = [(side * x, y, 0.01) for x, y in a]
            m.flat(points if side > 0 else points[::-1], skin, WING, weight)
    return m


nk.run("fauna", {f.__name__: f for f in (crow, pigeon, gull, heron, rabbit, fox, deer, rat, fish, bat)})
