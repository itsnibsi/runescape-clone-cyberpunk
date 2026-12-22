"""People kit: what townsfolk wear over the two shared bodies. See nk.py.

Every piece is modelled in the body's own standing space (metres, feet at z=0, facing -Y, their left is +x, arms straight
out as the meshes were skinned) and hung on a bone by its `.tscn`; the umbrellas alone are modelled round the hand's grip.
Numbers measured from the bodies: skull x +-0.11, y -0.175..0.095, top 1.86; eyes z 1.70, y -0.155; chest y -0.19..0.07;
hips z 0.9..1.05; arms along z 1.43, y -0.065, elbow x 0.33, wrist x 0.57; shin x +-0.11, y -0.055.
"""

import json
import math
import os
import struct
import sys

sys.path.insert(0, os.path.dirname(__file__))
import nk  # noqa: E402

KIT = "people"
HEAD_Y = -0.04     # the middle of the skull
CHEST_Y = -0.06    # and of the trunk

nk.SURFACES.update({
    "ochre_cloth": (nk.CLOTH, ["#8E6A2B", "#86632A"]),
    "olive_cloth": (nk.CLOTH, ["#4F5638", "#485033"]),
    "saffron_cloth": (nk.CLOTH, ["#A9601F", "#9E581D"]),
    "plum_cloth": (nk.CLOTH, ["#4A2A45", "#43263F"]),
    "denim_cloth": (nk.CLOTH, ["#2F4E78", "#2B476E"]),
    "leather": (nk.CLOTH, ["#5C412C", "#553B28"]),
    "leather_dark": (nk.CLOTH, ["#3A281C"]),
    "hair_black": (nk.CLOTH, ["#232022"]),
    "hair_brown": (nk.CLOTH, ["#33261E"]),
    "hair_violet": (nk.CLOTH, ["#56418A", "#4E3B7E"]),
    "hair_pink": (nk.CLOTH, ["#C24A86", "#B4447C"]),
})

# name: (builder, metadata of the wrapper)
PIECES = {}


def piece(bone, hair=None, brim=None, hold=False, seed=1):
    def add(build):
        meta = {"bone": bone, "fitted": not hold}
        if hold:
            meta = {"bone": bone, "hold": True}
        if hair:
            meta["hair"] = hair
        if brim:
            meta["brim"] = brim
        name = build.__name__

        def make():
            m = nk.Model(name, seed, grime=0.0, ao=not hold)
            build(m)
            return m
        PIECES[name] = (make, meta)
        return build
    return add


# -- shapes ----------------------------------------------------------------------------------------------------------
def at_angle(row, t, cy):
    """A point on a ring `(z_front, z_back, rx, ry)`; `t` in degrees, 0 at the front, 90 on the wearer's left."""
    zf, zb, rx, ry = row
    a = math.radians(t)
    return (rx * math.sin(a), cy - ry * math.cos(a), zf + (zb - zf) * (1 - math.cos(a)) / 2)


def shell(m, rows, surface, cy=HEAD_Y, arc=(-180, 180), n=10, both=False, x=0.0):
    """Skin rings of an ellipse, bottom to top: hoods, hats, hair, capes. `arc` leaves part of the way round open."""
    steps = [arc[0] + (arc[1] - arc[0]) * k / n for k in range(n + 1)]
    for low, high in zip(rows, rows[1:]):
        for a, b in zip(steps, steps[1:]):
            ring = [at_angle(low, a, cy), at_angle(low, b, cy), at_angle(high, b, cy), at_angle(high, a, cy)]
            ring = [(p[0] + x, p[1], p[2]) for p in ring]
            if high[2] < 1e-4:
                ring = ring[:3]
            elif low[2] < 1e-4:
                ring = [ring[0], ring[2], ring[3]]
            colour, uv, lit = m.surface(surface)
            m.face(ring, colour, uv, lit)
            if both:
                m.face(ring[::-1], [c * 0.6 for c in colour], uv, lit)


def sleeve(m, rows, surface, side=1, y=-0.065, z=1.43, arc=(-180, 180), n=8):
    """Rings round an arm held straight out: `rows` are `(x, radius)` outward; `arc` 0 is on top of the arm."""
    steps = [arc[0] + (arc[1] - arc[0]) * k / n for k in range(n + 1)]

    def p(x, r, t):
        a = math.radians(t)
        return (side * x, y - r * math.sin(a) * side, z + r * math.cos(a))
    for (x0, r0), (x1, r1) in zip(rows, rows[1:]):
        for a, b in zip(steps, steps[1:]):
            ring = [p(x0, r0, a), p(x0, r0, b), p(x1, r1, b), p(x1, r1, a)]
            colour, uv, lit = m.surface(surface)
            m.face(ring, colour, uv, lit)


def box(m, centre, size, surface, turn=0, bevel=0, taper=1.0):
    m.box(centre, size, surface, bevel, turn, taper)


def bar(m, a, b, r, surface, sides=4):
    m.rod(a, b, r, surface, sides, cap=False)


def path(m, points, r, surface, sides=4):
    for a, b in zip(points, points[1:]):
        bar(m, a, b, r, surface, sides)


# -- umbrellas -------------------------------------------------------------------------------------------------------
def umbrella(m, canopy, rim, shaft, ribs="gunmetal", panels=2):
    """Round the grip at the origin; the canopy's middle stands over the head, which is inward and behind the hand."""
    top, hub_z, rim_z = (0.17, 0.2, 1.07), (0.15, 0.175, 0.97), 0.83
    n = 10
    edge = []
    for k in range(n):
        a = math.tau * (k + 0.5) / n
        edge.append((top[0] + 0.56 * math.cos(a), top[1] + 0.56 * math.sin(a), rim_z))
    mid = [tuple(top[i] + (p[i] - top[i]) * 0.55 + (0, 0, 0.05)[i] for i in range(3)) for p in edge]
    for k in range(n):
        j = (k + 1) % n
        surface = canopy[k % len(canopy)] if isinstance(canopy, list) else canopy
        for ring in ([edge[k], edge[j], mid[j], mid[k]], [mid[k], mid[j], top]):
            if surface == "clear":
                m.face(ring, (0.55, 0.85, 0.95), (0, 0), True, "clear")
            else:
                colour, uv, lit = m.surface(surface)
                m.face(ring, colour, uv, lit)
                m.face(ring[::-1], [c * 0.55 for c in colour], uv, lit)
        bar(m, edge[k], edge[j], 0.011, rim)
        path(m, [hub_z, (mid[k][0], mid[k][1], mid[k][2] - 0.012), edge[k]], 0.005, ribs, 3)
    path(m, [(0, 0, -0.04), (0.015, 0.02, 0.14), (top[0], top[1], top[2] - 0.01)], 0.012, shaft, 5)
    m.rod((0, 0, -0.09), (0, 0, 0.06), 0.024, "rubber", 6)
    m.rod(top, (top[0], top[1], top[2] + 0.09), 0.016, rim, 5, top=0.004)


@piece("Wrist.R", hold=True)
def umbrella_clear(m):
    umbrella(m, "clear", "glow:cyan*3", "glow:cyan*2.5", "galv")


@piece("Wrist.R", hold=True)
def umbrella_red(m):
    umbrella(m, ["cloth_red", "cloth_red"], "glow:red*3", "glow:amber*2.5")


@piece("Wrist.R", hold=True)
def umbrella_black(m):
    umbrella(m, ["cloth_black", "cloth_black"], "glow:white*2", "glow:violet*3")


# -- faces -----------------------------------------------------------------------------------------------------------
def visor(m, colour):
    shell(m, [(1.668, 1.668, 0.122, 0.146), (1.74, 1.74, 0.122, 0.144)], "paint_black", arc=(-100, 100), n=8, both=True)
    shell(m, [(1.684, 1.684, 0.126, 0.151), (1.722, 1.722, 0.126, 0.150)], "glow:%s*2.6" % colour, arc=(-66, 66), n=6)
    for s in (-1, 1):
        box(m, (s * 0.124, -0.035, 1.705), (0.028, 0.075, 0.075), "gunmetal", bevel=0.008)
    path(m, [(0.124, -0.03, 1.74), (0.13, 0.0, 1.83)], 0.006, "gunmetal")


@piece("Head")
def visor_cyan(m):
    visor(m, "cyan")


@piece("Head")
def visor_red(m):
    visor(m, "red")


@piece("Head")
def goggles(m):
    shell(m, [(1.752, 1.705, 0.118, 0.148), (1.787, 1.74, 0.117, 0.146)], "rubber", n=12, both=True)
    for s in (-1, 1):
        m.cyl((s * 0.046, -0.19, 1.77), 0.043, 0.045, "brass", "y", 10)
        m.cyl((s * 0.046, -0.215, 1.77), 0.031, 0.008, "glow:amber*1.4", "y", 10)
    box(m, (0, -0.19, 1.77), (0.03, 0.02, 0.014), "brass")


def lower_mask(m, surface):
    shell(m, [(1.565, 1.59, 0.07, 0.135), (1.615, 1.63, 0.106, 0.153), (1.672, 1.672, 0.116, 0.148)], surface,
          arc=(-75, 75), n=6, both=True)
    shell(m, [(1.634, 1.66, 0.114, 0.14), (1.656, 1.682, 0.114, 0.14)], "rubber", arc=(75, 285), n=8)


@piece("Head")
def half_mask(m):
    lower_mask(m, "paint_black")
    for s in (-1, 1):
        bar(m, (s * 0.02, -0.196, 1.625), (s * 0.075, -0.165, 1.648), 0.006, "glow:green*2.5")


@piece("Head")
def rebreather(m):
    lower_mask(m, "gunmetal")
    for s in (-1, 1):
        a, b = (s * 0.055, -0.175, 1.612), (s * 0.105, -0.215, 1.59)
        m.rod(a, b, 0.038, "brass", 8)
        m.rod(b, (s * 0.112, -0.224, 1.587), 0.026, "black", 8)
        path(m, [(s * 0.08, -0.17, 1.58), (s * 0.1, -0.21, 1.48), (s * 0.06, -0.2, 1.38)], 0.017, "rubber", 6)
    box(m, (0, -0.19, 1.625), (0.05, 0.03, 0.045), "galv")
    box(m, (0, -0.208, 1.625), (0.02, 0.008, 0.015), "pulse:amber*3")


@piece("Head")
def cyber_eye(m):
    m.cyl((0.037, -0.168, 1.697), 0.033, 0.035, "gunmetal", "y", 10)
    m.cyl((0.037, -0.189, 1.697), 0.017, 0.008, "glow:red*4", "y", 8)
    shell(m, [(1.675, 1.675, 0.118, 0.146), (1.722, 1.722, 0.118, 0.145)], "steel", arc=(28, 105), n=4, both=True)
    box(m, (0.116, -0.02, 1.70), (0.026, 0.06, 0.075), "gunmetal", bevel=0.008)
    path(m, [(0.12, 0.0, 1.69), (0.11, 0.06, 1.62), (0.06, 0.055, 1.52)], 0.008, "copper")


@piece("Head")
def jaw_plate(m):
    shell(m, [(1.548, 1.60, 0.066, 0.13), (1.592, 1.625, 0.105, 0.148), (1.632, 1.65, 0.116, 0.142)], "steel",
          arc=(-105, 105), n=8, both=True)
    shell(m, [(1.595, 1.628, 0.108, 0.151), (1.606, 1.636, 0.111, 0.151)], "glow:amber*2.4", arc=(-95, 95), n=8)
    for s in (-1, 1):
        m.cyl((s * 0.117, -0.02, 1.648), 0.024, 0.024, "gunmetal", "x", 8)


@piece("Head", hair="hide")
def robot_mask(m):
    """The whole head in plate, one slit to see by."""
    rows = [(1.55, 1.6, 0.075, 0.12), (1.62, 1.63, 0.118, 0.152), (1.75, 1.75, 0.128, 0.158),
            (1.83, 1.83, 0.11, 0.138), (1.885, 1.885, 0.055, 0.07), (1.89, 1.89, 0.0, 0.0)]
    shell(m, rows, "composite", n=12)
    shell(m, [(1.682, 1.682, 0.128, 0.161), (1.722, 1.722, 0.13, 0.162)], "paint_black", arc=(-80, 80), n=8)
    for x in (-0.035, 0.035):
        box(m, (x, -0.203, 1.702), (0.042, 0.008, 0.016), "glow:amber*3.5")
    for z in (1.60, 1.622, 1.644):
        box(m, (0, -0.19, z), (0.06, 0.012, 0.009), "gunmetal")
    for s in (-1, 1):
        m.cyl((s * 0.13, -0.035, 1.70), 0.042, 0.04, "gunmetal", "x", 8)
        bar(m, (s * 0.135, -0.03, 1.73), (s * 0.15, -0.01, 1.93), 0.007, "gunmetal")
    box(m, (0, -0.06, 1.88), (0.03, 0.18, 0.035), "brass")


# -- hair and hats ----------------------------------------------------------------------------------------------------
def scalp(m, surface, low=(1.775, 1.64)):
    shell(m, [(low[0], low[1], 0.114, 0.139), (1.81, 1.775, 0.113, 0.138), (1.848, 1.842, 0.085, 0.103),
              (1.868, 1.866, 0.042, 0.05), (1.873, 1.873, 0.0, 0.0)], surface, n=12)


def crest(m, surface, tips=None):
    """Spikes down the middle of the head, forehead to nape."""
    spine = [(-0.16, 1.805), (-0.11, 1.848), (-0.05, 1.87), (0.01, 1.868), (0.06, 1.84), (0.095, 1.79), (0.11, 1.72)]
    colour, uv, lit = m.surface(surface)
    for (y0, z0), (y1, z1) in zip(spine, spine[1:]):
        dy, dz = y1 - y0, z1 - z0
        length = math.hypot(dy, dz)
        ny, nz = -dz / length, dy / length
        h = 0.135 if y0 < 0.05 else 0.095
        tip = (0.0, (y0 + y1) / 2 + ny * h + 0.02, (z0 + z1) / 2 + nz * h)
        foot = [(-0.02, y0, z0 - 0.01), (0.02, y0, z0 - 0.01), (0.02, y1, z1 - 0.01), (-0.02, y1, z1 - 0.01)]
        for a, b in zip(foot, foot[1:] + foot[:1]):
            m.face([b, a, tip], colour, uv, lit)
        if tips:
            mid = tuple(tip[i] * 0.8 + ((0, y0, z0)[i] + (0, y1, z1)[i]) * 0.1 for i in range(3))
            bar(m, mid, (tip[0], tip[1], tip[2] + 0.012), 0.009, tips)


@piece("Head", hair="hide")
def mohawk(m):
    scalp(m, "hair_black")
    crest(m, "hair_pink")


@piece("Head", hair="hide")
def mohawk_led(m):
    scalp(m, "hair_black")
    crest(m, "plastic_black", "glow:cyan*3")


def hair_top(m, surface):
    shell(m, [(1.758, 1.70, 0.133, 0.158), (1.82, 1.81, 0.128, 0.15), (1.868, 1.865, 0.09, 0.105),
              (1.89, 1.89, 0.035, 0.04), (1.892, 1.892, 0.0, 0.0)], surface, n=12)


@piece("Head", hair="hide")
def bob_hair(m):
    shell(m, [(1.545, 1.57, 0.142, 0.14), (1.64, 1.63, 0.15, 0.155), (1.762, 1.70, 0.134, 0.159)], "hair_violet",
          arc=(58, 302), n=10, both=True)
    hair_top(m, "hair_violet")
    shell(m, [(1.73, 1.73, 0.126, 0.162), (1.775, 1.775, 0.133, 0.161)], "hair_violet", arc=(-52, 52), n=5, both=True)
    shell(m, [(1.546, 1.571, 0.145, 0.143), (1.566, 1.59, 0.147, 0.146)], "glow:magenta*2", arc=(62, 298), n=10)


@piece("Head", hair="hide")
def bun_hair(m):
    shell(m, [(1.70, 1.60, 0.12, 0.128), (1.758, 1.70, 0.128, 0.15)], "hair_brown", arc=(65, 295), n=9, both=True)
    hair_top(m, "hair_brown")
    m.ball((0, 0.075, 1.89), 0.07, "hair_brown", 9, 6, 0.9)
    bar(m, (-0.11, 0.07, 1.86), (0.11, 0.085, 1.945), 0.007, "brass")
    m.ball((0.115, 0.085, 1.947), 0.017, "glow:red*2", 6, 4)


def hood(m, surface, trim):
    face = [(1.53, 1.54, 0.108, 0.135), (1.63, 1.63, 0.134, 0.17), (1.75, 1.74, 0.156, 0.19),
            (1.845, 1.84, 0.135, 0.178)]
    shell(m, face, surface, arc=(48, 180), n=5, both=True)
    shell(m, face, surface, arc=(180, 312), n=5, both=True)
    shell(m, [face[-1], (1.915, 1.905, 0.082, 0.115), (1.93, 1.945, 0.0, 0.0)], surface, n=12)
    shell(m, [(1.40, 1.34, 0.255, 0.19), (1.48, 1.465, 0.19, 0.168), (1.545, 1.55, 0.106, 0.132)], surface,
          cy=-0.05, n=12, both=True)
    shell(m, [(1.828, 1.828, 0.141, 0.188), (1.866, 1.866, 0.128, 0.182)], trim, arc=(-48, 48), n=4, both=True)
    for t in (-48, 48):
        path(m, [at_angle(r, t, HEAD_Y) for r in face], 0.012, trim)


@piece("Head", hair="hide")
def hood_up(m):
    hood(m, "cloth_black", "tarp_orange")


@piece("Head", hair="trim", brim=1.75)
def beanie(m):
    shell(m, [(1.752, 1.685, 0.127, 0.155), (1.792, 1.735, 0.127, 0.154)], "cloth_black", n=12, both=True)
    shell(m, [(1.792, 1.735, 0.121, 0.148), (1.855, 1.835, 0.108, 0.13), (1.905, 1.90, 0.062, 0.075),
              (1.918, 1.918, 0.0, 0.0)], "tarp_orange", n=12)
    box(m, (0.045, -0.188, 1.77), (0.04, 0.012, 0.028), "composite")


@piece("Head", hair="trim", brim=1.775)
def wide_hat(m):
    shell(m, [(1.765, 1.765, 0.34, 0.34), (1.835, 1.835, 0.17, 0.18), (1.93, 1.93, 0.075, 0.085),
              (1.95, 1.95, 0.0, 0.0)], "wood", n=14)
    shell(m, [(1.765, 1.765, 0.34, 0.34), (1.79, 1.79, 0.112, 0.138)], "leather_dark", n=14)
    shell(m, [(1.766, 1.766, 0.343, 0.343), (1.778, 1.778, 0.335, 0.335)], "black", n=14, both=True)
    shell(m, [(1.838, 1.838, 0.173, 0.183), (1.868, 1.868, 0.142, 0.152)], "cloth_red", n=14)


@piece("Head", hair="trim", brim=1.765)
def cap(m):
    shell(m, [(1.765, 1.715, 0.124, 0.152), (1.84, 1.82, 0.114, 0.14), (1.885, 1.885, 0.065, 0.08),
              (1.898, 1.898, 0.0, 0.0)], "denim_cloth", n=12)
    shell(m, [(1.768, 1.718, 0.126, 0.154), (1.79, 1.74, 0.126, 0.154)], "paint_black", n=12)
    colour, uv, lit = m.surface("denim_cloth")
    bill = [(-0.105, -0.16, 1.77), (-0.065, -0.29, 1.748), (0.065, -0.29, 1.748), (0.105, -0.16, 1.77),
            (0.0, -0.19, 1.782)]
    m.face(bill, colour, uv, lit)
    m.face(bill[::-1], [c * 0.6 for c in colour], uv, lit)
    box(m, (0, -0.182, 1.83), (0.05, 0.012, 0.035), "glow:green*1.6")


@piece("Head")
def headphones(m):
    band = [(0.14 * math.sin(math.radians(t)), -0.03, 1.70 + 0.215 * math.cos(math.radians(t))) for t in range(-90, 91, 30)]
    path(m, band, 0.016, "paint_black", 5)
    for s in (-1, 1):
        m.cyl((s * 0.14, -0.03, 1.695), 0.062, 0.055, "composite", "x", 10)
        m.cyl((s * 0.172, -0.03, 1.695), 0.045, 0.012, "glow:violet*3", "x", 10)
        m.cyl((s * 0.182, -0.03, 1.695), 0.026, 0.012, "paint_black", "x", 8)


@piece("Head")
def antenna_ears(m):
    band = [(0.13 * math.sin(math.radians(t)), -0.03, 1.72 + 0.17 * math.cos(math.radians(t))) for t in range(-90, 91, 30)]
    path(m, band, 0.009, "gunmetal")
    for s in (-1, 1):
        colour, uv, lit = m.surface("composite")
        foot = [(s * 0.04, -0.035, 1.885), (s * 0.115, -0.035, 1.83)]
        tip = (s * 0.15, -0.03, 2.01)
        for ring in ([foot[0], foot[1], tip], [tip, foot[1], foot[0]]):
            m.face(ring, colour, uv, lit)
        bar(m, foot[0], tip, 0.009, "glow:magenta*3")
        bar(m, foot[1], tip, 0.009, "glow:magenta*3")
        m.cyl((s * 0.13, -0.03, 1.71), 0.035, 0.035, "gunmetal", "x", 8)


# -- neck and shoulders -----------------------------------------------------------------------------------------------
@piece("Chest")
def high_collar(m):
    rows = [(1.47, 1.49, 0.14, 0.145), (1.55, 1.57, 0.125, 0.13), (1.60, 1.665, 0.15, 0.15)]
    shell(m, rows, "paint_black", cy=-0.045, arc=(32, 328), n=10, both=True)
    path(m, [at_angle(rows[-1], t, -0.045) for t in range(32, 329, 37)], 0.009, "glow:red*1.8")
    for t in (32, -32):
        path(m, [at_angle(r, t, -0.045) for r in rows], 0.012, "brass")


@piece("Chest")
def scarf(m):
    shell(m, [(1.475, 1.50, 0.13, 0.14), (1.52, 1.54, 0.145, 0.152), (1.555, 1.585, 0.115, 0.122),
              (1.575, 1.60, 0.08, 0.09)], "cloth_red", cy=-0.045, n=12)
    for x, z, y in ((0.055, 1.22, -0.215), (0.105, 1.30, -0.21)):
        colour, uv, lit = m.surface("cloth_red")
        ring = [(x - 0.04, y, z), (x + 0.045, y - 0.004, z + 0.012), (x + 0.02, -0.19, 1.50), (x - 0.055, -0.19, 1.50)]
        m.face(ring, colour, uv, lit)
        m.face(ring[::-1], [c * 0.6 for c in colour], uv, lit)
        box(m, (x, y - 0.004, z - 0.012), (0.07, 0.008, 0.025), "cloth_cream", turn=(0, -6, 0))


def poncho(m, surface, stripe):
    rows = [(0.99, 1.05, 0.33, 0.255), (1.22, 1.24, 0.31, 0.225), (1.45, 1.45, 0.255, 0.165),
            (1.53, 1.535, 0.13, 0.13), (1.575, 1.59, 0.095, 0.11)]
    shell(m, rows, surface, cy=CHEST_Y, n=14, both=True)
    shell(m, [(1.045, 1.10, 0.333, 0.256), (1.10, 1.15, 0.328, 0.249)], stripe, cy=CHEST_Y, n=14)
    path(m, [at_angle(rows[0], t, CHEST_Y) for t in range(-180, 181, 36)], 0.008, "black", 3)
    shell(m, [(1.53, 1.55, 0.135, 0.137), (1.60, 1.625, 0.105, 0.118)], stripe, cy=CHEST_Y, n=12)


@piece("Torso")
def poncho_olive(m):
    poncho(m, "olive_cloth", "cloth_cream")


@piece("Torso")
def poncho_ochre(m):
    poncho(m, "ochre_cloth", "cloth_red")


@piece("Torso")
def poncho_black(m):
    poncho(m, "cloth_black", "tarp_orange")


def coat_tails(m, surface, edge):
    rows = [(0.47, 0.44, 0.265, 0.235), (0.76, 0.75, 0.215, 0.185), (1.0, 1.0, 0.178, 0.148), (1.09, 1.09, 0.158, 0.132)]
    shell(m, rows, surface, cy=CHEST_Y, arc=(24, 174), n=6, both=True)
    shell(m, rows, surface, cy=CHEST_Y, arc=(186, 336), n=6, both=True)
    for t in (24, 174, 186, 336):
        path(m, [at_angle(r, t, CHEST_Y) for r in rows], 0.009, edge, 3)
    shell(m, [(1.04, 1.04, 0.174, 0.146), (1.10, 1.10, 0.163, 0.138)], "black", cy=CHEST_Y, n=12)


@piece("Hips")
def long_coat_tails(m):
    coat_tails(m, "cloth_black", "paint_grey")


@piece("Hips")
def robe_skirt(m):
    coat_tails(m, "saffron_cloth", "plum_cloth")


@piece("Hips")
def lab_coat_tails(m):
    coat_tails(m, "composite", "paint_red")


@piece("Torso")
def apron(m):
    colour, uv, lit = m.surface("cloth_cream")
    bib = [(-0.085, -0.21, 1.34), (0.085, -0.21, 1.34), (0.095, -0.215, 1.05), (-0.095, -0.215, 1.05)]
    skirt = [(-0.165, -0.215, 1.05), (0.165, -0.215, 1.05), (0.19, -0.235, 0.6), (-0.19, -0.235, 0.6)]
    for ring in (bib, skirt):
        m.face(ring[::-1], colour, uv, lit)
        m.face(ring, [c * 0.6 for c in colour], uv, lit)
    shell(m, [(1.035, 1.035, 0.17, 0.155), (1.07, 1.07, 0.17, 0.155)], "cloth_red", cy=-0.063, n=12)
    for s in (-1, 1):
        path(m, [(s * 0.08, -0.21, 1.33), (s * 0.075, -0.17, 1.47), (s * 0.06, -0.05, 1.54)], 0.008, "cloth_red")
    box(m, (-0.07, -0.233, 0.88), (0.13, 0.014, 0.11), "tarp_orange")
    bar(m, (-0.09, -0.245, 0.9), (-0.11, -0.25, 1.02), 0.008, "steel")
    bar(m, (-0.055, -0.245, 0.9), (-0.045, -0.25, 1.01), 0.008, "wood")


@piece("Torso")
def vest_led(m):
    rows = [(1.09, 1.09, 0.16, 0.148), (1.30, 1.30, 0.158, 0.146), (1.44, 1.44, 0.168, 0.14)]
    shell(m, rows, "plastic_black", cy=-0.063, arc=(12, 348), n=14, both=True)
    for s in (-1, 1):
        path(m, [at_angle((r[0], r[1], r[2] + 0.008, r[3] + 0.008), s * 26, -0.063) for r in rows], 0.014, "glow:green*3")
        path(m, [(s * 0.09, -0.19, 1.43), (s * 0.095, -0.07, 1.545), (s * 0.09, 0.055, 1.44)], 0.02, "plastic_black")
    shell(m, [(1.19, 1.19, 0.167, 0.155), (1.215, 1.215, 0.167, 0.155)], "glow:green*3", cy=-0.063, arc=(40, 320), n=10)


@piece("Torso")
def chest_plate(m):
    shell(m, [(1.14, 1.16, 0.15, 0.155), (1.30, 1.30, 0.175, 0.162), (1.46, 1.46, 0.175, 0.145),
              (1.52, 1.53, 0.11, 0.12)], "composite", cy=-0.063, n=10, both=True)
    shell(m, [(1.11, 1.13, 0.152, 0.152), (1.165, 1.18, 0.158, 0.162)], "gunmetal", cy=-0.063, n=10)
    box(m, (0, -0.228, 1.35), (0.075, 0.02, 0.075), "gunmetal", turn=(0, 45, 0))
    box(m, (0, -0.242, 1.35), (0.035, 0.012, 0.035), "pulse:amber*3.5", turn=(0, 45, 0))
    box(m, (0, 0.095, 1.33), (0.17, 0.04, 0.2), "gunmetal", bevel=0.015)
    for s in (-1, 1):
        bar(m, (s * 0.05, 0.11, 1.40), (s * 0.075, 0.07, 1.56), 0.016, "copper", 6)


@piece("UpperArm.L")
def shoulder_plate(m):
    for x0, x1, r, surface in ((0.095, 0.235, 0.125, "paint_red"), (0.215, 0.305, 0.093, "gunmetal")):
        rows = [(x0, r * 0.7), (x0 + 0.05, r), (x1, r * 0.82)]
        sleeve(m, rows, surface, y=-0.062, arc=(-105, 105), n=6)
        sleeve(m, rows[::-1], surface, y=-0.062, arc=(-105, 105), n=6)
    sleeve(m, [(0.228, 0.108), (0.245, 0.105)], "brass", y=-0.062, arc=(-105, 105), n=6)
    sleeve(m, [(0.245, 0.105), (0.228, 0.108)], "brass", y=-0.062, arc=(-105, 105), n=6)
    box(m, (0.155, -0.062, 1.562), (0.085, 0.028, 0.03), "steel", turn=(0, 8, 0), taper=0.5)


# -- on the back ------------------------------------------------------------------------------------------------------
@piece("Torso")
def spine_rig(m):
    for i in range(6):
        z = 1.08 + i * 0.088
        y = 0.046 if z > 1.2 else 0.052
        box(m, (0, y, z), (0.085, 0.075, 0.048), "gunmetal", bevel=0.01)
        box(m, (0, y + 0.042, z), (0.05, 0.012, 0.022), "glow:cyan*3.5")
        for s in (-1, 1):
            bar(m, (s * 0.035, y, z), (s * 0.115, y - 0.035, z - 0.025), 0.011, "steel")
    m.ball((0, 0.035, 1.595), 0.04, "gunmetal", 8, 4)
    path(m, [(0, 0.05, 1.6), (0, 0.06, 1.64)], 0.016, "glow:cyan*3")


@piece("Chest")
def back_frame(m):
    """A scavenger's whole house on a ladder of pipe."""
    m.push((0, -0.065, 0))
    for x in (-0.19, 0.19):
        bar(m, (x, 0.13, 0.98), (x * 1.1, 0.16, 1.98), 0.016, "galv", 6)
    for z in (1.05, 1.45, 1.85):
        bar(m, (-0.21, 0.15, z), (0.21, 0.15, z), 0.013, "galv")
    box(m, (-0.02, 0.23, 1.33), (0.40, 0.20, 0.46), "tarp_green", bevel=0.05)
    box(m, (0.06, 0.34, 1.22), (0.20, 0.05, 0.2), "tarp_orange", bevel=0.02)
    box(m, (-0.1, 0.25, 1.64), (0.24, 0.16, 0.16), "rust", turn=(0, 8, 0), bevel=0.015)
    m.cyl((0.02, 0.19, 1.82), 0.11, 0.62, "cloth_cream", "x", 9)
    for x in (-0.2, 0.22):
        m.cyl((x, 0.19, 1.82), 0.117, 0.035, "cloth_red", "x", 9)
    m.cyl((0.23, 0.27, 1.37), 0.095, 0.045, "black", "x", 10)
    bar(m, (0.23, 0.27, 1.46), (0.235, 0.24, 1.58), 0.012, "black")
    m.cyl((-0.245, 0.23, 1.14), 0.075, 0.11, "copper", "z", 9)
    bar(m, (-0.245, 0.23, 1.2), (-0.21, 0.17, 1.45), 0.005, "black")
    path(m, [(0.19, 0.16, 1.98), (0.24, 0.2, 2.2), (0.25, 0.22, 2.36)], 0.007, "steel")
    m.ball((0.25, 0.22, 2.37), 0.022, "pulse:red*4", 6, 4)
    path(m, [(-0.21, 0.16, 1.9), (-0.3, 0.2, 1.6), (-0.25, 0.3, 1.45), (-0.16, 0.34, 1.52)], 0.009, "rubber")
    m.pop()
    for x in (-0.1, 0.1):
        path(m, [(x, 0.07, 1.47), (x, -0.03, 1.52), (x, -0.155, 1.43), (x * 1.1, -0.165, 1.15)], 0.018, "leather")


@piece("Torso")
def cable_coil(m):
    """A drum's worth of orange line, slung from the left shoulder to the right hip."""
    for i, (lift, out) in enumerate(((0.0, 0.0), (0.028, 0.008), (-0.025, 0.012))):
        ring = []
        for k in range(17):
            a = math.tau * k / 16
            c, s = math.cos(a), math.sin(a)
            x = 0.18 * c
            y = CHEST_Y - (0.165 + out) * s
            z = 1.30 + 0.245 * c + lift * (1 - 0.5 * c * c)
            ring.append((x, y, z))
        path(m, ring, 0.015, "paint_orange" if i < 2 else "paint_black")
    box(m, (-0.17, -0.1, 1.07), (0.06, 0.09, 0.07), "plastic_yellow", bevel=0.012)


@piece("Chest")
def back_sign(m):
    """A walking advert."""
    m.push((0, -0.06, 0))
    box(m, (0, 0.11, 1.28), (0.24, 0.06, 0.34), "gunmetal", bevel=0.01)
    bar(m, (0, 0.14, 1.1), (0, 0.16, 2.32), 0.018, "galv", 6)
    m.pop()
    for x in (-0.09, 0.09):
        path(m, [(x, 0.04, 1.42), (x, -0.03, 1.52), (x, -0.155, 1.43), (x, -0.165, 1.2)], 0.016, "rubber")
    m.push((0, -0.06, 0))
    m.sign("shop_noodles", (0, 0.13, 2.42), width=0.74, facing="-y", power=1.5, depth=0.05, housing=None)
    m.sign("shop_noodles", (0, 0.19, 2.42), width=0.74, facing="+y", power=1.5, depth=0.05, housing=None)
    h = 0.74 * nk.ATLAS["cells"]["shop_noodles"]["h"] / nk.ATLAS["cells"]["shop_noodles"]["w"]
    box(m, (0, 0.16, 2.42), (0.78, 0.045, h + 0.045), "paint_black")
    box(m, (0, 0.16, 2.42 + h / 2 + 0.035), (0.8, 0.065, 0.02), "glow:amber*2.5")
    for x in (-0.33, 0.33):
        bar(m, (0, 0.16, 2.1), (x, 0.16, 2.42 - h / 2), 0.008, "galv")
    m.pop()


@piece("Chest")
def delivery_box(m):
    m.push((0, -0.07, 0))
    box(m, (0, 0.29, 1.36), (0.46, 0.36, 0.46), "paint_black", bevel=0.035)
    for x in (-0.233, 0.233):
        for y in (0.115, 0.465):
            bar(m, (x, y, 1.14), (x, y, 1.58), 0.012, "glow:cyan*3")
    for z in (1.135, 1.585):
        for y in (0.115, 0.465):
            bar(m, (-0.233, y, z), (0.233, y, z), 0.012, "glow:cyan*3")
        for x in (-0.233, 0.233):
            bar(m, (x, 0.115, z), (x, 0.465, z), 0.012, "glow:cyan*3")
    m.sign("sticker_eye", (0, 0.472, 1.37), width=0.24, facing="+y", power=1.6, housing=None)
    box(m, (0, 0.29, 1.596), (0.24, 0.2, 0.014), "glow:magenta*1.8")
    box(m, (0.0, 0.29, 1.606), (0.06, 0.16, 0.012), "paint_black")
    box(m, (0, 0.085, 1.34), (0.26, 0.07, 0.34), "gunmetal")
    m.pop()
    for x in (-0.095, 0.095):
        path(m, [(x, 0.03, 1.48), (x, -0.03, 1.52), (x, -0.155, 1.43), (x, -0.162, 1.17)], 0.017, "plastic_yellow")


# -- hips -------------------------------------------------------------------------------------------------------------
def belt(m, surface, z=1.03):
    shell(m, [(z - 0.035, z - 0.035, 0.173, 0.142), (z + 0.035, z + 0.035, 0.17, 0.14)], surface, cy=-0.063, n=12)


@piece("Hips")
def tool_belt(m):
    belt(m, "leather_dark")
    for x, y, w, h in ((0.15, -0.14, 0.085, 0.12), (-0.165, -0.11, 0.075, 0.15), (-0.1, 0.085, 0.11, 0.1)):
        box(m, (x, y, 0.97), (w, 0.065, h), "leather", bevel=0.014, turn=math.degrees(math.atan2(x, -(y + 0.063))))
        box(m, (x, y, 0.97 + h / 2), (w + 0.008, 0.072, 0.025), "leather_dark", turn=math.degrees(math.atan2(x, -(y + 0.063))))
    bar(m, (-0.19, -0.075, 1.02), (-0.215, -0.09, 0.76), 0.014, "paint_red", 6)
    box(m, (-0.218, -0.092, 0.74), (0.035, 0.09, 0.06), "steel")
    bar(m, (0.185, -0.04, 1.04), (0.205, -0.05, 0.83), 0.011, "steel")
    m.cyl((0.207, -0.052, 0.82), 0.03, 0.02, "steel", "x", 8)
    box(m, (0, -0.21, 1.03), (0.07, 0.016, 0.055), "brass")


@piece("Torso")
def satchel(m):
    box(m, (0.215, -0.04, 0.97), (0.12, 0.27, 0.22), "leather", bevel=0.03)
    box(m, (0.28, -0.04, 1.03), (0.018, 0.28, 0.11), "leather_dark", turn=(0, 7, 0))
    box(m, (0.292, -0.04, 0.985), (0.01, 0.045, 0.045), "brass")
    box(m, (0.22, -0.1, 1.1), (0.07, 0.1, 0.05), "paint_white", turn=14)
    for y in (-0.19, 0.055):
        path(m, [(0.2, y * 0.4 - 0.04, 1.08), (0.12, y, 1.17), (-0.09, y, 1.44), (-0.12, -0.06, 1.545)], 0.019, "leather_dark")


@piece("Hips")
def lantern_belt(m):
    belt(m, "cloth_black", 1.05)
    for x, y, drop, colour in ((0.205, -0.08, 0.19, "amber"), (-0.2, -0.13, 0.26, "amber"), (-0.13, 0.11, 0.16, "warm")):
        z = 1.04 - drop
        bar(m, (x * 0.9, y, 1.05), (x, y, z + 0.075), 0.005, "gunmetal", 3)
        m.cyl((x, y, z), 0.042, 0.095, "glow:%s*3" % colour, "z", 6)
        m.cyl((x, y, z + 0.062), 0.058, 0.03, "black", "z", 6, top=0.012)
        m.cyl((x, y, z - 0.056), 0.047, 0.018, "black", "z", 6)


# -- limbs ------------------------------------------------------------------------------------------------------------
def cyberarm(m, side, plate, seam):
    sleeve(m, [(0.315, 0.058), (0.36, 0.068), (0.47, 0.058), (0.555, 0.042), (0.585, 0.046)], plate, side, n=8)
    for x, r in ((0.355, 0.07), (0.465, 0.063), (0.548, 0.048)):
        sleeve(m, [(x, r), (x + 0.016, r - 0.001)], seam, side, n=8)
    m.cyl((side * 0.33, -0.062, 1.43), 0.052, 0.12, "gunmetal", "y", 8)
    bar(m, (side * 0.34, -0.062, 1.50), (side * 0.54, -0.075, 1.475), 0.011, "galv", 6)
    box(m, (side * 0.625, -0.09, 1.452), (0.085, 0.085, 0.024), "gunmetal", bevel=0.007)
    box(m, (side * 0.625, -0.09, 1.466), (0.04, 0.05, 0.008), seam)
    box(m, (side * 0.625, -0.09, 1.425), (0.08, 0.075, 0.02), "gunmetal")
    for dy in (-0.033, -0.011, 0.011, 0.033):
        bar(m, (side * 0.66, -0.09 + dy, 1.455), (side * 0.705, -0.09 + dy, 1.447), 0.008, "gunmetal")


@piece("LowerArm.L")
def cyberarm_left(m):
    cyberarm(m, 1, "steel", "glow:amber*2.6")


@piece("LowerArm.R")
def cyberarm_right(m):
    cyberarm(m, -1, "paint_black", "glow:cyan*3")


@piece("LowerLeg.R")
def cyberleg(m):
    x = -0.108
    m.lathe((x, -0.052, 0.17), [(0.06, 0.0), (0.076, 0.05), (0.098, 0.25), (0.092, 0.33), (0.082, 0.37)], "steel", 10)
    for z, r in ((0.215, 0.078), (0.34, 0.093), (0.46, 0.101)):
        m.lathe((x, -0.052, z), [(r, 0.0), (r, 0.018)], "glow:amber*2.6", 10)
    m.cyl((x, -0.055, 0.565), 0.072, 0.19, "gunmetal", "x", 10)
    box(m, (x, -0.145, 0.56), (0.11, 0.055, 0.11), "steel", bevel=0.02)
    for s in (-1, 1):
        bar(m, (x + s * 0.075, 0.035, 0.52), (x + s * 0.06, 0.04, 0.22), 0.013, "galv", 6)
    box(m, (x, -0.135, 0.4), (0.07, 0.04, 0.18), "paint_orange", bevel=0.012)
    box(m, (x - 0.005, -0.09, 0.135), (0.12, 0.17, 0.085), "gunmetal", bevel=0.02)


# -- out --------------------------------------------------------------------------------------------------------------
def clear_glass(path):
    """nk writes bare material names; the see-through canopy wants a real material of its own."""
    data = path.read_bytes()
    size = struct.unpack_from("<I", data, 12)[0]
    document = json.loads(data[20:20 + size])
    found = [mat for mat in document["materials"] if mat["name"] == "clear"]
    if not found:
        return
    found[0].update({"alphaMode": "BLEND", "doubleSided": True, "pbrMetallicRoughness": {
        "baseColorFactor": [1, 1, 1, 0.22], "metallicFactor": 0.0, "roughnessFactor": 0.12},
        "emissiveFactor": [0.02, 0.07, 0.09]})
    text = json.dumps(document, separators=(",", ":")).encode()
    text += b" " * (-len(text) % 4)
    rest = data[20 + size:]
    path.write_bytes(struct.pack("<4sII", b"glTF", 2, 20 + len(text) + len(rest)) + struct.pack("<I4s", len(text), b"JSON")
                     + text + rest)


def wrapper(name, meta):
    root = "".join(w.title() for w in name.split("_"))
    lines = ["[gd_scene format=3]", "", f'[ext_resource type="PackedScene" path="res://models/neon/{KIT}/{name}.glb" id="1"]',
             "", f'[node name="{root}" type="Node3D"]']
    lines += [f"metadata/{key} = {json.dumps(value)}" for key, value in meta.items()]
    lines += ["", '[node name="Model" parent="." instance=ExtResource("1")]']
    (nk.MODELS / KIT / f"{name}.tscn").write_text("\n".join(lines) + "\n", newline="\n")


def main():
    asked = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else []
    unknown = [a for a in asked if a not in PIECES]
    if unknown:
        raise SystemExit(f"no such model in {KIT}: {unknown}")
    for name in asked or PIECES:
        make, meta = PIECES[name]
        make().save(KIT)
        clear_glass(nk.MODELS / KIT / f"{name}.glb")
        wrapper(name, meta)


main()
