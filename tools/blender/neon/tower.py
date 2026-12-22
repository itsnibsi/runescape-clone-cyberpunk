"""Tower kit: the Dead Tower of Concord, the causeway to its gate and the skyline round the town. See nk.py.

The tower's own models (`tower_front`, `tower_far`, `tower_band_N`, `tower_beacon`) share one frame of reference: the
origin is the middle of the front edge at ground level (x -38..38, y 0..56, up to 230), not a corner tile.
The causeway pieces keep the kit's usual origin; the far skyline pieces stand on the middle of their base.
"""

import math
import os
import sys

from mathutils import Vector

sys.path.insert(0, os.path.dirname(__file__))
import nk  # noqa: E402

# (foot, top, half width, front face, back face) of each step of the ziggurat.
TIERS = [(0, 30, 33.0, 4.0, 54.0),
         (30, 68, 31.0, 7.0, 51.0),
         (68, 106, 27.0, 11.0, 48.0),
         (106, 140, 22.0, 15.0, 45.0),
         (140, 168, 17.0, 19.0, 42.0),
         (168, 190, 12.0, 22.0, 39.0)]
SLOT = 3.0          # half width of the slot up the middle
SLOT_DEEP = 4.5
CELL_W, CELL_H = 2.2, 3.0


class Big(nk.Model):
    """A model far bigger than the kit's usual: ambient occlusion only on the small faces, where rays can mean anything."""

    def _occlude(self):
        part = self.parts.get("nk_main")
        if not part:
            return
        for i, face in enumerate(part["f"]):
            points = [part["v"][k] for k in face]
            if max((a - b).length for a in points for b in points) > 5.0:
                part["ao"][i] = False
        super()._occlude()

    def slab(self, x0, x1, y0, y1, z0, z1, surface):
        """A plain box by its two corners."""
        return self.box(((x0 + x1) / 2, (y0 + y1) / 2, (z0 + z1) / 2), (x1 - x0, y1 - y0, z1 - z0), surface, 0)


# -- the tower's windows ----------------------------------------------------------------------------------------------

def fields(index):
    """The window fields of tier `index`: (facing, along0, along1, z0, z1, plane). `plane` is the wall's y or x, `along`
    runs across the face. Every width and height is a whole number of cells, so grids, dead glass and bands agree."""
    z0, z1, hw, front, back = TIERS[index]
    out = []
    if index == 0:
        # The plinth: only the upper storeys over the shopfronts and vents have glass.
        spans = [(19.6, 30.6, 20.4, 26.4)]
    else:
        mid = round((SLOT + hw) / 2 + 0.3, 1)
        spans = []
        for a, b in ((SLOT + 1.7, mid - 0.8), (mid + 0.8, hw - 1.5)):
            n = max(int((b - a) / CELL_W), 1)
            pad = (b - a - n * CELL_W) / 2
            rows = int((z1 - z0 - 6.0) / CELL_H)
            foot = z0 + 2.6
            spans.append((a + pad, b - pad, foot, foot + rows * CELL_H))
    for a, b, za, zb in spans:
        out.append(("-y", a, b, za, zb, front))
        out.append(("-y", -b, -a, za, zb, front))
    # The sides: two fields between three fins.
    deep = back - front
    if index:
        rows = int((z1 - z0 - 6.0) / CELL_H)
        foot = z0 + 2.6
        for a, b in ((front + 2.0, front + deep / 2 - 1.2), (front + deep / 2 + 1.2, back - 2.0)):
            n = max(int((b - a) / CELL_W), 1)
            pad = (b - a - n * CELL_W) / 2
            out.append(("+x", a + pad, b - pad, foot, foot + rows * CELL_H, hw))
            out.append(("-x", a + pad, b - pad, foot, foot + rows * CELL_H, -hw))
    return out


def glass(m, facing, a, b, z0, z1, plane, out, lit):
    """One field of rooms, `out` metres proud of the wall."""
    cells = (max(round((b - a) / CELL_W), 1), max(round((z1 - z0) / CELL_H), 1))
    mid, high = (a + b) / 2, (z0 + z1) / 2
    centre = {"-y": (mid, plane - out, high), "+x": (plane + out, mid, high), "-x": (plane - out, mid, high)}[facing]
    m.window(centre, b - a, z1 - z0, facing, cells, "warm", None, lit)


def face_box(m, facing, plane, a, b, z0, z1, out, surface, thick=0.0):
    """A box stuck on a wall: from `a` to `b` across the face, `out` metres proud (and reaching a little into it)."""
    depth = thick or out + 0.05
    if facing == "-y":
        m.slab(a, b, plane - out, plane - out + depth, z0, z1, surface)
    elif facing == "+x":
        m.slab(plane + out - depth, plane + out, a, b, z0, z1, surface)
    else:
        m.slab(plane - out, plane - out + depth, a, b, z0, z1, surface)


def face_quad(m, facing, plane, a, b, z0, z1, out, surface):
    if facing == "-y":
        y = plane - out
        m.quad((a, y, z0), (b, y, z0), (b, y, z1), (a, y, z1), surface)
    elif facing == "+x":
        x = plane + out
        m.quad((x, a, z0), (x, b, z0), (x, b, z1), (x, a, z1), surface)
    else:
        x = plane - out
        m.quad((x, b, z0), (x, a, z0), (x, a, z1), (x, b, z1), surface)


def grid(m, index, facing, a, b, z0, z1, plane):
    """The bones over a window field: a ledge every storey or two, thin mullions, and the damage: holes, patches."""
    rng = m.rng
    rows = round((z1 - z0) / CELL_H)
    cols = round((b - a) / CELL_W)
    for r in range(rows + 1):
        z = z0 + r * CELL_H
        heavy = r % 4 == 0
        if heavy:
            face_box(m, facing, plane, a - 0.35, b + 0.35, z - 0.32, z + 0.32, 0.85, "concrete")
        else:
            face_box(m, facing, plane, a, b, z - 0.11, z + 0.11, 0.55, "concrete_dark")
    for c in range(cols + 1):
        x = a + c * (b - a) / cols
        if c % 2 == 0:
            face_box(m, facing, plane, x - 0.17, x + 0.17, z0, z1, 0.70, "concrete_dark")
        else:
            face_quad(m, facing, plane, x - 0.05, x + 0.05, z0, z1, 0.50, "gunmetal")
    # Damage: a few rooms blown out, a few plated over.
    for _ in range(max(rows * cols // 18, 1)):
        c, r = rng.randrange(cols), rng.randrange(rows)
        wide = 1 if rng.random() < 0.7 else min(2, cols - c)
        x, z = a + c * (b - a) / cols, z0 + r * CELL_H
        surface = rng.choice(["black", "black", "black", "corrugated_rust", "panels", "rust", "tarp_blue" if index < 3 else "rust"])
        face_quad(m, facing, plane, x + 0.06, x + wide * (b - a) / cols - 0.06, z + rng.uniform(0.1, 0.4),
                  z + CELL_H - rng.uniform(0.1, 0.5), 0.40, surface)


# -- the massing --------------------------------------------------------------------------------------------------------

def massing(m, far=False):
    """The shape of the thing, shared by the near tower and the one on the horizon."""
    # The plinth: two flanks, the wall over the gate, and the dark behind it.
    for s in (-1, 1):
        m.slab(*sorted((s * 4.0, s * 33.0)), 4.0, 54.0, 0, 30, "panels_dark")
    m.slab(-4.0, 4.0, 4.0, 54.0, 9.0, 30, "panels_dark")
    m.slab(-4.0, 4.0, 14.0, 54.0, 0, 9.0, "black")
    for z0, z1, hw, front, back in TIERS[1:]:
        for s in (-1, 1):
            m.slab(*sorted((s * SLOT, s * hw)), front, back, z0, z1, "panels_dark")
        m.slab(-SLOT, SLOT, front + SLOT_DEEP, back, z0, z1, "black")
    for i, (z0, z1, hw, front, back) in enumerate(TIERS):
        # A heavy cornice on every step, broken at the slot.
        for s in (-1, 1):
            m.slab(*sorted((s * (SLOT if i else 0.0), s * (hw + 1.1))), front - 1.1, back + 1.1, z1 - 1.4, z1 + 0.5, "concrete_dark")
            if not far:
                m.slab(*sorted((s * (SLOT if i else 0.0), s * (hw + 1.6))), front - 1.6, back + 1.6, z1 + 0.5, z1 + 1.0, "concrete")
        # Red lamps at the corners of the steps.
        for s in (-1, 1):
            if i:
                m.box((s * (hw + 0.6), front - 0.9, z1 + 1.7), (1.1, 1.1, 1.2), "pulse:red*7", 0)
                if not far:
                    m.slab(s * (hw + 0.6) - 0.3, s * (hw + 0.6) + 0.3, front - 1.2, front - 0.6, z1 + 0.4, z1 + 1.1, "gunmetal")

    # The great buttresses: the outer pair ends in blades that stand clear of the second step.
    for s in (-1, 1):
        outer = [(0.6, 0), (13, 0), (13, 90), (10.5, 68), (4.5, 30), (0.6, 21)]
        m.prism(outer, 5.0, "concrete_dark", (s * 35.5 - 2.5, 0, 0), axis="x")
        side = [(2.5, 0), (48, 0), (48, 14), (30, 30), (12, 30), (2.5, 16)]
        m.prism(side, 1.6, "concrete_dark", (s * 36.4 - 0.8, 0, 0), axis="x")
        inner = [(0.4, 0), (8, 0), (8, 62), (6.4, 50), (2.2, 29), (0.4, 24)]
        m.prism(inner, 3.0, "concrete_dark", (s * 17.0 - 1.5, 0, 0), axis="x")
        if not far:
            # A raised spine down the face of each.
            spine = [(0.25, 0), (0.7, 0), (0.7, 20), (4.8, 30), (10.8, 68), (13.0, 87), (10.3, 68.5), (4.1, 30.5), (0.25, 21.5)]
            m.prism(spine, 1.2, "concrete", (s * 35.5 - 0.6, 0, 0), axis="x")
            spine = [(0.05, 0), (0.5, 0), (0.5, 23.5), (2.6, 29), (6.8, 50), (8.0, 61), (6.0, 50.5), (2.0, 29.5), (0.05, 24.2)]
            m.prism(spine, 0.8, "concrete", (s * 17.0 - 0.4, 0, 0), axis="x")
        # Flying struts from the blades and the upper shoulders.
        for z0, z1, hw, front, back in TIERS[2:5]:
            blade = [(front - 2.6, z0 - 8), (front + 0.5, z0 - 8), (front + 0.5, z0 + 17), (front - 0.6, z0 + 9)]
            m.prism(blade, 2.4, "concrete_dark", (s * (hw - 0.3) - 1.2, 0, 0), axis="x")
            face_box(m, "-y", front, *sorted((s * (SLOT + 0.1), s * (SLOT + 1.5))), z0, z1 + 3.5, 1.5, "concrete_dark")
        z0, z1, hw, front, back = TIERS[1]
        face_box(m, "-y", front, *sorted((s * (SLOT + 0.1), s * (SLOT + 1.5))), z0, z1 + 4.0, 1.5, "concrete_dark")
        # Fins down the sides.
        for z0, z1, hw, front, back in TIERS[1:]:
            for y in (front + 0.9, back - 0.9) if far else (front + 0.9, (front + back) / 2, back - 0.9):
                m.slab(*sorted((s * hw, s * (hw + 1.2))), y - 0.8, y + 0.8, z0, z1 + 2.5, "concrete_dark")

    # A second and third pair of blades higher up, so the outline keeps breaking into points.
    for s in (-1, 1):
        for index, rise, out in ((2, 24, 5.0), (4, 22, 4.0)):
            z0, z1, hw, front, back = TIERS[index]
            blade = [(s * (hw - 0.5), z1 - 26), (s * (hw + out * 0.55), z1 - 14), (s * (hw + out), z1 + rise - 8), (s * (hw + out - 0.3), z1 + rise), (s * (hw - 0.5), z1 + 1)]
            m.prism(blade[::s], 3.0, "concrete_dark", (0, front + 3.0, 0), axis="y")

    # The crown: a deck, two horns and the mast between them.
    for s in (-1, 1):
        x = s * 6.8
        outline = [(x - s * 2.6, 190), (x + s * 3.4, 190), (x + s * 2.6, 204), (x + s * 3.6, 207), (x + s * 1.8, 212),
                   (x + s * 0.9, 232), (x - s * 0.6, 210), (x - s * 2.2, 205)]
        m.prism(outline[::s], 3.6, "concrete_dark", (0, 27, 0), axis="y")
        m.prism([(x - 0.5, 192), (x + 0.5, 192), (x + 0.3 + s * 0.6, 226), (x - 0.3 + s * 0.6, 226)], 0.5, "concrete", (0, 26.5, 0), axis="y")
        for k, z in enumerate((195, 201)):
            m.box((x + s * 3.6, 29, z), (2.6, 0.6, 0.9), "concrete", 0, turn=(0, -s * 30, 0))
        m.box((x + s * 0.9, 29, 232.2), (1.2, 1.2, 1.2), "pulse:red*7", 0)
        m.slab(*sorted((s * 2.5, s * 5.0)), 25, 33, 190, 196, "panels_dark")
    m.rod((0, 29, 190), (0, 29, 214), 1.1, "gunmetal", 6, top=0.7)
    m.rod((0, 29, 214), (0, 29, 230), 0.55, "gunmetal", 6, top=0.2)
    for z, w in () if far else ((203, 7.0), (212, 5.0), (220, 3.0)):
        m.slab(-w / 2, w / 2, 28.8, 29.2, z, z + 0.45, "gunmetal")
        for s in (-1, 1):
            m.rod((s * w / 2, 29, z), (s * w / 2, 29, z + 2.4), 0.16, "gunmetal", 4)
    m.box((0, 29, 230.3), (0.9, 0.9, 0.9), "pulse:red*7", 0)

    # The lift rail up the slot, stepping back with each tier, and the car that never arrived.
    for i, (z0, z1, hw, front, back) in enumerate(TIERS):
        y = front + 2.0 if i else 13.0
        for s in (-1, 1):
            m.slab(s * 1.5 - 0.22, s * 1.5 + 0.22, y - 0.25, y + 0.25, z0 if i else 9.0, z1 + 1.0, "steel")
        if not far:
            z = z0 + 3.0
            while z < z1 - 1:
                if m.rng.random() < 0.85:
                    m.box((0, y + 0.2, z), (3.4, 0.25, 0.35), "rust", 0, turn=(0, m.rng.uniform(-3, 3), 0))
                z += 4.0
    m.box((0.2, 11.0, 88), (4.6, 2.6, 6.0), "paint_grey", 0, turn=(0, 7, 0))
    m.box((0.55, 11.0, 91.2), (5.0, 3.0, 0.5), "rust", 0, turn=(0, 7, 0))
    m.box((0.2, 9.65, 88.4), (3.2, 0.15, 2.6), "black", 0, turn=(0, 7, 0))
    m.box((1.0, 9.5, 87.0), (0.5, 0.2, 0.5), "flicker:amber*6", 0, turn=(0, 7, 0))
    m.cable((-1.0, 11, 91), (-1.5, 13, 138), 0.0, 0.16, steps=1)
    m.cable((-1.6, 10, 85), (-2.4, 10.5, 56), 1.2, 0.18, steps=5 if far else 10)


def breach(m, x, z, width, height, plane):
    """Where the face has come off: a ragged black hole, the floors inside sticking out, rebar and cable."""
    rng = m.rng
    rows = int(height / CELL_H)
    for r in range(rows):
        t = (r + 0.5) / rows
        w = width * (0.45 + 0.55 * math.sin(t * math.pi)) * rng.uniform(0.75, 1.15)
        cx = x + rng.uniform(-1.2, 1.2)
        z0 = z - height / 2 + r * CELL_H
        face_quad(m, "-y", plane, cx - w / 2, cx + w / 2, z0, z0 + CELL_H, 1.12, "black")
        # The floor edge, sagging.
        reach = rng.uniform(0.6, 2.6)
        fw = w * rng.uniform(0.4, 0.95)
        m.box((cx + rng.uniform(-0.6, 0.6), plane - reach / 2 - 0.6, z0 + 0.2), (fw, reach + 0.6, 0.35), "concrete", 0,
              turn=(rng.uniform(-4, 14), rng.uniform(-5, 5), 0))
        for _ in range(2):
            px = cx + rng.uniform(-w / 2, w / 2)
            m.rod((px, plane - 0.9, z0 + 0.3), (px + rng.uniform(-1.4, 1.4), plane - rng.uniform(1.4, 3.0), z0 + rng.uniform(-1.6, 0.6)), 0.09, "rust", 4)
        if rng.random() < 0.3:
            m.box((cx + rng.uniform(-w / 3, w / 3), plane - 1.0, z0 + 1.3), (rng.uniform(0.8, 2.2), 0.15, 1.6), "rust", 0,
                  turn=(0, rng.uniform(-35, 35), 0))
    for _ in range(3):
        px = x + rng.uniform(-width / 2, width / 2)
        m.cable((px, plane - 1.1, z + rng.uniform(0, height / 2)), (px + rng.uniform(-2, 2), plane - 1.3, z - height / 2 - rng.uniform(3, 12)), 0.5, 0.11)


def cladding(m, a, b, z0, z1, plane):
    """What is left of the composite skin: big dirty tiles, most of them gone."""
    rng = m.rng
    cols, rows = max(int((b - a) / 2.2), 1), max(int((z1 - z0) / 3.0), 1)
    for c in range(cols):
        top = rows - int(rng.uniform(0, rows * 0.7) * (abs(c - cols * 0.3) / cols + 0.3))
        for r in range(rows):
            if r >= top or rng.random() < 0.16:
                continue
            x, z = a + c * 2.2, z1 - (r + 1) * 3.0
            if r > 3 and rng.random() < 0.55:
                continue
            face_quad(m, "-y", plane, x + 0.07, x + 2.13, z + 0.08, z + 2.92, 1.0,
                      rng.choice(["panels", "panels", "panels_olive", "plaster", "panels_white" if r < 2 else "panels"]))


def deck(m, s, index, z, reach, width):
    """A cantilevered landing stage off one shoulder, its struts, and what was parked on it."""
    hw, front = TIERS[index][2], TIERS[index][3]
    x0, x1 = s * (hw - 1.0), s * (hw + reach)
    y = front + width / 2 + 0.5
    m.slab(*sorted((x0, x1)), y - width / 2, y + width / 2, z, z + 1.0, "concrete_dark")
    m.slab(*sorted((x0, x1)), y - width / 2 - 0.3, y - width / 2, z + 0.7, z + 1.4, "concrete")
    for dy in (-width / 2 + 0.6, width / 2 - 0.6):
        m.rod((s * hw, y + dy, z - reach * 0.9), (x1 - s * 0.8, y + dy, z), 0.45, "gunmetal", 5)
    for i in range(4):
        px = x0 + (x1 - x0) * (i + 0.7) / 4
        m.rod((px, y - width / 2, z + 1.0), (px, y - width / 2, z + 2.4), 0.1, "gunmetal", 4)
    m.box((x1 - s * 2.6, y, z + 2.2), (3.6, 2.4, 2.2), "panels_olive", 0, turn=(0, s * 4, 14))
    m.box((x1 - s * 0.4, y - width / 2 + 0.3, z + 2.0), (0.9, 0.9, 1.0), "pulse:red*7", 0)
    for k in range(3):
        px = x0 + (x1 - x0) * m.rng.uniform(0.3, 1.0)
        m.cable((px, y - width / 2, z), (px + m.rng.uniform(-3, 3), y - width / 2, z - m.rng.uniform(8, 20)), 0.4, 0.13)


def ruin(m):
    """The damage that makes the two halves unalike."""
    breach(m, -13.0, 92.0, 9.0, 21.0, TIERS[2][3])
    breach(m, 11.5, 121.0, 7.5, 18.0, TIERS[3][3])
    breach(m, 22.5, 45.0, 8.0, 12.0, TIERS[1][3])
    breach(m, -7.5, 156.0, 5.0, 12.0, TIERS[4][3])
    cladding(m, 14.0, 22.4, 71.0, 103.0, TIERS[2][3])
    cladding(m, -17.6, -8.8, 109.0, 137.0, TIERS[3][3])
    cladding(m, 5.0, 13.8, 143.0, 165.0, TIERS[4][3])
    cladding(m, -27.4, -18.6, 33.0, 57.0, TIERS[1][3])
    deck(m, 1, 2, 84.0, 9.0, 7.0)
    deck(m, -1, 3, 126.0, 8.0, 6.0)
    deck(m, -1, 4, 156.0, 5.0, 5.0)


def turbine(m, x, y, z, radius, facing):
    """A dead air intake the size of a house: a ring, a dark throat, blades, one of them gone."""
    s = 1 if facing == "+x" else -1
    m.cyl((x, y, z), radius + 0.9, 1.6, "concrete_dark", "x", 16)
    m.cyl((x + s * 0.85, y, z), radius, 0.2, "black", "x", 16)
    for k in range(10):
        if k == 3:
            continue
        a = k / 10 * math.tau
        m.box((x + s * 1.05, y + math.cos(a) * radius * 0.55, z + math.sin(a) * radius * 0.55), (0.18, radius * 0.85, radius * 0.3),
              "gunmetal" if k != 7 else "rust", 0, turn=(math.degrees(a) + 16, 0, 0))
    m.cyl((x + s * 1.4, y, z), radius * 0.2, 0.9, "rust", "x", 8)
    for k in range(12):
        a, b = k / 12 * math.tau, (k + 1) / 12 * math.tau
        m.rod((x + s * 0.9, y + math.cos(a) * (radius + 0.4), z + math.sin(a) * (radius + 0.4)),
              (x + s * 0.9, y + math.cos(b) * (radius + 0.4), z + math.sin(b) * (radius + 0.4)), 0.5, "concrete", 4, cap=False)


def flanks(m):
    """The long sides, so no view of it is a blank wall."""
    for s in (-1, 1):
        facing = "+x" if s > 0 else "-x"
        _, z1, hw, front, back = TIERS[0]
        y = 10.0
        while y < back:
            m.slab(*sorted((s * hw, s * (hw + 1.5))), y - 0.8, y + 0.8, 0, 29.0, "concrete_dark")
            y += 8.8
        glass(m, facing, 11.5, 49.1, 18.5, 27.5, s * hw, 0.15, 0.015)
        for z in (18.5, 21.5, 24.5, 27.5):
            face_box(m, facing, s * hw, 11.5, 49.1, z - 0.14, z + 0.14, 0.5, "concrete_dark")
        for k, (yy, zz) in enumerate(((14.5, 10.0), (32.0, 8.0), (40.5, 12.0))):
            face_box(m, facing, s * hw, yy - 2.6, yy + 2.6, zz - 3.0, zz + 3.0, 0.3, "black")
            for n in range(5):
                face_box(m, facing, s * hw, yy - 2.5, yy + 2.5, zz - 2.6 + n * 1.2, zz - 2.3 + n * 1.2, 0.7, "gunmetal" if (n + k) % 4 else "rust")
        m.pipe([(s * (hw + 1.9), 6, 16.0), (s * (hw + 1.9), 52, 16.0)], 0.6, "rust", 7)
        m.pipe([(s * (hw + 1.7), 24, 0), (s * (hw + 1.7), 24, 17.4), (s * (hw + 1.7), 45, 17.4), (s * (hw + 0.2), 45, 26)], 0.4, "gunmetal", 6)
    # The side buttresses: ribs, a row of blind arches and the odd slot somebody uses.
    for s in (-1, 1):
        for k, y in enumerate((8.0, 16.0, 24.0, 32.0, 40.0)):
            top = 16 + (y - 2.5) / 9.5 * 14 if y < 12 else (30 if y <= 30 else 30 - (y - 30) / 18 * 16)
            m.slab(*sorted((s * 37.0, s * 38.0)), y - 0.7, y + 0.7, 0, top - 0.6, "concrete")
            if k == 4:
                continue
            mid, high = y + 4.0, 9.0 + (k % 2) * 1.5
            x = s * 37.28
            arch = [(mid - 2.4, 0.4), (mid + 2.4, 0.4), (mid + 2.4, high), (mid, high + 3.2), (mid - 2.4, high)]
            m.prism(arch, 0.1, "black", (x - 0.05, 0, 0), axis="x")
            m.slab(*sorted((s * 37.2, s * 37.7)), mid - 2.8, mid + 2.8, high * 0.5, high * 0.5 + 0.5, "concrete_dark")
            if (k + (s > 0)) % 3 == 0:
                m.box((s * 37.45, mid, 2.6), (0.1, 1.6, 2.4), "glow:amber*1", 0)
            for z in (17.0, 22.0):
                if z + 2 < top - 2:
                    m.box((s * 37.25, mid, z), (0.12, 1.1, 3.0), "black", 0)
    # West: the great intakes. East: a bundle of risers somebody tapped.
    _, _, hw, front, back = TIERS[1]
    turbine(m, -hw - 1.0, (front + back) / 2 - 7, 52.0, 8.0, "-x")
    turbine(m, -hw - 1.0, (front + back) / 2 + 11, 40.0, 4.2, "-x")
    for k, y in enumerate((17.0, 19.0, 21.0, 37.0)):
        x = hw + 1.6
        m.pipe([(x, y, 30), (x, y, 68 + k * 3), (TIERS[2][2] + 1.4, y, 72 + k * 3), (TIERS[2][2] + 1.4, y, 104 - k * 7)],
               0.75 if k < 3 else 0.5, "rust" if k % 2 else "gunmetal", 7)
    turbine(m, TIERS[2][2] + 1.0, (TIERS[2][3] + TIERS[2][4]) / 2 + 3, 91.0, 6.0, "+x")


def emblem(m, z=153.0, y=16.6, radius=9.5, far=False):
    """Concord's mark hung over the slot: a broken ring round a stepped pyramid."""
    n = 12 if far else 28
    gone = {2, 3} if far else {4, 5, 6, 19}
    for i in range(n):
        if i in gone:
            continue
        a = (i + 0.5) / n * math.tau
        m.box((math.cos(a) * radius, y, z + math.sin(a) * radius), (math.tau * radius / n * 0.94, 0.7, 1.35), "paint_white", 0,
              turn=(0, -math.degrees(a) + 90, 0))
    for k, (w, h) in enumerate(((11.0, -4.6), (7.4, -1.6), (4.0, 1.4))):
        lean = 0 if k < 2 else 13
        m.box((0 if k < 2 else 0.8, y - 0.4 - k * 0.05, z + h + 1.3), (w, 0.8, 2.6), "paint_white", 0, turn=(0, lean, 0))
    if not far:
        for i in (4, 6):
            a = (i + 0.5) / n * math.tau
            m.cable((math.cos(a) * radius, y, z + math.sin(a) * radius), (math.cos(a) * radius * 0.7, y, z - 14 - i), 0.5, 0.12, 2)
        for s in (-1, 1):
            m.slab(s * 7 - 0.3, s * 7 + 0.3, y, 19.0, z - 6.5, z - 6.0, "gunmetal")
            m.slab(s * 7 - 0.3, s * 7 + 0.3, y, 19.0, z + 6.0, z + 6.5, "gunmetal")


# Letters as strokes on a 4 x 6 grid: ((x0, z0), (x1, z1)).
LETTERS = {
    "C": [((4, 6), (0.8, 6)), ((0.8, 6), (0, 5)), ((0, 5), (0, 1)), ((0, 1), (0.8, 0)), ((0.8, 0), (4, 0))],
    "O": [((0.8, 6), (3.2, 6)), ((3.2, 6), (4, 5)), ((4, 5), (4, 1)), ((4, 1), (3.2, 0)), ((3.2, 0), (0.8, 0)),
          ((0.8, 0), (0, 1)), ((0, 1), (0, 5)), ((0, 5), (0.8, 6))],
    "N": [((0, 0), (0, 6)), ((0, 6), (4, 0)), ((4, 0), (4, 6))],
    "R": [((0, 0), (0, 6)), ((0, 6), (3.2, 6)), ((3.2, 6), (4, 5)), ((4, 5), (4, 4)), ((4, 4), (3.2, 3)), ((3.2, 3), (0, 3)),
          ((2, 3), (4, 0))],
    "D": [((0, 0), (0, 6)), ((0, 6), (2.8, 6)), ((2.8, 6), (4, 4.6)), ((4, 4.6), (4, 1.4)), ((4, 1.4), (2.8, 0)), ((2.8, 0), (0, 0))],
}


def letter(m, name, x, z, y, height, surface, turn=0.0, width=3.3):
    """One giant letter, its foot's middle at (x, y, z), leaning by `turn` degrees."""
    u, v = width / 4.0, height / 6.0
    t = v * 0.82
    m.push((x, y, z))
    m._at = m._at @ nk._turn((0, turn, 0)).to_4x4()
    for k, ((ax, az), (bx, bz)) in enumerate(LETTERS[name]):
        a, b = Vector(((ax - 2) * u, 0, az * v)), Vector(((bx - 2) * u, 0, bz * v))
        way = b - a
        angle = math.degrees(math.atan2(way.z, way.x))
        deep = 0.8 + 0.03 * (k % 3)
        m.box((a + b) / 2, (way.length + t * 0.8, deep, t), surface, 0, turn=(0, -angle, 0))
    m.pop()


def banner(m, x, y, z_top, width, length, surface, tears=3):
    """Torn cloth hanging: a ragged run of strips."""
    n = 5
    w = width / n
    for i in range(n):
        x0 = x - width / 2 + i * w
        low = z_top - length * m.rng.uniform(0.55, 1.0)
        sway = m.rng.uniform(-0.3, 0.3)
        m.quad((x0 + sway, y - 0.3, low + m.rng.uniform(-1, 1)), (x0 + w * 0.96 + sway, y - 0.3, low),
               (x0 + w * 0.96, y, z_top), (x0, y, z_top), surface, True)


def colossus(m, x, y, broken=False):
    """A faceless resident thirteen metres high, hands folded, standing on a block by the gate."""
    m.slab(x - 2.4, x + 2.4, y - 1.6, y + 1.6, 0, 1.4, "concrete")
    m.slab(x - 2.0, x + 2.0, y - 1.3, y + 1.3, 1.4, 2.4, "concrete_dark")
    m.box((x, y, 5.2), (2.7, 1.7, 5.6), "concrete", 0.1, taper=0.78)
    for s in (-1, 1):
        m.box((x + s * 0.55, y - 0.75, 4.4), (0.55, 0.35, 3.9), "concrete", 0.08)
    m.box((x, y, 9.3), (2.3, 1.45, 2.8), "concrete", 0.15, taper=1.18)
    for s in (-1, 1):
        m.box((x + s * 1.55, y - 0.1, 9.0), (0.62, 0.9, 3.0), "concrete", 0.12, turn=(0, s * 7, 0))
        m.box((x + s * 0.8, y - 0.85, 8.0), (1.6, 0.55, 0.6), "concrete", 0.08, turn=(0, -s * 24, 0))
    m.box((x, y - 0.98, 8.45), (0.95, 0.6, 0.75), "concrete", 0.12)
    m.slab(x - 0.45, x + 0.45, y - 0.4, y + 0.4, 10.6, 11.2, "concrete_dark")
    if broken:
        m.box((x + 0.2, y, 11.3), (0.7, 0.7, 0.35), "rust", 0.05, turn=(0, 20, 0))
        m.ball((x + 3.0, y - 0.6, 0.95), 1.0, "concrete", 10, 6, 1.15)
    else:
        m.ball((x, y - 0.05, 12.2), 1.05, "concrete", 10, 7, 1.2)
        m.box((x, y - 1.05, 12.2), (1.25, 0.45, 1.6), "paint_white", 0.3)


def flood(m, at, aim, colour="sodium", size=1.0):
    """A floodlight a scavenger wired up: an arm, a head, a visible lens."""
    ax, ay, az = at
    head = Vector((ax, ay, az))
    m.rod((ax, ay + 1.6, az - 0.5), head, 0.09, "gunmetal", 5)
    m.box(head, (0.9 * size, 0.6 * size, 0.7 * size), "paint_yellow", 0.06, turn=(aim, 0, 0))
    lens = head + nk._turn((aim, 0, 0)) @ Vector((0, 0, 0.37 * size))
    m.box(lens, (0.72 * size, 0.46 * size, 0.08), "glow:%s*6" % colour, 0, turn=(aim, 0, 0))
    m.halo((ax, ay - 0.5, az + 0.3), 3.4 * size, colour, 0.3)
    m.cable((ax, ay, az - 0.3), (ax + m.rng.uniform(-3, 3), ay + 1.5, max(az - 6, 0.2)), 0.8, 0.05)


def shack(m, x, y, z, w, h, surface, lit=True, awning=None):
    """A squatter's box clinging to the foot: walls, a tin lid, a window somebody is behind."""
    d = 3.2
    m.box((x, y + d / 2, z + h / 2), (w, d, h), surface, 0.05)
    m.box((x + 0.1, y + d / 2 - 0.2, z + h + 0.12), (w + 0.5, d + 0.3, 0.16), m.rng.choice(["corrugated_rust", "corrugated_blue", "corrugated"]),
          0, turn=(-5, m.rng.uniform(-4, 4), 0))
    ww = min(w * 0.45, 2.0)
    if lit:
        m.window((x - w * 0.17, y - 0.12, z + h * 0.55), ww, h * 0.42, cells=(2, 1), lit=0.95, frame="wood")
    else:
        m.box((x - w * 0.17, y - 0.04, z + h * 0.55), (ww, 0.08, h * 0.42), "black", 0)
    m.box((x + w * 0.3, y - 0.05, z + 1.05), (1.0, 0.1, 2.1), "wood", 0.02)
    if awning:
        m.quad((x - w / 2, y - 1.2, z + h - 0.75), (x + w / 2, y - 1.2, z + h - 0.9), (x + w / 2, y, z + h - 0.15),
               (x - w / 2, y, z + h - 0.15), awning, True)


def scaffold(m, x0, x1, y, z1, levels):
    """Poles, plank decks and braces."""
    xs = [x0 + (x1 - x0) * i / 3 for i in range(4)]
    for x in xs:
        m.rod((x, y, 0), (x, y, z1 + m.rng.uniform(0, 1.5)), 0.1, "rust", 5)
    for k in range(1, levels + 1):
        z = z1 * k / levels
        for a, b in zip(xs, xs[1:]):
            if m.rng.random() < 0.82:
                m.box(((a + b) / 2, y + 0.7, z), (b - a, 1.6, 0.14), "wood", 0, turn=(0, m.rng.uniform(-2, 2), 0))
            if m.rng.random() < 0.6:
                m.rod((a, y - 0.05, z - z1 / levels), (b, y - 0.05, z), 0.06, "rust", 4)
            m.rod((a, y, z + 1.0), (b, y, z + 0.95), 0.05, "gunmetal", 4)


def ladder(m, x, y, z0, z1):
    for s in (-0.35, 0.35):
        m.rod((x + s, y, z0), (x + s, y + 0.2, z1), 0.06, "wood", 4)
    z = z0 + 0.5
    while z < z1:
        m.slab(x - 0.35, x + 0.35, y - 0.02, y + 0.06, z, z + 0.08, "wood")
        z += 0.55


def tally(m, x, y, z, groups):
    """Days, or hauls, or people: strokes in fives."""
    for g in range(groups):
        gx = x + g * 1.25
        for i in range(4 if g == groups - 1 else 5):
            if i == 4:
                m.box((gx + 0.34, y - 0.02, z), (1.05, 0.04, 0.09), "paint_white", 0, turn=(0, -28, 0))
            else:
                m.box((gx + i * 0.23, y, z + m.rng.uniform(-0.05, 0.05)), (0.08, 0.04, 0.75), "paint_white", 0,
                      turn=(0, m.rng.uniform(-6, 6), 0))


def gate(m):
    """Nine metres high, eight wide, stepped in like a cathedral door, the shutter stuck half way."""
    for k, (w, top, y) in enumerate(((7.9, 13.6, 2.6), (6.3, 11.8, 1.5), (4.9, 10.2, 0.5))):
        half = 4.0 + (w - 4.0) * 1.0
        inner = (6.2, 4.85, 4.0)[k]
        high = (11.6, 10.1, 9.0)[k]
        for s in (-1, 1):
            m.slab(*sorted((s * inner, s * half)), y, 4.2, 0, high, ("concrete_dark", "concrete", "concrete_dark")[k])
        m.slab(-half, half, y, 4.2, high, top, ("concrete_dark", "concrete", "concrete_dark")[k])
    # Plinth blocks and a step.
    for s in (-1, 1):
        m.box((s * 5.1, 0.55, 0.9), (2.0, 1.0, 1.8), "concrete", 0.1)
        m.box((s * 5.1, 0.55, 2.0), (1.6, 0.8, 0.5), "concrete_dark", 0.08)
        m.box((s * 4.6, 0.3, 5.0), (0.35, 0.2, 5.0), "black", 0)
        m.box((s * 4.6, 0.19, 5.0), (0.14, 0.06, 4.4), "pulse:red*3", 0)
    # The tunnel: ribs going back into the dark, red at the end of it.
    for k, y in enumerate((6.0, 9.0, 12.0)):
        for s in (-1, 1):
            m.slab(*sorted((s * 3.5, s * 4.0)), y - 0.3, y + 0.3, 0, 8.6, "concrete_dark")
        m.slab(-4.0, 4.0, y - 0.3, y + 0.3, 8.2, 9.0, "concrete_dark")
    m.quad((-4.0, 0.0, 0.01), (4.0, 0.0, 0.01), (4.0, 14.0, 0.01), (-4.0, 14.0, 0.01), "asphalt")
    m.slab(-1.9, 1.9, 13.7, 14.0, 0, 5.2, "paint_black")
    m.slab(-0.06, 0.06, 13.55, 13.7, 0, 5.2, "glow:red*3")
    m.slab(-1.9, 1.9, 13.55, 13.7, 5.2, 5.4, "glow:red*4")
    m.halo((0, 12.8, 3.0), 8.0, "red", 0.45)
    m.pool((0, 7.5, 0), 8.0, "red", 0.3, 12.0)
    m.light((0, 10.5, 4.5), "red", 2.2, 12.0, True)
    # The shutter: slats from the lintel, one side dropped lower, bent at the foot.
    z = 8.7
    k = 0
    while z > 5.2:
        lean = 0.6 + (8.7 - z) * 0.9
        m.box((0, 4.4 + 0.02 * (k % 2), z), (7.9, 0.2, 0.42), "corrugated_rust" if k % 3 == 1 else "gunmetal", 0, turn=(0, lean, 0))
        z -= 0.44
        k += 1
    m.box((0.1, 4.25, 5.0), (7.9, 0.4, 0.3), "paint_yellow", 0, turn=(0, 4.3, 0))
    for i in range(7):
        m.box((-3.3 + i * 1.1, 4.03, 5.0 + (3.3 - i * 1.1) * 0.075), (0.5, 0.05, 0.28), "paint_black", 0, turn=(0, 40, 0))
    m.sign("hazard", (-1.6, 4.2, 6.6), width=2.6, housing=None, power=0)
    m.sign("way_tower", (0, 0.42, 9.62), width=3.6, power=0.9, depth=0.1)
    tally(m, -7.4, 1.42, 3.4, 2)
    tally(m, -7.5, 1.42, 2.3, 2)
    tally(m, -7.3, 1.42, 1.25, 1)


def plinth_dressing(m):
    rng = m.rng
    # The name over the door, on a band of its own: pale letters on black, two still lit.
    m.slab(-15.8, 15.8, 2.7, 4.2, 18.6, 27.8, "panels_dark")
    m.slab(-15.9, 15.9, 2.2, 4.2, 27.8, 28.8, "concrete")
    m.slab(-15.9, 15.9, 2.2, 4.2, 17.9, 18.7, "concrete")
    for i, ch in enumerate("CONCORD"):
        x = -13.2 + i * 4.4
        if i == 4:      # the O: fallen out, only its pale ghost left
            for (ax, az), (bx, bz) in LETTERS["O"]:
                a, b = Vector((x + (ax - 2) * 0.82, 2.66, 20.2 + az * 1.1)), Vector((x + (bx - 2) * 0.82, 2.66, 20.2 + bz * 1.1))
                way = b - a
                m.box((a + b) / 2, (way.length + 0.2, 0.08, 0.2), "concrete", 0, turn=(0, -math.degrees(math.atan2(way.z, way.x)), 0))
            continue
        if i == 5:      # the R: hanging by one corner
            letter(m, ch, x + 0.1, 16.0, 1.5, 6.4, "composite", -23)
            m.cable((x + 1.4, 2.3, 27.6), (x + 0.8, 1.4, 21.4), 0.1, 0.12)
            continue
        letter(m, ch, x, 20.0, 2.1, 6.6, "glow:warm*0.7" if i in (0, 2) else "composite")
    for x in (-13.2, -4.4):
        m.halo((x, 1.5, 23.2), 8.0, "warm", 0.1)
    # Frieze: a procession of residents going up to a home, several knocked off.
    for s in (-1, 1):
        m.slab(*sorted((s * 8.2, s * 15.4)), 3.3, 4.2, 13.6, 17.6, "concrete_dark")
        m.slab(*sorted((s * 8.0, s * 15.6)), 2.8, 4.2, 17.4, 17.9, "concrete")
        m.slab(*sorted((s * 8.0, s * 15.6)), 2.8, 4.2, 13.2, 13.7, "concrete")
    m.slab(-8.2, 8.2, 2.2, 2.7, 13.6, 17.6, "concrete_dark")
    m.slab(-8.4, 8.4, 1.9, 2.7, 17.4, 17.9, "concrete")
    x = -14.8
    while x < 15.0:
        y = 2.0 if abs(x) < 8.0 else 3.1
        h = rng.uniform(1.9, 2.7) if rng.random() < 0.8 else 1.4
        if rng.random() < 0.82:
            m.box((x, y, 13.7 + h * 0.4), (0.62, 0.4, h * 0.8), "concrete", 0.1, turn=(0, -x * 0.25, 0), taper=0.72)
            if rng.random() < 0.88:
                m.box((x, y - 0.05, 13.8 + h), (0.5, 0.45, 0.55), "concrete", 0, turn=(0, 0, 45))
        else:
            m.slab(x - 0.3, x + 0.3, y - 0.05, y + 0.25, 13.7, 14.3, "rust")
        x += 0.98
    colossus(m, -10.8, 2.0)
    colossus(m, 10.8, 2.0, broken=True)
    # Vents the size of houses, one torn open.
    for s in (-1, 1):
        x = s * 25.3
        m.slab(x - 5.0, x + 5.0, 3.0, 4.2, 8.4, 19.0, "concrete")
        m.slab(x - 4.2, x + 4.2, 2.85, 3.0, 9.1, 18.3, "black")
        for k in range(9):
            if s > 0 and k in (5, 6):
                continue
            m.box((x, 2.55, 9.6 + k * 1.02), (8.3, 0.75, 0.26), "gunmetal" if k != 3 else "rust", 0, turn=(-26, 0, 0))
        for dx in (-4.4, 0.0, 4.4):
            m.slab(x + dx - 0.16, x + dx + 0.16, 2.1, 3.0, 8.9, 18.5, "steel")
        m.slab(x - 5.4, x + 5.4, 2.4, 4.2, 19.0, 19.9, "concrete_dark")
    m.box((27.5, 1.9, 14.6), (5.0, 0.2, 0.6), "gunmetal", 0, turn=(8, 34, 0))
    # Dead shopfronts along the foot: lintels, shutters, a sign that gave up.
    for s in (-1, 1):
        for k, sign in enumerate(("shop_closed", "shop_general", "shop_bank") if s < 0 else ("shop_clinic", "shop_closed", "shop_tea")):
            x = s * (21.0 + k * 4.4)
            m.slab(x - 1.9, x + 1.9, 3.75, 4.1, 0, 4.6, "black")
            m.slab(x - 2.2, x - 1.9, 3.0, 4.2, 0, 4.8, "concrete")
            m.slab(x + 1.9, x + 2.2, 3.0, 4.2, 0, 4.8, "concrete")
            m.slab(x - 2.2, x + 2.2, 2.8, 4.2, 4.6, 6.4, "concrete_dark")
            drop = rng.uniform(1.0, 4.4)
            m.slab(x - 1.85, x + 1.85, 3.5, 3.68, 4.6 - drop, 4.6, "corrugated" if k % 2 else "corrugated_rust")
            m.sign(sign, (x, 2.72, 5.5), width=3.4, power=0, housing="paint_black", depth=0.12)
        m.slab(*sorted((s * 18.6, s * 33.0)), 2.6, 4.2, 6.9, 7.5, "concrete")
    # Upper plinth: ribs between the windows.
    for s in (-1, 1):
        for x in (19.0, 31.3):
            m.slab(s * x - 0.5, s * x + 0.5, 3.0, 4.2, 19.9, 28.6, "concrete_dark")
    # Great pipes climbing the corners of the middle bay.
    for s in (-1, 1):
        m.pipe([(s * 31.0, 2.4, 0), (s * 31.0, 2.4, 29), (s * 29.5, 5.8, 32), (s * 27.8, 6.2, 66)], 0.55, "rust" if s > 0 else "gunmetal", 7)
        m.pipe([(s * 19.3, 3.0, 0), (s * 19.3, 3.0, 24), (s * 18.9, 5.9, 31)], 0.32, "gunmetal", 6)


def camp(m):
    """What the town has hung on the foot of it: nothing here matches."""
    # West: homes stacked three high.
    shack(m, -28.6, 0.3, 0.0, 4.6, 3.3, "corrugated_blue", awning="tarp_orange")
    shack(m, -23.6, 0.5, 0.0, 4.8, 2.9, "plaster", lit=False, awning="tarp_green")
    shack(m, -28.0, 0.7, 3.55, 4.2, 3.0, "corrugated_rust")
    shack(m, -23.2, 0.9, 3.2, 3.6, 2.8, "wood")
    shack(m, -26.2, 1.0, 6.85, 4.0, 2.9, "corrugated_ochre", awning="cloth_red")
    ladder(m, -21.1, 0.6, 0.0, 6.3)
    ladder(m, -30.0, 0.5, 3.4, 9.9)
    m.sign("shop_tea", (-27.6, 0.2, 3.3), width=2.8, power=1.2)
    for x, z in ((-25.8, 10.2), (-23.6, 6.4)):
        m.rod((x, 1.4, z), (x, 1.4, z + 2.6), 0.06, "galv", 4)
        m.box((x, 1.4, z + 2.6), (1.2, 0.06, 0.06), "galv", 0)
    # A washing line across.
    m.cable((-31.2, 0.3, 9.6), (-19.0, 0.6, 8.4), 0.7, 0.03)
    for i, x in enumerate((-22.6, -21.6, -20.4)):
        m.quad((x - 0.4, 0.45, 6.5 + i * 0.1), (x + 0.4, 0.45, 6.6 + i * 0.1), (x + 0.4, 0.5, 7.85), (x - 0.4, 0.5, 7.85),
               ("cloth_red", "cloth_cream", "tarp_blue")[i], True)
    # East: a climbers' scaffold, going higher, one hut up it.
    scaffold(m, 20.0, 31.0, 0.5, 24.0, 7)
    shack(m, 27.4, 0.9, 10.45, 3.8, 2.8, "corrugated_green", awning="tarp_blue")
    shack(m, 23.0, 0.9, 0.0, 4.4, 3.1, "panels_olive", awning="cloth_cream")
    ladder(m, 20.9, 0.25, 0.0, 10.4)
    ladder(m, 30.2, 0.25, 10.4, 17.2)
    m.sign("shop_repair", (23.0, 0.45, 3.75), width=3.4, power=1.1)
    m.quad((22.0, 0.3, 24.0), (26.5, 0.3, 24.2), (25.6, 0.6, 17.5), (22.6, 0.6, 16.8), "tarp_orange", True)
    # Ropes from the frieze and the ledges to the ground.
    for a, b in (((-15.6, 2.4, 27.0), (-19.5, 0.4, 0.2)), ((16.0, 2.2, 28.0), (21.0, 0.4, 24.0)), ((-18.0, 0.8, 42.0), (-26.0, 1.0, 10.0)),
                 ((9.0, 2.0, 17.8), (13.8, 0.3, 0.4))):
        m.cable(a, b, 0.9, 0.07)
    # Floodlights, wired to nothing anyone can see the end of.
    flood(m, (-15.4, 0.3, 8.5), 24, size=1.2)
    flood(m, (15.4, 0.3, 11.5), 20, size=1.2)
    flood(m, (-20.4, 0.2, 11.4), 30)
    flood(m, (31.6, 0.2, 7.0), 32)
    flood(m, (-7.0, 0.1, 14.0), 205, "warm", 0.9)
    for x, z in ((-12.0, 0), (12.5, 0), (-26.0, 0), (25.0, 0)):
        m.pool((x, -0.5, z), 9.0, "sodium", 0.16, 6.0)
    for x, width in ((-15.4, 9), (15.4, 9)):
        m.halo((x * 0.93, 1.7, 12.0), width, "sodium", 0.16)
    m.light((-24.0, -1.5, 6.0), "sodium", 2.4, 14.0)
    # A barrel fire at the gate's side and rubble heaped where panels came down.
    m.cyl((-7.3, -0.0, 0.55), 0.45, 1.1, "rust", sides=10)
    m.ball((-7.3, 0.0, 1.15), 0.34, "flicker:amber*6", 7, 4, 0.8)
    m.halo((-7.3, -0.4, 1.5), 2.4, "amber", 0.4)
    for x, y in ((14.5, 0.9), (17.5, 1.6), (-17.0, 1.4), (33.5, 1.0), (-33.0, 1.2), (6.9, 0.6)):
        for _ in range(8):
            s = m.rng.uniform(0.5, 1.7)
            m.box((x + m.rng.uniform(-1.6, 1.6), y + m.rng.uniform(-0.4, 0.5), s * 0.25), (s, s * 0.8, s * 0.55),
                  m.rng.choice(["concrete", "concrete_dark", "concrete_dark", "rust"]), 0,
                  turn=(m.rng.uniform(-25, 25), m.rng.uniform(-25, 25), m.rng.uniform(0, 90)))


def ads(m):
    """Two hoardings high up: the dead one still promises; the other has not noticed."""
    for s, name, power, z, y in ((-1, "board_concord", 0, 80.0, 9.2), (1, "board_halcyon", 1.1, 49.0, 5.0)):
        x = s * 14.0
        w, h = 17.0, 8.5
        m.slab(x - w / 2 - 0.5, x + w / 2 + 0.5, y + 0.3, y + 0.8, z - h / 2 - 0.5, z + h / 2 + 0.5, "gunmetal")
        m.sign(name, (x, y + 0.15, z), width=w, height=h, power=power, housing=None)
        for dx in (-w / 2, w / 2):
            m.slab(x + dx - 0.25, x + dx + 0.25, y + 0.3, y + 2.2, z - h / 2 - 1.5, z - h / 2 - 0.9, "gunmetal")
            m.slab(x + dx - 0.2, x + dx + 0.2, y - 0.1, y + 0.6, z - h / 2 - 2.5, z + h / 2 + 1.0, "rust")
        m.slab(x - w / 2 - 0.8, x + w / 2 + 0.8, y - 0.8, y + 0.8, z - h / 2 - 1.0, z - h / 2 - 0.6, "gunmetal")
        if s < 0:
            # A corner of it has fallen away.
            for k, (dx, dz, sx, sz) in enumerate(((7.0, 3.0, 3.2, 2.6), (5.0, 3.8, 1.6, 1.2), (-6.0, -3.3, 2.4, 2.0))):
                m.box((x + dx, y - 0.05 - k * 0.02, z + dz), (sx, 0.08, sz), "black", 0, turn=(0, 12 * k - 8, 0))
            banner(m, x - 5, y - 0.3, z - h / 2, 4.5, 15.0, "cloth_black")
        else:
            m.box((x - 5.5, y - 0.05, z - 2.0), (3.4, 0.08, 3.0), "black", 0, turn=(0, -14, 0))
            m.halo((x, y - 1.5, z), 20.0, "violet", 0.12)


def hangings(m):
    """Cables and rags: the only things on it that move."""
    for s in (-1, 1):
        m.cable((s * 35.5, 12.8, 89), (s * 19.0, 10.6, 103), 4.0, 0.2, 2, steps=12)
        m.cable((s * 35.5, 11.0, 70), (s * 9.0, 6.0, 66), 9.0, 0.18, 2, steps=14)
        m.cable((s * 17.0, 6.0, 57), (s * 30.0, 6.4, 34), 3.0, 0.14, 2, steps=10)
        m.cable((s * 14.0, 17.4, 139), (s * 3.4, 17.0, 112), 2.0, 0.16, 2, steps=10)
        m.cable((s * 10.5, 21.0, 188), (s * 23.0, 14.0, 106), 5.0, 0.2, steps=14)
    m.cable((-3.2, 9.0, 96), (3.2, 9.0, 84), 6.0, 0.18, 3, steps=12)
    m.cable((-3.2, 6.0, 52), (3.2, 6.0, 57), 7.0, 0.16, 3, steps=12)
    m.cable((3.4, 6.2, 66), (11.0, 1.0, 29), 2.0, 0.15, 2, steps=12)
    banner(m, -9.6, 6.0, 66.0, 5.0, 24.0, "cloth_red")
    banner(m, 9.6, 6.0, 66.0, 5.0, 9.0, "cloth_red")
    banner(m, -22.0, 10.0, 104.0, 3.0, 11.0, "tarp_blue")
    banner(m, 13.0, 14.0, 138.0, 3.4, 16.0, "cloth_cream")


def squats(m):
    """The very few rooms somebody still lives in, high up, with what they have hung outside."""
    for x, y, z, c in ((-20.2, 7.0, 37.1, "tarp_blue"), (12.3, 11.0, 73.6, "tarp_orange"), (-9.5, 15.0, 117.6, "tarp_green")):
        m.window((x, y - 0.55, z), 4.4, 2.5, cells=(2, 1), lit=1.0, frame="wood")
        m.slab(x - 2.8, x + 2.8, y - 1.9, y - 0.3, z - 1.7, z - 1.4, "wood")
        for dx in (-2.6, 0, 2.6):
            m.rod((x + dx, y - 1.8, z - 1.4), (x + dx, y - 1.8, z - 0.2), 0.08, "rust", 4)
        m.quad((x - 2.6, y - 2.1, z + 1.3), (x + 2.6, y - 2.1, z + 1.1), (x + 2.6, y - 0.5, z + 2.0), (x - 2.6, y - 0.5, z + 2.0), c, True)
        m.box((x + 2.0, y - 1.3, z - 0.8), (0.8, 0.8, 1.2), "rust", 0)
        m.cable((x - 2.0, y - 1.5, z - 1.6), (x - 3.5, y - 1.0, z - 14.0), 0.6, 0.09, 1)
        m.halo((x, y - 2.0, z), 8.0, "warm", 0.16)


def machines(m):
    """What still runs: a strip of status light here and there, and nobody to read it."""
    for x, y, z, c in ((-1.0 - 1.9, 12.9, 45.0, "flicker:amber*4"), (2.9, 16.9, 93.0, "glow:red*4"), (-2.9, 20.9, 121.0, "pulse:cyan*5")):
        m.box((x, y - 2.0, z), (0.2, 0.2, 9.0), c, 0)
    for x, y, z in ((27.0, 6.4, 62.0), (-6.0, 21.5, 182.0), (-15.0, 10.4, 90.0)):
        m.box((x, y, z), (2.4, 0.3, 0.5), "pulse:green*4", 0)


def roofs(m):
    """Tanks, dead plant and masts on the steps, so no edge is a clean line."""
    rng = m.rng
    for i in range(1, 5):
        z0, z1, hw, front, back = TIERS[i]
        inner = TIERS[i + 1][2]
        for s in (-1, 1):
            x = s * (inner + (hw - inner) * 0.5)
            y = front + 1.6
            if (i + (s > 0)) % 2:
                m.cyl((x, y, z1 + 3.0), 1.7, 3.6, "rust", sides=9)
                m.cyl((x, y, z1 + 5.2), 1.8, 0.9, "gunmetal", sides=9, top=0.2)
                m.slab(x - 1.2, x + 1.2, y - 1.2, y + 1.2, z1 + 0.8, z1 + 1.3, "gunmetal")
            else:
                m.slab(x - 1.8, x + 1.8, y - 1.0, y + 1.6, z1 + 0.9, z1 + 3.2, "panels")
                m.cyl((x, y - 1.05, z1 + 2.0), 0.9, 0.2, "black", "y", 10)
            for k in range(2):
                px = s * rng.uniform(inner + 0.5, hw)
                m.rod((px, front + rng.uniform(0, 3), z1 + 0.9), (px + rng.uniform(-0.6, 0.6), front + 1, z1 + rng.uniform(5, 11)), 0.14, "gunmetal", 4)
    # A dish the size of a house on one shoulder only.
    m.lathe((-25.5, 13.5, 73.4), [(0.3, 0), (3.0, 0.7), (4.4, 1.9)], "galv", 14)
    m.rod((-25.5, 13.5, 68.5), (-25.5, 13.5, 73.6), 0.45, "gunmetal")
    m.rod((-25.5, 13.5, 74), (-25.5, 13.5, 77.4), 0.12, "gunmetal", 4)


def tower_front():
    m = Big("tower_front", 23, grime=0.5)
    massing(m)
    for i in range(len(TIERS)):
        for facing, a, b, z0, z1, plane in fields(i):
            glass(m, facing, a, b, z0, z1, plane, 0.12, 0.012 if i else 0.03)
            grid(m, i, facing, a, b, z0, z1, plane)
    # The back, seen by nobody: glass and no more.
    for z0, z1, hw, front, back in TIERS:
        for s in (-1, 1):
            a, b = sorted((s * (SLOT + 1), s * (hw - 1)))
            m.window(((a + b) / 2, back + 0.15, (z0 + z1) / 2), b - a, z1 - z0 - 6, "+y",
                     (round((b - a) / CELL_W), round((z1 - z0 - 6) / CELL_H)), "warm", None, 0.012)
    gate(m)
    plinth_dressing(m)
    camp(m)
    ads(m)
    emblem(m)
    ruin(m)
    flanks(m)
    hangings(m)
    squats(m)
    machines(m)
    roofs(m)
    return m


def tower_far():
    m = Big("tower_far", 23, grime=0, ao=False)
    massing(m, far=True)
    for i in range(1, len(TIERS)):
        z0, z1, hw, front, back = TIERS[i]
        for facing, a, b, za, zb, plane in fields(i):
            if facing == "-y":
                glass(m, facing, a, b, za, zb, plane, 0.3, 0.012)
                z = za
                while z <= zb + 0.1:
                    face_quad(m, facing, plane, a, b, z - 0.3, z + 0.3, 0.6, "concrete_dark")
                    z += CELL_H * 4
            elif b - a > 8:
                glass(m, facing, a, b, za, zb, plane, 0.3, 0.012)
    m.slab(-8, 8, 1.0, 4.2, 0, 13.6, "concrete_dark")
    m.slab(-4, 4, 0.8, 1.0, 0, 9, "black")
    m.slab(-1.5, 1.5, 0.6, 0.8, 0, 1.0, "glow:red*4")
    m.slab(-15.5, 15.5, 2.7, 4.2, 18.6, 27.2, "concrete_dark")
    for i, ch in enumerate("CONCORD"):
        if i != 4:
            letter(m, ch, -13.2 + i * 4.4, 17.5 if i == 5 else 20.0, 2.2, 6.0, "composite", -23 if i == 5 else 0)
    for s in (-1, 1):
        m.slab(s * 25.3 - 4.6, s * 25.3 + 4.6, 3.2, 4.2, 8.6, 18.8, "black")
    m.sign("board_concord", (-14, 9.2, 80), width=17, height=8.5, power=0, housing=None)
    m.sign("board_halcyon", (14, 5.0, 49), width=17, height=8.5, power=1.1, housing=None)
    emblem(m, far=True)
    for x, z, w, h, i in ((-13.0, 92.0, 7.0, 18.0, 2), (11.5, 121.0, 6.0, 15.0, 3), (22.5, 45.0, 7.0, 11.0, 1)):
        face_quad(m, "-y", TIERS[i][3], x - w / 2, x + w / 2, z - h / 2, z + h / 2, 0.9, "black")
    for s, i, z, reach in ((1, 2, 84.0, 9.0), (-1, 3, 126.0, 8.0), (-1, 4, 156.0, 5.0)):
        hw, front = TIERS[i][2], TIERS[i][3]
        m.slab(*sorted((s * (hw - 1), s * (hw + reach))), front + 0.5, front + 6.5, z, z + 1.2, "concrete_dark")
        m.rod((s * hw, front + 2, z - reach * 0.9), (s * (hw + reach - 1), front + 2, z), 0.6, "gunmetal", 4)
    return m


def band(index):
    """The town brought it back: warm rooms over tier `index`'s dead ones."""
    def build():
        m = Big("tower_band_%d" % index, 40 + index, grime=0, ao=False)
        for facing, a, b, z0, z1, plane in fields(index):
            glass(m, facing, a, b, z0, z1, plane, 0.27, 0.55)
        return m
    return build


def tower_beacon():
    """The crown light. Built of light itself, since halos and lamps fade out long before the town is that close."""
    m = Big("tower_beacon", 5, grime=0, ao=False)
    at = Vector((0, 28.2, 231))
    m.ball(at, 2.3, "glow:white*7", 12, 8)
    for k in range(12):
        a = k / 12 * math.tau
        long = 15.0 if k % 3 == 0 else (9.0 if k % 2 == 0 else 6.0)
        way = Vector((math.cos(a), 0, math.sin(a)))
        side = Vector((-way.z, 0, way.x)) * 0.45
        base, tip = at + way * 2.4 - Vector((0, 0.3, 0)), at + way * long - Vector((0, 0.3, 0))
        m.quad(base - side, tip - side * 0.1, tip + side * 0.1, base + side, "glow:cyan*5" if k % 3 else "glow:white*5", True)
    for k in range(28):  # a ring of fire round the core
        a, b = k / 28 * math.tau, (k + 0.8) / 28 * math.tau
        m.rod(at + Vector((math.cos(a) * 5.2, -0.2, math.sin(a) * 5.2)), at + Vector((math.cos(b) * 5.2, -0.2, math.sin(b) * 5.2)),
              0.22, "glow:cyan*6", 4)
    m.sign("holo_ring", at + Vector((0, -1.0, 0)), width=30, holo=True, power=2.4)
    m.halo(at + Vector((0, -2.0, 0)), 46, "cyan", 0.7)
    m.halo(at + Vector((0, -2.2, 0)), 20, "white", 0.8)
    for z, s in ((214, 1), (203, 1), (192, 1)):
        for x in (-s, s):
            m.box((x * 1.3, 28.0, z), (0.5, 0.5, 2.4), "glow:cyan*5", 0)
    return m


# -- the road to the gate ----------------------------------------------------------------------------------------------

def causeway_8():
    """Eight tiles of the processional way: flat where one walks, broken only at its sides."""
    m = nk.Model("causeway_8", 81, grime=0.3)
    rng = m.rng
    # Big paving slabs with dark joints, the middle run a paler processional stripe.
    xs = [-0.5, 0.5, 2.3, 4.7, 6.5, 7.5]
    for i, (a, b) in enumerate(zip(xs, xs[1:])):
        y = -0.5
        while y < 7.4:
            d = min(rng.choice((2.0, 2.0, 2.7, 1.33)), 7.5 - y)
            surface = "concrete" if i == 2 else "concrete_dark"
            m.quad((a + 0.04, y + 0.04, 0.02), (b - 0.04, y + 0.04, 0.02), (b - 0.04, y + d - 0.04, 0.02),
                   (a + 0.04, y + d - 0.04, 0.02), surface)
            y += d
    m.quad((-0.5, -0.5, 0.005), (7.5, -0.5, 0.005), (7.5, 7.5, 0.005), (-0.5, 7.5, 0.005), "asphalt")
    for x in (2.3, 4.7):    # brass guide lines, most of them prised up
        y = -0.5
        while y < 7.0:
            if rng.random() < 0.7:
                m.quad((x - 0.07, y, 0.026), (x + 0.07, y, 0.026), (x + 0.07, y + 0.95, 0.026), (x - 0.07, y + 0.95, 0.026), "brass")
            y += 1.0
    for _ in range(5):      # cracks
        x, y = rng.uniform(0.5, 6.5), rng.uniform(0.3, 6.7)
        turn = rng.uniform(0, 180)
        for k in range(4):
            turn += rng.uniform(-50, 50)
            nx, ny = x + math.cos(math.radians(turn)) * 0.45, y + math.sin(math.radians(turn)) * 0.45
            if not (0.1 < nx < 6.9 and -0.4 < ny < 7.4):
                break
            m.box(((x + nx) / 2, (y + ny) / 2, 0.026), (0.48, 0.035, 0.006), "black", 0, turn=turn)
            x, y = nx, ny
    for _ in range(6):      # weeds in the joints
        x, y = rng.choice(xs[1:-1]), rng.uniform(0, 7)
        for k in range(4):
            m.rod((x + rng.uniform(-0.12, 0.12), y + rng.uniform(-0.12, 0.12), 0.0),
                  (x + rng.uniform(-0.2, 0.2), y + rng.uniform(-0.2, 0.2), rng.uniform(0.08, 0.2)), 0.025, "leaf", 4, top=0.0)
    # Balustrades: a kerb, posts and a rail, mirrored in plan but broken differently.
    for x, gone, inward in ((-0.3, {3}, 1), (7.3, {1, 2}, -1)):
        m.box((x, 3.5, 0.2), (0.4, 8.0, 0.4), "concrete_dark", 0.05)
        for i in range(5):
            y = 0.1 + i * 1.7
            if i in gone:
                m.box((x, y, 0.55), (0.24, 0.24, 0.35), "concrete", 0.04, turn=(rng.uniform(-9, 9), rng.uniform(-9, 9), 0))
                m.rod((x, y, 0.7), (x + 0.02 * inward, y + 0.12, 0.98), 0.018, "rust", 4)
                m.box((x + 0.35 * inward, y + 0.2, 0.1), (0.3, 0.75, 0.2), "concrete", 0.04, turn=rng.uniform(-30, 30))
                continue
            m.box((x, y, 0.65), (0.3, 0.3, 0.55), "concrete", 0.05)
        for i in range(4):
            y = 0.1 + i * 1.7
            if i not in gone and i + 1 not in gone:
                m.box((x, y + 0.85, 1.0), (0.34, 1.98, 0.18), "concrete", 0.04)
        # A dead lamp plinth at the middle of each side.
        m.box((x + 0.02 * inward, 3.5, 0.62), (0.44, 0.7, 1.24), "concrete_dark", 0.06)
        m.box((x + 0.02 * inward, 3.5, 1.33), (0.42, 0.8, 0.16), "concrete", 0.04)
        m.lathe((x + 0.02 * inward, 3.5, 1.4), [(0.16, 0), (0.09, 0.18), (0.14, 0.24)], "brass", 8)
        m.box((x + 0.25 * inward, 3.5, 0.75), (0.04, 0.4, 0.5), "panels", 0)
    for _ in range(9):
        x = rng.choice((0.15, 6.85)) + rng.uniform(-0.2, 0.2)
        m.box((x, rng.uniform(0, 7), 0.06), (rng.uniform(0.12, 0.35), rng.uniform(0.1, 0.3), 0.1),
              rng.choice(("concrete", "concrete_dark", "rust")), 0, turn=rng.uniform(0, 90))
    return m


def causeway_lamp():
    """Six metres of ceremony with the light long gone, and a salvager's tin can hung where it was."""
    m = nk.Model("causeway_lamp", 82)
    m.push((0.5, 0.5, 0))
    m.box((0, 0, 0.22), (1.9, 1.9, 0.44), "concrete_dark", 0.08)
    m.box((0, 0, 0.62), (1.45, 1.45, 0.36), "concrete", 0.07)
    m.box((0, 0, 1.45), (1.05, 1.05, 1.3), "concrete_dark", 0.08, taper=0.9)
    m.sign("poster_concord", (0, -0.535, 1.4), width=0.55, housing=None, power=0)
    m.box((0, 0, 2.2), (1.2, 1.2, 0.2), "concrete", 0.05)
    m.box((0, 0, 3.55), (0.66, 0.66, 2.5), "concrete", 0.06, taper=0.6)
    for s in (-1, 1):
        for a in (0, 90):
            m.push((0, 0, 0), a)
            m.prism([(s * 0.2, 2.3), (s * 0.55, 2.3), (s * 0.22, 3.5)][::s], 0.12, "concrete_dark", (0, -0.06, 0), axis="y")
            m.pop()
    m.cyl((0, 0, 4.88), 0.3, 0.16, "brass", sides=8)
    # The crown: four prongs round an empty, cracked lantern.
    for k in range(4):
        a = k * math.pi / 2 + math.pi / 4
        c, s = math.cos(a), math.sin(a)
        top = (c * 0.55, s * 0.55, 5.75 if k != 2 else 5.25)
        m.rod((c * 0.2, s * 0.2, 4.9), (c * 0.62, s * 0.62, 5.3), 0.07, "brass", 5)
        m.rod((c * 0.62, s * 0.62, 5.3), top, 0.06, "brass", 5, top=0.02)
    m.lathe((0, 0, 4.96), [(0.16, 0), (0.36, 0.3)], "composite", 7)
    for a in (0, 1, 3, 4):
        t, u = a / 7 * math.tau, (a + 0.85) / 7 * math.tau
        high = 5.66 - 0.1 * (a % 3)
        m.quad((math.cos(t) * 0.36, math.sin(t) * 0.36, 5.26), (math.cos(u) * 0.36, math.sin(u) * 0.36, 5.26),
               (math.cos(u) * 0.3, math.sin(u) * 0.3, high), (math.cos(t) * 0.26, math.sin(t) * 0.26, high - 0.18), "composite", True)
    m.cyl((0, 0, 5.75), 0.28, 0.12, "gunmetal", sides=8, top=0.1)
    m.rod((0, 0, 5.8), (0.06, 0, 6.15), 0.035, "gunmetal", 4)
    # What the town did to it.
    m.cable((0.3, -0.3, 4.9), (0.55, -0.6, 3.6), 0.1, 0.02)
    m.cyl((0.55, -0.6, 3.45), 0.14, 0.28, "rust", sides=8)
    m.ball((0.55, -0.6, 3.33), 0.09, "flicker:amber*5", 6, 4)
    m.halo((0.55, -0.75, 3.35), 0.9, "amber", 0.35)
    for z in (2.75, 2.85):
        m.box((0, 0, z), (0.66, 0.66, 0.06), "cloth_red", 0)
    m.quad((0.34, -0.34, 2.75), (0.5, -0.4, 2.0), (0.62, -0.3, 2.05), (0.34, -0.2, 2.8), "cloth_red", True)
    m.box((-0.7, -0.75, 0.55), (0.3, 0.3, 0.35), "plastic_blue", 0.04, turn=20)
    return m.pop()


def statue_resident():
    """'Home is up': a Concord family twelve metres high, faceless and smiling in the pose. The smallest one is gone."""
    m = nk.Model("statue_resident", 83)
    m.push((1.5, 1.5, 0))
    # Plinth: three steps and the slogan's place.
    m.box((0, 0, 0.22), (3.9, 3.9, 0.44), "concrete_dark", 0.08)
    m.box((0, 0, 0.66), (3.4, 3.2, 0.44), "concrete", 0.07)
    m.box((0, 0.1, 1.65), (3.0, 2.5, 1.55), "concrete_dark", 0.09)
    m.box((0, 0.1, 2.53), (3.3, 2.8, 0.22), "concrete", 0.05)
    m.sign("way_concord", (0, -1.2, 1.75), width=2.3, power=0, housing="rust", depth=0.08)
    base = 2.64

    def figure(x, y, h, turn, arm_up=False):
        """A smooth civic person `h` metres tall."""
        m.push((x, y, base), turn)
        u = h / 9.0
        for s in (-1, 1):
            m.box((s * 0.34 * u, 0, 1.9 * u), (0.54 * u, 0.62 * u, 3.8 * u), "plaster", 0.12 * u, taper=1.1)
            m.box((s * 0.34 * u, -0.2 * u, 0.14 * u), (0.6 * u, 1.0 * u, 0.28 * u), "concrete", 0.05)
        m.box((0, 0, 3.7 * u), (1.45 * u, 0.82 * u, 1.3 * u), "plaster", 0.2 * u, taper=0.82)
        m.box((0, 0, 5.5 * u), (1.2 * u, 0.74 * u, 2.5 * u), "plaster", 0.22 * u, taper=1.4)
        m.box((0, 0, 7.0 * u), (0.45 * u, 0.45 * u, 0.5 * u), "plaster", 0.08 * u)
        m.ball((0, -0.03 * u, 7.95 * u), 0.82 * u, "plaster", 12, 8, 1.18)
        # A smooth mask and the only feature: the smile.
        m.box((0, -0.68 * u, 7.95 * u), (0.95 * u, 0.3 * u, 1.3 * u), "composite", 0.28 * u)
        for k in range(-2, 3):
            m.box((k * 0.14 * u, -0.845 * u, (7.62 + abs(k) * abs(k) * 0.035) * u), (0.15 * u, 0.03 * u, 0.07 * u), "concrete_dark", 0)
        m.pop()

    def limb(a, b, r0, r1):
        m.rod(a, b, r0, "plaster", 7, top=r1)
        m.ball(b, r1 * 1.15, "plaster", 7, 4)

    # Father (west), mother (east), an elder child between; a gap and two small feet where the youngest stood.
    figure(-0.85, 0.35, 9.4, 4)
    figure(0.95, 0.45, 8.7, -5)
    figure(-0.05, -0.6, 5.4, 0)
    # Father: outer arm lifted toward the tower, inner round the child.
    limb((-1.75, 0.35, base + 6.6), (-2.05, -0.1, base + 8.2), 0.3, 0.22)
    limb((-2.05, -0.1, base + 8.2), (-1.75, -0.6, base + 9.9), 0.22, 0.14)
    limb((-0.1, 0.2, base + 6.5), (0.15, -0.35, base + 4.9), 0.3, 0.2)
    limb((0.15, -0.35, base + 4.9), (-0.1, -0.85, base + 4.3), 0.2, 0.15)
    # Mother: a hand on the child's shoulder, the other reaching down to nobody.
    limb((0.2, 0.4, base + 6.0), (0.3, -0.2, base + 4.6), 0.27, 0.19)
    limb((0.3, -0.2, base + 4.6), (0.2, -0.65, base + 4.1), 0.19, 0.14)
    limb((1.75, 0.45, base + 6.0), (1.9, 0.05, base + 4.2), 0.27, 0.18)
    limb((1.9, 0.05, base + 4.2), (1.45, -0.75, base + 3.1), 0.18, 0.13)
    # The child's arms.
    for s in (-1, 1):
        limb((-0.05 + s * 0.5, -0.6, base + 3.6), (-0.05 + s * 0.75, -0.75, base + 2.3), 0.16, 0.11)
    # The missing one: two shoes, the snapped pins, and a candle jar left for them.
    for s in (-0.17, 0.17):
        m.box((0.95 + s, -0.85, base + 0.09), (0.24, 0.45, 0.18), "concrete", 0.05)
        m.rod((0.95 + s, -0.78, base + 0.18), (0.95 + s * 1.4, -0.78, base + 0.5 + s), 0.035, "rust", 5)
    m.cyl((0.95, -1.2, base + 0.14), 0.09, 0.26, "glass", sides=7)
    m.box((0.95, -1.2, base + 0.14), (0.07, 0.07, 0.14), "flicker:amber*6", 0)
    m.halo((0.95, -1.3, base + 0.2), 0.8, "amber", 0.4)
    # Moss on the shoulders and the steps, ivy up one leg.
    rng = m.rng

    def moss(x, y, z, r, n):
        for _ in range(n):
            m.ball((x + rng.uniform(-r, r), y + rng.uniform(-r, r) * 0.6, z + rng.uniform(-0.05, 0.08)), rng.uniform(0.12, 0.28),
                   rng.choice(("leaf", "leaf_dry")), 6, 3, 0.4)

    moss(-1.55, 0.35, base + 6.95, 0.35, 8)
    moss(1.55, 0.4, base + 6.45, 0.3, 6)
    moss(-0.85, 0.4, base + 9.55, 0.3, 3)
    moss(-1.4, -1.4, 0.9, 0.5, 10)
    moss(1.6, -1.6, 0.5, 0.35, 6)
    moss(1.2, -1.1, base, 0.3, 4)
    for k in range(16):
        z = base + k * 0.3
        m.ball((1.28 + math.sin(k * 0.9) * 0.3, 0.45 - 0.42 + math.cos(k * 0.9) * 0.12, z), 0.17 - k * 0.004, "leaf", 6, 3, 0.7)
    # The washing line, from the father's raised hand to a pole on the corner.
    hand, pole = Vector((-1.75, -0.66, base + 9.8)), Vector((1.85, -1.85, 9.4))
    m.rod((1.85, -1.85, 0.44), pole, 0.07, "wood", 5)
    sag = 0.9
    m.cable(hand, pole, sag, 0.03, steps=14)
    for t, c, w, h in ((0.3, "tarp_orange", 0.8, 1.25), (0.52, "cloth_cream", 1.2, 1.7), (0.71, "cloth_red", 0.65, 1.1), (0.86, "tarp_blue", 0.55, 0.7)):
        a = hand.lerp(pole, t - 0.06 * w) - Vector((0, 0, 4 * sag * t * (1 - t)))
        b = hand.lerp(pole, t + 0.06 * w) - Vector((0, 0, 4 * sag * t * (1 - t)))
        drop = Vector((0.04, -0.25, -h))
        m.quad(a + drop, b + drop * 0.92, b, a, c, True)
    return m.pop()


def gate_banner():
    """An eight metre drop banner between two posts, ripped, still selling."""
    m = nk.Model("gate_banner", 84)
    for x in (-0.3, 2.3):
        m.box((x, 0, 0.2), (0.4, 0.8, 0.4), "concrete_dark", 0.05)
        m.rod((x, 0, 0.3), (x, 0, 8.6), 0.11, "gunmetal", 8, top=0.07)
        m.ball((x, 0, 8.68), 0.13, "brass", 8, 5)
    m.rod((-0.4, 0, 8.3), (2.4, 0, 8.3), 0.07, "gunmetal", 6)
    # Cloth: a header, the printed middle, then tatters.
    m.quad((-0.15, -0.02, 6.9), (2.15, -0.02, 6.9), (2.15, -0.02, 8.25), (-0.15, -0.02, 8.25), "cloth_red", True)
    m.sign("poster_concord", (1.0, -0.06, 5.35), width=2.1, height=3.1, power=0, housing=None)
    m.quad((2.05, 0.0, 6.9), (-0.05, 0.0, 6.9), (-0.05, 0.0, 3.8), (2.05, 0.0, 3.8), "cloth_cream")
    m.quad((-0.05, -0.0, 3.8), (2.05, -0.0, 3.8), (2.05, -0.0, 6.9), (-0.05, -0.0, 6.9), "cloth_cream")
    heights = (3.0, 1.4, 2.6, 0.8, 2.2, 3.2, 1.9)
    w = 2.1 / len(heights)
    for i, low in enumerate(heights):
        x = -0.05 + i * w
        twist = m.rng.uniform(-0.12, 0.12)
        m.quad((x + 0.03 + twist, -0.02 + twist, low), (x + w * 0.8 + twist, -0.02 - twist, low + 0.25),
               (x + w, -0.02, 3.82), (x, -0.02, 3.82), "cloth_red" if i % 3 else "cloth_cream", True)
    # A torn corner flapped over, a patch, ties that came loose.
    m.quad((1.35, -0.14, 5.9), (2.0, -0.3, 6.2), (2.14, -0.08, 6.9), (1.5, -0.08, 6.9), "cloth_red", True)
    m.sign("graffiti_2", (0.75, -0.1, 4.3), width=1.3, housing=None, power=0)
    for x in (-0.3, 2.3):
        m.cable((x, 0, 6.9), (x * 0.5 + 0.5, -0.02, 7.6), 0.1, 0.02)
        m.cable((x, 0, 3.8), (x + 0.15, -0.15, 1.9), 0.05, 0.015)
    m.sign("sticker_no", (-0.3, -0.12, 1.5), width=0.3, housing=None, power=0)
    return m


# -- the skyline ring ---------------------------------------------------------------------------------------------------

def windows_on(m, x, y, z0, z1, width, lit=0.25, facing="-y", light="warm"):
    """A far field of rooms on one face: cells of about 3 x 4 m."""
    at = (x, y, (z0 + z1) / 2)
    m.window(at, width, z1 - z0, facing, (max(round(width / 3.2), 1), max(round((z1 - z0) / 4.2), 1)), light, None, lit)


def block(m, x, y, z0, z1, w, d, lit=0.2, surface="panels_dark", sides=True, light="warm"):
    """A storeyed mass with glass on the faces that are seen."""
    m.box((x, y, (z0 + z1) / 2), (w, d, z1 - z0), surface, 0)
    if lit:
        windows_on(m, x, y - d / 2 - 0.25, z0 + 1.5, z1 - 1.5, w - 3, lit, light=light)
        if sides:
            for s in (-1, 1):
                windows_on(m, x + s * (w / 2 + 0.25), y, z0 + 1.5, z1 - 1.5, d - 3, lit, "+x" if s > 0 else "-x", light)


def beacon(m, x, y, z, size=1.8):
    m.box((x, y, z), (size, size, size), "pulse:red*7", 0)


def far(name, seed):
    return Big(name, seed, grime=0, ao=False)


def far_ziggurat():
    m = far("far_ziggurat", 101)
    steps = ((0, 30, 74), (30, 54, 58), (54, 76, 43), (76, 95, 30), (95, 108, 18))
    for z0, z1, w in steps:
        block(m, 0, 0, z0, z1, w, w * 0.6, 0.18)
        m.box((0, 0, z1), (w + 3, w * 0.6 + 3, 1.6), "concrete", 0)
    for s in (-1, 1):
        m.prism([(s * 37, 0), (s * 44, 0), (s * 37, 48)][::s], 5.0, "concrete_dark", (0, -24, 0), axis="y")
    m.box((0, -22.7, 45), (4, 1.5, 90), "black", 0)
    m.box((0, 0, 114), (6, 6, 10), "concrete_dark", 0, taper=0.4)
    m.rod((0, 0, 118), (0, 0, 127), 0.6, "gunmetal", 4)
    beacon(m, 0, 0, 127)
    m.box((0, -23.6, 12), (1.6, 0.4, 22), "glow:amber*4", 0)
    return m


def far_slab():
    m = far("far_slab", 102)
    block(m, -4, 0, 0, 138, 40, 18, 0.22)
    block(m, -12, 0, 138, 150, 18, 14, 0.15)
    block(m, 21, 2, 0, 74, 12, 14, 0.3)
    m.box((-4, 0, 140), (44, 21, 3), "concrete", 0)
    for x in (-24, -4, 16):
        m.box((x, -9.8, 69), (2, 1.6, 138), "concrete_dark", 0)
    # The blade: a vertical sign the height of a street, on arms off the west edge.
    m.box((-29.5, -6, 86), (8.4, 2.2, 84), "black", 0)
    m.sign("blade_hotel", (-29.5, -7.3, 86), width=8, height=80, power=2.2, housing=None)
    for z in (50, 90, 122):
        m.box((-25, -6, z), (4, 1, 1), "gunmetal", 0)
    for x, h in ((-20, 12), (-15, 7), (8, 9)):
        m.rod((x, 0, 141), (x, 0, 141 + h), 0.45, "gunmetal", 4)
    m.cyl((6, 0, 146), 6, 8, "rust", sides=8)
    beacon(m, -20, 0, 154)
    return m


def far_twins():
    m = far("far_twins", 103)
    for s, top in ((-1, 170), (1, 148)):
        lean = -s * 5.0      # toward each other
        m.push((s * 27, 0, 0))
        m._at = m._at @ nk._turn((0, lean, 0)).to_4x4()
        block(m, 0, 0, 0, top * 0.72, 20, 18, 0.22)
        block(m, -s * 1.5, 0, top * 0.72, top - 8, 15, 15, 0.16)
        m.box((-s * 1.5, 0, top - 4), (15, 15, 8), "concrete_dark", 0, taper=0.45)
        for z in (top * 0.36, top * 0.72):
            m.box((0, 0, z), (23, 21, 2.4), "concrete", 0)
        m.rod((-s * 1.5, 0, top), (-s * 1.5, 0, top + 14), 0.55, "gunmetal", 4)
        beacon(m, -s * 1.5, 0, top + 14)
        m.pop()
    # The bridge, high up, a span of it missing.
    m.box((-7.5, 0, 100), (20, 8, 8), "panels", 0, turn=(0, 3, 0))
    m.box((12.5, 0, 101), (11, 8, 8), "panels", 0, turn=(0, -5, 0))
    windows_on(m, -7.5, -4.4, 98, 102.5, 17, 0.6, light="cyan")
    for x in (2.5, 4.5, 6):
        m.cable((x, 0, 97), (x + 1, 0, 68 + x * 2), 2.0, 0.3, steps=4)
    return m


def far_needle():
    m = far("far_needle", 104)
    block(m, 0, 0, 0, 30, 30, 26, 0.3)
    block(m, 0, 0, 30, 96, 16, 16, 0.22)
    block(m, 0, 0, 96, 150, 11, 11, 0.2)
    m.box((0, 0, 166), (7, 7, 32), "panels_dark", 0, taper=0.35)
    m.rod((0, 0, 180), (0, 0, 220), 1.1, "gunmetal", 5, top=0.3)
    for s in (-1, 1):
        for x0, z1 in ((14, 90), (8, 138)):
            m.prism([(s * x0, 30), (s * (x0 + 4), 30), (s * (x0 - 3), z1)][::s], 2.0, "concrete_dark", (0, -1, 0), axis="y")
    for z, r in ((100, 13), (132, 10)):
        m.cyl((0, 0, z), r, 4, "concrete", sides=10)
        m.cyl((0, 0, z + 2.6), r - 1.5, 1.2, "glow:warm*2", sides=10)
    for z in (182, 200, 220):
        beacon(m, 0, 0, z, 2.2)
    m.box((0, -6, 63), (1.2, 0.5, 60), "glow:cyan*4", 0)
    return m


def far_stack():
    """Homes on homes: no two the same, none of them straight."""
    m = far("far_stack", 105)
    rng = m.rng
    block(m, 0, 4, 0, 22, 66, 24, 0.3, "concrete_dark")
    z = 22.0
    wide = 60.0
    while z < 84:
        h = rng.uniform(10, 15)
        x = -wide / 2
        while x < wide / 2 - 6:
            w = min(rng.uniform(11, 21), wide / 2 - x)
            top = h * rng.uniform(0.75, 1.0)
            block(m, x + w / 2 + rng.uniform(-1.5, 1.5), rng.uniform(-3, 3), z, z + top, w, rng.uniform(13, 19),
                  rng.uniform(0.2, 0.38), rng.choice(("corrugated", "corrugated_rust", "panels", "plaster", "corrugated_blue")), False)
            x += w
        z += h * 0.9
        wide -= rng.uniform(9, 14)
    block(m, -6, 0, z - 2, 100, 10, 10, 0.3, "panels", False)
    m.sign("board_volt", (5, -12.0, 47), width=22, power=1.5, housing="black", depth=0.8)
    for x in (-25, -9, 8, 23):
        m.rod((x, 0, 60), (x + rng.uniform(-3, 3), 0, rng.uniform(88, 100)), 0.4, "gunmetal", 4)
    for a, b in (((-31, -10, 40), (-6, -6, 92)), ((31, -10, 46), (-6, -6, 92)), ((-33, -8, 22), (8, -12, 60))):
        m.cable(a, b, 5.0, 0.35, steps=8)
    beacon(m, -6, 0, 101)
    return m


def far_dome():
    """A great glazed dome, a wedge out of it and the ribs standing bare."""
    m = far("far_dome", 106)
    block(m, 0, 0, 0, 24, 86, 60, 0.25, "concrete_dark")
    m.cyl((0, 0, 27), 39, 6, "concrete", sides=20)
    radius, n, rings = 36.0, 20, 6
    for k in range(n):
        a0, a1 = k / n * math.tau, (k + 1) / n * math.tau
        for r in range(rings):
            e0, e1 = r / rings * math.pi / 2, (r + 1) / rings * math.pi / 2

            def p(a, e, out=1.0):
                return (math.cos(a) * math.cos(e) * radius * out, math.sin(a) * math.cos(e) * radius * out, 30 + math.sin(e) * radius * 1.3)

            broken = k in (13, 14, 15) and r >= 1 + (k != 14) or (k == 16 and r >= 4) or (k == 12 and r >= 3)
            if not broken:
                ring = [p(a0, e0), p(a1, e0), p(a1, e1)] + ([p(a0, e1)] if r < rings - 1 else [])
                m.face([Vector(q) for q in ring], *m.surface("panels" if (k + r) % 7 else "rust")[:2])
            if k % 2 == 0 or broken:
                m.rod(p(a0, e0, 1.02), p(a0, e1, 1.02), 0.7, "concrete", 4, cap=False)
            if broken and r % 2:
                m.rod(p(a0, e0, 1.02), p(a1, e0, 1.02), 0.5, "gunmetal", 4, cap=False)
    m.ball((0, 0, 30), 20, "glow:amber*1", 10, 4, 0.55, half=True)
    for k in (1, 4, 7, 10, 18):
        a = (k + 0.5) / n * math.tau
        m.box((math.cos(a) * 34.2, math.sin(a) * 34.2, 45), (0.8, 7.0, 3.2), "glow:warm*2", 0, turn=math.degrees(a))
    m.rod((0, 0, 75), (0, 0, 86), 0.8, "gunmetal", 5)
    beacon(m, 0, 0, 86)
    return m


def far_wreck():
    """Snapped two thirds up, the top still hanging by its bones."""
    m = far("far_wreck", 107)
    rng = m.rng
    block(m, 0, 0, 0, 78, 30, 24, 0.17)
    block(m, -5, 0, 78, 90, 20, 24, 0.12)
    # Bare floors sticking out of the break.
    for k in range(6):
        z = 84 + k * 6.5
        w = 24 - k * 3.4
        m.box((-15 + w / 2 + rng.uniform(-1, 1), 0, z), (w, 24 - k * 2, 1.3), "concrete", 0, turn=(rng.uniform(-6, 6), rng.uniform(-3, 7), 0))
        m.box((-14, -10 + k, z - 3), (1.4, 1.4, 7), "concrete_dark", 0)
    for x, h in ((-13, 140), (-9, 124), (-4, 112)):
        m.rod((x, -6, 88), (x + rng.uniform(-3, 2), -6, h), 0.5, "rust", 4)
    # The fallen head, tipped against what is left.
    m.push((14, 0, 80))
    m._at = m._at @ nk._turn((0, 34, 0)).to_4x4()
    block(m, 4, 0, 0, 40, 22, 20, 0.08)
    m.box((4, 0, 41), (25, 23, 2), "concrete", 0)
    m.pop()
    for k in range(5):
        m.box((rng.uniform(8, 20), -13, rng.uniform(62, 82)), (rng.uniform(3, 9), 1, rng.uniform(1, 2)), "rust", 0, turn=(0, rng.uniform(-60, 60), 0))
    for a, b in (((-6, -12, 88), (8, -12, 84)), ((10, -11, 90), (20, -12, 30)), ((-13, -6, 140), (-15, -12, 82))):
        m.cable(a, b, 7.0, 0.35, 2, steps=7)
    m.box((-9, -12.6, 40), (1.4, 0.4, 26), "flicker:amber*4", 0)
    beacon(m, -13, -6, 141)
    return m


def far_crane():
    """A tower crane left on top of what it never finished."""
    m = far("far_crane", 108)
    block(m, -10, 0, 0, 52, 34, 26, 0.15, "concrete_dark")
    for k in range(4):
        m.box((-10, 0, 56 + k * 7), (34 - k * 3, 26, 1.2), "concrete", 0)
        for x in (-24 + k * 1.5, -10, 4 - k * 1.5):
            for y in (-11, 11):
                m.box((x, y, 53 + k * 7), (1.2, 1.2, 6), "concrete_dark", 0)
    # Lattice mast.
    for dx in (-2.5, 2.5):
        for dy in (-2.5, 2.5):
            m.rod((14 + dx, dy, 0), (14 + dx, dy, 112), 0.4, "paint_yellow", 4)
    for k in range(16):
        z = k * 7
        s = 1 if k % 2 else -1
        m.rod((14 - 2.5 * s, -2.5, z), (14 + 2.5 * s, -2.5, z + 7), 0.25, "rust", 4, cap=False)
        m.box((14, -2.5, z), (5.4, 0.4, 0.4), "paint_yellow", 0)
    # Jib, counter jib, the king post and stays.
    for z in (112, 116):
        m.rod((-42, 0, z), (36, 0, z), 0.55, "paint_yellow", 4)
    for k in range(20):
        x = -42 + k * 3.9
        m.rod((x, 0, 112 if k % 2 else 116), (x + 3.9, 0, 116 if k % 2 else 112), 0.25, "paint_yellow", 4, cap=False)
    m.box((31, 0, 110), (9, 5, 6), "concrete", 0)
    m.box((14, -3.4, 108.5), (5, 3, 5), "paint_grey", 0)
    windows_on(m, 14, -5.1, 107, 110, 4, 1.0)
    m.rod((14, 0, 116), (14, 0, 130), 0.6, "paint_yellow", 4)
    for x in (-40, 30):
        m.rod((14, 0, 130), (x, 0, 116), 0.2, "gunmetal", 4)
    m.rod((-32, 0, 112), (-32, 0, 72), 0.18, "gunmetal", 4)
    m.box((-32, 0, 70), (9, 4, 3), "rust", 0, turn=(0, 9, 0))
    beacon(m, 14, 0, 131)
    beacon(m, -42, 0, 117.5)
    return m


def far_arch():
    """A piece of something that was once a whole ring."""
    m = far("far_arch", 109)
    rng = m.rng
    cx, cz, r = 0.0, 76.0, 74.0
    n = 30
    for i in range(n):
        a = math.radians(-60 + i * 300 / n + 5)
        if i in (19, 20, 21, 22) or a > math.radians(232):
            continue
        x, z = cx + math.cos(a) * r, cz + math.sin(a) * r
        turn = (0, -math.degrees(a) + 90, 0)
        m.box((x, 0, z), (r * math.radians(300 / n) * 1.03, 13, 14 - (i % 3)), "panels_dark" if i % 4 else "panels", 0, turn=turn)
        m.box((cx + math.cos(a) * (r + 8), 0, cz + math.sin(a) * (r + 8)), (6, 15, 2.2), "concrete", 0, turn=turn)
        if i % 3 == 0 and z > 6:
            m.box((cx + math.cos(a) * (r - 7.4), -5, cz + math.sin(a) * (r - 7.4)), (5.0, 1.0, 0.9), "glow:warm*2", 0, turn=turn)
    # Broken ends: torn ribs and hanging lines.
    for deg, way in ((134, 1), (171, -1)):
        a = math.radians(deg)
        x, z = cx + math.cos(a) * r, cz + math.sin(a) * r
        for k in range(4):
            m.rod((x, -5 + k * 3.4, z), (x - way * rng.uniform(5, 14), -5 + k * 3.4, z + rng.uniform(-8, 6)), 0.6, "rust", 4)
        m.cable((x, -6, z), (x + rng.uniform(-10, 10), -6, z - rng.uniform(25, 45)), 3.0, 0.4, steps=5)
    # The stumps it stands on.
    block(m, 39, 0, 0, 22, 26, 20, 0.22, "concrete_dark")
    block(m, -41, 0, 0, 34, 22, 20, 0.2, "concrete_dark")
    # One light on.
    m.box((74, -7.6, 76), (7, 1.5, 7), "black", 0)
    m.box((74, -8.6, 76), (4.6, 0.5, 4.6), "glow:cyan*7", 0)
    beacon(m, 0, 0, 158.5)
    return m


def far_billboard():
    m = far("far_billboard", 110)
    for x in (-24, 0, 24):
        m.box((x, 2, 23), (3.5, 3.5, 46), "concrete_dark", 0, taper=0.8)
        m.rod((x, 2, 46), (x, 2, 84), 0.9, "gunmetal", 4)
    for x0 in (-24, 0):
        m.rod((x0, 2, 8), (x0 + 24, 2, 34), 0.45, "rust", 4, cap=False)
        m.rod((x0 + 24, 2, 8), (x0, 2, 34), 0.45, "rust", 4, cap=False)
    m.box((0, 0.2, 64), (78, 3, 40), "black", 0)
    m.sign("board_halcyon", (0, -1.6, 64), width=74, power=1.8, housing=None)
    for z in (43, 85):
        m.box((0, -2, z), (82, 3, 1.4), "gunmetal", 0)
    for x in (-30, -10, 12, 31):
        m.box((x, -6, 42), (3, 1.6, 1.4), "glow:white*4", 0)
        m.rod((x, 0, 43), (x, -6, 42), 0.3, "gunmetal", 4)
    m.box((-31, -2.0, 79), (11, 0.6, 8), "black", 0, turn=(0, 17, 0))
    for x in (-36, 20, 36):
        m.rod((x, 2, 85), (x, 2, 90), 0.4, "gunmetal", 4)
    block(m, 30, 8, 0, 24, 22, 14, 0.3)
    block(m, -28, 8, 0, 16, 18, 14, 0.35)
    beacon(m, 36, 2, 90)
    beacon(m, -36, 2, 90)
    return m


MODELS = [tower_front, tower_far, tower_beacon, causeway_8, causeway_lamp, statue_resident, gate_banner,
          far_ziggurat, far_slab, far_twins, far_needle, far_stack, far_dome, far_wreck, far_crane, far_arch, far_billboard]

if __name__ == "__main__":
    builders = {f.__name__: f for f in MODELS}
    builders.update({"tower_band_%d" % i: band(i) for i in range(1, 6)})
    nk.run("tower", builders)
