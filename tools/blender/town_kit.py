"""Builds the market town kit as .glb files for the client.

Run: blender --background --python tools/blender/town_kit.py -- client/models/town

Everything is in metres, Z up here (glTF export turns it Y up), standing on the origin and facing -Y. Colour is baked
into vertex colours (per-board variation, grime towards the ground), so one material serves a whole model; glowing
things get a second, emissive one. Change a number, run it again.
"""

import math
import random
import sys
from pathlib import Path

import bmesh
import bpy
from mathutils import Matrix, Vector

OUT = Path(sys.argv[sys.argv.index("--") + 1]).resolve()

BRICK = [(0.33, 0.13, 0.09), (0.40, 0.17, 0.10), (0.27, 0.11, 0.09), (0.36, 0.19, 0.13)]
PLASTER = {
    "ochre": [(0.52, 0.39, 0.19), (0.46, 0.34, 0.17), (0.56, 0.44, 0.25)],
    "teal": [(0.18, 0.31, 0.30), (0.15, 0.26, 0.26), (0.23, 0.36, 0.33)],
    "bone": [(0.54, 0.50, 0.42), (0.47, 0.44, 0.37), (0.59, 0.56, 0.48)],
    "clay": [(0.48, 0.24, 0.17), (0.41, 0.20, 0.15), (0.53, 0.29, 0.20)],
}
SHEET = [(0.35, 0.16, 0.08), (0.28, 0.28, 0.27), (0.42, 0.22, 0.10), (0.22, 0.24, 0.22), (0.19, 0.27, 0.27)]
WOOD = [(0.24, 0.16, 0.09), (0.30, 0.21, 0.12), (0.19, 0.13, 0.08)]
STEEL = [(0.13, 0.13, 0.13), (0.17, 0.16, 0.15)]
CLOTH = [(0.50, 0.12, 0.08), (0.56, 0.49, 0.36), (0.16, 0.27, 0.31), (0.53, 0.36, 0.10)]
WARM = (1.0, 0.58, 0.22)


class Model:
    def __init__(self, seed, grime_height=1.6):
        self.rng = random.Random(seed)
        self.solid = bmesh.new()
        self.glow = bmesh.new()
        self.high = bmesh.new()  # a mesh of its own, for what overhangs the footprint well above head height
        self.high_colour = self.high.loops.layers.float_color.new("Col")
        self.pane = bmesh.new()  # glass to see through
        self.pane_colour = self.pane.loops.layers.float_color.new("Col")
        self.small = bmesh.new()  # leaves and the like, too many and too fine to be worth a shadow
        self.small_colour = self.small.loops.layers.float_color.new("Col")
        self.colour = self.solid.loops.layers.float_color.new("Col")
        self.glow_colour = self.glow.loops.layers.float_color.new("Col")
        self.grime_height = grime_height
        # Godot's own glTF material cannot shine by vertex colour; a model without the town shader names one colour.
        self.glow_tint = None

    def box(self, centre, size, palette, turn=(0, 0, 0), glow=False, high=False, pane=False):
        bm = self.glow if glow else self.high if high else self.pane if pane else self.solid
        layer = self.glow_colour if glow else self.high_colour if high else self.pane_colour if pane else self.colour
        rot = (Matrix.Rotation(turn[2], 4, "Z") @ Matrix.Rotation(turn[1], 4, "Y") @ Matrix.Rotation(turn[0], 4, "X"))
        made = bmesh.ops.create_cube(
            bm, size=1.0, matrix=Matrix.Translation(centre) @ rot @ Matrix.Diagonal((*size, 1.0))
        )
        base = self.rng.choice(palette) if isinstance(palette, list) else palette
        shade = 1.0 if glow else self.rng.uniform(0.82, 1.12)
        faces = {f for v in made["verts"] for f in v.link_faces}
        for face in faces:
            for loop in face.loops:
                z = loop.vert.co.z
                dirt = 1.0 if glow else 0.55 + 0.45 * min(max(z / self.grime_height, 0.0), 1.0)
                loop[layer] = (*(min(c * shade * dirt, 1.0) for c in base), 1.0)

    def save(self, name):
        for obj in list(bpy.data.objects):
            bpy.data.objects.remove(obj, do_unlink=True)
        for bm, suffix, glow in ((self.solid, "", False), (self.high, "_high", False), (self.glow, "_glow", True),
                                 (self.pane, "_pane", False),
                                 (self.small, "_small", False)):
            if not bm.verts:
                continue
            bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
            mesh = bpy.data.meshes.new(name + suffix)
            bm.to_mesh(mesh)
            material = bpy.data.materials.new(name + suffix)
            material.use_nodes = True
            nodes = material.node_tree.nodes
            shader = nodes["Principled BSDF"]
            attribute = nodes.new("ShaderNodeVertexColor")
            attribute.layer_name = "Col"
            material.node_tree.links.new(attribute.outputs["Color"], shader.inputs["Base Color"])
            shader.inputs["Roughness"].default_value = 0.88
            if glow:
                if self.glow_tint:
                    shader.inputs["Emission Color"].default_value = (*self.glow_tint, 1.0)
                else:
                    material.node_tree.links.new(attribute.outputs["Color"], shader.inputs["Emission Color"])
                shader.inputs["Emission Strength"].default_value = 1.25
            mesh.materials.append(material)
            bpy.context.collection.objects.link(bpy.data.objects.new(name + suffix, mesh))
            bm.free()
        OUT.mkdir(parents=True, exist_ok=True)
        bpy.ops.export_scene.gltf(filepath=str(OUT / f"{name}.glb"), export_format="GLB", export_yup=True)


def house(name, seed, width, depth, plaster, shop, balcony):
    m = Model(seed)
    rng = m.rng
    ground, upper = 3.3, 3.0
    w, d = width / 2, depth / 2
    lean = lambda: rng.uniform(-0.012, 0.012)

    # Cores, a little inside the cladding.
    m.box((0, 0, ground / 2), (width - 0.1, depth - 0.1, ground), BRICK)
    m.box((0, -0.12, ground + upper / 2), (width + 0.1, depth + 0.1, upper), PLASTER[plaster])

    # Ground floor: courses of blockwork on every side, each block its own shade and slightly out of true.
    course = 0.3
    for row in range(int(ground / course)):
        z = row * course + course / 2
        for length, place in ((width, lambda t, o: (t, o * d, z)), (depth, lambda t, o: (o * w, t, z))):
            for side in (-1, 1):
                t = -length / 2 + (0.0 if row % 2 else 0.3)
                while t < length / 2 - 0.05:
                    run = min(0.62, length / 2 - t)
                    size = (run - 0.03, 0.12, course - 0.03) if length == width else (0.12, run - 0.03, course - 0.03)
                    if rng.random() > 0.04:
                        m.box(place(t + run / 2, side), size, BRICK, (0, lean(), lean()))
                    t += run

    # Upper floor: patched plaster panels and here and there a sheet of tin where the plaster gave up.
    for side in (-1, 1):
        t = -w
        while t < w - 0.05:
            run = min(rng.uniform(0.9, 1.6), w - t)
            tin = rng.random() < 0.22
            m.box((t + run / 2, side * (d + 0.08) - 0.12, ground + upper / 2), (run - 0.02, 0.1, upper),
                  SHEET if tin else PLASTER[plaster], (0, lean(), 0))
            t += run
    m.box((0, -0.12, ground + 0.02), (width + 0.34, depth + 0.34, 0.22), WOOD)

    def window(x, y, z, facing, lit):
        out = -1 if facing < 0 else 1
        m.box((x, y + out * 0.05, z), (1.22, 0.12, 1.42), WOOD)
        tone = WARM if lit else (0.05, 0.07, 0.09)
        m.box((x, y + out * 0.1, z), (1.02, 0.08, 1.22), tone, glow=lit)
        m.box((x, y + out * 0.15, z), (0.07, 0.06, 1.22), WOOD)
        m.box((x, y + out * 0.15, z), (1.02, 0.06, 0.07), WOOD)
        m.box((x, y + out * 0.16, z - 0.78), (1.4, 0.24, 0.1), STEEL)

    count = max(2, int(width // 2.6))
    for side in (-1, 1):
        for i in range(count):
            x = -w + (i + 0.5) * width / count
            window(x, side * (d + 0.13) - 0.12, ground + 1.55, side, rng.random() < 0.6)

    front = -d - 0.06
    if shop:
        opening = width * 0.55
        m.box((-w * 0.25, front - 0.02, 1.35), (opening, 0.12, 2.3), WARM, glow=True)
        for i in range(4):
            x = -w * 0.25 - opening / 2 + i * opening / 3
            m.box((x, front - 0.1, 1.35), (0.12, 0.16, 2.4), WOOD)
        m.box((-w * 0.25, front - 0.12, 2.6), (opening + 0.3, 0.2, 0.2), WOOD)
        stripes = int((opening + 0.8) / 0.45)
        for i in range(stripes):
            x = -w * 0.25 - (opening + 0.8) / 2 + (i + 0.5) * 0.45
            droop = rng.uniform(0.3, 0.42)
            m.box((x, front - 0.85, 2.72), (0.44, 1.7, 0.05), CLOTH[0] if i % 2 else CLOTH[1], (droop, 0, 0))
        m.box((-w * 0.25, front - 0.22, 3.05), (opening * 0.7, 0.1, 0.5), SHEET)
        door_x = w * 0.66
    else:
        door_x = 0.0
        for x in (-w * 0.6, w * 0.6):
            window(x, front, 1.75, -1, rng.random() < 0.5)
    m.box((door_x, front - 0.06, 1.07), (1.05, 0.14, 2.14), WOOD)
    m.box((door_x + 0.35, front - 0.16, 1.05), (0.08, 0.08, 0.08), STEEL)
    m.box((door_x, front - 0.45, 0.09), (1.5, 0.8, 0.18), [(0.3, 0.3, 0.29)])
    m.box((door_x, front - 0.22, 2.55), (0.22, 0.22, 0.16), WARM, glow=True)

    if balcony:
        y = -d - 0.75
        m.box((0, y, ground + 0.12), (width * 0.86, 1.2, 0.14), WOOD)
        m.box((0, y - 0.56, ground + 1.1), (width * 0.86, 0.07, 0.07), STEEL)
        bars = int(width * 0.86 / 0.28)
        for i in range(bars + 1):
            x = -width * 0.43 + i * width * 0.86 / bars
            m.box((x, y - 0.56, ground + 0.62), (0.04, 0.04, 0.96), STEEL)
        for x in (-width * 0.38, width * 0.38):
            m.box((x, y + 0.1, ground - 0.35), (0.1, 1.1, 0.1), STEEL, (0.75, 0, 0))
        for i in range(5):
            x = -width * 0.3 + i * width * 0.15
            m.box((x, y - 0.6, ground + 0.78), (rng.uniform(0.35, 0.55), 0.05, rng.uniform(0.5, 0.75)), CLOTH)

    # Roof: overlapping tin sheets on two slopes, no two the same, the ridge sagging in the middle.
    pitch = 0.56
    eave = ground + upper
    half = d + 0.55
    slope = half / math.cos(pitch)
    columns = int((width + 0.9) / 0.95)
    for side in (-1, 1):
        for i in range(columns):
            x = -(width + 0.9) / 2 + (i + 0.5) * (width + 0.9) / columns
            sag = 0.22 * math.sin(math.pi * (i + 0.5) / columns)
            for j in range(3):
                t = (j + 0.5) / 3
                y = side * half * (1 - t) - 0.12
                z = eave + math.tan(pitch) * half * t - sag * t + j * 0.025
                m.box((x, y, z), ((width + 0.9) / columns + 0.06, slope / 3 + 0.14, 0.06), SHEET,
                      (-side * pitch, lean() * 2, lean() * 2))
    ridge = eave + math.tan(pitch) * half
    for end in (-1, 1):
        for step in range(8):
            t = (step + 0.5) / 8
            span = 2 * half * (1 - t) - 0.3
            m.box((end * w, -0.12, eave + (ridge - eave) * t), (0.14, max(span, 0.2), (ridge - eave) / 8 + 0.02), WOOD)
    m.box((w * 0.45, d * 0.35, ridge + 0.35), (0.26, 0.26, 1.9), STEEL)
    m.box((w * 0.45, d * 0.35, ridge + 1.38), (0.5, 0.5, 0.1), STEEL)
    m.box((-w - 0.16, front, eave / 2), (0.12, 0.12, eave), STEEL, (0, lean(), 0))
    m.box((w * 0.7, front - 0.2, ground + upper - 0.35), (0.8, 0.45, 0.55), [(0.45, 0.45, 0.42)])
    m.save(name)


def stall(name, seed, cloth):
    m = Model(seed, grime_height=0.9)
    rng = m.rng
    for x, y, h in ((-1.5, -1.0, 2.35), (1.5, -1.0, 2.35), (-1.5, 1.0, 2.75), (1.5, 1.0, 2.75)):
        m.box((x, y, h / 2), (0.11, 0.11, h), WOOD, (rng.uniform(-0.03, 0.03), rng.uniform(-0.03, 0.03), 0))
    cols, rows = 10, 7
    for i in range(cols):
        for j in range(rows):
            u, v = (i + 0.5) / cols, (j + 0.5) / rows
            sag = 0.28 * math.sin(math.pi * u) * math.sin(math.pi * v)
            m.box((-1.75 + u * 3.5, -1.35 + v * 2.7, 2.3 + v * 0.5 - sag), (3.5 / cols + 0.03, 2.7 / rows + 0.04, 0.04),
                  cloth if (i // 2) % 2 else CLOTH[1], (0.18, 0, 0))
    m.box((0, -0.85, 0.95), (3.0, 0.75, 0.08), WOOD)
    for i in range(9):
        m.box((-1.4 + i * 0.35, -1.2, 0.46), (0.33, 0.05, 0.92), WOOD)
    for i in range(11):
        size = rng.uniform(0.16, 0.3)
        m.box((rng.uniform(-1.3, 1.3), rng.uniform(-1.05, -0.65), 0.99 + size / 2), (size, size, size),
              CLOTH + SHEET, (0, 0, rng.uniform(0, 1.5)))
    for x, y, z, s in ((1.15, 0.55, 0.3, 0.6), (0.45, 0.7, 0.25, 0.5), (1.0, 0.6, 0.83, 0.45), (-1.2, 0.6, 0.28, 0.55)):
        m.box((x, y, z), (s, s, s), WOOD, (0, 0, rng.uniform(-0.4, 0.4)))
    m.box((0, -0.7, 2.0), (0.02, 0.02, 0.5), STEEL)
    m.box((0, -0.7, 1.68), (0.18, 0.18, 0.24), WARM, glow=True)
    m.save(name)


def lamp(name):
    m = Model(3, grime_height=2.5)
    m.box((0, 0, 0.3), (0.45, 0.45, 0.6), [(0.3, 0.3, 0.29)])
    m.box((0, 0, 3.8), (0.17, 0.17, 7.6), STEEL, (0.015, 0.02, 0))
    m.box((0, -0.75, 7.55), (0.13, 1.6, 0.13), STEEL, (-0.12, 0, 0), high=True)
    m.box((0, -1.5, 7.5), (0.42, 0.7, 0.22), STEEL, high=True)
    m.box((0, -1.5, 7.37), (0.32, 0.58, 0.07), (1.0, 0.50, 0.14), glow=True)
    m.box((0.14, 0, 2.2), (0.2, 0.3, 0.45), [(0.35, 0.36, 0.33)])
    m.save(name)


def bulb_string(name, span):
    m = Model(21, grime_height=0.1)
    for x in (0.0, span):
        m.box((x, 0, 2.5), (0.12, 0.12, 5.0), WOOD)
    bulbs = int(span * 1.5)
    for i in range(bulbs):
        t = (i + 0.5) / bulbs
        z = 4.9 - 1.1 * math.sin(t * math.pi)
        m.box((t * span, 0, z + 0.11), (span / bulbs + 0.02, 0.025, 0.025), STEEL)
        m.box((t * span, 0, z), (0.13, 0.13, 0.17), WARM, glow=True)
    m.save(name)


def laundry(name, span):
    """A washing line between two posts, somebody's week on it."""
    m = Model(31, grime_height=0.3)
    rng = m.rng
    for x in (0.0, span):
        m.box((x, 0, 1.3), (0.11, 0.11, 2.6), WOOD, (0, rng.uniform(-0.04, 0.04), 0))
        m.box((x, 0, 2.5), (0.1, 0.7, 0.09), WOOD)
    for line in (-0.3, 0.3):
        for i in range(12):
            t = (i + 0.5) / 12
            m.box((t * span, line, 2.5 - 0.28 * math.sin(t * math.pi)), (span / 12 + 0.02, 0.02, 0.02), STEEL)
        t = 0.08 + rng.uniform(0, 0.06)
        while t < 0.86:
            wide, long = rng.uniform(0.45, 1.0), rng.uniform(0.5, 1.15)
            z = 2.5 - 0.28 * math.sin((t + wide / span / 2) * math.pi)
            m.box((t * span + wide / 2, line, z - long / 2), (wide, 0.035, long), [rng.choice(CLOTH + PLASTER["bone"])],
                  (rng.uniform(-0.18, 0.18), 0, 0))
            t += (wide + rng.uniform(0.15, 0.55)) / span
    m.save(name)
    wrapper(name, (0, 0), [])


def smoke_lines(x, y, z):
    """A slow plume from `x, y, z` (Godot's axes), leaning east with the wind: the sub-resources, then the node."""
    resources = [
        '[sub_resource type="StandardMaterial3D" id="smoke_paint"]', "transparency = 1", "shading_mode = 0",
        "vertex_color_use_as_albedo = true", "billboard_mode = 3", "particles_anim_h_frames = 1",
        "particles_anim_v_frames = 1", "particles_anim_loop = false",
        "albedo_texture = SubResource(\"smoke_puff\")", "",
        '[sub_resource type="QuadMesh" id="smoke_quad"]', 'material = SubResource("smoke_paint")',
        "size = Vector2(3.2, 3.2)", "",
        '[sub_resource type="Curve" id="smoke_grow"]', "_limits = [0.0, 4.0, 0.0, 1.0]",
        "_data = [Vector2(0, 0.7), 0.0, 0.0, 0, 0, Vector2(1, 3.4), 0.0, 0.0, 0, 0]", "point_count = 2", "",
        '[sub_resource type="Gradient" id="smoke_thin"]', "offsets = PackedFloat32Array(0, 0.15, 1)",
        "colors = PackedColorArray(0.33, 0.29, 0.29, 0, 0.33, 0.29, 0.29, 0.5, 0.42, 0.34, 0.36, 0)", "",
    ]
    node = [
        "", '[node name="Smoke" type="CPUParticles3D" parent="."]',
        f"transform = Transform3D(1, 0, 0, 0, 1, 0, 0, 0, 1, {x:.2f}, {y:.2f}, {z:.2f})",
        "cast_shadow = 0", "amount = 16", "lifetime = 14.0", "preprocess = 14.0",
        'mesh = SubResource("smoke_quad")', "direction = Vector3(0.35, 1, 0.1)", "spread = 7.0",
        "gravity = Vector3(0.12, 0, 0.02)", "initial_velocity_min = 1.0", "initial_velocity_max = 1.5",
        'scale_amount_curve = SubResource("smoke_grow")', 'color_ramp = SubResource("smoke_thin")',
    ]
    puff = [
        '[sub_resource type="Gradient" id="smoke_soft"]', "offsets = PackedFloat32Array(0, 1)",
        "colors = PackedColorArray(1, 1, 1, 1, 1, 1, 1, 0)", "",
        '[sub_resource type="GradientTexture2D" id="smoke_puff"]', 'gradient = SubResource("smoke_soft")',
        "fill = 1", "fill_from = Vector2(0.5, 0.5)", "fill_to = Vector2(1, 0.5)", "",
    ]
    return puff + resources, node


def wrapper(name, offset, lights, smoke=None):
    """A .tscn that stands the model in its footprint (origin: middle of the south-west tile) with its lights."""
    root = "".join(part.title() for part in name.split("_"))
    lines = [
        "[gd_scene format=3]", "",
        '[ext_resource type="Script" path="res://scripts/models/town_piece.gd" id="1"]',
        f'[ext_resource type="PackedScene" path="res://models/town/{name}.glb" id="2"]', "",
        f'[node name="{root}" type="Node3D"]', 'script = ExtResource("1")', "",
        '[node name="Model" parent="." instance=ExtResource("2")]',
        f"transform = Transform3D(1, 0, 0, 0, 1, 0, 0, 0, 1, {offset[0]:.2f}, 0, {offset[1]:.2f})",
    ]
    if smoke:
        resources, node = smoke_lines(*smoke)
        at = lines.index(f'[node name="{root}" type="Node3D"]')
        lines[at:at] = resources
        lines += node
    for i, (x, y, z, energy, reach) in enumerate(lights):
        lines += ["", f'[node name="Light{i}" type="OmniLight3D" parent="."]',
                  f"transform = Transform3D(1, 0, 0, 0, 1, 0, 0, 0, 1, {x:.2f}, {y:.2f}, {z:.2f})",
                  "light_color = Color(1, 0.6, 0.26, 1)", f"light_energy = {energy}", f"omni_range = {reach}",
                  "distance_fade_enabled = true", "distance_fade_begin = 48.0", "distance_fade_length = 14.0"]
    (OUT / f"{name}.tscn").write_text("\n".join(lines) + "\n", newline="\n")


def house_piece(name, seed, width, depth, plaster, shop, balcony, footprint):
    house(name, seed, width, depth, plaster, shop, balcony)
    x = footprint[0] / 2 - 0.5
    z = 0.5 - footprint[1] + 0.55 + depth / 2
    front = z + depth / 2
    wrapper(name, (x, z), [(x - (width * 0.12 if shop else 0), 2.2, front + 1.3, 2.4 if shop else 1.5, 7.5)])


# Footprints (tiles east, tiles north) must match the objects in content/data/objects/market.toml.
house_piece("house_shop_ochre", 11, 9.0, 7.5, "ochre", True, True, (10, 10))
house_piece("house_shop_teal", 23, 7.2, 7.0, "teal", True, False, (8, 10))
house_piece("house_bone", 37, 8.0, 7.0, "bone", False, True, (9, 9))
house_piece("house_clay", 51, 10.1, 8.0, "clay", False, False, (11, 10))
house_piece("house_teal", 67, 8.0, 7.0, "teal", False, True, (9, 9))
house_piece("house_shop_clay", 71, 9.0, 7.5, "clay", True, False, (10, 10))
house_piece("house_shop_bone", 83, 7.2, 7.0, "bone", True, True, (8, 10))
house_piece("house_ochre", 97, 8.0, 7.0, "ochre", False, False, (9, 9))
for stall_name, seed, cloth in (("stall_red", 5, 0), ("stall_blue", 8, 2), ("stall_gold", 13, 3)):
    stall(stall_name, seed, CLOTH[cloth])
    wrapper(stall_name, (1.5, -1.0), [(1.5, 1.8, -0.3, 2.6, 6.0)])
lamp("lamp_tall")
wrapper("lamp_tall", (0, 0), [(0, 6.6, 1.5, 6.0, 15.0)])
bulb_string("bulb_string", 9.0)
wrapper("bulb_string", (0, 0), [(4.5, 3.4, 0, 1.8, 8.0)])
laundry("laundry_line", 5.0)


def coke_oven(name):
    m = Model(131, grime_height=4.0)
    rng = m.rng
    m.box((0, 0.05, 2.4), (2.9, 1.75, 4.8), BRICK)
    for row in range(16):
        for i in range(5):
            m.box((-1.18 + i * 0.59, -0.85, row * 0.3 + 0.15), (0.55, 0.1, 0.27), BRICK, (0, rng.uniform(-0.01, 0.01), 0))
    for x in (-0.95, 0.0, 0.95):
        hot = x == 0.0
        m.box((x, -0.93, 1.45), (0.72, 0.1, 2.5), STEEL)
        m.box((x, -0.99, 1.45), (0.5, 0.06, 2.1), (1.0, 0.33, 0.06) if hot else (0.09, 0.05, 0.04), glow=hot)
    m.box((0, -0.93, 3.1), (2.95, 0.14, 0.25), STEEL)
    for x in (-1.38, 1.38):
        m.box((x, -0.95, 2.45), (0.16, 0.16, 4.9), STEEL)
    m.box((0, 0.0, 6.0), (2.7, 1.5, 1.5), SHEET, high=True)
    m.box((-0.8, 0.2, 7.9), (0.42, 0.42, 2.6), STEEL, high=True)
    m.box((0.85, 0.2, 7.4), (0.42, 0.42, 1.6), STEEL, high=True)
    m.save(name)
    wrapper(name, (1.0, -0.5), [(1.0, 1.6, 1.4, 3.2, 7.0)])


def chimney(name):
    m = Model(137, grime_height=30.0)
    tall = 34.0
    step = 1.7
    z = 0.0
    while z < tall:
        high = z >= 5.1
        radius = 1.12 - 0.5 * z / tall
        band = (0.55, 0.50, 0.42) if tall - 6.0 < z < tall - 2.5 else BRICK
        for turn in (0.0, math.pi / 4):
            m.box((0, 0, z + step / 2), (radius * 1.48, radius * 1.48, step + 0.02), band, (0, 0, turn), high=high)
        z += step
        if 3.4 < z < 5.2:
            z = 5.1
    m.box((0, 0, tall + 0.3), (1.7, 1.7, 0.6), STEEL, high=True)
    m.box((0, -0.7, tall + 0.9), (0.22, 0.22, 0.3), (1.0, 0.08, 0.04), glow=True)
    m.save(name)
    wrapper(name, (0.5, -0.5), [], smoke=(0.5, tall + 1.5, -0.5))


def works_shed(name, width, depth):
    m = Model(139, grime_height=3.0)
    rng = m.rng
    w, d = width / 2 - 0.3, depth / 2 - 0.3
    wall = 6.0
    m.box((0, 0, wall / 2), (2 * w - 0.2, 2 * d - 0.2, wall), STEEL)
    for side in (-1, 1):
        x = -w
        while x < w - 0.05:
            run = min(rng.uniform(0.9, 1.5), w - x)
            m.box((x + run / 2, side * d, wall / 2), (run - 0.03, 0.14, wall), SHEET, (0, rng.uniform(-0.012, 0.012), 0))
            x += run
        y = -d
        while y < d - 0.05:
            run = min(rng.uniform(0.9, 1.5), d - y)
            m.box((side * w, y + run / 2, wall / 2), (0.14, run - 0.03, wall), SHEET, (rng.uniform(-0.012, 0.012), 0, 0))
            y += run
    m.box((-w * 0.35, -d - 0.1, 2.1), (4.0, 0.12, 4.2), WOOD)
    m.box((-w * 0.35, -d - 0.17, 2.1), (0.12, 0.06, 4.2), STEEL)
    for i in range(int(width / 2.6)):
        x = -w + 1.6 + i * 2.6
        if abs(x + w * 0.35) < 2.6:
            continue
        lit = rng.random() < 0.6
        m.box((x, -d - 0.1, 4.6), (1.7, 0.1, 1.0), WARM if lit else (0.05, 0.07, 0.09), glow=lit)
    teeth = 3
    span = 2 * w / teeth
    for i in range(teeth):
        x0 = -w + i * span
        for j in range(6):
            t = (j + 0.5) / 6
            m.box((x0 + t * span, 0, wall + t * 2.4 + 0.1), (span / 6 + 0.12, 2 * d + 0.5, 0.1), SHEET, (0, -0.38, 0), high=True)
        m.box((x0 + span - 0.08, 0, wall + 1.3), (0.1, 2 * d, 2.3), WARM, glow=True)
    m.save(name)
    wrapper(name, (width / 2 - 0.5, 0.5 - depth / 2), [(width * 0.33, 3.6, 1.6, 2.6, 9.0)])


def water_tower(name):
    m = Model(149, grime_height=12.0)
    for x in (-1.6, 1.6):
        for y in (-1.6, 1.6):
            m.box((x, y, 4.5), (0.24, 0.24, 9.0), STEEL, (y * 0.01, -x * 0.01, 0))
    for z in (2.2, 4.5):
        for side in (-1.6, 1.6):
            m.box((0, side, z), (3.3, 0.1, 0.1), STEEL)
            m.box((side, 0, z), (0.1, 3.3, 0.1), STEEL)
    for turn in (0.0, math.pi / 4):
        m.box((0, 0, 11.0), (3.5, 3.5, 4.0), SHEET, (0, 0, turn), high=True)
        m.box((0, 0, 13.25), (3.9, 3.9, 0.5), STEEL, (0, 0, turn), high=True)
    m.box((0, -1.9, 13.8), (0.2, 0.2, 0.3), (1.0, 0.08, 0.04), glow=True)
    m.save(name)
    wrapper(name, (1.5, -1.5), [])


coke_oven("works_oven")
chimney("works_chimney")
works_shed("works_shed", 16, 10)
water_tower("works_tower")
def suburb_house(name, siding):
    """Pleasant Acres: the same kit with nothing allowed to go wrong."""
    m = Model(211, grime_height=0.05)
    w, d, wall = 2.55, 2.3, 3.0
    shade = lambda k: [tuple(c * k for c in siding)]
    trim = [(0.66, 0.65, 0.60)]
    roof = [(0.10, 0.10, 0.11)]
    m.box((0, 0, 0.18), (2 * w + 0.16, 2 * d + 0.16, 0.36), [(0.30, 0.30, 0.30)])
    m.box((0, 0, wall / 2 + 0.2), (2 * w - 0.08, 2 * d - 0.08, wall), shade(0.9))
    rows = 12
    for row in range(rows):
        z = 0.36 + (row + 0.5) * (wall - 0.16) / rows
        k = 1.0 if row % 2 else 0.93
        for side in (-1, 1):
            m.box((0, side * d, z), (2 * w, 0.08, (wall - 0.16) / rows - 0.02), shade(k))
            m.box((side * w, 0, z), (0.08, 2 * d, (wall - 0.16) / rows - 0.02), shade(k))
    for x in (-w, w):
        for y in (-d, d):
            m.box((x, y, wall / 2 + 0.2), (0.16, 0.16, wall), trim)
    front = -d - 0.06
    for x, lit in ((-1.55, True), (1.55, False)):
        m.box((x, front, 1.95), (1.3, 0.1, 1.3), trim)
        m.box((x, front - 0.05, 1.95), (1.12, 0.08, 1.12), WARM if lit else (0.06, 0.08, 0.10), glow=lit)
        m.box((x, front - 0.1, 1.95), (0.06, 0.05, 1.12), trim)
        m.box((x, front - 0.14, 1.2), (1.3, 0.22, 0.22), [(0.14, 0.27, 0.10)])
    for side in (-1, 1):
        m.box((side * (w + 0.06), 0.3, 1.95), (0.1, 1.2, 1.2), trim)
        m.box((side * (w + 0.11), 0.3, 1.95), (0.08, 1.02, 1.02), WARM if side < 0 else (0.06, 0.08, 0.10), glow=side < 0)
    m.box((0, front, 1.35), (1.06, 0.12, 2.1), [(0.32, 0.07, 0.06)])
    m.box((0.33, front - 0.1, 1.3), (0.08, 0.08, 0.08), [(0.55, 0.45, 0.15)])
    m.box((0, front - 0.2, 0.14), (1.6, 0.42, 0.28), trim)
    m.box((0, front - 0.14, 2.72), (0.2, 0.18, 0.16), WARM, glow=True)
    eave = wall + 0.2
    pitch = 0.62
    half = d + 0.32
    slope = half / math.cos(pitch)
    for side in (-1, 1):
        for j in range(6):
            t = (j + 0.5) / 6
            m.box((0, side * half * (1 - t), eave + math.tan(pitch) * half * t + j * 0.012),
                  (2 * w + 0.6, slope / 6 + 0.06, 0.09), [(0.10, 0.10, 0.11)] if j % 2 else [(0.14, 0.14, 0.15)], (-side * pitch, 0, 0))
    ridge = eave + math.tan(pitch) * half
    m.box((0, 0, ridge + 0.06), (2 * w + 0.66, 0.24, 0.14), roof)
    for side in (-1, 1):
        for j in range(5):
            t = (j + 0.5) / 5
            m.box((side * w, 0, eave + t * (ridge - eave)), (0.1, 2 * d * (1 - t) + 0.2, (ridge - eave) / 5), shade(0.96))
    m.box((1.4, 0.9, ridge - 0.1), (0.5, 0.5, 1.5), BRICK)
    m.save(name)
    wrapper(name, (2.5, -2.5), [(2.5, 2.4, 0.6, 1.4, 6.5)])


suburb_house("suburb_beige", (0.56, 0.50, 0.38))
suburb_house("suburb_green", (0.38, 0.46, 0.34))
suburb_house("suburb_blue", (0.33, 0.41, 0.50))
print("TOWN_KIT_OK")


def scrap_heap(name):
    """A two-by-two pile of what can still be pulled apart: sheet, girder, pipe, a drum, a tyre, a car door."""
    m = Model(58, grime_height=0.55)
    rng = m.rng
    for _ in range(46):
        angle = rng.uniform(0, math.tau)
        out = 0.82 * math.sqrt(rng.uniform(0, 1))
        height = 0.72 * (1 - out / 0.95)
        size = (rng.uniform(0.22, 0.5), rng.uniform(0.16, 0.38), rng.uniform(0.1, 0.26))
        m.box((out * math.cos(angle), out * math.sin(angle), rng.uniform(0.04, height)), size,
              STEEL + SHEET[:4], (rng.uniform(-0.7, 0.7), rng.uniform(-0.7, 0.7), rng.uniform(0, math.tau)))
    # Sheets leaning on the pile, the things that catch the light.
    for i, angle in enumerate((0.5, 1.7, 2.8, 4.0, 5.3)):
        out = 0.6
        lean = (rng.uniform(0.75, 1.05), 0, angle + math.pi / 2)
        m.box((out * math.cos(angle), out * math.sin(angle), 0.33), (rng.uniform(0.55, 0.75), 0.035, 0.72),
              [SHEET[(i * 2) % len(SHEET)]], lean)
    # Girders and pipe sticking out: the silhouette.
    for centre, size, turn, palette in (
        ((0.05, 0.1, 0.78), (1.5, 0.1, 0.13), (0, -0.55, 0.6), SHEET[2:3]),
        ((-0.2, -0.15, 0.7), (1.3, 0.09, 0.11), (0, -0.75, 2.5), STEEL[1:]),
        ((0.25, -0.25, 0.82), (1.2, 0.07, 0.07), (0, -1.1, 4.1), [(0.38, 0.37, 0.34)]),
        ((-0.05, 0.35, 0.68), (1.1, 0.06, 0.06), (0, -0.95, 1.4), [(0.55, 0.26, 0.09)]),
    ):
        m.box(centre, size, palette, turn)
    # An oil drum on its side, as eight staves.
    for k in range(8):
        a = k * math.tau / 8
        m.box((-0.42, -0.5 + 0.17 * math.cos(a), 0.3 + 0.17 * math.sin(a)), (0.55, 0.14, 0.04), [(0.45, 0.10, 0.06)],
              (a + math.pi / 2, 0, 0))
    # A tyre.
    for k in range(10):
        a = k * math.tau / 10
        m.box((0.55 + 0.24 * math.cos(a), 0.5, 0.42 + 0.24 * math.sin(a)), (0.17, 0.16, 0.1), [(0.045, 0.045, 0.05)],
              (0, -a + math.pi / 2, 0))
    # A car door, still the colour somebody chose.
    m.box((0.3, -0.72, 0.36), (0.7, 0.05, 0.5), [(0.16, 0.33, 0.35)], (-0.6, 0.1, 0.15))
    m.box((0.3, -0.66, 0.5), (0.5, 0.045, 0.2), [(0.09, 0.12, 0.14)], (-0.6, 0.1, 0.15))
    m.save(name)
    wrapper(name, (0.5, -0.5), [])


scrap_heap("scrap_heap")


# ---- Clutter: what is piled against walls and trodden into the street. Placed loose and drawn in batches, so these go
# to the game as bare .glb files with no script and no lights; their colours are stored linear for Godot's own material.

def linear(palette):
    return [tuple(c ** 2.2 for c in colour) for colour in palette]


L_WOOD, L_STEEL, L_SHEET, L_CLOTH, L_BRICK = map(linear, (WOOD, STEEL, SHEET, CLOTH, BRICK))
L_SACK = linear([(0.42, 0.35, 0.22), (0.36, 0.30, 0.19), (0.48, 0.41, 0.28)])
L_SLAB = linear([(0.36, 0.31, 0.29), (0.32, 0.28, 0.27), (0.39, 0.34, 0.31), (0.29, 0.25, 0.25)])
L_WEED = linear([(0.20, 0.27, 0.08), (0.27, 0.31, 0.10), (0.15, 0.21, 0.07)])
L_GREENS = linear([(0.24, 0.38, 0.10), (0.33, 0.44, 0.14)])
L_ROOTS = linear([(0.62, 0.28, 0.07), (0.55, 0.19, 0.08), (0.64, 0.46, 0.16)])


def clutter(name, seed, build):
    m = Model(seed, grime_height=0.5)
    m.glow_tint = tuple(c ** 2.2 for c in WARM)
    build(m, m.rng)
    m.save(name)


def crate(m, rng, x, y, z, s):
    turn = rng.uniform(-0.35, 0.35)
    m.box((x, y, z + s / 2), (s, s, s), L_WOOD, (0, 0, turn))
    for dz in (0.06, s - 0.06):
        m.box((x, y, z + dz), (s + 0.03, s + 0.03, 0.07), L_WOOD[2:], (0, 0, turn))


def crates(m, rng):
    crate(m, rng, -0.3, 0, 0, 0.6)
    crate(m, rng, 0.35, 0.05, 0, 0.52)
    crate(m, rng, -0.22, 0.02, 0.6, 0.48)
    crate(m, rng, 0.2, -0.42, 0, 0.36)


def sacks(m, rng):
    for x, y, z, lean in ((-0.35, 0, 0, 0.1), (0.05, 0.06, 0, -0.15), (0.42, -0.04, 0, 0.3), (-0.13, 0.04, 0.42, 1.35), (0.2, -0.36, 0, 0.55)):
        turn = (0, lean, rng.uniform(0, 1.5))
        m.box((x, y, z + 0.25), (0.38, 0.3, 0.5), L_SACK, turn)
        m.box((x, y, z + 0.25), (0.34, 0.36, 0.38), L_SACK, turn)


def barrel(m, rng, x, y, palette):
    for turn in (0.0, math.pi / 4):
        m.box((x, y, 0.45), (0.5, 0.5, 0.9), [palette], (0, 0, turn))
        for z in (0.18, 0.72):
            m.box((x, y, z), (0.54, 0.54, 0.06), L_STEEL[:1], (0, 0, turn))


def barrels(m, rng):
    barrel(m, rng, -0.32, 0, L_WOOD[1])
    barrel(m, rng, 0.28, 0.1, L_SHEET[0])
    barrel(m, rng, 0.02, -0.48, L_SHEET[4])


def baskets(m, rng):
    for x, y, food in ((-0.42, 0, L_GREENS), (0.12, 0.05, L_ROOTS), (0.6, -0.08, L_GREENS), (0.0, -0.5, L_ROOTS)):
        m.box((x, y, 0.16), (0.48, 0.38, 0.32), L_WOOD, (0, 0, rng.uniform(-0.3, 0.3)))
        for _ in range(14):
            s = rng.uniform(0.09, 0.14)
            m.box((x + rng.uniform(-0.17, 0.17), y + rng.uniform(-0.12, 0.12), 0.34 + rng.uniform(0, 0.09)), (s, s, s), food,
                  (rng.uniform(0, 1), rng.uniform(0, 1), rng.uniform(0, 1)))


def pallets(m, rng):
    for i, (y, lean) in enumerate(((0.12, -0.28), (-0.03, -0.36), (-0.19, -0.45))):
        for j in range(5):
            m.box((-0.45 + j * 0.225, y, 0.52), (0.16, 0.04, 1.05), L_WOOD, (lean, rng.uniform(-0.04, 0.04), 0))
    for i in range(4):
        m.box((0.75, -0.1 + i * 0.07, 0.75), (0.14, 0.035, 1.5), L_WOOD, (-0.22, rng.uniform(-0.1, 0.1), 0))


def bench(m, rng):
    for i in range(3):
        m.box((0, -0.14 + i * 0.14, 0.45), (1.6, 0.12, 0.05), L_WOOD)
    for x in (-0.65, 0.65):
        m.box((x, 0, 0.22), (0.1, 0.38, 0.44), L_STEEL)


def debris(m, rng):
    for _ in range(16):
        brick = rng.random() < 0.6
        size = (0.22, 0.11, 0.08) if brick else (rng.uniform(0.25, 0.55), rng.uniform(0.2, 0.4), 0.025)
        m.box((rng.uniform(-0.7, 0.7), rng.uniform(-0.45, 0.45), size[2] / 2 + rng.uniform(0, 0.06)), size,
              L_BRICK if brick else L_SHEET, (rng.uniform(-0.25, 0.25), rng.uniform(-0.25, 0.25), rng.uniform(0, math.tau)))


def weeds(m, rng):
    for _ in range(26):
        h = rng.uniform(0.15, 0.55)
        m.box((rng.uniform(-0.55, 0.55), rng.uniform(-0.25, 0.25), h / 2), (0.05, 0.02, h), L_WEED,
              (rng.uniform(-0.4, 0.4), rng.uniform(-0.4, 0.4), rng.uniform(0, math.tau)))


def drain(m, rng):
    m.box((0, 0, 0.025), (0.95, 0.6, 0.05), L_SLAB[3:])
    for i in range(6):
        m.box((-0.33 + i * 0.132, 0, 0.055), (0.05, 0.48, 0.03), L_STEEL)


def sign(m, rng):
    for side in (-1, 1):
        m.box((0, side * 0.17, 0.48), (0.62, 0.04, 0.98), L_WOOD, (side * 0.34, 0, 0))
        m.box((0, side * 0.205, 0.55), (0.5, 0.03, 0.58), linear([(0.07, 0.09, 0.09)]), (side * 0.34, 0, 0))
        for k in range(3):
            m.box((rng.uniform(-0.06, 0.06), side * (0.19 + 0.02 + k * 0.05), 0.7 - k * 0.15), (rng.uniform(0.24, 0.4), 0.03, 0.05),
                  linear([(0.78, 0.74, 0.62)]), (side * 0.34, 0, 0))


def lantern(m, rng):
    m.box((0, 0, 1.25), (0.11, 0.11, 2.5), L_WOOD, (0.02, -0.03, 0))
    m.box((0, -0.24, 2.42), (0.07, 0.55, 0.07), L_STEEL)
    m.box((0, -0.46, 2.3), (0.3, 0.3, 0.06), L_STEEL)
    m.box((0, -0.46, 2.11), (0.22, 0.22, 0.32), WARM, glow=True)
    m.box((0, -0.46, 1.93), (0.28, 0.28, 0.05), L_STEEL)


def paving(m, rng):
    step = 0.78
    for i in range(4):
        for j in range(4):
            if rng.random() < (0.22 if i in (0, 3) or j in (0, 3) else 0.04):
                continue
            x, y = (i - 1.5) * step, (j - 1.5) * step
            w, d = rng.uniform(0.7, 0.76), rng.uniform(0.7, 0.76)
            tilt = (rng.uniform(-0.012, 0.012), rng.uniform(-0.012, 0.012), rng.uniform(-0.04, 0.04))
            if rng.random() < 0.25:  # cracked in two
                m.box((x - w / 4, y, 0.03), (w / 2 - 0.03, d, 0.06), L_SLAB, tilt)
                m.box((x + w / 4 + 0.02, y + 0.03, 0.025), (w / 2 - 0.04, d * 0.9, 0.05), L_SLAB, (tilt[0], tilt[1], tilt[2] + 0.05))
            else:
                m.box((x, y, 0.03), (w, d, 0.06), L_SLAB, tilt)


L_COAL = linear([(0.035, 0.033, 0.035), (0.06, 0.055, 0.055), (0.09, 0.08, 0.075)])
L_SOOT = linear([(0.20, 0.17, 0.16), (0.24, 0.20, 0.185), (0.17, 0.145, 0.14)])
L_CINDER = linear([(0.15, 0.12, 0.11), (0.20, 0.14, 0.11), (0.11, 0.10, 0.10)])
L_TIE = linear([(0.13, 0.09, 0.06), (0.17, 0.12, 0.07), (0.10, 0.075, 0.055)])
L_CASES = linear([(0.28, 0.10, 0.06), (0.13, 0.20, 0.21), (0.36, 0.27, 0.12), (0.22, 0.19, 0.15)])


def sleepers(m, rng):
    for level in range(3):
        for k in (-1, 0, 1):
            at = (k * 0.3, 0, 0.09 + level * 0.18) if level % 2 == 0 else (0, k * 0.3, 0.09 + level * 0.18)
            m.box(at, (0.24, 0.98, 0.17) if level % 2 == 0 else (0.98, 0.24, 0.17), L_TIE, (0, 0, rng.uniform(-0.06, 0.06)))


def luggage(m, rng):
    z = 0.0
    for w, d, h in ((0.82, 0.5, 0.3), (0.68, 0.44, 0.27), (0.52, 0.38, 0.22)):
        turn = (0, 0, rng.uniform(-0.25, 0.25))
        m.box((0, 0, z + h / 2), (w, d, h), [rng.choice(L_CASES)], turn)
        m.box((0, 0, z + h / 2), (0.07, d + 0.02, h + 0.02), L_TIE[2:], turn)
        z += h
    m.box((0.02, 0, z + 0.14), (0.3, 0.24, 0.28), L_SACK, (0, 0, 0.5))


def cinders(m, rng):
    for _ in range(70):
        r = rng.uniform(0, 1) ** 0.7
        t = rng.uniform(0, math.tau)
        s = rng.uniform(0.06, 0.17)
        m.box((math.cos(t) * r * 1.0, math.sin(t) * r * 0.7, 0.012), (s, s * 0.8, 0.024), L_CINDER, (0, 0, rng.uniform(0, math.tau)))


def railscrap(m, rng):
    m.box((0, 0.1, 0.07), (1.5, 0.09, 0.13), L_SHEET[:1], (0, 0, rng.uniform(-0.3, 0.3)))
    m.box((-0.2, -0.3, 0.06), (0.95, 0.09, 0.11), L_SHEET[2:3], (0, 0, rng.uniform(0.2, 0.7)))
    for _ in range(9):
        m.box((rng.uniform(-0.75, 0.75), rng.uniform(-0.5, 0.5), 0.03), (0.2, 0.12, 0.05), L_STEEL, (0, 0, rng.uniform(0, math.tau)))


def coal(m, rng):
    for _ in range(46):
        r = rng.uniform(0, 1) ** 0.6 * 0.5
        t = rng.uniform(0, math.tau)
        s = rng.uniform(0.13, 0.26)
        z = (0.5 - r) * rng.uniform(0.5, 1.15)
        m.box((math.cos(t) * r, math.sin(t) * r, z + s * 0.3), (s, s * 0.85, s * 0.7), L_COAL, (rng.uniform(0, 1), rng.uniform(0, 1), t))


def barrow(m, rng):
    m.box((0, 0.02, 0.48), (0.54, 0.72, 0.28), L_SHEET[:1], (0.12, 0, 0))
    m.box((0, 0.02, 0.64), (0.46, 0.6, 0.14), L_COAL, (0.12, 0, 0))
    m.box((0, -0.44, 0.2), (0.09, 0.38, 0.38), L_STEEL)
    m.box((0, -0.44, 0.2), (0.09, 0.38, 0.38), L_STEEL, (math.pi / 4, 0, 0))
    for side in (-1, 1):
        m.box((side * 0.25, 0.33, 0.42), (0.05, 0.8, 0.05), L_WOOD, (-0.18, 0, 0))
        m.box((side * 0.22, 0.3, 0.17), (0.05, 0.05, 0.34), L_STEEL)


def bottles(m, rng):
    for x, y, c in ((-0.28, 0.05, L_SHEET[0]), (0.0, -0.04, L_SHEET[4]), (0.28, 0.07, L_SHEET[2])):
        m.box((x, y, 0.55), (0.23, 0.23, 1.1), [c])
        m.box((x, y, 0.55), (0.23, 0.23, 1.1), [c], (0, 0, math.pi / 4))
        m.box((x, y, 1.17), (0.1, 0.1, 0.14), L_STEEL)
    m.box((0, 0, 0.72), (0.9, 0.34, 0.05), L_STEEL)


def soot(m, rng):
    for _ in range(60):
        r = rng.uniform(0, 1) ** 0.8
        t = rng.uniform(0, math.tau)
        s = rng.uniform(0.1, 0.3)
        m.box((math.cos(t) * r * 1.05, math.sin(t) * r * 0.8, 0.008 + rng.uniform(0, 0.006)), (s, s * 0.75, 0.014), L_SOOT, (0, 0, rng.uniform(0, math.tau)))


def lumps(m, rng):
    for _ in range(22):
        s = rng.uniform(0.07, 0.19)
        m.box((rng.uniform(-0.75, 0.75), rng.uniform(-0.5, 0.5), s * 0.3), (s, s * 0.8, s * 0.65), L_COAL, (rng.uniform(0, 1), rng.uniform(0, 1), rng.uniform(0, math.tau)))


def ember(m, rng):
    lumps(m, rng)
    for _ in range(9):
        s = rng.uniform(0.06, 0.14)
        m.box((rng.uniform(-0.5, 0.5), rng.uniform(-0.35, 0.35), s * 0.35), (s, s, s * 0.6), (1.0, 0.27, 0.04), (0, 0, rng.uniform(0, math.tau)), glow=True)


def flowerbed(m, rng):
    m.box((0, 0, 0.09), (1.7, 0.55, 0.18), linear([(0.72, 0.70, 0.63)]))
    m.box((0, 0, 0.19), (1.58, 0.43, 0.04), L_TIE[2:])
    flowers = linear([(0.70, 0.10, 0.10), (0.80, 0.55, 0.08), (0.70, 0.10, 0.10), (0.80, 0.55, 0.08)])
    for i in range(7):
        x = -0.66 + i * 0.22
        m.box((x, 0, 0.3), (0.05, 0.05, 0.2), L_GREENS)
        m.box((x, 0, 0.45), (0.17, 0.17, 0.14), [flowers[i % 2]])


def gnome(m, rng):
    m.box((0, 0, 0.17), (0.24, 0.2, 0.34), linear([(0.10, 0.22, 0.48)]))
    m.box((0, 0, 0.43), (0.21, 0.19, 0.19), linear([(0.72, 0.48, 0.37)]))
    m.box((0, -0.1, 0.37), (0.2, 0.06, 0.18), linear([(0.85, 0.84, 0.80)]))
    for i, w in enumerate((0.25, 0.18, 0.11, 0.05)):
        m.box((0, 0, 0.56 + i * 0.09), (w, w * 0.9, 0.1), linear([(0.66, 0.06, 0.04)]))


def flamingo(m, rng):
    pink = linear([(0.86, 0.30, 0.45)])
    m.box((0, 0, 0.28), (0.035, 0.035, 0.56), L_STEEL)
    m.box((0, 0.02, 0.65), (0.17, 0.42, 0.22), pink, (0.15, 0, 0))
    m.box((0, -0.19, 0.89), (0.07, 0.07, 0.42), pink, (0.2, 0, 0))
    m.box((0, -0.27, 1.1), (0.1, 0.19, 0.11), pink)
    m.box((0, -0.4, 1.06), (0.06, 0.12, 0.07), L_COAL[:1], (0.4, 0, 0))


def sprinkler(m, rng):
    m.box((0, 0, 0.05), (0.3, 0.2, 0.1), linear([(0.14, 0.32, 0.16)]))
    m.box((0, 0, 0.16), (0.05, 0.05, 0.15), L_STEEL)
    m.box((0, 0, 0.25), (0.34, 0.05, 0.05), L_STEEL)


def wheelie_bin(m, rng):
    m.box((0, 0, 0.53), (0.5, 0.55, 0.9), linear([(0.55, 0.57, 0.52)]))
    m.box((0, -0.03, 1.02), (0.56, 0.64, 0.08), linear([(0.16, 0.30, 0.34)]))
    for side in (-1, 1):
        m.box((side * 0.28, 0.2, 0.1), (0.07, 0.2, 0.2), L_COAL[:1])


for clutter_name, seed, build in (
    ("clutter_crates", 301, crates), ("clutter_sacks", 302, sacks), ("clutter_barrels", 303, barrels),
    ("clutter_baskets", 304, baskets), ("clutter_pallets", 305, pallets), ("clutter_bench", 306, bench),
    ("clutter_debris", 307, debris), ("clutter_weeds", 308, weeds), ("clutter_drain", 309, drain),
    ("clutter_sign", 310, sign), ("clutter_lantern", 311, lantern),
    ("paving_a", 312, paving), ("paving_b", 313, paving), ("paving_c", 314, paving),
    ("junction_sleepers", 320, sleepers), ("junction_luggage", 321, luggage), ("junction_cinders", 322, cinders),
    ("junction_railscrap", 323, railscrap),
    ("works_coal", 330, coal), ("works_barrow", 331, barrow), ("works_bottles", 332, bottles), ("works_soot", 333, soot),
    ("works_lumps", 334, lumps), ("works_ember", 335, ember),
    ("acres_flowerbed", 340, flowerbed), ("acres_gnome", 341, gnome), ("acres_flamingo", 342, flamingo),
    ("acres_sprinkler", 343, sprinkler), ("acres_bin", 344, wheelie_bin),
):
    clutter(clutter_name, seed, build)
