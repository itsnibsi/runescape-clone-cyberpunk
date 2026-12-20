"""Builds Brakeman's Cross: its buildings, walls and props, for the workbench.

Run: blender --background --python tools/blender/cross_kit.py -- client/models/drafts/cross
(or save this file with the workbench open: it runs it.) These are in the game, so whatever folder is named, it writes
to client/models/cross/.

Every model is a .glb and a .tscn that gives it the town's shader and lights, as in town_kit.py. Colour is vertex colour
as it should look (the shader converts it), glowing parts are a second mesh. Metres, Z up here, -Y is south.
A model that replaces a grey shape or an older model keeps that one's origin and facing, so placing it is a swap of the
model path: buildings and walls stand on the middle of their grey box, props where the old prop stood.
"""

import math
import random
import sys
from pathlib import Path

import bmesh
import bpy
from mathutils import Matrix, Vector

OUT = Path(__file__).resolve().parents[2] / "client" / "models" / "cross"

BRICK = [(0.38, 0.17, 0.11), (0.43, 0.21, 0.13), (0.32, 0.15, 0.11), (0.40, 0.23, 0.16)]
SOOT_BRICK = [(0.27, 0.15, 0.12), (0.31, 0.18, 0.13), (0.23, 0.14, 0.12)]
BLOCK = [(0.45, 0.43, 0.39), (0.39, 0.38, 0.35), (0.49, 0.46, 0.40)]
CONCRETE = [(0.43, 0.41, 0.37), (0.39, 0.38, 0.35), (0.46, 0.43, 0.38)]
WOOD = [(0.28, 0.20, 0.12), (0.33, 0.24, 0.14), (0.23, 0.17, 0.10)]
GREYWOOD = [(0.41, 0.38, 0.32), (0.35, 0.33, 0.28), (0.45, 0.41, 0.33)]
NEWWOOD = [(0.51, 0.39, 0.23), (0.46, 0.34, 0.19)]
TIE = [(0.20, 0.15, 0.11), (0.25, 0.19, 0.13), (0.17, 0.13, 0.10)]
OXIDE = [(0.44, 0.19, 0.13), (0.39, 0.16, 0.11), (0.48, 0.24, 0.16)]
CREAM = [(0.61, 0.55, 0.41), (0.55, 0.49, 0.36), (0.64, 0.59, 0.46)]
SAGE = [(0.34, 0.40, 0.31), (0.30, 0.36, 0.28), (0.39, 0.44, 0.34)]
TEAL = [(0.27, 0.38, 0.33), (0.23, 0.33, 0.30), (0.32, 0.43, 0.36)]
OCHRE = [(0.55, 0.40, 0.18), (0.49, 0.35, 0.16), (0.59, 0.45, 0.23)]
PLASTER = [(0.56, 0.52, 0.44), (0.50, 0.46, 0.39), (0.60, 0.57, 0.49)]
RUST = [(0.41, 0.21, 0.10), (0.34, 0.17, 0.09), (0.47, 0.27, 0.13), (0.37, 0.25, 0.17)]
TIN = [(0.45, 0.46, 0.45), (0.38, 0.40, 0.39), (0.50, 0.49, 0.45), (0.42, 0.27, 0.16)]
TARPAPER = [(0.17, 0.17, 0.17), (0.21, 0.20, 0.19), (0.14, 0.14, 0.15)]
SLATE = [(0.25, 0.28, 0.30), (0.21, 0.24, 0.26), (0.30, 0.32, 0.32)]
STEEL = [(0.15, 0.15, 0.15), (0.19, 0.18, 0.17)]
GALV = [(0.48, 0.49, 0.47), (0.42, 0.43, 0.42)]
TARP = [(0.27, 0.39, 0.34), (0.31, 0.43, 0.36), (0.24, 0.35, 0.31)]
CANVAS = [(0.56, 0.50, 0.36), (0.50, 0.43, 0.30)]
CLOTH = [(0.50, 0.15, 0.10), (0.58, 0.51, 0.38), (0.22, 0.32, 0.35), (0.55, 0.38, 0.13)]
TYRE = [(0.10, 0.10, 0.10), (0.14, 0.13, 0.12)]
DARK = [(0.06, 0.06, 0.07), (0.08, 0.08, 0.08)]
EARTH = [(0.34, 0.29, 0.21), (0.30, 0.26, 0.19), (0.38, 0.32, 0.23)]
MOSS = [(0.25, 0.30, 0.13), (0.30, 0.33, 0.15), (0.20, 0.25, 0.10)]
WARM = (1.0, 0.60, 0.24)
SODIUM = (1.0, 0.50, 0.14)
EMBER = (1.0, 0.30, 0.05)
GLASS = [(0.07, 0.10, 0.12), (0.10, 0.13, 0.14)]


class Model:
    def __init__(self, name, seed, grime=1.5):
        self.name = name
        self.rng = random.Random(seed)
        self.solid = bmesh.new()
        self.glow = bmesh.new()
        self.colour = self.solid.loops.layers.float_color.new("Col")
        self.glow_colour = self.glow.loops.layers.float_color.new("Col")
        self.grime = grime
        self.frame = Matrix.Identity(4)
        self.lights = []

    def _paint(self, bm, verts, palette, glow):
        layer = self.glow_colour if glow else self.colour
        base = self.rng.choice(palette) if isinstance(palette, list) else palette
        shade = 1.0 if glow else self.rng.uniform(0.84, 1.11)
        for face in {f for v in verts for f in v.link_faces}:
            for loop in face.loops:
                dirt = 1.0 if glow or self.grime <= 0 else 0.58 + 0.42 * min(max(loop.vert.co.z / self.grime, 0.0), 1.0)
                loop[layer] = (*(min(c * shade * dirt, 1.0) for c in base), 1.0)

    def box(self, centre, size, palette, turn=(0, 0, 0), glow=False):
        bm = self.glow if glow else self.solid
        rot = Matrix.Rotation(turn[2], 4, "Z") @ Matrix.Rotation(turn[1], 4, "Y") @ Matrix.Rotation(turn[0], 4, "X")
        made = bmesh.ops.create_cube(
            bm, size=1.0, matrix=self.frame @ Matrix.Translation(centre) @ rot @ Matrix.Diagonal((*size, 1.0)))
        self._paint(bm, made["verts"], palette, glow)

    def beam(self, a, b, thick, palette):
        a, b = Vector(a), Vector(b)
        run = b - a
        rot = run.to_track_quat("Z", "Y").to_matrix().to_4x4()
        made = bmesh.ops.create_cube(self.solid, size=1.0, matrix=self.frame @ Matrix.Translation((a + b) / 2) @ rot
                                     @ Matrix.Diagonal((thick, thick, run.length + thick * 0.5, 1.0)))
        self._paint(self.solid, made["verts"], palette, False)

    def cyl(self, a, b, radius, palette, sides=10, top=None, glow=False):
        bm = self.glow if glow else self.solid
        a, b = Vector(a), Vector(b)
        run = b - a
        rot = run.to_track_quat("Z", "Y").to_matrix().to_4x4()
        made = bmesh.ops.create_cone(bm, cap_ends=True, segments=sides, radius1=radius,
                                     radius2=radius if top is None else top, depth=run.length,
                                     matrix=self.frame @ Matrix.Translation((a + b) / 2) @ rot)
        self._paint(bm, made["verts"], palette, glow)

    def prism(self, outline, axis, at, thick, palette):
        """A closed outline in the plane across `axis` ("x" or "y"), as a slab of `thick` centred on `at`."""
        ends = []
        for off in (at - thick / 2, at + thick / 2):
            ring = [self.solid.verts.new(self.frame @ Vector((off, u, z) if axis == "x" else (u, off, z))) for u, z in outline]
            ends.append(ring)
        n = len(outline)
        for i in range(n):
            self.solid.faces.new((ends[0][i], ends[0][(i + 1) % n], ends[1][(i + 1) % n], ends[1][i]))
        self.solid.faces.new(ends[0])
        self.solid.faces.new(list(reversed(ends[1])))
        self._paint(self.solid, ends[0] + ends[1], palette, False)

    def text(self, words, centre, height, palette, turn=0.0, glow=False):
        """Raised capitals centred on `centre`, facing -Y before `turn` (about Z)."""
        curve = bpy.data.curves.new("words", "FONT")
        curve.body = words
        curve.align_x, curve.align_y = "CENTER", "CENTER"
        curve.size = height / 0.7
        curve.extrude = 0.018
        curve.resolution_u = 2
        holder = bpy.data.objects.new("words", curve)
        bpy.context.collection.objects.link(holder)
        mesh = bpy.data.meshes.new_from_object(holder.evaluated_get(bpy.context.evaluated_depsgraph_get()))
        bpy.data.objects.remove(holder)
        bm = self.glow if glow else self.solid
        before = len(bm.verts)
        bm.from_mesh(mesh)
        bm.verts.ensure_lookup_table()
        made = bm.verts[before:]
        place = self.frame @ Matrix.Translation(centre) @ Matrix.Rotation(turn, 4, "Z") @ Matrix.Rotation(math.pi / 2, 4, "X")
        bmesh.ops.transform(bm, matrix=place, verts=made)
        self._paint(bm, made, palette, glow)
        bpy.data.meshes.remove(mesh)

    def lump(self, centre, size, palette):
        made = bmesh.ops.create_icosphere(self.solid, subdivisions=2, radius=0.5,
                                          matrix=self.frame @ Matrix.Translation(centre) @ Matrix.Diagonal((*size, 1.0)))
        self._paint(self.solid, made["verts"], palette, False)

    def light(self, at, energy, reach):
        p = self.frame @ Vector(at)
        self.lights.append((p.x, p.z, -p.y, energy, reach))

    def tyre(self, x, y, z, radius=0.3, upright=False):
        for k in range(10):
            a = k * math.tau / 10
            if upright:
                self.box((x + radius * math.cos(a), y, z + radius * math.sin(a)), (0.21, 0.19, 0.14), TYRE, (0, -a + math.pi / 2, 0))
            else:
                self.box((x + radius * math.cos(a), y + radius * math.sin(a), z), (0.21, 0.15, 0.17), TYRE, (0, 0, a + math.pi / 2))

    def save(self):
        for obj in list(bpy.data.objects):
            bpy.data.objects.remove(obj, do_unlink=True)
        for block in list(bpy.data.meshes):
            bpy.data.meshes.remove(block)
        for block in list(bpy.data.materials):
            bpy.data.materials.remove(block)
        for bm, suffix in ((self.solid, ""), (self.glow, "_glow")):
            if not bm.verts:
                continue
            bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
            mesh = bpy.data.meshes.new(self.name + suffix)
            bm.to_mesh(mesh)
            material = bpy.data.materials.new(self.name + suffix)
            material.use_nodes = True
            nodes = material.node_tree.nodes
            attribute = nodes.new("ShaderNodeVertexColor")
            attribute.layer_name = "Col"
            material.node_tree.links.new(attribute.outputs["Color"], nodes["Principled BSDF"].inputs["Base Color"])
            mesh.materials.append(material)
            bpy.context.collection.objects.link(bpy.data.objects.new(self.name + suffix, mesh))
            bm.free()
        OUT.mkdir(parents=True, exist_ok=True)
        bpy.ops.export_scene.gltf(filepath=str(OUT / f"{self.name}.glb"), export_format="GLB", export_yup=True)
        root = "".join(part.title() for part in self.name.split("_"))
        lines = [
            "[gd_scene format=3]", "",
            '[ext_resource type="Script" path="res://scripts/models/town_piece.gd" id="1"]',
            f'[ext_resource type="PackedScene" path="res://models/cross/{self.name}.glb" id="2"]', "",
            f'[node name="{root}" type="Node3D"]', 'script = ExtResource("1")', "",
            '[node name="Model" parent="." instance=ExtResource("2")]',
        ]
        for i, (x, y, z, energy, reach) in enumerate(self.lights):
            lines += ["", f'[node name="Light{i}" type="OmniLight3D" parent="."]',
                      f"transform = Transform3D(1, 0, 0, 0, 1, 0, 0, 0, 1, {x:.2f}, {y:.2f}, {z:.2f})",
                      "light_color = Color(1, 0.6, 0.26, 1)", f"light_energy = {energy}", f"omni_range = {reach}",
                      "distance_fade_enabled = true", "distance_fade_begin = 48.0", "distance_fade_length = 14.0"]
        (OUT / f"{self.name}.tscn").write_text("\n".join(lines) + "\n", newline="\n")


# ---- Walls. A wall is described in its own run: t along it, z up, `out` away from the building.

def faces(w, d):
    """The four walls of a w by d block on the origin: (length, point(t, out, z), size(t, out, z), name)."""
    def make(axis, sign, length, off):
        if axis == "x":
            return (length, lambda t, o, z: (t, sign * (off + o), z), lambda t, o, z: (t, o, z))
        return (length, lambda t, o, z: (sign * (off + o), t, z), lambda t, o, z: (o, t, z))
    return {"front": make("x", -1, w, d / 2), "back": make("x", 1, w, d / 2),
            "left": make("y", -1, d, w / 2), "right": make("y", 1, d, w / 2)}


def clad(m, face, z0, z1, style, palette, patch=TIN):
    length, at, size = face
    rng = m.rng
    if style == "boards":
        z = z0
        while z < z1 - 0.02:
            h = min(0.24, z1 - z)
            t = -length / 2
            while t < length / 2 - 0.02:
                run = min(rng.uniform(1.4, 2.8), length / 2 - t)
                if length / 2 - (t + run) < 0.35:
                    run = length / 2 - t
                pal = palette if rng.random() > 0.07 else GREYWOOD
                m.box(at(t + run / 2, 0.035 + rng.uniform(0, 0.015), z + h / 2), size(run - 0.015, 0.07, h - 0.015), pal)
                t += run
            z += h
    elif style == "planks":
        t = -length / 2
        while t < length / 2 - 0.02:
            run = min(rng.uniform(0.19, 0.29), length / 2 - t)
            pal = palette if rng.random() > 0.08 else NEWWOOD
            m.box(at(t + run / 2, 0.035, (z0 + z1) / 2), size(run - 0.015, 0.07, z1 - z0), pal)
            m.box(at(t + run, 0.08, (z0 + z1) / 2), size(0.05, 0.035, z1 - z0), pal)
            t += run
    elif style == "tin":
        t = -length / 2
        sheet = None
        left = 0.0
        while t < length / 2 - 0.02:
            if left <= 0:
                sheet = patch if rng.random() < 0.25 else palette
                sheet = [rng.choice(sheet)]
                left = rng.uniform(0.8, 1.3)
            run = min(0.16, length / 2 - t)
            ridge = int((t + 50) / 0.16) % 2
            m.box(at(t + run / 2, 0.03 + 0.035 * ridge, (z0 + z1) / 2), size(run, 0.05, z1 - z0), sheet)
            t += run
            left -= run
    elif style in ("brick", "block"):
        course, unit = (0.2, 0.46) if style == "brick" else (0.3, 0.66)
        row = 0
        z = z0
        while z < z1 - 0.02:
            h = min(course, z1 - z)
            t = -length / 2
            first = unit / 2 if row % 2 else unit
            while t < length / 2 - 0.02:
                run = min(first, length / 2 - t)
                first = unit
                if rng.random() > 0.025:
                    m.box(at(t + run / 2, 0.045 + rng.uniform(0, 0.02), z + h / 2), size(run - 0.025, 0.09, h - 0.025), palette)
                t += run
            z += h
            row += 1
    elif style == "plaster":
        t = -length / 2
        while t < length / 2 - 0.02:
            run = min(rng.uniform(0.9, 1.8), length / 2 - t)
            if length / 2 - (t + run) < 0.4:
                run = length / 2 - t
            m.box(at(t + run / 2, 0.04, (z0 + z1) / 2), size(run - 0.01, 0.08, z1 - z0), palette)
            if rng.random() < 0.45:  # where it has fallen off, the brick shows
                pw, ph = min(run - 0.2, rng.uniform(0.4, 0.8)), rng.uniform(0.3, 0.8)
                pz = z0 + rng.uniform(0.05, max(0.06, z1 - z0 - ph - 0.05))
                for k in range(int(ph / 0.2) + 1):
                    wid = pw * rng.uniform(0.55, 1.0)
                    m.box(at(t + run / 2 + rng.uniform(-0.1, 0.1), 0.085, pz + k * 0.2 + 0.1), size(wid, 0.03, 0.17), BRICK)
            t += run


def window(m, face, t, z, lit, w=0.95, h=1.1, frame=WOOD, shutter=None, boarded=False):
    length, at, size = face
    m.box(at(t, 0.1, z), size(w + 0.2, 0.1, h + 0.2), frame)
    if boarded:
        for k in range(4):
            m.box(at(t, 0.17, z - h / 2 + (k + 0.5) * h / 4), size(w + 0.3, 0.05, h / 4 - 0.04), GREYWOOD)
    else:
        if lit:
            m.box(at(t, 0.15, z), size(w, 0.06, h), WARM, glow=True)
        else:
            m.box(at(t, 0.15, z), size(w, 0.06, h), GLASS)
        m.box(at(t, 0.19, z), size(0.06, 0.05, h), frame)
        m.box(at(t, 0.19, z + h * 0.12), size(w, 0.05, 0.06), frame)
    m.box(at(t, 0.19, z - h / 2 - 0.14), size(w + 0.34, 0.22, 0.09), CONCRETE)
    if shutter:
        for side in (-1, 1):
            m.box(at(t + side * (w / 2 + 0.34), 0.13, z), size(0.46, 0.05, h + 0.1), shutter)


def door(m, face, t, palette=WOOD, w=0.95, h=2.05, lamp=True):
    length, at, size = face
    m.box(at(t, 0.1, h / 2 + 0.06), size(w + 0.22, 0.1, h + 0.14), GREYWOOD)
    for k in range(4):
        m.box(at(t - w / 2 + (k + 0.5) * w / 4, 0.17, h / 2), size(w / 4 - 0.015, 0.06, h), palette)
    m.box(at(t + w * 0.32, 0.22, h * 0.5), size(0.07, 0.06, 0.1), STEEL)
    m.box(at(t, 0.38, 0.09), size(w + 0.5, 0.62, 0.18), CONCRETE)
    if lamp:
        m.box(at(t, 0.2, h + 0.42), size(0.3, 0.3, 0.07), STEEL)
        m.box(at(t, 0.2, h + 0.3), size(0.17, 0.17, 0.17), WARM, glow=True)
        m.light(at(t, 0.9, h + 0.1), 1.6, 6.5)


def roof(m, w, d, eave, rise, palette, kind="x", over=0.38, style="tin", gable=WOOD, tyres=0, sag=0.1):
    """kind: a gable with its ridge along x or y, or a shed roof falling towards -y ("front") or +y ("back")."""
    rng = m.rng
    across = kind == "y"
    span, run = (d, w) if not across else (w, d)
    long = span if False else (w if kind != "y" else d)
    width = d if kind != "y" else w
    long += 2 * over

    def place(u, v, z, su, sv, sz, pal, tilt):
        if across:
            m.box((v, u, z), (sv, su, sz), pal, (0, -tilt, 0))
        else:
            m.box((u, v, z), (su, sv, sz), pal, (tilt, 0, 0))

    if kind in ("x", "y"):
        slopes = [(-1, width / 2 + over), (1, width / 2 + over)]
        half = width / 2 + over
    else:
        slopes = [(-1 if kind == "front" else 1, width + 2 * over)]
        half = width + 2 * over
    pitch = math.atan2(rise, half)
    length = math.hypot(half, rise)
    rows = max(2, round(length / 1.15))
    cols = max(2, round(long / 0.95))
    top = eave + rise
    tops = []
    for side, reach in slopes:
        for i in range(cols):
            u = -long / 2 + (i + 0.5) * long / cols
            dip = sag * math.sin(math.pi * (i + 0.5) / cols)
            sheet = [rng.choice(palette)]
            for j in range(rows):
                t = (j + 0.5) / rows
                if kind in ("x", "y"):
                    v = side * half * (1 - t)
                else:
                    v = side * (half / 2 - t * half)
                z = eave + rise * t - dip * t + 0.05 + j * 0.022
                if rng.random() < 0.22:
                    sheet = [rng.choice(palette)]
                jig = rng.uniform(-0.015, 0.015)
                place(u, v, z, long / cols + 0.04, length / rows + 0.12, 0.06, sheet, -side * (pitch + jig))
                if style == "tin":
                    for k in (-0.3, 0.0, 0.3):
                        place(u + k * long / cols, v, z + 0.045, 0.06, length / rows + 0.1, 0.04, sheet, -side * (pitch + jig))
                tops.append((u, v, z))
            if style == "paper" and i:
                for j in range(rows):
                    t = (j + 0.5) / rows
                    v = side * half * (1 - t) if kind in ("x", "y") else side * (half / 2 - t * half)
                    place(u - long / cols / 2, v, eave + rise * t - dip * t + 0.12 + j * 0.022, 0.07, length / rows + 0.1, 0.05, GREYWOOD, -side * pitch)
    if kind in ("x", "y"):
        for i in range(cols):
            u = -long / 2 + (i + 0.5) * long / cols
            dip = sag * math.sin(math.pi * (i + 0.5) / cols)
            place(u, 0, top - dip + 0.17, long / cols + 0.03, 0.3, 0.12, TIN if style == "tin" else TARPAPER, 0)
        peak = eave + rise - sag * 0.5
        outline = [(-width / 2, eave), (width / 2, eave), (width / 2, eave + rise * over / half), (0, peak), (-width / 2, eave + rise * over / half)]
        for end in (-1, 1):
            m.prism(outline, "y" if across else "x", end * ((w if not across else d) / 2), 0.14, gable)
    else:
        sign = -1 if kind == "front" else 1
        outline = [(sign * width / 2, eave), (-sign * width / 2, eave), (-sign * width / 2, eave + rise)]
        for end in (-1, 1):
            m.prism(outline, "x", end * (w / 2), 0.14, gable)
        m.box((0, -sign * (width / 2 - 0.02), eave + rise / 2), (w, 0.12, rise), gable)
    for _ in range(tyres):
        u, v, z = rng.choice(tops)
        x, y = (v, u) if across else (u, v)
        m.tyre(x, y, z + 0.17, 0.27)


def stovepipe(m, x, y, z0, z1):
    m.cyl((x, y, z0), (x, y, z1), 0.1, STEEL, 8)
    m.cyl((x, y, z1), (x, y, z1 + 0.22), 0.22, RUST, 8, top=0.04)


def barrel(m, x, y, palette=RUST, z=0.0):
    pal = [m.rng.choice(palette)]
    m.cyl((x, y, z), (x, y, z + 0.88), 0.29, pal, 12)
    for h in (0.06, 0.31, 0.58, 0.84):
        m.cyl((x, y, z + h - 0.025), (x, y, z + h + 0.025), 0.305, STEEL, 12)


def woodpile(m, face, t, length, rows=4):
    _, at, size = face
    for r in range(rows):
        k = 0
        while k * 0.17 < length - r * 0.12:
            m.box(at(t - length / 2 + r * 0.06 + k * 0.17 + 0.08, 0.3, r * 0.15 + 0.08), size(0.15, 0.42, 0.14),
                  GREYWOOD + WOOD)
            k += 1


def bench_seat(m, face, t, length=1.5):
    _, at, size = face
    m.box(at(t, 0.33, 0.45), size(length, 0.34, 0.06), WOOD)
    for s in (-1, 1):
        m.box(at(t + s * (length / 2 - 0.15), 0.33, 0.21), size(0.12, 0.3, 0.42), TIE)


def porch(m, face, t, width, z, palette, depth=1.0):
    _, at, size = face
    cols = max(3, int(width / 0.5))
    for i in range(cols):
        u = t - width / 2 + (i + 0.5) * width / cols
        droop = m.rng.uniform(-0.05, 0.02)
        m.box(at(u, depth / 2, z + droop), size(width / cols + 0.01, depth, 0.06), palette)
    for s in (-1, 1):
        p0, p1 = Vector(at(t + s * (width / 2 - 0.1), 0.08, z - 0.75)), Vector(at(t + s * (width / 2 - 0.1), depth - 0.12, z - 0.06))
        m.beam(p0, p1, 0.07, STEEL)


def washing(m, face, z, t0, t1):
    _, at, size = face
    m.box(at((t0 + t1) / 2, 0.42, z), size(t1 - t0, 0.025, 0.025), STEEL)
    for t in (t0, t1):
        m.box(at(t, 0.22, z), size(0.06, 0.44, 0.06), STEEL)
    t = t0 + 0.2
    while t < t1 - 0.5:
        wide, long = m.rng.uniform(0.35, 0.7), m.rng.uniform(0.4, 0.85)
        m.box(at(t + wide / 2, 0.42, z - long / 2), size(wide, 0.035, long), CLOTH)
        t += wide + m.rng.uniform(0.15, 0.4)


# ---- Houses. Built facing -Y, then turned so the front faces its street.

TURNS = {"S": 0.0, "E": math.pi / 2, "N": math.pi, "W": -math.pi / 2}


def house(name, seed, x, z, facing, h, wall, roofing, kind, rise, lower=None, style2=None, extras=()):
    """x by z is the grey shape's footprint (east by south), h the eave. `lower` = (share of depth, eave) puts a lean-to
    across the back. style2 = (from height, style, palette) changes the wall material up there."""
    m = Model(name, seed)
    w, d = (x, z) if facing in "NS" else (z, x)
    m.frame = Matrix.Rotation(TURNS[facing], 4, "Z")
    base = m.frame.copy()
    main_d = d if not lower else d * (1 - lower[0])
    shift = 0.0 if not lower else -(d - main_d) / 2
    m.frame = base @ Matrix.Translation((0, shift, 0))
    style, palette = wall
    w_in, d_in = w - 0.2, main_d - 0.2
    m.box((0, 0, h / 2), (w_in, d_in, h), DARK)
    f = faces(w_in, d_in)
    split = style2[0] if style2 else h
    for key, face in f.items():
        clad(m, face, 0.28, split, style, palette)
        if style2:
            clad(m, face, split, h, style2[1], style2[2])
        length, at, size = face
        m.box(at(0, 0.05, 0.14), size(length + 0.12, 0.14, 0.28), CONCRETE)
        if style2:
            m.box(at(0, 0.09, split), size(length + 0.1, 0.1, 0.14), WOOD)
    if style != "brick":
        for sx in (-1, 1):
            for sy in (-1, 1):
                m.box((sx * w_in / 2, sy * d_in / 2, h / 2), (0.17, 0.17, h), TIE)
    two = h > 4.4
    door_t = m.rng.choice((-1, 1)) * w_in * m.rng.uniform(0.18, 0.27)
    door(m, f["front"], door_t)
    shutters = [TEAL, OXIDE, SAGE, OCHRE][seed % 4]
    window(m, f["front"], -door_t, 1.55, m.rng.random() < 0.75, shutter=shutters)
    if two:
        for t in (-w_in * 0.24, w_in * 0.24):
            window(m, f["front"], t, h - 1.25, m.rng.random() < 0.65, h=1.0)
        window(m, f["back"], 0, h - 1.25, m.rng.random() < 0.5, h=1.0)
    for key in ("left", "right"):
        window(m, f[key], m.rng.uniform(-0.2, 0.2) * d_in, 1.6 if not two else h - 1.3, m.rng.random() < 0.55, w=0.8,
               h=0.95, boarded=m.rng.random() < 0.25)
    tyres = 5 if "tyres" in extras else 0
    roof(m, w_in, d_in, h, rise, roofing[1], kind, style=roofing[0], gable=TIE if style == "brick" else WOOD, tyres=tyres)
    top = h + rise
    if "chimney" in extras:
        cx, cy = w_in * 0.28, d_in * 0.18
        m.box((cx, cy, top / 2 + h / 2 + 0.35), (0.55, 0.55, top - h + 0.9), DARK)
        for k in range(int((top - h + 0.9) / 0.2)):
            for sx, sy, size in ((0, -0.3, (0.64, 0.08, 0.17)), (0, 0.3, (0.64, 0.08, 0.17)), (-0.3, 0, (0.08, 0.56, 0.17)), (0.3, 0, (0.08, 0.56, 0.17))):
                m.box((cx + sx, cy + sy, h - 0.1 + k * 0.2 + 0.1), size, SOOT_BRICK)
        m.box((cx, cy, top + 0.86), (0.78, 0.78, 0.1), CONCRETE)
    else:
        stovepipe(m, -w_in * 0.27, d_in * 0.2, h, top + 0.55)
    if "porch" in extras:
        porch(m, f["front"], door_t, min(2.2, w_in * 0.5), 2.62, TIN)
    if "tarp_awning" in extras:
        porch(m, f["front"], -door_t, min(2.0, w_in * 0.45), 2.5, TARP, 0.85)
    if "washing" in extras:
        washing(m, f["left"], min(2.6, h - 0.5), -d_in * 0.42, d_in * 0.42)
    if "woodpile" in extras:
        woodpile(m, f["right"], 0, d_in * 0.6)
    if "bench" in extras:
        bench_seat(m, f["front"], -door_t, 1.4)
    if "barrel" in extras:
        fx = -math.copysign(w_in / 2 - 0.35, door_t)
        barrel(m, fx, -d_in / 2 - 0.42, TEAL)
        m.beam((fx, -d_in / 2 - 0.14, h - 0.05), (fx, -d_in / 2 - 0.14, 1.0), 0.09, GALV)
    if "stair" in extras:
        _, at, size = f["right"]
        steps = 11
        for k in range(steps):
            t = d_in * 0.42 - k * (d_in * 0.78 / steps)
            m.box(at(t, 0.55, (k + 1) * (h - 2.2) / steps), size(0.28, 0.85, 0.06), NEWWOOD)
        m.beam(at(d_in * 0.46, 0.95, 0.9), at(-d_in * 0.36, 0.95, h - 1.25), 0.07, WOOD)
        for t, zz in ((d_in * 0.46, 0.9), (-d_in * 0.36, h - 1.25)):
            m.beam(at(t, 0.95, 0.0), at(t, 0.95, zz), 0.1, TIE)
    if lower:
        low_d, low_h = d - main_d, lower[1]
        m.frame = base @ Matrix.Translation((0, shift + main_d / 2 + low_d / 2 - 0.1, 0))
        lw = w_in * 0.88
        m.box((0, 0, low_h / 2), (lw, low_d - 0.1, low_h), DARK)
        lf = faces(lw, low_d - 0.1)
        for key in ("back", "left", "right"):
            clad(m, lf[key], 0.1, low_h, "tin" if style != "tin" else "planks", RUST if style != "tin" else WOOD)
        window(m, lf["back"], lw * 0.2, 1.5, m.rng.random() < 0.4, w=0.7, h=0.7)
        roof(m, lw, low_d - 0.1, low_h, 0.55, TIN if roofing[0] != "tin" else RUST, "back", over=0.25, style="tin",
             tyres=2)
    m.frame = base
    m.save()


# ---- The buildings with a job.

def bel(name):
    """Bel's: a squat board shop, its whole west front a shutter propped open over shelves of whatever came in."""
    m = Model(name, 41)
    m.frame = Matrix.Rotation(TURNS["W"], 4, "Z")
    w, d, h = 5.85, 6.0, 3.7
    m.box((0, 0.1, h / 2), (w, d - 0.2, h), DARK)
    f = faces(w, d)
    for key in ("back", "left", "right"):
        clad(m, f[key], 0.28, h, "boards", OCHRE)
        length, at, size = f[key]
        m.box(at(0, 0.05, 0.14), size(length + 0.12, 0.14, 0.28), CONCRETE)
    front = f["front"]
    _, at, size = front
    clad(m, front, 2.55, h, "boards", OCHRE)
    for t in (-w / 2 + 0.25, w / 2 - 0.25):
        m.box(at(t, 0.06, 1.3), size(0.5, 0.16, 2.6), WOOD)
    m.box(at(0, 0.03, 1.28), size(w - 0.9, 0.05, 2.5), [(0.30, 0.20, 0.10)])
    m.box(at(0, 0.07, 2.47), size(w - 1.2, 0.08, 0.09), WARM, glow=True)
    for z in (0.62, 1.24, 1.86):
        m.box(at(0, 0.18, z), size(w - 1.0, 0.3, 0.05), WOOD)
        t = -w / 2 + 0.7
        while t < w / 2 - 0.7:
            s = m.rng.uniform(0.17, 0.34)
            if m.rng.random() < 0.5:
                m.box(at(t + s / 2, 0.19, z + s * 0.55), size(s, 0.24, s), CLOTH + TIN + TEAL)
            else:
                m.cyl(at(t + s / 2, 0.19, z + 0.03), at(t + s / 2, 0.19, z + 0.03 + s), s * 0.38, GALV + RUST + OXIDE, 8)
            t += s + m.rng.uniform(0.06, 0.22)
    for i in range(7):
        t = -w / 2 + 0.55 + i * (w - 1.1) / 6
        m.cyl(at(t, 0.3, 2.3), at(t, 0.3, 2.5 - m.rng.uniform(0.0, 0.08)), 0.07, GALV + RUST, 6)
    m.box(at(0, 0.5, 3.28), size(3.0, 0.07, 0.62), CREAM)
    m.text("BEL'S", at(0, 0.555, 3.28), 0.4, OXIDE)
    roof(m, w, d, h, 1.75, RUST, "y", over=0.42, gable=OCHRE, tyres=3)
    stovepipe(m, w * 0.28, d * 0.22, h, h + 2.4)
    woodpile(m, f["right"], 0.8, 2.2)
    m.light(at(0, 1.3, 2.3), 3.0, 8.0)
    m.save()


def bel_awning(name):
    """The canvas over Bel's counter, on two posts: stripes gone to rust and bone."""
    m = Model(name, 42, grime=0.6)
    w, d = 2.6, 6.0
    stripes = 12
    for i in range(stripes):
        y = -d / 2 + (i + 0.5) * d / stripes
        pal = OXIDE if i % 2 else CANVAS
        for j in range(5):
            u = (j + 0.5) / 5
            sag = 0.16 * math.sin(math.pi * u) * (0.6 + 0.4 * math.sin(i * 1.7))
            m.box((-w / 2 + u * w, y, 2.55 + u * 0.55 - sag), (w / 5 + 0.03, d / stripes + 0.02, 0.04), pal, (0, -0.21, 0))
        m.box((-w / 2 - 0.02, y, 2.38 + 0.05 * (i % 2)), (0.03, d / stripes - 0.04, m.rng.uniform(0.22, 0.34)), pal)
    for y in (-d / 2 + 0.1, d / 2 - 0.1):
        m.beam((-w / 2 + 0.06, y, 0), (-w / 2 + 0.06, y, 2.58), 0.12, TIE)
    m.beam((-w / 2 + 0.06, -d / 2, 2.52), (-w / 2 + 0.06, d / 2, 2.52), 0.09, WOOD)
    for y in (-1.6, 1.2):
        m.beam((-0.2, y, 2.62), (-0.2, y, 2.3), 0.02, STEEL)
        m.box((-0.2, y, 2.2), (0.18, 0.18, 0.22), WARM, glow=True)
    m.light((-0.2, 0, 2.1), 2.4, 6.5)
    m.save()


def bel_sign(name):
    """Nailed to the ticket office wall where you face it getting off: a board and an arrow cut from road sign."""
    m = Model(name, 43, grime=0)
    m.box((0, 0, 2.35), (2.3, 0.06, 0.6), TEAL)
    for z in (2.04, 2.66):
        m.box((0, -0.02, z), (2.38, 0.08, 0.06), WOOD)
    m.text("BEL'S", (-0.3, -0.05, 2.35), 0.3, CREAM)
    m.box((0.72, -0.045, 2.35), (0.5, 0.03, 0.12), OCHRE)
    for s in (-1, 1):
        m.box((0.93, -0.045, 2.35 + s * 0.11), (0.34, 0.03, 0.11), OCHRE, (0, s * 0.75, 0))
    m.save()


def ticket_office(name):
    """The long brick station building. Its north side looks onto the dock, a metre and a half up; its west end holds the
    ticket window. The company's cream paint survives under the eaves."""
    m = Model(name, 44, grime=2.0)
    w, d, h = 12.8, 5.8, 4.7
    m.box((0, 0, h / 2), (w, d, h), DARK)
    f = faces(w, d)
    for key, face in f.items():
        clad(m, face, 0.3, 3.9, "brick", BRICK)
        clad(m, face, 3.9, h, "boards", CREAM)
        length, at, size = face
        m.box(at(0, 0.06, 0.15), size(length + 0.15, 0.16, 0.3), CONCRETE)
        m.box(at(0, 0.11, 3.9), size(length + 0.12, 0.12, 0.16), OXIDE)
    north, south, west, east = f["back"], f["front"], f["left"], f["right"]
    for t in (-4.6, 0.6, 4.7):
        window(m, north, t, 2.95, t != 4.7, w=1.1, h=1.2, frame=CREAM, boarded=t == 4.7)
    for t in (-4.5, -1.5, 4.5):
        window(m, south, t, 2.1, t != -1.5, w=1.05, h=1.5, frame=CREAM, boarded=t == -1.5)
    door(m, south, 1.6, SAGE, w=1.05)
    window(m, east, 0, 2.2, True, w=1.3, h=1.4, frame=CREAM)
    _, at, size = west
    m.box(at(0, 1.02, 4.22), size(3.7, 0.1, 0.86), SAGE)
    m.box(at(0, 1.02, 4.69), size(3.85, 0.16, 0.09), OXIDE)
    for t in (-1.6, 1.6):
        m.beam(at(t, 0.1, 4.45), at(t, 1.0, 4.3), 0.07, STEEL)
    m.text("DEPOSITS", at(0, 1.085, 4.22), 0.46, CREAM, turn=-math.pi / 2)
    for k in range(4):  # lockboxes beside the window
        for r in range(3):
            m.box(at(1.45 + k * 0.36, 0.3, 0.45 + r * 0.4), size(0.33, 0.45, 0.37), GALV + SAGE + RUST)
    m.box(at(0, 0.5, 3.7), size(4.4, 1.15, 0.08), TIN, )
    for t in (-2.0, 2.0):
        m.beam(at(t, 0.1, 2.75), at(t, 0.95, 3.64), 0.08, STEEL)
    m.light(at(0, 1.2, 2.9), 2.4, 7.0)
    cols = 6
    _, at, size = north
    for i in range(cols):  # the platform canopy
        t = -w / 2 + (i + 0.5) * w / cols
        m.box(at(t, 0.78, 4.22 + m.rng.uniform(-0.04, 0.02)), size(w / cols + 0.02, 1.55, 0.07), TIN + SAGE, (-0.14, 0, 0))
    for t in (-6.0, -2.0, 2.0, 6.0):
        m.beam(at(t, 0.1, 3.0), at(t, 1.35, 4.12), 0.09, STEEL)
    m.box(at(-2.0, 0.16, 3.82), size(3.6, 0.06, 0.46), CREAM)
    m.text("TICKETS", at(-2.0, 0.2, 3.82), 0.28, DARK, turn=math.pi)
    roof(m, w, d, h, 2.25, SLATE + SLATE + RUST[:1], "x", over=0.45, style="slate", gable=CREAM, sag=0.18)
    for x in (-3.4, 3.6):
        m.box((x, 0.2, h + 2.55), (0.7, 0.7, 1.7), SOOT_BRICK)
        m.box((x, 0.2, h + 3.46), (0.92, 0.92, 0.13), CONCRETE)
        for s in (-0.18, 0.18):
            m.cyl((x + s, 0.2, h + 3.5), (x + s, 0.2, h + 3.9), 0.11, OXIDE, 8)
    m.save()


def clinic(name):
    """Dr. Lask's: a tin shed with its west side taken off, curtains for a wall, a lamp that is never out."""
    m = Model(name, 45)
    m.frame = Matrix.Rotation(TURNS["W"], 4, "Z")
    w, d, h = 7.9, 8.8, 3.6
    open_d = 2.4
    inner = d - open_d
    m.box((0, 0, 0.09), (w + 0.1, d + 0.1, 0.18), CONCRETE)
    base = m.frame.copy()
    m.frame = base @ Matrix.Translation((0, open_d / 2, 0))
    m.box((0, 0, h / 2), (w, inner, h), DARK)
    f = faces(w, inner)
    for key in ("back", "left", "right"):
        clad(m, f[key], 0.18, h, "tin", SAGE + GALV)
    clad(m, f["front"], 2.6, h, "boards", CREAM)
    clad(m, f["front"], 0.18, 2.6, "planks", PLASTER)
    door(m, f["front"], 1.9, TEAL, w=1.1, lamp=False)
    window(m, f["front"], -1.4, 1.75, True, w=2.2, h=1.0, frame=CREAM)
    for key in ("left", "right"):
        window(m, f[key], 0.4, 2.0, True, w=1.3, h=0.9, frame=CREAM)
    m.frame = base
    for t in (-w / 2 + 0.15, -w / 6, w / 6, w / 2 - 0.15):
        m.beam((t, -d / 2 + 0.18, 0), (t, -d / 2 + 0.18, h), 0.15, TIE)
    m.beam((-w / 2, -d / 2 + 0.18, h - 0.05), (w / 2, -d / 2 + 0.18, h - 0.05), 0.15, WOOD)
    for t0, t1 in ((-w / 2 + 0.3, -w / 6 - 0.6), (w / 2 - 1.05, w / 2 - 0.3)):
        t = t0
        while t < t1:  # curtains drawn back to the posts
            m.box((t + 0.08, -d / 2 + 0.22 + 0.06 * math.sin(t * 9), 1.55), (0.17, 0.07, 2.75), TARP)
            t += 0.15
    m.box((0, -d / 2 + 0.06, h + 0.38), (1.5, 0.07, 0.95), CREAM)
    m.box((0, -d / 2 + 0.01, h + 0.38), (0.72, 0.04, 0.24), TEAL)
    m.box((0, -d / 2 + 0.01, h + 0.38), (0.24, 0.04, 0.72), TEAL)
    m.box((0, -d / 2 + 0.7, h - 0.45), (0.26, 0.26, 0.3), WARM, glow=True)
    m.box((0, -d / 2 + 0.7, h - 0.22), (0.42, 0.42, 0.07), STEEL)
    m.light((0, -d / 2 + 0.7, h - 0.7), 3.0, 8.5)
    roof(m, w, d, h, 2.3, TIN + SAGE, "y", over=0.4, gable=CREAM, tyres=2, sag=0.14)
    m.cyl((w / 2 - 0.75, d / 2 - 1.0, h + 1.2), (w / 2 - 0.75, d / 2 - 1.0, h + 3.2), 0.55, GALV, 12)
    for a in range(3):
        ang = a * math.tau / 3
        m.beam((w / 2 - 0.75 + 0.45 * math.cos(ang), d / 2 - 1.0 + 0.45 * math.sin(ang), h),
               (w / 2 - 0.75 + 0.45 * math.cos(ang), d / 2 - 1.0 + 0.45 * math.sin(ang), h + 1.25), 0.09, STEEL)
    m.save()


def signal_box(name):
    """The landmark: a brick locking room, a timber cabin oversailing it on brackets with the levers black against its
    windows, a slate hip roof, and the home signal on a lattice mast, still at danger. Origin in its south-west tile."""
    m = Model(name, 46, grime=3.0)
    m.frame = Matrix.Translation((1.22, 1.6, 0))
    s, base_h = 3.3, 4.7
    m.box((0, 0, base_h / 2), (s, s, base_h), DARK)
    f = faces(s, s)
    for face in f.values():
        clad(m, face, 0.45, base_h, "brick", BRICK)
        length, at, size = face
        m.box(at(0, 0.08, 0.225), size(length + 0.22, 0.2, 0.45), BLOCK)
        m.box(at(0, 0.1, 2.55), size(length + 0.2, 0.12, 0.14), BLOCK)
        for k in range(10):  # stone quoins up the corners
            wide = 0.42 if k % 2 else 0.28
            for side in (-1, 1):
                m.box(at(side * (length / 2 - wide / 2 + 0.1), 0.12, 0.66 + k * 0.42), size(wide, 0.1, 0.36), BLOCK)
    door(m, f["front"], -0.72, OXIDE)
    window(m, f["front"], 0.72, 1.55, True, w=0.8, h=1.15, frame=CREAM)
    window(m, f["front"], 0.0, 3.55, False, w=1.5, h=0.8, frame=CREAM)
    window(m, f["left"], 0, 1.6, False, w=0.9, h=1.1, frame=CREAM, boarded=True)
    window(m, f["left"], 0, 3.55, True, w=1.3, h=0.8, frame=CREAM)
    window(m, f["back"], 0, 3.55, False, w=1.3, h=0.8, frame=CREAM)

    floor = base_h
    cab = 4.5
    half = cab / 2
    for axis in (0, 1):  # raking timber brackets under the oversail
        for sign in (-1, 1):
            for t in (-1.35, 0.0, 1.35):
                a = [t, sign * (s / 2 + 0.08)]
                b = [t, sign * (half - 0.08)]
                if axis:
                    a.reverse()
                    b.reverse()
                m.beam((*a, floor - 0.85), (*b, floor), 0.14, TIE)
    m.box((0, 0, floor + 0.1), (cab + 0.25, cab + 0.25, 0.2), TIE)
    sill, head, top = floor + 1.1, floor + 2.6, floor + 2.95
    m.box((0, 0, (floor + 0.2 + top) / 2), (cab - 0.36, cab - 0.36, top - floor - 0.2), WARM, glow=True)
    cf = faces(cab - 0.14, cab - 0.14)
    for face in cf.values():
        length, at, size = face
        clad(m, face, floor + 0.2, sill, "boards", OXIDE)
        clad(m, face, head, top, "boards", CREAM)
        m.box(at(0, 0.07, sill), size(length + 0.2, 0.2, 0.1), CREAM)
        m.box(at(0, 0.06, head), size(length + 0.14, 0.14, 0.1), CREAM)
        m.box(at(0, 0.03, sill + 1.03), size(length, 0.07, 0.055), CREAM)
        panes = 8
        for k in range(panes + 1):
            m.box(at(-length / 2 + k * length / panes, 0.03, (sill + head) / 2), size(0.13 if k in (0, panes) else 0.055, 0.09, head - sill), CREAM)
    _, at, size = cf["front"]
    for k in range(7):  # the lever frame, seen against the light
        t = -1.35 + k * 0.45
        lean = 0.12 if k in (2, 5) else -0.06
        m.beam(at(t, -0.03, sill), at(t + lean, -0.03, sill + 0.8), 0.06, DARK)
        m.box(at(t + lean, -0.03, sill + 0.84), size(0.11, 0.07, 0.14), DARK)
    m.box(at(0, 0.13, floor + 0.62), size(3.55, 0.06, 0.56), DARK)
    m.text("BRAKEMAN'S CROSS", at(0, 0.175, floor + 0.62), 0.26, CREAM)

    eave = top
    over = half + 0.65
    for sx in (-1, 1):  # eaves brackets
        for sy in (-1, 1):
            m.beam((sx * half, sy * half, eave - 0.55), (sx * (over - 0.1), sy * (over - 0.1), eave), 0.1, TIE)
    m.box((0, 0, eave + 0.06), (2 * over, 2 * over, 0.12), TIE)
    courses, rise = 11, 2.15
    for k in range(courses):
        t0, t1 = k / courses, (k + 1) / courses
        r0 = over * (1 - t0) * math.sqrt(2) + 0.08
        r1 = over * (1 - t1) * math.sqrt(2)
        z0, z1 = eave + 0.1 + rise * t0, eave + 0.1 + rise * t1 + 0.04
        before = m.frame.copy()
        m.frame = before @ Matrix.Rotation(math.pi / 4, 4, "Z")
        m.cyl((0, 0, z0), (0, 0, z1), r0, SLATE if k not in (3, 7) else RUST, 4, top=max(r1, 0.05))
        m.frame = before
    crown = eave + 0.1 + rise
    m.cyl((0, 0, crown), (0, 0, crown + 0.75), 0.07, STEEL, 6, top=0.02)
    m.lump((0, 0, crown + 0.3), (0.26, 0.26, 0.26), OCHRE)
    stovepipe(m, -1.35, 1.35, eave, eave + 2.2)
    m.cyl((1.5, 1.3, eave + 1.0), (1.72, 1.52, eave + 1.2), 0.42, GALV, 12, top=0.5)  # the dish somebody added
    m.beam((1.35, 1.15, eave + 0.3), (1.5, 1.3, eave + 1.0), 0.07, STEEL)

    # Outside stair up the east wall to a landing at the cabin door.
    east = s / 2 + 0.4  # the stair stays inside the 4x4 footprint
    steps = 16
    run = s + 0.7
    for k in range(steps):
        z = (k + 1) * floor / steps
        m.box((east, -s / 2 - 0.4 + k * run / steps, z), (0.8, run / steps + 0.04, 0.06), GALV)
    lo, hi = (east + 0.42, -s / 2 - 0.55, 0.05), (east + 0.42, -s / 2 - 0.4 + run, floor)
    m.beam(lo, hi, 0.09, STEEL)
    m.beam((lo[0], lo[1], 1.0), (hi[0], hi[1], floor + 0.95), 0.055, RUST)
    for u in (0.0, 0.33, 0.66, 1.0):
        y = lo[1] + (hi[1] - lo[1]) * u
        z = lo[2] + (floor - lo[2]) * u
        m.beam((east + 0.42, y, z), (east + 0.42, y, z + 0.98), 0.055, RUST)
    m.box((east + 0.2, half - 0.15, floor + 0.1), (1.25, 1.5, 0.14), TIE)
    m.beam((east + 0.4, half - 0.25, 0), (east + 0.4, half - 0.25, floor + 1.1), 0.12, TIE)

    # The home signal: a lattice mast off the north-west corner, arm out over the Line.
    mx, my, tall = -1.3, 1.85, 12.4
    for dx in (-0.2, 0.2):
        for dy in (-0.2, 0.2):
            m.beam((mx + dx, my + dy, 0), (mx + dx * 0.55, my + dy * 0.55, tall), 0.07, STEEL)
    z = 0.3
    while z < tall - 0.6:
        w0 = 0.2 * (1 - 0.45 * z / tall)
        for side in (-1, 1):
            m.beam((mx - w0, my + side * w0, z), (mx + w0, my + side * w0, z + 0.6), 0.04, STEEL)
            m.beam((mx + side * w0, my - w0, z), (mx + side * w0, my + w0, z + 0.6), 0.04, STEEL)
        z += 0.6
    arm_z = tall - 0.55
    m.box((mx + 0.85, my - 0.2, arm_z), (1.45, 0.07, 0.3), OXIDE)
    m.box((mx + 1.28, my - 0.24, arm_z), (0.22, 0.04, 0.3), CREAM)
    m.box((mx, my - 0.28, arm_z), (0.3, 0.2, 0.34), DARK)
    m.box((mx, my - 0.4, arm_z), (0.18, 0.06, 0.18), (1.0, 0.10, 0.04), glow=True)
    m.cyl((mx, my, tall), (mx, my, tall + 0.55), 0.06, OCHRE, 6, top=0.015)
    m.light((0, -3.0, floor + 1.9), 3.6, 14.0)
    m.light((0, 3.0, floor + 1.9), 2.6, 12.0)
    m.save()


def underpass(name):
    """Where a road goes under the raised Line: poured abutments either side of a 3-tile opening, a concrete lintel
    carrying the ballast bed (the track rests on it), wing walls, a stencilled clearance bar, a drain grate, one sodium
    lamp and a timber prop somebody added. 5 x 5 tiles; the opening runs south to north between x 0.5 and 3.5.
    The model stands on the abutment tile, whose ground is half way up the cutting wall (the west corners at the crest,
    3.5 m, the east corners at the road): the origin is that tile's middle, 1.75 m above the road and 1.75 m under the top
    of the ballast bed."""
    m = Model(name, 49, grime=2.6)
    m.frame = Matrix.Translation((0, 0, -1.75))
    deck, lintel = 2.6, 0.7
    top = deck + lintel
    ballast = [(0.23, 0.22, 0.20), (0.27, 0.25, 0.22), (0.20, 0.19, 0.18)]
    patch = [(0.50, 0.47, 0.41), (0.36, 0.35, 0.32)]
    for side, cx in (("w", 0.1), ("e", 3.9)):
        m.box((cx, 2.0, (top - 0.2) / 2), (0.8, 4.6, top - 0.2), CONCRETE)
        m.box((cx + (-0.08 if side == "w" else 0.08), 2.0, 0.14), (0.96, 4.76, 0.28), BLOCK)
        face = 0.5 if side == "w" else 3.5
        grow = 1 if side == "w" else -1
        for k in range(4):  # formwork seams on the road side
            m.box((face + grow * 0.01, 2.0, 0.55 + k * 0.62), (0.03, 4.6, 0.045), DARK)
        for k in range(5):  # tie holes in the pour
            for j in range(3):
                m.box((face + grow * 0.01, 0.7 + k * 0.9, 0.9 + j * 0.62), (0.03, 0.09, 0.09), DARK)
        for _ in range(7):  # rust streaks running down from the lintel
            y = m.rng.uniform(0.0, 4.0)
            h = m.rng.uniform(0.5, 1.7)
            m.box((face + grow * 0.012, y, deck - h / 2), (0.03, m.rng.uniform(0.05, 0.14), h), RUST)
        m.box((face + grow * 0.015, 3.1, 1.2), (0.03, 0.9, 0.7), patch)  # a patch, poured later
    m.box((2.0, 2.0, deck + lintel / 2), (5.0, 4.8, lintel), CONCRETE)
    m.box((2.0, 2.0, deck - 0.03), (3.2, 4.8, 0.06), DARK)  # the soffit, black with damp
    m.box((2.3, 2.0, deck - 0.065), (1.1, 2.2, 0.02), DARK)
    m.box((2.0, 2.0, top + 0.1), (5.0, 4.4, 0.2), ballast)
    for side in (-1, 1):  # parapets along the portal faces, a rail fence on top
        y = 2.0 + side * 2.3
        m.box((2.0, y, top + 0.2), (5.0, 0.2, 0.4), CONCRETE)
        for x in (-0.3, 1.0, 2.3, 3.6, 4.3):
            m.cyl((x, y, top + 0.4), (x, y, top + 1.15), 0.035, RUST, 6)
        m.beam((-0.4, y, top + 1.1), (4.4, y, top + 1.1), 0.06, RUST)
        m.beam((-0.4, y, top + 0.75), (4.4, y, top + 0.75), 0.05, RUST)
    # The clearance bar and its stencil, on both portals.
    for face_y, turn in ((-0.42, 0.0), (4.42, math.pi)):
        sign = 1 if face_y < 2 else -1
        for k in range(10):
            m.box((0.0 + 0.5 + k * 0.3, face_y + sign * 0.0, deck - 0.1),
                  (0.3, 0.05, 0.16), CREAM if k % 2 else DARK)
        m.text("LINE 7  CLEARANCE 2.6 M", (2.0, face_y - sign * 0.03, deck + 0.3), 0.2, CREAM, turn=turn)
    # The track over the span, as the Line's own pieces are made: a crowned bed, sleepers, two rails 1.5 m apart.
    bed = top + 0.2
    m.box((2.0, 2.0, bed + 0.12), (5.0, 2.4, 0.24), ballast)
    for k in range(10):
        m.box((0.0 + k * 0.5, 2.0 + m.rng.uniform(-0.05, 0.05), bed + 0.245), (0.25, m.rng.uniform(2.42, 2.58), 0.15), TIE,
              (0, 0, m.rng.uniform(-0.035, 0.035)))
    for side in (-0.75, 0.75):
        m.box((2.0, 2.0 + side, bed + 0.43), (5.0, 0.075, 0.18), RUST)
        m.box((2.0, 2.0 + side, bed + 0.52), (5.0, 0.07, 0.03), [(0.42, 0.37, 0.33)])
    # Wing walls, splayed out from the corners and stepped down.
    for cx, spin in ((-0.1, 0.5), (4.1, -0.5)):
        for face_y, dy in ((-0.15, -1), (4.15, 1)):
            m.box((cx + (-0.1 if spin > 0 else 0.1), face_y, 0.8), (0.28, 0.9, 1.6), CONCRETE,
                  (0, 0, -dy * spin))
    # Inside: a drain grate down the middle of the road, a conduit along the wall, cable loops, the lamp.
    m.box((2.0, 2.0, 0.015), (1.5, 3.4, 0.03), DARK)
    for k in range(9):
        m.box((1.4 + k * 0.15, 2.0, 0.04), (0.035, 3.3, 0.05), GALV)
    m.beam((0.62, -0.2, deck - 0.2), (0.62, 4.2, deck - 0.2), 0.07, STEEL)
    for y in (0.4, 1.9, 3.4):
        m.box((0.6, y, deck - 0.2), (0.12, 0.1, 0.16), GALV)
    m.box((0.62, 2.3, deck - 0.55), (0.2, 0.28, 0.4), SAGE)  # junction box, still sealed
    for y0 in (0.9, 2.8):  # dead cable, sagging between brackets
        pts = [(0.62, y0, deck - 0.2), (1.0, y0 + 0.1, deck - 0.8), (1.5, y0 + 0.25, deck - 1.1), (2.0, y0 + 0.35, deck - 0.6),
               (2.3, y0 + 0.4, deck - 0.05)]
        for a, b in zip(pts, pts[1:]):
            m.beam(a, b, 0.045, DARK)
    m.cyl((2.0, 2.0, deck - 0.02), (2.0, 2.0, deck - 0.22), 0.2, SAGE, 10)
    m.cyl((2.0, 2.0, deck - 0.22), (2.0, 2.0, deck - 0.3), 0.15, SODIUM, 8, glow=True)
    for a in range(4):
        ang = a * math.tau / 4 + 0.4
        m.beam((2.0 + 0.17 * math.cos(ang), 2.0 + 0.17 * math.sin(ang), deck - 0.2),
               (2.0 + 0.17 * math.cos(ang), 2.0 + 0.17 * math.sin(ang), deck - 0.34), 0.025, STEEL)
    m.light((2.0, 2.0, deck - 0.5), 3.0, 8.5)
    # The shoring somebody put in when the lintel started to crack: a prop and a brace on the east abutment.
    m.beam((3.28, 1.2, 0.1), (3.28, 1.2, deck - 0.02), 0.16, TIE)
    m.beam((3.5, 1.2, 0.9), (3.28, 1.2, deck - 0.5), 0.1, TIE)
    m.box((3.28, 1.2, 0.04), (0.4, 0.4, 0.08), TIE)
    m.box((3.28, 1.2, deck), (0.5, 0.3, 0.06), TIE)
    for x, y in ((-0.45, -0.1), (4.45, 4.15)):  # weeds on the wing tops and rebar in a broken corner
        m.lump((x, y, top + 0.05), (0.35, 0.3, 0.25), MOSS)
    for k in range(3):
        m.cyl((4.2 + k * 0.1, -0.35, top - 0.1), (4.2 + k * 0.1 + 0.05, -0.6, top + 0.15), 0.02, RUST, 5)
    m.save()


def tunnel(name):
    """The west mouth of the Line: a company portal in poured stone, hillside slumped over it, dark inside."""
    m = Model(name, 47, grime=4.0)
    rng = m.rng
    for side in (-1, 1):
        y = side * 3.6
        z = 0.0
        while z < 6.4:
            h = 0.64
            m.box((0, y, z + h / 2), (3.0, 2.6, h - 0.035), CONCRETE)
            z += h
        for k in range(4):  # wing walls stepping down
            m.box((0.9 + k * 0.45, side * (5.15 + k * 0.85), (5.2 - k * 1.25) / 2), (1.2, 0.95, 5.2 - k * 1.25), CONCRETE)
    r, spring = 2.3, 2.5
    n = 11
    for k in range(n):
        a = math.pi * (k + 0.5) / n
        rr = r + 0.38
        m.box((0.1, rr * math.cos(a), spring + rr * math.sin(a)), (3.2, 0.72, 0.8), BLOCK if k != n // 2 else CREAM,
              (a - math.pi / 2, 0, 0))
    for yk in range(-5, 6):
        y = yk * 0.45
        low = spring + math.sqrt(max((r + 0.6) ** 2 - y * y, 0)) if abs(y) < r + 0.6 else spring
        if low < 6.4:
            m.box((-0.05, y, (low + 6.4) / 2), (2.8, 0.46, 6.4 - low), CONCRETE)
    m.box((0, 0, 6.55), (3.3, 10.1, 0.32), BLOCK)
    m.box((1.6, 0, 6.0), (0.08, 3.2, 0.55), OXIDE)
    for k in range(9):
        m.box((1.66, -1.36 + k * 0.34, 6.0), (0.04, 0.22 if k != 4 else 0.08, 0.3), CREAM)
    m.box((-1.25, 0, 2.45), (0.3, 4.7, 4.9), (0.015, 0.015, 0.02))
    for _ in range(46):
        x, y = rng.uniform(-6.5, 0.6), rng.uniform(-8, 8)
        base = 6.3 * (1 - (abs(y) / 9) ** 2) + 0.6
        if abs(y) < 2.6 and x > -1.6:
            z = 6.9
        else:
            z = base * rng.uniform(0.35, 0.85)
        s = rng.uniform(2.0, 3.8)
        if abs(y) < 5.3 and x + s * 0.55 > 0.9 and z - s * 0.35 < 6.2:
            continue
        if abs(y) < 2.5 + s * 0.6 and z - s * 0.35 < 5.0 and x > -1.5 - s * 0.6:
            continue
        m.lump((x, y, z), (s, s * rng.uniform(0.9, 1.3), s * 0.7), EARTH + MOSS)
    for y, length in ((-2.9, 2.2), (-0.8, 1.2), (1.9, 2.8), (3.4, 1.7), (4.3, 2.5)):
        for k in range(int(length / 0.3)):
            m.box((1.58, y + 0.12 * math.sin(k * 1.9), 6.5 - k * 0.3), (0.14, rng.uniform(0.25, 0.5), 0.33), MOSS)
    m.box((1.6, 3.3, 3.6), (0.3, 0.45, 0.12), STEEL)
    m.box((1.75, 3.3, 3.45), (0.24, 0.3, 0.22), SODIUM, glow=True)
    m.light((2.6, 3.3, 3.2), 2.6, 9.0)
    m.save()


def billboard(name):
    """An advertising board across the Line from the platform, facing south at it, a lamp out over each side."""
    m = Model(name, 48, grime=2.5)
    for x in (-3.0, 3.0):
        m.beam((x, 0.25, 0), (x, 0.25, 6.3), 0.24, STEEL)
        m.box((x, 0.25, 0.25), (0.75, 0.75, 0.5), CONCRETE)
        m.beam((x, 2.1, 0), (x, 0.35, 4.6), 0.14, RUST)
    m.beam((-3, 0.25, 0.7), (3, 0.25, 2.6), 0.09, RUST)
    m.beam((3, 0.25, 0.7), (-3, 0.25, 2.6), 0.09, RUST)
    low, high = 3.0, 6.5
    m.box((0, 0.06, (low + high) / 2), (8.4, 0.16, high - low + 0.3), TIE)
    cols, rows = 12, 5
    for i in range(cols):
        for j in range(rows):
            gone = (i, j) in ((10, 4), (11, 4), (11, 3), (0, 0))
            pal = TIN if gone else TEAL if j >= 2 else CREAM
            m.box((-4.05 + (i + 0.5) * 8.1 / cols, -0.06, low + (j + 0.5) * (high - low) / rows),
                  (8.1 / cols - 0.008, 0.04, (high - low) / rows - 0.008), [pal[0]] if not gone else pal)
    m.text("THE 6:40 GETS YOU HOME", (-0.3, -0.1, 5.55), 0.42, CREAM)
    m.text("IN TIME FOR IT TO MATTER", (-0.3, -0.1, 4.85), 0.3, CREAM)
    m.text("MERIDIAN FREIGHT & PASSENGER", (0, -0.1, 3.68), 0.25, OXIDE)
    for x, z, wide, tall, tilt in ((3.3, 4.2, 0.9, 1.2, 0.1), (-3.5, 3.75, 0.7, 0.9, -0.14)):
        m.box((x, -0.12, z), (wide, 0.03, tall), PLASTER, (0, tilt, 0))
    m.box((0, -0.5, low - 0.22), (8.2, 0.75, 0.09), GALV)
    for x in (-3.5, 3.5):
        m.beam((x, 0.0, high + 0.1), (x, -0.55, high + 0.75), 0.07, STEEL)
        m.beam((x, -0.55, high + 0.75), (x, -1.25, high + 0.6), 0.07, STEEL)
        m.cyl((x, -1.3, high + 0.32), (x, -1.3, high + 0.6), 0.3, SAGE, 10, top=0.1)
        m.cyl((x, -1.3, high + 0.22), (x, -1.3, high + 0.33), 0.16, SODIUM, 8, glow=True)
        m.light((x * 0.8, -1.7, high - 0.6), 3.2, 8.5)
    m.save()


def yard_wall(name, seed, length, along_y=False):
    """Pell's wall: sleepers stood on end for posts, whatever sheet came in between them, tyres on top."""
    m = Model(name, seed, grime=1.2)
    rng = m.rng
    if along_y:
        m.frame = Matrix.Rotation(math.pi / 2, 4, "Z")
    m.box((0, 0, 0.17), (length, 0.6, 0.34), CONCRETE)
    bays = max(2, round(length / 2.1))
    step = length / bays
    for i in range(bays + 1):
        x = -length / 2 + i * step
        x = min(max(x, -length / 2 + 0.13), length / 2 - 0.13)
        for off in (-0.17, 0.17):
            h = rng.uniform(2.3, 2.62)
            m.box((x, off, h / 2), (0.25, 0.16, h), TIE, (0, rng.uniform(-0.03, 0.03), 0))
    for i in range(bays):
        x0 = -length / 2 + i * step
        kind = rng.choice(("tin", "tin", "tin", "planks", "door"))
        h = rng.uniform(1.95, 2.3)
        if kind == "planks":
            z = 0.34
            while z < h:
                m.box((x0 + step / 2, 0, z + 0.11), (step, 0.12, 0.21), GREYWOOD + WOOD, (0, rng.uniform(-0.02, 0.02), 0))
                z += 0.23
        else:
            pal = [rng.choice(RUST + TIN)]
            t = 0.0
            while t < step - 0.01:
                run = min(0.16, step - t)
                ridge = int(t / 0.16) % 2
                m.box((x0 + t + run / 2, 0.035 * ridge - 0.017, (0.3 + h) / 2), (run, 0.06, h - 0.3), pal)
                t += run
            if kind == "door":  # a car door bolted over a hole
                for s in (-1, 1):
                    m.box((x0 + step / 2, s * 0.1, 0.95), (1.05, 0.06, 0.75), TEAL if rng.random() < 0.5 else OXIDE)
                    m.box((x0 + step / 2 + 0.08, s * 0.135, 1.13), (0.7, 0.04, 0.27), GLASS)
        m.box((x0 + step / 2, 0, 2.02), (step, 0.3, 0.12), TIE)
        if rng.random() < 0.55:
            m.tyre(x0 + step * rng.uniform(0.3, 0.7), 0, 2.56 if rng.random() < 0.3 else 2.42, 0.28, upright=True)
    m.save()


def footbridge(name):
    """Planks over the canal between welded pipe rails. Origin: middle of the deck."""
    m = Model(name, 55, grime=0)
    rng = m.rng
    w, length = 2.7, 7.6
    for x in (-1.0, 1.0):
        m.box((x, 0, -0.16), (0.22, length, 0.28), RUST)
    y = -length / 2
    while y < length / 2 - 0.05:
        run = min(rng.uniform(0.22, 0.3), length / 2 - y)
        if rng.random() > 0.035:
            pal = NEWWOOD if rng.random() < 0.1 else GREYWOOD + WOOD
            m.box((rng.uniform(-0.05, 0.05), y + run / 2, 0.02), (w, run - 0.03, 0.08), pal, (0, rng.uniform(-0.01, 0.01), rng.uniform(-0.02, 0.02)))
        y += run
    for x in (-1.3, 1.3):
        for i in range(6):
            yy = -length / 2 + 0.1 + i * (length - 0.2) / 5
            m.cyl((x, yy, 0), (x, yy, 1.08), 0.05, RUST, 6)
        for z in (0.58, 1.08):
            m.cyl((x, -length / 2, z), (x, length / 2, z), 0.04, GALV if z > 1 else RUST, 6)
    for yy in (-2.1, 2.1):
        for x in (-0.95, 0.95):
            m.cyl((x, yy, -2.0), (x, yy, -0.2), 0.14, TIE, 8)
    m.beam((1.3, length / 2 - 0.1, 1.05), (1.3, length / 2 - 0.1, 2.5), 0.08, STEEL)
    m.box((1.08, length / 2 - 0.1, 2.42), (0.22, 0.22, 0.26), WARM, glow=True)
    m.light((0.9, length / 2 - 0.1, 2.2), 1.8, 6.5)
    m.save()


def loading_step(name):
    """Where the lane meets the water: a timber stage on piles and three steps down. Origin: middle of the stage."""
    m = Model(name, 56, grime=0)
    rng = m.rng
    w, length = 2.0, 4.0
    for x in (-0.85, 0.85):
        for y in (-1.8, 0.0, 1.8):
            m.cyl((x, y, -1.8), (x, y, 0.55 if y < 0 and x > 0 else 0.05), 0.14, TIE, 8)
    y = -length / 2
    while y < length / 2 - 0.05:
        run = 0.26
        m.box((0, y + run / 2, 0.08), (w, run - 0.03, 0.1), GREYWOOD + WOOD, (0, 0, rng.uniform(-0.02, 0.02)))
        y += run
    for k in range(3):
        m.box((0, -length / 2 - 0.2 - k * 0.32, -0.12 - k * 0.24), (w * 0.8, 0.34, 0.1), MOSS if k == 2 else GREYWOOD)
    m.tyre(1.06, -0.9, -0.15, 0.26, upright=True)
    m.cyl((-0.6, 1.3, 0.13), (-0.6, 1.3, 0.45), 0.19, GALV, 10, top=0.23)
    m.save()


# ---- Props. Each keeps the origin and size of the model it replaces.

def lamp(name):
    """The company's lamp: a concrete post with a steel swan neck, conduit added outside. Arm towards -Y."""
    m = Model(name, 61, grime=1.4)
    m.cyl((0, 0, 0), (0, 0, 2.75), 0.11, CONCRETE, 8, top=0.075)
    m.cyl((0, 0, 0), (0, 0, 0.3), 0.19, BLOCK, 8)
    pts = [(0, 0, 2.7), (0, -0.05, 2.95), (0, -0.22, 3.1), (0, -0.48, 3.08)]
    for a, b in zip(pts, pts[1:]):
        m.cyl(a, b, 0.04, STEEL, 6)
    m.cyl((0, -0.52, 2.86), (0, -0.52, 3.06), 0.23, SAGE, 10, top=0.07)
    m.cyl((0, -0.52, 2.77), (0, -0.52, 2.88), 0.11, SODIUM, 8, glow=True)
    m.box((0, 0.13, 1.45), (0.16, 0.12, 0.3), GALV)
    m.cyl((0.09, 0.08, 1.55), (0.07, 0.06, 2.6), 0.022, GALV, 5)
    m.light((0, -0.55, 2.6), 4.5, 11.0)
    m.save()


def scales(name):
    """Mara's scales: a freight platform scale with the big dial, weights stacked, the count on a slate."""
    m = Model(name, 62, grime=0.5)
    m.box((0.15, 0, 0.09), (1.15, 0.9, 0.18), TIE)
    m.box((0.15, 0, 0.2), (1.05, 0.8, 0.05), GALV)
    m.cyl((0.9, 0.3, 0), (0.9, 0.3, 1.5), 0.06, SAGE, 8)
    m.cyl((0.9, 0.38, 1.68), (0.9, 0.22, 1.68), 0.27, SAGE, 16)
    m.cyl((0.9, 0.22, 1.68), (0.9, 0.19, 1.68), 0.22, CREAM, 16)
    m.box((0.95, 0.175, 1.74), (0.025, 0.02, 0.19), OXIDE, (0, 0.6, 0))
    for z, r in ((0.07, 0.16), (0.19, 0.13), (0.3, 0.1)):
        m.cyl((1.2, -0.2, z - 0.06), (1.2, -0.2, z + 0.05), r, STEEL, 12)
    m.box((-0.05, 0.05, 0.38), (0.4, 0.4, 0.3), NEWWOOD, (0, 0, -0.26))
    m.box((-0.33, -0.36, 0.5), (0.5, 0.05, 0.72), WOOD, (0.28, 0, 0))
    m.box((-0.33, -0.39, 0.51), (0.42, 0.03, 0.6), DARK, (0.28, 0, 0))
    for k in range(5):
        m.box((-0.46 + k * 0.065, -0.41 - 0.0, 0.64), (0.02, 0.025, 0.16), CREAM, (0.28, 0, 0))
    m.save()


def cookfire(name):
    m = Model(name, 63, grime=0)
    for k in range(9):
        a = k * math.tau / 9
        s = m.rng.uniform(0.17, 0.25)
        m.lump((0.36 * math.cos(a), 0.36 * math.sin(a), s * 0.28), (s, s, s * 0.7), BLOCK)
    for a in (0.3, 1.5, 2.6):
        m.cyl((-0.28 * math.cos(a), -0.28 * math.sin(a), 0.1), (0.28 * math.cos(a), 0.28 * math.sin(a), 0.14), 0.055, TIE, 6)
    for _ in range(10):
        s = m.rng.uniform(0.07, 0.13)
        m.box((m.rng.uniform(-0.2, 0.2), m.rng.uniform(-0.2, 0.2), 0.1), (s, s, s), EMBER, (0, 0, m.rng.uniform(0, 3)), glow=True)
    apex = (0, 0, 0.88)
    for a in (0.0, 2.1, 4.2):
        m.beam((0.43 * math.cos(a), 0.43 * math.sin(a), 0), apex, 0.04, STEEL)
    m.beam(apex, (0, 0, 0.56), 0.015, STEEL)
    m.cyl((0, 0, 0.3), (0, 0, 0.56), 0.17, DARK, 12, top=0.2)
    m.cyl((0, 0, 0.55), (0, 0, 0.57), 0.17, OCHRE, 12)
    m.light((0, 0, 0.6), 3.2, 7.5)
    m.save()


def workbench_prop(name):
    m = Model(name, 64, grime=0.6)
    for i in range(4):
        m.box((0.5, -0.27 + i * 0.18, 0.88), (1.78, 0.17, 0.07), GREYWOOD + WOOD)
    for x, y in ((-0.28, -0.26), (-0.28, 0.26), (1.28, 0.26)):
        m.box((x, y, 0.42), (0.11, 0.11, 0.84), TIE)
    m.box((1.28, -0.26, 0.2), (0.22, 0.22, 0.4), OXIDE)
    m.beam((1.28, -0.26, 0.4), (1.28, -0.26, 0.85), 0.07, STEEL)
    m.box((0.5, 0, 0.28), (1.6, 0.6, 0.05), WOOD)
    m.box((0.1, 0, 0.45), (0.5, 0.42, 0.3), TEAL)
    m.box((0.85, 0.02, 0.41), (0.42, 0.4, 0.22), RUST)
    m.box((0.5, 0.33, 1.28), (1.78, 0.06, 0.74), TIN[:2])
    for k, (wide, tall) in enumerate(((0.08, 0.34), (0.22, 0.09), (0.06, 0.4), (0.16, 0.16), (0.07, 0.28), (0.3, 0.07))):
        m.box((-0.2 + k * 0.29, 0.28, 1.35), (wide, 0.04, tall), STEEL + RUST)
    m.box((-0.2, -0.2, 0.99), (0.2, 0.26, 0.16), STEEL)
    m.box((-0.2, -0.36, 0.99), (0.2, 0.08, 0.14), STEEL)
    m.beam((1.25, 0.25, 0.92), (1.25, 0.25, 1.5), 0.03, STEEL)
    m.box((1.15, 0.1, 1.52), (0.24, 0.32, 0.12), SAGE)
    m.box((1.15, 0.1, 1.45), (0.14, 0.2, 0.04), WARM, glow=True)
    m.light((1.0, -0.1, 1.35), 1.6, 4.5)
    m.save()


def bench_prop(name):
    """Platform bench: company cast ends, slats replaced one at a time over the years."""
    m = Model(name, 65, grime=0.5)
    for x in (-0.28, 1.28):
        m.box((x, -0.05, 0.22), (0.09, 0.45, 0.44), SAGE)
        m.box((x, 0.2, 0.72), (0.09, 0.09, 0.62), SAGE, (-0.18, 0, 0))
    for i in range(3):
        m.box((0.5, -0.2 + i * 0.15, 0.46), (1.68, 0.13, 0.05), NEWWOOD if i == 1 else WOOD)
    for i, z in enumerate((0.66, 0.84, 1.0)):
        m.box((0.5, 0.17 + i * 0.033, z), (1.68, 0.045, 0.13), GREYWOOD if i == 2 else WOOD, (-0.18, 0, 0))
    m.save()


def timetable(name):
    """The timetable board: still chalked up every morning, the arrivals column one word all the way down."""
    m = Model(name, 66, grime=0.8)
    for x in (-0.38, 1.38):
        m.beam((x, 0, 0), (x, 0, 2.6), 0.11, TIE)
    m.box((0.5, 0, 1.75), (1.9, 0.09, 1.45), WOOD)
    m.box((0.5, -0.06, 1.75), (1.72, 0.05, 1.28), DARK)
    for r in range(6):
        z = 2.25 - r * 0.2
        m.box((0.02, -0.095, z), (0.5, 0.02, 0.07), CREAM)
        m.box((0.92, -0.095, z), (0.62, 0.02, 0.07), OCHRE)
    for side in (-1, 1):
        m.box((0.5, side * 0.12, 2.64), (2.1, 0.34, 0.06), TIN, (side * 0.45, 0, 0))
    m.box((0.5, -0.11, 1.04), (1.5, 0.12, 0.04), WOOD)
    m.box((0.95, -0.12, 1.08), (0.09, 0.03, 0.03), CREAM)
    m.save()


def departures(name):
    """The departures board at the stop: the company's flip board on a post, half its flaps gone, lamp over it."""
    m = Model(name, 67, grime=1.0)
    m.cyl((0, 0, 0), (0, 0, 2.3), 0.09, CONCRETE, 8)
    m.box((0, 0, 2.55), (1.25, 0.24, 0.85), SAGE)
    for r in range(4):
        for c in range(8):
            if m.rng.random() < 0.22:
                continue
            m.box((-0.49 + c * 0.14, -0.135, 2.83 - r * 0.185), (0.12, 0.04, 0.15), CREAM if m.rng.random() < 0.6 else DARK)
    m.box((0, -0.22, 3.07), (1.35, 0.6, 0.06), TIN, (0.25, 0, 0))
    m.box((0, -0.3, 2.99), (0.5, 0.12, 0.05), SODIUM, glow=True)
    m.light((0, -0.7, 2.6), 1.8, 5.0)
    m.save()


def counter(name):
    """One tile of Bel's counter, facing the street to the south."""
    m = Model(name, 68, grime=0.8)
    m.frame = Matrix.Rotation(math.pi, 4, "Z")
    m_flip = Matrix.Identity(4)
    m.box((0, -0.32, 0.5), (1.0, 0.3, 1.0), DARK)
    clad(m, (1.0, lambda t, o, z: tuple(m_flip @ Vector((t, -0.45 - o, z))), lambda t, o, z: (t, o, z)), 0.06, 0.98, "planks", TEAL)
    m.box((0, -0.3, 1.04), (1.02, 0.46, 0.08), WOOD)
    m.box((-0.25, -0.28, 1.14), (0.22, 0.22, 0.13), GALV)
    m.box((0.22, -0.32, 1.13), (0.3, 0.2, 0.1), CLOTH)
    m.save()


def teller(name):
    """The ticket window: brass bars, a shelf worn pale, light on behind."""
    m = Model(name, 69, grime=0.8)
    m.frame = Matrix.Rotation(math.pi, 4, "Z")
    m.box((0, 0, 0.5), (1.02, 0.5, 1.0), OXIDE)
    m.box((0, -0.04, 1.03), (1.02, 0.6, 0.07), NEWWOOD)
    m.box((0, 0.2, 1.57), (0.82, 0.06, 1.0), WARM, glow=True)
    for x in (-0.46, 0.46):
        m.box((x, 0.08, 1.58), (0.1, 0.4, 1.05), CREAM)
    m.box((0, 0.08, 2.12), (1.02, 0.4, 0.1), CREAM)
    for k in range(6):
        m.cyl((-0.35 + k * 0.14, -0.08, 1.2), (-0.35 + k * 0.14, -0.08, 2.08), 0.016, OCHRE, 6)
    m.cyl((-0.4, -0.08, 1.2), (0.4, -0.08, 1.2), 0.02, OCHRE, 6)
    m.light((0, -0.9, 1.7), 1.6, 4.5)
    m.save()


def cot(name):
    m = Model(name, 70, grime=0.4)
    for x in (-0.42, 1.3):
        for y in (-0.31, 0.31):
            m.cyl((x, y, 0), (x, y, 0.6 if x < 0 else 0.48), 0.028, GALV, 6)
        m.cyl((x, -0.31, 0.58 if x < 0 else 0.46), (x, 0.31, 0.58 if x < 0 else 0.46), 0.025, GALV, 6)
    for y in (-0.31, 0.31):
        m.cyl((-0.42, y, 0.38), (1.3, y, 0.38), 0.028, GALV, 6)
    m.box((0.44, 0, 0.47), (1.68, 0.6, 0.15), PLASTER)
    m.box((0.75, 0, 0.56), (1.05, 0.63, 0.06), TARP)
    m.box((-0.17, 0, 0.6), (0.34, 0.48, 0.11), CREAM)
    m.cyl((1.12, 0.33, 0), (1.12, 0.33, 1.68), 0.022, GALV, 6)
    m.box((1.12, 0.24, 1.56), (0.13, 0.06, 0.26), CREAM)
    m.save()


def crossbuck(name):
    m = Model(name, 71, grime=0.8)
    m.cyl((0, 0, 0), (0, 0, 2.15), 0.06, CONCRETE, 8)
    for a in (0.62, -0.62):
        for k in range(5):
            u = -0.4 + k * 0.2
            m.box((u * math.cos(a), -0.08, 1.82 + u * math.sin(a)), (0.2, 0.035, 0.15), OXIDE if k % 2 else CREAM, (0, -a, 0))
    m.cyl((0, -0.07, 1.25), (0, -0.14, 1.25), 0.12, STEEL, 10)
    m.cyl((0, -0.14, 1.25), (0, -0.165, 1.25), 0.09, OXIDE, 10)
    m.save()


def barrier(name):
    """Crossing barrier, stuck up since the last train, a counterweight made of somebody's engine block."""
    m = Model(name, 72, grime=0.8)
    m.box((0, 0, 0.55), (0.3, 0.22, 1.1), SAGE)
    a = math.radians(76)
    for k in range(9):
        r = 0.12 + k * 0.29
        m.box((r * math.cos(a), -0.14, 0.98 + r * math.sin(a) * 0.58), (0.1, 0.07, 0.18), OXIDE if k % 2 else CREAM)
    m.box((-0.3, -0.14, 0.82), (0.34, 0.26, 0.3), RUST)
    m.save()


def burn_barrel(name):
    m = Model(name, 73, grime=0.5)
    barrel(m, 0, 0, RUST)
    for k in range(5):
        a = k * math.tau / 5
        m.box((0.3 * math.cos(a), 0.3 * math.sin(a), 0.2), (0.07, 0.07, 0.11), EMBER, (0, 0, a), glow=True)
    for _ in range(9):
        s = m.rng.uniform(0.08, 0.15)
        m.box((m.rng.uniform(-0.16, 0.16), m.rng.uniform(-0.16, 0.16), 0.91), (s, s, s), EMBER, (0, 0, m.rng.uniform(0, 3)), glow=True)
    m.beam((-0.2, 0.0, 0.86), (0.12, 0.08, 1.12), 0.06, TIE)
    m.light((0, 0, 1.2), 2.6, 6.5)
    m.save()


def spool(name):
    m = Model(name, 74, grime=0.4)
    for z0, z1 in ((0, 0.09), (0.55, 0.64)):
        m.cyl((0, 0, z0), (0, 0, z1), 0.43, GREYWOOD, 16)
    m.cyl((0, 0, 0.09), (0, 0, 0.55), 0.25, DARK, 12)
    for k in range(6):
        m.cyl((0, 0, 0.11 + k * 0.07), (0, 0, 0.165 + k * 0.07), 0.3 + 0.012 * (k % 2), OCHRE if k == 3 else STEEL, 12)
    m.cyl((0, 0, 0.64), (0, 0, 0.66), 0.08, STEEL, 8)
    m.save()


def drum(name, palette, seed, spare):
    m = Model(name, seed, grime=0.5)
    barrel(m, 0, 0, palette)
    if spare:
        m.cyl((0.14, -0.42, 0.11), (0.44, -0.18, 0.11), 0.1, GALV, 8)
    m.save()


def tyre_stack(name):
    m = Model(name, 77, grime=0.4)
    for k in range(3):
        m.tyre(m.rng.uniform(-0.05, 0.05), m.rng.uniform(-0.05, 0.05), 0.09 + k * 0.18, 0.31)
    m.tyre(0.4, 0.1, 0.3, 0.24, upright=True)
    m.save()


def covered_car(name):
    """A car under a tarp for long enough that the tyres have gone down. Runs north from its anchor tile."""
    m = Model(name, 78, grime=0.8)
    length, mid = 4.2, 1.48
    cols, rows = 28, 16
    for i in range(cols):
        t = (i + 0.5) / cols
        cabin = math.exp(-((t - 0.56) / 0.23) ** 4)
        top = 0.82 + 0.57 * cabin
        for j in range(rows):
            u = (j + 0.5) / rows * 2 - 1
            z = top * (1 - 0.42 * abs(u) ** 3) * (0.88 + 0.12 * math.sin(math.pi * t))
            pal = OCHRE if 0.2 < t < 0.3 and -0.6 < u < 0.1 else TARP
            shade = [tuple(c * (1 + 0.1 * math.sin(3.1 * t * 4 + 2.3 * u)) for c in pal[0])]
            m.box((0.5 + u * 0.88, -0.6 + t * length, (z + 0.16) / 2 + z * 0.02), (1.78 / rows + 0.01, length / cols + 0.01, z - 0.12), shade)
    for y in (0.15, 2.45):
        for x in (-0.3, 1.3):
            m.cyl((x, y, 0.27), (x + (0.2 if x < 0 else -0.2), y, 0.27), 0.29, TYRE, 12)
    for x, y in ((-0.3, -0.45), (1.3, 3.45)):
        m.box((x, y, 0.1), (0.3, 0.2, 0.2), BLOCK)
    m.save()


def jerrycan(name):
    m = Model(name, 79, grime=0.3)
    for x, pal, turn in ((0.0, SAGE, 0.0), (0.2, OXIDE, 0.25)):
        m.box((x, 0.03, 0.22), (0.16, 0.3, 0.42), [pal[0]], (0, 0, turn))
        m.box((x, 0.03, 0.47), (0.05, 0.18, 0.06), STEEL, (0, 0, turn))
    m.save()


def cargo_loose(name):
    """What has not made it into a stack yet: crates off their pallet, sacks, a handcart left where it emptied."""
    m = Model(name, 80, grime=0.7)
    rng = m.rng
    m.box((0, 0, 0.08), (1.25, 1.05, 0.16), GREYWOOD)
    for x, y, z, s in ((-0.28, 0.1, 0.16, 0.66), (0.4, 0.14, 0.16, 0.56), (-0.2, 0.08, 0.82, 0.5), (0.75, -0.75, 0, 0.48)):
        turn = (0, 0, rng.uniform(-0.3, 0.3))
        m.box((x, y, z + s / 2), (s, s, s), NEWWOOD + WOOD, turn)
        for dz in (0.06, s - 0.06):
            m.box((x, y, z + dz), (s + 0.04, s + 0.04, 0.07), TIE, turn)
    for x, y in ((-0.75, -0.6), (-0.3, -0.75), (-0.55, -0.66)):
        m.lump((x, y, 0.17 if x != -0.55 else 0.42), (0.6, 0.42, 0.34), CANVAS)
    m.box((1.2, 0.55, 0.5), (0.75, 1.15, 0.08), WOOD, (0.22, 0, 0))
    for x in (0.78, 1.62):
        for k in range(12):
            a = k * math.tau / 12
            m.box((x, 0.6 + 0.37 * math.cos(a), 0.4 + 0.37 * math.sin(a)), (0.06, 0.2, 0.07), STEEL, (a + math.pi / 2, 0, 0))
    for x in (0.95, 1.45):
        m.beam((x, 0.0, 0.62), (x, -0.95, 0.83), 0.05, TIE)
    m.save()



def statue(name):
    """The middle of the square: a brakeman welded out of the railway, lamp held up for a train. Three tiles square,
    origin in the south-west tile."""
    m = Model(name, 81, grime=1.0)
    rng = m.rng
    m.frame = Matrix.Translation((1, 1, 0))
    m.cyl((0, 0, 0), (0, 0, 0.42), 1.42, CONCRETE, 16)
    m.cyl((0, 0, 0.42), (0, 0, 0.46), 1.25, EARTH, 16)
    for _ in range(26):
        a, r = rng.uniform(0, math.tau), rng.uniform(0.75, 1.18)
        s = rng.uniform(0.18, 0.34)
        m.lump((r * math.cos(a), r * math.sin(a), 0.5), (s, s, s * 0.75), MOSS)
    for k in range(3):  # a plinth of sleepers
        for j in (-1, 0, 1):
            c = (j * 0.34, 0, 0.56 + k * 0.2) if k % 2 == 0 else (0, j * 0.34, 0.56 + k * 0.2)
            m.box(c, (0.3, 1.1, 0.19) if k % 2 == 0 else (1.1, 0.3, 0.19), TIE)
    base = 1.07
    for x, lean in ((-0.19, -0.05), (0.19, 0.07)):  # legs of rail
        m.beam((x + lean, 0, base), (x * 0.8, 0, base + 0.95), 0.15, RUST)
        m.box((x + lean, -0.1, base + 0.07), (0.2, 0.42, 0.15), STEEL)
    hip = base + 0.95
    m.box((0, 0, hip + 0.08), (0.52, 0.3, 0.2), STEEL)
    m.cyl((0, 0, hip + 0.15), (0, 0, hip + 0.95), 0.27, RUST, 10, top=0.34)  # a boiler for a chest
    for z in (0.32, 0.55, 0.78):
        m.cyl((0, 0, hip + z), (0, 0, hip + z + 0.045), 0.345, STEEL, 10)
    for s in (-1, 1):  # coat tails of sheet
        m.box((s * 0.3, 0.06, hip - 0.12), (0.06, 0.42, 0.62), TIN, (0, -s * 0.2, 0))
    neck = hip + 0.95
    m.cyl((0, 0, neck), (0, 0, neck + 0.14), 0.09, STEEL, 8)
    m.lump((0, 0, neck + 0.34), (0.4, 0.4, 0.46), GALV)
    m.cyl((0, 0, neck + 0.47), (0, 0, neck + 0.6), 0.25, SAGE, 10, top=0.22)
    m.box((0, -0.26, neck + 0.48), (0.34, 0.24, 0.04), SAGE)
    sh = neck - 0.12
    m.beam((0.38, 0, sh), (0.68, -0.08, sh + 0.42), 0.12, RUST)
    m.beam((0.68, -0.08, sh + 0.42), (0.66, -0.16, sh + 1.0), 0.11, RUST)
    lz = sh + 1.02
    m.cyl((0.66, -0.16, lz), (0.66, -0.16, lz + 0.06), 0.17, STEEL, 8)
    m.cyl((0.66, -0.16, lz + 0.06), (0.66, -0.16, lz + 0.34), 0.13, WARM, 8, glow=True)
    m.cyl((0.66, -0.16, lz + 0.34), (0.66, -0.16, lz + 0.5), 0.19, STEEL, 8, top=0.04)
    m.beam((-0.38, 0, sh), (-0.6, -0.05, sh - 0.5), 0.12, RUST)
    m.beam((-0.6, -0.05, sh - 0.5), (-0.6, -0.22, sh - 0.95), 0.11, RUST)
    m.cyl((-0.6, -0.22, sh - 0.9), (-0.6, -0.32, base - 0.05), 0.035, GALV, 6)  # a flag stick, rag still on it
    m.box((-0.6, -0.4, sh - 1.2), (0.04, 0.3, 0.3), OXIDE, (0.3, 0, 0))
    m.light((0.66, -0.5, lz + 0.3), 3.0, 8.0)
    m.save()


def platform_canopy(name):
    """The dock's shelter: company posts and brackets, a tin roof patched with tarp, lamps hung under it. In the frame
    of station_platform.gd: first tile at the origin, twenty tiles east, the rails to +Y."""
    m = Model(name, 82, grime=0.6)
    rng = m.rng
    length = 20
    posts = 6
    for i in range(posts):
        x = 0.5 + i * (length - 2.0) / (posts - 1)
        m.cyl((x, -0.35, 0), (x, -0.35, 2.55), 0.075, SAGE, 8)
        m.box((x, -0.35, 0.12), (0.3, 0.3, 0.24), CONCRETE)
        for y in (0.55, -1.0):
            m.beam((x, -0.35, 1.85), (x, y, 2.5), 0.065, SAGE)
        m.beam((x, -1.15, 2.58), (x, 0.85, 2.48), 0.1, TIE)
        if i < posts - 1:
            lx = x + (length - 2.0) / (posts - 1) / 2
            m.beam((lx, 0.0, 2.5), (lx, 0.0, 2.3), 0.025, STEEL)
            m.cyl((lx, 0, 2.16), (lx, 0, 2.32), 0.2, SAGE, 10, top=0.06)
            m.cyl((lx, 0, 2.1), (lx, 0, 2.17), 0.1, SODIUM, 8, glow=True)
            if i % 2 == 0:
                m.light((lx, 0, 2.0), 2.4, 6.5)
    x = -0.4
    n = 0
    while x < length - 0.8:
        run = min(rng.uniform(0.95, 1.3), length - 0.6 - x)
        pal = TARP if n in (4, 5, 13) else [rng.choice(TIN + RUST[:2])]
        if n != 9:
            m.box((x + run / 2, -0.15, 2.66 + rng.uniform(-0.02, 0.03)), (run + 0.04, 2.15, 0.05), pal, (-0.05, 0, 0))
            for k in range(3):
                m.box((x + (k + 0.5) * run / 3, -0.15, 2.7), (0.06, 2.12, 0.035), pal, (-0.05, 0, 0))
        x += run
        n += 1
    k = -0.35
    while k < length - 0.8:
        m.box((k + 0.1, 0.9, 2.38 - 0.04 * (int(k * 5) % 2)), (0.19, 0.04, 0.3), CREAM)
        k += 0.22
    for y, turn in ((0.02, 0.0), (0.09, math.pi)):
        m.text("BRAKEMAN'S CROSS", (9.5, y - 0.02, 2.02), 0.22, CREAM, turn=turn)
    m.box((9.5, 0.035, 2.02), (3.3, 0.06, 0.4), DARK)
    m.save()


def vending(name):
    m = Model(name, 83, grime=0.7)
    m.box((0, 0.11, 0.95), (0.92, 0.64, 1.9), OXIDE)
    m.box((0, -0.23, 1.28), (0.72, 0.04, 0.95), DARK)
    for r in range(4):
        m.box((0, -0.235, 0.9 + r * 0.23), (0.7, 0.05, 0.025), GALV)
        for c in range(5):
            if m.rng.random() < 0.7:
                m.cyl((-0.28 + c * 0.14, -0.27, 0.915 + r * 0.23), (-0.28 + c * 0.14, -0.27, 1.06 + r * 0.23), 0.042, CLOTH + GALV + TEAL, 6)
    m.box((0, -0.24, 1.79), (0.78, 0.04, 0.16), (0.35, 0.85, 0.85), glow=True)
    m.box((0, -0.24, 0.45), (0.6, 0.05, 0.22), STEEL)
    m.box((0.27, -0.24, 0.69), (0.2, 0.05, 0.14), WARM, glow=True)
    m.box((-0.2, -0.235, 0.17), (0.34, 0.03, 0.2), TIN)
    for x in (-0.47, 0.47):
        m.box((x, 0.11, 0.95), (0.03, 0.66, 1.92), GALV)
    m.box((0.02, 0.11, 1.95), (1.0, 0.8, 0.06), RUST, (0, 0.06, 0))
    m.light((0, -0.8, 1.5), 1.4, 4.0)
    m.save()


def terminal(name):
    m = Model(name, 84, grime=0.8)
    m.box((0, 0.1, 0.09), (0.95, 0.66, 0.18), CONCRETE)
    m.box((0, 0.14, 0.62), (0.62, 0.42, 0.9), SAGE)
    m.box((0, 0.14, 1.5), (0.82, 0.5, 0.88), SAGE)
    m.box((0, -0.125, 1.55), (0.62, 0.05, 0.5), (0.35, 0.82, 0.80), glow=True)
    for k in range(5):
        m.box((-0.03 - (k % 2) * 0.06, -0.155, 1.72 - k * 0.085), (0.42 + (k % 3) * 0.06, 0.02, 0.028), DARK)
    m.box((0.2, -0.157, 1.5), (0.015, 0.02, 0.46), DARK, (0, 0.5, 0))
    m.box((0, -0.2, 1.06), (0.7, 0.26, 0.07), STEEL, (0.35, 0, 0))
    m.box((0, 0.02, 2.04), (1.0, 0.85, 0.05), TIN, (0.16, 0, 0))
    m.cyl((0.34, 0.28, 1.94), (0.34, 0.28, 2.48), 0.02, STEEL, 5)
    m.box((-0.33, -0.13, 1.16), (0.05, 0.03, 0.05), (0.3, 1.0, 0.3), glow=True)
    m.light((0, -0.7, 1.6), 1.3, 3.6)
    m.save()


def ad_screen(name):
    """A screen on two company posts, three tiles wide from its anchor. A third of its panels have died."""
    m = Model(name, 85, grime=0.9)
    for x in (0.0, 2.0):
        m.cyl((x, 0.06, 0), (x, 0.06, 2.0), 0.11, CONCRETE, 8)
        m.box((x, 0.06, 0.14), (0.5, 0.42, 0.28), BLOCK)
    m.box((1, 0.06, 2.75), (2.75, 0.3, 1.65), STEEL)
    for i in range(6):
        for j in range(3):
            x, z = -0.21 + (i + 0.5) * 2.42 / 6, 2.06 + (j + 0.5) * 1.38 / 3
            dead = (i, j) in ((5, 0), (5, 1), (4, 0), (0, 2), (2, 0))
            colour = DARK if dead else ((0.30, 0.78, 0.76) if (i + j) % 3 else (1.0, 0.66, 0.24))
            m.box((x, -0.11, z), (2.42 / 6 - 0.025, 0.05, 1.38 / 3 - 0.025), colour, glow=not dead)
    m.box((1, -0.02, 3.66), (2.95, 0.62, 0.06), RUST, (0.2, 0, 0))
    m.beam((2.0, 0.2, 0.3), (2.3, 0.2, 1.95), 0.035, DARK)
    m.light((1, -1.2, 2.6), 2.0, 6.0)
    m.save()


def camera_pole(name):
    m = Model(name, 86, grime=1.3)
    m.cyl((0, 0, 0), (0, 0, 3.3), 0.1, CONCRETE, 8, top=0.07)
    m.cyl((0, 0, 0), (0, 0, 0.28), 0.17, BLOCK, 8)
    m.beam((0, 0, 3.2), (0.3, -0.12, 3.35), 0.06, STEEL)
    m.box((0.36, -0.22, 3.33), (0.17, 0.42, 0.17), CREAM, (0.3, 0, 0.35))
    m.cyl((0.43, -0.4, 3.27), (0.46, -0.48, 3.245), 0.06, DARK, 8)
    m.box((0.28, -0.4, 3.35), (0.035, 0.035, 0.035), (1.0, 0.08, 0.04), glow=True)
    m.box((0, 0.13, 1.6), (0.22, 0.14, 0.38), SAGE)
    m.cyl((-0.11, 0.02, 1.75), (-0.08, 0.02, 3.1), 0.022, GALV, 5)
    m.save()


def cable_cabinet(name):
    m = Model(name, 87, grime=0.6)
    m.box((0, 0.05, 0.08), (0.95, 0.7, 0.16), CONCRETE)
    m.box((0, 0.05, 0.62), (0.82, 0.55, 0.94), SAGE)
    for x in (-0.2, 0.2):
        m.box((x, -0.245, 0.62), (0.37, 0.04, 0.84), TEAL)
        for k in range(4):
            m.box((x, -0.275, 0.82 + k * 0.055), (0.24, 0.02, 0.022), DARK)
    m.box((0, 0.02, 1.13), (0.98, 0.78, 0.06), TIN, (0.14, 0, 0))
    m.box((0.33, -0.275, 0.99), (0.04, 0.02, 0.04), (0.3, 1.0, 0.3), glow=True)
    m.box((-0.15, -0.275, 0.4), (0.3, 0.02, 0.07), CREAM, (0, 0.12, 0))
    m.save()


def boulder(name):
    m = Model(name, 88, grime=0.5)
    m.lump((0.02, 0, 0.2), (1.12, 0.92, 0.88), BLOCK)
    m.lump((0.38, -0.18, 0.08), (0.52, 0.46, 0.4), BLOCK)
    m.lump((-0.1, 0.02, 0.54), (0.6, 0.5, 0.22), MOSS)
    m.save()


def cargo_wrapper(name, model):
    """A stack of the Line's cargo stood on the middle of the grey shape it replaces, with the loose crates beside it."""
    root = "".join(part.title() for part in name.split("_"))
    lines = [
        "[gd_scene format=3]", "",
        f'[ext_resource type="PackedScene" path="res://models/{model}" id="1"]',
        '[ext_resource type="PackedScene" path="res://models/cross/cargo_loose.tscn" id="2"]', "",
        f'[node name="{root}" type="Node3D"]', "",
        '[node name="Stack" parent="." instance=ExtResource("1")]',
        "transform = Transform3D(1, 0, 0, 0, 1, 0, 0, 0, 1, -1.5, 0, 0.5)", "",
        '[node name="Loose" parent="." instance=ExtResource("2")]',
        "transform = Transform3D(0.9397, 0, 0.342, 0, 1, 0, -0.342, 0, 0.9397, 3, 0, 0.2)",
    ]
    (OUT / f"{name}.tscn").write_text("\n".join(lines) + "\n", newline="\n")


def ground_guide(name):
    """Not for the game: the town's ground from the map files, so the set on the bench reads as the town."""
    import tomllib
    m = Model(name, 1, grime=0)
    colours = {"c": CONCRETE, "d": EARTH, "g": BLOCK[1:2], "m": MOSS, "w": [(0.16, 0.25, 0.27)]}
    maps = Path(__file__).resolve().parents[2] / "content" / "maps"
    for sx, sy in ((-1, 0), (0, 0), (-1, -1), (0, -1)):
        file = maps / f"{sx}_{sy}.toml"
        if not file.exists():
            continue
        rows = tomllib.loads(file.read_text())["ground"]["rows"]
        for j, row in enumerate(rows):
            y = sy * 64 + 63 - j
            if not -16 <= y <= 60:
                continue
            i = 0
            while i < len(row):
                k = i
                while k < len(row) and row[k] == row[i]:
                    k += 1
                a, b = max(sx * 64 + i, -32), min(sx * 64 + k, 63)
                if b > a and row[i] in colours:
                    m.box(((a + b) / 2, y + 0.5, -0.008), (b - a, 1.0, 0.008), [colours[row[i]][0]])
                i = k
    m.save()


ground_guide("ground_guide")

# Footprints and eave heights come from the grey shapes; the facing is the street each one stands on.
house("house_a", 101, 4.4, 4.6, "N", 5.0, ("brick", BRICK), ("tin", TIN), "y", 1.9, extras=("chimney", "barrel"))
house("house_b", 102, 4.2, 4.6, "N", 3.9, ("boards", TEAL), ("tin", RUST), "x", 1.7, extras=("porch", "tyres"))
house("house_c", 103, 3.9, 4.6, "N", 5.5, ("plaster", PLASTER), ("paper", TARPAPER), "y", 1.75, extras=("tarp_awning",))
house("house_d", 104, 6.0, 5.0, "E", 4.7, ("block", BLOCK), ("tin", RUST), "y", 2.0, lower=(0.3, 2.5),
      style2=(2.6, "boards", OXIDE), extras=("washing", "porch"))
house("house_e", 105, 5.2, 5.0, "S", 3.6, ("tin", GALV + TEAL), ("paper", TARPAPER), "x", 1.9, lower=(0.28, 2.3),
      extras=("bench", "tyres", "woodpile"))
house("house_f", 106, 6.2, 3.6, "E", 2.95, ("planks", GREYWOOD), ("tin", TIN), "front", 1.15, extras=("woodpile", "tyres"))
house("house_g", 107, 6.0, 5.4, "W", 4.7, ("brick", SOOT_BRICK), ("slate", SLATE), "y", 2.2, lower=(0.27, 2.5),
      style2=(2.7, "plaster", OCHRE), extras=("chimney", "stair", "washing"))
house("house_h", 108, 5.6, 4.4, "N", 3.5, ("boards", SAGE), ("tin", RUST), "x", 1.75, extras=("tarp_awning", "barrel", "bench"))
house("house_i", 109, 5.6, 3.8, "S", 4.2, ("plaster", CREAM), ("tin", TIN), "x", 1.6, style2=(2.6, "tin", RUST),
      extras=("porch", "tyres"))
bel("bel")
bel_awning("bel_awning")
bel_sign("bel_sign")
ticket_office("ticket_office")
clinic("clinic")
signal_box("signal_box")
tunnel("tunnel")
underpass("underpass")
billboard("billboard")
yard_wall("yard_wall_0", 90, 17.0)
yard_wall("yard_wall_1", 91, 7.0, along_y=True)
yard_wall("yard_wall_2", 92, 8.4, along_y=True)
yard_wall("yard_wall_3", 93, 12.4, along_y=True)
yard_wall("yard_wall_4", 94, 12.6)
footbridge("footbridge")
loading_step("loading_step")
lamp("lamp")
scales("scales")
cookfire("cookfire")
workbench_prop("workbench")
bench_prop("bench")
timetable("timetable")
departures("departures")
counter("counter")
teller("teller_window")
cot("cot")
crossbuck("crossbuck")
barrier("crossing_barrier")
burn_barrel("burn_barrel")
spool("cable_spool")
drum("oil_drum", TEAL, 75, False)
drum("rusty_drum", RUST, 76, True)
tyre_stack("tyre_stack")
covered_car("covered_car")
jerrycan("jerrycan")
cargo_loose("cargo_loose")
statue("statue")
platform_canopy("platform_canopy")
vending("vending_machine")
terminal("terminal")
ad_screen("ad_screen")
camera_pole("camera_pole")
cable_cabinet("cable_cabinet")
boulder("boulder")
cargo_wrapper("cargo_0", "line/cargo_old.glb")
cargo_wrapper("cargo_2", "line/cargo_stack.glb")
cargo_wrapper("cargo_4", "line/cargo_old.glb")
cargo_wrapper("cargo_5", "line/cargo_new.glb")
print("CROSS_KIT_OK")
