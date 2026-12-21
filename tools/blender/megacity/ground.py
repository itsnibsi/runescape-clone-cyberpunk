"""The ground: streets, kerbs, paving and markings."""

from mathutils import Vector
import math

from .config import LAYOUT
from .model import Model


def bl(x, z, up=0.0):
    """Layout (east, south) to Blender (x, y); the export turns -Y into the workbench's south."""
    return (x, -z, up)


def flat(m, mat, rect, up):
    x0, z0, x1, z1 = rect
    m.quad(mat, [Vector(bl(x0, z1, up)), Vector(bl(x1, z1, up)), Vector(bl(x1, z0, up)), Vector(bl(x0, z0, up))])


def raised(m, mat, rect, height):
    x0, z0, x1, z1 = rect
    m.box(((x0 + x1) / 2, -(z0 + z1) / 2, height / 2), (x1 - x0, z1 - z0, height), "concrete", top=mat)


def ground(name="ground", kerb=None):
    """The game's own copy lies almost flat (people stand at 0 there) and stops at the district's west edge."""
    m = Model(33)
    w, h = LAYOUT["size"]
    west_open = kerb is None
    kerb = LAYOUT["kerb"] if kerb is None else kerb
    flat(m, "lot", (-260 if west_open else -12, -260, 390, 370), -0.02)  # the lots: old slab, everything sits on it
    if not west_open:  # the quay
        flat(m, "paving", (-12, -32, 0, 144), 0.0)
    for road in LAYOUT["carriageways"]:
        x0, z0, x1, z1 = road["rect"]
        flat(m, "asphalt", road["rect"], 0.004)
        along_x = road["axis"] == "x"
        other = [c["rect"] for c in LAYOUT["carriageways"] if c is not road]
        crossing = LAYOUT["crossings"]

        def marking(rect, mat="paint"):
            # no lane lines through a junction or across a crossing
            if not any(rect[0] < o[2] and o[0] < rect[2] and rect[1] < o[3] and o[1] < rect[3] for o in other + crossing):
                flat(m, mat, rect, 0.008)

        if along_x:
            if road["median"]:
                for lo, hi in ((road["median"][0], road["median"][0] + 0.14), (road["median"][1] - 0.14, road["median"][1])):
                    for i in range(int((x1 - x0) / 2)):
                        marking((x0 + i * 2, lo, x0 + i * 2 + 2, hi), "yellow")
                lane_lines = [(z0 + road["median"][0]) / 2, (road["median"][1] + z1) / 2]
            else:
                lane_lines = [(z0 + z1) / 2]
            for zc in lane_lines:
                for i in range(int((x1 - x0) / 6)):
                    marking((x0 + i * 6, zc - 0.07, x0 + i * 6 + 3, zc + 0.07))
            for zc in (z0 + 0.3, z1 - 0.3):
                for i in range(int((x1 - x0) / 2)):
                    marking((x0 + i * 2, zc - 0.06, x0 + i * 2 + 2, zc + 0.06))
        else:
            xc = (x0 + x1) / 2
            for i in range(int((z1 - z0) / 6)):
                marking((xc - 0.07, z0 + i * 6, xc + 0.07, z0 + i * 6 + 3))
    for c in LAYOUT["crossings"]:
        x0, z0, x1, z1 = c
        if (x1 - x0) < (z1 - z0):  # across an east-west road: bars run east-west
            z = z0 + 0.4
            while z + 0.5 < z1:
                flat(m, "paint", (x0, z, x1, z + 0.5), 0.009)
                z += 1.0
            road_edge = x0 - 1.0 if x0 < 63 else x1 + 0.7
            flat(m, "paint", (road_edge, 55.5 if x0 < 63 else 48.3, road_edge + 0.3, 61.7 if x0 < 63 else 54.5), 0.009)
        else:
            x = x0 + 0.4
            while x + 0.5 < x1:
                flat(m, "paint", (x, z0, x + 0.5, z1), 0.009)
                x += 1.0
    for f in LAYOUT["footways"]:
        raised(m, "paving", f, kerb)
    for x0, z0, x1, z1 in LAYOUT["beyond"]["roads"]:
        if x1 <= 0 and not west_open:
            continue
        flat(m, "asphalt", (x0, z0, x1, z1), 0.004)
        along_x = x1 - x0 > z1 - z0
        for i in range(int((x1 - x0 if along_x else z1 - z0) / 6)):
            if along_x:
                for zc in (51.25, 58.75):
                    flat(m, "paint", (x0 + i * 6, zc - 0.07, x0 + i * 6 + 3, zc + 0.07), 0.008)
                flat(m, "yellow", (x0 + i * 6, 54.5, x0 + i * 6 + 6, 54.64), 0.008)
                flat(m, "yellow", (x0 + i * 6, 55.36, x0 + i * 6 + 6, 55.5), 0.008)
            else:
                flat(m, "paint", (63.43, z0 + i * 6, 63.57, z0 + i * 6 + 3), 0.008)
    for f in LAYOUT["beyond"]["footways"]:
        if f[2] <= 0 and not west_open:
            continue
        raised(m, "paving", f, kerb)
    # weeds and oil along the gutters: life and neglect
    r = m.rng
    for _ in range(260):
        f = r.choice(LAYOUT["footways"])
        x, z = r.uniform(f[0], f[2]), r.uniform(f[1], f[3])
        for k in range(5):
            a = r.uniform(0, 6.28)
            m.rod(bl(x, z, kerb), bl(x + math.cos(a) * 0.12, z + math.sin(a) * 0.12, kerb + r.uniform(0.08, 0.3)), 0.012, "iron_green", 3)
    for _ in range(46):
        road = r.choice(LAYOUT["carriageways"])
        x0, z0, x1, z1 = road["rect"]
        x, z, rad = r.uniform(x0 + 1, x1 - 1), r.uniform(z0 + 1, z1 - 1), r.uniform(0.3, 1.2)
        ring = [bl(x + math.cos(i / 9 * math.tau) * rad * r.uniform(0.5, 1.2), z - math.sin(i / 9 * math.tau) * rad * r.uniform(0.3, 0.8), 0.006) for i in range(9)]
        bm = m._bm("black")
        bm.faces.new([bm.verts.new(p) for p in reversed(ring)])
    m.save(name)
