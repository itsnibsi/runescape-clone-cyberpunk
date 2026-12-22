"""Machines kit: everything that moves, or did. Parked and wrecked vehicles, flying craft, robots and creatures.

Vehicles that block a tile use the corner-tile origin of the other kits (long side along x, nose to +x). Flying craft have
their origin at their middle, creature parts at their joint, and both point their nose to -Y. Creatures are built from
parts that `client/models/neon/machines/walker.gd` moves; their scenes are written here (`SCENES`). See nk.py.

    blender -b --python tools/blender/neon/machines.py -- [name ...]
"""

import json
import math
import os
import sys

sys.path.insert(0, os.path.dirname(__file__))
import nk  # noqa: E402
from mathutils import Vector  # noqa: E402

TAU = math.tau


# -- helpers ----------------------------------------------------------------------------------------------------------
def face_out(m, points, inside, colour, uv, lit=False, material="nk_main", uvs=None):
    """A face wound so that it looks away from `inside`."""
    points = [Vector(p) for p in points]
    normal = Vector((0, 0, 0))
    for p, q in zip(points, points[1:] + points[:1]):
        normal += Vector(((p.y - q.y) * (p.z + q.z), (p.z - q.z) * (p.x + q.x), (p.x - q.x) * (p.y + q.y)))
    mid = sum(points, Vector()) / len(points)
    if normal.dot(mid - Vector(inside)) < 0:
        points = points[::-1]
        uvs = uvs[::-1] if uvs else None
    m.face(points, colour, uv, lit, material, uvs)


def loft(m, rings, surface, cap=(True, True), pick=None, edge=1.0):
    """A skin over cross-sections (lists of the same number of points). `pick(segment, strip)` may name another surface
    for a face, or "" to leave it open. Strips of `edge` brightness are the worn highlights."""
    inks = {}

    def ink(spec):
        if spec not in inks:
            inks[spec] = m.surface(spec)
        return inks[spec]

    rings = [[Vector(p) for p in r] for r in rings]
    mids = [sum(r, Vector()) / len(r) for r in rings]
    n = len(rings[0])
    for i in range(len(rings) - 1):
        inside = (mids[i] + mids[i + 1]) / 2
        for k in range(n):
            spec = (pick(i, k) if pick else None)
            if spec == "":
                continue
            colour, uv, lit = ink(spec or surface)
            quad = [rings[i][k], rings[i][(k + 1) % n], rings[i + 1][(k + 1) % n], rings[i + 1][k]]
            pts = []
            for p in quad:
                if not pts or (p - pts[-1]).length > 1e-4:
                    pts.append(p)
            if len(pts) >= 3:
                face_out(m, pts, inside, colour, uv, lit)
    colour, uv, lit = ink(surface)
    for end, other, on in ((0, 1, cap[0]), (-1, -2, cap[1])):
        if on:
            face_out(m, rings[end], mids[other], colour, uv, lit)


def cross_x(x, w0, z0, w1, z1, wm=None, zm=None, y=0.0):
    """A six-sided cross-section at `x`: half width and height at the foot, the waist and the top."""
    wm = max(w0, w1) if wm is None else wm
    zm = (z0 + z1) / 2 if zm is None else zm
    return [(x, y - w0, z0), (x, y - wm, zm), (x, y - w1, z1), (x, y + w1, z1), (x, y + wm, zm), (x, y + w0, z0)]


def cross_y(y, w0, z0, w1, z1, wm=None, zm=None, x=0.0):
    """The same, for a craft whose length runs along y."""
    return [(x + p[1], y, p[2]) for p in cross_x(0, w0, z0, w1, z1, wm, zm)]


def ring(centre, radius, sides, axis="y", squash=1.0):
    """A circle of points, about the y axis (or x, or z)."""
    c = Vector(centre)
    out = []
    for k in range(sides):
        t = (k + 0.5) * TAU / sides
        a, b = math.cos(t) * radius, math.sin(t) * radius * squash
        out.append(c + Vector({"y": (a, 0, b), "x": (0, a, b), "z": (a, b, 0)}[axis]))
    return out


def body_y(m, stations, surface, sides=10, squash=1.0, pick=None, z=0.0):
    """A rounded hull along y from `[(y, radius, z_offset), ...]`."""
    rings = [ring((0, y, z + dz), r, sides, "y", squash) for y, r, dz in stations]
    loft(m, rings, surface, pick=pick)


def flare(m, at, size, colour, power=0.3):
    """A faint glow round a lamp that can be seen from any side."""
    m.halo(at, size, colour, power)
    m.halo(at, size, colour, power, "+x")
    m.pool((at[0], at[1], at[2] - 0.03), size, colour, power)


def wheel(m, at, r, w, hub="galv", tyre="rubber", sides=12, out=0):
    """A wheel on an axle along y; `out` is the side (-1 or 1) its hub cap shows on."""
    x, y, z = at
    m.cyl((x, y, z), r, w, tyre, "y", sides)
    for s in ((-1, 1) if out == 0 else (out,)):
        m.cyl((x, y + s * (w / 2 + 0.012), z), r * 0.58, 0.04, hub, "y", sides)
        m.cyl((x, y + s * (w / 2 + 0.04), z), r * 0.2, 0.05, "black", "y", 6)


def hazard(m, a, b, z, n=6, height=0.14, depth=0.02):
    """Yellow and black blocks in a row from x=a to x=b at y=z[0]."""
    y, zz = z
    step = (b - a) / n
    for i in range(n):
        m.box((a + step * (i + 0.5), y, zz), (step * 0.96, depth, height), "paint_yellow" if i % 2 else "paint_black", 0)


def moss(m, centre, spread, count, size=0.16):
    for _ in range(count):
        x = centre[0] + m.rng.uniform(-spread[0], spread[0])
        y = centre[1] + m.rng.uniform(-spread[1], spread[1])
        z = centre[2] + m.rng.uniform(-spread[2], spread[2])
        s = size * m.rng.uniform(0.5, 1.3)
        m.ball((x, y, z), s, m.rng.choice(["leaf", "leaf", "leaf_dry"]), 6, 3, 0.45)


def tuft(m, x, y, h=0.35, n=6, surface="leaf_dry"):
    for _ in range(n):
        dx, dy = m.rng.uniform(-0.12, 0.12), m.rng.uniform(-0.12, 0.12)
        m.rod((x + dx * 0.3, y + dy * 0.3, 0), (x + dx * 1.4, y + dy * 1.4, h * m.rng.uniform(0.6, 1.2)), 0.018, surface, 3, top=0.002)


# -- parked and wrecked -----------------------------------------------------------------------------------------------
def _car_shell(m, paint, belt, glass_stations, lower, glass="glass", roof=None, missing=()):
    """The lower body from `lower` [(x, w0, z0, w1, z1)], the glasshouse from `glass_stations` [(x, w_roof, z_roof)]."""
    loft(m, [cross_x(*s) for s in lower], paint)
    rings = [cross_x(x, w + 0.13, belt - 0.02, w, z, wm=w + 0.1) for x, w, z in glass_stations]
    last = len(rings) - 2

    def pick(i, k):
        if k == 2:  # the top strip: screens at the ends, roof between
            return glass if i in (0, last) else (roof or paint)
        if k == 5:
            return ""
        return "" if (i, k) in missing else glass

    loft(m, rings, paint, cap=(False, False), pick=pick)
    if glass == "glass":  # a slanting reflection on the screens, so the glass is not a black hole
        for a, b in ((glass_stations[0], glass_stations[1]), (glass_stations[-1], glass_stations[-2])):
            base, top = Vector((a[0], 0, a[2])), Vector((b[0], 0, b[2]))
            lean = Vector((top.z - base.z, 0, base.x - top.x)).normalized()
            if lean.z < 0:
                lean = -lean
            for y0, y1, wide in ((-0.3, 0.05, 0.11), (-0.08, 0.24, 0.04)):
                pts = [base.lerp(top, 0.12) + Vector((0, y0, 0)), base.lerp(top, 0.12) + Vector((0, y0 + wide, 0)),
                       top.lerp(base, 0.12) + Vector((0, y1 + wide, 0)), top.lerp(base, 0.12) + Vector((0, y1, 0))]
                colour, uv, lit = m.surface("#2C4A5C")
                face_out(m, [p + lean * 0.008 for p in pts], (base + top) / 2 - lean, colour, uv, lit)
    for x, w, z in glass_stations[1:-1]:  # pillars
        for s in (-1, 1):
            m.rod((x, s * (w + 0.12), belt), (x, s * (w + 0.005), z), 0.035, paint, 4)
    for a, b in zip(glass_stations, glass_stations[1:]):
        for s in (-1, 1):
            m.rod((a[0], s * (a[1] + 0.005), a[2]), (b[0], s * (b[1] + 0.005), b[2]), 0.03, paint, 4)


def _arches(m, xs, half, r, surface="plastic_black"):
    for x in xs:
        for s in (-1, 1):
            pts = [(x + math.cos(math.radians(a)) * (r + 0.07), s * half, r + math.sin(math.radians(a)) * (r + 0.07))
                   for a in (0, 45, 90, 135, 180)]
            for a, b in zip(pts, pts[1:]):
                m.rod(a, b, 0.05, surface, 4)


def car_wedge():
    """An eighties wedge somebody still drives: red, one grey door, louvres, a spare on the back."""
    m = nk.Model("car_wedge", 11)
    m.push((2.0, 0.5, 0))
    lower = [(2.3, 0.66, 0.34, 0.66, 0.5), (2.05, 0.82, 0.24, 0.8, 0.6), (0.75, 0.86, 0.24, 0.82, 0.86),
             (-1.5, 0.86, 0.24, 0.82, 0.92), (-2.25, 0.82, 0.32, 0.78, 0.96)]
    _car_shell(m, "paint_red", 0.88, [(1.0, 0.66, 0.86), (0.05, 0.6, 1.32), (-0.85, 0.6, 1.32), (-1.75, 0.66, 0.96)], lower)
    for x in (1.45, -1.45):
        for s in (-1, 1):
            wheel(m, (x, s * 0.8, 0.35), 0.35, 0.24, out=s)
    _arches(m, (1.45, -1.45), 0.9, 0.35)
    for s in (-1, 1):  # rub strip and side skirts
        m.box((0, s * 0.87, 0.55), (2.1, 0.04, 0.09), "plastic_black", 0.01)
        m.box((0, s * 0.83, 0.27), (2.0, 0.08, 0.12), "gunmetal", 0.02)
    m.box((0.1, -0.875, 0.66), (0.95, 0.025, 0.36), "panels", 0.005)  # the replaced door
    m.box((0.45, -0.9, 0.74), (0.16, 0.02, 0.04), "steel", 0)
    for s in (-1, 1):
        m.box((2.12, s * 0.48, 0.6), (0.24, 0.36, 0.07), "plastic_black", 0.01)  # pop-up lamps
        m.box((2.31, s * 0.45, 0.42), (0.03, 0.26, 0.08), "glow:warm*2", 0)
        m.box((-2.27, s * 0.5, 0.8), (0.03, 0.4, 0.1), "glow:red*2", 0)
    m.box((2.3, 0, 0.3), (0.1, 1.4, 0.1), "plastic_black", 0.02)
    m.box((-2.26, 0, 0.42), (0.12, 1.66, 0.16), "plastic_black", 0.03)
    m.box((-2.3, 0, 0.8), (0.02, 0.5, 0.12), "paint_white", 0)
    for i in range(4):  # rear louvres
        x = -1.0 - i * 0.2
        z = 1.33 - max(0, -0.85 - x) * 0.4
        m.box((x, 0, z + 0.02), (0.1, 1.12, 0.025), "plastic_black", 0, turn=(0, -14, 0))
    for s in (-1, 1):
        m.rod((-2.0, s * 0.55, 0.92), (-2.12, s * 0.55, 1.16), 0.03, "gunmetal")
    m.box((-2.14, 0, 1.18), (0.3, 1.5, 0.05), "paint_black", 0.01, turn=(0, -6, 0))
    for k in (-1, 0, 1):
        m.box((1.35, k * 0.16 - 0.1, 0.78), (0.5, 0.07, 0.03), "black", 0, turn=(0, -9, 0))
    m.rod((-0.8, 0.5, 1.33), (-1.3, 0.5, 2.0), 0.008, "galv", 3)
    m.cable((2.3, -0.3, 0.3), (2.6, -0.45, 0.02), 0.05, 0.016)
    m.sign("sticker_eye", (-1.2, -0.875, 0.7), width=0.22, housing=None, power=0)
    m.sign("sticker_volt", (1.0, -0.87, 0.66), width=0.2, housing=None, power=0)
    return m.pop()


def _kei_body(m, paint, lower_paint, glass="glass", missing=()):
    """The boxy little van: cab at +x, a tall load box behind."""
    loft(m, [cross_x(*s) for s in [(2.15, 0.7, 0.42, 0.7, 0.9), (2.05, 0.82, 0.3, 0.8, 1.02), (-2.1, 0.82, 0.3, 0.8, 1.02),
                                   (-2.2, 0.76, 0.4, 0.76, 1.0)]], lower_paint)
    _car_shell(m, paint, 1.02, [(2.08, 0.7, 1.06), (1.8, 0.68, 1.85), (0.75, 0.68, 1.9), (0.72, 0.68, 1.9)], [
        (0.72, 0.8, 1.0, 0.8, 1.02), (0.7, 0.8, 1.0, 0.8, 1.02)], glass=glass, missing=missing)
    loft(m, [cross_x(*s) for s in [(0.72, 0.8, 1.0, 0.72, 1.92), (-2.0, 0.8, 1.0, 0.72, 1.92), (-2.18, 0.76, 1.0, 0.66, 1.82)]],
         paint)


def car_boxy():
    """A kei van that hauls for a living: roof rack, roped load, a ladder."""
    m = nk.Model("car_boxy", 12)
    m.push((2.0, 0.5, 0))
    _kei_body(m, "paint_teal", "paint_white")
    for x in (1.45, -1.4):
        for s in (-1, 1):
            wheel(m, (x, s * 0.78, 0.33), 0.33, 0.22, hub="paint_white", out=s)
    _arches(m, (1.45, -1.4), 0.87, 0.33, "gunmetal")
    for x in (-1.9, -0.9, 0.1):
        m.box((x, 0, 2.02), (0.07, 1.5, 0.05), "galv", 0)
        for s in (-1, 1):
            m.rod((x, s * 0.66, 1.9), (x, s * 0.66, 2.02), 0.025, "galv")
    for s in (-1, 1):
        m.box((-0.9, s * 0.72, 2.07), (2.3, 0.05, 0.05), "galv", 0)
    m.box((-1.45, 0.05, 2.24), (0.85, 1.0, 0.36), "tarp_orange", 0.12, turn=6)
    m.box((-0.4, -0.2, 2.18), (0.75, 0.6, 0.28), "wood", 0.02, turn=-9)
    m.cyl((-0.35, 0.38, 2.2), 0.17, 0.8, "plastic_blue", "x", 10)
    for x in (-1.6, -1.25):
        m.cable((x, -0.72, 2.05), (x, 0.72, 2.05), -0.45, 0.014, surface="cloth_cream")
    for y in (-0.24, 0.24):  # ladder up the back
        m.rod((-2.26, y, 0.5), (-2.22, y, 2.05), 0.02, "steel")
    for i in range(5):
        m.rod((-2.25, -0.24, 0.65 + i * 0.3), (-2.23, 0.24, 0.65 + i * 0.3), 0.015, "steel", 4)
    for s in (-1, 1):
        m.box((2.16, s * 0.5, 0.74), (0.05, 0.22, 0.16), "glow:warm*2", 0)
        m.box((-2.23, s * 0.6, 0.85), (0.04, 0.14, 0.24), "glow:red*2", 0)
        m.rod((1.9, s * 0.82, 1.15), (2.02, s * 1.0, 1.25), 0.015, "black", 4)
        m.box((2.02, s * 1.02, 1.3), (0.07, 0.1, 0.18), "plastic_black", 0.02)
    m.box((2.17, 0, 0.5), (0.1, 1.5, 0.16), "gunmetal", 0.03)
    m.box((2.18, 0, 0.78), (0.02, 0.5, 0.14), "black", 0)
    m.box((-0.1, -0.815, 1.42), (1.45, 0.025, 0.72), "paint_teal", 0.005)
    m.sign("shop_parts", (-0.6, -0.84, 1.5), width=1.5, housing=None, power=0)
    m.box((-1.75, -0.82, 1.35), (0.45, 0.02, 0.4), "panels_olive", 0)
    m.box((0.55, -0.835, 1.2), (0.16, 0.02, 0.04), "steel", 0)
    return m.pop()


def car_taxi():
    """A city cab with the meter still running: yellow, chequers, a roof lamp and a speaker."""
    m = nk.Model("car_taxi", 13)
    m.push((2.0, 0.5, 0))
    lower = [(2.28, 0.72, 0.34, 0.7, 0.66), (2.1, 0.86, 0.26, 0.82, 0.76), (0.9, 0.88, 0.26, 0.84, 0.95),
             (-1.45, 0.88, 0.26, 0.84, 0.97), (-2.25, 0.82, 0.34, 0.78, 0.9)]
    _car_shell(m, "paint_yellow", 0.94, [(1.05, 0.66, 0.93), (0.45, 0.63, 1.5), (-1.05, 0.63, 1.52), (-1.6, 0.66, 0.97)], lower)
    for x in (1.45, -1.45):
        for s in (-1, 1):
            wheel(m, (x, s * 0.8, 0.34), 0.34, 0.24, hub="steel", out=s)
    _arches(m, (1.45, -1.45), 0.91, 0.34)
    for s in (-1, 1):
        for i in range(20):
            x = -1.0 + i * 0.1
            m.box((x, s * 0.89, 0.66 + (i % 2) * 0.09), (0.1, 0.02, 0.09), "paint_black", 0)
        m.box((2.26, s * 0.5, 0.56), (0.05, 0.3, 0.13), "glow:warm*2", 0)
        m.box((-2.27, s * 0.55, 0.72), (0.03, 0.3, 0.12), "glow:red*2", 0)
    m.box((-0.3, 0, 1.6), (0.3, 0.8, 0.16), "plastic_black", 0.02)
    m.box((-0.3, 0, 1.72), (0.22, 0.66, 0.14), "glow:amber*3", 0.0)
    m.box((-0.3, 0, 1.81), (0.26, 0.7, 0.04), "plastic_black", 0.01)
    flare(m, (-0.3, 0, 1.72), 0.7, "amber", 0.18)
    m.cyl((0.15, 0.4, 1.66), 0.12, 0.24, "galv", "x", 10, top=0.05)
    m.box((-0.9, -0.2, 1.6), (0.35, 0.4, 0.1), "paint_grey", 0.03)
    m.box((2.3, 0, 0.36), (0.14, 1.66, 0.14), "steel", 0.04)
    m.box((-2.28, 0, 0.46), (0.14, 1.66, 0.14), "steel", 0.04)
    for i in range(5):
        m.box((2.29, -0.24 + i * 0.12, 0.56), (0.03, 0.05, 0.12), "black", 0)
    m.box((-1.9, 0.0, 0.98), (0.5, 1.0, 0.025), "paint_white", 0)
    m.sign("poster_volt", (-1.5, -0.905, 0.6), width=0.3, housing=None, power=0)
    m.sign("way_market", (0.0, -0.9, 0.55), width=0.7, housing=None, power=0)
    return m.pop()


def _stripped(m, burnt):
    lower = [(2.2, 0.68, 0.3, 0.68, 0.56), (2.0, 0.84, 0.2, 0.8, 0.66), (0.85, 0.86, 0.2, 0.82, 0.9),
             (-1.5, 0.86, 0.2, 0.82, 0.92), (-2.2, 0.8, 0.3, 0.76, 0.86)]
    paint = "paint_black" if burnt else "rust"
    gaps = [(i, k) for i in range(3) for k in (0, 1, 3, 4)]
    _car_shell(m, "rust", 0.9, [(1.0, 0.66, 0.9), (0.4, 0.62, 1.38), (-0.9, 0.62, 1.34), (-1.6, 0.66, 0.92)], lower,
               glass="black", missing=gaps)
    m.box((-0.25, 0, 0.93), (2.3, 1.45, 0.03), "black", 0)
    for y in (-0.38, 0.38):  # seat frames
        m.box((-0.15, y, 1.06), (0.1, 0.48, 0.3), "rust", 0.02, turn=(0, -14, 0))
        for z in (1.02, 1.14):
            m.box((-0.08, y, z), (0.04, 0.4, 0.04), "steel", 0)
    m.lathe((0.6, -0.36, 1.08), [(0.17, 0), (0.2, 0.02), (0.17, 0.04)], "gunmetal", 10)
    return paint


def wreck_car():
    """Burnt out and picked clean: two wheels gone, up on blocks, the hood standing open over an empty bay."""
    m = nk.Model("wreck_car", 14)
    m.push((2.0, 0.5, 0))
    m.push((0, 0, 0.02), (2.5, 2.0, 0))
    _stripped(m, True)
    wheel(m, (-1.45, -0.78, 0.3), 0.3, 0.22, hub="rust", out=-1)
    wheel(m, (-1.45, 0.78, 0.3), 0.3, 0.22, hub="rust", out=1)
    for s in (-1, 1):
        m.cyl((1.45, s * 0.8, 0.34), 0.16, 0.08, "rust", "y", 8)
    m.box((1.5, 0, 0.83), (0.85, 1.25, 0.03), "black", 0, turn=(0, 14, 0))  # empty engine bay
    for y in (-0.3, 0.1, 0.4):
        m.pipe([(1.2, y, 0.86), (1.55, y + 0.12, 0.98), (1.85, y - 0.05, 0.76)], 0.035, "rust", 5)
    m.box((1.33, 0, 1.36), (0.07, 1.4, 0.86), "paint_black", 0.01, turn=(0, -32, 0))  # hood stood open
    m.box((1.35, 0.1, 1.42), (0.075, 0.6, 0.4), "rust", 0, turn=(0, -32, 0))
    m.rod((1.95, 0.6, 0.72), (1.45, 0.6, 1.5), 0.015, "steel", 4)
    for x in (-0.3, 0.3):  # soot and patches
        m.box((x, -0.865, 0.6), (0.4, 0.02, 0.4), "paint_black", 0)
    m.box((-1.0, -0.87, 0.62), (0.5, 0.02, 0.3), "rust", 0, turn=(0, 8, 0))
    m.sign("graffiti_1", (-0.15, -0.885, 0.6), width=1.1, housing=None, power=0)
    m.box((-2.0, 0.1, 1.02), (0.55, 1.2, 0.05), "rust", 0.01, turn=(0, -22, 0))
    m.pop()
    for s in (-1, 1):  # blocks under the front
        m.box((1.35, s * 0.7, 0.09), (0.45, 0.24, 0.18), "concrete", 0.02, turn=m.rng.uniform(-12, 12))
        m.box((1.4, s * 0.7, 0.24), (0.34, 0.22, 0.12), "brick", 0.01, turn=m.rng.uniform(-20, 20))
    m.cyl((2.3, -0.7, 0.07), 0.28, 0.14, "rubber", sides=12)
    m.box((0.5, -1.05, 0.04), (0.7, 0.3, 0.05), "rust", 0.01, turn=17)
    for _ in range(14):
        m.box((m.rng.uniform(-2, 2.2), m.rng.uniform(-0.98, -0.9), 0.015), (0.06, 0.08, 0.02), "glass", 0, turn=m.rng.uniform(0, 90))
    return m.pop()


def wreck_car_moss():
    """One the weeds have taken: rust under moss, a young bush where the engine was."""
    m = nk.Model("wreck_car_moss", 15)
    m.push((2.0, 0.5, 0))
    m.push((0, 0, -0.16), (-4.0, -2.0, 4))
    _stripped(m, False)
    for x in (1.45, -1.45):
        for s in (-1, 1):
            wheel(m, (x, s * 0.78, 0.3), 0.32, 0.22, hub="rust", out=s)
    _arches(m, (1.45, -1.45), 0.88, 0.32, "rust")
    moss(m, (-0.3, 0.05, 1.38), (0.75, 0.55, 0.03), 22, 0.2)
    moss(m, (-1.85, 0.0, 0.93), (0.4, 0.65, 0.02), 12, 0.2)
    moss(m, (1.5, 0.2, 0.82), (0.45, 0.4, 0.08), 14, 0.22)
    moss(m, (0, -0.86, 0.45), (1.9, 0.03, 0.2), 12, 0.12)
    m.pop()
    for a, b, c in ((1.6, 0.25, 1.75), (1.85, -0.05, 1.5), (1.4, 0.45, 1.45)):
        m.rod((1.55, 0.2, 0.6), (a, b, c), 0.03, "wood", 4, top=0.008)
        moss(m, (a, b, c), (0.15, 0.15, 0.12), 7, 0.17)
    for s in range(7):  # a vine over the roof
        a = (0.3 - s * 0.12, -0.9 + s * 0.04, 0.2 + s * 0.2)
        moss(m, a, (0.05, 0.02, 0.06), 2, 0.09)
    for x, y in ((2.35, -0.75), (-2.3, -0.8), (-1.0, -0.98), (0.6, -0.98), (2.3, 0.9), (-2.2, 0.95), (0.0, 1.0)):
        tuft(m, x, y, 0.42, 9, m.rng.choice(["leaf", "leaf_dry"]))
    return m.pop()


def wreck_van():
    """Somebody lives here: a van on its rims with a stovepipe, a solar panel, an awning and the light on."""
    m = nk.Model("wreck_van", 16)
    m.push((2.0, 1.0, 0))
    m.push((0, 0.25, -0.1), (0, 0, 0))
    _kei_body(m, "paint_green", "rust", glass="black")
    for x in (1.45, -1.4):
        for s in (-1, 1):
            wheel(m, (x, s * 0.78, 0.28), 0.3, 0.24, hub="rust", out=s)
    _arches(m, (1.45, -1.4), 0.87, 0.3, "rust")
    m.window((-0.65, -0.82, 1.45), 1.15, 0.62, cells=(2, 1), lit=1.0, frame="wood")
    m.box((0.32, -0.83, 1.1), (0.55, 0.04, 1.45), "black", 0)  # the door, open behind a curtain
    for i in range(5):
        m.box((0.13 + i * 0.095, -0.85 - (i % 2) * 0.03, 1.13), (0.1, 0.03, 1.35), "cloth_red", 0.01)
    m.rod((0.02, -0.87, 1.84), (0.62, -0.87, 1.84), 0.018, "galv", 4)
    m.box((-1.75, -0.825, 1.35), (0.55, 0.03, 0.7), "corrugated_rust", 0)
    m.box((1.85, -0.73, 1.45), (0.4, 0.05, 0.42), "wood", 0, turn=(0, 0, -6))  # boarded cab window
    m.pipe([(-1.55, 0.3, 1.9), (-1.55, 0.3, 2.45), (-1.45, 0.3, 2.62)], 0.07, "gunmetal", 8)
    m.cyl((-1.42, 0.3, 2.68), 0.13, 0.05, "rust", sides=8)
    m.halo((-1.3, 0.3, 2.95), 0.7, "white", 0.05)
    for x in (-0.55, 0.45):
        m.box((x, 0.05, 2.07), (0.92, 1.25, 0.05), "black", 0, turn=(-14, 0, 0))
        for k in (-1, 0, 1):
            m.box((x + k * 0.28, 0.05, 2.102), (0.015, 1.2, 0.006), "galv", 0, turn=(-14, 0, 0))
    m.rod((-0.05, 0.45, 1.9), (-0.05, 0.4, 2.0), 0.03, "steel")
    m.cyl((1.25, 0.1, 2.15), 0.27, 0.45, "plastic_blue", sides=10)
    m.cyl((1.25, 0.1, 2.4), 0.29, 0.05, "plastic_black", sides=10)
    m.cable((0.45, 0.6, 2.0), (1.2, 0.84, 0.6), 0.2, 0.018, 2)
    m.pop()
    # awning on two poles, over the door side
    m.quad((-1.4, -1.32, 1.78), (0.95, -1.36, 1.72), (0.95, -0.52, 2.0), (-1.4, -0.52, 2.02), "tarp_orange", True)
    m.quad((-1.4, -1.34, 1.66), (0.95, -1.38, 1.6), (0.95, -1.36, 1.72), (-1.4, -1.32, 1.78), "tarp_blue", True)
    for x in (-1.36, 0.9):
        m.rod((x, -1.33, 0), (x, -1.33, 1.76), 0.03, "galv")
    m.box((0.35, -0.95, 0.09), (0.7, 0.42, 0.18), "wood", 0.02)  # step
    m.cyl((-0.75, -1.1, 0.2), 0.16, 0.4, "rust", sides=10)  # brazier
    m.cyl((-0.75, -1.1, 0.41), 0.13, 0.02, "glow:amber*3", sides=8)
    m.halo((-0.75, -1.12, 0.52), 0.55, "amber", 0.25)
    m.box((-1.45, -1.05, 0.22), (0.42, 0.4, 0.06), "plastic_red", 0.02)
    for x in (-1.6, -1.3):
        m.rod((x, -1.05, 0), (x, -1.05, 0.2), 0.025, "steel", 4)
    for i, x in enumerate((1.6, 1.95, 2.3)):
        m.lathe((x, -1.1, 0), [(0.1, 0), (0.15, 0.24), (0.16, 0.26)], "brick" if i != 1 else "paint_grey", 8)
        moss(m, (x, -1.1, 0.34), (0.08, 0.08, 0.06), 5, 0.1)
    m.sign("poster_tidewell", (-1.3, -0.6, 0.9), width=0.35, housing=None, power=0)
    m.pool((0.0, -1.1, 0), 2.6, "warm", 0.16)
    m.light((-0.3, -1.05, 1.5), "warm", 0.9, 3.5)
    return m.pop()


def wreck_bus():
    """A city bus gone to ground at a slant: half its windows boarded, a few lit by whoever moved in."""
    m = nk.Model("wreck_bus", 17)
    m.push((4.5, 1.0, 0))
    m.push((0, 0, -0.55), (0, -3.0, 0))
    loft(m, [cross_x(*s) for s in [(4.75, 1.0, 0.5, 0.96, 1.45), (4.55, 1.16, 0.3, 1.14, 1.5), (-4.6, 1.16, 0.3, 1.14, 1.5),
                                   (-4.8, 1.05, 0.5, 1.02, 1.45)]], "paint_white")
    for s in (-1, 1):  # livery and belt
        m.box((0, s * 1.165, 1.22), (9.1, 0.02, 0.28), "paint_blue", 0)
        m.box((0, s * 1.17, 0.98), (9.1, 0.02, 0.07), "paint_orange", 0)
    m.box((0, 0, 2.05), (9.1, 1.9, 1.1), "black", 0)  # inside
    loft(m, [cross_x(*s) for s in [(4.6, 1.08, 2.5, 0.8, 2.85), (4.4, 1.18, 2.48, 0.92, 2.95), (-4.5, 1.18, 2.48, 0.92, 2.95),
                                   (-4.75, 1.05, 2.5, 0.8, 2.82)]], "paint_white")
    for i in range(9):
        x = -4.45 + i * 1.11
        for s in (-1, 1):
            m.box((x, s * 1.12, 1.98), (0.13, 0.1, 1.05), "paint_white", 0.01)
            m.box((x + 0.55, s * 1.1, 1.5), (0.98, 0.1, 0.07), "gunmetal", 0)
    m.box((4.63, 1.0, 1.98), (0.13, 0.2, 1.05), "paint_white", 0.01)
    m.box((4.63, -1.0, 1.98), (0.13, 0.2, 1.05), "paint_white", 0.01)
    faces = {0: "board", 1: "lit", 2: "glass", 3: "broken", 4: "lit", 5: "board", 6: "glass", 7: "door"}
    for i, kind in faces.items():
        x = -3.9 + i * 1.11
        if kind == "lit":
            m.window((x, -1.12, 2.0), 0.96, 0.92, cells=(1, 1), lit=1.0, frame="gunmetal")
        elif kind == "glass":
            m.box((x, -1.1, 2.0), (0.98, 0.04, 0.95), "glass", 0)
            m.rod((x - 0.3, -1.125, 1.7), (x + 0.2, -1.125, 2.3), 0.008, "galv", 3)
        elif kind == "broken":
            m.face([Vector((x - 0.49, -1.11, 1.52)), Vector((x + 0.1, -1.11, 1.52)), Vector((x - 0.49, -1.11, 2.1))],
                   nk.linear("#10161B"), ((nk.GLASS + 0.5) / 16, 0.3))
        elif kind == "board":
            m.box((x, -1.13, 2.0), (0.96, 0.05, 0.9), "wood", 0.01, turn=(0, m.rng.uniform(-4, 4), 0))
            m.box((x, -1.17, 2.0), (1.1, 0.04, 0.12), "wood", 0, turn=(0, 32, 0))
        else:  # the door, one leaf hanging
            m.box((x, -1.1, 1.45), (1.0, 0.06, 2.1), "black", 0)
            m.box((x + 0.36, -1.3, 1.4), (0.07, 0.42, 1.95), "paint_blue", 0.01, turn=(0, 4, 24))
            for k in range(3):
                m.box((x, -1.2 - (2 - k) * 0.16, 0.62 + k * 0.17), (0.9, 0.2, 0.06), "steel", 0.01)
        m.window((x, 1.13, 2.0), 0.96, 0.92, facing="+y", lit=0.3, frame=None)
    m.window((4.64, 0, 2.0), 1.7, 0.9, facing="+x", cells=(2, 1), lit=0.0)
    m.sign("ticker_line", (0.4, -1.16, 2.72), width=4.6, housing="black", power=0.5, depth=0.08)
    for x in (3.1, -3.0):
        for s in (-1, 1):
            wheel(m, (x, s * 1.05, 0.62), 0.55, 0.34, hub="rust", out=s)
    _arches(m, (3.1, -3.0), 1.19, 0.57, "gunmetal")
    for s in (-1, 1):
        m.box((4.77, s * 0.72, 0.92), (0.05, 0.3, 0.2), "glass" if s < 0 else "glow:warm*2", 0)
        m.rod((4.6, s * 1.15, 2.4), (4.95, s * 1.35, 2.2), 0.025, "black", 4)
        m.box((4.95, s * 1.36, 2.05), (0.1, 0.14, 0.34), "plastic_black", 0.02)
    m.box((4.8, 0, 0.55), (0.14, 2.1, 0.24), "gunmetal", 0.04)
    # roof: a patched tarp, a water tank, a solar panel, a washing line, weeds
    m.box((-2.6, 0.05, 2.99), (2.1, 1.95, 0.07), "tarp_blue", 0.03, turn=4)
    for x, y in ((-3.5, -0.8), (-1.8, 0.7), (-1.7, -0.75)):
        m.box((x, y, 3.06), (0.36, 0.22, 0.14), "brick", 0.02, turn=m.rng.uniform(0, 90))
    m.cyl((0.1, 0.25, 3.3), 0.42, 0.75, "corrugated_rust", sides=12)
    m.lathe((0.1, 0.25, 3.68), [(0.45, 0), (0.05, 0.14)], "rust", 12)
    m.box((2.0, 0.0, 3.14), (1.4, 1.2, 0.05), "black", 0, turn=(-16, 0, 0))
    for k in (-0.35, 0, 0.35):
        m.box((2.0 + k, 0.0, 3.172), (0.015, 1.16, 0.006), "galv", 0, turn=(-16, 0, 0))
    for x in (1.0, 3.6):
        m.rod((x, -0.75, 2.9), (x, -0.75, 3.6), 0.025, "galv")
    m.cable((1.0, -0.75, 3.56), (3.6, -0.75, 3.56), 0.12, 0.01)
    for x, c in ((1.5, "cloth_red"), (2.1, "cloth_cream"), (2.75, "cloth_black")):
        m.quad((x, -0.77, 3.02), (x + 0.42, -0.77, 3.0), (x + 0.42, -0.75, 3.45), (x, -0.75, 3.47), c, True)
    m.fan_unit((-0.9, -0.55, 3.18), 0.7)
    moss(m, (-4.0, 0.2, 2.95), (0.45, 0.6, 0.02), 14, 0.22)
    moss(m, (3.9, 0.5, 2.95), (0.4, 0.4, 0.02), 8, 0.2)
    m.sign("graffiti_2", (-3.1, -1.185, 0.9), width=1.4, housing=None, power=0)
    m.sign("poster_missing", (1.3, -1.185, 0.95), width=0.36, housing=None, power=0)
    m.pop()
    for _ in range(16):  # earth banked against the sunk end
        x = m.rng.uniform(-4.7, -1.5)
        m.ball((x, m.rng.choice([-1.15, 1.15]) + m.rng.uniform(-0.1, 0.1), 0.0), m.rng.uniform(0.2, 0.34), "soil", 7, 3, 0.6)
    for x in (-4.6, -3.7, -2.4, -0.4, 1.9, 4.5):
        tuft(m, x, -1.32, 0.45, 8)
    moss(m, (-4.2, -1.2, 0.2), (0.4, 0.05, 0.1), 6, 0.18)
    return m.pop()


def truck_hauler():
    """A cab-over six-wheeler that has been repaired in every colour it could find."""
    m = nk.Model("truck_hauler", 18)
    m.push((3.5, 1.0, 0))
    m.box((-0.3, 0, 0.85), (7.2, 1.5, 0.28), "gunmetal", 0.03)
    for x in (2.85, -1.5, -2.85):
        for s in (-1, 1):
            wheel(m, (x, s * 0.97, 0.55), 0.55, 0.38, hub="rust" if x < 0 else "paint_white", out=s)
        m.cyl((x, 0, 0.55), 0.09, 1.9, "steel", "y", 8)
    # cab
    loft(m, [cross_x(*s) for s in [(3.85, 1.05, 0.85, 1.05, 1.9), (3.95, 1.12, 0.95, 1.12, 1.8), (2.2, 1.14, 0.95, 1.14, 1.9)]],
         "paint_orange")
    loft(m, [cross_x(*s) for s in [(3.88, 1.08, 1.85, 0.94, 2.85), (3.6, 1.1, 1.85, 0.96, 2.95), (2.2, 1.14, 1.85, 1.0, 2.95)]],
         "paint_orange")
    for y in (-0.5, 0.5):
        m.box((3.86, y, 2.36), (0.06, 0.92, 0.66), "glass", 0, turn=(0, -5, 0))
        m.rod((3.93, y - 0.3, 2.1), (3.95, y + 0.1, 2.45), 0.012, "black", 3)
    for s in (-1, 1):
        m.box((3.15, s * 1.09, 2.33), (0.9, 0.06, 0.6), "glass", 0)
        m.box((3.0, s * 1.14, 1.45), (1.0, 0.04, 0.85), "panels_white" if s < 0 else "paint_orange", 0.01)
        m.box((2.72, s * 1.18, 1.68), (0.2, 0.03, 0.05), "black", 0)
        m.box((3.97, s * 0.82, 1.15), (0.06, 0.34, 0.2), "glow:warm*3", 0)
        m.rod((3.7, s * 1.15, 2.5), (4.05, s * 1.35, 2.55), 0.025, "black", 4)
        m.box((4.07, s * 1.37, 2.3), (0.1, 0.16, 0.5), "plastic_black", 0.02)
        m.box((3.25, s * 1.13, 0.62), (0.3, 0.2, 0.06), "steel", 0.01)
        m.box((2.85, s * 1.18, 1.14), (1.3, 0.06, 0.12), "gunmetal", 0.02)
    m.box((4.0, 0, 0.82), (0.22, 2.3, 0.3), "gunmetal", 0.04)
    hazard_n = 10
    for i in range(hazard_n):
        m.box((4.12, -1.05 + i * 0.233, 0.82), (0.02, 0.22, 0.2), "paint_yellow" if i % 2 else "paint_black", 0)
    for y in (-0.55, -0.3, -0.05, 0.2, 0.45):
        m.box((3.98, y + 0.05, 1.45), (0.03, 0.14, 0.4), "black", 0)
    for y in (-0.8, -0.4, 0, 0.4, 0.8):
        m.box((3.75, y, 3.03), (0.14, 0.16, 0.12), "plastic_black", 0.01)
        m.box((3.83, y, 3.03), (0.02, 0.1, 0.07), "glow:amber*3", 0)
    m.box((2.75, 0, 3.1), (0.9, 1.8, 0.28), "corrugated_blue", 0.08)
    for y in (-0.95, 0.95):
        m.pipe([(2.0, y, 1.0), (2.05, y * 0.9, 1.4), (2.05, y * 0.9, 3.4)], 0.09, "rust", 8)
        m.cyl((2.05, y * 0.9, 3.46), 0.12, 0.12, "gunmetal", sides=8)
    # bed: a patched container and roped cargo
    m.box((-1.55, 0, 1.07), (4.7, 2.3, 0.16), "wood", 0.02)
    m.box((-2.55, 0, 2.08), (2.55, 2.15, 1.85), "corrugated_blue", 0.04)
    for x in (-3.8, -2.55, -1.3):
        for s in (-1, 1):
            m.box((x, s * 1.09, 2.08), (0.1, 0.08, 1.9), "gunmetal", 0.01)
    m.box((-3.1, -1.09, 2.3), (0.9, 0.03, 0.8), "corrugated_rust", 0)
    m.box((-2.0, -1.095, 1.55), (0.7, 0.03, 0.55), "panels_olive", 0)
    m.sign("shop_general", (-2.5, -1.12, 2.62), width=1.9, housing=None, power=0)
    m.sign("graffiti_0", (-2.35, -1.11, 1.75), width=1.2, housing=None, power=0)
    m.box((-3.83, 0, 2.08), (0.05, 1.9, 1.7), "paint_grey", 0)
    for y in (-0.3, 0.3):
        m.rod((-3.88, y, 1.25), (-3.88, y, 2.9), 0.025, "steel", 4)
    m.box((-2.9, 0.2, 3.1), (0.9, 1.4, 0.22), "tarp_green", 0.09, turn=8)
    m.cyl((-1.9, -0.2, 3.14), 0.14, 1.6, "rubber", "y", 10)
    m.box((-0.45, 0.45, 1.55), (1.1, 1.1, 0.8), "wood", 0.03, turn=5)
    m.box((-0.35, -0.55, 1.45), (0.9, 0.8, 0.6), "paint_green", 0.05, turn=-7)
    for y in (-0.7, -0.35):
        m.cyl((0.6, y, 1.53), 0.17, 0.75, "paint_red", sides=10)
    m.cyl((0.65, 0.5, 1.45), 0.45, 0.28, "rubber", sides=12)
    m.cyl((0.65, 0.5, 1.6), 0.2, 0.05, "rust", sides=10)
    m.box((-0.4, 0.2, 2.02), (1.3, 1.5, 0.14), "tarp_orange", 0.06, turn=12)
    for x in (-0.8, -0.05):
        m.cable((x, -1.14, 1.12), (x, 1.14, 1.12), -1.05, 0.016, surface="cloth_cream")
    for s in (-1, 1):
        m.box((-0.3, s * 1.13, 1.3), (2.1, 0.06, 0.32), "paint_green", 0.01)
        m.box((-3.92, s * 0.85, 0.92), (0.05, 0.3, 0.16), "glow:red*2", 0)
        m.box((-2.85, s * 1.2, 1.14), (1.5, 0.3, 0.06), "rust", 0.01)
        m.box((-3.6, s * 1.18, 0.6), (0.03, 0.36, 0.6), "rubber", 0)
    m.cyl((0.6, -0.95, 0.7), 0.28, 1.1, "steel", "x", 12)
    return m.pop()


def loader():
    """A sit-in cargo mech, parked with its claws half raised: the town's strongest worker."""
    m = nk.Model("loader", 19)
    m.push((1.0, 1.05, 0))
    for s in (-1, 1):
        x = s * 0.72
        m.box((x, -0.2, 0.11), (0.62, 1.05, 0.22), "gunmetal", 0.06)  # foot
        for dx in (-0.18, 0.18):
            m.box((x + dx, -0.78, 0.08), (0.2, 0.22, 0.16), "steel", 0.04)
        m.cyl((x, 0.05, 0.36), 0.17, 0.42, "black", "x", 10)
        m.rod((x, 0.05, 0.36), (x, 0.42, 1.05), 0.17, "paint_yellow", 8)  # shin
        m.rod((x, -0.3, 0.3), (x, 0.22, 0.95), 0.06, "galv", 8)  # piston
        m.cyl((x, 0.43, 1.08), 0.2, 0.46, "black", "x", 10)
        m.rod((x, 0.43, 1.08), (x * 0.8, 0.12, 1.52), 0.21, "paint_yellow", 8)  # thigh
        m.box((x, -0.02, 1.12), (0.3, 0.08, 0.34), "paint_black", 0.02, turn=(20, 0, 0))
    m.box((0, 0.12, 1.58), (1.45, 0.75, 0.38), "gunmetal", 0.07)
    # cockpit: a floor, a back, side walls, seat and a cage
    m.box((0, -0.12, 1.82), (1.2, 0.95, 0.14), "paint_yellow", 0.04)
    hazard(m, -0.6, 0.6, (-0.61, 1.82), 8, 0.12)
    for s in (-1, 1):
        m.box((s * 0.55, -0.05, 2.05), (0.16, 0.85, 0.42), "paint_yellow", 0.05)
    m.box((0, 0.3, 2.3), (1.2, 0.18, 0.95), "paint_yellow", 0.05)
    m.box((0, 0.1, 1.99), (0.55, 0.45, 0.12), "cloth_black", 0.04)
    m.box((0, 0.3, 2.35), (0.5, 0.12, 0.65), "cloth_black", 0.05, turn=(-8, 0, 0))
    m.box((0, 0.27, 2.82), (0.26, 0.12, 0.2), "cloth_red", 0.04)
    m.box((0, -0.5, 2.05), (0.62, 0.14, 0.3), "panels_dark", 0.03, turn=(25, 0, 0))
    m.sign("screen_bars", (0.02, -0.565, 2.1), width=0.36, housing="black", power=1.2, depth=0.03, tilt=-25)
    for x in (-0.3, 0.3):
        m.rod((x, -0.3, 2.0), (x, -0.36, 2.28), 0.022, "steel", 5)
        m.ball((x, -0.36, 2.3), 0.05, "plastic_red", 6, 4)
    for s in (-1, 1):  # roll cage
        m.pipe([(s * 0.6, -0.52, 1.9), (s * 0.57, -0.36, 3.05), (s * 0.57, 0.35, 3.18), (s * 0.57, 0.42, 2.7)], 0.045, "gunmetal", 6)
    for y, z in ((-0.36, 3.05), (0.35, 3.18)):
        m.rod((-0.57, y, z), (0.57, y, z), 0.045, "gunmetal", 6)
    m.box((0, 0.0, 3.17), (1.1, 0.5, 0.05), "corrugated_rust", 0.01, turn=(10, 0, 0))
    for x in (-0.4, 0.4):
        m.box((x, -0.42, 3.06), (0.2, 0.14, 0.13), "plastic_black", 0.03)
        m.box((x, -0.5, 3.06), (0.14, 0.02, 0.08), "glow:warm*3", 0)
    m.cyl((0.3, 0.25, 3.3), 0.09, 0.1, "pulse:amber*4", sides=8)
    m.cyl((0.3, 0.25, 3.37), 0.1, 0.03, "gunmetal", sides=8)
    flare(m, (0.3, 0.25, 3.31), 0.6, "amber", 0.18)
    # engine pack
    m.box((0, 0.66, 2.05), (1.25, 0.52, 0.95), "paint_grey", 0.08)
    m.vent((0, 0.93, 2.2), (0.8, 0.4), "+y")
    for x in (-0.45, 0.45):
        m.pipe([(x, 0.75, 2.5), (x, 0.82, 2.9), (x, 0.82, 3.35)], 0.075, "rust", 8)
        m.cyl((x, 0.82, 3.4), 0.095, 0.09, "black", sides=8)
    m.cyl((-0.68, 0.68, 1.95), 0.17, 0.6, "paint_red", sides=10)
    m.cable((0.6, 0.7, 1.6), (0.75, 0.2, 2.45), -0.1, 0.03, 3)
    # arms: shoulder, upper, elbow, forearm, three-fingered claw
    for s, lift in ((-1, 0.0), (1, 0.35)):
        sh = Vector((s * 0.92, 0.2, 2.45))
        el = Vector((s * 1.2, -0.1, 1.78 + lift * 0.6))
        wr = Vector((s * 1.12, -0.72, 1.3 + lift * 1.6))
        m.cyl(sh, 0.27, 0.42, "gunmetal", "x", 12)
        m.box(sh + Vector((s * 0.12, 0, 0.14)), (0.42, 0.56, 0.3), "paint_yellow", 0.09)
        m.rod(sh, el, 0.14, "paint_yellow", 8)
        m.cyl(el, 0.18, 0.34, "black", "x", 10)
        m.rod(el, wr, 0.17, "paint_yellow" if s < 0 else "paint_orange", 8, top=0.14)
        m.rod(sh + Vector((0, -0.15, -0.1)), el.lerp(wr, 0.55) + Vector((0, 0.04, 0.16)), 0.045, "galv", 6)
        m.cable(sh + Vector((0, 0.15, 0)), wr, 0.25, 0.025, 2)
        m.cyl(wr, 0.19, 0.16, "gunmetal", "y", 10)
        for dx, dz in ((-0.17, 0.12), (0.17, 0.12), (0.0, -0.18)):
            a = wr + Vector((dx, -0.08, dz))
            b = wr + Vector((dx * 1.9, -0.36, dz * 1.9))
            c = wr + Vector((dx * 0.8, -0.6, dz * 0.8))
            m.rod(a, b, 0.065, "steel", 5)
            m.rod(b, c, 0.055, "steel", 5, top=0.015)
    m.sign("sticker_union", (-0.56, -0.66, 2.05), width=0.001 + 0.2, housing=None, power=0)
    m.sign("hazard", (0, 0.93, 1.72), width=0.7, facing="+y", housing=None, power=0)
    m.sign("sticker_volt", (-0.648, -0.05, 2.05), width=0.3, facing="-x", housing=None, power=0)
    return m.pop()


def hover_bike():
    """A lifter bike resting on its stand: two blue rings, a long seat, too many cables."""
    m = nk.Model("hover_bike", 20)
    m.push((0.5, 0.0, 0))
    for x in (0.68, -0.68):
        z = 0.34
        for k in range(12):
            a, b = k * TAU / 12, (k + 1) * TAU / 12
            p = (x + math.cos(a) * 0.29, math.sin(a) * 0.29, z)
            q = (x + math.cos(b) * 0.29, math.sin(b) * 0.29, z)
            m.rod(p, q, 0.075, "gunmetal", 6)
        m.cyl((x, 0, z - 0.02), 0.19, 0.05, "glow:cyan*3", sides=12)
        m.cyl((x, 0, z + 0.02), 0.2, 0.04, "black", sides=12)
        for a in (0, 90, 180, 270):
            m.box((x, 0, z + 0.05), (0.5, 0.035, 0.03), "steel", 0, turn=a)
        m.cyl((x, 0, z + 0.07), 0.08, 0.08, "steel", sides=8)
        for k in range(8):  # the lifter shows from above too
            a = (k + 0.5) * TAU / 8
            m.box((x + math.cos(a) * 0.29, math.sin(a) * 0.29, z + 0.072), (0.035, 0.1, 0.015), "glow:cyan*2", 0, turn=math.degrees(a))
    loft(m, [cross_x(*s) for s in [(0.55, 0.08, 0.6, 0.08, 0.72), (0.3, 0.2, 0.45, 0.16, 0.86), (-0.15, 0.17, 0.42, 0.14, 0.72),
                                   (-0.62, 0.13, 0.55, 0.11, 0.74), (-0.9, 0.05, 0.66, 0.05, 0.76)]], "paint_purple")
    m.box((-0.3, 0, 0.78), (0.6, 0.24, 0.09), "cloth_black", 0.035)
    m.box((-0.66, 0, 0.83), (0.2, 0.22, 0.12), "cloth_black", 0.04)
    m.box((0.1, 0, 0.46), (0.45, 0.3, 0.24), "gunmetal", 0.05)
    for i in range(4):
        m.box((-0.05 + i * 0.1, 0, 0.46), (0.03, 0.36, 0.28), "steel", 0)
    m.pipe([(0.0, -0.18, 0.45), (-0.45, -0.19, 0.42), (-0.95, -0.2, 0.55)], 0.05, "rust", 8)
    m.rod((0.48, 0, 0.62), (0.66, 0, 0.42), 0.05, "steel")
    m.rod((0.45, 0, 0.65), (0.3, 0, 1.06), 0.035, "gunmetal")
    m.rod((0.3, -0.36, 1.06), (0.3, 0.36, 1.06), 0.025, "steel")
    for s in (-1, 1):
        m.rod((0.3, s * 0.36, 1.06), (0.3, s * 0.25, 1.06), 0.038, "rubber")
    loft(m, [cross_x(*s) for s in [(0.82, 0.08, 0.68, 0.06, 0.8), (0.5, 0.2, 0.66, 0.12, 0.95)]], "paint_purple")
    m.box((0.83, 0, 0.74), (0.02, 0.12, 0.07), "glow:white*3", 0)
    m.quad((0.5, -0.11, 0.95), (0.5, 0.11, 0.95), (0.36, 0.09, 1.14), (0.36, -0.09, 1.14), "glass", True)
    m.box((-0.93, 0, 0.71), (0.03, 0.08, 0.06), "glow:red*3", 0)
    m.box((-0.5, -0.24, 0.6), (0.34, 0.12, 0.26), "cloth_cream", 0.04)
    for a, b in (((0.2, -0.12, 0.7), (0.6, -0.1, 0.45)), ((-0.1, -0.15, 0.6), (-0.66, -0.1, 0.42))):
        m.cable(a, b, 0.08, 0.016, 2)
    m.rod((-0.1, -0.1, 0.42), (-0.2, -0.38, 0.02), 0.025, "steel")
    m.box((-0.2, -0.39, 0.02), (0.14, 0.1, 0.03), "steel", 0)
    m.sign("sticker_eye", (-0.05, -0.185, 0.64), width=0.16, housing=None, power=0)
    flare(m, (0.68, 0, 0.27), 0.55, "cyan", 0.12)
    flare(m, (-0.68, 0, 0.27), 0.55, "cyan", 0.12)
    return m.pop()


def trike():
    """A pedal-and-battery cargo trike with a striped canopy and a load of bottles."""
    m = nk.Model("trike", 21)
    m.push((1.0, 0.5, 0))
    wheel(m, (0.98, 0, 0.36), 0.36, 0.12, out=0)
    for s in (-1, 1):
        wheel(m, (-0.75, s * 0.68, 0.36), 0.36, 0.14, out=s)
        m.box((-0.75, s * 0.68, 0.78), (0.82, 0.2, 0.05), "paint_red", 0.02)
    m.rod((-0.75, -0.62, 0.36), (-0.75, 0.62, 0.36), 0.04, "gunmetal")
    m.pipe([(-0.75, 0, 0.36), (0.0, 0, 0.3), (0.55, 0, 0.55), (0.72, 0, 1.0)], 0.045, "paint_red")
    m.pipe([(0.98, 0, 0.36), (0.72, 0, 1.0), (0.62, 0, 1.22)], 0.04, "steel")
    m.rod((0.98, -0.1, 0.36), (0.76, -0.1, 0.92), 0.022, "steel")
    m.rod((0.98, 0.1, 0.36), (0.76, 0.1, 0.92), 0.022, "steel")
    m.rod((0.6, -0.34, 1.24), (0.6, 0.34, 1.24), 0.022, "steel")
    m.rod((0.05, 0, 0.3), (-0.02, 0, 0.82), 0.03, "steel")
    m.box((-0.05, 0, 0.87), (0.36, 0.22, 0.08), "cloth_black", 0.035)
    m.cyl((0.2, 0, 0.36), 0.14, 0.04, "gunmetal", "y", 10)
    for s in (-1, 1):
        m.rod((0.2, s * 0.05, 0.36), (0.2 + s * 0.14, s * 0.14, 0.36 - s * 0.08), 0.018, "steel", 4)
        m.box((0.2 + s * 0.14, s * 0.19, 0.36 - s * 0.08), (0.12, 0.09, 0.03), "rubber", 0)
    m.box((0.3, 0, 0.52), (0.34, 0.26, 0.24), "paint_yellow", 0.05)
    m.box((0.3, -0.135, 0.56), (0.05, 0.01, 0.05), "pulse:green*3", 0)
    m.cable((0.35, 0, 0.62), (0.92, -0.08, 0.4), 0.05, 0.014)
    # the cargo box
    m.box((-0.72, 0, 0.58), (1.15, 1.1, 0.07), "wood", 0.015)
    for s in (-1, 1):
        m.box((-0.72, s * 0.53, 0.75), (1.15, 0.05, 0.32), "corrugated_ochre", 0.01)
    for x in (-1.28, -0.16):
        m.box((x, 0, 0.75), (0.05, 1.1, 0.32), "wood", 0.01)
    for i in range(3):
        for j in range(3):
            x, y = -1.08 + i * 0.3, -0.32 + j * 0.3
            if (i + j) % 4 == 3:
                continue
            m.cyl((x, y, 0.82), 0.11, 0.38, m.rng.choice(["plastic_blue", "plastic_blue", "galv", "plastic_red"]), sides=8)
            m.cyl((x, y, 1.05), 0.045, 0.08, "composite", sides=6)
    for x in (-1.3, -0.14):
        for s in (-1, 1):
            m.rod((x, s * 0.52, 0.9), (x, s * 0.52, 1.72), 0.022, "galv", 4)
    stripes = ["cloth_red", "cloth_cream"]
    for i in range(6):
        x0, x1 = -1.42 + i * 0.24, -1.42 + (i + 1) * 0.24
        c = stripes[i % 2]
        m.quad((x0, -0.66, 1.68), (x1, -0.66, 1.68), (x1, 0, 1.92), (x0, 0, 1.92), c, True)
        m.quad((x0, 0, 1.92), (x1, 0, 1.92), (x1, 0.66, 1.68), (x0, 0.66, 1.68), c, True)
        m.quad((x0, -0.67, 1.55), (x1, -0.67, 1.57), (x1, -0.66, 1.68), (x0, -0.66, 1.68), c, True)
    m.rod((-0.16, -0.52, 1.7), (-0.16, -0.52, 1.5), 0.008, "black", 3)
    m.ball((-0.16, -0.52, 1.44), 0.07, "glow:amber*3", 8, 5, 1.2)
    m.halo((-0.16, -0.55, 1.44), 0.45, "amber", 0.25)
    m.sign("shop_tea", (-0.72, -0.575, 0.75), width=0.8, housing=None, power=0)
    return m.pop()


def wreck_av():
    """A flying car that came down nose first and never left: split hull, a torn wing, one lamp still pulsing."""
    m = nk.Model("wreck_av", 22)
    m.push((3.0, 2.0, 0))
    m.push((-0.1, 0.2, 1.2), (6, 24, -12))  # nose (+x) buried
    loft(m, [cross_x(*s) for s in [(2.75, 0.2, -0.3, 0.15, 0.0), (1.9, 0.9, -0.6, 0.6, 0.35), (0.6, 1.25, -0.6, 0.9, 0.55),
                                   (-1.2, 1.2, -0.5, 0.95, 0.65), (-2.4, 0.9, -0.25, 0.7, 0.6)]], "panels_white",
         cap=(True, False))
    for x, s in ((-2.4, 1),):
        m.box((x + 0.03, 0, 0.17), (0.04, 1.3, 0.7), "black", 0)
    loft(m, [cross_x(*s) for s in [(1.55, 0.7, 0.3, 0.3, 0.4), (0.75, 0.82, 0.48, 0.55, 1.05), (-0.45, 0.84, 0.55, 0.6, 1.1),
                                   (-1.15, 0.8, 0.6, 0.55, 0.7)]], "glass", cap=(False, False))
    m.box((0.15, 0, 1.12), (1.25, 1.18, 0.06), "panels_white", 0.02)
    for x in (0.75, -0.45):
        for s in (-1, 1):
            m.rod((x, s * 0.86, 0.5), (x, s * 0.57, 1.08), 0.05, "panels_white", 4)
    for s in (-1, 1):
        m.box((0.2, s * 1.2, -0.02), (2.6, 0.05, 0.2), "paint_red", 0)
    # the whole engine, the torn one
    m.box((-0.9, 1.45, 0.05), (0.9, 0.55, 0.18), "panels", 0.04)
    for x, y, keep in ((-1.0, 1.95, True), (-1.0, -1.6, False)):
        if keep:
            m.cyl((x, y, 0.1), 0.55, 0.62, "panels_white", sides=12, cap=False)
            m.cyl((x, y, 0.1), 0.45, 0.66, "black", sides=12, cap=False)
            m.cyl((x, y, -0.05), 0.45, 0.04, "gunmetal", sides=12)
            for a in range(0, 180, 45):
                m.box((x, y, 0.25), (0.92, 0.07, 0.03), "steel", 0, turn=a)
            m.cyl((x, y, 0.3), 0.14, 0.16, "gunmetal", sides=8)
    for k in range(5):  # torn root
        m.cable((-0.9 + k * 0.15, -1.15, 0.0), (-1.1 + k * 0.2, -1.5 - m.rng.uniform(0, 0.3), -0.5), 0.1, 0.02, surface=m.rng.choice(["rubber", "copper"]))
    for y, a in ((-0.5, -28), (0.55, 22)):  # tail fins
        m.box((-2.1, y, 1.0), (0.75, 0.08, 0.8), "panels_white", 0.02, turn=(a, -18, 0), taper=0.6)
        m.box((-2.2, y * 1.5, 1.34), (0.4, 0.09, 0.14), "paint_red", 0, turn=(a, -18, 0))
    for k in range(3):  # split seam
        m.box((-0.9 + k * 0.33, -1.225 + k * 0.012, 0.1 - k * 0.1), (0.4, 0.02, 0.07), "black", 0, turn=(0, 26 - k * 22, 0))
    m.box((-1.7, -1.06, 0.15), (0.6, 0.06, 0.5), "black", 0)
    m.box((-1.75, -1.2, 0.5), (0.65, 0.05, 0.45), "panels", 0.01, turn=(52, 0, 0))
    m.box((-2.43, 0.45, 0.4), (0.04, 0.3, 0.12), "pulse:red*4", 0)
    m.halo((-2.5, 0.45, 0.42), 0.55, "red", 0.25)
    m.sign("board_concord", (0.1, -1.29, 0.08), width=1.2, housing=None, power=0)
    m.pop()
    # the furrow it ploughed, thrown earth, debris
    for _ in range(34):
        a = m.rng.uniform(-1.7, 1.7)
        r = m.rng.uniform(1.0, 1.7)
        m.ball((2.0 + math.cos(a) * r * 0.7, math.sin(a) * r, 0), m.rng.uniform(0.14, 0.36), m.rng.choice(["soil", "soil", "concrete_dark"]), 6, 3, 0.55)
    for x, y, w, l, t, s in ((-2.6, -1.6, 0.8, 0.5, 30, "panels_white"), (-1.2, -2.15, 0.5, 0.35, -20, "panels"),
                             (0.8, -1.95, 0.6, 0.2, 55, "steel"), (-3.0, 0.9, 0.7, 0.6, 12, "panels_white"),
                             (3.0, -1.7, 0.4, 0.3, 70, "panels_white")):
        m.box((x, y, 0.06), (w, l, 0.07), s, 0.02, turn=(m.rng.uniform(-10, 10), m.rng.uniform(-10, 10), t))
    m.cyl((-2.2, -1.45, 0.2), 0.45, 0.4, "panels_white", sides=12, cap=False, turn=(68, 0, 30))
    m.cyl((-2.2, -1.45, 0.2), 0.34, 0.42, "black", sides=12, cap=False, turn=(68, 0, 30))
    for i in range(13):  # the bank of earth it shoved up ahead of the nose
        a = -1.45 + i * 0.24
        m.ball((1.85 + math.cos(a) * 1.0, math.sin(a) * 1.35, 0), m.rng.uniform(0.34, 0.52), "soil", 7, 3, m.rng.uniform(0.6, 0.95))
    for x, y in ((-3.2, -0.6), (-2.9, 1.9), (1.0, 2.2), (-0.4, -1.7), (3.2, 1.4)):
        tuft(m, x, y, 0.4, 7)
    moss(m, (1.9, 0.6, 0.55), (0.3, 0.3, 0.05), 6, 0.16)
    return m.pop()


# -- flying ----------------------------------------------------------------------------------------------------------
def pod(m, at, r, h, paint, glow="cyan", sides=10):
    """A lift duct: an open ring with a glowing floor to it, a hub and a spoke across the mouth."""
    x, y, z = at
    m.cyl((x, y, z), r, h, paint, sides=sides, cap=False)
    m.cyl((x, y, z), r * 0.8, h * 1.02, "black", sides=sides, cap=False)
    m.cyl((x, y, z - h * 0.3), r * 0.8, h * 0.08, "glow:%s*3" % glow, sides=sides)
    m.box((x, y, z + h * 0.32), (r * 1.8, r * 0.14, h * 0.1), "steel", 0)
    m.cyl((x, y, z + h * 0.34), r * 0.22, h * 0.24, "gunmetal", sides=6)


def lamps(m, x, front, back, z, size=0.5):
    """Head and tail lamps in pairs, each with its own faint glow."""
    for s in (-1, 1):
        m.box((s * x, front, z), (0.26, 0.07, 0.09), "glow:warm*4", 0)
        flare(m, (s * x, front - 0.06, z), size, "warm", 0.16)
        m.box((s * x, back, z + 0.04), (0.32, 0.07, 0.07), "glow:red*3", 0)
        flare(m, (s * x, back + 0.06, z + 0.04), size * 0.8, "red", 0.14)


def _av_car(m, paint, roof, skirt):
    """The shared flying car: a pointed hull, a glass bubble, four ducts on stubs."""
    loft(m, [cross_y(*v) for v in [(-2.5, 0.3, -0.12, 0.26, 0.04), (-1.9, 0.78, -0.38, 0.62, 0.16),
                                   (-0.8, 0.95, -0.45, 0.78, 0.26), (1.1, 0.95, -0.45, 0.8, 0.3),
                                   (2.2, 0.8, -0.3, 0.68, 0.32), (2.45, 0.66, -0.16, 0.56, 0.26)]], paint,
         pick=lambda i, k: skirt if k in (0, 4, 5) else None)
    loft(m, [cross_y(*v) for v in [(-1.45, 0.62, 0.18, 0.5, 0.24), (-0.65, 0.75, 0.24, 0.52, 0.72),
                                   (0.5, 0.76, 0.26, 0.54, 0.74), (1.35, 0.7, 0.28, 0.5, 0.42)]], "glass",
         cap=(False, False), pick=lambda i, k: (roof if i == 1 else "glass") if k == 2 else ("" if k == 5 else "glass"))
    for s in (-1, 1):
        m.rod((s * 0.53, -0.65, 0.72), (s * 0.55, 0.5, 0.74), 0.035, roof, 4)
        m.rod((s * 0.63, -1.42, 0.22), (s * 0.53, -0.65, 0.72), 0.03, roof, 4)
        m.rod((s * 0.79, -0.08, 0.26), (s * 0.54, -0.08, 0.74), 0.03, roof, 4)
        for y in (-1.45, 1.55):
            m.box((s * 0.98, y, -0.2), (0.4, 0.34, 0.1), "gunmetal", 0)
            pod(m, (s * 1.28, y, -0.18), 0.4, 0.3, paint)
        m.box((s * 0.55, 2.2, 0.55), (0.06, 0.55, 0.45), paint, 0, turn=(0, s * 22, 0))
    m.box((0, 2.47, 0.05), (1.0, 0.06, 0.2), "black", 0)
    for x in (-0.28, 0.28):
        m.cyl((x, 2.48, 0.05), 0.13, 0.1, "glow:cyan*3", "y", 8)
    lamps(m, 0.42, -2.5, 2.5, -0.02)


def av_sedan():
    """A commuter's lifter, someone's pride, one panel from a different one."""
    m = nk.Model("av_sedan", 31, grime=0, ao=False)
    _av_car(m, "paint_purple", "paint_purple", "panels_dark")
    m.box((0.81, 0.35, 0.02), (0.03, 0.8, 0.3), "paint_grey", 0)
    m.box((0, 0.1, 0.77), (0.5, 0.7, 0.05), "panels_dark", 0)
    m.box((0, -1.9, 0.19), (0.1, 0.9, 0.03), "glow:violet*2", 0, turn=(10, 0, 0))
    return m


def av_taxi():
    """The city cab that flies: yellow, chequered, its lamp on."""
    m = nk.Model("av_taxi", 32, grime=0, ao=False)
    _av_car(m, "paint_yellow", "paint_yellow", "paint_black")
    for s in (-1, 1):
        for i in range(12):
            m.box((s * 0.945, -0.65 + i * 0.14, -0.08 + (i % 2) * 0.11), (0.02, 0.14, 0.11), "paint_black", 0)
    m.box((0, 0.0, 0.8), (0.75, 0.3, 0.08), "plastic_black", 0)
    m.box((0, 0.0, 0.93), (0.62, 0.22, 0.18), "glow:amber*4", 0)
    m.box((0, 0.0, 1.04), (0.68, 0.26, 0.05), "plastic_black", 0)
    flare(m, (0, 0, 0.93), 0.9, "amber", 0.2)
    m.sign("way_market", (0.96, 0.95, -0.08), width=0.9, facing="+x", housing=None, power=1.0)
    m.sign("way_market", (-0.96, 0.95, -0.08), width=0.9, facing="-x", housing=None, power=1.0)
    return m


def av_police():
    """A watch cruiser still on its round: white over blue, a red and blue bar, two lenses underneath."""
    m = nk.Model("av_police", 33, grime=0, ao=False)
    m.push((0, 0, 0), 0, 1.18)
    _av_car(m, "paint_white", "paint_blue", "paint_blue")
    m.box((0, 0.0, 0.79), (1.15, 0.28, 0.07), "plastic_black", 0)
    for s, c in ((-1, "red"), (1, "blue")):
        m.box((s * 0.36, 0.0, 0.89), (0.44, 0.24, 0.14), "pulse:%s*6" % c, 0)
        flare(m, (s * 0.42, 0, 0.91), 1.2, c, 0.22)
        m.box((s * 0.955, 0.1, -0.02), (0.02, 1.7, 0.14), "paint_blue", 0)
        m.sign("hazard", (s * 0.98, 1.0, -0.05), width=0.5, facing="+x" if s > 0 else "-x", housing=None, power=0)
    m.box((0, -1.75, 0.2), (0.7, 0.55, 0.04), "paint_blue", 0, turn=(12, 0, 0))
    m.box((0, -2.55, -0.12), (0.9, 0.12, 0.1), "gunmetal", 0)
    m.ball((0, -1.5, -0.48), 0.18, "black", 8, 4)
    m.cyl((0, -1.67, -0.5), 0.07, 0.04, "glow:white*4", "y", 8)
    m.rod((0.3, 1.9, 0.3), (0.3, 2.3, 0.95), 0.012, "black", 3)
    return m.pop()


def av_hauler():
    """A freight lifter: a stubby cab, a ribbed box under its spine, four fat ducts."""
    m = nk.Model("av_hauler", 34, grime=0, ao=False)
    loft(m, [cross_y(*v) for v in [(-5.5, 0.7, -0.7, 0.55, 0.1), (-4.9, 1.25, -1.1, 0.95, 0.75),
                                   (-3.4, 1.3, -1.15, 1.05, 0.95)]], "paint_orange")
    m.box((0, -5.02, 0.38), (1.8, 0.08, 0.6), "glass", 0, turn=(-32, 0, 0))
    for s in (-1, 1):
        m.box((s * 1.22, -4.4, 0.25), (0.08, 0.8, 0.45), "glass", 0, turn=(0, -s * 10, 0))
    m.box((0, 0.7, 0.95), (1.1, 8.2, 0.45), "gunmetal", 0.08)
    m.box((0, 0.6, -0.45), (2.6, 6.6, 2.2), "corrugated_blue", 0.06)
    for y in (-2.65, -0.45, 1.75, 3.9):
        m.box((0, y, -0.45), (2.72, 0.16, 2.3), "gunmetal", 0)
    m.box((1.32, 2.8, -0.2), (0.05, 1.7, 1.4), "corrugated_rust", 0)
    m.box((-1.32, -1.5, -0.9), (0.05, 1.5, 0.9), "panels_olive", 0)
    for s, f in ((1, "+x"), (-1, "-x")):
        m.sign("shop_general", (s * 1.37, 0.65, 0.0), width=2.0, facing=f, housing=None, power=0.8)
        for y in (-2.9, 4.1):
            m.box((s * 1.6, y, 0.8), (1.6, 0.6, 0.2), "gunmetal", 0)
            pod(m, (s * 2.65, y, 0.7), 1.0, 0.75, "paint_orange", sides=12)
        flare(m, (s * 3.7, -2.9, 0.75), 0.7, "red" if s > 0 else "green", 0.3)
        m.box((s * 3.68, -2.9, 0.75), (0.08, 0.2, 0.14), "pulse:%s*5" % ("red" if s > 0 else "green"), 0)
    m.box((0, 4.95, 0.7), (1.4, 0.5, 0.8), "paint_grey", 0.1)
    for x in (-0.4, 0.4):
        m.cyl((x, 5.3, 0.7), 0.28, 0.25, "black", "y", 10)
        m.cyl((x, 5.43, 0.7), 0.2, 0.03, "glow:amber*4", "y", 10)
    lamps(m, 0.55, -5.52, 5.45, -0.35, 0.8)
    m.cyl((0, -3.6, 1.05), 0.12, 0.2, "pulse:amber*5", sides=8)
    return m


def av_barge():
    """A slow freight barge: a deck of containers, a wheelhouse aft, HALCYON bright down both flanks."""
    m = nk.Model("av_barge", 35, grime=0, ao=False)
    loft(m, [cross_y(*v) for v in [(-13.0, 0.9, -1.0, 1.6, 0.4), (-10.5, 2.3, -2.6, 3.0, 0.3),
                                   (10.5, 2.3, -2.6, 3.0, 0.3), (13.0, 1.8, -1.8, 2.5, 0.5)]], "corrugated_rust",
         pick=lambda i, k: "paint_black" if k == 5 else ("gunmetal" if k == 2 else None))
    colours = ["corrugated_blue", "corrugated_ochre", "corrugated_green", "corrugated_rust", "corrugated", "paint_red"]
    for i, y in enumerate((-9.0, -5.9, -2.8, 0.3, 3.4)):
        for x in (-1.35, 1.35):
            high = 2.0 if (i + (x > 0)) % 3 else 1.1
            m.box((x, y + m.rng.uniform(-0.15, 0.15), 0.3 + high / 2), (2.45, 2.9, high), colours[(i * 2 + (x > 0)) % 6], 0)
    m.box((0, 8.6, 1.5), (3.4, 3.2, 2.4), "paint_white", 0.15)
    m.box((0, 6.98, 2.1), (3.0, 0.08, 0.7), "glow:warm*2", 0)
    for x in (-0.75, 0, 0.75):
        m.box((x, 6.93, 2.1), (0.1, 0.06, 0.75), "paint_white", 0)
    m.box((0, 8.8, 2.85), (3.8, 3.6, 0.2), "paint_grey", 0)
    m.rod((0.8, 9.6, 2.9), (0.8, 9.6, 5.2), 0.09, "galv", 4)
    m.box((0.8, 9.6, 5.3), (0.25, 0.25, 0.25), "pulse:red*6", 0)
    flare(m, (0.8, 9.6, 5.3), 1.4, "red", 0.25)
    for s, f in ((1, "+x"), (-1, "-x")):
        m.sign("board_halcyon", (s * 3.3, -1.0, -0.55), width=9.6, facing=f, housing="gunmetal", power=1.5, depth=0.25)
        for y in (-4.8, 2.8):
            m.box((s * 3.0, y, -0.6), (0.5, 0.3, 0.3), "gunmetal", 0)
        for y, z in ((-10.6, 0.45), (10.6, 0.45)):
            c = "red" if s > 0 else "green"
            m.box((s * 3.08, y, z), (0.2, 0.4, 0.25), "glow:%s*6" % c, 0)
            flare(m, (s * 3.3, y, z), 1.6, c, 0.22)
        for y in (-7.5, 7.5):
            pod(m, (s * 4.1, y, -1.4), 1.25, 0.9, "paint_orange", "amber", 10)
            m.box((s * 2.95, y, -1.3), (0.7, 0.8, 0.45), "gunmetal", 0)
        m.rod((s * 2.9, -10.4, 0.9), (s * 2.9, 6.8, 0.9), 0.06, "galv", 3)
        m.cyl((s * 1.1, 13.1, -0.6), 0.75, 0.5, "black", "y", 10)
        m.cyl((s * 1.1, 13.37, -0.6), 0.55, 0.05, "glow:cyan*3", "y", 10)
        m.box((s * 0.8, -12.95, -0.2), (0.45, 0.15, 0.22), "glow:warm*5", 0)
        flare(m, (s * 0.8, -13.15, -0.2), 1.3, "warm", 0.16)
    return m


ENVELOPE = [(-20.0, 0.4, 0.0), (-18.2, 3.6, 0.0), (-14.0, 6.0, -0.1), (-8.0, 7.0, -0.25), (-2.0, 6.9, -0.55),
            (4.0, 6.5, -0.35), (10.0, 5.2, 0.0), (15.0, 3.4, 0.25), (19.0, 1.4, 0.4), (20.0, 0.3, 0.45)]


def _envelope(y):
    """Radius and sag of the blimp at `y`."""
    for (y0, r0, z0), (y1, r1, z1) in zip(ENVELOPE, ENVELOPE[1:]):
        if y0 <= y <= y1:
            t = (y - y0) / (y1 - y0)
            return r0 + (r1 - r0) * t, z0 + (z1 - z0) * t
    return 0.0, 0.0


def _banner(m, name, side, y0, y1, low, high, power=1.4, columns=8, rows=4):
    """A cell of the sign atlas stretched over the blimp's flank, between two angles above and below the middle."""
    cell, size = nk.ATLAS["cells"][name], nk.ATLAS["size"]
    u0, u1 = cell["x"] / size, (cell["x"] + cell["w"]) / size
    v1, v0 = 1 - cell["y"] / size, 1 - (cell["y"] + cell["h"]) / size
    colour = (power / 4, 0.37, 1.0)

    def point(i, j):
        y = y0 + (y1 - y0) * (i / columns if side > 0 else 1 - i / columns)
        a = math.radians(low + (high - low) * j / rows)
        r, z = _envelope(y)
        r += 0.14
        return (side * math.cos(a) * r, y, z + math.sin(a) * r)

    for i in range(columns):
        for j in range(rows):
            quad = [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)]
            uvs = [(u0 + (u1 - u0) * a / columns, v0 + (v1 - v0) * b / rows) for a, b in quad]
            y = (y0 + y1) / 2
            face_out(m, [point(a, b) for a, b in quad], (0, y, _envelope(y)[1]), colour, None, True, "nk_sign", uvs)


def blimp():
    """An advertising blimp that has not been serviced in years: patched, sagging, still selling CONCORD."""
    m = nk.Model("blimp", 36, grime=0, ao=False)
    sides = 14
    patches = {}

    def patch(i, k):
        if (i, k) not in patches:
            roll = m.rng.random()
            patches[(i, k)] = ("tarp_blue" if roll < 0.07 else "tarp_orange" if roll < 0.11 else "cloth_cream" if roll < 0.19
                               else "paint_grey" if roll < 0.32 else "panels_white" if roll < 0.55 else None)
        return patches[(i, k)]

    loft(m, [ring((0, y, z), r, sides, "y") for y, r, z in ENVELOPE], "composite", pick=patch)
    for y, r, z in ENVELOPE[2:8:2]:  # the seams the frame shows through
        pts = ring((0, y, z), r + 0.04, sides, "y")
        for a, b in zip(pts, pts[1:] + pts[:1]):
            m.rod(a, b, 0.07, "paint_grey", 3, cap=False)
    for side in (-1, 1):
        _banner(m, "board_concord", side, -12.5, 5.5, -30, 42, 1.1)
    for ang in (0, 90, 180, 270):  # tail fins; one torn short
        a = math.radians(ang + 45)
        out, up = math.cos(a), math.sin(a)
        reach = 3.4 if ang == 90 else 4.8
        pts = [(out * 2.6, 13.0, up * 2.6), (out * (2.6 + reach), 17.5, up * (2.6 + reach)),
               (out * (2.4 + reach), 19.6, up * (2.4 + reach)), (out * 0.9, 19.0, up * 0.9)]
        colour, uv, lit = m.surface("paint_red" if ang in (0, 180) else "composite")
        side = Vector((-up, 0, out)) * 0.14
        for s in (-1, 1):
            m.face([Vector(p) + side * s for p in (pts if s > 0 else pts[::-1])], colour, uv, lit)
        for p, q in zip(pts, pts[1:] + pts[:1]):
            m.rod(p, q, 0.17, "paint_grey", 4)
    # gondola
    loft(m, [cross_y(*v) for v in [(-9.0, 0.5, -9.0, 0.9, -7.7), (-7.8, 1.3, -9.4, 1.6, -7.2), (-2.0, 1.3, -9.5, 1.6, -7.3),
                                   (-0.8, 0.8, -9.0, 1.1, -7.5)]], "paint_grey")
    for s in (-1, 1):
        for i in range(5):
            m.box((s * 1.56, -7.2 + i * 1.2, -8.1), (0.06, 0.75, 0.55), "glow:warm*2" if i != 2 else "glass", 0)
        for y in (-7.6, -1.6):
            m.rod((s * 1.3, y, -7.4), (s * 2.6, y, -6.2), 0.09, "galv", 4)
        m.rod((s * 1.5, -3.0, -8.6), (s * 3.3, -2.6, -8.6), 0.12, "gunmetal", 4)
        m.cyl((s * 3.5, -2.6, -8.6), 0.6, 1.3, "paint_orange", "y", 10)
        m.box((s * 3.5, -1.85, -8.6), (0.15, 0.08, 2.2), "gunmetal", 0, turn=(0, s * 35, 0))
        c = "red" if s > 0 else "green"
        r, z = _envelope(-8)
        m.box((s * (r + 0.15), -8.0, z), (0.35, 0.6, 0.35), "pulse:%s*6" % c, 0)
        flare(m, (s * (r + 0.4), -8.0, z), 2.2, c, 0.22)
    m.box((0, 19.9, 0.45), (0.3, 0.6, 0.3), "glow:white*6", 0)
    flare(m, (0, 20.2, 0.45), 2.0, "white", 0.2)
    for y in (-14.0, 9.0):  # trailing mooring lines
        r, z = _envelope(y)
        m.cable((0, y, z - r), (0.6, y + 2.5, z - r - 4.5), -0.8, 0.05, 1, "cloth_black", 5)
    return m


def _rotor(m, at, r, paint="gunmetal", sides=8):
    """A small ducted rotor seen from above: a ring, two blades, a hub."""
    x, y, z = at
    m.cyl((x, y, z), r, r * 0.45, paint, sides=sides, cap=False)
    m.cyl((x, y, z), r * 0.84, r * 0.46, "black", sides=sides, cap=False)
    m.box((x, y, z), (r * 1.6, r * 0.14, 0.008), "galv", 0, turn=m.rng.uniform(0, 180))
    m.cyl((x, y, z), r * 0.18, r * 0.3, "steel", sides=6)


def drone_courier():
    """A parcel carrier: four ducts, a parcel in a sling, a blinking tail."""
    m = nk.Model("drone_courier", 37, grime=0, ao=False)
    m.box((0, 0, 0.08), (0.34, 0.5, 0.16), "paint_orange", 0.05)
    m.box((0, -0.02, 0.18), (0.22, 0.3, 0.06), "composite", 0.02)
    m.box((0, -0.26, 0.08), (0.16, 0.03, 0.06), "glow:cyan*4", 0)
    for sx in (-1, 1):
        for sy in (-1, 1):
            m.rod((sx * 0.1, sy * 0.16, 0.08), (sx * 0.38, sy * 0.38, 0.1), 0.028, "gunmetal", 4)
            _rotor(m, (sx * 0.4, sy * 0.4, 0.11), 0.21, "paint_orange")
    m.box((0, 0, -0.28), (0.42, 0.34, 0.26), "wood", 0.02, turn=8)
    m.box((0, 0, -0.28), (0.07, 0.35, 0.27), "cloth_cream", 0, turn=8)
    m.sign("sticker_eye", (0.02, -0.185, -0.28), width=0.14, housing=None, power=0)
    for s in (-1, 1):
        m.rod((s * 0.12, -0.12, 0.02), (s * 0.19, -0.14, -0.16), 0.01, "black", 3)
        m.rod((s * 0.12, 0.12, 0.02), (s * 0.19, 0.14, -0.16), 0.01, "black", 3)
    m.box((0, 0.27, 0.12), (0.05, 0.04, 0.05), "pulse:red*5", 0)
    flare(m, (0, 0.3, 0.12), 0.3, "red", 0.2)
    return m


def drone_eye():
    """A round watcher with one red lens, two little ducts for ears and a whisker of an antenna."""
    m = nk.Model("drone_eye", 38, grime=0)
    m.ball((0, 0, 0), 0.23, "paint_white", 12, 8)
    m.cyl((0, -0.19, 0), 0.165, 0.1, "black", "y", 12)
    m.cyl((0, -0.25, 0), 0.13, 0.03, "gunmetal", "y", 12)
    m.ball((0, -0.25, 0), 0.085, "glow:red*5", 10, 6)
    m.box((0.028, -0.335, 0.032), (0.022, 0.01, 0.022), "glow:white*4", 0)
    flare(m, (0, -0.36, 0), 0.36, "red", 0.2)
    m.box((0, -0.19, 0.18), (0.3, 0.18, 0.05), "gunmetal", 0.015, turn=(14, 0, 0))  # its frown
    for s in (-1, 1):
        m.rod((s * 0.2, 0, 0), (s * 0.3, 0, 0.02), 0.03, "gunmetal", 4)
        _rotor(m, (s * 0.38, 0, 0.03), 0.13, "panels_dark")
    m.rod((0.08, 0.1, 0.18), (0.16, 0.28, 0.46), 0.008, "black", 3)
    m.ball((0.16, 0.28, 0.46), 0.022, "pulse:red*4", 6, 3)
    m.box((0, 0.22, -0.02), (0.14, 0.08, 0.14), "rust", 0.02)
    for x in (-0.07, 0.07):
        m.cable((x, 0.08, -0.2), (x * 1.6, 0.18, -0.34), 0.03, 0.01, surface="rubber", steps=4)
    return m


def drone_lamp():
    """A flying street lamp: a hooded head slung under three ducts, lighting whatever is below."""
    m = nk.Model("drone_lamp", 39, grime=0, ao=False)
    m.cyl((0, 0, 0.14), 0.15, 0.14, "paint_green", sides=8)
    m.box((0, 0, 0.24), (0.16, 0.2, 0.08), "plastic_black", 0.02)
    for k in range(3):
        a = math.radians(-90 + k * 120 + 60)
        x, y = math.cos(a) * 0.42, math.sin(a) * 0.42
        m.rod((0, 0, 0.16), (x, y, 0.2), 0.022, "gunmetal", 4)
        _rotor(m, (x, y, 0.22), 0.17, "paint_green")
    m.rod((0, 0, 0.07), (0, 0, -0.06), 0.04, "gunmetal", 6)
    m.lathe((0, 0, -0.24), [(0.27, 0), (0.19, 0.13), (0.07, 0.19)], "paint_yellow", 10)
    m.cyl((0, 0, -0.245), 0.22, 0.02, "glow:warm*5", sides=10)
    flare(m, (0, 0, -0.27), 0.65, "warm", 0.2)
    m.beam((0, 0, -0.27), 0.85, 2.4, "warm", 0.07)
    m.box((0, -0.15, 0.15), (0.05, 0.02, 0.04), "pulse:green*4", 0)
    m.cable((0.1, 0.05, 0.2), (0.2, 0.0, -0.1), 0.04, 0.012, surface="rubber", steps=4)
    m.light((0, 0, -0.45), "warm", 1.2, 5.0)
    return m


FLYING = (av_sedan, av_taxi, av_police, av_hauler, av_barge, blimp, drone_courier, drone_eye, drone_lamp)

VEHICLES = (car_wedge, car_boxy, car_taxi, wreck_car, wreck_car_moss, wreck_van, wreck_bus, truck_hauler, loader, hover_bike,
            trike, wreck_av)

BUILDERS = {f.__name__: f for f in VEHICLES + FLYING}

if __name__ == "__main__":
    nk.run("machines", BUILDERS)
