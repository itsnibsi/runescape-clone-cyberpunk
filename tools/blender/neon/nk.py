"""The neon salvage kit's shared builder: every new model is made of these pieces, so they all look like one world.

A kit is a script beside this one (`street.py`, `buildings.py`, ...) that imports `nk`, makes `Model`s and saves them:

    import os, sys; sys.path.insert(0, os.path.dirname(__file__))
    import nk
    m = nk.Model("street_lamp", seed=1)
    m.cyl((0, 0, 2.5), 0.08, 5.0, "gunmetal")
    m.save("street")                      # client/models/neon/street/street_lamp.glb

    blender -b --python tools/blender/neon/street.py -- [name ...]     # only these models, or all of them

Metres, Z up, front facing -Y, origin in the middle of the south-west tile of the footprint. See docs/design/neon-kit.md.

How it reaches the screen: five materials by name, swapped for the shared ones at import (`client/tools/neon_import.gd`).
`nk_main` reads its colour from the vertices and what it is made of from the UV (surface class, parameter), so a whole model
is one draw and a whole street can be batched. `nk_window` is glass with rooms behind it, `nk_sign` cuts signs and screens
out of one atlas, `nk_holo` is light hanging in the air, `nk_glow` the halo and the pool under a lamp.
"""

import json
import math
import random
import struct
import sys
from array import array
from pathlib import Path

from mathutils import Euler, Matrix, Vector
from mathutils.bvhtree import BVHTree
from mathutils.geometry import tessellate_polygon

ROOT = Path(__file__).resolve().parents[3]
MODELS = ROOT / "client" / "models" / "neon"
ATLAS = json.loads((MODELS / "materials" / "signs.json").read_text()) if (MODELS / "materials" / "signs.json").exists() else {}

# Surface classes, as `nk_main.gdshader` numbers them.
MATTE, PAINT, METAL, RUST, PLASTIC, CLOTH, GLASS, WOOD = range(8)
BRICK, CORRUGATED, PANELS, TILES = 8, 9, 10, 11
GLOW, FLICKER, PULSE, SCREEN = 12, 13, 14, 15

# name: (class, [sRGB shades to pick from])
SURFACES = {
    # structure
    "concrete": (MATTE, ["#6E7276", "#666A6E", "#74777A"]),
    "concrete_dark": (MATTE, ["#454A50", "#3D4248", "#4C5157"]),
    "asphalt": (MATTE, ["#2B3036", "#272C31"]),
    "plaster": (MATTE, ["#7C7A73", "#6F6E69", "#86837A"]),
    "plaster_teal": (MATTE, ["#3F5B5C", "#486566"]),
    "plaster_rose": (MATTE, ["#74504C", "#7E5852"]),
    "brick": (BRICK, ["#5E3F38", "#543833"]),
    "brick_dark": (BRICK, ["#3C3436", "#35302F"]),
    "tiles_white": (TILES, ["#A9ADA8", "#9EA39F"]),
    "tiles_teal": (TILES, ["#2F5A5C", "#2A5053"]),
    "corrugated": (CORRUGATED, ["#5B636A", "#525A61"]),
    "corrugated_rust": (CORRUGATED, ["#6A4433", "#5C3B2E"]),
    "corrugated_blue": (CORRUGATED, ["#31495C", "#2B4153"]),
    "corrugated_ochre": (CORRUGATED, ["#86682F", "#7A5E2C"]),
    "corrugated_green": (CORRUGATED, ["#3E5546", "#374C3F"]),
    "panels": (PANELS, ["#4A5159", "#434A52"]),
    "panels_dark": (PANELS, ["#262B31", "#20252B"]),
    "panels_white": (PANELS, ["#C9CBC4", "#BEC1BB"]),
    "panels_olive": (PANELS, ["#565B45", "#4E533F"]),
    # metal
    "steel": (METAL, ["#6B737B", "#616970"]),
    "gunmetal": (METAL, ["#30353B", "#2A2F35"]),
    "black": (METAL, ["#16191D", "#121519"]),
    "galv": (METAL, ["#87909A", "#7C858E"]),
    "copper": (METAL, ["#A8623A", "#94532F"]),
    "brass": (METAL, ["#A88543", "#97763A"]),
    "rust": (RUST, ["#59483D", "#6A4A38", "#4E3D34"]),
    # paint over metal
    "paint_red": (PAINT, ["#8E2F27", "#7F2A24"]),
    "paint_orange": (PAINT, ["#B65A22", "#A5501F"]),
    "paint_yellow": (PAINT, ["#C0912A", "#AF8426"]),
    "paint_green": (PAINT, ["#4A6350", "#425847"]),
    "paint_teal": (PAINT, ["#23686B", "#1E5C5F"]),
    "paint_blue": (PAINT, ["#2E4A6B", "#28425F"]),
    "paint_white": (PAINT, ["#B9BCB6", "#ADB0AB"]),
    "paint_grey": (PAINT, ["#4E555C", "#474E55"]),
    "paint_black": (PAINT, ["#1C2025", "#181B20"]),
    "paint_pink": (PAINT, ["#A84F7E", "#98476F"]),
    "paint_purple": (PAINT, ["#4B3A66", "#43345C"]),
    # soft and small
    "composite": (PLASTIC, ["#C9CBC4", "#BFC2BC"]),
    "plastic_black": (PLASTIC, ["#1A1D21", "#15181B"]),
    "plastic_blue": (PLASTIC, ["#2C5A86", "#264F77"]),
    "plastic_red": (PLASTIC, ["#9A2F2C", "#8A2A28"]),
    "plastic_yellow": (PLASTIC, ["#C79A2B", "#B78D27"]),
    "rubber": (MATTE, ["#17191B", "#1C1E20"]),
    "tarp_blue": (CLOTH, ["#2D4B66", "#274259"]),
    "tarp_green": (CLOTH, ["#3E4E3C", "#364535"]),
    "tarp_orange": (CLOTH, ["#A5582A", "#954F26"]),
    "cloth_red": (CLOTH, ["#8A2F33", "#7A2A2E"]),
    "cloth_cream": (CLOTH, ["#A79B80", "#998D74"]),
    "cloth_black": (CLOTH, ["#1D1F24", "#23252A"]),
    "wood": (WOOD, ["#5B4635", "#4F3D2F", "#665040"]),
    "leaf": (CLOTH, ["#4B5F3A", "#435635", "#56693F"]),
    "leaf_dry": (CLOTH, ["#6E6844", "#625D3E"]),
    "soil": (MATTE, ["#352D27", "#2E2722"]),
    "glass": (GLASS, ["#10161B", "#141B21"]),
    "food": (PLASTIC, ["#B5552F", "#C08A3A", "#7A3B2B", "#7E8F45"]),
}
# Light colours: what each means is in docs/world/art-direction.md > Palette.
LIGHTS = {
    "cyan": "#00D9D0", "green": "#C7FF48", "magenta": "#F05BCE", "amber": "#FF9D43", "sodium": "#FF8C38",
    "warm": "#FFC98A", "red": "#E04A3A", "white": "#DDEBFF", "blue": "#3F7BFF", "violet": "#8B5CFF",
}
# Godot keeps vertex colours in eight bits, too few for dark linear ones: these are stored as square roots and squared again
# in the shader. Signs and holograms carry plain numbers there instead.
ENCODED = {"nk_main", "nk_window", "nk_glow"}
PICTURES = {"nk_sign", "nk_holo"}
KINDS = {"glow": GLOW, "flicker": FLICKER, "pulse": PULSE, "screen": SCREEN}


def linear(hex_colour):
    h = hex_colour.lstrip("#")
    out = []
    for i in (0, 2, 4):
        c = int(h[i:i + 2], 16) / 255
        out.append(c / 12.92 if c <= 0.04045 else ((c + 0.055) / 1.055) ** 2.4)
    return out


def _turn(turn):
    """`turn` in degrees: a number is about Z, a triple is (x, y, z)."""
    if isinstance(turn, (int, float)):
        turn = (0, 0, turn)
    return Euler([math.radians(a) for a in turn]).to_matrix()


FACINGS = {"-y": 0, "+x": 90, "+y": 180, "-x": 270}


class Model:
    """One model being built. Every shape takes a surface name from `SURFACES`, or a light: "cyan", "flicker:amber",
    "pulse:red" with an optional strength, "cyan*3"."""

    def __init__(self, name, seed=1, grime=1.0, ao=True):
        self.name = name
        self.rng = random.Random(seed)
        self.grime = grime      # how dark the foot of it is, 0 for something clean or off the ground
        self.ao = ao
        self.parts = {}         # material -> dict(verts, faces, colours a corner, uvs a corner)
        self.lights = []
        self._at = Matrix.Identity(4)
        self._stack = []

    # -- placing groups -------------------------------------------------------------------------------------------
    def push(self, at=(0, 0, 0), turn=0, scale=1.0):
        """Everything until `pop` is built in this frame: for repeating an assembly at several places."""
        self._stack.append(self._at.copy())
        self._at = self._at @ Matrix.Translation(at) @ _turn(turn).to_4x4() @ Matrix.Scale(scale, 4)
        return self

    def pop(self):
        self._at = self._stack.pop()
        return self

    # -- the raw face ---------------------------------------------------------------------------------------------
    def _part(self, material):
        return self.parts.setdefault(material, {"v": [], "f": [], "c": [], "u": [], "ao": []})

    def surface(self, spec):
        """(material, linear colour, uv) of a surface or light name."""
        strength = 1.6
        if "*" in spec:
            spec, power = spec.split("*")
            strength = float(power)
        kind = "glow"
        if ":" in spec:
            kind, spec = spec.split(":")
        if spec in LIGHTS:
            return linear(LIGHTS[spec]), ((KINDS[kind] + 0.5) / 16, min(strength / 8, 1.0)), True
        if spec.startswith("#"):
            return linear(spec), ((PAINT + 0.5) / 16, self.rng.random()), False
        cls, shades = SURFACES[spec]
        shade = self.rng.uniform(0.9, 1.08)
        return [min(c * shade, 1.0) for c in linear(self.rng.choice(shades))], ((cls + 0.5) / 16, self.rng.random()), False

    def face(self, points, colour, uv, lit=False, material="nk_main", uvs=None):
        part = self._part(material)
        base = len(part["v"])
        points = [self._at @ Vector(p) for p in points]
        part["v"] += points
        part["f"].append(tuple(range(base, base + len(points))))
        part["ao"].append(not lit)
        for i, p in enumerate(points):
            dirt = 1.0 if lit else 1.0 - 0.38 * self.grime * max(0.0, 1.0 - max(p.z, 0.0) / 1.4)
            part["c"].append((colour[0] * dirt, colour[1] * dirt, colour[2] * dirt, 1.0))
            part["u"].append(uvs[i] if uvs else uv)

    # -- shapes ---------------------------------------------------------------------------------------------------
    def box(self, centre, size, surface, bevel=None, turn=0, taper=1.0):
        """A box with worn, lighter edges. `taper` scales the top; `bevel` defaults to a little, 0 for a plain box."""
        colour, uv, lit = self.surface(surface)
        x, y, z = (s / 2 for s in size)
        if bevel is None:
            bevel = 0.0 if lit else min(0.03, min(x, y, z) * 0.35)
        b = min(bevel, x * 0.9, y * 0.9, z * 0.9)
        rot, mid = _turn(turn), Vector(centre)

        def at(sx, sy, sz, inset):
            k = taper if sz > 0 else 1.0
            p = [sx * (x - (b if 0 in inset else 0)), sy * (y - (b if 1 in inset else 0)), sz * (z - (b if 2 in inset else 0))]
            return mid + rot @ Vector((p[0] * k, p[1] * k, p[2]))

        edge = [min(c * 1.45 + 0.015, 1.0) for c in colour]
        quads = {0: ((-1, -1), (1, -1), (1, 1), (-1, 1))}[0]
        for axis in range(3):
            others = [a for a in range(3) if a != axis]
            for sign in (-1, 1):
                ring = []
                for a, c in quads:
                    s = [0, 0, 0]
                    s[axis], s[others[0]], s[others[1]] = sign, a, c
                    ring.append(at(*s, inset=others if b else ()))
                flip = (sign > 0) == (axis == 1)
                self.face(ring[::-1] if flip else ring, colour, uv, lit)
        if not b:
            return self
        for axis in range(3):  # the twelve bevels, running along `axis`
            i, j = [a for a in range(3) if a != axis]
            for si in (-1, 1):
                for sj in (-1, 1):
                    ends = []
                    for sk in (-1, 1):
                        s = [0, 0, 0]
                        s[axis], s[i], s[j] = sk, si, sj
                        ends.append((at(*s, inset=(axis, j)), at(*s, inset=(axis, i))))
                    ring = [ends[0][0], ends[1][0], ends[1][1], ends[0][1]]
                    out = Vector((0, 0, 0))
                    out[i], out[j] = si, sj
                    if (ring[1] - ring[0]).cross(ring[2] - ring[1]).dot(rot @ out) < 0:
                        ring.reverse()
                    self.face(ring, edge, uv, lit)
        for sx in (-1, 1):
            for sy in (-1, 1):
                for sz in (-1, 1):
                    ring = [at(sx, sy, sz, (1, 2)), at(sx, sy, sz, (0, 2)), at(sx, sy, sz, (0, 1))]
                    if sx * sy * sz < 0:
                        ring.reverse()
                    self.face(ring, edge, uv, lit)
        return self

    def cyl(self, centre, radius, depth, surface, axis="z", sides=12, top=None, cap=True, turn=None):
        """A cylinder along `axis`; `top` is the radius at the far end (0 for a cone)."""
        rot = _turn(turn) if turn is not None else _turn({"z": 0, "x": (0, 90, 0), "y": (-90, 0, 0)}[axis])
        return self._tube(Vector(centre) - rot @ Vector((0, 0, depth / 2)), Vector(centre) + rot @ Vector((0, 0, depth / 2)),
                          radius, radius if top is None else top, surface, sides, cap)

    def rod(self, a, b, radius, surface, sides=6, top=None, cap=True):
        return self._tube(Vector(a), Vector(b), radius, radius if top is None else top, surface, sides, cap)

    def _tube(self, a, b, r0, r1, surface, sides, cap):
        colour, uv, lit = self.surface(surface)
        along = (b - a).normalized()
        side = along.orthogonal().normalized()
        up = along.cross(side)
        ring = lambda p, r: [p + (side * math.cos(t) + up * math.sin(t)) * r for t in
                             ((k + 0.5) * math.tau / sides for k in range(sides))]
        low, high = ring(a, r0), ring(b, r1)
        for k in range(sides):
            n = (k + 1) % sides
            if r1 < 1e-5:
                self.face([low[k], low[n], b], colour, uv, lit)
            elif r0 < 1e-5:
                self.face([a, high[n], high[k]], colour, uv, lit)
            else:
                self.face([low[k], low[n], high[n], high[k]], colour, uv, lit)
        lid = [min(c * 1.12, 1.0) for c in colour]
        if cap and r0 > 1e-5:
            self.face(low[::-1], lid, uv, lit)
        if cap and r1 > 1e-5:
            self.face(high, lid, uv, lit)
        return self

    def ball(self, centre, radius, surface, sides=10, rings=6, squash=1.0, half=False):
        """A sphere, or its upper `half`; `squash` scales its height."""
        profile = []
        for k in range(rings + 1):
            t = -math.pi / 2 + math.pi * k / rings if not half else math.pi / 2 * k / rings
            profile.append((math.cos(t) * radius, math.sin(t) * radius * squash))
        return self.lathe(centre, profile, surface, sides)

    def lathe(self, centre, profile, surface, sides=14, turn=0):
        """Spin `[(radius, height), ...]`, bottom to top, about Z."""
        colour, uv, lit = self.surface(surface)
        rot, mid = _turn(turn), Vector(centre)
        rings = [[mid + rot @ Vector((r * math.cos(k * math.tau / sides), r * math.sin(k * math.tau / sides), h))
                  for k in range(sides)] for r, h in profile]
        for (r0, _), (r1, _), low, high in zip(profile, profile[1:], rings, rings[1:]):
            for k in range(sides):
                n = (k + 1) % sides
                if r0 < 1e-5 and r1 < 1e-5:
                    continue
                ring = [low[k], low[n], high[n]] if r1 < 1e-5 else ([low[k], high[n], high[k]] if r0 < 1e-5 else
                                                                     [low[k], low[n], high[n], high[k]])
                self.face(ring, colour, uv, lit)
        return self

    def prism(self, outline, depth, surface, centre=(0, 0, 0), turn=0, axis="z"):
        """Push a flat outline `[(x, y), ...]` (counter-clockwise) up by `depth`. With axis "y" the outline is drawn on the
        front, as (x, z), and pushed back: for arches, gussets, vehicle sides."""
        colour, uv, lit = self.surface(surface)
        rot, mid = _turn(turn), Vector(centre)
        if axis == "z":
            low, high = [Vector((x, y, 0)) for x, y in outline], [Vector((x, y, depth)) for x, y in outline]
        elif axis == "y":
            low, high = [Vector((x, depth, z)) for x, z in outline], [Vector((x, 0, z)) for x, z in outline]
        else:
            low, high = [Vector((0, y, z)) for y, z in outline], [Vector((depth, y, z)) for y, z in outline]
        low, high = [mid + rot @ p for p in low], [mid + rot @ p for p in high]
        edge = [min(c * 1.12, 1.0) for c in colour]
        n = len(outline)
        self.face(low[::-1], colour, uv, lit)
        self.face(high, edge, uv, lit)
        for k in range(n):
            j = (k + 1) % n
            self.face([low[k], low[j], high[j], high[k]], colour, uv, lit)
        return self

    def quad(self, a, b, c, d, surface, both=False):
        """One flat face through four points, counter-clockwise from the front; `both` for cloth seen from either side."""
        colour, uv, lit = self.surface(surface)
        points = [Vector(p) for p in (a, b, c, d)]
        self.face(points, colour, uv, lit)
        if both:
            self.face(points[::-1], [k * 0.8 for k in colour], uv, lit)
        return self

    def pipe(self, points, radius, surface, sides=8, joints=True):
        """A pipe or conduit through these points, with a collar at every bend."""
        for a, b in zip(points, points[1:]):
            self.rod(a, b, radius, surface, sides)
        if joints:
            for p in points[1:-1]:
                self.ball(p, radius * 1.35, surface, sides, 4)
        return self

    def cable(self, a, b, sag=0.5, radius=0.02, strands=1, surface="rubber", steps=8):
        """A hanging cable; more than one strand makes a loose bundle, which is what reads at the game's distance."""
        a, b = Vector(a), Vector(b)
        for s in range(strands):
            off = Vector((self.rng.uniform(-1, 1), self.rng.uniform(-1, 1), 0)) * radius * 2.2 * (strands > 1)
            drop = sag * self.rng.uniform(0.8, 1.2)
            last = None
            for i in range(steps + 1):
                t = i / steps
                p = a.lerp(b, t) + off - Vector((0, 0, 4 * drop * t * (1 - t)))
                if last is not None:
                    self.rod(last, p, radius, surface, 4, cap=False)
                last = p
        return self

    # -- windows, signs and light ---------------------------------------------------------------------------------
    def _panel(self, centre, width, height, facing, material, uvs, colour=(1, 1, 1), tilt=0):
        turn = FACINGS[facing] if isinstance(facing, str) else facing
        rot = _turn(turn) @ _turn((tilt, 0, 0))
        w, h = width / 2, height / 2
        points = [Vector(centre) + rot @ Vector(p) for p in ((-w, 0, -h), (w, 0, -h), (w, 0, h), (-w, 0, h))]
        self.face(points, colour, None, True, material, uvs)
        return self

    def window(self, centre, width, height, facing="-y", cells=(1, 1), light="warm", frame="gunmetal", lit=0.45, tilt=0):
        """Glass with rooms behind it, `cells` across and up. `lit` is the share of rooms with a light on, 0 for a dead
        building; `light` the colour of most of them. The frame is built round it."""
        # Each cell's random number comes from its whole-number part, so start every window somewhere else.
        u, v = self.rng.randrange(0, 60), self.rng.randrange(0, 60)
        nx, nz = cells
        c = linear(LIGHTS[light])
        turn = FACINGS[facing] if isinstance(facing, str) else facing
        self._panel(centre, width, height, facing, "nk_window", [(u, v), (u + nx, v), (u + nx, v + nz), (u, v + nz)],
                    tuple(c), tilt)
        self._window_lit(lit)
        if frame:
            rot = _turn(turn) @ _turn((tilt, 0, 0))
            self.push(centre, 0)
            self._at = self._at @ rot.to_4x4()
            t = 0.05
            for s in (-1, 1):
                self.box((s * width / 2, -0.03, 0), (t, 0.1, height + t), frame, 0)
                self.box((0, -0.03, s * height / 2), (width + t, 0.1, t), frame, 0)
            for i in range(1, nx):
                self.box((-width / 2 + width * i / nx, -0.02, 0), (t * 0.7, 0.06, height), frame, 0)
            for i in range(1, nz):
                self.box((0, -0.02, -height / 2 + height * i / nz), (width, 0.06, t * 0.7), frame, 0)
            self.pop()
        return self

    def _window_lit(self, lit):
        part = self.parts["nk_window"]
        for i in range(-4, 0):  # the share of lit rooms rides in alpha
            part["c"][i] = (*part["c"][i][:3], max(lit, 0.004))

    def sign(self, name, centre, width=None, height=None, facing="-y", holo=False, power=1.0, tilt=0, housing="black",
             depth=0.12, back=False):
        """A sign, screen or poster out of the atlas (names: `signs.json`), as wide or as high as you say and the other
        way by its own shape. In a housing unless `housing` is None or it is a hologram."""
        cell = ATLAS["cells"][name]
        aspect = cell["w"] / cell["h"]
        if width is None and height is None:
            width = 2.0
        width = width or height * aspect
        height = height or width / aspect
        size = ATLAS["size"]
        u0, u1 = cell["x"] / size, (cell["x"] + cell["w"]) / size
        v1, v0 = 1 - cell["y"] / size, 1 - (cell["y"] + cell["h"]) / size
        uvs = [(u0, v0), (u1, v0), (u1, v1), (u0, v1)]
        turn = FACINGS[facing] if isinstance(facing, str) else facing
        rot = _turn(turn) @ _turn((tilt, 0, 0))
        behaviour = {"steady": 1.0, "flicker": 0.75, "scroll": 0.5, "screen": 0.25}[cell.get("does", "steady")]
        colour = (min(power / 4, 1.0), self.rng.random(), behaviour)
        out = Vector(centre) + (Vector((0, 0, 0)) if holo or not housing else rot @ Vector((0, -depth / 2 - 0.012, 0)))
        self._panel(out, width, height, turn, "nk_holo" if holo else "nk_sign", uvs, colour, tilt)
        if back:
            self._panel(Vector(centre) - (out - Vector(centre)), width, height, turn + 180, "nk_sign", uvs, colour, -tilt)
        if housing and not holo:
            self.push(centre, 0)
            self._at = self._at @ rot.to_4x4()
            self.box((0, 0, 0), (width + 0.1, depth, height + 0.1), housing, 0.02)
            self.pop()
        return self

    def halo(self, centre, size, colour, power=0.5, facing="-y"):
        """A soft glow in the air round a light, for looks; it lights nothing."""
        self._panel(centre, size, size, facing, "nk_glow", [(0, 0), (1, 0), (1, 1), (0, 1)],
                    tuple(c * power for c in linear(LIGHTS[colour])))
        return self

    def pool(self, centre, width, colour, power=0.35, length=None):
        """A pool of light on the ground at `centre`, or a wall of it with `spill`. Far cheaper than a real light."""
        w, l = width / 2, (length or width) / 2
        x, y, z = centre
        c = [k * power for k in linear(LIGHTS[colour])]
        self.face([(x - w, y - l, z + 0.03), (x + w, y - l, z + 0.03), (x + w, y + l, z + 0.03), (x - w, y + l, z + 0.03)],
                  c, None, True, "nk_glow", [(0, 0), (1, 0), (1, 1), (0, 1)])
        return self

    def beam(self, top, bottom_radius, height, colour, power=0.12, sides=10):
        """A cone of lit haze hanging from `top`."""
        c = [k * power for k in linear(LIGHTS[colour])]
        x, y, z = top
        for k in range(sides):
            a, b = k * math.tau / sides, (k + 1) * math.tau / sides
            r = bottom_radius
            self.face([(x + r * math.cos(a), y + r * math.sin(a), z - height), (x + r * math.cos(b), y + r * math.sin(b), z - height),
                       (x + 0.06 * math.cos(b), y + 0.06 * math.sin(b), z), (x + 0.06 * math.cos(a), y + 0.06 * math.sin(a), z)],
                      c, None, True, "nk_glow", [(0.5, 1.0), (0.5, 1.0), (0.5, 0.62), (0.5, 0.62)])
        return self

    def light(self, at, colour, energy=1.5, reach=7.0, wavers=False):
        """A real light. Costly: at most one a lamp and two a building; use `pool` and `halo` for the rest. A model with
        real lights is saved with a `.tscn` beside it, which is then the model to place."""
        p = self._at @ Vector(at)
        self.lights.append((p, LIGHTS[colour], energy, reach, wavers))
        return self

    # -- small assemblies everything is dressed with --------------------------------------------------------------
    def bolts(self, centre, width, height, facing="-y", radius=0.02, surface="galv"):
        turn = _turn(FACINGS[facing])
        for sx in (-1, 1):
            for sz in (-1, 1):
                p = Vector(centre) + turn @ Vector((sx * width / 2, 0, sz * height / 2))
                q = p + turn @ Vector((0, -0.015, 0))
                self.rod(p, q, radius, surface, 6)
        return self

    def vent(self, centre, size, facing="-y", surface="gunmetal", slats=5):
        """A louvred grille."""
        w, h = size
        self.push(centre, FACINGS[facing])
        self.box((0, 0.02, 0), (w, 0.06, h), "black", 0)
        for i in range(slats):
            self.box((0, -0.03, -h / 2 + h * (i + 0.5) / slats), (w * 0.94, 0.05, h / slats * 0.45), surface, 0, turn=(-28, 0, 0))
        for s in (-1, 1):
            self.box((s * w / 2, -0.02, 0), (0.04, 0.1, h + 0.04), surface, 0)
        return self.pop()

    def fan_unit(self, centre, size=0.9, facing="-y", surface="paint_grey"):
        """An air conditioner hung on a wall or stood on a roof: a box with a round grille."""
        self.push(centre, FACINGS[facing])
        w, h, d = size, size * 0.72, size * 0.42
        self.box((0, d / 2, 0), (w, d, h), surface, 0.03)
        self.cyl((-w * 0.14, -0.015, 0), h * 0.38, 0.05, "black", "y", 14)
        for a in range(0, 180, 45):
            self.box((-w * 0.14, -0.045, 0), (h * 0.74, 0.012, 0.018), "steel", 0, turn=(0, a, 0))
        self.vent((w * 0.33, -0.01, 0), (w * 0.2, h * 0.7), slats=4)
        self.rod((w * 0.4, d * 0.5, -h / 2), (w * 0.4, d * 0.9, -h / 2 - 0.35), 0.02, "copper")
        return self.pop()

    def junction_box(self, centre, facing="-y", led="green"):
        self.push(centre, FACINGS[facing])
        self.box((0, 0.07, 0), (0.34, 0.14, 0.46), "paint_grey", 0.02)
        self.box((0, -0.005, 0), (0.27, 0.02, 0.38), "paint_grey", 0)
        self.box((0.08, -0.02, 0.12), (0.03, 0.02, 0.03), "pulse:%s*3" % led, 0)
        self.sign("sticker_volt", (-0.04, -0.018, -0.06), width=0.14, housing=None, power=0.4)
        return self.pop()

    # -- out ------------------------------------------------------------------------------------------------------
    def _occlude(self):
        """Darken what is tucked in: a handful of rays from every corner of every face."""
        part = self.parts.get("nk_main")
        if not part:
            return
        tree = BVHTree.FromPolygons(part["v"], part["f"], epsilon=0.0005)
        spread = random.Random(5)
        rays = []
        while len(rays) < 10:
            d = Vector((spread.uniform(-1, 1), spread.uniform(-1, 1), spread.uniform(-1, 1)))
            if 0.1 < d.length < 1:
                rays.append(d.normalized())
        reach, corner = 1.1, 0
        for face, on in zip(part["f"], part["ao"]):
            points = [part["v"][i] for i in face]
            if on:
                mid = sum(points, Vector()) / len(points)
                n = (points[1] - points[0]).cross(points[2] - points[1])
                if n.length > 1e-9:
                    n.normalize()
                    for k, p in enumerate(points):
                        start = p.lerp(mid, 0.12) + n * 0.012
                        shut = 0.0
                        for d in rays:
                            way = d if d.dot(n) > 0 else d - 2 * d.dot(n) * n
                            hit = tree.ray_cast(start, way, reach)[3]
                            floor = -start.z / way.z if way.z < -0.05 else 99
                            near = min(hit if hit is not None else 99, floor if floor > 0 else 99)
                            if near < reach:
                                shut += 1 - near / reach
                        k_ao = 1.0 - 0.72 * shut / len(rays)
                        c = part["c"][corner + k]
                        part["c"][corner + k] = (c[0] * k_ao, c[1] * k_ao, c[2] * k_ao, c[3])
            corner += len(face)

    def triangles(self):
        return sum(len(f) - 2 for p in self.parts.values() for f in p["f"])

    def save(self, kit):
        if self.ao:
            self._occlude()
        out = MODELS / kit
        out.mkdir(parents=True, exist_ok=True)
        self._write(out / f"{self.name}.glb")
        if self.lights:
            self._scene(kit, out)
        points = [p for part in self.parts.values() for p in part["v"]]
        size = [max(p[i] for p in points) - min(p[i] for p in points) for i in range(3)]
        print(f"NK {kit}/{self.name}: {self.triangles()} triangles, {len(self.parts)} surfaces, "
              f"{size[0]:.1f} x {size[1]:.1f} x {size[2]:.1f} m, {len(self.lights)} lights")

    def _write(self, path):
        """The model as a .glb, one surface a material, flat shaded. Written here because Blender's own exporter turns the
        vertex colours of every material but the first white, and those carry everything."""
        document = {"asset": {"version": "2.0", "generator": "neon kit"}, "scene": 0, "scenes": [{"nodes": [0]}],
                    "nodes": [{"mesh": 0, "name": self.name}], "meshes": [{"name": self.name, "primitives": []}],
                    "materials": [], "accessors": [], "bufferViews": [], "buffers": []}
        blob = bytearray()

        def store(values, kind, component, width, target):
            while len(blob) % 4:
                blob.append(0)
            document["bufferViews"].append({"buffer": 0, "byteOffset": len(blob), "byteLength": len(values) * values.itemsize,
                                            "target": target})
            blob.extend(values.tobytes())
            accessor = {"bufferView": len(document["bufferViews"]) - 1, "componentType": component, "count": len(values) // width,
                        "type": kind}
            if kind == "VEC3" and target == 34962:
                accessor["min"] = [min(values[i::3]) for i in range(3)]
                accessor["max"] = [max(values[i::3]) for i in range(3)]
            document["accessors"].append(accessor)
            return len(document["accessors"]) - 1

        for material, part in self.parts.items():
            encoded, picture = material in ENCODED, material in PICTURES
            seen, places, normals, colours, uvs, indices = {}, array("f"), array("f"), array("f"), array("f"), array("I")
            corner = 0
            for face in part["f"]:
                points = [part["v"][i] for i in face]
                normal = Vector((0, 0, 0))
                for p, q in zip(points, points[1:] + points[:1]):  # Newell's: right for any flat outline
                    normal += Vector(((p.y - q.y) * (p.z + q.z), (p.z - q.z) * (p.x + q.x), (p.x - q.x) * (p.y + q.y)))
                if normal.length < 1e-10:
                    corner += len(face)
                    continue
                normal.normalize()
                ring = []
                for k, p in enumerate(points):
                    c, (u, v) = part["c"][corner + k], part["u"][corner + k]
                    c = [math.sqrt(max(x, 0.0)) if encoded else x for x in c[:3]] + [c[3]]
                    key = (*(round(x, 4) for x in (*p, *normal, *c, u, v)),)
                    if key not in seen:
                        seen[key] = len(seen)
                        places.extend((p.x, p.z, -p.y))
                        normals.extend((normal.x, normal.z, -normal.y))
                        colours.extend(c)
                        uvs.extend((u, 1.0 - v if picture else v))
                    ring.append(seen[key])
                corner += len(face)
                fans = [(0, i, i + 1) for i in range(1, len(ring) - 1)] if len(ring) <= 4 else tessellate_polygon([points])
                for t in fans:
                    a, b, c = (points[i] for i in t)
                    if (b - a).cross(c - a).dot(normal) < 0:
                        t = t[::-1]
                    indices.extend(ring[i] for i in t)
            document["materials"].append({"name": material})
            document["meshes"][0]["primitives"].append({"material": len(document["materials"]) - 1, "attributes": {
                "POSITION": store(places, "VEC3", 5126, 3, 34962), "NORMAL": store(normals, "VEC3", 5126, 3, 34962),
                "COLOR_0": store(colours, "VEC4", 5126, 4, 34962), "TEXCOORD_0": store(uvs, "VEC2", 5126, 2, 34962)},
                "indices": store(indices, "SCALAR", 5125, 1, 34963)})
        while len(blob) % 4:
            blob.append(0)
        document["buffers"].append({"byteLength": len(blob)})
        text = json.dumps(document, separators=(",", ":")).encode()
        text += b" " * (-len(text) % 4)
        path.write_bytes(struct.pack("<4sII", b"glTF", 2, 28 + len(text) + len(blob)) + struct.pack("<I4s", len(text), b"JSON")
                         + text + struct.pack("<I4s", len(blob), b"BIN\0") + blob)

    def _scene(self, kit, out):
        lines = ["[gd_scene format=3]", "", f'[ext_resource type="PackedScene" path="res://models/neon/{kit}/{self.name}.glb" id="1"]']
        if any(light[4] for light in self.lights):
            lines.append('[ext_resource type="Script" path="res://scripts/flicker.gd" id="2"]')
        root = "".join(w.title() for w in self.name.split("_"))
        lines += ["", f'[node name="{root}" type="Node3D"]', "", '[node name="Model" parent="." instance=ExtResource("1")]']
        for i, (p, colour, energy, reach, wavers) in enumerate(self.lights):
            r, g, b = (int(colour[k:k + 2], 16) / 255 for k in (1, 3, 5))
            lines += ["", f'[node name="Light{i}" type="OmniLight3D" parent="."]',
                      f"transform = Transform3D(1, 0, 0, 0, 1, 0, 0, 0, 1, {p.x:.3f}, {p.z:.3f}, {-p.y:.3f})",
                      f"light_color = Color({r:.3f}, {g:.3f}, {b:.3f}, 1)", f"light_energy = {energy}",
                      f"omni_range = {reach}", "omni_attenuation = 1.3", "distance_fade_enabled = true",
                      "distance_fade_begin = 38.0", "distance_fade_length = 14.0"]
            if wavers:
                lines += ["", f'[node name="Flicker" type="Node" parent="Light{i}"]', 'script = ExtResource("2")',
                          "depth = 0.6", "now_and_then = true"]
        (out / f"{self.name}.tscn").write_text("\n".join(lines) + "\n", newline="\n")


def run(kit, builders):
    """Build `{name: function returning a Model}`: those named after `--`, or all of them."""
    asked = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else []
    unknown = [a for a in asked if a not in builders]
    if unknown:
        raise SystemExit(f"no such model in {kit}: {unknown}")
    for name in asked or builders:
        builders[name]().save(kit)
