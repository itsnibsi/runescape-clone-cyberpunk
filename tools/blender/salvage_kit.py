"""Builds the salvage-tech kit as .glb files for the client.

Run: blender --background --python tools/blender/salvage_kit.py -- client/models/salvage

Metres, Z up, facing -Y, origin in the middle of the south-west tile. Colour is vertex colour in a
"Col" layer, one material per model; glowing parts get their own emissive mesh, as in town_kit.py.
The set is the prop kit from docs/world/art-direction.md: dead, repaired and functioning, with the
functioning layer rare.
"""

import math
import random
import sys
from pathlib import Path

import bmesh
import bpy
from mathutils import Matrix, Vector

OUT = Path(sys.argv[sys.argv.index("--") + 1]).resolve()

# Linear-ish values, matched to the town kit's palette range.
CONCRETE = [(0.24, 0.25, 0.26), (0.20, 0.21, 0.22), (0.28, 0.29, 0.30)]
RUST = [(0.25, 0.12, 0.07), (0.30, 0.16, 0.09), (0.18, 0.09, 0.05)]
STEEL = [(0.12, 0.13, 0.14), (0.16, 0.17, 0.18), (0.09, 0.10, 0.11)]
GALV = [(0.30, 0.32, 0.34), (0.26, 0.28, 0.30), (0.34, 0.36, 0.38)]
DARK = [(0.06, 0.07, 0.08), (0.09, 0.10, 0.11), (0.04, 0.05, 0.06)]
GREEN = [(0.14, 0.20, 0.14), (0.18, 0.24, 0.16), (0.10, 0.15, 0.12)]
COPPER = [(0.35, 0.16, 0.08), (0.30, 0.13, 0.06), (0.40, 0.20, 0.10)]
CERAMIC = [(0.45, 0.42, 0.36), (0.50, 0.47, 0.40), (0.38, 0.36, 0.31)]
TARP = [(0.18, 0.20, 0.16), (0.24, 0.22, 0.16), (0.12, 0.16, 0.18)]
CIRCUIT = [(0.05, 0.25, 0.12), (0.08, 0.18, 0.10), (0.20, 0.18, 0.10)]
CLOTH = [(0.30, 0.12, 0.08), (0.32, 0.28, 0.18), (0.12, 0.20, 0.22)]

AMBER = (0.95, 0.40, 0.10)
CYAN = (0.02, 0.48, 0.45)
MAGENTA = (0.55, 0.06, 0.35)
RED = (0.60, 0.05, 0.03)
WARM = (1.0, 0.70, 0.40)
GREEN_LED = (0.08, 0.50, 0.12)


class Model:
    def __init__(self, seed, grime_height=1.6, offset=(0.0, 0.0, 0.0)):
        self.offset = Vector(offset)
        self.rng = random.Random(seed)
        self.solid = bmesh.new()
        self.glow = bmesh.new()
        self.colour = self.solid.loops.layers.float_color.new("Col")
        self.glow_colour = self.glow.loops.layers.float_color.new("Col")
        self.grime_height = grime_height

    def _paint(self, made, layer, palette, glow):
        base = self.rng.choice(palette) if isinstance(palette, list) else palette
        shade = 1.0 if glow else self.rng.uniform(0.82, 1.12)
        faces = {f for v in made["verts"] for f in v.link_faces}
        for face in faces:
            for loop in face.loops:
                z = loop.vert.co.z
                dirt = 1.0 if glow else 0.55 + 0.45 * min(max(z / self.grime_height, 0.0), 1.0)
                loop[layer] = (*(min(c * shade * dirt, 1.0) for c in base), 1.0)

    def box(self, centre, size, palette, turn=(0, 0, 0), glow=False):
        centre = Vector(centre) + self.offset
        bm = self.glow if glow else self.solid
        layer = self.glow_colour if glow else self.colour
        rot = (Matrix.Rotation(turn[2], 4, "Z") @ Matrix.Rotation(turn[1], 4, "Y")
               @ Matrix.Rotation(turn[0], 4, "X"))
        made = bmesh.ops.create_cube(
            bm, size=1.0, matrix=Matrix.Translation(centre) @ rot @ Matrix.Diagonal((*size, 1.0))
        )
        self._paint(made, layer, palette, glow)

    def cyl(self, centre, radius, depth, palette, axis="Z", segments=12, glow=False):
        centre = Vector(centre) + self.offset
        bm = self.glow if glow else self.solid
        layer = self.glow_colour if glow else self.colour
        rot = Matrix.Identity(4)
        if axis == "X":
            rot = Matrix.Rotation(math.radians(90), 4, "Y")
        elif axis == "Y":
            rot = Matrix.Rotation(math.radians(90), 4, "X")
        made = bmesh.ops.create_cone(
            bm, cap_ends=True, cap_tris=False, segments=segments,
            radius1=radius, radius2=radius, depth=depth,
            matrix=Matrix.Translation(centre) @ rot,
        )
        self._paint(made, layer, palette, glow)

    def rod(self, a, b, radius, palette, segments=8, glow=False):
        a, b = Vector(a) + self.offset, Vector(b) + self.offset
        delta = b - a
        length = delta.length
        if length < 1e-5:
            return
        rot = Vector((0, 0, 1)).rotation_difference(delta.normalized()).to_matrix().to_4x4()
        bm = self.glow if glow else self.solid
        layer = self.glow_colour if glow else self.colour
        made = bmesh.ops.create_cone(
            bm, cap_ends=True, cap_tris=False, segments=segments,
            radius1=radius, radius2=radius, depth=length,
            matrix=Matrix.Translation((a + b) / 2) @ rot,
        )
        self._paint(made, layer, palette, glow)

    def save(self, name):
        for obj in list(bpy.data.objects):
            bpy.data.objects.remove(obj, do_unlink=True)
        for bm, suffix, glow in ((self.solid, "", False), (self.glow, "_glow", True)):
            if not bm.verts:
                continue
            bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
            mesh = bpy.data.meshes.new(name + suffix)
            bm.to_mesh(mesh)
            if glow:
                # One material a colour, with the colour in the material: emission does not read vertex colour, so a
                # single shared one exported as plain white.
                layer = mesh.color_attributes["Col"].data
                slots = {}
                for poly in mesh.polygons:
                    colour = tuple(round(c, 3) for c in layer[poly.loop_start].color[:3])
                    if colour not in slots:
                        material = bpy.data.materials.new(f"{name}{suffix}_{len(slots)}")
                        material.use_nodes = True
                        shader = material.node_tree.nodes["Principled BSDF"]
                        shader.inputs["Base Color"].default_value = (0, 0, 0, 1)
                        shader.inputs["Emission Color"].default_value = (*colour, 1)
                        shader.inputs["Emission Strength"].default_value = 1.0
                        slots[colour] = len(slots)
                        mesh.materials.append(material)
                    poly.material_index = slots[colour]
            else:
                material = bpy.data.materials.new(name + suffix)
                material.use_nodes = True
                nodes = material.node_tree.nodes
                shader = nodes["Principled BSDF"]
                attribute = nodes.new("ShaderNodeVertexColor")
                attribute.layer_name = "Col"
                shader.inputs["Roughness"].default_value = 0.88
                material.node_tree.links.new(attribute.outputs["Color"], shader.inputs["Base Color"])
                mesh.materials.append(material)
            bpy.context.collection.objects.link(bpy.data.objects.new(name + suffix, mesh))
            bm.free()
        OUT.mkdir(parents=True, exist_ok=True)
        bpy.ops.export_scene.gltf(filepath=str(OUT / f"{name}.glb"), export_format="GLB", export_yup=True)


# ------------------------------------------------------------------ shared detail


def grille(m, centre, size, axis="Y", bars=5, palette=DARK):
    x, y, z = centre
    w, d, h = size
    for i in range(bars):
        t = -0.5 + (i + 0.5) / bars
        if axis == "Y":
            m.box((x, y, z + t * h), (w, d, h / bars * 0.5), palette)
        else:
            m.box((x + t * w, y, z), (w / bars * 0.5, d, h), palette)


def hazard(m, centre, size, turn=(0, 0, 0)):
    m.box(centre, size, RED, turn=turn)
    x, y, z = centre
    m.box((x, y - size[1] / 2 - 0.01, z), (size[0] * 0.7, 0.02, size[2] * 0.18), AMBER, turn=turn)


def cable_to_ground(m, start, end=(0.0, 0.0, 0.0), radius=0.025):
    m.rod(start, end, radius, DARK)
    m.rod((end[0], end[1], 0.0), (end[0], end[1], 0.08), radius * 1.4, RUST)


# ------------------------------------------------------------------ models


def substation():
    m = Model(11, grime_height=5.0)
    m.box((1.5, 1.0, 0.15), (3.8, 2.8, 0.3), CONCRETE)
    m.box((1.5, 1.0, 1.35), (2.0, 1.2, 1.9), STEEL)
    m.box((1.5, 1.0, 2.32), (2.1, 1.3, 0.12), GALV)
    for i in range(7):
        m.box((0.5 + i * 0.33, 0.38, 1.3), (0.10, 0.16, 1.5), RUST)
        m.box((0.5 + i * 0.33, 1.62, 1.3), (0.10, 0.16, 1.5), RUST)
    for i, x in enumerate((0.9, 1.5, 2.1)):
        m.cyl((x, 1.0, 2.65), 0.09, 0.55, CERAMIC, segments=8)
        m.cyl((x, 1.0, 2.95), 0.13, 0.08, CERAMIC, segments=8)
    m.box((1.5, 0.38, 1.7), (0.5, 0.05, 0.35), RED)
    m.box((1.5, 0.35, 1.7), (0.36, 0.03, 0.10), AMBER)
    for x in (0.35, 2.65):
        m.rod((x, 0.4, 0.2), (x, 0.4, 4.2), 0.08, GALV)
        m.rod((x, 1.6, 0.2), (x, 1.6, 4.2), 0.08, GALV)
    m.box((1.5, 0.4, 4.15), (2.5, 0.12, 0.10), GALV)
    m.box((1.5, 1.6, 4.15), (2.5, 0.12, 0.10), GALV)
    for i, x in enumerate((0.9, 1.5, 2.1)):
        m.rod((x, 1.0, 3.0), (x, 1.0, 4.1), 0.02, COPPER)
        m.rod((x, 1.0, 4.1), (x, 0.4, 4.1), 0.02, COPPER)
    m.box((3.0, 0.45, 0.95), (0.55, 0.45, 1.3), GALV)
    m.box((3.0, 0.20, 1.20), (0.28, 0.03, 0.18), CYAN, glow=True)
    m.box((3.0, 0.20, 0.85), (0.28, 0.03, 0.10), RED)
    m.box((0.35, 0.4, 3.9), (0.10, 0.10, 0.10), AMBER, glow=True)
    cable_to_ground(m, (3.0, 0.6, 0.3), (3.2, 1.2, 0.0))
    m.save("salvage_substation")


def power_pole():
    m = Model(21, grime_height=8.0, offset=(1.0, 0.0, 0.0))
    m.box((0, 0, 0.15), (0.7, 0.7, 0.3), CONCRETE)
    m.cyl((0, 0, 4.0), 0.11, 7.7, RUST, segments=8)
    m.box((0, 0, 7.0), (2.2, 0.14, 0.12), GALV)
    for x in (-0.9, 0.0, 0.9):
        m.cyl((x, 0, 7.12), 0.06, 0.22, CERAMIC, segments=8)
        m.cyl((x, 0, 7.26), 0.09, 0.05, CERAMIC, segments=8)
    m.cyl((0.35, 0, 5.2), 0.28, 0.9, STEEL, segments=10)
    m.box((0.35, 0, 5.7), (0.5, 0.5, 0.08), GALV)
    m.box((0.02, -0.2, 3.2), (0.3, 0.18, 0.5), GALV)
    m.box((0.02, -0.30, 3.32), (0.18, 0.03, 0.10), CYAN, glow=True)
    m.box((0.25, -0.1, 6.2), (0.22, 0.03, 0.22), RED)
    for x, far in ((-0.9, -1.5), (0.9, 1.5)):
        m.rod((x, 0, 7.2), (far, 0, 6.4), 0.018, DARK)
    m.rod((0.0, 0, 7.2), (0.0, -0.45, 6.6), 0.018, DARK)
    m.box((0.25, 0.0, 5.9), (0.10, 0.10, 0.10), AMBER, glow=True)
    m.save("salvage_power_pole")


def generator():
    m = Model(31, grime_height=1.8, offset=(0.0, -0.5, 0.0))
    for y in (0.25, 0.75):
        m.box((0.5, y, 0.12), (1.9, 0.14, 0.16), STEEL)
    m.box((0.5, 0.5, 0.65), (1.6, 0.72, 0.8), GREEN)
    m.box((-0.15, 0.5, 0.75), (0.28, 0.62, 0.7), STEEL)
    grille(m, (-0.16, 0.5, 0.75), (0.05, 0.5, 0.5), axis="X", bars=6, palette=DARK)
    m.cyl((0.5, 0.5, 1.15), 0.2, 0.55, RUST, segments=8)
    m.rod((0.5, 0.5, 1.35), (0.5, 0.5, 1.85), 0.06, RUST)
    m.box((1.15, 0.5, 0.95), (0.55, 0.6, 0.35), RUST)
    m.cyl((1.42, 0.5, 0.62), 0.32, 0.12, STEEL, axis="Y", segments=14)
    m.box((0.55, 0.15, 0.72), (0.30, 0.03, 0.18), AMBER, glow=True)
    m.box((0.55, 0.15, 0.48), (0.18, 0.03, 0.10), GREEN_LED, glow=True)
    cable_to_ground(m, (0.8, 0.9, 0.3), (1.5, 1.0, 0.0))
    m.save("salvage_generator")


def battery_bank():
    m = Model(41, grime_height=2.4, offset=(0.0, -0.5, 0.0))
    m.box((0.5, 0.5, 0.1), (1.9, 0.9, 0.2), CONCRETE)
    for x in (0.12, 0.88):
        for y in (0.15, 0.85):
            m.rod((x, y, 0.2), (x, y, 2.2), 0.04, GALV)
    for z in (0.6, 1.25, 1.9):
        m.box((0.5, 0.5, z), (1.7, 0.62, 0.08), GALV)
    for row, z in enumerate((0.85, 1.5, 2.15)):
        for col in range(3):
            x = 0.2 + col * 0.55
            m.box((x, 0.5, z), (0.42, 0.5, 0.4), DARK)
            m.box((x, 0.26, z), (0.34, 0.03, 0.10), CYAN, glow=True)
            m.rod((x + 0.12, 0.5, z + 0.2), (x + 0.12, 0.5, z + 0.35), 0.02, COPPER)
    m.box((0.5, 0.12, 1.4), (0.5, 0.03, 0.5), GALV)
    m.box((0.5, 0.10, 1.5), (0.18, 0.02, 0.10), CYAN, glow=True)
    m.box((0.5, 0.10, 1.25), (0.28, 0.02, 0.08), RED)
    cable_to_ground(m, (1.0, 0.9, 0.35), (1.4, 1.1, 0.0))
    m.save("salvage_battery_bank")


def junction_box():
    m = Model(51, grime_height=2.0)
    m.box((0, 0.1, 0.1), (0.6, 0.4, 0.2), CONCRETE)
    m.box((0, 0.2, 0.9), (0.55, 0.3, 1.2), GALV)
    m.box((0, 0.04, 0.9), (0.45, 0.03, 1.05), STEEL)
    m.cyl((0, 0.02, 1.15), 0.10, 0.03, DARK, axis="Y", segments=12)
    m.box((0, 0.00, 1.15), (0.03, 0.02, 0.10), CYAN, glow=True)
    m.box((0, 0.00, 0.72), (0.2, 0.02, 0.12), AMBER)
    m.rod((0.18, 0.2, 1.5), (0.18, 0.2, 1.9), 0.05, GALV)
    m.rod((-0.18, 0.2, 1.5), (-0.18, 0.2, 1.75), 0.05, GALV)
    m.rod((0.18, 0.2, 1.9), (0.5, 0.2, 1.9), 0.04, DARK)
    m.box((0, 0.02, 0.35), (0.16, 0.06, 0.10), RED)
    m.box((0.22, 0.02, 0.85), (0.10, 0.05, 0.14), STEEL)
    m.save("salvage_junction_box")


def terminal():
    m = Model(61, grime_height=2.2)
    m.box((0, 0, 0.1), (0.5, 0.5, 0.2), CONCRETE)
    m.box((0, 0, 0.65), (0.36, 0.3, 1.0), GALV)
    m.box((0, -0.05, 1.2), (0.46, 0.24, 0.3), STEEL, turn=(math.radians(-18), 0, 0))
    m.box((0, -0.18, 1.2), (0.38, 0.03, 0.22), CYAN, turn=(math.radians(-18), 0, 0), glow=True)
    m.box((0, -0.25, 0.98), (0.34, 0.18, 0.05), DARK)
    for i in range(4):
        m.box((-0.12 + i * 0.08, -0.26, 0.99), (0.05, 0.04, 0.02), GALV)
    m.rod((0.15, 0.1, 1.3), (0.15, 0.1, 1.8), 0.02, STEEL)
    m.rod((0.15, 0.1, 1.8), (0.15, 0.1, 1.85), 0.03, CYAN, glow=True)
    cable_to_ground(m, (0.1, 0.15, 0.2), (0.5, 0.4, 0.0))
    m.box((0.1, -0.16, 0.6), (0.12, 0.02, 0.08), AMBER)
    m.save("salvage_terminal")


def vending():
    m = Model(71, grime_height=2.1)
    m.box((0, 0, 1.0), (0.8, 0.65, 1.85), RUST)
    m.box((0, -0.33, 1.05), (0.65, 0.05, 1.45), DARK)
    m.box((0, -0.35, 1.05), (0.58, 0.02, 1.35), (0.02, 0.04, 0.05))
    for row in range(3):
        z = 0.55 + row * 0.38
        m.box((0, -0.36, z), (0.54, 0.03, 0.04), GALV)
        for col in range(5):
            m.box((-0.22 + col * 0.11, -0.38, z + 0.11), (0.07, 0.03, 0.14),
                  [(0.5, 0.2, 0.1), (0.2, 0.4, 0.3), (0.4, 0.35, 0.1), (0.15, 0.25, 0.4), (0.45, 0.15, 0.3)])
    m.box((0, -0.36, 1.85), (0.62, 0.04, 0.18), AMBER, glow=True)
    m.box((0.22, -0.37, 0.9), (0.14, 0.04, 0.4), GALV)
    m.box((0.22, -0.39, 1.05), (0.08, 0.02, 0.05), GREEN_LED, glow=True)
    m.box((0, -0.37, 0.25), (0.3, 0.04, 0.12), DARK)
    for x in (-0.3, 0.3):
        m.box((x, 0, 0.06), (0.08, 0.5, 0.12), STEEL)
    m.box((0.35, 0.2, 1.4), (0.12, 0.12, 0.35), RUST)
    m.save("salvage_vending")


def camera_pole():
    m = Model(81, grime_height=6.0)
    m.box((0, 0, 0.12), (0.5, 0.5, 0.24), CONCRETE)
    m.cyl((0, 0, 3.0), 0.09, 5.8, GALV, segments=8)
    m.box((0, -0.25, 5.6), (0.5, 0.3, 0.22), STEEL)
    m.cyl((0, -0.45, 5.6), 0.09, 0.12, DARK, axis="Y", segments=10)
    m.box((0.15, -0.48, 5.6), (0.06, 0.04, 0.06), RED, glow=True)
    m.box((0, 0.15, 6.1), (0.7, 0.4, 0.05), DARK, turn=(math.radians(20), 0, 0))
    m.box((0.1, 0.0, 1.1), (0.35, 0.22, 0.6), GALV)
    m.box((0.1, -0.12, 1.2), (0.18, 0.03, 0.10), CYAN, glow=True)
    m.rod((0.1, 0.0, 1.4), (0.1, 0.0, 5.4), 0.02, DARK)
    m.save("salvage_camera_pole")


def comms_mast():
    m = Model(91, grime_height=10.0)
    m.box((0, 0, 0.15), (1.1, 1.1, 0.3), CONCRETE)
    base, top = 0.55, 0.14
    for sx, sy in ((-1, -1), (1, -1), (0, 1)):
        m.rod((sx * base, sy * base, 0.3), (sx * top, sy * top, 9.2), 0.05, GALV)
    for i in range(1, 7):
        z = 0.3 + i * 1.45
        t = 1 - (z - 0.3) / 8.9 * 0.75
        m.rod((-base * t, -base * t, z), (base * t, -base * t, z), 0.025, GALV)
        m.rod((base * t, -base * t, z), (0, base * t, z), 0.025, GALV)
        m.rod((0, base * t, z), (-base * t, -base * t, z), 0.025, GALV)
    m.cyl((0.35, 0, 6.6), 0.55, 0.12, GALV, axis="X", segments=16)
    m.rod((0.35, 0, 6.6), (0.60, 0, 6.85), 0.02, GALV)
    m.rod((0, 0, 9.2), (0, 0, 10.0), 0.02, STEEL)
    m.box((0, 0, 10.05), (0.10, 0.10, 0.10), RED, glow=True)
    m.rod((0.12, 0.12, 0.3), (0.12, 0.12, 5.5), 0.03, DARK)
    m.box((0.0, -0.2, 1.0), (0.35, 0.2, 0.5), GALV)
    m.save("salvage_comms_mast")


def water_tank():
    m = Model(101, grime_height=4.6)
    m.box((0.5, 0.5, 0.1), (1.8, 1.8, 0.2), CONCRETE)
    for x in (0.0, 1.0):
        for y in (0.0, 1.0):
            m.rod((x, y, 0.2), (x, y, 2.4), 0.07, RUST)
            m.rod((x, y, 0.3), (x, y, 2.3), 0.02, DARK)
    for z in (0.9, 1.6, 2.3):
        m.rod((0, 0, z), (1, 0, z), 0.04, GALV)
        m.rod((0, 1, z), (1, 1, z), 0.04, GALV)
        m.rod((0, 0, z), (0, 1, z), 0.04, GALV)
        m.rod((1, 0, z), (1, 1, z), 0.04, GALV)
    m.cyl((0.5, 0.5, 3.3), 1.05, 1.8, GALV, segments=16)
    m.cyl((0.5, 0.5, 4.25), 1.1, 0.12, STEEL, segments=16)
    for z in (2.6, 3.2, 3.8):
        m.cyl((0.5, 0.5, z), 1.08, 0.08, RUST, segments=16)
    for i in range(7):
        m.box((1.35, 0.5, 2.5 + i * 0.24), (0.05, 0.5, 0.03), RUST)
    m.box((1.3, 0.5, 2.2), (0.05, 0.04, 1.6), RUST)
    m.rod((0.5, 0.5, 2.4), (0.5, 0.5, 0.2), 0.09, STEEL)
    m.rod((0.5, 0.5, 0.2), (0.5, -0.2, 0.2), 0.09, STEEL)
    m.box((0.5, -0.2, 0.35), (0.2, 0.1, 0.2), RUST)
    m.save("salvage_water_tank")


def solar_array():
    m = Model(111, grime_height=2.2)
    for x in (0.3, 2.3):
        for y in (0.3, 1.5):
            m.rod((x, y, 0.0), (x, y, 1.5), 0.05, GALV)
    a = math.radians(-24)
    cx, cy, cz = 1.3, 0.9, 1.7
    m.box((cx, cy, cz), (2.7, 1.5, 0.12), DARK, turn=(a, 0, 0))
    for i in range(5):
        ly = -0.6 + i * 0.3
        lz = 0.07
        m.box((cx, cy + ly * math.cos(a) - lz * math.sin(a), cz + ly * math.sin(a) + lz * math.cos(a)),
              (2.6, 0.03, 0.03), GALV, turn=(a, 0, 0))
    for i in range(4):
        lx = -0.9 + i * 0.6
        m.box((cx + lx, cy - 0.07 * math.sin(a), cz + 0.07 * math.cos(a)),
              (0.03, 1.4, 0.03), GALV, turn=(a, 0, 0))
    m.box((2.5, 0.3, 0.4), (0.35, 0.3, 0.6), GALV)
    m.box((2.5, 0.12, 0.55), (0.15, 0.03, 0.10), CYAN, glow=True)
    m.box((0.5, 0.2, 0.3), (0.4, 0.3, 0.5), DARK)
    m.rod((2.5, 0.3, 0.3), (2.5, 0.9, 0.0), 0.02, DARK)
    cable_to_ground(m, (0.5, 0.3, 0.3), (0.2, 0.1, 0.0))
    m.save("salvage_solar_array")


def container():
    m = Model(121, grime_height=3.0, offset=(0.0, 0.2, 0.0))
    m.box((2.5, 1.0, 0.1), (6.2, 2.8, 0.2), CONCRETE)
    m.box((2.5, 1.0, 1.5), (6.0, 2.6, 2.6), (0.16, 0.18, 0.15))
    for y in (0.0, 1.0, 2.0):
        for z in (0.5, 1.0, 1.5, 2.0, 2.5):
            m.box((2.5, y, z), (6.0, 0.04, 0.06), RUST)
    m.box((2.5, 1.0, 2.85), (6.1, 2.7, 0.08), GALV)
    m.box((2.5, -0.32, 1.5), (3.0, 0.08, 2.6), (0.12, 0.14, 0.12))
    m.box((1.5, -0.36, 1.2), (1.2, 0.05, 1.0), DARK)
    m.box((1.5, -0.38, 1.2), (1.0, 0.02, 0.8), AMBER, glow=True)
    m.box((4.2, -0.36, 1.5), (0.9, 0.05, 2.0), DARK)
    m.box((4.2, -0.40, 1.5), (0.6, 0.03, 1.8), (0.04, 0.10, 0.10))
    m.box((2.5, -0.35, 2.2), (3.4, 0.5, 0.08), TARP, turn=(math.radians(-12), 0, 0))
    m.box((1.5, -0.35, 0.55), (1.3, 0.5, 0.10), RUST)
    m.box((1.5, -0.35, 0.75), (1.1, 0.4, 0.30), DARK)
    m.box((4.2, -0.35, 0.35), (0.9, 0.5, 0.5), GALV)
    m.box((2.0, 1.0, 3.0), (0.8, 0.6, 0.35), GALV)
    grille(m, (2.0, 0.69, 3.0), (0.6, 0.04, 0.22), axis="Y", bars=5)
    m.rod((4.2, -0.6, 0.6), (5.2, -0.9, 0.0), 0.03, DARK)
    m.box((2.5, -0.40, 2.55), (2.0, 0.05, 0.22), AMBER, glow=True)
    m.save("salvage_container")


def floodlight():
    m = Model(131, grime_height=7.0)
    m.box((0, 0, 0.15), (0.6, 0.6, 0.3), CONCRETE)
    m.cyl((0, 0, 3.6), 0.08, 6.9, GALV, segments=8)
    m.box((0, 0, 7.0), (0.8, 0.1, 0.1), GALV)
    for x in (-0.28, 0.28):
        m.box((x, -0.15, 6.9), (0.35, 0.3, 0.22), STEEL, turn=(math.radians(20), 0, 0))
        m.box((x, -0.31, 6.86), (0.28, 0.03, 0.16), AMBER, turn=(math.radians(20), 0, 0), glow=True)
    m.box((0.25, 0.1, 1.2), (0.35, 0.25, 0.5), GALV)
    m.rod((0.25, 0.1, 1.4), (0.25, 0.1, 6.8), 0.025, DARK)
    cable_to_ground(m, (0.25, 0.2, 0.4), (0.6, 0.5, 0.0))
    m.save("salvage_floodlight")


def e_waste():
    m = Model(141, grime_height=1.2)
    m.box((0.5, 0.5, 0.1), (2.0, 1.0, 0.2), CONCRETE)
    rng = m.rng
    for i in range(14):
        x = rng.uniform(-0.35, 1.35)
        y = rng.uniform(-0.3, 0.7)
        z = rng.uniform(0.2, 0.7)
        s = rng.uniform(0.12, 0.35)
        m.box((x, y, z), (s, s * 0.7, s * 0.35), rng.choice([CIRCUIT, DARK, RUST, COPPER]),
              turn=(0, 0, rng.uniform(0, 3.14)))
    for i in range(5):
        m.cyl((rng.uniform(-0.2, 1.2), rng.uniform(-0.2, 0.6), rng.uniform(0.3, 0.6)),
              rng.uniform(0.04, 0.09), rng.uniform(0.15, 0.4), rng.choice([DARK, COPPER, STEEL]), segments=8)
    m.box((0.2, 0.0, 0.55), (0.5, 0.05, 0.35), (0.03, 0.05, 0.06))
    m.box((0.2, -0.03, 0.55), (0.3, 0.02, 0.2), CYAN, glow=True)
    m.save("salvage_e_waste")


def broken_robot():
    m = Model(151, grime_height=1.4)
    m.box((0, 0, 0.35), (0.7, 0.5, 0.6), GALV, turn=(0, 0, 0.15))
    m.box((0.0, -0.05, 0.8), (0.35, 0.3, 0.3), STEEL, turn=(0.3, 0.1, 0.2))
    m.box((0.0, -0.2, 0.82), (0.18, 0.03, 0.12), DARK)
    m.box((0.0, -0.22, 0.84), (0.06, 0.02, 0.06), RED)
    m.rod((0.3, 0.0, 0.55), (0.60, 0.15, 0.05), 0.06, GALV)
    m.rod((-0.3, 0.0, 0.55), (-0.55, -0.2, 0.1), 0.06, GALV)
    m.cyl((-0.1, 0.2, 0.15), 0.18, 0.08, DARK, axis="Y", segments=12)
    m.cyl((0.35, 0.2, 0.15), 0.18, 0.08, DARK, axis="Y", segments=12)
    m.rod((0.6, 0.1, 0.05), (0.62, 0.25, 0.0), 0.02, DARK)
    m.box((-0.5, -0.3, 0.05), (0.3, 0.2, 0.1), RUST)
    m.save("salvage_broken_robot")


def fuel_drum():
    m = Model(161, grime_height=1.3)
    m.box((0, 0, 0.05), (0.8, 0.8, 0.1), CONCRETE)
    m.cyl((0, 0, 0.65), 0.36, 1.1, RUST, segments=14)
    for z in (0.3, 0.65, 1.0):
        m.cyl((0, 0, z), 0.38, 0.06, STEEL, segments=14)
    m.cyl((0, 0, 1.22), 0.30, 0.06, STEEL, segments=14)
    m.box((0, -0.36, 0.75), (0.3, 0.02, 0.3), AMBER)
    m.box((0, -0.37, 0.75), (0.1, 0.01, 0.2), DARK)
    m.box((0.2, -0.34, 1.05), (0.08, 0.03, 0.08), RED)
    m.box((0.1, 0.36, 0.5), (0.2, 0.02, 0.15), GREEN)
    m.save("salvage_fuel_drum")


substation()
power_pole()
generator()
battery_bank()
junction_box()
terminal()
vending()
camera_pole()
comms_mast()
water_tank()
solar_array()
container()
floodlight()
e_waste()
broken_robot()
fuel_drum()


def holo_sign():
    m = Model(171, grime_height=3.4)
    m.box((0, 0, 0.1), (0.6, 0.6, 0.2), CONCRETE)
    m.cyl((0, 0, 1.5), 0.07, 2.8, GALV, segments=8)
    m.box((0, -0.12, 2.7), (0.5, 0.3, 0.25), STEEL, turn=(math.radians(-10), 0, 0))
    m.box((0, -0.26, 2.7), (0.3, 0.03, 0.12), CYAN, glow=True)
    m.box((0, 0, 3.25), (0.9, 0.02, 0.6), CYAN, glow=True)
    m.box((0, -0.02, 3.25), (0.7, 0.01, 0.42), MAGENTA, glow=True)
    m.rod((0, 0.1, 2.6), (0, 0.1, 0.2), 0.02, DARK)
    m.box((0.1, 0.1, 1.0), (0.25, 0.2, 0.4), GALV)
    m.save("salvage_holo_sign")


def server_rack():
    m = Model(181, grime_height=2.4)
    m.box((0, 0, 0.1), (0.8, 0.9, 0.2), CONCRETE)
    m.box((0, 0, 1.1), (0.7, 0.8, 2.0), DARK)
    for i in range(6):
        z = 0.3 + i * 0.3
        m.box((0, -0.42, z), (0.6, 0.05, 0.22), STEEL)
        m.box((-0.2, -0.45, z), (0.08, 0.02, 0.05), CYAN, glow=True)
        m.box((0.05, -0.45, z), (0.05, 0.02, 0.05), GREEN_LED, glow=True)
        m.box((0.2, -0.45, z), (0.10, 0.02, 0.05), AMBER, glow=True)
    m.box((0, 0.45, 1.4), (0.5, 0.05, 0.4), GALV)
    for i in range(5):
        m.rod((0.2 + i * 0.05, 0.45, 0.3), (0.2 + i * 0.05, 0.45, 1.2), 0.015, DARK)
    m.box((0, -0.42, 2.15), (0.4, 0.05, 0.1), RED)
    m.save("salvage_server_rack")


def medical():
    m = Model(191, grime_height=2.4, offset=(0.5, 0.0, 0.0))
    m.box((0, 0, 0.1), (1.6, 0.9, 0.2), CONCRETE)
    m.box((0, 0, 0.45), (1.2, 0.7, 0.5), GALV)
    m.box((0, -0.05, 0.55), (1.1, 0.6, 0.12), TARP)
    m.box((0.9, 0, 1.1), (0.4, 0.5, 1.6), STEEL)
    m.box((0.9, -0.26, 1.4), (0.2, 0.03, 0.3), CYAN, glow=True)
    m.rod((0.7, -0.1, 1.2), (0.2, -0.1, 0.8), 0.03, DARK)
    m.rod((0.6, -0.1, 0.8), (0.2, -0.1, 0.7), 0.02, COPPER)
    m.rod((-0.4, 0.1, 0.2), (-0.4, 0.1, 1.5), 0.04, GALV)
    m.cyl((-0.4, 0.1, 1.6), 0.12, 0.2, CYAN, axis="Y", glow=True)
    m.save("salvage_medical")


def scanner():
    m = Model(201, grime_height=3.4, offset=(0.0, -0.5, 0.0))
    m.box((0.5, 0.5, 0.1), (2.0, 1.2, 0.2), CONCRETE)
    for x in (0.0, 1.0):
        m.box((x, 0.5, 1.6), (0.3, 0.8, 3.0), GALV)
        m.box((x, 0.08, 1.8), (0.2, 0.03, 0.8), CYAN, glow=True)
    m.box((0.5, 0.5, 3.1), (1.3, 0.9, 0.3), STEEL)
    m.box((0.5, 0.0, 2.9), (0.8, 0.05, 0.12), RED)
    m.box((0.5, 0.5, 0.15), (1.4, 0.8, 0.1), DARK)
    m.save("salvage_scanner")


def cable_run():
    m = Model(211, grime_height=3.4)
    for x in (0.0, 2.0):
        m.cyl((x, 0.5, 1.6), 0.08, 3.2, RUST, segments=8)
        m.box((x, 0.5, 3.1), (0.4, 0.2, 0.1), GALV)
    for dy in (-0.2, 0.2):
        for k in range(3):
            a = (0.0, 0.5 + dy, 3.0 - k * 0.15)
            c = (2.0, 0.5 + dy, 3.0 - k * 0.15)
            mid = (1.0, 0.5 + dy, 2.4 - k * 0.12)
            m.rod(a, mid, 0.02, DARK)
            m.rod(mid, c, 0.02, DARK)
    m.box((1.0, 0.5, 2.2), (0.4, 0.3, 0.5), GALV)
    m.box((1.0, 0.32, 2.3), (0.2, 0.03, 0.1), AMBER, glow=True)
    m.save("salvage_cable_run")


def meter_panel():
    m = Model(221, grime_height=1.8)
    m.box((0, 0.1, 0.9), (0.8, 0.2, 1.4), GALV)
    m.box((0, -0.02, 0.9), (0.7, 0.05, 1.2), STEEL)
    for i in range(3):
        m.cyl((0, -0.05, 0.45 + i * 0.4), 0.12, 0.04, DARK, axis="Y", segments=14)
        m.box((0, -0.08, 0.45 + i * 0.4), (0.02, 0.02, 0.10), CYAN, glow=True)
    m.box((0, -0.05, 1.35), (0.3, 0.03, 0.08), RED)
    m.box((0.2, -0.05, 1.1), (0.12, 0.04, 0.16), AMBER)
    m.rod((0.25, 0.1, 1.6), (0.25, 0.1, 2.0), 0.04, GALV)
    m.rod((-0.25, 0.1, 1.6), (-0.25, 0.1, 1.9), 0.04, GALV)
    m.box((0, 0.1, 0.15), (0.9, 0.3, 0.2), CONCRETE)
    m.save("salvage_meter_panel")


def warning_sign():
    m = Model(231, grime_height=2.4)
    m.box((0, 0, 0.1), (0.4, 0.4, 0.2), CONCRETE)
    m.cyl((0, 0, 1.1), 0.05, 2.2, GALV, segments=8)
    m.box((0, -0.05, 1.8), (0.7, 0.05, 0.45), AMBER)
    m.box((0, -0.08, 1.8), (0.5, 0.02, 0.3), DARK)
    m.box((0.05, -0.05, 1.25), (0.55, 0.04, 0.3), GALV, turn=(0, 0, 0.1))
    m.box((0.05, -0.08, 1.25), (0.4, 0.02, 0.18), CYAN, glow=True)
    m.box((-0.05, -0.05, 0.8), (0.4, 0.04, 0.22), RED)
    m.save("salvage_warning_sign")


def sandbags():
    m = Model(241, grime_height=1.2)
    rng = m.rng
    for row in range(3):
        for i in range(5):
            x = -0.3 + i * 0.3 + (0.15 if row % 2 else 0)
            m.box((x, 0.1, 0.12 + row * 0.18), (0.42, 0.5, 0.18), TARP, turn=(0, 0, rng.uniform(-0.1, 0.1)))
    m.box((0.6, 0.4, 0.25), (0.5, 0.5, 0.4), TARP, turn=(0, 0, 0.2))
    m.save("salvage_sandbags")


def tarp_stack():
    m = Model(251, grime_height=1.2, offset=(0.0, -0.5, 0.0))
    m.box((0.5, 0.5, 0.25), (1.4, 0.9, 0.5), GALV)
    m.box((0.5, 0.5, 0.55), (1.5, 1.0, 0.1), TARP)
    m.box((0.5, 0.5, 0.62), (1.3, 0.85, 0.05), TARP)
    for x in (0.1, 0.9):
        m.rod((x, 0.0, 0.55), (x, 1.0, 0.55), 0.02, CLOTH)
    m.box((1.2, 0.5, 0.3), (0.25, 0.3, 0.3), RUST)
    m.save("salvage_tarp_stack")


def antenna_dish():
    m = Model(261, grime_height=2.6)
    m.box((0, 0, 0.1), (0.6, 0.6, 0.2), CONCRETE)
    m.cyl((0, 0, 0.9), 0.06, 1.7, GALV, segments=8)
    m.cyl((0.25, 0, 1.45), 0.4, 0.1, GALV, axis="X", segments=16)
    m.rod((0.25, 0, 1.45), (0.55, 0, 1.45), 0.02, GALV)
    m.rod((0, 0, 1.0), (0.2, 0.1, 0.3), 0.02, DARK)
    m.box((0, 0.15, 1.0), (0.3, 0.2, 0.4), GALV)
    m.box((0, 0.05, 1.1), (0.15, 0.03, 0.1), CYAN, glow=True)
    m.box((0, 0, 1.85), (0.06, 0.06, 0.06), RED, glow=True)
    m.save("salvage_antenna_dish")


holo_sign()
server_rack()
medical()
scanner()
cable_run()
meter_panel()
warning_sign()
sandbags()
tarp_stack()
antenna_dish()
