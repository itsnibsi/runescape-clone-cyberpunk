"""Items kit: every item's own model, and what a character wears or holds. See nk.py.

An item model lies as it would when dropped: centred on x=0, y=0, resting on z=0 (both done at save). It is seen from 14 m
on the ground and as a 64 px icon (from -y, looking down), so it is built chunky, and told apart by outline and colour
first. Flat things are drawn in the ground plane; long things lie askew so they fill the icon.

A worn piece is `worn_<name>.glb` with its `.tscn`: `fitted` ones are modelled round the body as skinned (feet at z=0,
facing -y, see people.py), held ones in the hand's own frame.

    blender -b --python tools/blender/neon/items.py -- [name ...]    # writes client/models/neon/items/
"""

import json
import math
import os
import sys
import zlib

sys.path.insert(0, os.path.dirname(__file__))
import nk  # noqa: E402
from mathutils import Vector  # noqa: E402
from mathutils.bvhtree import BVHTree  # noqa: E402

KIT = "items"
TAU = math.tau

# Colours of small things: plastic-class, which keeps its colour (paint would let rust swallow something this small).
for _name, _hex in {
    "red": "#C23A2C", "dred": "#7E2620", "orange": "#E0721F", "yellow": "#E8B21E", "mustard": "#A98526",
    "green": "#4E8A45", "olive": "#6E7440", "dolive": "#444A2C", "teal": "#23939A", "blue": "#2F68B8",
    "navy": "#27406A", "violet": "#6E5A9C", "indigo": "#332D63", "pink": "#D9747A", "white": "#E6E4DA",
    "cream": "#D8C69A", "bone": "#DDD2B4", "tan": "#B08352", "brown": "#7A4C2C", "dbrown": "#4A2E1E",
    "black": "#1B1D21", "char": "#201B19", "ash": "#77706A", "grey": "#8B9096", "dgrey": "#4B5057",
    "silver": "#C3CCD4", "slate": "#6C6F8C", "moss": "#5C6B38", "khaki": "#8C8050", "gold": "#D2A53C",
    "amberglass": "#C97E18", "paper": "#E8E2C8", "bluegrey": "#5D87A0", "pale": "#D6DCE4",
    "cooked": "#C4792A", "cookedd": "#8E4A1C", "cookedl": "#E0A552", "crabred": "#D4461F",
}.items():
    nk.SURFACES["i_" + _name] = (nk.PLASTIC, [_hex])
nk.SURFACES.update({
    "i_steel": (nk.METAL, ["#8D969F"]), "i_dsteel": (nk.METAL, ["#565E68"]), "i_chrome": (nk.METAL, ["#C2CAD2"]),
    "i_brass": (nk.METAL, ["#D0A84C"]), "i_copper": (nk.METAL, ["#D07A40"]), "i_bluesteel": (nk.METAL, ["#3F556E"]),
    "i_rust": (nk.RUST, ["#8A5434"]), "i_wood": (nk.WOOD, ["#A67A4C"]), "i_canvas": (nk.CLOTH, ["#8D8455"]),
})

ITEMS = {}   # name -> builder
WORN = {}    # name -> (builder, metadata, transform of the model in the scene)


class Item(nk.Model):
    """A `Model` whose shading is for something small: only what is tucked in close is darkened, and not by much."""

    def _occlude(self):
        part = self.parts.get("nk_main")
        if not part:
            return
        tree = BVHTree.FromPolygons(part["v"], part["f"], epsilon=0.0002)
        spread = nk.random.Random(5)
        rays = []
        while len(rays) < 10:
            d = Vector((spread.uniform(-1, 1), spread.uniform(-1, 1), spread.uniform(-1, 1)))
            if 0.1 < d.length < 1:
                rays.append(d.normalized())
        reach, corner = 0.09, 0
        for face, on in zip(part["f"], part["ao"]):
            points = [part["v"][i] for i in face]
            if on:
                mid = sum(points, Vector()) / len(points)
                n = (points[1] - points[0]).cross(points[2] - points[1])
                if n.length > 1e-10:
                    n.normalize()
                    for k, p in enumerate(points):
                        start = p.lerp(mid, 0.15) + n * 0.003
                        shut = 0.0
                        for d in rays:
                            way = d if d.dot(n) > 0 else d - 2 * d.dot(n) * n
                            hit = tree.ray_cast(start, way, reach)[3]
                            if hit is not None:
                                shut += 1 - hit / reach
                        k_ao = 1.0 - 0.55 * shut / len(rays)
                        c = part["c"][corner + k]
                        part["c"][corner + k] = (c[0] * k_ao, c[1] * k_ao, c[2] * k_ao, c[3])
            corner += len(face)


def item(f):
    ITEMS[f.__name__] = f
    return f


def named(name, f, *args):
    ITEMS[name] = lambda m: f(m, *args)


def worn(name, meta, place=None):
    def add(f):
        WORN[name] = (f, meta, place)
        return f
    return add


# -- shapes ----------------------------------------------------------------------------------------------------------
def s(name):
    return "i_" + name


def face(m, points, surface):
    colour, uv, lit = m.surface(surface)
    m.face(points, colour, uv, lit)


def flat(m, outline, z, h, surface, turn=0):
    """A flat shape lying at height `z`."""
    m.prism(outline, h, surface, (0, 0, z), turn=turn)


def disc(m, x, y, z, r, h, surface, sides=12, top=None):
    m.cyl((x, y, z + h / 2), r, h, surface, "z", sides, top)


def path(m, points, r, surface, sides=5):
    for a, b in zip(points, points[1:]):
        m.rod(a, b, r, surface, sides)


def ring(m, c, radius, thick, surface, axis="z", n=14, sides=4, arc=(0, 360), ry=None):
    ry = ry or radius
    pts = []
    for k in range(n + 1):
        a = math.radians(arc[0] + (arc[1] - arc[0]) * k / n)
        u, v = radius * math.cos(a), ry * math.sin(a)
        d = {"z": (u, v, 0), "x": (0, u, v), "y": (u, 0, v)}[axis]
        pts.append((c[0] + d[0], c[1] + d[1], c[2] + d[2]))
    for a, b in zip(pts, pts[1:]):
        m.rod(a, b, thick, surface, sides, cap=arc != (0, 360))


def stud(m, x, y, z, r, surface):
    """A rivet: cheap, a little pointed."""
    m.cyl((x, y, z + r * 0.35), r, r * 0.7, surface, "z", 5, r * 0.35)


def ellipse(cx, cy, rx, ry, n=12):
    return [(cx + rx * math.cos(k * TAU / n), cy + ry * math.sin(k * TAU / n)) for k in range(n)]


def chamfer(w, h, c):
    x, y = w / 2, h / 2
    return [(-x + c, -y), (x - c, -y), (x, -y + c), (x, y - c), (x - c, y), (-x + c, y), (-x, y - c), (-x, -y + c)]


def gear(m, x, y, z, r, h, surface, teeth=8, turn=0.0, hub="i_black"):
    out = []
    for k in range(teeth):
        for f, q in ((0.0, 0.74), (0.14, 1.0), (0.46, 1.0), (0.6, 0.74)):
            a = TAU * (k + f) / teeth + turn
            out.append((x + r * q * math.cos(a), y + r * q * math.sin(a)))
    flat(m, out, z, h, surface)
    if hub:
        disc(m, x, y, z + h, r * 0.3, h * 0.35, hub, 8)


def stations(path_, n):
    """`n + 1` points along a polyline, evenly, with the direction at each."""
    pts = [Vector((x, y, 0)) for x, y in path_]
    lengths = [(b - a).length for a, b in zip(pts, pts[1:])]
    total, out = sum(lengths), []
    for k in range(n + 1):
        d = total * k / n
        for i, size in enumerate(lengths):
            if d <= size or i == len(lengths) - 1:
                t = d / size
                p = pts[i].lerp(pts[i + 1], t)
                a = (pts[i + 1] - pts[i]).normalized()
                if t > 0.5 and i + 2 < len(pts):
                    a = a.lerp((pts[i + 2] - pts[i + 1]).normalized(), t - 0.5).normalized()
                elif t <= 0.5 and i > 0:
                    a = a.lerp((pts[i] - pts[i - 1]).normalized(), 0.5 - t).normalized()
                out.append((p, a))
                break
            d -= size
    return out


def profile(values, t):
    f = t * (len(values) - 1)
    i = min(int(f), len(values) - 2)
    return values[i] + (values[i + 1] - values[i]) * (f - i)


def body(m, line, widths, thick, back, side, belly, n=10, round_=8, lift=0.0, bars=None, bar_at=()):
    """A fish lying on its side: `line` is its spine in the ground plane (tail first), `widths` half its depth along it,
    `thick` half its thickness at the widest. Its back is to the left of the way the line runs."""
    widest = max(widths)
    rows = []
    for k, (p, a) in enumerate(stations(line, n)):
        w = profile(widths, k / n)
        t = max(thick * w / widest, 0.006)
        left = Vector((-a.y, a.x, 0))
        cz = lift + max(t, thick * 0.55)
        rows.append([p + left * (w * math.cos(j * TAU / round_)) + Vector((0, 0, cz + t * math.sin(j * TAU / round_)))
                     for j in range(round_)])
    for k, (low, high) in enumerate(zip(rows, rows[1:])):
        for j in range(round_):
            q = (j + 1) % round_
            c = math.cos((j + 0.5) * TAU / round_)
            surface = back if c > 0.5 else belly if c < -0.5 else side
            if bars and k in bar_at and math.sin((j + 0.5) * TAU / round_) > 0:
                surface = bars
            face(m, [low[j], low[q], high[q], high[j]], surface)
    face(m, rows[0][::-1], side)
    face(m, rows[-1], side)


def fin(m, outline, z, surface, h=0.014):
    """A flat fin; give its corners in either order."""
    area = sum(a[0] * b[1] - b[0] * a[1] for a, b in zip(outline, outline[1:] + outline[:1]))
    flat(m, outline if area > 0 else outline[::-1], z, h, surface)


def eye(m, x, y, z, r=0.022, white="i_white"):
    disc(m, x, y, z, r, 0.012, white, 8)
    disc(m, x + r * 0.15, y, z + 0.012, r * 0.55, 0.008, "i_black", 6)


# -- fish: one shape a species, drawn head to +x, back to +y ------------------------------------------------------------
# Each takes its colours as (back, side, belly, fin, mark), so the cooked one is the same shape.
def canal_fish(m, c, raw=True):
    back, side, belly, f, mark = c
    body(m, [(-0.19, 0), (0.24, 0)], [0.022, 0.06, 0.105, 0.11, 0.095, 0.02], 0.045, back, side, belly)
    fin(m, [(-0.17, 0), (-0.30, 0.11), (-0.25, 0), (-0.30, -0.11)], 0.02, f)
    fin(m, [(-0.06, 0.085), (0.07, 0.10), (-0.05, 0.17)], 0.028, f)
    fin(m, [(0.0, -0.085), (0.07, -0.09), (-0.02, -0.14)], 0.028, f)
    ring(m, (0.09, 0, 0.078), 0.02, 0.006, mark, n=6, arc=(-80, 80), ry=0.075)
    eye(m, 0.16, 0.03, 0.074)


def eel(m, c, raw=True):
    back, side, belly, f, mark = c
    line = [(-0.30, -0.13), (-0.21, -0.02), (-0.12, 0.09), (-0.03, 0.08), (0.04, -0.03), (0.12, -0.09), (0.21, -0.04),
            (0.28, 0.08)]
    body(m, line, [0.008, 0.028, 0.040, 0.046, 0.048, 0.048, 0.044, 0.052, 0.030], 0.04, back, side, belly, n=20, round_=6)
    path(m, [(-0.20, 0.035, 0.03), (-0.12, 0.14, 0.03), (-0.02, 0.135, 0.03)], 0.012, f, 4)
    eye(m, 0.265, 0.075, 0.068, 0.016, "i_yellow")


def mudcarp(m, c, raw=True):
    back, side, belly, f, mark = c
    body(m, [(-0.17, 0), (0.21, 0)], [0.035, 0.11, 0.165, 0.17, 0.12, 0.045], 0.075, back, side, belly)
    fin(m, [(-0.15, 0), (-0.28, 0.14), (-0.29, -0.12)], 0.03, f)
    fin(m, [(-0.10, 0.14), (0.08, 0.15), (0.0, 0.21), (-0.11, 0.19)], 0.04, f)
    fin(m, [(0.02, -0.14), (0.10, -0.13), (0.0, -0.215)], 0.04, f)
    for y in (0.02, -0.04):
        path(m, [(0.205, y, 0.06), (0.255, y - 0.025, 0.04), (0.265, y - 0.08, 0.025)], 0.008, mark, 4)
    ring(m, (0.065, 0, 0.125), 0.028, 0.007, mark, n=6, arc=(-80, 80), ry=0.11)
    eye(m, 0.14, 0.045, 0.115, 0.026, "i_yellow")


def silverfin(m, c, raw=True):
    back, side, belly, f, mark = c
    body(m, [(-0.23, 0), (0.30, 0)], [0.012, 0.035, 0.062, 0.072, 0.052, 0.004], 0.03, back, side, belly)
    fin(m, [(-0.22, 0), (-0.36, 0.13), (-0.27, 0.0), (-0.36, -0.13)], 0.012, f)
    fin(m, [(-0.09, 0.05), (0.07, 0.065), (-0.10, 0.21)], 0.02, f)
    fin(m, [(-0.12, -0.035), (-0.05, -0.05), (-0.13, -0.10)], 0.02, f)
    path(m, [(-0.16, 0.0, 0.058), (0.14, 0.004, 0.064)], 0.008, mark, 4)
    eye(m, 0.20, 0.018, 0.052, 0.018)


def ditch_crab(m, c, raw=True):
    shell_, rim, belly, leg, tip = c
    flat(m, [(-0.09, -0.13), (0.09, -0.13), (0.19, -0.02), (0.15, 0.07), (-0.15, 0.07), (-0.19, -0.02)], 0.035, 0.05, rim)
    flat(m, [(-0.07, -0.10), (0.07, -0.10), (0.13, -0.01), (0.10, 0.045), (-0.10, 0.045), (-0.13, -0.01)], 0.085, 0.03, shell_)
    for x in (-0.045, 0.045):
        m.rod((x, 0.06, 0.09), (x * 1.3, 0.10, 0.14), 0.01, leg, 5)
        m.ball((x * 1.3, 0.105, 0.148), 0.02, "i_black", 5, 3)
    for sx in (-1, 1):
        for i, (dy, reach) in enumerate(((-0.01, 0.33), (-0.07, 0.30), (-0.12, 0.23))):
            path(m, [(sx * 0.13, dy, 0.06), (sx * (reach - 0.07), dy - 0.035 - i * 0.02, 0.09),
                     (sx * reach, dy - 0.10 - i * 0.03, 0.012)], 0.018, leg, 3)
    for sx, size in ((-1, 0.85), (1, 1.3)):  # one claw much the bigger
        base = (sx * 0.14, 0.05, 0.06)
        knee = (sx * 0.24, 0.10, 0.07)
        path(m, [base, knee, (sx * 0.19, 0.17, 0.06)], 0.026, leg, 5)
        m.push((sx * 0.175, 0.20, 0.03), 0, size)
        flat(m, [(-0.05, -0.04), (0.04, -0.045), (0.075, 0.02), (0.045, 0.11), (0.012, 0.05), (-0.015, 0.045),
                 (-0.035, 0.105), (-0.07, 0.02)], 0.0, 0.055, shell_)
        flat(m, [(0.036, 0.08), (0.055, 0.085), (0.045, 0.115)], 0.055, 0.008, tip)
        flat(m, [(-0.05, 0.08), (-0.03, 0.075), (-0.035, 0.11)], 0.055, 0.008, tip)
        m.pop()


def sluice_catfish(m, c, raw=True):
    back, side, belly, f, mark = c
    body(m, [(-0.27, -0.05), (-0.12, -0.04), (0.02, 0.0), (0.24, 0.0)], [0.016, 0.035, 0.055, 0.08, 0.15, 0.155, 0.07],
         0.065, back, side, belly, n=10)
    fin(m, [(-0.24, -0.05), (-0.37, 0.03), (-0.39, -0.09), (-0.34, -0.13)], 0.02, f)
    for sy in (-1, 1):
        fin(m, [(0.06, sy * 0.11), (0.13, sy * 0.12), (0.01, sy * 0.23)], 0.025, f)
        path(m, [(0.22, sy * 0.055, 0.09), (0.31, sy * 0.14, 0.05), (0.27, sy * 0.24, 0.02), (0.17, sy * 0.28, 0.012)],
             0.012, mark, 4)
        path(m, [(0.235, sy * 0.02, 0.07), (0.34, sy * 0.05, 0.02), (0.37, sy * 0.11, 0.012)], 0.009, mark, 3)
    ring(m, (0.19, 0, 0.085), 0.045, 0.008, mark, n=6, arc=(-70, 70), ry=0.085)


def underpass_pike(m, c, raw=True):
    back, side, belly, f, mark = c
    body(m, [(-0.30, 0), (0.20, 0)], [0.020, 0.040, 0.066, 0.074, 0.070, 0.048], 0.045, back, side, belly, n=12,
         bars=mark, bar_at=(2, 4, 6, 8))
    flat(m, [(0.19, -0.047), (0.41, -0.038), (0.42, -0.012), (0.20, -0.006)], 0.02, 0.035, belly)
    flat(m, [(0.19, 0.008), (0.39, 0.016), (0.385, 0.036), (0.19, 0.05)], 0.028, 0.035, side)
    for x in (0.25, 0.30, 0.35):
        flat(m, [(x, -0.012), (x + 0.028, -0.012), (x + 0.012, 0.014)], 0.03, 0.012, "i_white")
    fin(m, [(-0.29, 0), (-0.41, 0.10), (-0.37, 0), (-0.41, -0.10)], 0.02, f)
    fin(m, [(-0.21, 0.04), (-0.11, 0.065), (-0.23, 0.14)], 0.03, f)
    fin(m, [(-0.21, -0.04), (-0.11, -0.065), (-0.23, -0.14)], 0.03, f)
    eye(m, 0.14, 0.03, 0.078, 0.02, "i_yellow")


def lamp_eel(m, c, raw=True):
    back, side, belly, f, mark = c
    line = []
    for k in range(17):
        a = math.radians(-60 + k * 27)
        r = 0.23 - k * 0.0085
        line.append((r * math.cos(a), r * math.sin(a)))
    widths = [0.008, 0.026, 0.036, 0.042, 0.045, 0.045, 0.045, 0.050, 0.032]
    body(m, line[:15], widths, 0.04, back, side, belly, n=17, round_=6)
    for k, (p, a) in enumerate(stations(line[:15], 17)):
        if 2 <= k <= 15 and k % 2 == 0:
            w = profile(widths, k / 17)
            m.ball((p.x, p.y, w * 0.9 + 0.03), 0.019, mark, 5, 3)
    p, a = stations(line[:15], 17)[-2]
    eye(m, p.x, p.y, 0.07, 0.015)


def pond_ray(m, c, raw=True):
    back, side, belly, f, mark = c
    flat(m, [(0.24, 0), (0.12, 0.11), (-0.01, 0.27), (-0.09, 0.14), (-0.19, 0.04), (-0.19, -0.04), (-0.09, -0.14),
             (-0.01, -0.27), (0.12, -0.11)], 0.0, 0.03, side)
    flat(m, ellipse(0.0, 0.0, 0.14, 0.13, 10), 0.03, 0.02, back)
    flat(m, ellipse(0.02, 0.0, 0.11, 0.055, 8), 0.05, 0.022, back)
    m.rod((-0.17, 0, 0.025), (-0.31, 0.0, 0.015), 0.034, side, 5, top=0.012)
    fin(m, [(-0.27, 0), (-0.36, 0.08), (-0.33, 0), (-0.36, -0.08)], 0.012, mark)
    for x, y, r in ((-0.03, 0.12, 0.034), (-0.11, -0.04, 0.030), (0.03, -0.13, 0.038), (0.07, 0.09, 0.025), (-0.04, -0.20, 0.022),
                    (-0.02, 0.20, 0.022)):
        disc(m, x, y, 0.052 if abs(y) < 0.11 else 0.032, r, 0.006, mark, 6)
    for y in (-0.038, 0.038):
        m.ball((0.11, y, 0.07), 0.022, mark, 7, 4)
        m.ball((0.118, y, 0.087), 0.010, "i_black", 6, 3)


def old_sturgeon(m, c, raw=True):
    back, side, belly, f, mark = c
    body(m, [(-0.27, 0), (0.27, 0)], [0.022, 0.050, 0.085, 0.115, 0.105, 0.075], 0.07, back, side, belly, n=10)
    m.rod((0.26, 0, 0.055), (0.45, 0.04, 0.05), 0.045, side, 6, top=0.010)  # the long turned-up snout
    for y in (-0.035, -0.012):
        path(m, [(0.34, y, 0.04), (0.36, y - 0.07, 0.015)], 0.007, mark, 4)
    for i in range(7):  # bony plates down the back, standing out of the outline
        x = -0.21 + i * 0.068
        w = 0.040 + 0.075 * math.sin(math.pi * (i + 1) / 8.5)
        fin(m, [(x - 0.028, w - 0.01), (x + 0.030, w - 0.008), (x - 0.012, w + 0.055)], 0.045, mark, 0.03)
    for i in range(6):
        disc(m, -0.17 + i * 0.07, 0.0, 0.128 - abs(i - 3) * 0.010, 0.022, 0.016, mark, 4)
    fin(m, [(-0.25, 0.0), (-0.35, 0.17), (-0.31, 0.02), (-0.36, -0.08)], 0.03, f)
    fin(m, [(0.06, -0.08), (0.15, -0.085), (0.03, -0.18)], 0.03, f)
    eye(m, 0.21, 0.030, 0.12, 0.016)


def brinefin(m, c, raw=True):
    back, side, belly, f, mark = c
    body(m, [(-0.16, 0), (0.22, 0)], [0.028, 0.075, 0.125, 0.14, 0.12, 0.028], 0.055, back, side, belly)
    # a sail of spines
    fin(m, [(-0.15, 0.06), (-0.17, 0.23), (-0.09, 0.16), (-0.06, 0.29), (0.0, 0.18), (0.06, 0.28), (0.08, 0.17),
            (0.16, 0.22), (0.13, 0.09)], 0.035, f, 0.018)
    for x, y in ((-0.17, 0.23), (-0.06, 0.29), (0.06, 0.28), (0.16, 0.22)):
        m.rod((x * 0.7, 0.08, 0.06), (x, y + 0.012, 0.055), 0.008, mark, 3)
    fin(m, [(-0.14, 0), (-0.29, 0.14), (-0.23, 0), (-0.29, -0.14)], 0.02, f)
    fin(m, [(-0.03, -0.11), (0.08, -0.12), (-0.08, -0.22)], 0.03, f)
    for x, y in ((-0.05, 0.02), (0.02, -0.05), (-0.09, -0.03), (0.03, 0.06)):
        disc(m, x, y, 0.106, 0.012, 0.006, "i_white", 5)
    ring(m, (0.09, 0, 0.098), 0.024, 0.007, mark, n=6, arc=(-80, 80), ry=0.09)
    eye(m, 0.14, 0.035, 0.092, 0.026)


def trench_ray(m, c, raw=True):
    back, side, belly, f, mark = c
    flat(m, [(0.17, 0.0), (0.20, 0.05), (0.10, 0.07), (0.02, 0.17), (-0.07, 0.34), (-0.09, 0.16), (-0.15, 0.06),
             (-0.17, 0.0), (-0.15, -0.06), (-0.09, -0.16), (-0.07, -0.34), (0.02, -0.17), (0.10, -0.07), (0.20, -0.05)],
         0.0, 0.028, side)
    flat(m, ellipse(0.0, 0.0, 0.13, 0.085, 10), 0.028, 0.025, back)
    tail = [(-0.16, 0, 0.022), (-0.27, -0.015, 0.02), (-0.36, 0.04, 0.018), (-0.37, 0.14, 0.016), (-0.30, 0.19, 0.014),
            (-0.24, 0.15, 0.013)]
    for k, (a, b) in enumerate(zip(tail, tail[1:])):
        m.rod(a, b, 0.022 - k * 0.0034, side, 5)
    for sy in (-1, 1):
        for x, y in ((0.02, 0.10), (-0.025, 0.17), (-0.055, 0.25)):
            disc(m, x, sy * y, 0.028, 0.018, 0.008, mark, 4)
        path(m, [(0.19, sy * 0.045, 0.03), (0.27, sy * 0.075, 0.015), (0.29, sy * 0.04, 0.012)], 0.012, back, 3)
    for x in (0.02, 0.055, 0.09):
        for sy in (-1, 1):
            flat(m, [(x, sy * 0.02 - 0.006), (x + 0.012, sy * 0.045 - 0.006), (x - 0.012, sy * 0.045 + 0.006),
                     (x - 0.016, sy * 0.02 + 0.006)][::sy], 0.054, 0.006, f)


FISH = {  # name: (builder, raw colours, cooked colours)
    "canal_fish": (canal_fish, ("i_teal", "i_bluegrey", "i_pale", "i_teal", "i_navy"), "skewer",
                   ("i_cookedd", "i_cooked", "i_cookedl", "i_cookedd", "i_dbrown")),
    "eel": (eel, ("i_dolive", "i_olive", "i_yellow", "i_dolive", "i_black"), "skewers",
            ("i_dbrown", "i_cookedd", "i_cooked", "i_char", "i_char")),
    "mudcarp": (mudcarp, ("i_dbrown", "i_brown", "i_tan", "i_dbrown", "i_dbrown"), "tray",
                ("i_cookedd", "i_cooked", "i_cookedl", "i_dbrown", "i_dbrown")),
    "silverfin": (silverfin, ("i_bluegrey", "i_silver", "i_white", "i_pale", "i_navy"), "rack",
                  ("i_cooked", "i_cookedl", "i_cream", "i_cooked", "i_cookedd")),
    "ditch_crab": (ditch_crab, ("i_moss", "i_dolive", "i_khaki", "i_olive", "i_cream"), "tray",
                   ("i_crabred", "i_red", "i_orange", "i_orange", "i_cream")),
    "sluice_catfish": (sluice_catfish, ("i_indigo", "i_slate", "i_cream", "i_violet", "i_black"), "pan",
                       ("i_dbrown", "i_brown", "i_cream", "i_cookedd", "i_char")),
    "underpass_pike": (underpass_pike, ("i_moss", "i_green", "i_cream", "i_orange", "i_cream"), "paper",
                       ("i_cookedd", "i_cooked", "i_cookedl", "i_dbrown", "i_dbrown")),
    "lamp_eel": (lamp_eel, ("i_black", "i_indigo", "i_violet", "i_indigo", "glow:cyan*3"), "bowl",
                 ("i_char", "i_dbrown", "i_cookedd", "i_char", "glow:cyan*1.6")),
    "pond_ray": (pond_ray, ("i_dgrey", "i_ash", "i_cream", "i_dgrey", "i_orange"), "leaf",
                 ("i_cookedd", "i_cooked", "i_cookedl", "i_dbrown", "i_dbrown")),
    "old_sturgeon": (old_sturgeon, ("i_dolive", "i_khaki", "i_cream", "i_dolive", "i_gold"), "plank",
                     ("i_char", "i_cookedd", "i_cooked", "i_dbrown", "i_gold")),
    "brinefin": (brinefin, ("i_dred", "i_pink", "i_cream", "i_orange", "i_dred"), "salt",
                 ("i_cookedd", "i_orange", "i_cookedl", "i_crabred", "i_dbrown")),
    "trench_ray": (trench_ray, ("i_white", "i_pale", "i_white", "i_violet", "glow:violet*2.5"), "tray",
                   ("i_cookedl", "i_cooked", "i_cream", "i_cookedd", "i_dbrown")),
}


def grill(m, name):
    """Dark bars left by the fire, across what was cooked."""
    lines = {"canal_fish": (-0.08, 0.0, 0.07), "mudcarp": (-0.08, 0.0), "silverfin": (-0.10, 0.0, 0.09),
             "underpass_pike": (-0.16, -0.05, 0.06), "old_sturgeon": (-0.12, 0.0, 0.12), "brinefin": (-0.07, 0.02),
             "sluice_catfish": (-0.03, 0.09), "pond_ray": (-0.08, 0.0, 0.07), "trench_ray": (-0.07, 0.03)}
    top = {"canal_fish": 0.094, "mudcarp": 0.153, "silverfin": 0.066, "underpass_pike": 0.094, "old_sturgeon": 0.142,
           "brinefin": 0.114, "sluice_catfish": 0.13, "pond_ray": 0.074, "trench_ray": 0.056}
    for x in lines.get(name, ()):
        m.box((x, 0, top[name]), (0.022, 0.13, 0.008), "i_char", 0, turn=28)


def serve(m, how):
    """What cooked food lies on, under it."""
    if how == "skewer":
        m.rod((-0.47, 0, 0.04), (0.47, 0, 0.05), 0.014, "i_wood", 5)
        m.rod((0.47, 0, 0.05), (0.53, 0, 0.052), 0.014, "i_wood", 5, top=0.002)
    elif how == "tray":
        flat(m, chamfer(0.70, 0.50, 0.07), -0.03, 0.025, "i_steel")
        for sy in (-1, 1):
            m.box((0, sy * 0.245, 0.005), (0.56, 0.02, 0.035), "i_chrome")
        for sx in (-1, 1):
            m.box((sx * 0.345, 0, 0.005), (0.02, 0.36, 0.035), "i_chrome")
    elif how == "skewers":
        for x in (-0.12, 0.12):
            m.rod((x - 0.03, -0.27, 0.035), (x + 0.03, 0.24, 0.04), 0.015, "i_wood", 5)
            m.rod((x + 0.03, 0.24, 0.04), (x + 0.037, 0.30, 0.04), 0.015, "i_wood", 5, top=0.002)
            m.box((x - 0.031, -0.28, 0.035), (0.04, 0.05, 0.03), "i_red")
    elif how == "rack":
        for x in (-0.33, -0.22, -0.11, 0.0, 0.11, 0.22, 0.33):
            m.rod((x, -0.21, 0.0), (x, 0.21, 0.0), 0.009, "i_dsteel", 4)
        for y in (-0.21, 0.21):
            m.rod((-0.37, y, 0.0), (0.37, y, 0.0), 0.016, "i_dsteel", 4)
    elif how == "paper":
        flat(m, [(-0.45, -0.10), (-0.05, -0.17), (0.07, -0.02), (0.02, 0.19), (-0.42, 0.13)], -0.02, 0.016, "i_paper")
        for y in (-0.08, -0.04, 0.09):
            m.box((-0.24, y, -0.002), (0.28, 0.016, 0.005), "i_dgrey", 0, turn=-4)
        flat(m, [(-0.17, -0.155), (-0.09, -0.16), (0.0, 0.16), (-0.08, 0.17)], 0.10, 0.008, "i_paper")
        m.box((-0.095, 0.0, 0.112), (0.02, 0.30, 0.008), "i_red", 0, turn=-15)
    elif how == "pan":
        disc(m, 0.02, 0, -0.04, 0.36, 0.035, "i_black", 12)
        ring(m, (0.02, 0, 0.0), 0.35, 0.028, "i_dgrey", n=12)
        m.rod((-0.32, 0, 0.0), (-0.66, 0, 0.0), 0.030, "i_dgrey", 6)
        m.rod((-0.50, 0, 0.0), (-0.68, 0, 0.0), 0.038, "i_brown", 6)
    elif how == "bowl":
        disc(m, 0, 0, -0.07, 0.22, 0.05, "i_brown", 12, top=0.33)
        disc(m, 0, 0, -0.02, 0.30, 0.012, "i_cream", 10)
        ring(m, (0, 0, -0.008), 0.32, 0.030, "i_red", n=10, sides=3)
        for x, y in ((0.03, -0.04), (-0.05, 0.03), (0.06, 0.06), (-0.02, -0.08)):
            m.box((x, y, 0.004), (0.035, 0.018, 0.012), "i_green", 0, turn=x * 900)
    elif how == "leaf":
        flat(m, [(-0.42, 0.0), (-0.25, -0.17), (0.0, -0.25), (0.24, -0.20), (0.40, -0.04), (0.46, 0.04), (0.28, 0.17),
                 (0.02, 0.25), (-0.24, 0.20)], -0.02, 0.016, "i_green")
        m.rod((-0.50, -0.02, -0.01), (0.40, 0.02, 0.0), 0.008, "i_moss", 4)
    elif how == "plank":
        flat(m, [(-0.46, -0.19), (0.44, -0.20), (0.50, -0.10), (0.50, 0.12), (0.42, 0.19), (-0.45, 0.20)], -0.06, 0.055,
             "i_wood")
        for x, y in ((0.33, -0.13), (-0.33, 0.14)):
            disc(m, x, y, -0.005, 0.05, 0.025, "i_yellow", 8)  # a slice of something sharp
            disc(m, x, y, 0.02, 0.035, 0.006, "i_cream", 8)
    elif how == "salt":
        flat(m, ellipse(0.0, 0.02, 0.38, 0.27, 11), -0.03, 0.025, "i_white")
        for k in range(7):
            a = k * 2.4
            m.box((0.31 * math.cos(a), 0.02 + 0.22 * math.sin(a), 0.004), (0.03, 0.03, 0.025), "i_pale", 0, turn=k * 37)


def _fish(name, build, raw, how, cooked):
    turn = {"ditch_crab": 0, "lamp_eel": 0, "eel": 18, "pond_ray": 40, "trench_ray": 35}.get(name, 30)

    def make_raw(m):
        m.push((0, 0, 0), turn)
        build(m, raw)
        m.pop()

    def make_cooked(m):
        m.push((0, 0, 0), turn)
        build(m, cooked, False)
        grill(m, name)
        serve(m, how)
        m.pop()
    ITEMS["raw_" + name] = make_raw
    ITEMS["cooked_" + name] = make_cooked


for _n, _row in FISH.items():
    _fish(_n, *_row)


@item
def burnt_fish(m):
    body(m, [(-0.17, 0), (0.22, 0)], [0.02, 0.055, 0.095, 0.10, 0.085, 0.02], 0.035, "i_char", "i_char", "i_black")
    for x in (-0.10, -0.02, 0.06):  # cracked to the bone
        path(m, [(x, -0.06, 0.06), (x + 0.025, 0.0, 0.077), (x, 0.065, 0.06)], 0.009, "i_ash", 4)
    m.rod((-0.17, 0, 0.022), (-0.29, 0, 0.022), 0.010, "i_bone", 5)
    for x in (-0.20, -0.25):
        m.rod((x + 0.02, -0.065, 0.014), (x - 0.02, 0.065, 0.014), 0.008, "i_bone", 4)
    fin(m, [(-0.28, 0), (-0.36, 0.08), (-0.33, 0), (-0.36, -0.08)], 0.012, "i_char")
    eye(m, 0.14, 0.025, 0.063, 0.028, "i_ash")
    for x, y in ((0.04, 0.035), (-0.06, -0.03)):
        m.box((x, y, 0.071), (0.03, 0.014, 0.008), "glow:sodium*2", 0, turn=40)


# -- tins and food ----------------------------------------------------------------------------------------------------
def fishmark(m, x, y, z, size, surface, long_=1.0):
    m.push((x, y, z), 0, size)
    flat(m, ellipse(0.1, 0, 0.55 * long_, 0.28 / long_, 10), 0, 0.03 / size, surface)
    flat(m, [(-0.35 * long_, 0.0), (-0.85 * long_, -0.32), (-0.85 * long_, 0.32)], 0, 0.028 / size, surface)
    m.pop()


@item
def tinned_silverfin(m):  # a flat sardine tin with its key
    flat(m, chamfer(0.40, 0.24, 0.06), 0.0, 0.085, "i_chrome", 20)
    m.push((0, 0, 0), 20)
    flat(m, chamfer(0.33, 0.18, 0.045), 0.085, 0.012, "i_blue")
    fishmark(m, 0.0, 0.0, 0.097, 0.13, "i_white", 1.15)
    ring(m, (0.215, 0.07, 0.09), 0.035, 0.010, "i_steel", n=10)
    m.box((0.175, 0.07, 0.092), (0.07, 0.014, 0.012), "i_steel", 0)
    m.pop()


@item
def tinned_sluice_catfish(m):  # a wide round can
    disc(m, 0, 0, 0, 0.17, 0.13, "i_violet", 14)
    disc(m, 0, 0, 0.0, 0.178, 0.02, "i_chrome", 14)
    disc(m, 0, 0, 0.115, 0.178, 0.022, "i_chrome", 14)
    disc(m, 0, 0, 0.137, 0.135, 0.008, "i_violet", 14)
    fishmark(m, -0.005, 0.0, 0.145, 0.11, "i_cream", 0.9)
    for sy in (-1, 1):
        path(m, [(0.06, sy * 0.01, 0.16), (0.10, sy * 0.06, 0.16), (0.07, sy * 0.10, 0.16)], 0.008, "i_cream", 4)


@item
def tinned_lamp_eel(m):  # a tall narrow can, standing, with a lit seal
    disc(m, 0, 0, 0, 0.095, 0.30, "i_indigo", 12)
    for z in (0.0, 0.275):
        disc(m, 0, 0, z, 0.103, 0.028, "i_chrome", 12)
    disc(m, 0, 0, 0.10, 0.099, 0.10, "i_black", 12)
    path(m, [(-0.06, -0.082, 0.12), (-0.03, -0.098, 0.18), (0.0, -0.102, 0.12), (0.03, -0.098, 0.18), (0.06, -0.082, 0.12)],
         0.012, "glow:cyan*2.5", 4)
    disc(m, 0, 0, 0.303, 0.048, 0.014, "glow:cyan*2", 8)


@item
def tinned_old_sturgeon(m):  # a broad gold tin with a dark lid, the good stuff
    disc(m, 0, 0, 0, 0.21, 0.075, "i_gold", 8)
    disc(m, 0, 0, 0.075, 0.225, 0.028, "i_brass", 8)
    disc(m, 0, 0, 0.103, 0.17, 0.014, "i_black", 8)
    ring(m, (0, 0, 0.118), 0.14, 0.008, "i_gold", n=8)
    fishmark(m, 0.0, 0.0, 0.117, 0.12, "i_gold", 1.25)
    for x in (-0.06, -0.02, 0.02, 0.06):
        flat(m, [(x - 0.013, 0.028), (x + 0.013, 0.028), (x, 0.062)], 0.117, 0.02, "i_gold")


@item
def ration_bar(m):
    m.push((0, 0, 0), 28)
    m.box((-0.03, 0, 0.04), (0.30, 0.14, 0.07), "i_orange", 0.022)
    m.box((-0.06, 0, 0.041), (0.11, 0.146, 0.074), "i_black", 0.015)
    m.box((-0.06, 0, 0.082), (0.06, 0.09, 0.008), "i_yellow", 0)
    flat(m, [(-0.215, -0.07), (-0.175, -0.07), (-0.175, 0.07), (-0.215, 0.07), (-0.195, 0.035), (-0.215, 0.0),
             (-0.195, -0.035)], 0.03, 0.02, "i_orange")
    m.box((0.155, 0, 0.04), (0.11, 0.115, 0.058), "i_brown", 0.012)
    for x in (0.135, 0.175):
        m.box((x, 0, 0.072), (0.014, 0.10, 0.008), "i_tan", 0)
    face(m, [(0.11, -0.072, 0.07), (0.16, -0.10, 0.045), (0.12, -0.085, 0.02)], "i_chrome")
    face(m, [(0.115, 0.074, 0.07), (0.13, 0.085, 0.02), (0.175, 0.11, 0.06)], "i_chrome")
    m.pop()


@item
def empty_tin(m):  # a dented food can, lid bent up
    disc(m, 0, 0, 0, 0.11, 0.25, "i_chrome", 12)
    disc(m, 0, 0, 0.05, 0.114, 0.13, "i_red", 12)
    m.box((0.0, -0.113, 0.115), (0.085, 0.008, 0.07), "i_cream", 0)
    disc(m, 0.0, -0.118, 0.11, 0.0, 0.0, "i_cream", 4)
    m.ball((0.0, -0.119, 0.11), 0.028, "i_orange", 8, 4)
    disc(m, 0, 0, 0.251, 0.098, 0.004, "i_black", 12)
    ring(m, (0, 0, 0.252), 0.104, 0.009, "i_chrome", n=12)
    m.push((0.0, 0.10, 0.255), 0)
    m.cyl((0, 0.045, 0.085), 0.095, 0.012, "i_steel", "z", 12, turn=(-62, 0, 0))
    m.pop()


@item
def fish_tin(m):  # an empty shallow tin and its lid, waiting for a fish
    flat(m, chamfer(0.32, 0.22, 0.06), 0.0, 0.016, "i_steel", -18)
    m.push((0, 0, 0), -18)
    for a, b in zip(chamfer(0.32, 0.22, 0.06), chamfer(0.32, 0.22, 0.06)[1:] + chamfer(0.32, 0.22, 0.06)[:1]):
        m.rod((a[0], a[1], 0.055), (b[0], b[1], 0.055), 0.014, "i_chrome", 4)
        face(m, [(a[0], a[1], 0.016), (b[0], b[1], 0.016), (b[0], b[1], 0.055), (a[0], a[1], 0.055)], "i_steel")
        face(m, [(a[0], a[1], 0.055), (b[0], b[1], 0.055), (b[0], b[1], 0.016), (a[0], a[1], 0.016)], "i_dsteel")
    m.pop()
    m.push((0.17, -0.11, 0.0), 25)
    flat(m, chamfer(0.27, 0.18, 0.05), 0.058, 0.016, "i_chrome")
    flat(m, chamfer(0.19, 0.11, 0.035), 0.074, 0.008, "i_steel")
    m.pop()


@item
def fish_oil(m):  # a corked bottle of amber oil, lying
    m.push((0, 0, 0.09), -35)
    m.cyl((-0.06, 0, 0), 0.09, 0.22, "i_amberglass", "x", 10)
    m.cyl((0.08, 0, 0), 0.09, 0.06, "i_amberglass", "x", 10, top=0.034)
    m.cyl((0.15, 0, 0), 0.034, 0.08, "i_amberglass", "x", 8)
    m.cyl((0.192, 0, 0), 0.042, 0.016, "i_gold", "x", 8)
    m.cyl((0.225, 0, 0), 0.028, 0.05, "i_wood", "x", 8, top=0.034)
    m.cyl((-0.07, 0, 0), 0.093, 0.11, "i_cream", "x", 10)
    fishmark(m, -0.07, 0.0, 0.091, 0.055, "i_brown")
    m.pop()


# -- what is worn, as it lies -------------------------------------------------------------------------------------------
@item
def bin_lid(m):
    disc(m, 0, 0, 0, 0.29, 0.02, "i_steel", 14)
    disc(m, 0, 0, 0.02, 0.265, 0.045, "i_chrome", 14, top=0.17)
    disc(m, 0, 0, 0.065, 0.17, 0.02, "i_chrome", 14, top=0.11)
    ring(m, (0, 0, 0.012), 0.285, 0.018, "i_dsteel", n=14)
    for k in range(7):
        a = k * TAU / 7
        m.rod((0.11 * math.cos(a), 0.11 * math.sin(a), 0.088), (0.245 * math.cos(a), 0.245 * math.sin(a), 0.048), 0.011,
              "i_dsteel", 4)
    ring(m, (0, 0, 0.085), 0.075, 0.020, "i_black", "y", n=8, arc=(0, 180), ry=0.07)


@item
def hard_hat(m):
    m.ball((0, 0, 0.02), 0.17, "i_yellow", 14, 5, 0.9, True)
    disc(m, 0, -0.01, 0.0, 0.205, 0.022, "i_yellow", 14)
    flat(m, [(-0.12, -0.14), (-0.07, -0.265), (0.07, -0.265), (0.12, -0.14)], 0.004, 0.018, "i_yellow")
    ring(m, (0, 0, 0.022), 0.16, 0.022, "i_mustard", "x", n=8, arc=(8, 172), ry=0.145)
    for x in (-0.085, 0.085):
        ring(m, (x, 0, 0.022), 0.14, 0.009, "i_mustard", "x", n=8, arc=(15, 165), ry=0.125)
    disc(m, 0, 0, 0.022, 0.176, 0.02, "i_black", 14)
    m.box((0.02, -0.162, 0.075), (0.07, 0.03, 0.045), "i_white")


@item
def plate_helm(m):  # welded steel, a slit, a red crest
    disc(m, 0, 0, 0, 0.20, 0.03, "i_dsteel", 10)
    disc(m, 0, 0, 0.03, 0.17, 0.17, "i_steel", 10, top=0.155)
    m.ball((0, 0, 0.20), 0.155, "i_steel", 10, 3, 0.55, True)
    m.box((0, -0.163, 0.125), (0.21, 0.03, 0.035), "i_black", 0)
    m.box((0, -0.172, 0.155), (0.24, 0.035, 0.022), "i_dsteel")
    m.box((0, -0.172, 0.065), (0.035, 0.035, 0.09), "i_dsteel")
    for x in (-0.11, -0.06, 0.06, 0.11):
        m.ball((x, -0.158, 0.065), 0.016, "i_brass", 6, 3)
    for sx in (-1, 1):
        disc(m, sx * 0.175, 0.0, 0.08, 0.045, 0.04, "i_dsteel", 8)
    m.prism([(-0.17, 0.19), (-0.10, 0.31), (0.06, 0.33), (0.17, 0.22), (0.08, 0.25), (-0.05, 0.27)], 0.035, "i_red",
            (-0.018, 0, 0), axis="x")


@item
def welding_mask(m):  # lies on its back: a tall shield with a green window
    flat(m, [(-0.11, -0.22), (0.11, -0.22), (0.19, -0.08), (0.18, 0.15), (0.10, 0.22), (-0.10, 0.22), (-0.18, 0.15),
             (-0.19, -0.08)], 0.02, 0.05, "i_black")
    flat(m, [(-0.085, -0.185), (0.085, -0.185), (0.14, -0.07), (0.135, 0.13), (0.07, 0.18), (-0.07, 0.18), (-0.135, 0.13),
             (-0.14, -0.07)], 0.07, 0.03, "i_dolive")
    m.box((0, 0.045, 0.108), (0.21, 0.12, 0.025), "i_chrome")
    m.box((0, 0.045, 0.122), (0.155, 0.07, 0.012), "glow:green*1.4", 0)
    for sx in (-1, 1):
        disc(m, sx * 0.165, 0.05, 0.05, 0.04, 0.05, "i_brass", 8)
    for x in (-0.07, 0.0, 0.07):
        m.box((x, -0.11, 0.103), (0.03, 0.09, 0.01), "i_black", 0)
    ring(m, (0, 0.14, 0.02), 0.20, 0.022, "i_brown", n=10, arc=(15, 165), ry=0.14)


@item
def canvas_pack(m):
    m.box((0, -0.02, 0.085), (0.34, 0.36, 0.17), "i_canvas", 0.06)
    m.box((0, 0.05, 0.18), (0.355, 0.23, 0.05), "i_khaki", 0.022)
    m.box((0, -0.13, 0.18), (0.22, 0.11, 0.05), "i_canvas", 0.022)
    for x in (-0.10, 0.10):
        m.box((x, -0.035, 0.21), (0.038, 0.25, 0.018), "i_dbrown", 0)
        m.box((x, -0.10, 0.222), (0.052, 0.034, 0.016), "i_brass", 0)
    m.cyl((0, 0.215, 0.11), 0.072, 0.44, "i_red", "x", 9)  # a bedroll across the top
    for x in (-0.13, 0.13):
        m.cyl((x, 0.215, 0.11), 0.078, 0.035, "i_dbrown", "x", 9)
    for sx in (-1, 1):
        m.box((sx * 0.20, -0.05, 0.075), (0.07, 0.19, 0.12), "i_khaki", 0.02)


@item
def work_gloves(m):
    for x, y, turn, flip, surface in ((-0.12, -0.02, 22, 1, "i_tan"), (0.13, 0.02, -28, -1, "i_tan")):
        m.push((x, y, 0.0), turn)
        flat(m, [(-0.075, -0.07), (0.075, -0.07), (0.085, 0.06), (-0.085, 0.06)], 0.0, 0.06, surface)
        for i, length in enumerate((0.09, 0.12, 0.125, 0.10)):
            fx = -0.064 + i * 0.043
            m.box((fx + (i - 1.5) * 0.007, 0.06 + length / 2, 0.028), (0.036, length, 0.045), surface, 0.012,
                  turn=-(i - 1.5) * 6)
        m.box((flip * 0.105, 0.0, 0.025), (0.042, 0.12, 0.045), surface, 0.012, turn=-flip * 38)
        m.box((0, -0.105, 0.035), (0.18, 0.08, 0.072), "i_red", 0.018)
        m.box((0, 0.01, 0.064), (0.12, 0.075, 0.012), "i_brown", 0)
        m.pop()


def blade_shiv(m):
    flat(m, [(0.0, -0.032), (0.20, -0.028), (0.30, 0.045), (0.14, 0.04), (0.11, 0.028), (0.0, 0.03)], 0.012, 0.018, "i_steel")
    flat(m, [(0.05, -0.02), (0.13, -0.012), (0.10, 0.018), (0.04, 0.012)], 0.03, 0.003, "i_rust")
    m.box((-0.085, 0, 0.022), (0.18, 0.055, 0.042), "i_dbrown")
    for i in range(4):
        m.box((-0.14 + i * 0.04, 0, 0.022), (0.02, 0.064, 0.05), "i_blue", 0.006, turn=12)
    path(m, [(-0.17, 0.0, 0.022), (-0.21, -0.03, 0.008), (-0.19, -0.075, 0.006)], 0.008, "i_blue", 4)


def blade_vibro(m):
    m.box((-0.14, 0, 0.03), (0.21, 0.058, 0.05), "i_black", 0.015)
    for i in range(3):
        m.box((-0.20 + i * 0.06, 0, 0.03), (0.018, 0.066, 0.058), "i_dgrey", 0.005)
    m.box((-0.265, 0, 0.03), (0.05, 0.075, 0.055), "i_chrome")
    m.box((-0.015, 0, 0.032), (0.05, 0.17, 0.062), "i_chrome")
    m.box((-0.015, 0, 0.066), (0.028, 0.05, 0.012), "glow:cyan*3", 0)
    flat(m, [(0.01, -0.052), (0.43, -0.052), (0.55, 0.02), (0.50, 0.055), (0.01, 0.055)], 0.018, 0.026, "i_white")
    flat(m, [(0.06, 0.008), (0.40, 0.008), (0.44, 0.032), (0.06, 0.032)], 0.044, 0.006, "i_dgrey")
    path(m, [(0.02, -0.06, 0.03), (0.43, -0.06, 0.03), (0.555, 0.018, 0.03)], 0.012, "glow:cyan*3", 4)


@item
def shiv(m):
    m.push((0, 0, 0), 38, 1.2)
    blade_shiv(m)
    m.pop()


@item
def vibro_blade(m):
    m.push((0, 0, 0), 38)
    blade_vibro(m)
    m.pop()


@item
def grip_brace(m):  # a forearm's worth of brace: two cuffs, struts and a hooked grip
    m.push((0, 0, 0.0), 24)
    for x, r in ((-0.17, 0.11), (0.03, 0.09)):
        ring(m, (x, 0, r), r, 0.028, "i_dbrown", "x", n=7, arc=(-50, 230))
        ring(m, (x, 0, r), r + 0.01, 0.012, "i_chrome", "x", n=5, arc=(20, 160))
    for sy in (-0.075, 0.075):
        path(m, [(-0.20, sy, 0.17), (0.03, sy * 0.8, 0.145), (0.20, sy * 0.55, 0.07)], 0.024, "i_chrome", 5)
    m.rod((-0.15, 0, 0.215), (0.06, 0, 0.18), 0.032, "i_dsteel", 8)
    m.rod((0.06, 0, 0.18), (0.16, 0, 0.11), 0.016, "i_chrome", 6)
    m.box((-0.06, 0, 0.245), (0.07, 0.035, 0.02), "glow:cyan*2.5", 0)
    for y in (-0.055, 0.0, 0.055):
        path(m, [(0.20, y, 0.07), (0.29, y, 0.085), (0.33, y, 0.04), (0.30, y, 0.012)], 0.017, "i_chrome", 4)
    m.box((0.20, 0, 0.065), (0.055, 0.16, 0.055), "i_teal")
    m.pop()


def vest_outline(w=1.0):
    return [(-0.19 * w, -0.24), (0.19 * w, -0.24), (0.20 * w, 0.04), (0.14 * w, 0.09), (0.16 * w, 0.22), (0.09 * w, 0.24),
            (0.035, 0.09), (0.0, 0.06), (-0.035, 0.09), (-0.09 * w, 0.24), (-0.16 * w, 0.22), (-0.14 * w, 0.09),
            (-0.20 * w, 0.04)]


@item
def riveted_vest(m):  # leather, rows of rivets, two springs over the shoulders
    flat(m, vest_outline(), 0.0, 0.055, "i_brown")
    m.box((0, -0.09, 0.056), (0.012, 0.29, 0.008), "i_black", 0)
    for y in (-0.195, -0.105, -0.015):
        for x in (-0.14, -0.07, 0.07, 0.14):
            stud(m, x, y, 0.054, 0.023, "i_chrome")
    for sx in (-1, 1):
        for i in range(3):
            ring(m, (sx * 0.115, 0.085 + i * 0.05, 0.062), 0.038, 0.013, "i_dsteel", "y", n=4, arc=(0, 180))
    m.box((0, -0.225, 0.062), (0.37, 0.035, 0.016), "i_dbrown", 0)
    m.box((0, -0.225, 0.074), (0.07, 0.048, 0.012), "i_brass")


@item
def armour_vest(m):  # plates on canvas, big shoulders
    flat(m, vest_outline(1.08), 0.0, 0.05, "i_olive")
    flat(m, [(-0.14, -0.02), (0.14, -0.02), (0.15, 0.04), (0.10, 0.085), (0.0, 0.05), (-0.10, 0.085), (-0.15, 0.04)],
         0.05, 0.065, "i_dsteel")
    flat(m, [(-0.085, 0.0), (0.085, 0.0), (0.095, 0.035), (0.0, 0.025), (-0.095, 0.035)], 0.115, 0.014, "i_orange")
    for y, w in ((-0.075, 0.30), (-0.14, 0.28), (-0.205, 0.26)):
        m.box((0, y, 0.075), (w, 0.052, 0.055), "i_steel", 0.015)
    for sx in (-1, 1):
        m.push((sx * 0.175, 0.19, 0.0), -sx * 14)
        flat(m, chamfer(0.17, 0.14, 0.04), 0.03, 0.07, "i_dsteel")
        flat(m, chamfer(0.11, 0.09, 0.03), 0.10, 0.03, "i_steel")
        m.pop()
        for y in (-0.075, -0.14):
            m.ball((sx * 0.12, y, 0.105), 0.016, "i_brass", 6, 3)


@item
def fabricators_apron(m):  # mustard canvas, neck loop, ties, pockets and scorches
    flat(m, [(-0.21, -0.28), (0.21, -0.28), (0.17, 0.03), (0.095, 0.06), (0.085, 0.22), (-0.085, 0.22), (-0.095, 0.06),
             (-0.17, 0.03)], 0.0, 0.035, "i_mustard")
    ring(m, (0, 0.225, 0.022), 0.075, 0.016, "i_dbrown", n=8, arc=(0, 180), ry=0.10)
    for sx in (-1, 1):
        path(m, [(sx * 0.17, 0.03, 0.025), (sx * 0.30, 0.02, 0.015), (sx * 0.33, -0.08, 0.012)], 0.016, "i_dbrown", 4)
    m.box((0, -0.11, 0.045), (0.29, 0.13, 0.024), "i_brown")
    for x in (-0.06, 0.06):
        m.box((x, -0.11, 0.06), (0.008, 0.12, 0.006), "i_dbrown", 0)
    m.rod((-0.10, -0.08, 0.065), (-0.12, 0.05, 0.07), 0.016, "i_chrome", 6)
    m.rod((0.02, -0.08, 0.065), (0.04, 0.03, 0.07), 0.018, "i_red", 6)
    m.rod((0.095, -0.08, 0.065), (0.11, 0.01, 0.07), 0.012, "i_wood", 5)
    for x, y, r in ((0.11, -0.22, 0.036), (-0.13, -0.23, 0.025), (-0.04, 0.13, 0.028)):
        disc(m, x, y, 0.035, r, 0.004, "i_char", 7)


# -- materials --------------------------------------------------------------------------------------------------------
@item
def scrap_steel(m):
    flat(m, [(-0.24, -0.11), (0.02, -0.17), (0.10, -0.02), (-0.04, 0.11), (-0.19, 0.06)], 0.0, 0.032, "i_steel")
    m.push((0.10, 0.02, 0.07), (8, -16, 35))
    m.box((0, 0, 0), (0.32, 0.12, 0.028), "i_rust")
    m.box((0.02, 0.06, 0.035), (0.28, 0.022, 0.075), "i_rust")
    m.pop()
    m.rod((-0.22, 0.10, 0.04), (0.14, -0.14, 0.085), 0.034, "i_dsteel", 7)
    m.push((-0.04, 0.10, 0.06), (-14, 10, -20))
    flat(m, [(-0.10, -0.06), (0.11, -0.02), (-0.03, 0.12)], 0.0, 0.025, "i_chrome")
    m.pop()
    gear(m, 0.17, 0.13, 0.0, 0.075, 0.035, "i_dsteel", 6)


@item
def copper_wire(m):  # a loose coil, ends trailing
    for k, (x, y, z, r) in enumerate(((0, 0, 0.018, 0.17), (0.035, 0.015, 0.042, 0.155), (-0.02, -0.012, 0.064, 0.16),
                                      (0.012, 0.028, 0.086, 0.14))):
        ring(m, (x, y, z), r, 0.015, "i_copper", n=14)
    path(m, [(0.14, -0.08, 0.05), (0.24, -0.14, 0.012), (0.30, -0.07, 0.012), (0.28, 0.01, 0.012)], 0.013, "i_copper", 4)
    m.box((-0.155, 0.01, 0.05), (0.07, 0.04, 0.09), "i_blue")


@item
def coil_winding(m):  # a heavy spool, wooden cheeks, lying
    m.push((0, 0, 0.165), -30)
    m.cyl((0, 0, 0), 0.115, 0.22, "i_copper", "x", 10)
    for x in (-0.08, -0.04, 0.0, 0.04, 0.08):
        ring(m, (x, 0, 0), 0.118, 0.008, "i_brass", "x", n=10, sides=3)
    for x in (-0.135, 0.135):
        m.cyl((x, 0, 0), 0.165, 0.05, "i_wood", "x", 12)
        m.cyl((x * 1.22, 0, 0), 0.055, 0.02, "i_black", "x", 8)
    m.pop()


@item
def field_coil(m):  # an upright oval former, wound in red, on a foot
    m.box((0, 0, 0.025), (0.36, 0.14, 0.05), "i_dsteel")
    ring(m, (0, 0, 0.225), 0.15, 0.052, "i_red", "y", n=16, sides=6, ry=0.175)
    for a in (0, 60, 120, 180, 240, 300):
        x, z = 0.15 * math.cos(math.radians(a)), 0.225 + 0.175 * math.sin(math.radians(a))
        m.box((x, 0, z), (0.052, 0.13, 0.052), "i_black", 0.008, turn=(0, -a, 0))
    for x in (-0.07, 0.07):
        m.cyl((x, 0, 0.43), 0.024, 0.07, "i_brass", "z", 8)
    m.box((0, -0.075, 0.03), (0.09, 0.02, 0.025), "glow:violet*2.5", 0)


def cell(m, band, cap="i_chrome", radius=0.07, length=0.30):
    m.cyl((0, 0, 0), radius, length, "i_black", "x", 12)
    m.cyl((-length * 0.05, 0, 0), radius * 1.04, length * 0.55, band, "x", 12)
    for x in (-1, 1):
        m.cyl((x * length / 2, 0, 0), radius * 0.92, 0.025, cap, "x", 12)
    m.cyl((length / 2 + 0.03, 0, 0), radius * 0.4, 0.04, cap, "x", 8)


@item
def spent_cell(m):
    m.push((0, 0, 0.072), 35)
    cell(m, "i_ash", "i_rust")
    for x, y, z in ((0.155, 0.02, 0.04), (0.16, -0.035, 0.015), (0.14, 0.045, 0.045), (0.175, 0.0, 0.035)):
        m.ball((x, y, z), 0.028, "i_white", 6, 3)
    m.box((-0.02, 0, 0.072), (0.11, 0.022, 0.008), "i_dred", 0, turn=38)
    m.box((-0.02, 0, 0.072), (0.11, 0.022, 0.008), "i_dred", 0, turn=-38)
    m.pop()


@item
def charge_cell(m):
    m.push((0, 0, 0.072), -35)
    cell(m, "i_teal")
    for x in (-0.11, 0.085):
        m.cyl((x, 0, 0), 0.077, 0.035, "i_cream", "x", 12)
    m.box((-0.015, 0, 0.073), (0.10, 0.032, 0.012), "glow:cyan*2.5", 0)
    path(m, [(-0.14, 0.0, 0.07), (-0.17, 0.07, 0.04), (-0.10, 0.09, -0.04)], 0.010, "i_copper", 4)
    m.pop()


@item
def power_pack(m):  # two cells taped side by side under a scrap of panel
    m.push((0, 0, 0), 25)
    for y in (-0.075, 0.075):
        m.push((0, y, 0.07), 0)
        cell(m, "i_green", "i_chrome", 0.068, 0.27)
        m.pop()
    m.box((-0.01, 0, 0.15), (0.17, 0.25, 0.024), "i_navy", 0.006)
    for y in (-0.06, 0.0, 0.06):
        m.box((-0.01, y, 0.165), (0.15, 0.008, 0.006), "i_chrome", 0)
    for x in (-0.115, 0.095):
        m.box((x, 0, 0.076), (0.038, 0.30, 0.16), "i_silver", 0)
    path(m, [(0.165, 0.075, 0.07), (0.22, 0.01, 0.10), (0.165, -0.075, 0.07)], 0.012, "i_red", 4)
    m.box((0.05, -0.09, 0.168), (0.035, 0.035, 0.02), "glow:green*3", 0)
    m.pop()


@item
def panel_cell(m):  # a square of solar panel, propped on its frame
    m.push((0, 0, 0.07), (20, 0, -15))
    m.box((0, 0, 0), (0.48, 0.38, 0.03), "i_chrome")
    for i in range(3):
        for j in range(2):
            m.box((-0.148 + i * 0.148, -0.085 + j * 0.17, 0.018), (0.136, 0.156, 0.012), "i_blue", 0.003)
            m.box((-0.148 + i * 0.148, -0.085 + j * 0.17, 0.026), (0.006, 0.15, 0.003), "i_pale", 0)
    m.pop()
    for x in (-0.16, 0.10):
        m.box((x, 0.14, 0.05), (0.03, 0.03, 0.10), "i_dsteel")
    path(m, [(0.20, 0.10, 0.08), (0.30, 0.05, 0.01), (0.30, -0.10, 0.01)], 0.010, "i_red", 4)


@item
def capacitor_bank(m):  # four tall cans on a rack, strapped with copper
    m.box((0, 0, 0.025), (0.36, 0.30, 0.05), "i_dsteel")
    for x in (-0.085, 0.085):
        for y in (-0.07, 0.07):
            disc(m, x, y, 0.05, 0.068, 0.23, "i_blue", 8)
            disc(m, x, y, 0.09, 0.071, 0.035, "i_pale", 8)
            disc(m, x, y, 0.28, 0.06, 0.016, "i_chrome", 8)
            disc(m, x, y, 0.296, 0.018, 0.04, "i_brass", 6)
        m.box((x, 0, 0.342), (0.035, 0.19, 0.014), "i_copper", 0.003)
    m.box((0, -0.155, 0.03), (0.09, 0.012, 0.025), "glow:amber*2.5", 0)


@item
def heavy_cell(m):  # a squat hazard-striped block with a handle and fat posts
    m.box((0, 0, 0.11), (0.40, 0.25, 0.22), "i_yellow", 0.03)
    for x in (-0.12, -0.02, 0.08):
        face(m, [(x, -0.127, 0.02), (x + 0.045, -0.127, 0.02), (x + 0.115, -0.127, 0.20), (x + 0.07, -0.127, 0.20)], "i_black")
    m.box((0, 0, 0.232), (0.37, 0.22, 0.035), "i_black")
    for x, surface in ((-0.12, "i_red"), (0.12, "i_chrome")):
        disc(m, x, 0.02, 0.25, 0.042, 0.055, surface, 8)
        disc(m, x, 0.02, 0.305, 0.022, 0.025, "i_brass", 8)
    path(m, [(-0.09, -0.06, 0.245), (-0.07, -0.06, 0.33), (0.07, -0.06, 0.33), (0.09, -0.06, 0.245)], 0.018, "i_black", 6)


@item
def sealed_core(m):  # a warm ball in a cage
    disc(m, 0, 0, 0, 0.14, 0.05, "i_dsteel", 6)
    m.ball((0, 0, 0.19), 0.12, "i_black", 10, 6)
    ring(m, (0, 0, 0.19), 0.125, 0.020, "glow:amber*3", n=14)
    for axis in ("x", "y"):
        ring(m, (0, 0, 0.19), 0.150, 0.017, "i_brass", axis, n=14)
    ring(m, (0, 0, 0.245), 0.130, 0.014, "i_chrome", n=14)
    disc(m, 0, 0, 0.325, 0.055, 0.04, "i_chrome", 6)


@item
def gear_set(m):
    gear(m, -0.10, -0.02, 0.0, 0.165, 0.055, "i_steel", 10)
    for k in range(5):
        a = k * TAU / 5
        disc(m, -0.10 + 0.085 * math.cos(a), -0.02 + 0.085 * math.sin(a), 0.055, 0.022, 0.004, "i_black", 6)
    gear(m, 0.14, 0.085, 0.0, 0.115, 0.075, "i_brass", 8, 0.25)
    gear(m, 0.13, -0.15, 0.0, 0.075, 0.04, "i_rust", 6)


@item
def drive_unit(m):  # a gearbox: green casing, a cog at a window, a shaft out of the side
    m.box((0, 0, 0.11), (0.30, 0.22, 0.20), "i_green", 0.05)
    m.box((0, 0, 0.02), (0.38, 0.26, 0.04), "i_dsteel")
    for x in (-0.16, 0.16):
        for y in (-0.10, 0.10):
            disc(m, x, y, 0.04, 0.022, 0.02, "i_brass", 6)
    disc(m, -0.02, 0, 0.21, 0.095, 0.015, "i_black", 12)
    gear(m, -0.02, 0, 0.225, 0.082, 0.025, "i_brass", 8)
    m.cyl((0.20, 0, 0.12), 0.042, 0.12, "i_chrome", "x", 10)
    m.cyl((0.27, 0, 0.12), 0.075, 0.035, "i_steel", "x", 10)
    m.cyl((-0.17, 0, 0.12), 0.075, 0.05, "i_green", "x", 10)


@item
def servo_motor(m):  # a finned blue motor with a little pinion
    m.push((0, 0, 0.10), -30)
    m.cyl((-0.04, 0, 0), 0.085, 0.22, "i_blue", "x", 12)
    for x in (-0.12, -0.08, -0.04, 0.0, 0.04):
        m.cyl((x, 0, 0), 0.10, 0.016, "i_navy", "x", 12)
    m.box((0.095, 0, 0), (0.04, 0.22, 0.20), "i_chrome", 0.015)
    m.cyl((0.14, 0, 0), 0.022, 0.07, "i_chrome", "x", 8)
    for k in range(8):
        a = k * TAU / 8
        m.box((0.185, 0.045 * math.cos(a), 0.045 * math.sin(a)), (0.035, 0.022, 0.022), "i_brass", 0, turn=(math.degrees(a), 0, 0))
    m.cyl((0.185, 0, 0), 0.042, 0.035, "i_brass", "x", 8)
    m.cyl((-0.165, 0, 0), 0.07, 0.035, "i_black", "x", 10)
    for y, colour in ((-0.025, "i_red"), (0.025, "i_yellow")):
        path(m, [(-0.18, y, 0.02), (-0.24, y * 2, -0.06), (-0.23, y * 5, -0.09)], 0.011, colour, 4)
    m.pop()


@item
def servo_actuator(m):  # a long ram: orange barrel, bright rod, an eye at each end
    m.push((0, 0, 0.065), 40)
    m.cyl((-0.11, 0, 0), 0.062, 0.26, "i_orange", "x", 10)
    for x in (-0.23, 0.02):
        m.cyl((x, 0, 0), 0.072, 0.035, "i_black", "x", 10)
    m.cyl((0.15, 0, 0), 0.030, 0.23, "i_chrome", "x", 8)
    for x in (-0.29, 0.30):
        ring(m, (x, 0, 0), 0.042, 0.022, "i_dsteel", n=10)
    m.box((-0.10, 0, 0.07), (0.10, 0.06, 0.035), "i_black")
    path(m, [(-0.10, 0.0, 0.085), (-0.20, 0.07, 0.06), (-0.27, 0.09, -0.05)], 0.011, "i_black", 4)
    m.pop()


@item
def armour_plate(m):  # a thick bent plate with bolt holes and a stencil stripe
    m.push((0, 0, 0), -12)
    flat(m, [(-0.22, -0.17), (0.10, -0.17), (0.10, 0.17), (-0.22, 0.17), (-0.28, 0.09), (-0.28, -0.09)], 0.0, 0.05, "i_dolive")
    m.push((0.10, 0, 0.0), (0, -28, 0))
    flat(m, [(0.0, -0.17), (0.11, -0.17), (0.17, -0.09), (0.17, 0.09), (0.11, 0.17), (0.0, 0.17)], 0.0, 0.05, "i_olive")
    m.pop()
    for x in (-0.17, -0.09):
        face(m, [(x, -0.168, 0.052), (x + 0.04, -0.168, 0.052), (x + 0.10, 0.168, 0.052), (x + 0.06, 0.168, 0.052)], "i_yellow")
    for x, y in ((-0.23, -0.10), (-0.23, 0.10), (0.06, -0.12), (0.06, 0.12)):
        disc(m, x, y, 0.05, 0.028, 0.016, "i_chrome", 8)
        disc(m, x, y, 0.066, 0.012, 0.004, "i_black", 6)
    m.pop()


@item
def turbine_blade(m):  # a long twisted crescent with a red tip and a root block
    m.push((0, 0, 0.0), 35)
    n = 11
    rows = []
    for k in range(n + 1):
        t = k / n
        x = -0.34 + 0.76 * t
        y = 0.20 * (t * t) - 0.05
        w = (0.075 + 0.03 * math.sin(math.pi * min(t * 1.4, 1.0))) * (1.0 - 0.72 * t)
        twist = math.radians(38 * (1 - t) + 4)
        dy, dz = w * math.cos(twist), w * math.sin(twist)
        rows.append([(x, y - dy, 0.016), (x, y, 0.034 + dz), (x, y + dy, 0.016 + 2 * dz), (x, y, 0.016 + dz)])
    for k, (low, high) in enumerate(zip(rows, rows[1:])):
        for j in range(4):
            q = (j + 1) % 4
            surface = "i_red" if k >= n - 2 else "i_white" if j < 2 else "i_grey"
            face(m, [low[j], high[j], high[q], low[q]], surface)
    face(m, rows[-1][::-1], "i_red")
    m.box((-0.39, -0.05, 0.05), (0.11, 0.13, 0.10), "i_dsteel")
    for y in (-0.08, -0.02):
        disc(m, -0.39, y, 0.10, 0.018, 0.016, "i_brass", 6)
    m.pop()


@item
def spring_steel(m):  # leaves of a wagon spring lying on their side, bowed, eyes at the ends
    m.push((0, 0, 0), 36)
    for leaf, (half, out, surface) in enumerate(((0.37, 0.0, "i_bluesteel"), (0.28, -0.04, "i_steel"),
                                                 (0.19, -0.08, "i_bluesteel"))):
        bend = lambda x: out + 0.19 * x * x / 0.13 - 0.07
        pts = [half * (k / 3 - 1) for k in range(7)]
        for a, b in zip(pts, pts[1:]):
            slope = math.degrees(math.atan2(bend(b) - bend(a), b - a))
            m.box(((a + b) / 2, (bend(a) + bend(b)) / 2, 0.04), (math.dist((a, bend(a)), (b, bend(b))) + 0.008, 0.036, 0.08),
                  surface, 0, turn=slope)
    for x in (-0.38, 0.38):
        ring(m, (x, 0.19 * 0.38 * 0.38 / 0.13 - 0.07, 0.05), 0.040, 0.020, "i_dsteel", n=8)
    m.box((0, -0.11, 0.045), (0.07, 0.17, 0.10), "i_rust")
    m.pop()


@item
def pipe_length(m):
    m.push((0, 0, 0.075), 33)
    m.cyl((0, 0, 0), 0.060, 0.78, "i_chrome", "x", 10)
    for x in (-0.39, 0.39):
        m.cyl((x, 0, 0), 0.095, 0.05, "i_steel", "x", 10)
        m.cyl((x * 1.065, 0, 0), 0.040, 0.008, "i_black", "x", 10)
    m.cyl((0.12, 0, 0), 0.066, 0.09, "i_rust", "x", 10)
    m.pop()


@item
def rag(m):  # a checked cloth thrown down: one corner folded over, frayed, a knot
    m.push((0, 0, 0), 14)
    flat(m, [(-0.21, -0.16), (-0.12, -0.14), (-0.02, -0.17), (0.09, -0.14), (0.21, -0.16), (0.19, 0.02), (0.07, 0.17),
             (-0.06, 0.15), (-0.20, 0.17), (-0.18, 0.01)], 0.0, 0.022, "i_white")
    for x in (-0.10, 0.04):
        flat(m, [(x, -0.14), (x + 0.05, -0.145), (x + 0.045, 0.15), (x - 0.005, 0.15)], 0.022, 0.004, "i_red")
    for y in (-0.085, 0.045):
        flat(m, [(-0.19, y), (0.175, y), (0.14, y + 0.05), (-0.19, y + 0.05)], 0.027, 0.004, "i_red")
    flat(m, [(0.19, 0.02), (0.07, 0.17), (0.0, 0.0)], 0.036, 0.018, "i_pale")  # the corner, folded back
    flat(m, [(0.14, 0.03), (0.07, 0.115), (0.04, 0.035)], 0.055, 0.004, "i_red")
    for x, y in ((-0.19, -0.16), (-0.14, -0.15), (0.14, -0.155), (-0.20, 0.17), (-0.15, 0.165), (0.20, -0.15)):
        m.rod((x, y, 0.012), (x * 1.22, y * 1.25, 0.006), 0.007, "i_cream", 3)
    m.ball((-0.14, 0.10, 0.045), 0.06, "i_pale", 7, 4, 0.7)
    disc(m, -0.03, -0.045, 0.032, 0.04, 0.004, "i_dbrown", 7)
    m.pop()


@item
def plank(m):
    m.push((0, 0, 0), 30)
    flat(m, [(-0.42, -0.085), (0.38, -0.085), (0.44, -0.04), (0.39, -0.01), (0.45, 0.04), (0.40, 0.085), (-0.42, 0.085)],
         0.0, 0.06, "i_wood")
    for y in (-0.028, 0.032):
        m.box((-0.03, y, 0.061), (0.68, 0.008, 0.004), "i_dbrown", 0)
    for x, y in ((-0.34, -0.04), (-0.34, 0.045), (0.28, 0.03)):
        m.rod((x, y, 0.06), (x + 0.02, y, 0.125), 0.011, "i_chrome", 5)
        disc(m, x + 0.02, y, 0.12, 0.026, 0.01, "i_chrome", 7)
    m.pop()


@item
def nails(m):
    for x, y, a, z, surface in ((0.0, -0.08, 8, 0.02, "i_steel"), (0.02, 0.0, -22, 0.045, "i_chrome"),
                                (-0.02, 0.07, 34, 0.03, "i_dsteel"), (0.0, 0.02, 70, 0.07, "i_chrome"),
                                (0.04, -0.02, -58, 0.02, "i_steel"), (-0.05, 0.0, 115, 0.045, "i_steel")):
        m.push((x, y, z), a)
        m.rod((-0.13, 0, 0), (0.12, 0, 0), 0.018, surface, 5)
        m.rod((0.12, 0, 0), (0.17, 0, 0), 0.018, surface, 5, top=0.001)
        m.cyl((-0.14, 0, 0), 0.042, 0.022, surface, "x", 8)
        m.pop()


@item
def scrip(m):  # a banded stack of notes, fanned
    for k, (turn, x, surface) in enumerate(((-24, -0.05, "i_moss"), (-6, -0.01, "i_khaki"), (14, 0.04, "i_green"))):
        m.push((x, 0, k * 0.022), turn)
        m.box((0, 0, 0.011), (0.34, 0.18, 0.02), surface, 0.004)
        m.box((0, 0, 0.023), (0.29, 0.14, 0.004), "i_paper", 0)
        disc(m, 0.075, 0, 0.025, 0.042, 0.004, surface, 9)
        m.box((-0.085, 0.03, 0.026), (0.07, 0.022, 0.003), surface, 0)
        m.box((-0.085, -0.02, 0.026), (0.07, 0.022, 0.003), surface, 0)
        m.pop()
    m.box((-0.012, 0, 0.074), (0.04, 0.22, 0.012), "i_red", 0, turn=8)
    for x, y, z in ((0.19, -0.12, 0.0), (0.21, -0.07, 0.012)):
        disc(m, x, y, z, 0.048, 0.016, "i_brass", 9)


@item
def gnawed_bone(m):
    m.push((0, 0, 0.06), 38)
    m.cyl((0, 0, 0), 0.038, 0.40, "i_bone", "x", 8)
    for x in (-1, 1):
        for y in (-1, 1):
            m.ball((x * 0.21, y * 0.045, 0), 0.062, "i_bone", 8, 5)
    for x, a in ((-0.05, 20), (0.03, -15), (0.07, 40)):
        m.box((x, 0.022, 0.03), (0.024, 0.04, 0.024), "i_dbrown", 0.004, turn=(a, 0, a))
    m.box((0.0, 0, 0.0), (0.10, 0.082, 0.05), "i_tan", 0.02)
    m.pop()


@item
def violation_notice(m):  # a stiff pink-and-white ticket with a red head and a stamp
    m.push((0, 0, 0), 12)
    flat(m, [(-0.16, -0.21), (-0.11, -0.19), (-0.05, -0.21), (0.01, -0.19), (0.07, -0.21), (0.13, -0.19), (0.16, -0.21),
             (0.16, 0.21), (-0.16, 0.21)], 0.0, 0.012, "i_white")
    m.box((0, 0.15, 0.015), (0.32, 0.12, 0.006), "i_red", 0)
    flat(m, [(-0.03, 0.115), (0.03, 0.115), (0.0, 0.185)], 0.019, 0.004, "i_white")
    for y, w in ((0.05, 0.24), (0.005, 0.20), (-0.04, 0.23)):
        m.box((-0.13 + w / 2, y, 0.014), (w, 0.018, 0.004), "i_black", 0)
    ring(m, (0.055, -0.115, 0.014), 0.062, 0.010, "i_red", n=12)
    m.box((0.055, -0.115, 0.018), (0.11, 0.025, 0.004), "i_red", 0, turn=28)
    m.pop()


@item
def crossing_deed(m):  # parchment with a rolled end, a ribbon, a seal and a tea ring
    m.push((0, 0, 0), -14)
    flat(m, [(-0.17, -0.22), (0.17, -0.22), (0.17, 0.17), (-0.17, 0.17)], 0.0, 0.012, "i_cream")
    m.cyl((0, 0.20, 0.038), 0.038, 0.38, "i_cream", "x", 10)
    for x in (-0.205, 0.205):
        m.cyl((x, 0.20, 0.038), 0.022, 0.035, "i_dbrown", "x", 8)
    for y, w in ((0.11, 0.26), (0.065, 0.22), (0.02, 0.25), (-0.025, 0.17)):
        m.box((-0.13 + w / 2, y, 0.014), (w, 0.015, 0.004), "i_dbrown", 0)
    ring(m, (-0.07, -0.11, 0.013), 0.058, 0.007, "i_tan", n=12)
    for x in (0.05, 0.11):
        flat(m, [(x - 0.022, -0.27), (x, -0.25), (x + 0.022, -0.27), (x + 0.012, -0.14), (x - 0.012, -0.14)], 0.012, 0.006, "i_navy")
    gear(m, 0.08, -0.12, 0.016, 0.062, 0.022, "i_dred", 9, hub="i_red")
    m.pop()


@item
def service_tag(m):  # a brass tag on a ring
    m.push((0, 0, 0), 25)
    flat(m, [(-0.09, -0.09), (0.10, -0.09), (0.14, -0.05), (0.14, 0.05), (0.10, 0.09), (-0.09, 0.09), (-0.16, 0.0)], 0.0, 0.028,
         "i_brass")
    disc(m, -0.10, 0.0, 0.028, 0.024, 0.004, "i_black", 8)
    for y, x0, w in ((0.042, -0.04, 0.15), (0.0, -0.05, 0.10), (-0.042, -0.04, 0.13)):
        m.box((x0 + w / 2, y, 0.030), (w, 0.02, 0.004), "i_dbrown", 0)
    ring(m, (-0.17, 0.02, 0.022), 0.075, 0.012, "i_chrome", n=12)
    m.pop()


@item
def logic_board(m):  # a bare green board: notched outline, chips, gold fingers
    m.push((0, 0, 0), 18)
    flat(m, [(-0.21, -0.14), (-0.13, -0.14), (-0.13, -0.175), (0.13, -0.175), (0.13, -0.14), (0.21, -0.14), (0.21, 0.09),
             (0.16, 0.15), (-0.21, 0.15)], 0.0, 0.028, "i_green")
    for k in range(7):
        m.box((-0.105 + k * 0.035, -0.172, 0.031), (0.022, 0.06, 0.006), "i_gold", 0)
    m.box((-0.07, 0.025, 0.048), (0.13, 0.13, 0.04), "i_black", 0.008)
    m.box((-0.07, 0.025, 0.070), (0.055, 0.055, 0.008), "i_chrome", 0)
    m.box((0.10, 0.07, 0.042), (0.10, 0.055, 0.028), "i_black", 0.006)
    for x, y in ((0.07, -0.05), (0.12, -0.05), (0.17, -0.05)):
        disc(m, x, y, 0.028, 0.022, 0.055, "i_blue", 8)
    for x, y in ((-0.17, -0.09), (-0.17, 0.11), (0.14, 0.12)):
        disc(m, x, y, 0.028, 0.018, 0.006, "i_chrome", 6)
    for y in (-0.085, -0.10):
        m.box((-0.03, y, 0.030), (0.16, 0.008, 0.004), "i_gold", 0)
    m.pop()


@item
def logic_module(m):  # a sealed black block with a row of pins down both sides
    m.push((0, 0, 0), -22)
    flat(m, chamfer(0.30, 0.24, 0.045), 0.03, 0.10, "i_black")
    flat(m, chamfer(0.20, 0.14, 0.03), 0.13, 0.014, "i_dgrey")
    m.box((-0.03, 0, 0.146), (0.09, 0.05, 0.008), "glow:magenta*2", 0)
    disc(m, 0.065, 0.035, 0.144, 0.02, 0.006, "i_white", 8)
    for sy in (-1, 1):
        for k in range(5):
            x = -0.10 + k * 0.05
            path(m, [(x, sy * 0.11, 0.075), (x, sy * 0.165, 0.075), (x, sy * 0.175, 0.008)], 0.013, "i_gold", 4)
    m.pop()


# -- tools ------------------------------------------------------------------------------------------------------------
# Built along +x with the grip at the origin, so the held one is the same shape.
def tool_wrench(m):
    m.box((0.07, 0, 0), (0.36, 0.055, 0.04), "i_red", 0.012)
    m.box((-0.12, 0, 0), (0.09, 0.075, 0.048), "i_dred", 0.015)
    m.box((0.27, 0.005, 0), (0.10, 0.09, 0.055), "i_dsteel")
    flat(m, [(0.25, 0.035), (0.42, 0.035), (0.44, 0.10), (0.38, 0.145), (0.37, 0.10), (0.25, 0.085)], -0.025, 0.05, "i_steel")
    flat(m, [(0.25, -0.01), (0.34, -0.02), (0.37, 0.005), (0.35, 0.028), (0.25, 0.028)], -0.022, 0.044, "i_steel")
    for x in (0.355, 0.385, 0.415):
        m.box((x, 0.033, 0), (0.014, 0.022, 0.045), "i_dsteel", 0)
    m.cyl((0.235, -0.052, 0), 0.032, 0.05, "i_brass", "x", 8)


def tool_prybar(m):
    m.rod((-0.12, 0, 0), (0.44, 0, 0), 0.026, "i_red", 6)
    path(m, [(0.44, 0, 0), (0.50, 0.025, 0), (0.515, 0.085, 0), (0.48, 0.13, 0), (0.42, 0.14, 0)], 0.026, "i_dsteel", 6)
    m.box((-0.165, 0, 0), (0.10, 0.075, 0.022), "i_dsteel", 0.005, turn=0)
    m.rod((-0.12, 0, 0), (0.0, 0, 0), 0.031, "i_black", 6)


def tool_nailgun(m):  # in the hand's frame laid flat: barrel along +x, grip down -y
    m.box((0.06, 0.035, 0), (0.30, 0.13, 0.11), "i_yellow", 0.035)
    m.box((-0.07, 0.035, 0), (0.07, 0.15, 0.12), "i_black", 0.03)
    m.box((0.25, 0.01, 0), (0.09, 0.065, 0.07), "i_dsteel")
    m.box((0.305, 0.01, 0), (0.035, 0.03, 0.03), "i_chrome")
    m.push((-0.015, -0.085, 0), -16)
    m.box((0, 0, 0), (0.08, 0.17, 0.07), "i_black", 0.02)
    m.box((0, -0.095, 0), (0.095, 0.04, 0.085), "i_yellow", 0.012)
    m.pop()
    m.push((0.15, -0.075, 0), 24)
    m.box((0, 0, 0), (0.05, 0.19, 0.045), "i_steel", 0.008)
    m.pop()
    m.box((0.05, -0.04, 0), (0.014, 0.05, 0.02), "i_red", 0)


@item
def pipe_wrench(m):
    m.push((0, 0, 0.03), 35)
    tool_wrench(m)
    m.pop()


@item
def pry_bar(m):
    m.push((0, 0, 0.033), 45)
    tool_prybar(m)
    m.pop()


@item
def nail_gun(m):
    m.push((0, 0, 0.062), 8)
    tool_nailgun(m)
    m.pop()


@item
def cutting_torch(m):  # two gas bottles strapped together, hoses to a brass torch
    for y, surface in ((0.075, "i_blue"), (0.205, "i_red")):
        m.cyl((-0.08, y, 0.065), 0.065, 0.32, surface, "x", 10)
        m.ball((0.08, y, 0.065), 0.064, surface, 10, 4)
        m.cyl((-0.265, y, 0.065), 0.025, 0.05, "i_brass", "x", 8)
    for x in (-0.18, 0.02):
        m.box((x, 0.14, 0.07), (0.04, 0.28, 0.15), "i_black", 0.02)
    m.rod((-0.10, -0.14, 0.04), (0.13, -0.11, 0.04), 0.030, "i_brass", 8)
    path(m, [(0.13, -0.11, 0.04), (0.23, -0.09, 0.05), (0.29, -0.02, 0.06)], 0.019, "i_copper", 6)
    for x in (-0.04, 0.05):
        disc(m, x, -0.125, 0.06, 0.028, 0.02, "i_black", 8)
    m.rod((0.29, -0.02, 0.06), (0.36, 0.06, 0.07), 0.038, "glow:blue*4", 6, top=0.002)
    path(m, [(-0.29, 0.075, 0.065), (-0.36, -0.02, 0.012), (-0.28, -0.14, 0.012), (-0.10, -0.14, 0.035)], 0.014, "i_blue", 4)
    path(m, [(-0.29, 0.205, 0.065), (-0.42, 0.04, 0.012), (-0.33, -0.19, 0.012), (-0.10, -0.15, 0.035)], 0.014, "i_red", 4)


@item
def hydraulic_spreader(m):  # fat orange body, two jaws wide apart, a black hoop
    m.push((0, 0, 0.0), 28)
    m.cyl((-0.15, 0, 0.09), 0.085, 0.28, "i_orange", "x", 10)
    m.cyl((-0.31, 0, 0.09), 0.065, 0.06, "i_black", "x", 10)
    m.box((0.02, 0, 0.09), (0.11, 0.17, 0.13), "i_dsteel", 0.03)
    for sy in (-1, 1):
        flat(m, [(0.04, sy * 0.03), (0.17, sy * 0.19), (0.34, sy * 0.20), (0.37, sy * 0.15), (0.20, sy * 0.11),
                 (0.11, sy * 0.005)][::sy], 0.055, 0.07, "i_steel")
        flat(m, [(0.32, sy * 0.198), (0.37, sy * 0.15), (0.34, sy * 0.10)][::-sy], 0.065, 0.05, "i_chrome")
        disc(m, 0.075, sy * 0.055, 0.125, 0.026, 0.022, "i_brass", 8)
    ring(m, (-0.12, 0, 0.15), 0.11, 0.022, "i_black", "x", n=10, arc=(0, 180), ry=0.10)
    m.box((-0.20, -0.087, 0.09), (0.09, 0.012, 0.05), "i_yellow", 0)
    m.pop()


@item
def thermal_lance(m):  # a long white lance, a heat shield, a white-hot tip and its canister
    m.push((0, 0, 0.0), 40)
    m.rod((-0.30, 0, 0.09), (0.42, 0, 0.09), 0.028, "i_white", 8)
    m.cyl((-0.33, 0, 0.09), 0.048, 0.12, "i_black", "x", 8)
    m.cyl((0.17, 0, 0.09), 0.125, 0.025, "i_dsteel", "x", 12)
    m.cyl((0.19, 0, 0.09), 0.08, 0.025, "i_black", "x", 12)
    for x in (0.30, 0.35):
        m.cyl((x, 0, 0.09), 0.045, 0.025, "i_copper", "x", 8)
    m.cyl((0.44, 0, 0.09), 0.036, 0.06, "glow:sodium*4", "x", 8)
    m.rod((0.47, 0, 0.09), (0.56, 0, 0.09), 0.040, "glow:warm*5", 6, top=0.001)
    m.cyl((-0.10, 0.11, 0.065), 0.064, 0.22, "i_yellow", "x", 10)
    m.ball((0.01, 0.11, 0.065), 0.062, "i_yellow", 10, 4)
    path(m, [(-0.21, 0.11, 0.065), (-0.29, 0.09, 0.09), (-0.30, 0.0, 0.09)], 0.016, "i_black", 4)
    m.box((-0.06, -0.02, 0.05), (0.04, 0.05, 0.09), "i_black")
    m.pop()


def hook(m, x, y, z, size=1.0, surface="i_chrome"):
    """A fish hook hanging towards -y."""
    m.push((x, y, z), 0, size)
    path(m, [(0, 0.04, 0), (0, -0.05, 0), (0.035, -0.07, 0), (0.048, -0.025, 0)], 0.012, surface, 3)
    m.pop()


@item
def hand_line(m):  # a toy wheel wound with twine, the line out to a float and a hook
    ring(m, (-0.09, 0.03, 0.04), 0.13, 0.038, "i_red", n=12, sides=5)
    ring(m, (-0.09, 0.03, 0.046), 0.085, 0.022, "i_cream", n=12)
    ring(m, (-0.09, 0.03, 0.062), 0.075, 0.015, "i_cream", n=9, sides=3)
    disc(m, -0.09, 0.03, 0.02, 0.035, 0.06, "i_yellow", 8)
    for a in (0, 90, 180, 270):
        c, sn = math.cos(math.radians(a)), math.sin(math.radians(a))
        m.rod((-0.09, 0.03, 0.04), (-0.09 + 0.11 * c, 0.03 + 0.11 * sn, 0.04), 0.014, "i_yellow", 4)
    path(m, [(-0.09, -0.05, 0.05), (0.02, -0.13, 0.012), (0.12, -0.09, 0.012), (0.16, 0.0, 0.03), (0.22, 0.09, 0.012),
             (0.22, 0.04, 0.012)], 0.008, "i_cream", 4)
    m.ball((0.155, -0.005, 0.045), 0.042, "i_white", 8, 4)
    m.ball((0.155, -0.005, 0.066), 0.033, "i_orange", 8, 4)
    hook(m, 0.22, 0.0, 0.012, 1.1)


@item
def longline_rig(m):  # a big drum in a frame with a crank, and hooks on the line off it
    m.push((0, 0.08, 0), 0)
    for x in (-0.19, 0.19):
        m.box((x, 0, 0.02), (0.05, 0.28, 0.04), "i_dsteel")
        m.rod((x, -0.10, 0.03), (x, 0, 0.17), 0.020, "i_dsteel", 5)
        m.rod((x, 0.10, 0.03), (x, 0, 0.17), 0.020, "i_dsteel", 5)
        m.cyl((x * 0.82, 0, 0.17), 0.135, 0.03, "i_blue", "x", 10)
    m.cyl((0, 0, 0.17), 0.095, 0.30, "i_cream", "x", 9)
    for x in (-0.07, 0.0, 0.07):
        ring(m, (x, 0, 0.17), 0.097, 0.007, "i_dbrown", "x", n=6, sides=3)
    path(m, [(0.19, 0, 0.17), (0.26, 0, 0.17), (0.26, 0, 0.27), (0.31, 0, 0.27)], 0.018, "i_red", 6)
    m.pop()
    path(m, [(0.06, -0.01, 0.10), (0.10, -0.13, 0.015), (-0.28, -0.16, 0.015)], 0.009, "i_cream", 4)
    for i, x in enumerate((-0.27, -0.16, -0.05, 0.06)):
        hook(m, x, -0.22, 0.014, 1.15)


@item
def eel_trap(m):  # a long wicker funnel, wide mouth to a tied tail
    m.push((0, 0, 0.13), 30)
    profile_ = ((-0.32, 0.028), (-0.24, 0.085), (-0.10, 0.125), (0.08, 0.105), (0.16, 0.095), (0.30, 0.135))
    for x, r in (profile_[2], profile_[4], profile_[5]):
        ring(m, (x, 0, 0), r, 0.015, "i_tan" if r < 0.13 else "i_dbrown", "x", n=7)
    for k in range(7):
        a = k * TAU / 7
        path(m, [(x, r * math.cos(a), r * math.sin(a)) for x, r in profile_], 0.011, "i_wood", 3)
    for k in range(7):
        a = k * TAU / 7
        m.rod((0.30, 0.135 * math.cos(a), 0.135 * math.sin(a)), (0.20, 0.04 * math.cos(a), 0.04 * math.sin(a)), 0.008, "i_tan", 3)
    ring(m, (-0.31, 0, 0), 0.034, 0.016, "i_red", "x", n=8)
    m.pop()


@item
def cage_pot(m):  # a square wire crab pot, netted blue, a red float on a rope
    m.push((0, 0, 0), 20)
    w, d, h = 0.20, 0.16, 0.22
    corners = [(-w, -d), (w, -d), (w, d), (-w, d)]
    for z in (0.015, h):
        for a, b in zip(corners, corners[1:] + corners[:1]):
            m.rod((*a, z), (*b, z), 0.018, "i_dsteel", 5)
    for x, y in corners:
        m.rod((x, y, 0.015), (x, y, h), 0.018, "i_dsteel", 5)
    for x in (-0.10, 0.0, 0.10):
        path(m, [(x, -d, 0.015), (x, -d, h), (x, d, h), (x, d, 0.015)], 0.007, "i_teal", 4)
    for y in (-0.05, 0.06):
        path(m, [(-w, y, 0.015), (-w, y, h), (w, y, h), (w, y, 0.015)], 0.007, "i_teal", 4)
    ring(m, (0.0, -d - 0.005, 0.115), 0.065, 0.018, "i_orange", "y", n=10)
    m.box((0, 0, 0.022), (0.38, 0.30, 0.012), "i_dbrown", 0)
    m.pop()
    path(m, [(0.17, 0.10, 0.22), (0.27, 0.05, 0.10), (0.30, -0.08, 0.03)], 0.012, "i_cream", 4)
    m.ball((0.30, -0.12, 0.06), 0.065, "i_red", 9, 5)


@item
def fish_net(m):  # a hand net: hoop, bag of mesh and a long pipe handle
    m.push((0, 0, 0), 38)
    cx, r = 0.17, 0.17
    ring(m, (cx, 0, 0.085), r, 0.022, "i_chrome", n=14, sides=5)
    for k in range(-2, 3):
        o = k * 0.062
        half = math.sqrt(max(r * r - o * o, 0))
        path(m, [(cx - half, o, 0.085), (cx - half * 0.5, o, 0.02), (cx + half * 0.5, o, 0.02), (cx + half, o, 0.085)],
             0.007, "i_green", 4)
        path(m, [(cx + o, -half, 0.085), (cx + o, -half * 0.5, 0.024), (cx + o, half * 0.5, 0.024), (cx + o, half, 0.085)],
             0.007, "i_green", 4)
    m.rod((cx - r, 0, 0.085), (-0.40, 0, 0.03), 0.022, "i_dsteel", 7)
    m.rod((-0.42, 0, 0.028), (-0.24, 0, 0.048), 0.033, "i_red", 7)
    m.pop()


@item
def drift_trawl(m):  # a heaped net with orange floats and a winch drum
    for k, (x, y, r, h) in enumerate(((0.02, -0.02, 0.24, 0.11), (-0.11, 0.05, 0.15, 0.16), (0.10, -0.09, 0.13, 0.14))):
        m.lathe((x, y, 0), [(r, 0), (r * 0.8, h * 0.6), (r * 0.35, h)], "i_dolive", 6 + k)
        disc(m, x, y, h - 0.004, r * 0.35, 0.006, "i_dolive", 7 + k)
    for a in range(0, 360, 72):
        c, sn = math.cos(math.radians(a)), math.sin(math.radians(a))
        path(m, [(0.02 + 0.25 * c, -0.02 + 0.25 * sn, 0.012), (-0.02 + 0.12 * c, 0.0 + 0.11 * sn, 0.14), (-0.08, 0.02, 0.17)],
             0.01, "i_teal", 3)
    for x, y, z in ((0.25, 0.04, 0.05), (0.17, -0.21, 0.05), (-0.03, -0.27, 0.05), (-0.21, -0.14, 0.05), (-0.06, -0.08, 0.16)):
        m.ball((x, y, z), 0.058, "i_orange", 5, 3)
    for x in (-0.14, 0.18):
        m.cyl((x, 0.22, 0.12), 0.12, 0.035, "i_yellow", "x", 10)
        m.box((x, 0.22, 0.03), (0.05, 0.16, 0.06), "i_dsteel")
    m.cyl((0.02, 0.22, 0.12), 0.07, 0.30, "i_dsteel", "x", 10)
    path(m, [(0.19, 0.22, 0.12), (0.25, 0.22, 0.12), (0.25, 0.22, 0.21), (0.30, 0.22, 0.21)], 0.018, "i_black", 5)


# -- worn and held ------------------------------------------------------------------------------------------------------
def held(x=0.0, y=0.07, z=-0.01, turn=140.0, scale=1.0):
    """The scene transform of something held by the right hand: built along +x lying flat, grip at the origin."""
    a = math.radians(turn)
    c, sn = math.cos(a), math.sin(a)
    # turned about z by `turn`, after laying its flat (the glb's y) across the hand (z); rows of the basis
    rows = [(c, 0.0, sn), (sn, 0.0, -c), (0.0, 1.0, 0.0)]
    return [round(v * scale, 5) + 0.0 for row in rows for v in row] + [x, y, z]


@worn("pipe_wrench", {"bone": "Wrist.R"}, held(scale=0.85))
def worn_pipe_wrench(m):
    tool_wrench(m)


@worn("pry_bar", {"bone": "Wrist.R"}, held(scale=0.9))
def worn_pry_bar(m):
    tool_prybar(m)


@worn("shiv", {"bone": "Wrist.R"}, held())
def worn_shiv(m):
    m.push((0.085, 0, -0.022), 0, 1.15)
    blade_shiv(m)
    m.pop()


@worn("vibro_blade", {"bone": "Wrist.R"}, held())
def worn_vibro_blade(m):
    m.push((0.14, 0, -0.03), 0)
    blade_vibro(m)
    m.pop()


def hand_frame(m):
    """From here, x, y, z are the wrist's own: +y down the hand, +z away from the body, the right hand's forwards -x."""
    m.push((0, 0, 0), (90, 0, 0))


@worn("nail_gun", {"bone": "Wrist.R"})
def worn_nail_gun(m):
    hand_frame(m)
    m.push((-0.02, 0.085, 0), (0, 0, 180))
    m.push((0, 0, 0), (180, 0, 0))
    m.push((0.015, 0.085, 0))
    tool_nailgun(m)
    m.pop()
    m.pop()
    m.pop()
    m.pop()


@worn("bin_lid", {"bone": "Wrist.L"})
def worn_bin_lid(m):
    hand_frame(m)
    m.push((0, 0.07, 0.05))
    bin_lid(m)
    m.pop()
    m.pop()


def at_angle(row, t, cy):
    zf, zb, rx, ry = row
    a = math.radians(t)
    return (rx * math.sin(a), cy - ry * math.cos(a), zf + (zb - zf) * (1 - math.cos(a)) / 2)


def shell(m, rows, surface, cy=-0.063, arc=(-180, 180), n=12, both=False):
    """Skin rings `(z front, z back, rx, ry)`, bottom to top, round the body; `arc` leaves part open (0 is the front)."""
    steps = [arc[0] + (arc[1] - arc[0]) * k / n for k in range(n + 1)]
    for low, high in zip(rows, rows[1:]):
        for a, b in zip(steps, steps[1:]):
            points = [at_angle(low, a, cy), at_angle(low, b, cy), at_angle(high, b, cy), at_angle(high, a, cy)]
            face(m, points, surface)
            if both:
                face(m, points[::-1], surface)


def straps(m, surface, r=0.02):
    for sx in (-1, 1):
        path(m, [(sx * 0.09, -0.195, 1.43), (sx * 0.095, -0.07, 1.55), (sx * 0.09, 0.065, 1.44)], r, surface, 4)


HEAD = {"bone": "Head", "fitted": True}


@worn("hard_hat", {"bone": "Head", "fitted": True, "hair": "trim", "brim": 1.765})
def worn_hard_hat(m):
    cy, z = -0.045, 1.765
    shell(m, [(z, z, 0.148, 0.172), (z + 0.06, z + 0.06, 0.140, 0.163), (z + 0.11, z + 0.11, 0.098, 0.116),
              (z + 0.128, z + 0.128, 0.0, 0.0)], "i_yellow", cy)
    shell(m, [(z - 0.008, z - 0.008, 0.172, 0.20), (z + 0.008, z + 0.008, 0.146, 0.17)], "i_yellow", cy, both=True)
    shell(m, [(z + 0.004, z + 0.004, 0.152, 0.177), (z + 0.026, z + 0.026, 0.149, 0.173)], "i_black", cy)
    flat(m, [(-0.085, -0.225), (-0.055, -0.285), (0.055, -0.285), (0.085, -0.225)], z - 0.006, 0.012, "i_yellow")
    ring(m, (0, cy, z + 0.02), 0.165, 0.016, "i_mustard", "x", n=8, arc=(15, 165), ry=0.11)
    m.box((0, cy - 0.170, z + 0.055), (0.055, 0.02, 0.035), "i_white")


@worn("plate_helm", {"bone": "Head", "fitted": True, "hair": "hide"})
def worn_plate_helm(m):
    cy = -0.045
    shell(m, [(1.585, 1.57, 0.165, 0.185), (1.66, 1.66, 0.146, 0.17), (1.80, 1.80, 0.146, 0.17), (1.865, 1.865, 0.115, 0.135),
              (1.90, 1.90, 0.0, 0.0)], "i_steel", cy, n=10)
    shell(m, [(1.585, 1.57, 0.165, 0.185), (1.66, 1.66, 0.146, 0.17)], "i_dsteel", cy, n=10, both=True)
    shell(m, [(1.682, 1.682, 0.150, 0.175), (1.718, 1.718, 0.150, 0.175)], "i_black", cy, arc=(-55, 55), n=6)
    shell(m, [(1.72, 1.72, 0.156, 0.182), (1.745, 1.745, 0.154, 0.180)], "i_dsteel", cy, arc=(-75, 75), n=6, both=True)
    m.box((0, cy - 0.174, 1.64), (0.028, 0.02, 0.085), "i_dsteel")
    for sx in (-1, 1):
        m.cyl((sx * 0.148, cy, 1.70), 0.038, 0.035, "i_dsteel", "x", 8)
        for x in (0.04, 0.085):
            m.ball((sx * x, cy - 0.162 + x * 0.25, 1.635), 0.012, "i_brass", 6, 3)
    m.prism([(-0.185, 1.855), (-0.10, 1.965), (0.07, 1.985), (0.125, 1.87), (0.04, 1.90), (-0.07, 1.89)], 0.03, "i_red",
            (-0.015, 0, 0), axis="x")


@worn("welding_mask", HEAD)
def worn_welding_mask(m):
    y = -0.215
    outline = [(-0.07, 1.555), (0.07, 1.555), (0.125, 1.63), (0.12, 1.78), (0.07, 1.825), (-0.07, 1.825), (-0.12, 1.78),
               (-0.125, 1.63)]
    m.prism(outline, 0.03, "i_black", (0, y, 0), axis="y")
    m.box((0, y - 0.008, 1.70), (0.15, 0.015, 0.08), "i_chrome")
    m.box((0, y - 0.018, 1.70), (0.112, 0.008, 0.046), "glow:green*1.4", 0)
    for sx in (-1, 1):
        m.cyl((sx * 0.128, y + 0.045, 1.74), 0.028, 0.025, "i_brass", "x", 8)
        path(m, [(sx * 0.11, y + 0.015, 1.74), (sx * 0.135, y + 0.05, 1.74), (sx * 0.13, -0.07, 1.775)], 0.014, "i_brown", 4)
    shell(m, [(1.76, 1.76, 0.130, 0.152), (1.79, 1.79, 0.128, 0.15)], "i_brown", -0.045, arc=(60, 300), n=10, both=True)


@worn("riveted_vest", {"bone": "Torso", "fitted": True})
def worn_riveted_vest(m):
    rows = [(1.05, 1.05, 0.178, 0.160), (1.18, 1.18, 0.170, 0.158), (1.30, 1.30, 0.185, 0.168), (1.44, 1.44, 0.186, 0.152),
            (1.50, 1.51, 0.13, 0.125)]
    shell(m, rows, "i_brown", n=10)
    shell(m, [(1.045, 1.045, 0.183, 0.165), (1.09, 1.09, 0.181, 0.164)], "i_dbrown", n=10)
    m.box((0, -0.225, 1.27), (0.016, 0.012, 0.38), "i_black", 0)
    for z, ry in ((1.15, -0.222), (1.27, -0.229), (1.39, -0.228)):
        for x in (-0.095, -0.045, 0.045, 0.095):
            m.box((x, ry + x * x * 2.4, z), (0.022, 0.016, 0.022), "i_chrome", 0, turn=(0, 45, 0))
    m.box((0, -0.228, 1.068), (0.07, 0.018, 0.05), "i_brass")
    straps(m, "i_dbrown", 0.022)
    for sx in (-1, 1):
        for i in range(3):
            ring(m, (sx * 0.105, -0.135 + i * 0.06, 1.522 - 0.008 * abs(i - 1)), 0.034, 0.011, "i_dsteel", "y", n=4)


@worn("armour_vest", {"bone": "Torso", "fitted": True})
def worn_armour_vest(m):
    rows = [(1.05, 1.05, 0.180, 0.162), (1.20, 1.20, 0.175, 0.162), (1.44, 1.44, 0.188, 0.154), (1.50, 1.51, 0.13, 0.125)]
    shell(m, rows, "i_olive", n=10)
    plate = [(1.27, 1.27, 0.196, 0.190), (1.40, 1.40, 0.205, 0.192), (1.48, 1.48, 0.17, 0.158)]
    shell(m, plate, "i_dsteel", arc=(-62, 62), n=6, both=True)
    shell(m, [(1.385, 1.385, 0.208, 0.196), (1.41, 1.41, 0.208, 0.196)], "i_orange", arc=(-50, 50), n=6)
    for z in (1.075, 1.14, 1.205):
        shell(m, [(z, z, 0.192, 0.180), (z + 0.052, z + 0.052, 0.198, 0.187)], "i_steel", arc=(-58, 58), n=6, both=True)
    shell(m, [(1.15, 1.15, 0.185, 0.178), (1.44, 1.44, 0.196, 0.172)], "i_dsteel", arc=(128, 232), n=6, both=True)
    for sx in (-1, 1):
        for k, (x, z, r) in enumerate(((0.215, 1.50, 0.10), (0.27, 1.48, 0.085))):
            m.box((sx * x, -0.062, z + 0.02 - k * 0.012), (0.09, 0.19 - k * 0.03, 0.05), "i_dsteel" if k == 0 else "i_steel",
                  0.018, turn=(0, sx * 14, 0))
        for z in (1.10, 1.23):
            m.ball((sx * 0.10, -0.232, z), 0.014, "i_brass", 6, 3)
    straps(m, "i_black", 0.026)


@worn("fabricators_apron", {"bone": "Torso", "fitted": True})
def worn_fabricators_apron(m):
    def cloth(ring_, surface):
        face(m, ring_, surface)
        face(m, ring_[::-1], surface)
    cloth([(-0.095, -0.232, 1.40), (-0.11, -0.232, 1.06), (0.11, -0.232, 1.06), (0.095, -0.232, 1.40)], "i_mustard")
    shell(m, [(0.62, 0.62, 0.21, 0.180), (0.85, 0.85, 0.20, 0.180), (1.06, 1.06, 0.182, 0.170)], "i_mustard",
          arc=(-72, 72), n=6, both=True)
    shell(m, [(1.04, 1.04, 0.182, 0.170), (1.085, 1.085, 0.182, 0.170)], "i_dbrown", n=12, both=True)
    for sx in (-1, 1):
        path(m, [(sx * 0.085, -0.232, 1.39), (sx * 0.08, -0.175, 1.50), (sx * 0.065, -0.05, 1.56), (0.0, 0.04, 1.54)],
             0.012, "i_dbrown", 4)
    m.box((0, -0.248, 0.88), (0.29, 0.018, 0.14), "i_brown")
    m.rod((-0.09, -0.262, 0.90), (-0.11, -0.265, 1.02), 0.012, "i_chrome", 5)
    m.rod((0.02, -0.262, 0.90), (0.03, -0.265, 1.01), 0.014, "i_red", 5)
    m.rod((0.085, -0.262, 0.90), (0.10, -0.265, 0.99), 0.009, "i_wood", 4)
    for x, y, z, w in ((0.12, -0.248, 0.70, 0.06), (-0.11, -0.246, 0.66, 0.045), (-0.04, -0.236, 1.27, 0.05)):
        m.box((x, y, z), (w, 0.006, w * 0.8), "i_char", 0, turn=(0, 25, 0))


# -- out ------------------------------------------------------------------------------------------------------------
def settle(m):
    """Centred over the origin and resting on the ground."""
    points = [p for part in m.parts.values() for p in part["v"]]
    low = [min(p[i] for p in points) for i in range(3)]
    high = [max(p[i] for p in points) for i in range(3)]
    shift = Vector((-(low[0] + high[0]) / 2, -(low[1] + high[1]) / 2, -low[2]))
    for part in m.parts.values():
        part["v"] = [p + shift for p in part["v"]]


def wrapper(name, meta, place):
    root = "".join(w.title() for w in name.split("_"))
    lines = ["[gd_scene format=3]", ""]
    if "body_part" not in meta:
        lines += [f'[ext_resource type="PackedScene" path="res://models/neon/{KIT}/worn_{name}.glb" id="1"]', ""]
    lines += [f'[node name="{root}" type="Node3D"]']
    lines += [f"metadata/{key} = {json.dumps(value)}" for key, value in meta.items()]
    if "body_part" not in meta:
        lines += ["", '[node name="Model" parent="." instance=ExtResource("1")]']
        if place:
            lines += ["transform = Transform3D(%s)" % ", ".join("%g" % v for v in place)]
    (nk.MODELS / KIT / f"worn_{name}.tscn").write_text("\n".join(lines) + "\n", newline="\n")


def main():
    asked = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else []
    unknown = [a for a in asked if a not in ITEMS and a.removeprefix("worn_") not in WORN]
    if unknown:
        raise SystemExit(f"no such model in {KIT}: {unknown}")
    (nk.MODELS / KIT).mkdir(parents=True, exist_ok=True)
    for name, build in ITEMS.items():
        if asked and name not in asked:
            continue
        m = Item(name, zlib.crc32(name.replace("cooked_", "").replace("raw_", "").encode()) % 10000, grime=0.0)
        build(m)
        settle(m)
        m.save(KIT)
    for name, (build, meta, place) in WORN.items():
        if asked and "worn_" + name not in asked:
            continue
        m = Item("worn_" + name, zlib.crc32(name.encode()) % 10000, grime=0.0, ao=meta.get("fitted", False))
        build(m)
        m.save(KIT)
        wrapper(name, meta, place)
    if not asked:
        wrapper("canvas_pack", {"body_part": "Backpack"}, None)  # the body is modelled with a pack of its own


main()
