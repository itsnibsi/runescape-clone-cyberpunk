"""Footing kit: the camp at the foot of the Dead Tower, and the tower's ground floor. See nk.py and docs/world/tower.

The town is made of what fell off the tower: cladding panels, lift doors, tram windows, Concord boards hung upside down,
tarps and tyres. Floor 1 is a dead shopping palace: pale composite, dirty marble, shutters, moss. Light is earned: a
dark and a lit model are built by the same calls in the same order (the lit parts come last), so their shapes match
exactly. Frame: origin at the SOUTH-WEST CORNER of the footprint, front at y = 0, walls on the north edge.

    blender -b --python tools/blender/neon/footing.py -- [name ...]
"""

import math
import os
import sys

sys.path.insert(0, os.path.dirname(__file__))
import nk  # noqa: E402
import town  # noqa: E402
from town import done, new  # noqa: E402
from mathutils import Vector  # noqa: E402

nk.SURFACES.update({
    # Concord's cladding, forty years dirty; the marble it floored its halls with.
    "clad": (nk.PANELS, ["#8F938E", "#81867F", "#999D96", "#777C78"]),
    "clad_dark": (nk.PANELS, ["#555A5A", "#4D5252"]),
    "clad_pale": (nk.PANELS, ["#A8ABA2", "#9FA39B"]),
    "marble": (nk.MATTE, ["#8E8B82", "#838077", "#97938A"]),
    "marble_dark": (nk.MATTE, ["#4C4A47", "#44423F"]),
    "marble_vein": (nk.MATTE, ["#B4AF9F"]),
    "moss": (nk.CLOTH, ["#3F5230", "#465A32", "#37492C"]),
    "root": (nk.WOOD, ["#4A3E30", "#3F3428"]),
    "chalk": (nk.MATTE, ["#D8D5C6"]),
    "paper": (nk.MATTE, ["#C9C3AE", "#BDB7A2"]),
    "bronze": (nk.METAL, ["#77603B", "#6A5533"]),
    "faded_teal": (nk.PAINT, ["#35504E"]),
    "faded_ochre": (nk.PAINT, ["#6E5A33"]),
    "faded_red": (nk.PAINT, ["#663A32"]),
    "faded_ink": (nk.MATTE, ["#9C998C"]),
})

PANEL_MIX = ["clad", "clad", "clad_pale", "clad_dark", "corrugated_rust", "panels_olive", "corrugated", "clad"]
TARPS = ["tarp_blue", "tarp_green", "tarp_orange"]


# -- salvage, in pieces ---------------------------------------------------------------------------------------------
def tyre(m, x, y, z, r=0.38, h=0.22, flat=True, turn=0):
    if flat:
        m.lathe((x, y, z), [(r * 0.55, 0), (r * 0.92, 0), (r, h * 0.3), (r, h * 0.7), (r * 0.92, h), (r * 0.55, h),
                            (r * 0.5, h * 0.5), (r * 0.55, 0)], "rubber", 10)
    else:
        m.push((x, y, z + r), turn)
        m.cyl((0, 0, 0), r, h, "rubber", "y", 12)
        m.cyl((0, -h / 2 - 0.005, 0), r * 0.5, 0.02, "gunmetal", "y", 10)
        m.cyl((0, h / 2 + 0.005, 0), r * 0.5, 0.02, "gunmetal", "y", 10)
        m.pop()


def panels(m, x0, x1, y, z0, height, depth=0.09, mix=PANEL_MIX, jag=0.16, front=True):
    """A wall of mismatched sheets along x: each its own width, height, material and lean."""
    x = x0
    r = m.rng
    while x < x1 - 0.05:
        w = min(r.uniform(0.7, 1.45), x1 - x)
        if x1 - (x + w) < 0.35:
            w = x1 - x
        h = height + r.uniform(-jag, jag * 0.6)
        kind = r.choice(mix)
        off = r.uniform(-0.03, 0.03)
        m.box((x + w / 2, y + off, z0 + h / 2), (w - 0.035, depth, h), kind, 0.012, turn=(0, r.uniform(-1.2, 1.2), 0))
        if kind.startswith("clad"):
            # The tower's own panels keep their rib and their fixing holes.
            face = y + off - (depth / 2 + 0.012) * (1 if front else -1)
            m.box((x + w / 2, face, z0 + h - 0.3), (w - 0.16, 0.025, 0.05), "clad_dark", 0)
            m.push((x + w / 2, face + 0.012 * (1 if front else -1), z0 + h / 2), 0 if front else 180)
            m.bolts((0, 0, 0), w - 0.2, h - 0.2, radius=0.022)
            m.pop()
        x += w


def sidewall(m, x, y0, y1, z0, height, out):
    """The same along y, facing west (out -1) or east (+1)."""
    m.push((x, y0, 0), 90 if out > 0 else 270)
    if out > 0:
        panels(m, 0, y1 - y0, 0, z0, height)
    else:
        panels(m, -(y1 - y0), 0, 0, z0, height)
    m.pop()


def sheet_roof(m, x0, x1, y0, y1, front, back, kinds=("corrugated_rust", "corrugated", "clad_dark", "corrugated_blue")):
    """A mono-pitch roof of sheets falling to the back. Returns the height of it at y."""
    pitch = math.atan2(front - back, y1 - y0)
    mid_y, mid_z = (y0 + y1) / 2, (front + back) / 2
    half = (y1 - y0) / 2 / math.cos(pitch)
    x = x0
    i = 0
    while x < x1 - 0.05:
        w = min(m.rng.uniform(0.8, 1.3), x1 - x)
        if x1 - (x + w) < 0.4:
            w = x1 - x
        lift = 0.035 * (i % 2)
        m.box((x + w / 2, mid_y + m.rng.uniform(-0.06, 0.06), mid_z + lift), (w + 0.03, half * 2, 0.07),
              kinds[m.rng.randrange(len(kinds))], 0.01, turn=(-math.degrees(pitch), 0, 0))
        x += w
        i += 1
    return lambda y: mid_z - (y - mid_y) * math.tan(pitch) + 0.08


def tarp(m, x0, x1, y0, y1, z0, z1, kind, droop=0.1):
    """A tarp laid from (y0, z0) to (y1, z1), hanging a little in the middle, tied at the corners."""
    n = 4
    for i in range(n):
        a, b = x0 + (x1 - x0) * i / n, x0 + (x1 - x0) * (i + 1) / n
        sa, sb = math.sin(math.pi * i / n) * droop, math.sin(math.pi * (i + 1) / n) * droop
        m.quad((a, y0, z0 - sa), (b, y0, z0 - sb), (b, y1, z1 - sb), (a, y1, z1 - sa), kind, True)
    for x, y, z in ((x0, y0, z0), (x1, y0, z0), (x0, y1, z1), (x1, y1, z1)):
        m.rod((x, y, z), (x + (0.1 if x == x1 else -0.1), y, z - 0.25), 0.012, "rubber", 3)


def concord(m, centre, width=1.8, upside=True, name="teal", tilt=0):
    """One of Concord's own boards, put to use as a wall: paint gone chalky, the stepped mark standing on its head.
    Built here rather than cut from the atlas, whose boards are lit screens and read as neon."""
    h = width * 0.42
    m.push(centre, 0)
    m._at = m._at @ nk._turn((0, 180 + tilt if upside else tilt, 0)).to_4x4()
    m.box((0, 0, 0), (width + 0.08, 0.05, h + 0.08), "rust", 0.012)
    m.box((0, -0.03, 0), (width, 0.02, h), "faded_" + name, 0)
    for k, w in enumerate((0.26, 0.19, 0.12, 0.05)):
        m.box((-width * 0.3, -0.044, -h * 0.3 + k * h * 0.19), (width * w, 0.008, h * 0.14), "faded_ink", 0)
    x = -width * 0.1
    for w in (0.07, 0.05, 0.07, 0.07, 0.06, 0.07, 0.05):
        m.box((x + width * w / 2, -0.044, h * 0.1), (width * w * 0.7, 0.008, h * 0.26), "faded_ink", 0)
        x += width * w
    m.box((width * 0.13, -0.044, -h * 0.2), (width * 0.4, 0.008, h * 0.06), "faded_ink", 0)
    # Where the weather got through.
    for dx, dz, s in ((0.34, 0.22, 0.14), (-0.05, -0.34, 0.1), (0.42, -0.2, 0.09)):
        m.box((width * dx, -0.047, h * dz), (width * s, 0.006, h * s * 1.6), "rust", 0, turn=(0, 20 + 90 * dx, 0))
    m.pop()


def lift_door(m, u, y, z=0.0, w=1.5, h=2.35):
    """Two brushed leaves out of a lift shaft, with Concord's ring across the seam."""
    for s, x in ((-1, u - w / 4), (1, u + w / 4)):
        m.box((x, y - 0.02 * s, z + h / 2), (w / 2 - 0.02, 0.07, h), "steel", 0.012)
        m.box((x, y - 0.065, z + h * 0.32), (w / 2 - 0.14, 0.02, h * 0.5), "galv", 0)
    for k in range(10):
        a = k * math.tau / 10
        m.box((u + math.cos(a) * 0.26, y - 0.085, z + h * 0.72 + math.sin(a) * 0.26), (0.11, 0.02, 0.07), "clad_pale", 0,
              turn=(0, -math.degrees(a) + 90, 0))
    m.box((u, y - 0.02, z + h + 0.09), (w + 0.24, 0.18, 0.16), "clad_dark", 0.02)
    for s in (-1, 1):
        m.box((u + s * (w / 2 + 0.07), y, z + h / 2), (0.14, 0.16, h), "clad_dark", 0.02)
    m.box((u, y - 0.3, z + 0.05), (w + 0.3, 0.5, 0.1), "clad", 0.02)


def tram_frame(m, u, y, z, w, h, panes):
    """A tram's window strip: rounded corners, rubber gaskets, red paint still on it."""
    m.box((u, y, z), (w + 0.22, 0.09, h + 0.22), "paint_red", 0.09)
    m.box((u, y - 0.03, z), (w + 0.06, 0.07, h + 0.06), "rubber", 0.05)
    for i in range(1, panes):
        m.box((u - w / 2 + w * i / panes, y - 0.11, z), (0.07, 0.03, h), "paint_red", 0)
    m.box((u, y - 0.1, z - h / 2 - 0.02), (w + 0.2, 0.1, 0.06), "galv", 0)


def dead_pane(m, u, y, z, w, h):
    m.box((u, y - 0.085, z), (w, 0.012, h), "glass", 0)
    m.box((u - w * 0.2, y - 0.095, z + h * 0.1), (w * 0.06, 0.006, h * 0.6), "gunmetal", 0, turn=(0, 30, 0))


def lit_pane(m, u, y, z, w, h, cells=1):
    """Always called last: a warm window where the dead one was."""
    m.box((u, y - 0.094, z), (w, 0.006, h), "glow:sodium*1.5", 0)
    for i in range(1, cells):
        m.box((u - w / 2 + w * i / cells, y - 0.11, z), (0.05, 0.02, h), "paint_red", 0)
    m.box((u, y - 0.11, z + h * 0.28), (w, 0.012, 0.035), "gunmetal", 0)
    # A curtain half drawn: somebody is in.
    m.box((u - w * 0.34, y - 0.105, z - h * 0.05), (w * 0.24, 0.01, h * 0.9), "cloth_red", 0)


def crate(m, x, y, z, s=0.6, turn=0, kind="wood"):
    m.push((x, y, z), turn)
    m.box((0, 0, s / 2), (s, s, s), kind, 0.02)
    for k in (0.14, 0.86):
        m.box((0, -s / 2 - 0.012, s * k), (s + 0.02, 0.025, 0.07), "root", 0)
    m.box((0, -s / 2 - 0.012, s / 2), (0.07, 0.025, s * 1.05), "root", 0, turn=(0, 45, 0))
    m.pop()


def jug(m, x, y, z, kind="plastic_blue"):
    m.box((x, y, z + 0.17), (0.28, 0.2, 0.34), kind, 0.05)
    m.box((x, y, z + 0.37), (0.12, 0.08, 0.07), kind, 0.02)


# -- the wall round the town --------------------------------------------------------------------------------------
def _fence(name, seed, variant):
    m = new(name, seed)
    r = m.rng
    for x in (0.07, 1.5, 2.93):
        m.box((x, 0.55, 1.0 + r.uniform(-0.06, 0.1)), (0.13, 0.13, 2.0), "rust", 0.02)
    for z in (0.55, 1.45):
        m.box((1.5, 0.55, z), (3.0, 0.06, 0.07), "root", 0)
    if variant:
        panels(m, 0.02, 1.1, 0.46, 0.0, 1.5)
        concord(m, (1.95, 0.44, 0.92), 1.5, True, "teal", r.uniform(-6, 6))
        for k in range(3):
            tyre(m, 2.66, 0.38, k * 0.22, 0.32)
    else:
        panels(m, 0.02, 2.98, 0.46, 0.0, 1.55, jag=0.3)
        # A tram window that no longer has to open.
        x = r.uniform(0.8, 2.0)
        tram_frame(m, x, 0.4, 1.0, 0.85, 0.48, 2)
        dead_pane(m, x, 0.4, 1.0, 0.85, 0.48)
    # Wire along the top, sagging, and one rag caught on it.
    for z in (1.82, 2.0):
        m.cable((0.07, 0.55, z), (1.5, 0.55, z), 0.06, 0.008, surface="black", steps=4)
        m.cable((1.5, 0.55, z), (2.93, 0.55, z), 0.07, 0.008, surface="black", steps=4)
    m.quad((0.5, 0.55, 1.78), (0.72, 0.55, 1.76), (0.78, 0.5, 1.45), (0.55, 0.5, 1.4), r.choice(["cloth_red", "tarp_blue"]), True)
    return fitted(done(m), height=1.88, depth=0.16)


def footing_fence():
    return _fence("fence", 12, False)


def footing_fence_b():
    return _fence("fence_b", 31, True)


def footing_post():
    m = new("post", 4)
    m.box((0.5, 0.55, 1.0), (0.2, 0.2, 2.0), "rust", 0.03, turn=(0, 4, 0))
    for k in range(3):
        tyre(m, 0.5, 0.55, k * 0.23, 0.42 - 0.02 * k)
    for k in range(5):
        m.cyl((0.53, 0.55, 1.4 + k * 0.045), 0.17, 0.025, "black", sides=10, cap=False)
    m.cable((0.55, 0.55, 1.75), (0.95, 0.3, 0.05), 0.1, 0.012, surface="black")
    m.quad((0.5, 0.45, 1.95), (0.85, 0.4, 1.85), (0.8, 0.4, 1.55), (0.5, 0.45, 1.65), "tarp_orange", True)
    return fitted(done(m), depth=0.9)


def fitted(m, width=None, height=None, depth=None):
    """Scale a finished model to the box of the grey one it replaces; light quads do not count towards it."""
    body = [v for key, part in m.parts.items() if "glow" not in str(key) for v in part["v"]]
    lo = [min(v[i] for v in body) for i in range(3)]
    hi = [max(v[i] for v in body) for i in range(3)]
    k = [1.0 if want is None else want / (hi[i] - lo[i]) for i, want in enumerate((width, depth, height))]
    mid = [(lo[0] + hi[0]) / 2, (lo[1] + hi[1]) / 2, 0.0]
    def at(v):
        return v.__class__([mid[i] + (v[i] - mid[i]) * k[i] for i in range(3)])
    for part in m.parts.values():
        part["v"] = [at(v) for v in part["v"]]
    m.lights = [(at(light[0]), *light[1:]) for light in m.lights]
    return m


def footing_gate_pier():
    m = new("gate_pier", 6)
    r = m.rng
    m.box((1.0, 1.15, 0.2), (1.9, 1.6, 0.4), "concrete_dark", 0.05)
    m.box((1.0, 1.2, 1.7), (1.35, 1.2, 2.7), "concrete", 0.07, taper=0.93)
    m.box((1.0, 1.2, 3.15), (1.55, 1.4, 0.22), "concrete_dark", 0.05)
    for _ in range(6):
        x, y = r.uniform(0.55, 1.45), r.uniform(0.8, 1.6)
        m.rod((x, y, 3.2), (x + r.uniform(-0.3, 0.3), y + r.uniform(-0.2, 0.2), 3.6 + r.random() * 0.6), 0.025, "rust", 4)
    # What it used to hold up said something; now it holds up a board the town turned over.
    concord(m, (1.0, 0.52, 2.3), 1.25, True, "red", 5)
    m.sign("hazard", (1.0, 0.56, 0.75), width=1.3, power=0.0, housing=None)
    for k in range(4):
        m.box((0.3 + k * 0.45, 0.28, 0.14), (0.42, 0.3, 0.26), "cloth_cream", 0.09, turn=r.uniform(-12, 12))
    for k in range(3):
        m.box((0.52 + k * 0.45, 0.3, 0.38), (0.42, 0.28, 0.22), "cloth_cream", 0.09, turn=r.uniform(-12, 12))
    m.box((1.0, 1.2, 7.6), (1.2, 1.1, 8.7), "concrete", 0.06, taper=0.86)
    for z in (4.0, 8.0, 12.0):
        m.box((1.0, 1.2, z), (1.5, 1.36, 0.3), "concrete_dark", 0.05)
    for k in (-1, 1):
        m.box((1.0 + k * 0.33, 0.66, 8.0), (0.09, 0.06, 7.6), "clad_dark", 0.01)
    m.box((1.0, 1.2, 13.0), (0.95, 0.9, 1.9), "concrete", 0.08, taper=0.7)
    m.box((0.82, 1.2, 14.35), (0.4, 0.55, 0.9), "concrete_dark", 0.06, taper=0.6)
    for k in range(5):
        x, y = r.uniform(0.75, 1.3), r.uniform(0.95, 1.45)
        m.rod((x, y, 13.8), (x + r.uniform(-0.15, 0.15), y, 14.5 + r.random() * 0.5), 0.02, "rust", 4)
    m.rod((1.12, 1.2, 13.8), (1.12, 1.2, 15.0), 0.025, "rust", 4)
    concord(m, (1.0, 0.56, 5.4), 1.2, False, "teal", -3)
    for k, z in enumerate((6.6, 7.3, 9.4)):
        m.ball((0.45 + 0.3 * k, 0.62, z), 0.14, "leaf", 6, 3, 0.8)
    m.pipe([(0.4, 0.62, 3.3), (0.5, 0.6, 5.0), (0.42, 0.62, 7.0), (0.6, 0.6, 9.6)], 0.035, "root", 4, joints=False)
    return done(m)


# -- shacks -------------------------------------------------------------------------------------------------------
def _shack(m, W, D, front, back, door_u, panes, big):
    """A shack W x D: tower cladding walls, a lift door, tram windows, a roof of sheets and tarp held down by tyres."""
    r = m.rng
    x0, x1, y0, y1 = 0.3, W - 0.3, 1.0, D - 0.3
    m.box(((x0 + x1) / 2, (y0 + y1) / 2, back / 2), (x1 - x0 - 0.2, y1 - y0 - 0.2, back), "panels_dark", 0)
    m.box(((x0 + x1) / 2, (y0 + y1) / 2, 0.08), (x1 - x0 + 0.3, y1 - y0 + 0.3, 0.16), "concrete_dark", 0.02)
    panels(m, x0, x1, y0, 0.0, front - 0.12)
    m.push((x1, y1, 0), 180)
    panels(m, 0, x1 - x0, 0, 0.0, back - 0.1)
    m.pop()
    sidewall(m, x0, y0, y1, 0.0, back - 0.05, -1)
    sidewall(m, x1, y0, y1, 0.0, back - 0.05, 1)
    top = sheet_roof(m, x0 - 0.25, x1 + 0.25, y0 - 0.35, y1 + 0.2, front + 0.18, back + 0.02)
    # One leak, one tarp, and what holds the tarp down.
    a = r.uniform(x0 + 0.2, x1 - 2.8)
    mid = (y0 + y1) / 2
    tarp(m, a, a + 2.4, y0 + 0.1, y1 - 0.4, top(y0 + 0.1) + 0.06, top(y1 - 0.4) + 0.06, r.choice(TARPS), 0.02)
    for x, y in ((a + 0.35, y0 + 0.6), (a + 2.0, mid + 0.6), (x1 - 0.8, y0 + 0.8), (x0 + 0.9, y1 - 0.8)):
        tyre(m, x, y, top(y) + 0.03, 0.36, 0.2)
    m.box((x0 + 0.6, mid, top(mid) + 0.12), (0.14, y1 - y0 - 0.4, 0.14), "root", 0.02, turn=(-9, 0, 0))
    # Stovepipe and an aerial that hears nothing.
    m.cyl((x1 - 0.7, y1 - 0.7, back + 0.55), 0.11, 1.1, "rust", sides=8)
    m.cyl((x1 - 0.7, y1 - 0.7, back + 1.14), 0.19, 0.06, "black", sides=8)
    if big:
        town.antenna(m, x0 + 0.8, y1 - 0.6, back, 2.0, 3, top=False)
        m.box((x1 - 1.6, mid, top(mid) + 0.35), (1.0, 0.8, 0.55), "clad_dark", 0.04, turn=12)
    # Door, windows.
    lift_door(m, door_u, y0 - 0.1, 0.0, 1.35, 2.2)
    for u, z, w, h in panes:
        tram_frame(m, u, y0 - 0.09, z, w, h, max(2, round(w / 0.7)))
        dead_pane(m, u, y0 - 0.09, z, w, h)
    # Awning: a tarp on two poles over the step.
    tarp(m, door_u - 1.1, door_u + 1.1, 0.12, y0 - 0.1, 2.3, 2.62, "tarp_green" if big else "tarp_orange", 0.12)
    for u in (door_u - 1.05, door_u + 1.05):
        m.rod((u, 0.14, 0), (u, 0.14, 2.3), 0.04, "rust", 5)
    # Against the wall: what is waiting to be a wall.
    for k in range(3):
        m.box((x1 - 0.55 - k * 0.04, y0 - 0.2 - k * 0.1, 0.6), (0.9, 0.06, 1.2), r.choice(["clad_pale", "clad", "corrugated_rust"]),
              0.012, turn=(-14, r.uniform(-3, 3), 0))
    crate(m, x0 + 0.42, y0 - 0.42, 0.0, 0.55, r.uniform(-15, 15))
    jug(m, x0 + 0.95, y0 - 0.35, 0.0, "plastic_red")


def _reeve(name, lit):
    m = new(name, 21)
    panes = [(1.8, 1.45, 1.55, 0.8), (6.15, 1.45, 1.55, 0.8)]
    _shack(m, 8, 6, 3.2, 2.55, 4.0, panes, True)
    concord(m, (6.0, 0.86, 2.75), 2.2, True, "teal", -3)
    # The ledger table under the window, and a filing cabinet doing duty as a shutter.
    m.box((1.8, 0.48, 0.78), (1.3, 0.55, 0.07), "wood", 0.02)
    for x in (1.25, 2.35):
        m.box((x, 0.48, 0.38), (0.07, 0.45, 0.76), "rust", 0)
    m.box((1.6, 0.45, 0.84), (0.42, 0.3, 0.05), "paint_red", 0.01, turn=12)
    m.box((1.6, 0.45, 0.875), (0.38, 0.27, 0.012), "paper", 0, turn=12)
    for k in range(3):
        m.box((2.15 + 0.01 * k, 0.5, 0.83 + 0.035 * k), (0.28, 0.2, 0.03), "paper", 0, turn=-8 + 7 * k)
    m.box((7.3, 0.72, 0.65), (0.55, 0.5, 1.3), "paint_grey", 0.03)
    for z in (0.35, 0.75, 1.15):
        m.box((7.3, 0.46, z), (0.45, 0.02, 0.32), "galv", 0.01)
        m.box((7.3, 0.44, z + 0.05), (0.14, 0.02, 0.035), "black", 0)
    # The lamp over the door: a bare cage either way.
    m.box((4.0, 0.72, 2.75), (0.2, 0.3, 0.06), "gunmetal", 0)
    if lit:
        for u, z, w, h in panes:
            lit_pane(m, u, 0.91, z, w, h, 2)
        m.ball((4.0, 0.62, 2.62), 0.1, "glow:amber*5", 8, 5)
        m.halo((4.0, 0.52, 2.62), 1.0, "amber", 0.32)
        m.pool((4.0, 0.3, 0.0), 2.6, "sodium", 0.22, 1.8)
        m.pool((1.8, 0.35, 0.0), 2.0, "sodium", 0.15, 1.2)
        m.pool((6.15, 0.35, 0.0), 2.0, "sodium", 0.15, 1.2)
        m.box((2.25, 0.3, 0.9), (0.07, 0.07, 0.11), "glow:amber*3", 0)
    else:
        m.ball((4.0, 0.62, 2.62), 0.1, "glass", 8, 5)
        m.box((2.25, 0.3, 0.9), (0.07, 0.07, 0.11), "glass", 0)
    return done(m)


def footing_reeve_house():
    return _reeve("reeve_house", True)


def footing_reeve_house_dark():
    return _reeve("reeve_house_dark", False)


def _small(name, lit):
    m = new(name, 33)
    panes = [(4.3, 1.4, 1.5, 0.75)]
    _shack(m, 6, 5, 2.95, 2.4, 1.9, panes, False)
    concord(m, (4.3, 0.86, 2.45), 1.5, True, "ochre", 4)
    m.box((3.15, 0.78, 1.1), (0.28, 0.1, 1.5), "tarp_blue", 0.04)
    if lit:
        for u, z, w, h in panes:
            lit_pane(m, u, 0.91, z, w, h, 2)
        m.pool((4.3, 0.35, 0.0), 2.2, "sodium", 0.18, 1.3)
        town.lantern(m, 0.85, 0.28, 1.95, "amber", 0.11, glow=0.3)
    else:
        m.ball((0.85, 0.28, 1.95), 0.11, "glass", 8, 5, 1.2)
        m.rod((0.85, 0.28, 2.06), (0.85, 0.28, 2.22), 0.008, "black", 3)
    return done(m)


def footing_shack():
    return fitted(_small("shack", True), height=4.15)


def footing_shack_dark():
    return fitted(_small("shack_dark", False), height=4.15)


# -- the works, the board, the bank, the fire, the kitchen ----------------------------------------------------------
def footing_works():
    """Bench and bank stand under this: a half roof at the back, so both stay in sight from the south."""
    m = new("works", 8)
    r = m.rng
    for x, y, h in ((0.15, 0.2, 2.75), (5.85, 0.2, 2.75), (0.15, 3.85, 3.0), (5.85, 3.85, 3.0), (3.0, 3.85, 3.0)):
        m.box((x, y, h / 2), (0.13, 0.13, h), "rust", 0.02)
        tyre(m, x, y, 0, 0.24, 0.16)
    for y, z in ((0.2, 2.75), (3.85, 3.0), (2.2, 2.92)):
        m.box((3.0, y, z), (5.95, 0.1, 0.12), "root", 0.02)
    for x in (0.15, 2.0, 4.0, 5.85):
        m.rod((x, 0.2, 2.78), (x, 3.85, 3.02), 0.045, "root", 4)
    sheet_roof(m, -0.05, 6.05, 2.4, 4.05, 2.95, 3.12, ("corrugated_rust", "corrugated", "clad_dark"))
    tarp(m, 0.1, 1.6, 0.1, 2.4, 2.82, 2.98, "tarp_blue", 0.1)
    # The back wall: a tool board, a cable reel and drawers from a dead shop.
    panels(m, 0.2, 2.6, 3.92, 0.0, 1.9)
    m.box((4.5, 3.9, 1.55), (2.4, 0.07, 1.1), "wood", 0.02)
    for k in range(7):
        x = 3.5 + k * 0.33
        m.box((x, 3.84, 1.62 + r.uniform(-0.1, 0.1)), (0.05, 0.03, r.uniform(0.3, 0.6)), r.choice(["galv", "steel", "paint_red"]), 0)
        m.box((x, 3.83, 1.95), (0.16, 0.04, 0.09), "gunmetal", 0)
    m.cyl((3.35, 3.85, 2.35), 0.24, 0.08, "paint_orange", "y", 12)
    for k in range(3):
        for j in range(2):
            m.box((1.0 + k * 0.5, 3.75, 0.3 + j * 0.36), (0.46, 0.3, 0.32), "paint_grey", 0.02)
            m.box((1.0 + k * 0.5, 3.59, 0.33 + j * 0.36), (0.16, 0.02, 0.04), "brass", 0)
    for x, y in ((0.55, 3.3), (5.45, 3.4)):
        m.cyl((x, y, 0.42), 0.32, 0.84, "paint_blue" if x < 3 else "rust", sides=12)
        m.cyl((x, y, 0.62), 0.34, 0.05, "rust", sides=12, cap=False)
    concord(m, (3.0, 0.13, 2.45), 1.9, True, "ochre", -4)
    return done(m)


def footing_board():
    m = new("board", 7)
    r = m.rng
    for x in (0.1, 2.9):
        m.box((x, 0.6, 1.35), (0.16, 0.16, 2.7), "rust", 0.02)
        m.box((x, 0.6, 0.12), (0.4, 0.5, 0.24), "concrete_dark", 0.04)
    # A lift door leaf turned on its side makes the board.
    m.box((1.5, 0.62, 1.5), (2.85, 0.09, 1.65), "panels_dark", 0.02)
    for z in (0.68, 2.34):
        m.box((1.5, 0.56, z), (2.9, 0.07, 0.08), "steel", 0.01)
    m.box((1.5, 0.45, 2.62), (3.2, 0.6, 0.07), "corrugated_rust", 0, turn=(16, 0, 0))
    for i in range(4):
        x = 0.46 + i * 0.69
        lean = r.uniform(-3, 3)
        m.box((x, 0.55, 1.38), (0.6, 0.02, 1.0), "paper", 0, turn=(0, lean, 0))
        m.box((x, 0.53, 1.84), (0.11, 0.03, 0.07), "brass", 0)
        for k in range(5):
            w = r.uniform(0.25, 0.46)
            m.box((x - 0.24 + w / 2, 0.536, 1.66 - k * 0.15), (w, 0.008, 0.05), "black" if k else "paint_red", 0, turn=(0, lean, 0))
        # The lamp mark over each card, in chalk: not yet a lamp.
        for k in range(8):
            a = k * math.tau / 8
            m.box((x + math.cos(a) * 0.11, 0.565, 2.09 + math.sin(a) * 0.11), (0.08, 0.01, 0.03), "chalk", 0,
                  turn=(0, -math.degrees(a) + 90, 0))
    for k in range(5):
        m.box((0.32 + k * 0.075, 0.555, 0.8), (0.025, 0.012, 0.15), "chalk", 0, turn=(0, 8, 0))
    m.box((0.47, 0.545, 0.8), (0.42, 0.012, 0.022), "chalk", 0, turn=(0, -24, 0))
    m.box((1.5, 0.45, 0.62), (2.6, 0.24, 0.05), "wood", 0.01)
    for k in range(4):
        m.cyl((0.6 + k * 0.17, 0.43, 0.665), 0.022, 0.1, "chalk", "x", 6)
    jug(m, 2.6, 0.2, 0.0, "plastic_yellow")
    # The board stands side-on to anyone walking up from the south: its roof and south end are painted to be found.
    m.box((1.5, 0.45, 2.66), (3.0, 0.5, 0.025), "paint_yellow", 0, turn=(16, 0, 0))
    for k in range(5):
        m.box((0.45 + k * 0.52, 0.45, 2.69), (0.22, 0.34, 0.02), "paper", 0, turn=(16, 0, (k % 3 - 1) * 6))
    m.box((0.06, 0.6, 2.0), (0.06, 0.6, 1.2), "paint_yellow", 0.01)
    m.box((0.02, 0.6, 2.46), (0.012, 0.54, 0.18), "paint_red", 0)
    for k, (y, z) in enumerate(((0.75, 2.12), (0.45, 2.08), (0.62, 1.68))):
        m.box((0.02, y, z), (0.012, 0.24, 0.3), "paper", 0, turn=((k % 3 - 1) * 5, 0, 0))
        for line in range(3):
            m.box((0.01, y, z + 0.07 - line * 0.07), (0.008, 0.16, 0.03), "black", 0)
    return fitted(done(m), height=2.74, depth=0.66)


def footing_bank():
    m = new("bank", 9)
    m.box((0.5, 0.55, 0.52), (0.92, 0.84, 0.96), "wood", 0.04)
    for x in (0.1, 0.9):
        for y in (0.17, 0.93):
            m.box((x, y, 0.52), (0.1, 0.1, 1.02), "gunmetal", 0.015)
    for z in (0.1, 0.96):
        m.box((0.5, 0.55, z), (0.98, 0.9, 0.08), "gunmetal", 0.015)
    # A vault's door, far too good for the box it is on.
    m.cyl((0.5, 0.1, 0.55), 0.38, 0.1, "steel", "y", 20)
    m.cyl((0.5, 0.04, 0.55), 0.3, 0.05, "galv", "y", 20)
    for k in range(10):
        a = k * math.tau / 10
        m.rod((0.5 + math.cos(a) * 0.34, 0.07, 0.55 + math.sin(a) * 0.34),
              (0.5 + math.cos(a) * 0.34, 0.03, 0.55 + math.sin(a) * 0.34), 0.022, "brass", 6)
    hub = Vector((0.5, -0.04, 0.55))
    for a in (0, 60, 120):
        d = Vector((math.cos(math.radians(a)), 0, math.sin(math.radians(a)))) * 0.2
        m.rod(hub - d, hub + d, 0.022, "brass", 6)
        m.ball(hub - d, 0.04, "brass", 6, 3)
        m.ball(hub + d, 0.04, "brass", 6, 3)
    m.box((0.5, 0.55, 1.05), (0.5, 0.45, 0.08), "tarp_green", 0.02, turn=14)
    m.box((0.42, 0.5, 1.13), (0.22, 0.3, 0.07), "paint_red", 0.01, turn=-12)
    return fitted(done(m), height=1.0, depth=0.95)


def footing_fire():
    m = new("fire", 3)
    r = m.rng
    m.lathe((0.5, 0.5, 0), [(0.3, 0), (0.36, 0.04), (0.34, 0.33), (0.38, 0.36), (0.34, 0.39), (0.34, 0.68), (0.38, 0.71),
                             (0.34, 0.74), (0.36, 1.0), (0.39, 1.04), (0.32, 1.02), (0.3, 0.7)], "rust", 14)
    for a in range(0, 360, 60):
        t = math.radians(a + 20)
        m.box((0.5 + math.cos(t) * 0.345, 0.5 + math.sin(t) * 0.345, 0.5), (0.11, 0.015, 0.1), "glow:sodium*3.5", 0,
              turn=a + 110)
    for x, y in ((0.5, 0.06), (0.1, 0.62), (0.9, 0.7)):
        m.box((x, y, 0.07), (0.26, 0.19, 0.12), "brick", 0.02, turn=r.uniform(0, 90))
    for k, a in enumerate((10, 75, 140)):
        m.push((0.5, 0.5, 1.03), a)
        m.box((0, 0, 0.03 + k * 0.03), (0.86, 0.09, 0.07), "root", 0.02, turn=(0, -8, 0))
        m.pop()
    m.ball((0.5, 0.5, 0.95), 0.3, "flicker:sodium*4", 10, 5, 0.35, half=True)
    for k in range(9):
        a, d = r.uniform(0, math.tau), r.uniform(0.02, 0.2)
        x, y = 0.5 + math.cos(a) * d, 0.5 + math.sin(a) * d
        h = r.uniform(0.25, 0.62) * (1.0 - d * 1.5)
        m.rod((x, y, 0.98), (x + r.uniform(-.07, .07), y + r.uniform(-.07, .07), 1.0 + h), r.uniform(0.07, 0.12),
              "flicker:%s*%s" % (("amber", 4) if k % 3 else ("warm", 5)), 5, top=0.0)
    m.halo((0.5, 0.12, 1.3), 2.6, "sodium", 0.34)
    m.pool((0.5, 0.5, 0.0), 6.0, "sodium", 0.28)
    m.light((0.5, 0.5, 1.9), "sodium", 3.2, 14.0, wavers=True)
    return fitted(done(m), width=0.81, height=1.17, depth=0.78)


def footing_kitchen():
    m = new("kitchen", 8)
    r = m.rng
    # Back wall and stove.
    panels(m, 0.15, 3.85, 2.8, 0.0, 2.1)
    for x, y, h in ((0.12, 0.2, 2.45), (3.88, 0.2, 2.45), (0.12, 2.75, 2.95), (3.88, 2.75, 2.95)):
        m.box((x, y, h / 2), (0.11, 0.11, h), "rust", 0.02)
    # The awning: a Concord banner that once said something about lunch. Only over the back: the counter stays in sight.
    sag = lambda t: 0.14 * math.sin(math.pi * t / 4.0)
    for i in range(10):
        a, b = 0.0 + i * 0.4, 0.4 + i * 0.4
        s = "cloth_red" if i % 2 else "cloth_cream"
        m.quad((a, 0.9, 2.55 - sag(a)), (b, 0.9, 2.55 - sag(b)), (b, 2.85, 3.0 - sag(b) * 0.4), (a, 2.85, 3.0 - sag(a) * 0.4), s, True)
        m.quad((a, 0.9, 2.3 - sag(a)), (b, 0.9, 2.3 - sag(b)), (b, 0.9, 2.55 - sag(b)), (a, 0.9, 2.55 - sag(a)), s, True)
    # Counter of crate boards and a lift panel top.
    panels(m, 0.3, 3.7, 0.55, 0.0, 0.85, jag=0.05, mix=["wood", "clad_dark", "corrugated_rust"])
    m.box((2.0, 0.65, 0.93), (3.6, 0.65, 0.1), "steel", 0.02)
    for k, x in enumerate((2.05, 2.5, 2.95, 3.4)):
        m.lathe((x, 0.55, 0.98), [(0.07, 0), (0.14, 0.1), (0.15, 0.12), (0.12, 0.12), (0.06, 0.03)],
                ["plastic_red", "clad_pale", "plastic_blue", "brass"][k], 8)
    m.cyl((0.9, 0.62, 1.2), 0.3, 0.42, "gunmetal", sides=12)
    m.cyl((0.9, 0.62, 1.43), 0.33, 0.05, "galv", sides=12)
    m.cyl((0.9, 0.62, 1.47), 0.1, 0.08, "black", sides=8)
    m.box((1.0, 2.1, 0.5), (1.2, 0.8, 1.0), "black", 0.04)
    m.box((1.0, 1.68, 0.45), (0.45, 0.04, 0.3), "glow:sodium*4", 0)
    m.pipe([(0.65, 2.3, 1.0), (0.65, 2.3, 2.9), (0.65, 2.6, 3.5)], 0.11, "rust", 8)
    for k in range(5):
        x = 1.9 + k * 0.38
        m.rod((x, 2.7, 1.95), (x, 2.7, 1.72), 0.012, "black", 3)
        m.ball((x, 2.66, 1.6), 0.11, ["galv", "copper", "gunmetal", "copper", "galv"][k], 8, 4, 0.8)
    for x in (2.2, 2.9, 3.5):
        crate(m, x, 2.35, 0.0, 0.5, r.uniform(-20, 20))
    town.pot(m, 3.45, 2.3, 0.5, 0.7)
    concord(m, (2.6, 2.7, 2.4), 1.7, True, "red", 3)
    m.rod((0.12, 0.2, 2.4), (3.88, 0.2, 2.4), 0.03, "rust", 4)
    town.lantern(m, 2.0, 0.25, 1.95, "amber", 0.17, glow=0.35)
    town.lantern(m, 3.45, 0.2, 1.85, "warm", 0.12, glow=0.28)
    m.pool((2.0, 0.6, 0.0), 4.6, "sodium", 0.24, 3.2)
    m.light((2.0, 0.1, 2.0), "amber", 1.8, 8.0)
    return done(m)


# -- lamps ----------------------------------------------------------------------------------------------------------
# (glow, halo size, halo, pool width, pool, light energy, reach, wavers)
LAMPS = {"full": (4, 1.6, 0.24, 4.4, 0.15, 1.9, 9.0, False), "weak": (2.5, 1.1, 0.15, 3.2, 0.09, 1.1, 7.0, False),
         "tired": (3.5, 1.4, 0.2, 3.9, 0.12, 1.6, 8.5, True)}


def _lamp(name, lit, kind="full"):
    m = new(name, 15)
    m.box((0.5, 0.5, 0.16), (0.55, 0.55, 0.32), "concrete_dark", 0.05)
    tyre(m, 0.5, 0.5, 0.28, 0.33, 0.14)
    m.rod((0.5, 0.5, 0.3), (0.5, 0.5, 2.6), 0.085, "rust", 8)
    m.rod((0.5, 0.5, 2.6), (0.5, 0.5, 4.6), 0.06, "galv", 8)
    for z in (0.9, 2.6, 3.6):
        m.cyl((0.5, 0.5, z), 0.11, 0.09, "gunmetal", sides=8)
    m.pipe([(0.5, 0.5, 4.6), (0.5, 0.46, 5.0), (0.5, 0.36, 5.08), (0.5, 0.28, 4.95)], 0.045, "galv", 6)
    m.cable((0.56, 0.5, 4.5), (0.55, 0.54, 0.35), 0.05, 0.016, surface="rubber", steps=10)
    # The head: a Concord corridor fitting in a cage of bar.
    m.lathe((0.5, 0.28, 4.6), [(0.24, 0.2), (0.31, 0.24), (0.36, 0.32), (0.16, 0.45), (0.04, 0.48)], "paint_green", 10)
    for k in range(4):
        a = k * math.tau / 4 + math.pi / 4
        x, y = 0.5 + math.cos(a) * 0.24, 0.28 + math.sin(a) * 0.24
        m.rod((x, y, 4.8), (0.5 + math.cos(a) * 0.13, 0.28 + math.sin(a) * 0.13, 4.4), 0.014, "gunmetal", 4)
    m.cyl((0.5, 0.28, 4.4), 0.15, 0.03, "gunmetal", sides=8, cap=False)
    m.box((0.5, 0.42, 1.5), (0.18, 0.08, 0.26), "paint_grey", 0.02)
    if lit:
        glow, hs, hp, pw, pp, energy, reach, wavers = LAMPS[kind]
        m.lathe((0.5, 0.28, 4.44), [(0.02, 0), (0.13, 0.08), (0.16, 0.2), (0.14, 0.36)], f"glow:amber*{glow}", 10)
        m.box((0.5, 0.37, 1.56), (0.03, 0.02, 0.03), "glow:amber*3", 0)
        m.halo((0.5, 0.06, 4.57), hs, "amber", hp)
        m.pool((0.5, 0.2, 0.0), pw, "sodium", pp)
        m.light((0.5, 0.2, 4.4), "amber", energy, reach, wavers)
    else:
        m.lathe((0.5, 0.28, 4.44), [(0.02, 0), (0.13, 0.08), (0.16, 0.2), (0.14, 0.36)], "glass", 10)
        m.box((0.5, 0.37, 1.56), (0.03, 0.02, 0.03), "black", 0)
    return fitted(done(m), depth=0.74)


def footing_lamp_dark():
    return _lamp("lamp_dark", False)


def footing_lamp_lit():
    return _lamp("lamp_lit", True)


def footing_lamp_weak():
    return _lamp("lamp_weak", True, "weak")


def footing_lamp_tired():
    return _lamp("lamp_tired", True, "tired")


# -- water ----------------------------------------------------------------------------------------------------------
def _tank(name, full):
    m = new(name, 17)
    for x in (0.8, 4.2):
        for y in (0.8, 4.2):
            m.box((x, y, 0.18), (0.6, 0.6, 0.36), "concrete_dark", 0.05)
            m.box((x, y, 1.8), (0.2, 0.2, 3.3), "rust", 0.03)
    for y in (0.8, 4.2):
        m.rod((0.85, y, 0.4), (4.15, y, 3.2), 0.05, "gunmetal", 4)
        m.rod((4.15, y, 0.4), (0.85, y, 3.2), 0.05, "gunmetal", 4)
    for x in (0.8, 4.2):
        m.rod((x, 0.85, 0.4), (x, 4.15, 3.2), 0.05, "gunmetal", 4)
    for y in (0.8, 2.5, 4.2):
        m.box((2.5, y, 3.45), (3.9, 0.22, 0.2), "rust", 0.02)
    for k in range(8):
        m.box((0.75 + k * 0.5, 2.5, 3.6), (0.46, 3.9, 0.08), "root" if k % 3 else "wood", 0.015)
    town.ladder(m, 0.8, 0.0, 3.3, 0.5)
    if not full:
        # What it is waiting for, lying by its feet.
        for k, y in enumerate((0.35, 0.6, 0.85)):
            m.cyl((2.6 + 0.1 * k, y, 0.13), 0.12, 2.6, "galv", "x", 10)
        m.pipe([(2.5, 2.5, 3.65), (2.5, 2.5, 3.9)], 0.14, "galv", 8)
        for k in range(4):
            m.box((2.0 + k * 0.3, 2.9, 3.72), (0.25, 1.0, 0.06), "clad", 0.01, turn=8 * k)
        tyre(m, 3.6, 1.5, 3.65, 0.4, 0.2)
    else:
        m.lathe((2.5, 2.5, 3.64), [(1.7, 0), (1.9, 0.12), (1.9, 2.55), (1.8, 2.66), (0.3, 3.2), (0, 3.22)], "clad_dark", 16)
        r = m.rng
        for k in range(16):  # patched plates
            a = (k + 0.5) * math.tau / 16
            m.box((2.5 + math.cos(a) * 1.91, 2.5 + math.sin(a) * 1.91, 3.64 + 0.7 + (k % 3) * 0.55),
                  (0.04, 0.62, 0.8), r.choice(["clad", "clad_pale", "rust", "paint_blue", "rust"]), 0.01, turn=math.degrees(a))
        for z in (4.05, 5.0, 5.95):
            m.cyl((2.5, 2.5, z), 1.96, 0.09, "rust", sides=16, cap=False)
        concord(m, (2.5, 0.5, 5.0), 1.9, True, "teal", -5)
        m.cyl((2.5, 2.5, 6.95), 0.22, 0.2, "galv", sides=8)
        # Down to a trough with a tap: the whole point.
        m.pipe([(3.7, 1.4, 3.65), (3.7, 0.55, 3.3), (3.7, 0.55, 1.15), (2.6, 0.55, 1.15), (2.6, 0.3, 1.0)], 0.09, "galv", 8)
        m.box((2.4, 0.45, 0.35), (1.6, 0.7, 0.5), "clad_pale", 0.06)
        m.box((2.4, 0.45, 0.59), (1.4, 0.5, 0.04), "glass", 0)
        m.cyl((3.7, 0.5, 1.9), 0.2, 0.04, "paint_red", "y", 10)
        jug(m, 3.5, 0.3, 0.0)
        jug(m, 3.9, 0.45, 0.0, "plastic_yellow")
    return done(m)


def footing_tank_stand():
    return _tank("tank_stand", False)


def footing_tank():
    return _tank("tank", True)


def footing_washing():
    m = new("washing", 19)
    for x in (0.5, 3.5):
        m.box((x, 0.5, 1.15), (0.1, 0.1, 2.3), "rust", 0.02)
        m.box((x, 0.5, 0.05), (0.1, 0.1, 0.1), "concrete_dark", 0.01)
    town.washing(m, (0.5, 0.5, 2.2), (3.5, 0.5, 2.2), sag=0.14, h=0.85)
    town.washing(m, (0.5, 0.78, 2.18), (3.5, 0.78, 2.18), sag=0.12, h=0.55)
    m.lathe((2.0, 0.5, 0), [(0.25, 0), (0.34, 0.3), (0.36, 0.32), (0.3, 0.3)], "plastic_blue", 10)
    for k in range(4):
        m.ball((2.0 + m.rng.uniform(-.12, .12), 0.5 + m.rng.uniform(-.1, .1), 0.3), 0.14,
               m.rng.choice(["cloth_cream", "cloth_red", "tarp_blue"]), 6, 3, 0.6)
    return fitted(done(m), height=2.2, depth=0.1)


# -- wrecks and sources ----------------------------------------------------------------------------------------------
def wheel(m, x, y, z=0.0, r=0.36, gone=False):
    if gone:
        m.cyl((x, y, r), r * 0.4, 0.18, "rust", "y", 8)
        m.box((x, y, r * 0.35), (0.35, 0.4, r * 0.7), "brick", 0.02)
    else:
        tyre(m, x, y, z, r, 0.24, flat=False)


def _hauler(name, spent):
    m = new(name, 23)
    r = m.rng
    # A flatbed whose cab nosed into the road. It still has most of a load.
    m.box((1.5, 1.05, 0.55), (2.8, 1.1, 0.14), "gunmetal", 0.02)
    m.box((0.62, 1.05, 1.12), (1.05, 1.45, 1.05), "paint_orange", 0.16, turn=(0, -5, 0), taper=0.88)
    m.box((0.5, 1.05, 1.34), (0.86, 1.34, 0.44), "black", 0.07, turn=(0, -5, 0))
    m.box((0.5, 0.36, 1.34), (0.07, 0.04, 0.46), "paint_orange", 0, turn=(0, -5, 0))
    m.box((0.06, 1.05, 0.62), (0.16, 1.5, 0.22), "steel", 0.04)
    for y in (0.62, 1.48):
        m.box((0.08, y, 0.94), (0.05, 0.22, 0.14), "glass", 0)
    for x, y, gone in ((0.7, 0.35, False), (0.7, 1.75, False), (2.4, 0.35, True), (2.4, 1.75, False)):
        wheel(m, x, y, 0, 0.36, gone)
    for y in (0.42, 1.68):
        m.box((2.05, y, 0.82), (1.75, 0.07, 0.4), "corrugated_rust", 0.01)
    m.box((2.92, 1.05, 0.8), (0.07, 1.3, 0.36), "corrugated_rust", 0.01, turn=(0, 24, 0))
    if not spent:
        for k in range(6):
            m.box((2.05 + r.uniform(-0.4, 0.4), 1.05 + r.uniform(-0.25, 0.25), 0.72 + k * 0.11),
                  (r.uniform(0.8, 1.4), r.uniform(0.3, 0.7), 0.07), r.choice(["clad", "steel", "rust", "galv", "clad_pale"]),
                  0.012, turn=(r.uniform(-9, 9), r.uniform(-12, 12), r.uniform(-25, 25)))
        for k in range(3):
            m.cyl((1.9 + 0.2 * k, 0.75 + 0.28 * k, 1.35), 0.07, 1.6, "galv", "x", 8)
    else:
        for y in (0.6, 1.5):
            m.box((2.05, y, 0.66), (1.6, 0.1, 0.1), "rust", 0)
        m.box((2.2, 1.0, 0.68), (0.5, 0.4, 0.06), "rust", 0.01, turn=30)
    m.box((1.55, 0.3, 0.05), (0.7, 0.45, 0.08), "paint_orange", 0.01, turn=(0, 0, 24))
    return done(m)


def causeway_wreck():
    return fitted(_hauler("hauler", False), height=2.03)


def causeway_wreck_spent():
    return fitted(_hauler("hauler_spent", True), height=2.03)


def _security(name, spent):
    m = new(name, 27)
    r = m.rng
    m.push((1.5, 1.0, 0.0), -8)
    m.box((0, 0, 0.62), (2.5, 1.3, 0.6), "paint_white", 0.18)
    m.box((0, 0, 0.45), (2.54, 1.34, 0.14), "paint_red", 0.02)
    m.box((-0.95, 0, 0.98), (0.55, 1.16, 0.2), "paint_white", 0.08, turn=(0, -10, 0))
    for y in (-0.52, 0.52):
        for x in (-0.55, 0.85):
            m.rod((x, y, 0.9), (x, y, 1.75), 0.035, "gunmetal", 6)
    m.box((0.15, 0, 1.79), (1.6, 1.2, 0.09), "paint_black", 0.04, turn=(2, 0, 0))
    m.box((0.15, 0, 1.9), (0.7, 0.26, 0.12), "gunmetal", 0.03)
    for x, k in ((-0.02, "plastic_red"), (0.32, "plastic_blue")):
        m.box((x, 0, 1.92), (0.26, 0.28, 0.12), k, 0.04)
    for x in (-0.85, 0.85):
        for y in (-0.68, 0.68):
            tyre(m, x, y, 0, 0.3, 0.2, flat=False)
    concord(m, (0.15, -0.685, 0.68), 0.75, False, "teal", 0)
    m.box((0.45, 0, 1.0), (0.5, 0.9, 0.16), "cloth_black", 0.05)
    if not spent:
        m.box((0.95, 0, 1.06), (0.45, 1.0, 0.24), "clad_dark", 0.03)
        m.box((-0.45, 0.1, 1.04), (0.1, 0.5, 0.45), "gunmetal", 0.02, turn=(0, 18, 0))
        for k in range(3):
            m.box((1.33, -0.4 + 0.4 * k, 0.85), (0.1, 0.3, 0.4), "steel", 0.02, turn=(0, 14, 0))
    else:
        m.box((0.95, 0, 0.96), (0.4, 0.9, 0.05), "black", 0)
        for y in (-0.3, 0.2):
            m.cable((0.8, y, 1.0), (1.3, y + 0.2, 0.5), 0.1, 0.015)
    m.pop()
    m.box((0.35, 0.25, 0.08), (0.5, 0.35, 0.09), "plastic_black", 0.03, turn=r.uniform(0, 40))
    return done(m)


def gate_wreck():
    return _security("security_cart", False)


def gate_wreck_spent():
    return _security("security_cart_spent", True)


def _delivery(name, spent):
    m = new(name, 29)
    r = m.rng
    tip = (0, 9, 0)
    m.box((1.4, 1.05, 1.05), (1.9, 1.25, 1.1), "paint_yellow", 0.12, turn=tip)
    m.box((1.4, 0.41, 1.05), (1.7, 0.04, 0.8), "paint_white", 0.02, turn=tip)
    concord(m, (1.35, 0.36, 1.1), 1.2, False, "red", -9)
    m.box((2.45, 1.05, 0.72), (0.55, 1.1, 0.75), "paint_white", 0.16, turn=tip)
    m.box((2.66, 1.05, 0.92), (0.14, 0.95, 0.3), "glass", 0.02, turn=(0, 20, 0))
    for x, z in ((0.7, 0.14), (2.3, 0.0)):
        for y in (0.32, 1.78):
            tyre(m, x, y, z, 0.3, 0.2, flat=False)
    m.box((0.42, 1.05, 1.2), (0.07, 1.1, 1.0), "black", 0.02, turn=tip)
    m.box((0.3, 0.55, 1.1), (0.08, 0.75, 0.95), "paint_yellow", 0.02, turn=(0, 9, 62))
    boxes = 3 if spent else 11
    for _ in range(boxes):
        x, y, s = r.uniform(0.15, 0.75), r.uniform(0.2, 1.8), r.uniform(0.2, 0.36)
        kind = r.choice(["cloth_cream", "wood", "cloth_cream", "plastic_red", "clad_pale"])
        z = r.uniform(0.0, 0.25)
        m.box((x, y, s / 2 + z), (s, s, s * 0.8), kind, 0.02, turn=(r.uniform(-20, 20), r.uniform(-20, 20), r.uniform(0, 90)))
        m.box((x, y, s * 0.91 + z), (s * 0.18, s * 0.9, 0.012), "paint_red", 0)
    return done(m)


def tower_delivery_cart():
    return fitted(_delivery("delivery_cart", False), height=2.03)


def tower_delivery_cart_spent():
    return fitted(_delivery("delivery_cart_spent", True), height=2.03)


def _shutter(name, spent):
    m = new(name, 5)
    r = m.rng
    # A shop bay: marble piers, a pale fascia, the back wall and its shelves.
    for x in (0.17, 2.83):
        m.box((x, 2.0, 1.85), (0.34, 3.96, 3.7), "clad_pale", 0.03)
        m.box((x, 0.04, 0.35), (0.36, 0.1, 0.7), "marble", 0.02)
        m.box((x, 0.0, 3.55), (0.36, 0.06, 0.12), "bronze", 0.02)
    m.box((1.5, 3.83, 1.85), (3.0, 0.3, 3.7), "panels_dark", 0)
    m.box((1.5, 2.1, 3.82), (3.0, 3.8, 0.24), "clad", 0.04)
    m.box((1.5, 0.2, 3.25), (2.4, 0.4, 0.62), "clad_dark", 0.05)
    m.sign("shop_closed", (1.5, -0.02, 3.3), width=1.9, power=0.0, housing="bronze", depth=0.06)
    m.box((1.5, 2.0, 0.02), (2.3, 3.8, 0.04), "marble_dark", 0)
    for z in (1.1, 1.9, 2.6):
        m.box((1.5, 3.55, z), (2.2, 0.35, 0.06), "galv", 0)
    if not spent:
        for i in range(12):
            z = 0.1 + i * 0.22
            m.box((1.5, 0.3 - 0.04 * (i % 2), z), (2.34, 0.08, 0.215), "galv" if i % 2 else "steel", 0.012)
        m.box((1.5, 0.25, 2.9), (2.4, 0.3, 0.3), "steel", 0.06)
        # "Closing early today", on a card, for forty years.
        m.box((1.2, 0.205, 1.55), (0.66, 0.012, 0.44), "paper", 0, turn=(0, 4, 0))
        for k, w in enumerate((0.48, 0.52, 0.34)):
            m.box((1.2 - (0.52 - w) / 2, 0.195, 1.67 - k * 0.11), (w, 0.006, 0.04), "paint_red" if k == 0 else "black", 0, turn=(0, 4, 0))
        m.box((1.5, 0.2, 0.2), (0.3, 0.05, 0.07), "brass", 0.01)
        # The motor box and its copper: the thing worth having.
        m.box((2.73, -0.06, 1.95), (0.42, 0.22, 0.62), "paint_yellow", 0.04)
        m.box((2.73, -0.18, 2.05), (0.26, 0.02, 0.2), "black", 0)
        m.sign("sticker_volt", (2.73, -0.19, 1.8), width=0.16, power=0.3, housing=None)
        for k in range(3):
            x = 2.62 + k * 0.11
            m.pipe([(x, -0.08, 1.64), (x - 0.02, -0.14, 1.0 - 0.15 * k), (x + 0.02, -0.1, 0.35)], 0.032, "copper", 6)
            m.pipe([(x, -0.08, 2.26), (x - 0.1 * k, -0.12, 2.62), (2.1, 0.0, 2.85)], 0.026, "copper", 5)
    else:
        for i in range(3):
            m.box((1.5, 0.28, 2.6 + i * 0.1), (2.34, 0.08, 0.09), "steel", 0, turn=(0, 3, 0))
        m.box((1.5, 1.4, 0.5), (1.9, 0.55, 1.0), "clad_dark", 0.04)
        m.box((1.5, 1.4, 1.04), (2.0, 0.65, 0.07), "marble", 0.02)
        m.box((2.73, -0.02, 1.95), (0.42, 0.14, 0.62), "black", 0.02)
        for k in range(3):
            x = 2.62 + k * 0.11
            m.pipe([(x, -0.1, 1.7), (x + 0.04, -0.16, 1.5 - 0.1 * k)], 0.02, "copper", 4)
        for k in range(4):
            m.box((0.8 + 0.45 * k, 0.5 + r.uniform(-0.2, 0.3), 0.07), (0.6, 0.2, 0.06), "steel", 0.01, turn=r.uniform(-40, 40))
        for z in (1.2, 2.0):
            m.box((1.0, 3.5, z), (0.3, 0.2, 0.22), "cloth_cream", 0.03)
    for _ in range(9):
        m.ball((r.uniform(0.15, 2.85), r.uniform(-0.05, 0.4), r.uniform(0.0, 0.1)), r.uniform(0.07, 0.15), "moss", 6, 3, 0.4)
    return done(m)


def wire_shutter():
    return _shutter("shutter", False)


def wire_shutter_spent():
    return _shutter("shutter_spent", True)


def _rack(name, spent):
    m = new(name, 9)
    for x in (0.08, 1.5, 2.92):
        m.box((x, 0.55, 1.2), (0.12, 0.8, 2.4), "gunmetal", 0.02)
    m.box((1.5, 0.9, 1.2), (3.0, 0.1, 2.3), "panels_dark", 0)
    for level, z in enumerate((0.3, 1.0, 1.7)):
        m.box((1.5, 0.5, z - 0.05), (2.9, 0.72, 0.08), "steel", 0.01)
        for i in range(6):
            x = 0.34 + i * 0.45 + (0.07 if i > 2 else 0)
            if spent and (i + level) % 5:
                m.box((x, 0.82, z + 0.12), (0.2, 0.03, 0.14), "black", 0)
                m.cable((x, 0.8, z + 0.12), (x + 0.1, 0.25, z - 0.02), 0.05, 0.012, surface="copper", steps=4)
                continue
            m.box((x, 0.42, z + 0.22), (0.34, 0.52, 0.42), "plastic_black" if (i + level) % 4 else "plastic_blue", 0.04)
            for s in (-1, 1):
                m.cyl((x + s * 0.09, 0.38, z + 0.47), 0.035, 0.07, "brass", sides=6)
            lamp = not spent and (i + 2 * level) % 3 == 0
            m.box((x, 0.15, z + 0.3), (0.12, 0.03, 0.07), "pulse:amber*5" if lamp else "glass", 0)
    for k in range(3):
        m.cable((0.3 + k, 0.2, 2.35), (1.2 + k, 0.2, 2.35), 0.22, 0.02)
    if not spent:
        m.pool((1.5, -0.2, 0.0), 3.0, "amber", 0.18, 1.4)
    return done(m)


def cell_rack():
    return _rack("cell_rack", False)


def cell_rack_spent():
    return _rack("cell_rack_spent", True)


def _pump(name, spent):
    m = new(name, 11)
    r = m.rng
    m.box((2.0, 1.5, 0.12), (3.9, 2.8, 0.24), "concrete_dark", 0.04)
    for y in (0.85, 2.15):
        m.cyl((1.5, y, 0.92), 0.6, 2.2, "paint_green" if y < 1 else "rust", "x", 14)
        for x in (0.5, 1.5, 2.5):
            m.cyl((x, y, 0.92), 0.66, 0.12, "gunmetal", "x", 14)
        for x in (0.8, 2.2):
            m.box((x, y, 0.4), (0.25, 0.8, 0.45), "gunmetal", 0.02)
    # One motor left, one taken: the bolts are still there.
    m.box((3.2, 0.85, 0.82), (0.85, 0.85, 1.0), "paint_blue", 0.1)
    for k in range(5):
        m.box((2.9 + k * 0.15, 0.85, 0.82), (0.05, 0.94, 1.08), "gunmetal", 0)
    for x in (2.95, 3.45):
        for y in (1.9, 2.4):
            m.cyl((x, y, 0.3), 0.06, 0.14, "brass", sides=6)
    m.pipe([(0.35, 0.85, 0.92), (0.35, 1.5, 0.92), (0.35, 1.5, 3.4), (0.35, 2.9, 3.4)], 0.2, "galv", 10)
    m.pipe([(2.7, 2.15, 0.92), (3.6, 2.15, 1.5), (3.6, 2.8, 1.5)], 0.16, "rust", 8)
    m.rod((1.5, 1.5, 0.3), (1.5, 1.5, 2.0), 0.07, "gunmetal", 6)
    m.lathe((1.5, 1.5, 2.0), [(0.34, 0), (0.42, 0.04), (0.34, 0.08)], "paint_red", 14)
    for a in (0, 90):
        m.box((1.5, 1.5, 2.04), (0.76, 0.05, 0.04), "paint_red", 0, turn=a)
    # The note somebody left, and then took.
    m.box((2.4, 0.19, 1.05), (0.2, 0.012, 0.06), "paper", 0, turn=(0, 14, 0))
    if not spent:
        for k in range(5):
            m.box((r.uniform(0.6, 3.4), r.uniform(0.2, 0.35), 0.3 + r.uniform(0, 0.08)), (r.uniform(0.3, 0.6), 0.2, 0.08),
                  r.choice(["steel", "galv", "rust"]), 0.01, turn=r.uniform(-50, 50))
    else:
        m.box((1.0, 0.2, 0.26), (0.5, 0.3, 0.03), "rust", 0, turn=20)
    for _ in range(8):
        m.ball((r.uniform(0.25, 3.75), r.uniform(0.15, 2.85), 0.24), r.uniform(0.1, 0.22), "moss", 6, 3, 0.35)
    return done(m)


def pump_scrap():
    return _pump("pump", False)


def pump_scrap_spent():
    return _pump("pump_spent", True)


# -- floor 1: the concourse ------------------------------------------------------------------------------------------
def _wall(name, W, D):
    """A palace front forty years closed: marble foot, tall pilasters, dead shop windows and a gallery over them."""
    m = new(name, 40 + W + D)
    r = m.rng
    face = 0.4
    m.box((W / 2, (face + D) / 2, 4.5), (W, D - face, 9.0), "clad", 0)
    m.box((W / 2, face - 0.08, 0.55), (W, 0.22, 1.1), "marble_dark", 0.03)
    m.box((W / 2, face - 0.14, 1.14), (W, 0.34, 0.1), "marble", 0.02)
    for x0 in range(0, W, 4):
        mid = x0 + 2
        # The shop between two pilasters, shuttered.
        m.box((mid, face - 0.02, 2.75), (2.9, 0.1, 3.2), "marble_dark", 0.02)
        for i in range(9):
            m.box((mid, face - 0.09, 1.3 + i * 0.3), (2.56, 0.05, 0.27), "galv" if i % 2 else "steel", 0.008)
        m.box((mid, face - 0.14, 4.2), (2.7, 0.16, 0.24), "steel", 0.05)
        if r.random() < 0.7:
            cx = mid + r.uniform(-0.6, 0.6)
            lean = r.uniform(-7, 7)
            m.box((cx, face - 0.13, 2.35), (0.55, 0.012, 0.38), "paper", 0, turn=(0, lean, 0))
            for k, w in enumerate((0.4, 0.44, 0.28)):
                m.box((cx - (0.44 - w) / 2, face - 0.14, 2.45 - k * 0.1), (w, 0.006, 0.035), "paint_red" if k == 0 else "black",
                      0, turn=(0, lean, 0))
        else:
            m.sign(r.choice(["poster_concord", "poster_missing", "poster_tidewell"]), (mid + r.uniform(-0.5, 0.5), face - 0.13, 2.2),
                   width=0.8, power=0.0, housing=None)
        # Shop board over it, in bronze.
        m.box((mid, face - 0.14, 4.82), (2.9, 0.16, 0.66), "bronze", 0.03)
        m.box((mid, face - 0.23, 4.82), (2.62, 0.04, 0.48), "panels_dark", 0)
        x = mid - 0.9
        while x < mid + 0.9:
            w = r.uniform(0.1, 0.24)
            if r.random() < 0.82:
                m.box((x + w / 2, face - 0.26, 4.82), (w, 0.02, r.uniform(0.2, 0.3)), "clad_pale", 0)
            x += w + 0.07
        # The gallery: a balustrade and the next floor's windows, all dark, some boarded.
        m.box((mid, face - 0.3, 5.55), (3.3, 0.5, 0.18), "marble", 0.03)
        for k in range(9):
            if r.random() < 0.88:
                m.cyl((x0 + 0.55 + k * 0.36, face - 0.45, 5.9), 0.05, 0.55, "clad_pale", sides=6)
        m.box((mid, face - 0.45, 6.2), (3.3, 0.14, 0.09), "bronze", 0.02)
        for u in (mid - 0.75, mid + 0.75):
            m.box((u, face - 0.03, 7.5), (1.2, 0.08, 2.2), "black", 0.02)
            m.box((u, face - 0.08, 7.5), (0.06, 0.03, 2.2), "bronze", 0)
            m.box((u, face - 0.08, 7.9), (1.2, 0.03, 0.06), "bronze", 0)
            if r.random() < 0.18:
                m.box((u, face - 0.11, 7.3), (1.35, 0.05, 0.22), "wood", 0, turn=(0, r.uniform(-25, 25), 0))
    # Pilasters, fluted, with a ring at the capital.
    for x in range(0, W + 1, 4):
        u = min(max(x, 0.26), W - 0.26)
        m.box((u, face - 0.14, 4.4), (0.48, 0.34, 8.8), "clad_pale", 0.04)
        m.box((u, face - 0.18, 0.45), (0.5, 0.45, 0.9), "marble", 0.05)
        for s in (-0.1, 0.1):
            m.box((u + s, face - 0.33, 3.4), (0.06, 0.04, 4.6), "clad", 0.01)
        m.box((u, face - 0.18, 6.55), (0.5, 0.44, 0.32), "bronze", 0.05)
        m.box((u, face - 0.18, 8.85), (0.5, 0.46, 0.34), "marble", 0.05)
    m.box((W / 2, face - 0.12, 9.15), (W, 0.4, 0.36), "marble_dark", 0.04)
    m.box((W / 2, (face + D) / 2, 9.5), (W, D - face, 0.5), "clad_dark", 0)
    # What has got in: moss along the foot, roots down from the cornice.
    for _ in range(W):
        x = r.uniform(0.7, W - 0.7)
        for _k in range(r.randrange(3, 7)):
            m.ball((x + r.uniform(-0.5, 0.5), face - 0.2 - r.random() * 0.06, r.uniform(0.0, 0.22)), r.uniform(0.08, 0.2), "moss", 6, 3, 0.6)
    for _ in range(max(1, W // 4)):
        x = r.uniform(0.6, W - 0.6)
        for s in range(3):
            pts = [Vector((x + s * 0.12, face - 0.12, 9.3))]
            z = 9.3
            stop = r.uniform(3.0, 6.8)
            while z > stop:
                z -= r.uniform(0.6, 1.1)
                pts.append(Vector((max(0.3, min(W - 0.3, pts[-1].x + r.uniform(-0.25, 0.25))), face - 0.22 - r.random() * 0.08, z)))
            m.pipe(pts, 0.05 - 0.008 * s, "root", 4, joints=False)
            for p in pts[1::2]:
                m.ball((p.x, p.y, p.z), r.uniform(0.1, 0.2), r.choice(["moss", "leaf", "moss"]), 6, 3, 0.8)
    return done(m)


def tower_wall_8():
    return _wall("wall_8", 8, 4)


def tower_wall_8x6():
    return _wall("wall_8x6", 8, 6)


def tower_wall_4x6():
    return _wall("wall_4x6", 4, 6)


def tower_inner_wall():
    """A partition, four metres and thin, as in grey: marble dado, pale composite, one strip of bronze."""
    m = new("inner_wall", 44)
    m.box((0.5, 0.9, 1.95), (1.0, 0.17, 3.9), "clad", 0)
    m.box((0.5, 0.825, 0.5), (1.0, 0.04, 1.0), "marble", 0.012)
    m.box((0.5, 0.82, 1.04), (1.0, 0.06, 0.08), "bronze", 0.01)
    m.box((0.5, 0.812, 2.55), (0.9, 0.02, 2.6), "clad_pale", 0.015)
    m.box((0.5, 0.9, 3.92), (1.0, 0.2, 0.16), "marble_dark", 0.02)
    for k in range(3):
        m.ball((0.15 + k * 0.33 + m.rng.uniform(-0.1, 0.1), 0.85, 0.05), m.rng.uniform(0.04, 0.05), "moss", 6, 3, 0.6)
    return done(m)


def tower_column():
    m = new("column", 46)
    r = m.rng
    m.box((1.0, 1.0, 0.35), (1.9, 1.9, 0.7), "marble_dark", 0.08)
    m.box((1.0, 1.0, 0.85), (1.6, 1.6, 0.3), "marble", 0.07)
    m.cyl((1.0, 1.0, 7.55), 0.62, 13.1, "clad_pale", sides=16)
    for k in range(12):
        a = k * math.tau / 12
        m.rod((1.0 + math.cos(a) * 0.63, 1.0 + math.sin(a) * 0.63, 1.2), (1.0 + math.cos(a) * 0.63, 1.0 + math.sin(a) * 0.63, 13.6),
              0.035, "clad", 4)
    for z in (1.15, 3.6, 8.6, 13.8):
        m.cyl((1.0, 1.0, z), 0.72, 0.22, "bronze", sides=16)
    m.lathe((1.0, 1.0, 13.9), [(0.64, 0), (0.95, 0.5), (0.95, 0.62), (0.0, 0.62)], "marble", 16)
    m.box((1.0, 1.0, 14.75), (1.95, 1.95, 0.45), "marble_dark", 0.06)
    # Concord's direction plate, and what it has been corrected to.
    m.box((1.0, 0.33, 2.3), (0.75, 0.06, 0.5), "panels_dark", 0.02)
    for k, w in enumerate((0.55, 0.4)):
        m.box((0.98, 0.29, 2.4 - k * 0.17), (w, 0.012, 0.06), "clad_pale", 0)
    for _ in range(7):
        a = r.uniform(0, math.tau)
        m.ball((1.0 + math.cos(a) * 0.82, 1.0 + math.sin(a) * 0.82, 0.72), r.uniform(0.1, 0.2), "moss", 6, 3, 0.5)
    for s in range(2):
        a = r.uniform(3.6, 5.6)
        pts = [(1.0 + math.cos(a + 0.25 * i) * 0.68, 1.0 + math.sin(a + 0.25 * i) * 0.68, 0.9 + i * (0.5 + 0.2 * s)) for i in range(7)]
        m.pipe(pts, 0.035, "root", 4, joints=False)
        for p in pts[1::2]:
            m.ball(p, 0.11, "leaf", 6, 3, 0.8)
    return done(m)


def tower_core_door():
    m = new("core_door", 50)
    m.box((4.0, 0.7, 2.2), (8.0, 0.6, 4.4), "clad_dark", 0)
    for x in (0.55, 7.45):
        m.box((x, 0.35, 2.2), (1.0, 0.35, 4.4), "clad_pale", 0.05)
        m.box((x, 0.14, 0.4), (1.05, 0.2, 0.8), "marble", 0.04)
    for s in (-1, 1):
        m.box((4 + s * 1.45, 0.28, 2.0), (2.82, 0.16, 4.0), "steel", 0.04)
        for k in range(6):
            m.box((4 + s * 1.45, 0.18, 0.4 + k * 0.66), (2.6, 0.05, 0.09), "gunmetal", 0.01)
        m.box((4 + s * 0.2, 0.14, 2.0), (0.12, 0.08, 3.8), "bronze", 0.02)
    for k in range(20):
        a = k * math.tau / 20
        m.box((4 + math.cos(a) * 1.15, 0.12, 2.3 + math.sin(a) * 1.15), (0.36, 0.06, 0.13), "bronze", 0.02, turn=(0, -math.degrees(a) + 90, 0))
    m.box((4.0, 0.36, 4.55), (8.0, 0.7, 0.5), "marble_dark", 0.05)
    for x in (2.2, 4.0, 5.8):
        m.box((x, 0.0, 4.55), (0.3, 0.07, 0.14), "glass", 0)
    m.sign("hazard", (4.0, 0.12, 0.55), width=3.4, power=0.0, housing=None)
    # Somebody tried: a pry mark, a bent bar, a tally in chalk.
    m.rod((4.35, 0.0, 0.1), (3.9, 0.08, 1.5), 0.035, "rust", 6)
    for k in range(9):
        m.box((5.3 + k * 0.09 + (0.12 if k > 4 else 0), 0.16, 1.55), (0.025, 0.012, 0.24), "chalk", 0, turn=(0, 7, 0))
    return done(m)


def tower_core_head():
    """Over the core door, everything 5 m and up: a clock that stopped."""
    m = new("core_head", 52)
    m.box((4.0, 2.2, 7.2), (8.0, 3.6, 4.4), "clad", 0.06)
    m.box((4.0, 0.3, 5.15), (8.0, 0.55, 0.3), "marble", 0.04)
    m.box((4.0, 0.34, 9.4), (8.0, 0.5, 0.36), "marble_dark", 0.04)
    for k in range(5):
        x = 1.0 + k * 1.5
        m.box((x, 0.36, 7.3), (0.32, 0.1, 3.8), "clad_pale", 0.03)
    m.cyl((4.0, 0.25, 7.3), 1.45, 0.2, "bronze", "y", 24)
    m.cyl((4.0, 0.13, 7.3), 1.22, 0.06, "clad_pale", "y", 24)
    for k in range(12):
        a = k * math.tau / 12
        m.box((4 + math.sin(a) * 1.0, 0.08, 7.3 + math.cos(a) * 1.0), (0.07, 0.02, 0.24), "black", 0, turn=(0, math.degrees(a), 0))
    m.box((3.72, 0.06, 7.3), (0.66, 0.02, 0.1), "black", 0)
    m.box((4.0, 0.05, 7.78), (0.07, 0.02, 0.96), "black", 0)
    m.box((4.0, 2.3, 11.55), (7.8, 3.4, 4.3), "clad_dark", 0.06)
    for k in range(5):
        x = 1.0 + k * 1.5
        m.box((x, 0.58, 11.5), (0.9, 0.08, 3.0), "black", 0)
        m.box((x, 0.53, 11.5), (0.07, 0.04, 3.0), "bronze", 0)
        m.box((x, 0.53, 11.9), (0.9, 0.04, 0.07), "bronze", 0)
    m.box((4.0, 0.6, 13.62), (8.0, 0.9, 0.36), "marble", 0.04)
    return done(m)


def tower_fountain():
    m = new("fountain", 54)
    r = m.rng
    c = 4.0
    m.lathe((c, c, 0), [(3.9, 0), (3.9, 0.1), (3.6, 0.1)], "marble_dark", 24)
    m.cyl((c, c, 0.12), 3.4, 0.06, "marble_dark", sides=24)
    for i in range(16):
        a = (i + 0.5) * 22.5
        broken = i in (2, 3, 11)
        m.push((c, c, 0), a)
        h = 0.3 if broken else 0.72
        m.box((3.55, 0, h / 2 + 0.08), (0.42, 1.4, h), "marble", 0.05)
        if not broken:
            m.box((3.55, 0, 0.86), (0.62, 1.46, 0.14), "marble_vein", 0.04)
        m.pop()
    m.lathe((c, c, 0.14), [(1.5, 0), (1.35, 0.2), (0.9, 0.35), (0.7, 0.85), (1.0, 1.0), (2.2, 1.2), (2.35, 1.36), (2.1, 1.4), (0.5, 1.28)],
            "marble_vein", 20)
    m.lathe((c, c, 1.4), [(0.5, 0), (0.42, 0.9), (0.6, 1.05), (1.15, 1.25), (1.22, 1.36), (1.0, 1.38), (0.25, 1.3)], "marble", 18)
    m.lathe((c, c, 2.7), [(0.26, 0), (0.18, 0.6), (0.3, 0.75), (0.12, 1.0), (0.05, 1.5), (0.0, 1.52)], "bronze", 12)
    # Coins nobody has been desperate enough for.
    for _ in range(46):
        a, d = r.uniform(0, math.tau), r.uniform(1.75, 3.2)
        m.cyl((c + math.cos(a) * d, c + math.sin(a) * d, 0.158), 0.06, 0.012, r.choice(["brass", "brass", "copper", "galv"]), sides=8)
    for _ in range(22):
        a, d = r.uniform(0, math.tau), r.uniform(1.8, 3.3)
        m.ball((c + math.cos(a) * d, c + math.sin(a) * d, 0.16), r.uniform(0.12, 0.34), "moss", 7, 3, 0.35)
    for _ in range(7):
        a, d, s = r.uniform(0.6, 2.4), r.uniform(2.0, 3.1), r.uniform(0.2, 0.45)
        m.box((c + math.cos(a) * d, c + math.sin(a) * d, 0.15 + s * 0.2), (s * 1.6, s, s * 0.45), "marble", 0.03,
              turn=(r.uniform(-15, 15), r.uniform(-15, 15), r.uniform(0, 90)))
    # A weed tree that found the drain.
    m.pipe([(c + 2.6, c - 1.6, 0.1), (c + 2.7, c - 1.7, 0.9), (c + 2.5, c - 1.9, 1.5)], 0.06, "root", 5)
    for _ in range(12):
        m.ball((c + 2.5 + r.uniform(-.4, .4), c - 1.9 + r.uniform(-.4, .4), 1.55 + r.uniform(-.25, .4)), r.uniform(0.15, 0.3),
               r.choice(["leaf", "moss", "leaf"]), 7, 4)
    return done(m)


def _hall_light(name, halo, pool, energy, wavers):
    """A concourse standard running on whatever is left: amber, the emergency circuit."""
    m = new(name, 56)
    m.cyl((0.5, 0.5, 0.08), 0.16, 0.16, "marble_dark", sides=12)
    m.cyl((0.5, 0.5, 2.2), 0.055, 4.4, "bronze", sides=8)
    for z in (1.0, 3.6):
        m.cyl((0.5, 0.5, z), 0.09, 0.07, "bronze", sides=8)
    m.box((0.5, 0.5, 4.42), (0.56, 0.08, 0.06), "bronze", 0.015)
    for s in (-1, 1):
        x = 0.5 + s * 0.26
        m.lathe((x, 0.5, 4.12), [(0.04, 0), (0.12, 0.08), (0.14, 0.22), (0.08, 0.32)], "glow:amber*3" if s > 0 else "glass", 10)
        m.cyl((x, 0.5, 4.46), 0.1, 0.05, "bronze", sides=10)
    m.halo((0.76, 0.35, 4.25), 1.3, "amber", halo)
    m.pool((0.5, 0.5, 0.0), 8.0, "sodium", pool)
    m.light((0.5, 0.5, 4.0), "warm", energy, 15.0, wavers)
    return done(m)


def tower_hall_light():
    return _hall_light("hall_light", 0.34, 0.14, 3.6, False)


def tower_hall_light_tired():
    """The same standard on a failing cell."""
    return _hall_light("hall_light_tired", 0.22, 0.08, 2.4, True)


def _barred(name, seed, sign):
    m = new(name, seed)
    for x in (0.08, 1.92):
        m.box((x, 0.5, 1.75), (0.2, 0.55, 3.5), "clad_pale", 0.04)
    m.box((1.0, 0.5, 3.55), (2.1, 0.6, 0.3), "marble_dark", 0.04)
    for k in range(10):
        m.cyl((0.27 + k * 0.162, 0.5, 1.75), 0.028, 3.3, "gunmetal", sides=6)
    for z in (0.5, 1.6, 2.8):
        m.box((1.0, 0.5, z), (1.66, 0.09, 0.11), "steel", 0.015)
    # A plank dropped through two brackets, and a chain for good measure.
    m.box((1.0, 0.36, 1.25), (2.0, 0.13, 0.22), "wood", 0.02, turn=(0, 6, 0))
    for x in (0.3, 1.7):
        m.box((x, 0.36, 1.25 + (1.0 - x) * 0.105), (0.14, 0.2, 0.34), "rust", 0.02)
    m.cable((0.45, 0.4, 1.95), (1.55, 0.4, 2.1), 0.45, 0.03, surface="galv", steps=10)
    m.box((1.0, 0.33, 1.55), (0.16, 0.1, 0.2), "brass", 0.03)
    m.box((1.0, 0.45, 2.45), (0.6, 0.03, 0.4), "paper", 0, turn=(0, -5, 0))
    for k, w in enumerate((0.44, 0.34)):
        m.box((1.0, 0.425, 2.53 - k * 0.14), (w, 0.008, 0.045), "paint_red" if k == 0 else "black", 0, turn=(0, -5, 0))
    m.box((1.0, 0.25, 3.3), (0.22, 0.08, 0.12), sign, 0.01)
    return done(m)


def cell_room_bar():
    return fitted(_barred("cell_door", 58, "pulse:amber*4"), depth=0.4)


def pump_hall_door():
    return fitted(_barred("pump_door", 60, "pulse:red*3"), depth=0.4)


# -- dressing: what makes it lived in --------------------------------------------------------------------------------
def footing_tarp():
    """A lean-to tarp over somebody's pile, on poles."""
    m = new("tarp", 70)
    r = m.rng
    for x, y, h in ((0.15, 0.2, 1.55), (2.85, 0.2, 1.55), (0.15, 1.75, 2.05), (2.85, 1.75, 2.05)):
        m.box((x, y, h / 2), (0.08, 0.08, h), "rust", 0.015)
    tarp(m, 0.05, 2.95, 0.1, 1.85, 1.55, 2.08, "tarp_blue", 0.18)
    for x in (0.7, 1.5):
        crate(m, x, 1.3, 0.0, 0.62, r.uniform(-12, 12))
    crate(m, 1.1, 1.3, 0.62, 0.5, 18)
    for k in range(4):
        m.box((2.3, 1.1, 0.06 + k * 0.1), (0.9, 1.1, 0.07), r.choice(["clad", "clad_pale", "corrugated_rust"]), 0.012,
              turn=r.uniform(-8, 8))
    jug(m, 0.5, 0.55, 0.0)
    jug(m, 0.85, 0.5, 0.0, "plastic_red")
    return done(m)


def footing_cladding_stack():
    m = new("cladding_stack", 71)
    r = m.rng
    for x in (0.35, 1.65):
        m.box((x, 0.5, 0.09), (0.18, 0.9, 0.18), "root", 0.02)
    for k in range(7):
        m.box((1.0 + r.uniform(-0.1, 0.1), 0.5 + r.uniform(-0.05, 0.05), 0.22 + k * 0.085), (1.75, 0.8, 0.07),
              r.choice(["clad", "clad_pale", "clad", "clad_dark", "corrugated_rust"]), 0.015, turn=r.uniform(-5, 5))
    for x in (0.55, 1.4):
        m.box((x, 0.5, 0.84), (0.06, 0.86, 0.03), "paint_orange", 0)
    for k in range(3):
        m.box((1.3 + k * 0.05, 0.5, 0.9), (0.2, 0.012, 0.012), "chalk", 0, turn=20 * k)
    return done(m)


def footing_water_butt():
    m = new("water_butt", 72)
    m.box((0.5, 0.55, 0.1), (0.7, 0.7, 0.2), "brick", 0.03)
    m.lathe((0.5, 0.55, 0.2), [(0.3, 0), (0.37, 0.15), (0.39, 0.5), (0.37, 0.85), (0.32, 0.98), (0.28, 0.96)], "plastic_blue", 14)
    for z in (0.45, 0.85):
        m.cyl((0.5, 0.55, z), 0.4, 0.05, "gunmetal", sides=14, cap=False)
    m.cyl((0.5, 0.55, 1.14), 0.3, 0.02, "glass", sides=14)
    # A gutter's end feeding it: a split pipe on a stick.
    m.pipe([(0.95, 0.95, 2.0), (0.62, 0.7, 1.55), (0.55, 0.62, 1.25)], 0.05, "galv", 6)
    m.box((0.95, 0.95, 1.0), (0.07, 0.07, 2.0), "rust", 0)
    m.lathe((0.88, 0.14, 0), [(0.09, 0), (0.12, 0.2), (0.11, 0.2)], "galv", 8)
    return done(m)


def footing_stool():
    m = new("stool", 73)
    m.cyl((0.5, 0.5, 0.45), 0.22, 0.07, "wood", sides=10)
    for k in range(3):
        a = k * math.tau / 3
        m.rod((0.5 + math.cos(a) * 0.14, 0.5 + math.sin(a) * 0.14, 0.43), (0.5 + math.cos(a) * 0.24, 0.5 + math.sin(a) * 0.24, 0), 0.028, "rust", 5)
    m.box((0.5, 0.5, 0.5), (0.3, 0.3, 0.05), "cloth_red", 0.03, turn=20)
    m.cyl((0.82, 0.3, 0.07), 0.07, 0.14, "clad_pale", sides=8)
    crate(m, 0.18, 0.78, 0.0, 0.34, 25)
    return done(m)


def footing_veg_bed():
    """Cut-down drums and a tyre with something growing: the first crop of anything."""
    m = new("veg_bed", 74)
    r = m.rng
    tyre(m, 0.42, 0.52, 0.0, 0.42, 0.26)
    m.cyl((0.42, 0.52, 0.18), 0.28, 0.12, "soil", sides=10)
    m.box((1.45, 0.5, 0.19), (0.95, 0.65, 0.38), "corrugated_rust", 0.03)
    m.box((1.45, 0.5, 0.39), (0.86, 0.56, 0.04), "soil", 0)
    for x, y, z in ((0.3, 0.45, 0.28), (0.55, 0.6, 0.28), (1.15, 0.38, 0.42), (1.4, 0.62, 0.42), (1.65, 0.4, 0.42), (1.8, 0.62, 0.42)):
        for k in range(3):
            m.ball((x + r.uniform(-.06, .06), y + r.uniform(-.06, .06), z + 0.06 * k), 0.12 - 0.02 * k,
                   r.choice(["leaf", "leaf", "leaf_dry"]), 6, 3, 0.9)
    for x in (1.2, 1.7):
        m.rod((x, 0.5, 0.4), (x, 0.5, 1.0), 0.012, "root", 4)
        m.ball((x, 0.47, 0.78), 0.05, "food", 6, 3)
    return done(m)


def footing_tyre_steps():
    m = new("tyre_steps", 75)
    for k in range(3):
        tyre(m, 0.34, 0.6, k * 0.22, 0.33)
    for k in range(2):
        tyre(m, 0.72, 0.4, k * 0.22, 0.3)
    tyre(m, 0.45, 0.22, 0.0, 0.34, 0.22, flat=False, turn=25)
    return done(m)


def footing_cable_run():
    """A cable along the ground, taped down where somebody trips."""
    m = new("cable_run", 76)
    r = m.rng
    for k, off in enumerate((0.0, 0.14)):
        pts = [(0.0, 0.45 + off, 0.035)]
        for i in range(1, 6):
            pts.append((i * 4 / 6 + r.uniform(-.1, .1), 0.45 + off + r.uniform(-0.1, 0.1), 0.035))
        pts.append((4.0, 0.45 + off, 0.035))
        m.pipe(pts, 0.032 - 0.006 * k, "rubber" if k == 0 else "copper", 4, joints=False)
    for x in (0.9, 2.7):
        m.box((x, 0.52, 0.045), (0.28, 0.42, 0.05), "paint_yellow" if x < 2 else "rust", 0.01, turn=r.uniform(-12, 12))
    return done(m)


def footing_chalk():
    """Chalk on the ground: a count, an arrow, a child's tower."""
    m = new("chalk", 77)
    z = 0.012

    def stroke(a, b, w=0.035):
        a, b = Vector((*a, z)), Vector((*b, z))
        d = b - a
        m.box((a + b) / 2, (d.length, w, 0.006), "chalk", 0, turn=math.degrees(math.atan2(d.y, d.x)))

    for k in range(4):
        stroke((0.2 + k * 0.14, 1.35), (0.24 + k * 0.14, 1.75))
    stroke((0.12, 1.45), (0.8, 1.68))
    for a, b in (((1.1, 0.25), (1.75, 0.25)), ((1.2, 0.25), (1.3, 0.85)), ((1.65, 0.25), (1.55, 0.85)), ((1.3, 0.85), (1.55, 0.85)),
                 ((1.35, 0.85), (1.42, 1.25)), ((1.5, 0.85), (1.42, 1.25))):
        stroke(a, b, 0.028)
    for x in (1.33, 1.47):
        stroke((x, 0.45), (x + 0.04, 0.45), 0.05)
    stroke((0.25, 0.3), (0.75, 0.75))
    stroke((0.75, 0.75), (0.52, 0.72))
    stroke((0.75, 0.75), (0.72, 0.52))
    return done(m)


def footing_scrap():
    """A sorted heap: what came home and has not yet become anything."""
    m = new("scrap", 78)
    r = m.rng
    for _ in range(26):
        x, y = r.uniform(0.4, 1.6), r.uniform(0.4, 1.6)
        h = max(0.0, 0.55 - ((x - 1) ** 2 + (y - 1) ** 2) * 0.7)
        kind = r.choice(["clad", "rust", "steel", "corrugated_rust", "galv", "gunmetal", "clad_dark"])
        if r.random() < 0.3:
            m.rod((x, y, h * 0.6), (x + r.uniform(-.45, .45), y + r.uniform(-.45, .45), h + r.uniform(0.05, 0.4)), 0.035, kind, 5)
        else:
            m.box((x, y, h * r.uniform(0.3, 1.0) + 0.08), (r.uniform(0.25, 0.7), r.uniform(0.15, 0.45), 0.08), kind, 0.015,
                  turn=(r.uniform(-30, 30), r.uniform(-30, 30), r.uniform(0, 180)))
    tyre(m, 1.55, 0.45, 0.0, 0.3, 0.2)
    return done(m)


def footing_table():
    """Where the diners eat: a cable drum and what is left on it."""
    m = new("table", 79)
    m.cyl((1.0, 0.5, 0.08), 0.45, 0.1, "wood", sides=16)
    m.cyl((1.0, 0.5, 0.8), 0.55, 0.1, "wood", sides=16)
    m.cyl((1.0, 0.5, 0.44), 0.18, 0.64, "root", sides=10)
    for x, y, k in ((0.8, 0.35, "plastic_red"), (1.25, 0.6, "clad_pale"), (0.95, 0.72, "plastic_blue")):
        m.lathe((x, y, 0.86), [(0.06, 0), (0.12, 0.08), (0.1, 0.08)], k, 8)
    m.cyl((1.15, 0.32, 0.93), 0.05, 0.14, "galv", sides=8)
    for x, y in ((0.2, 0.3), (1.8, 0.7)):
        crate(m, x, y, 0.0, 0.34, 15)
    m.box((1.0, 0.5, 0.87), (0.09, 0.09, 0.02), "gunmetal", 0)
    m.box((1.0, 0.5, 0.95), (0.06, 0.06, 0.13), "glow:amber*4", 0)
    m.halo((1.0, 0.45, 0.97), 0.55, "amber", 0.3)
    return done(m)


def footing_lantern_line():
    """A string of jar lanterns on two poles: put up when there is supper and power to spare."""
    m = new("lantern_line", 80)
    for x in (0.5, 4.5):
        m.box((x, 0.5, 1.4), (0.09, 0.09, 2.8), "rust", 0.015)
        tyre(m, x, 0.5, 0, 0.26, 0.16)
    town.string_lights(m, (0.5, 0.5, 2.75), (4.5, 0.5, 2.75), 6, 0.4, ["amber", "warm", "amber"])
    m.pool((2.5, 0.5, 0.0), 4.4, "sodium", 0.12, 2.4)
    return done(m)


def footing_tap():
    """The standpipe by the washing: queue here, one can each."""
    m = new("tap", 81)
    m.box((1.0, 0.5, 0.06), (1.8, 0.9, 0.12), "concrete_dark", 0.03)
    m.pipe([(0.35, 0.7, 0.0), (0.35, 0.7, 1.15), (0.35, 0.42, 1.15), (0.35, 0.42, 1.0)], 0.05, "galv", 8)
    m.cyl((0.35, 0.7, 1.24), 0.1, 0.03, "paint_red", sides=8)
    m.lathe((0.38, 0.42, 0.12), [(0.17, 0), (0.22, 0.28), (0.2, 0.28)], "galv", 10)
    m.cyl((0.38, 0.42, 0.34), 0.19, 0.02, "glass", sides=10)
    for x, y, k in ((1.0, 0.55, "plastic_blue"), (1.35, 0.4, "plastic_yellow"), (1.65, 0.62, "plastic_blue")):
        jug(m, x, y, 0.12, k)
    return done(m)


def footing_sign():
    """Concord's welcome board on two posts, upside down, with the town's own answer chalked under it."""
    m = new("sign", 82)
    for x in (0.35, 2.65):
        m.box((x, 0.55, 0.75), (0.1, 0.1, 1.5), "rust", 0.015)
        m.box((x, 0.55, 0.08), (0.34, 0.34, 0.16), "concrete_dark", 0.03)
    concord(m, (1.5, 0.48, 1.45), 2.7, True, "teal", 4)
    m.box((1.5, 0.37, 0.7), (1.5, 0.04, 0.34), "wood", 0.01, turn=(0, -5, 0))
    for k in range(7):
        m.box((0.95 + k * 0.18, 0.34, 0.7 + (k - 3) * 0.015), (0.11, 0.008, 0.15), "chalk", 0, turn=(0, -5, 0))
    return done(m)


def tower_floor_inlay():
    """Marble let into the concourse floor, so each way through it can be told from the next."""
    m = new("floor_inlay", 83)
    r = m.rng
    m.grime = 0.0
    m.ao = False
    for i in range(4):
        for j in range(4):
            m.box((0.5 + i, 0.5 + j, 0.008), (0.98, 0.98, 0.012), "marble" if (i + j) % 2 == 0 else "marble_dark", 0)
    for _ in range(5):
        m.box((r.uniform(0.6, 3.4), r.uniform(0.6, 3.4), 0.016), (r.uniform(0.4, 1.1), 0.018, 0.004), "black", 0, turn=r.uniform(0, 180))
    return done(m)


def tower_floor_band():
    """A bronze-edged runner, 4 long: the ways Concord wanted you to walk."""
    m = new("floor_band", 84)
    m.grime = 0.0
    m.ao = False
    for i in range(4):
        m.box((0.5 + i, 0.5, 0.012), (0.98, 0.94, 0.014), "marble_vein" if i % 2 else "marble", 0)
    for y in (0.04, 0.96):
        m.box((2.0, y, 0.024), (4.0, 0.07, 0.012), "bronze", 0)
    return done(m)


def tower_moss():
    """Moss, roots and fallen ceiling, flat enough to walk over."""
    m = new("moss", 85)
    r = m.rng
    for _ in range(26):
        x, y = 1.0 + r.gauss(0, 0.45), 1.0 + r.gauss(0, 0.45)
        m.ball((max(0.1, min(1.9, x)), max(0.1, min(1.9, y)), 0.0), r.uniform(0.1, 0.32), "moss", 7, 3, 0.18)
    for _ in range(3):
        pts = [(r.uniform(0, 0.3), r.uniform(0.3, 1.7), 0.03)]
        while pts[-1][0] < 1.6:
            pts.append((pts[-1][0] + r.uniform(0.25, 0.5), max(0.1, min(1.9, pts[-1][1] + r.uniform(-.35, .35))), 0.035))
        m.pipe(pts, 0.035, "root", 4, joints=False)
    for _ in range(5):
        m.ball((r.uniform(0.3, 1.7), r.uniform(0.3, 1.7), 0.08), r.uniform(0.07, 0.13), "leaf", 6, 3, 0.8)
    for _ in range(5):
        m.box((r.uniform(0.2, 1.8), r.uniform(0.2, 1.8), 0.035), (r.uniform(0.12, 0.35), r.uniform(0.1, 0.25), 0.05),
              r.choice(["marble", "clad_pale", "concrete"]), 0.01, turn=r.uniform(0, 180))
    return done(m)


def tower_debris():
    """A ceiling's worth of panels that came down."""
    m = new("debris", 86)
    r = m.rng
    for _ in range(14):
        x, y = r.uniform(0.6, 1.4), r.uniform(0.6, 1.4)
        m.box((x, y, r.uniform(0.08, 0.6) * max(0.2, 1.0 - ((x - 1) ** 2 + (y - 1) ** 2))), (r.uniform(0.5, 1.0), r.uniform(0.3, 0.7), 0.09),
              r.choice(["clad", "clad_pale", "marble", "concrete"]), 0.02,
              turn=(r.uniform(-32, 32), r.uniform(-32, 32), r.uniform(0, 180)))
    for _ in range(6):
        a, b = (r.uniform(0.4, 1.6), r.uniform(0.4, 1.6), 0.1), (r.uniform(0.2, 1.8), r.uniform(0.2, 1.8), r.uniform(0.5, 1.2))
        m.rod(a, b, 0.02, "rust", 4)
    for _ in range(9):
        m.ball((r.uniform(0.25, 1.75), r.uniform(0.25, 1.75), 0.03), r.uniform(0.1, 0.22), "moss", 6, 3, 0.4)
    return done(m)


def tower_bench():
    """A bench for shoppers, still waiting with them."""
    m = new("bench", 87)
    for x in (0.25, 1.5, 2.75):
        m.box((x, 0.55, 0.22), (0.18, 0.6, 0.44), "marble_dark", 0.03)
    for y in (0.34, 0.54, 0.74):
        m.box((1.5, y, 0.47), (2.9, 0.16, 0.06), "wood", 0.015)
    m.box((1.0, 0.86, 0.78), (1.9, 0.07, 0.34), "wood", 0.015, turn=(-9, 0, 0))
    m.box((1.5, 0.84, 0.6), (0.06, 0.08, 0.5), "bronze", 0)
    m.box((2.35, 0.5, 0.55), (0.4, 0.3, 0.1), "cloth_red", 0.04, turn=14)
    m.box((2.4, 0.2, 0.14), (0.36, 0.22, 0.28), "cloth_cream", 0.03, turn=-20)
    return done(m)


def tower_planter():
    m = new("planter", 88)
    r = m.rng
    m.box((1.0, 1.0, 0.3), (1.9, 1.9, 0.6), "marble", 0.1)
    m.box((1.0, 1.0, 0.62), (1.6, 1.6, 0.06), "soil", 0)
    m.pipe([(1.0, 1.0, 0.6), (1.1, 0.95, 1.7), (0.85, 1.05, 2.4)], 0.07, "root", 6)
    for a, b in (((1.07, 0.97, 1.4), (1.6, 0.7, 2.1)), ((1.05, 0.98, 1.8), (0.5, 1.4, 2.5)), ((0.95, 1.0, 2.1), (1.3, 1.4, 2.9))):
        m.rod(a, b, 0.035, "root", 4, top=0.01)
    for _ in range(14):
        m.ball((r.uniform(0.4, 1.6), r.uniform(0.4, 1.6), 0.66), r.uniform(0.1, 0.24), r.choice(["moss", "leaf_dry", "moss"]), 6, 3, 0.6)
    for _ in range(5):
        x, y = r.uniform(0.2, 1.8), 0.05
        m.pipe([(x, y + 0.1, 0.62), (x + 0.05, y - 0.02, 0.4), (x + r.uniform(-.2, .2), y - 0.04, 0.05)], 0.025, "moss", 4, joints=False)
    return done(m)


# -- what the south yards are seen by, and what the last stage brings -----------------------------------------------
def footing_moonlight():
    """Cloud-light falling in a yard: pale stones that catch it, and a weak cold fill high over them."""
    m = new("moonlight", 90)
    r = m.rng
    for _ in range(9):
        m.box((r.uniform(0.1, 0.9), r.uniform(0.1, 0.9), 0.025), (r.uniform(0.08, 0.2), r.uniform(0.08, 0.16), 0.05),
              "chalk", 0.02, turn=r.uniform(0, 180))
    m.light((0.5, 0.5, 6.0), "white", 0.85, 13.0)
    return done(m)


def footing_stones():
    """A footpath of cladding offcuts, pale enough to find in the dark."""
    m = new("stones", 91)
    r = m.rng
    for k in range(6):
        m.box((0.5 + r.uniform(-0.1, 0.1), 0.3 + k * 0.67, 0.03), (r.uniform(0.6, 0.78), r.uniform(0.46, 0.56), 0.05),
              "chalk" if k % 3 == 1 else "clad_pale", 0.02, turn=r.uniform(-9, 9))
    return done(m)


def footing_embers():
    """A drum cut down low, last night's fire still in it."""
    m = new("embers", 92)
    r = m.rng
    m.cyl((0.5, 0.5, 0.2), 0.36, 0.4, "rust", sides=12, cap=False)
    m.cyl((0.5, 0.5, 0.33), 0.33, 0.04, "black", sides=12)
    for _ in range(12):
        m.box((0.5 + r.uniform(-0.2, 0.2), 0.5 + r.uniform(-0.2, 0.2), 0.37), (0.09, 0.07, 0.05),
              "glow:red*%.1f" % r.uniform(1.5, 3.5), 0, turn=r.uniform(0, 180))
    m.halo((0.5, 0.3, 0.55), 0.9, "sodium", 0.18)
    m.pool((0.5, 0.5, 0.0), 2.6, "sodium", 0.13)
    m.light((0.5, 0.5, 0.9), "sodium", 1.1, 5.5)
    return done(m)


def footing_hand_lamp():
    """One lantern on a stick, on its last cell."""
    m = new("hand_lamp", 93)
    tyre(m, 0.5, 0.5, 0.0, 0.3, 0.18)
    m.rod((0.5, 0.5, 0.1), (0.5, 0.5, 1.75), 0.04, "rust", 6)
    m.rod((0.5, 0.5, 1.72), (0.5, 0.24, 1.72), 0.025, "rust", 4)
    m.cyl((0.5, 0.22, 1.52), 0.09, 0.2, "glow:amber*2.5", sides=8)
    for z in (1.4, 1.65):
        m.cyl((0.5, 0.22, z), 0.11, 0.04, "gunmetal", sides=8)
    m.halo((0.5, 0.1, 1.52), 0.8, "amber", 0.2)
    m.pool((0.5, 0.3, 0.0), 2.8, "sodium", 0.1)
    m.light((0.5, 0.2, 1.6), "amber", 0.9, 6.0, True)
    return done(m)


def footing_festoon():
    """Ten metres of jar lanterns and Concord bunting over a road: power to spare, at last."""
    m = new("festoon", 94)
    for x in (0.5, 9.5):
        m.box((x, 0.5, 2.25), (0.12, 0.12, 4.5), "rust", 0.02)
        tyre(m, x, 0.5, 0, 0.3, 0.18)
    town.string_lights(m, (0.5, 0.5, 4.45), (9.5, 0.5, 4.45), 11, 0.5, ["amber", "warm", "amber"])
    town.washing(m, (0.5, 0.56, 4.15), (9.5, 0.56, 4.15), sag=0.45, h=0.38)
    for x in (3.0, 7.0):
        m.pool((x, 0.5, 0.0), 4.2, "sodium", 0.11)
    m.light((5.0, 0.5, 3.6), "warm", 1.4, 9.0)
    return done(m)


def footing_stall():
    """Somebody has enough to sell: greens off the beds and water by the can, under a new stripe."""
    m = new("stall", 95)
    r = m.rng
    m.box((1.5, 1.05, 0.5), (2.6, 0.8, 0.9), "wood", 0.04)
    m.box((1.5, 1.0, 0.98), (2.8, 0.95, 0.07), "clad_pale", 0.02)
    for x in (0.15, 2.85):
        m.box((x, 1.55, 1.3), (0.1, 0.1, 2.6), "rust", 0.015)
    m.push((0, 1.55, 0))
    town.awning(m, 1.5, 2.6, 2.9, 1.3, ("cloth_cream", "tarp_green"), 0.35, False)
    m.pop()
    for k in range(14):
        m.ball((0.45 + (k % 7) * 0.2 + r.uniform(-0.04, 0.04), 0.78 + (k // 7) * 0.24, 1.08), r.uniform(0.07, 0.1),
               ["leaf", "leaf", "paint_red", "paint_yellow"][k % 4], 6, 3, 0.8)
    for k, kind in enumerate(("plastic_blue", "plastic_yellow", "plastic_blue")):
        jug(m, 2.05 + k * 0.28, 1.05, 1.02, kind)
    m.box((1.5, 0.63, 0.55), (1.2, 0.03, 0.34), "paper", 0, turn=(0, 3, 0))
    for k, w in enumerate((0.9, 0.7)):
        m.box((1.5, 0.61, 0.62 - k * 0.12), (w, 0.008, 0.045), "black", 0)
    m.box((0.3, 0.9, 1.15), (0.13, 0.13, 0.24), "glow:amber*4", 0)
    m.halo((0.3, 0.72, 1.18), 0.8, "amber", 0.3)
    m.pool((1.5, 0.4, 0.0), 3.6, "sodium", 0.14)
    return done(m)


BUILDERS = (
    footing_fence, footing_fence_b, footing_post, footing_gate_pier, footing_reeve_house, footing_reeve_house_dark,
    footing_shack, footing_shack_dark, footing_works, footing_board, footing_bank, footing_fire, footing_kitchen,
    footing_lamp_dark, footing_lamp_lit, footing_lamp_weak, footing_lamp_tired, footing_tank_stand, footing_tank, footing_washing,
    causeway_wreck, causeway_wreck_spent, gate_wreck, gate_wreck_spent, tower_delivery_cart, tower_delivery_cart_spent,
    wire_shutter, wire_shutter_spent, cell_rack, cell_rack_spent, pump_scrap, pump_scrap_spent,
    tower_wall_8, tower_wall_8x6, tower_wall_4x6, tower_inner_wall, tower_column, tower_core_door, tower_core_head,
    tower_fountain, tower_hall_light, tower_hall_light_tired, cell_room_bar, pump_hall_door,
    footing_tarp, footing_cladding_stack, footing_water_butt, footing_stool, footing_veg_bed, footing_tyre_steps,
    footing_cable_run, footing_chalk, footing_moonlight, footing_stones, footing_embers, footing_hand_lamp, footing_festoon, footing_stall, footing_scrap, footing_table, footing_lantern_line, footing_tap, footing_sign,
    tower_floor_inlay, tower_floor_band, tower_moss, tower_debris, tower_bench, tower_planter)

if __name__ == "__main__":
    nk.run("footing", {f.__name__: f for f in BUILDERS})
