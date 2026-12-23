"""Builds the grey-box kit for the Dead Tower slice as .glb files (docs/world/tower/pitch.md), plus their manifest.

Run: blender --background --factory-startup --python tools/blender/tower_kit.py -- client/models/drafts/tower

The grey town uses copies of these in client/models/grey/tower (some renamed: wire_shutter is arcade_shutter_closed, and its _spent the open
one; _dark is a shack without its lit windows).

Grey drafts: flat greys in the vertex colours, no textures; a warm emissive material only on what a stage switches on.
Metres, Z up here (glTF export turns it Y up). A piece is modelled in footprint coordinates, x 0..width going east and
y 0..length going north, fronts facing south (-y); on save it is moved so the origin is the middle of the anchor
(south-west) tile. Meshes: `<name>` (below the cut), `<name>_high` (what may be hidden to see past it) and
`*_glow` (lit things, to be shown or hidden by stage). Change a size here and the footprint in the object definition
with it.
"""

import math
import random
import sys
from pathlib import Path

import bmesh
import bpy
from mathutils import Matrix, Vector

OUT = Path(sys.argv[sys.argv.index("--") + 1]).resolve()

# Greys as seen (sRGB); stored linear.
VOID, DARK, MID, BODY, LIGHT, PALE = 0.07, 0.17, 0.27, 0.37, 0.50, 0.66
WARM = (1.0, 0.55, 0.20)
WALL = 10.0  # the top of the ground-floor walls, where the skyline mesh takes over
CUT = 4.0  # where a tall piece splits into `<name>` and `<name>_high`

MANIFEST = []


class Piece:
    def __init__(self, name, width, length, what, group, blocks=True, seed=1):
        self.name, self.width, self.length = name, width, length
        self.what, self.group, self.blocks = what, group, blocks
        self.rng = random.Random(seed)
        self.meshes = {}

    def mesh(self, node):
        if node not in self.meshes:
            bm = bmesh.new()
            bm.loops.layers.float_color.new("Col")
            self.meshes[node] = bm
        return self.meshes[node]

    def paint(self, bm, faces, tone):
        layer = bm.loops.layers.float_color["Col"]
        for face in faces:
            for loop in face.loops:
                loop[layer] = (tone**2.2,) * 3 + (1.0,)

    def box(self, x0, y0, z0, x1, y1, z1, tone=BODY, node="", turn=(0, 0, 0), jitter=0.025):
        bm = self.mesh(node)
        rot = Matrix.Rotation(turn[2], 4, "Z") @ Matrix.Rotation(turn[1], 4, "Y") @ Matrix.Rotation(turn[0], 4, "X")
        centre = ((x0 + x1) / 2, (y0 + y1) / 2, (z0 + z1) / 2)
        made = bmesh.ops.create_cube(
            bm, size=1.0, matrix=Matrix.Translation(centre) @ rot @ Matrix.Diagonal((x1 - x0, y1 - y0, z1 - z0, 1.0))
        )
        self.paint(bm, {f for v in made["verts"] for f in v.link_faces}, tone + self.rng.uniform(-jitter, jitter))

    def tall(self, x0, y0, z0, x1, y1, z1, tone=BODY):
        """A box that is split at the cut height into the low and the high mesh."""
        if z0 < CUT:
            self.box(x0, y0, z0, x1, y1, min(z1, CUT), tone, jitter=0)
        if z1 > CUT:
            self.box(x0, y0, max(z0, CUT), x1, y1, z1, tone, "high", jitter=0)

    def hull(self, low, high, z0, z1, tone=BODY, node=""):
        """A frustum between two rectangles (x0, y0, x1, y1)."""
        bm = self.mesh(node)
        rings = [
            [bm.verts.new((x, y, z)) for x, y in ((r[0], r[1]), (r[2], r[1]), (r[2], r[3]), (r[0], r[3]))]
            for r, z in ((low, z0), (high, z1))
        ]
        faces = [bm.faces.new(list(reversed(rings[0]))), bm.faces.new(rings[1])]
        for i in range(4):
            j = (i + 1) % 4
            faces.append(bm.faces.new((rings[0][i], rings[0][j], rings[1][j], rings[1][i])))
        self.paint(bm, faces, tone)

    def rod(self, a, b, radius, tone=MID, node="", sides=8, top=None):
        """A cylinder, or a cone if `top` differs, from point a to point b."""
        bm = self.mesh(node)
        a, b = Vector(a), Vector(b)
        along = b - a
        turn = Vector((0, 0, 1)).rotation_difference(along.normalized()).to_matrix().to_4x4()
        made = bmesh.ops.create_cone(
            bm, cap_ends=True, segments=sides, radius1=radius, radius2=radius if top is None else top,
            depth=along.length, matrix=Matrix.Translation((a + b) / 2) @ turn,
        )
        self.paint(bm, {f for v in made["verts"] for f in v.link_faces}, tone)

    def save(self):
        for obj in list(bpy.data.objects):
            bpy.data.objects.remove(obj, do_unlink=True)
        for block in (bpy.data.meshes, bpy.data.materials):
            for item in list(block):
                block.remove(item)
        top, triangles, nodes = 0.0, 0, []
        solid = material("grey", glow=False)
        warm = material("warm_glow", glow=True)
        for node in sorted(self.meshes):
            bm = self.meshes[node]
            name = self.name if not node else node if node.endswith("_glow") else f"{self.name}_{node}"
            if node == "glow":
                name = f"{self.name}_glow"
            bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
            for v in bm.verts:
                top = max(top, v.co.z)
                over = max(-v.co.x, v.co.x - self.width, -v.co.y, v.co.y - self.length)
                # The map check's rule: nothing under 5 m may reach more than a quarter tile past its footprint.
                if v.co.z < 5.0 and over > 0.25 + 1e-4:
                    raise SystemExit(f"{name}: reaches {over:.2f} past its footprint at z {v.co.z:.2f}")
                v.co.x -= 0.5
                v.co.y -= 0.5
            triangles += sum(len(f.verts) - 2 for f in bm.faces)
            mesh = bpy.data.meshes.new(name)
            bm.to_mesh(mesh)
            bm.free()
            mesh.materials.append(warm if node.endswith("glow") else solid)
            bpy.context.collection.objects.link(bpy.data.objects.new(name, mesh))
            nodes.append(name)
        OUT.mkdir(parents=True, exist_ok=True)
        bpy.ops.export_scene.gltf(filepath=str(OUT / f"{self.name}.glb"), export_format="GLB", export_yup=True)
        MANIFEST.append((self.group, self.name, self.width, self.length, top, self.blocks, triangles, self.what))


def material(name, glow):
    made = bpy.data.materials.new(name)
    made.use_nodes = True
    nodes = made.node_tree.nodes
    shader = nodes["Principled BSDF"]
    attribute = nodes.new("ShaderNodeVertexColor")
    attribute.layer_name = "Col"
    made.node_tree.links.new(attribute.outputs["Color"], shader.inputs["Base Color"])
    shader.inputs["Roughness"].default_value = 0.92
    if glow:
        # One named colour: Godot's glTF material cannot shine by vertex colour.
        shader.inputs["Emission Color"].default_value = (*(c**2.2 for c in WARM), 1.0)
        shader.inputs["Emission Strength"].default_value = 2.5
    return made


# ---- The tower's ground floor ------------------------------------------------------------------------------------


def wall(name, width, depth, what):
    """Outside face south; 4 m rhythm of piers so any run of segments reads as one facade."""
    p = Piece(name, width, depth, what, "Tower")
    p.tall(0, 0.35, 0, width, depth, WALL - 0.4, MID)
    p.box(0, 0.1, 0, width, 0.35, 0.9, MID, jitter=0)  # plinth
    for x in range(2, width, 4):
        p.tall(x - 0.7, 0.0, 0, x + 0.7, 0.35, WALL - 0.4, BODY)
        p.box(x - 0.85, -0.15, 0, x + 0.85, 0.35, 0.6, MID)
    for x0 in range(0, width, 4):
        # Between the piers, half a window each side of them: dead slits.
        for a, b in ((x0 + 0.25, x0 + 1.05), (x0 + 2.95, x0 + 3.75)):
            p.box(a, 0.28, 5.0, b, 0.4, 6.6, VOID, "high")
            p.box(a, 0.28, 7.3, b, 0.4, 8.7, VOID, "high")
        p.box(x0 + 0.3, 0.28, 1.4, x0 + 1.0, 0.4, 3.0, DARK)
        p.box(x0 + 3.0, 0.28, 1.4, x0 + 3.7, 0.4, 3.0, DARK)
        p.box(x0 + 0.5, depth - 0.02, 0.2, x0 + 3.5, depth + 0.1, 3.0, MID)  # inside face panel
    p.box(0, 0.1, CUT - 0.25, width, 0.36, CUT, PALE, jitter=0)  # string course on the cut line
    p.box(0, 0.05, WALL - 0.4, width, depth, WALL, DARK, "high", jitter=0)  # cornice
    p.save()


def buttress():
    p = Piece("tower_buttress", 10, 10, "Corner buttress; inner corner is north-east. Turns 1/2/3 give SE/NE/NW.", "Tower")
    p.tall(0.25, 0.25, 0, 10, 10, WALL, MID)
    p.box(0, 0, 0, 10, 10, 1.4, MID, jitter=0)
    p.box(0.1, 0.1, CUT - 0.25, 10, 10, CUT, PALE, jitter=0)
    for x in (1.6, 4.6):
        for a, b in (((x, 0.15, 1.8), (x + 1.2, 0.3, 3.2)), ((0.15, x, 1.8), (0.3, x + 1.2, 3.2))):
            p.box(*a, *b, VOID)
    p.box(0.0, 0.0, WALL - 0.4, 10, 10, WALL + 0.2, DARK, "high", jitter=0)
    # The wedge: its outer faces lean back into the tower as it climbs.
    steps = ((WALL, 0.5), (20.0, 2.6), (29.0, 4.6), (38.0, 6.8))
    for (z0, low), (z1, high) in zip(steps, steps[1:]):
        p.hull((low + 0.3, low + 0.3, 10, 10), (high + 0.3, high + 0.3, 9.8, 9.8), z0, z1, MID, "high")
        p.box(low, low, z0, 10 - (z0 - WALL) * 0.02, 10 - (z0 - WALL) * 0.02, z0 + 0.5, DARK, "high", jitter=0)
    # A fin up each outer face, so the corner has a line that catches the light.
    p.hull((0.3, 4.4, 2.0, 5.6), (6.6, 7.9, 7.4, 8.9), WALL, 37.0, BODY, "high")
    p.hull((4.4, 0.3, 5.6, 2.0), (7.9, 6.6, 8.9, 7.4), WALL, 37.0, BODY, "high")
    p.rod((8.6, 8.6, 37.0), (8.6, 8.6, 45.0), 1.0, DARK, "high", sides=4, top=0.02)
    p.save()


def gate():
    p = Piece("tower_gate_pier", 2, 2, "Gate pier; one each side of the 8-tile opening, on the row in front of the wall.", "Tower")
    p.tall(0.15, 0.3, 0, 1.85, 2.0, 12.0, LIGHT)
    p.box(0, 0.1, 0, 2, 2, 1.0, MID, jitter=0)
    p.box(0.55, 0.15, 1.3, 1.45, 0.35, 4.0, DARK)
    for z in (CUT, 8.0):
        p.box(0.0, 0.1, z - 0.2, 2.0, 2.0, z + 0.1, DARK, "high" if z > CUT else "", jitter=0)
    p.hull((0.15, 0.3, 1.85, 2.0), (0.7, 0.9, 1.3, 1.5), 12.0, 15.0, BODY, "high")
    p.save()

    p = Piece("tower_gate_lintel", 8, 4, "Gate head over the opening, everything 5 m and up; place in the wall gap.", "Tower", blocks=False)
    p.box(0, 0.0, 5.6, 8, 4, 7.4, LIGHT, "high", jitter=0)
    p.box(0.25, -0.1, 7.4, 7.75, 4, 8.0, DARK, "high", jitter=0)
    p.box(0, 0.3, 8.0, 8, 4, WALL, BODY, "high", jitter=0)
    p.box(1.0, 0.1, WALL, 7.0, 3.6, 12.2, BODY, "high", jitter=0)
    p.box(2.2, 0.0, 12.2, 5.8, 3.0, 13.8, LIGHT, "high", jitter=0)
    # The great shutter, jammed half up and crooked.
    for i in range(5):
        p.box(0.1, 0.45, 5.0 + i * 0.14, 7.9, 0.7, 5.11 + i * 0.14, DARK if i % 2 else MID, "high", jitter=0)
    # Concord's ring over the door.
    for i in range(12):
        a = i * math.tau / 12
        x, z = 4 + 1.15 * math.cos(a), 10.3 + 1.15 * math.sin(a)
        p.box(x - 0.3, -0.05, z - 0.3, x + 0.3, 0.15, z + 0.3, PALE, "high", jitter=0)
    p.box(3.55, -0.05, 9.85, 4.45, 0.15, 10.75, PALE, "high", jitter=0)
    p.save()


def inner_walls():
    p = Piece("tower_partition", 4, 1, "Inner partition, 4 tiles, for room edges (pump hall, cell room, core).", "Tower interior")
    p.box(0, 0.2, 0, 4, 0.8, 3.0, BODY, jitter=0)
    p.box(0, 0.1, 3.0, 4, 0.9, 3.25, DARK, jitter=0)
    for x in (0.0, 3.75):
        p.box(x, 0.05, 0, x + 0.25, 0.95, 3.0, MID)
    p.box(0.7, 0.14, 1.0, 3.3, 0.22, 2.4, MID)
    p.save()

    p = Piece("tower_core_door", 8, 1, "The sealed core's face: a dead blast door.", "Tower interior")
    p.box(0, 0.2, 0, 8, 1.0, 4.0, BODY, jitter=0)
    p.box(0, 0.1, 4.0, 8, 1.0, 4.5, DARK, jitter=0)
    p.box(1.8, 0.05, 0, 6.2, 0.25, 3.6, MID, jitter=0)
    p.box(3.95, 0.0, 0, 4.05, 0.1, 3.6, VOID, jitter=0)
    for i in range(5):
        p.box(1.9, 0.0, 0.5 + i * 0.65, 6.1, 0.12, 0.62 + i * 0.65, DARK)
    for x in (0.3, 7.0):
        p.box(x, 0.0, 0, x + 0.7, 0.3, 4.0, LIGHT)
    p.save()

    p = Piece("tower_mural", 8, 1, "Atrium mural: the tower with every window lit, in relief.", "Tower interior")
    p.box(0, 0.3, 0, 8, 0.8, 4.2, BODY, jitter=0)
    p.box(0.2, 0.2, 0.6, 7.8, 0.32, 4.0, DARK, jitter=0)
    for half, z0, z1 in ((3.0, 0.7, 1.6), (2.3, 1.6, 2.4), (1.6, 2.4, 3.1), (1.0, 3.1, 3.7)):
        p.box(4 - half, 0.14, z0, 4 + half, 0.22, z1, MID, jitter=0)
        x = 4 - half + 0.2
        while x < 4 + half - 0.3:
            p.box(x, 0.09, z0 + 0.25, x + 0.18, 0.15, z0 + 0.55, PALE, jitter=0)
            x += 0.42
    p.save()


def fountain():
    p = Piece("atrium_fountain", 8, 8, "Dead fountain, the atrium's centre.", "Atrium")
    c = 4.0
    for i in range(16):
        a = i * math.tau / 16
        x, y = c + 3.65 * math.cos(a), c + 3.65 * math.sin(a)
        broken = i in (2, 3, 11)
        height = 0.35 if broken else 0.75
        p.box(x - 0.2, y - 0.75, 0, x + 0.2, y + 0.75, height, LIGHT, turn=(0, 0, a))
        if not broken:
            p.box(x - 0.3, y - 0.76, 0.75, x + 0.3, y + 0.76, 0.9, PALE, turn=(0, 0, a))
    p.rod((c, c, 0), (c, c, 0.15), 3.5, DARK, sides=16)
    p.rod((c, c, 0.15), (c, c, 0.9), 1.5, MID)
    p.rod((c, c, 0.9), (c, c, 1.2), 2.1, LIGHT, top=2.3)
    p.rod((c, c, 1.2), (c, c, 2.6), 0.55, MID)
    p.rod((c, c, 2.6), (c, c, 2.85), 1.0, LIGHT, top=1.15)
    p.rod((c, c, 2.85), (c, c, 4.6), 0.28, BODY, top=0.08)
    for i in range(4):
        a = i * math.tau / 4 + 0.4
        dx, dy = math.cos(a), math.sin(a)
        p.rod((c + dx * 1.9, c + dy * 1.9, 1.2), (c + dx * 2.3, c + dy * 2.3, 1.75), 0.09, DARK)
    for _ in range(14):
        a, r, s = p.rng.uniform(0, math.tau), p.rng.uniform(1.8, 3.2), p.rng.uniform(0.15, 0.45)
        x, y = c + r * math.cos(a), c + r * math.sin(a)
        p.box(x - s, y - s / 2, 0.15, x + s, y + s / 2, 0.15 + s * 0.5, BODY, turn=(0, 0, a))
    p.save()


def cart():
    p = Piece("delivery_cart", 3, 2, "Crashed delivery cart (steel), spilled parcels.", "Atrium")
    tip = (0.0, 0.16, 0.0)
    p.box(0.35, 0.35, 0.55, 2.35, 1.55, 1.65, LIGHT, turn=tip)
    p.box(0.45, 0.32, 0.85, 1.6, 0.4, 1.4, DARK, turn=tip)
    p.box(2.2, 0.45, 0.45, 2.9, 1.45, 1.05, BODY, turn=tip)  # nose
    p.box(2.55, 0.5, 0.95, 2.93, 1.4, 1.05, VOID, turn=tip)
    for x, z in ((0.75, 0.42), (2.35, 0.3)):
        for y in (0.3, 1.6):
            p.rod((x, y - 0.14, z), (x, y + 0.14, z), 0.32, VOID, sides=10)
    p.box(0.0, 0.5, 0.0, 0.5, 1.0, 0.45, MID, turn=(0, 0, 0.3))
    p.box(0.1, 1.3, 0.0, 0.5, 1.7, 0.35, BODY, turn=(0, 0, -0.5))
    p.box(1.3, 0.02, 0.0, 1.75, 0.35, 0.3, MID, turn=(0, 0, 0.7))
    p.box(0.3, 0.6, 1.7, 1.2, 1.3, 1.8, MID, turn=(0.0, 0.5, 0.4))  # the burst hatch
    p.save()


def shutters():
    for opened in (False, True):
        name = "arcade_shutter_open" if opened else "arcade_shutter_closed"
        what = "Shop bay after stripping: shutter up, wire gone." if opened else "Shop bay, shutter down, wire in its conduit. Front south; turn 3 faces west."
        p = Piece(name, 3, 4, what, "Arcade", seed=5)
        for x in (0.0, 2.72):
            p.box(x, 0.05, 0, x + 0.28, 4, 3.6, LIGHT)
        p.box(0.28, 3.7, 0, 2.72, 4, 3.6, DARK, jitter=0)
        p.box(0, 0.25, 3.6, 3, 4, 3.85, MID, jitter=0)
        p.box(0, -0.05, 2.75, 3, 0.45, 3.35, BODY, jitter=0)  # roller box
        p.box(0.35, -0.12, 3.4, 2.65, 0.1, 3.95, PALE, jitter=0)  # fascia sign
        p.box(0.55, -0.15, 3.58, 2.45, -0.1, 3.76, DARK, jitter=0)
        if not opened:
            for i in range(11):
                z = i * 0.25
                p.box(0.28, 0.18 if i % 2 else 0.24, z, 2.72, 0.36, z + 0.26, BODY if i % 2 else MID, jitter=0)
            p.box(1.0, 0.13, 1.45, 2.0, 0.19, 1.95, PALE, jitter=0)  # the closing-early card
            p.box(1.35, 0.12, 0.08, 1.65, 0.2, 0.2, VOID, jitter=0)
            # Wire: a junction box and fat loops on the right jamb, the thing to strip.
            p.box(2.55, -0.14, 1.7, 3.02, 0.06, 2.3, DARK)
            for k, x in enumerate((2.68, 2.82, 2.96)):
                p.rod((x, -0.08, 0.2 + k * 0.15), (x - 0.05, -0.1, 1.75), 0.05, PALE, sides=5)
                p.rod((x, -0.1, 2.25), (x - 0.3, -0.12, 2.8), 0.05, PALE, sides=5)
        else:
            for i in range(3):
                p.box(0.28, 0.2, 2.45 + i * 0.1, 2.72, 0.35, 2.54 + i * 0.1, MID, turn=(0, 0.05, 0), jitter=0)
            p.box(0.5, 1.4, 0, 2.5, 1.95, 1.05, BODY)  # counter
            for z in (1.5, 2.2):
                p.box(0.4, 3.35, z, 2.6, 3.7, z + 0.08, MID)
            p.box(0.6, 3.4, 1.58, 0.95, 3.65, 1.9, BODY)
            p.box(2.55, -0.1, 1.7, 3.0, 0.06, 2.3, VOID)  # the box, gutted
            for x, z in ((2.66, 1.7), (2.84, 1.66), (2.9, 2.34)):
                p.rod((x, -0.08, z), (x + 0.06, -0.14, z - 0.2), 0.03, PALE, sides=4)
            p.box(0.5, 0.3, 0, 1.6, 0.9, 0.08, MID, turn=(0, 0, 0.3))  # a slat on the floor
        p.save()


def pumps():
    p = Piece("pump_unit", 4, 3, "Pump set: two drums, motor housing, riser.", "Pump hall")
    p.box(0.1, 0.2, 0, 3.9, 2.8, 0.25, DARK, jitter=0)
    for y in (0.85, 2.15):
        p.rod((0.45, y, 0.95), (2.6, y, 0.95), 0.6, BODY, sides=12)
        for x in (0.55, 1.5, 2.45):
            p.rod((x - 0.07, y, 0.95), (x + 0.07, y, 0.95), 0.68, LIGHT, sides=12)
        p.box(0.7, y - 0.35, 0.25, 0.95, y + 0.35, 0.5, MID)
        p.box(2.1, y - 0.35, 0.25, 2.35, y + 0.35, 0.5, MID)
        p.box(2.75, y - 0.45, 0.25, 3.6, y + 0.45, 1.3, MID)  # motor
        for i in range(4):
            p.box(2.85 + i * 0.19, y - 0.5, 0.4, 2.93 + i * 0.19, y + 0.5, 1.4, DARK)
    p.rod((0.35, 0.85, 0.95), (0.35, 2.15, 0.95), 0.22, LIGHT)
    p.rod((0.35, 1.5, 0.95), (0.35, 1.5, 3.4), 0.22, LIGHT)
    p.rod((0.35, 1.5, 3.3), (0.35, 3.0, 3.3), 0.22, LIGHT)
    p.rod((1.5, 1.5, 1.7), (1.5, 1.5, 2.1), 0.07, DARK)
    p.rod((1.5, 1.45, 2.1), (1.5, 1.55, 2.1), 0.4, PALE, sides=10)  # hand wheel
    p.save()

    p = Piece("pump_pipes", 4, 1, "Pipe run on trestles; tiles end to end.", "Pump hall")
    p.rod((0, 0.35, 1.25), (4, 0.35, 1.25), 0.22, LIGHT)
    p.rod((0, 0.75, 0.75), (4, 0.75, 0.75), 0.16, BODY)
    for x in (0.5, 2.5):
        p.box(x, 0.1, 0, x + 0.18, 0.95, 0.6, DARK)
        p.box(x, 0.1, 0.6, x + 0.18, 0.22, 1.05, DARK)
        p.rod((x + 0.6, 0.35, 1.25), (x + 0.8, 0.35, 1.25), 0.3, MID)
    p.save()

    p = Piece("pump_log_desk", 2, 1, "Control desk with the maintenance log.", "Pump hall")
    p.box(0.1, 0.25, 0, 0.35, 0.85, 0.8, DARK)
    p.box(1.65, 0.25, 0, 1.9, 0.85, 0.8, DARK)
    p.box(0.0, 0.1, 0.8, 2.0, 0.95, 0.92, MID)
    p.box(0.15, 0.7, 0.92, 1.85, 0.95, 1.7, BODY)
    for i in range(4):
        p.rod((0.45 + i * 0.37, 0.66, 1.4), (0.45 + i * 0.37, 0.72, 1.4), 0.13, PALE, sides=10)
    p.box(0.65, 0.2, 0.92, 1.1, 0.55, 0.98, PALE, turn=(0, 0, 0.25))  # the log
    p.save()


def cells():
    for empty in (False, True):
        name = "cell_rack_empty" if empty else "cell_rack"
        what = "Cell rack, stripped." if empty else "Cell rack with spent cells; amber lamps (glow node)."
        p = Piece(name, 3, 1, what, "Cell room", seed=9)
        for x in (0.02, 1.45, 2.86):
            p.box(x, 0.15, 0, x + 0.12, 0.9, 2.4, DARK)
        p.box(0, 0.8, 0.2, 3, 0.9, 2.3, MID, jitter=0)
        for level, z in enumerate((0.3, 1.0, 1.7)):
            p.box(0.05, 0.15, z - 0.08, 2.95, 0.85, z, DARK)
            for i in range(6):
                x = 0.2 + i * 0.45 + (0.08 if i > 2 else 0)
                if empty and (i + level) % 5:
                    p.box(x + 0.05, 0.7, z + 0.1, x + 0.25, 0.8, z + 0.16, VOID)
                    continue
                p.box(x, 0.2, z, x + 0.33, 0.7, z + 0.45, LIGHT)
                p.box(x + 0.08, 0.3, z + 0.45, x + 0.25, 0.55, z + 0.52, PALE)
                if not empty and (i + 2 * level) % 3 == 0:
                    p.box(x + 0.11, 0.16, z + 0.28, x + 0.22, 0.2, z + 0.37, PALE, "glow")
        p.save()

    p = Piece("cell_junction", 1, 1, "Cable trunk and breaker post for the cell room.", "Cell room")
    p.box(0.15, 0.35, 0, 0.85, 0.85, 1.6, BODY)
    p.box(0.25, 0.3, 0.8, 0.75, 0.37, 1.45, DARK)
    p.rod((0.3, 0.6, 1.6), (0.3, 0.75, 2.8), 0.07, DARK, sides=5)
    p.rod((0.7, 0.6, 1.6), (0.6, 0.75, 2.8), 0.07, DARK, sides=5)
    p.box(0.42, 0.28, 1.25, 0.58, 0.31, 1.38, PALE, "glow")
    p.save()

    for empty in (False, True):
        name = "med_cabinet_empty" if empty else "med_cabinet"
        what = "Pharmacy cabinet, emptied." if empty else "Pharmacy cabinet with med cases."
        p = Piece(name, 2, 1, what, "Pharmacy")
        p.box(0.05, 0.75, 0, 1.95, 0.9, 2.1, MID, jitter=0)
        for x in (0.05, 0.95, 1.85):
            p.box(x, 0.3, 0, x + 0.1, 0.9, 2.1, LIGHT)
        for z in (0.2, 0.85, 1.5, 2.1):
            p.box(0.05, 0.3, z - 0.07, 1.95, 0.85, z, LIGHT)
        if empty:
            p.box(0.05, 0.05, 0.1, 0.95, 0.12, 1.5, BODY, turn=(0.0, 0.25, 0.0))  # a door hanging
        else:
            for x in (0.22, 0.56, 1.12, 1.46):
                for z in (0.2, 0.85, 1.5):
                    p.box(x, 0.38, z, x + 0.3, 0.7, z + 0.36, PALE)
                    p.box(x + 0.12, 0.36, z + 0.08, x + 0.18, 0.39, z + 0.28, DARK)
                    p.box(x + 0.07, 0.36, z + 0.15, x + 0.23, 0.39, z + 0.21, DARK)
        p.save()


# ---- The town ----------------------------------------------------------------------------------------------------


def shack(name, width, length, what, seed):
    p = Piece(name, width, length, what, "Town", seed=seed)
    rng = p.rng
    x0, x1, y0, y1 = 0.25, width - 0.25, 0.9, length - 0.25
    front, back = 2.9, 2.4
    p.box(x0 + 0.1, y0 + 0.1, 0, x1 - 0.1, y1 - 0.1, back, MID, jitter=0)
    # Patchwork sheets, every one its own width, height and grey.
    for y in (y0, y1 - 0.1):
        x = x0
        while x < x1 - 0.05:
            run = min(rng.uniform(0.7, 1.3), x1 - x)
            tall = (front if y == y0 else back) + rng.uniform(-0.08, 0.12)
            p.box(x, y, 0, x + run - 0.04, y + 0.1, tall, rng.choice((MID, BODY, LIGHT)))
            x += run
    for x in (x0, x1 - 0.1):
        y = y0
        while y < y1 - 0.05:
            run = min(rng.uniform(0.7, 1.3), y1 - y)
            p.box(x, y, 0, x + 0.1, y + run - 0.04, back + rng.uniform(-0.1, 0.1), rng.choice((MID, BODY, LIGHT)))
            y += run
    # Mono-pitch roof in strips, falling to the back, weighted with tyres and blocks.
    pitch = math.atan2(front - back + 0.1, y1 - y0)
    strips = round(width / 0.9)
    mid_y, mid_z = (y0 + y1) / 2, (front + back) / 2 + 0.18
    half = (y1 - y0) / 2 / math.cos(pitch) + 0.22
    for i in range(strips):
        a = i * width / strips
        lift = 0.05 * (i % 2)
        p.box(a, mid_y - half, mid_z + lift, a + width / strips + 0.03, mid_y + half, mid_z + 0.09 + lift,
              DARK if i % 3 else MID, turn=(-pitch, 0, 0))
    for _ in range(3):
        x, y = rng.uniform(0.8, width - 1.2), rng.uniform(y0 + 0.5, y1 - 0.8)
        z = mid_z - (y - mid_y) * math.tan(pitch) + 0.1
        p.rod((x, y, z), (x, y, z + 0.22), 0.38, VOID, sides=10)
    p.box(width - 1.4, y1 - 1.2, back, width - 1.1, y1 - 0.9, front + 1.1, DARK)  # stovepipe
    p.box(width - 1.5, y1 - 1.3, front + 1.1, width - 1.0, y1 - 0.8, front + 1.25, DARK)
    # Door, awning, windows. The panes are separate glow meshes: dark while the town is.
    door = width * 0.36
    p.box(door - 0.55, y0 - 0.06, 0, door + 0.55, y0 + 0.02, 2.2, VOID, jitter=0)
    p.box(door - 1.1, 0.05, 2.45, door + 1.1, y0, 2.55, LIGHT, turn=(0.22, 0, 0))
    for x in (door - 1.0, door + 1.0):
        p.box(x - 0.05, 0.1, 0, x + 0.05, 0.2, 2.35, DARK)
    for x in (width * 0.72, width * 0.14):
        if x - 0.5 < x0 + 0.1:
            continue
        p.box(x - 0.6, y0 - 0.08, 1.05, x + 0.6, y0 + 0.01, 2.05, DARK, jitter=0)
        p.box(x - 0.48, y0 - 0.1, 1.15, x + 0.48, y0 - 0.07, 1.95, VOID, jitter=0)
        p.box(x - 0.46, y0 - 0.12, 1.17, x + 0.46, y0 - 0.11, 1.93, PALE, "glow", jitter=0)
        p.box(x - 0.03, y0 - 0.14, 1.15, x + 0.03, y0 - 0.12, 1.95, DARK, jitter=0)
    p.save()


def shelter():
    p = Piece("town_shelter", 6, 4, "Open work shelter for the bench and bank crate; walk under it.", "Town", blocks=False, seed=4)
    for x, y, h in ((0.1, 0.15, 3.0), (5.75, 0.15, 3.0), (0.1, 3.7, 2.55), (5.75, 3.7, 2.55)):
        p.box(x, y, 0, x + 0.15, y + 0.15, h, DARK)
    for i in range(7):
        a = i * 6 / 7
        p.box(a, -0.05, 2.78 + 0.05 * (i % 2), a + 0.9, 4.05, 2.86 + 0.05 * (i % 2), MID if i % 2 else BODY, turn=(-0.11, 0, 0))
    p.save()


def barrel_fire():
    p = Piece("barrel_fire", 1, 1, "Barrel fire; flames are the glow mesh.", "Town")
    p.rod((0.5, 0.5, 0), (0.5, 0.5, 1.0), 0.36, MID, sides=12)
    for z in (0.25, 0.7, 0.98):
        p.rod((0.5, 0.5, z), (0.5, 0.5, z + 0.06), 0.39, DARK, sides=12)
    p.rod((0.5, 0.5, 1.0), (0.5, 0.5, 1.045), 0.3, VOID, sides=12)
    for i in range(6):
        a = i * math.tau / 6
        x, y = 0.5 + 0.2 * math.cos(a), 0.5 + 0.2 * math.sin(a)
        p.rod((x, y, 0.95), (x + 0.04 * math.sin(3 * a), y, 1.3 + 0.2 * (i % 3)), 0.11, PALE, "glow", sides=5, top=0.0)
    p.rod((0.5, 0.5, 0.95), (0.5, 0.5, 1.8), 0.17, PALE, "glow", sides=6, top=0.0)
    p.rod((0.15, 0.4, 1.02), (0.9, 0.62, 1.12), 0.06, DARK, sides=5)
    p.save()


def build_board():
    p = Piece("build_board", 3, 1, "The build board: one card per project line, a lamp mark above each.", "Town", seed=7)
    for x in (0.1, 2.75):
        p.box(x, 0.4, 0, x + 0.15, 0.6, 2.6, DARK)
    p.box(0.15, 0.42, 0.85, 2.85, 0.56, 2.35, MID, jitter=0)
    p.box(-0.02, 0.15, 2.55, 3.02, 0.8, 2.68, DARK, turn=(0.2, 0, 0))
    for i in range(4):
        x = 0.3 + i * 0.64
        p.box(x, 0.37, 1.0, x + 0.5, 0.42, 1.95, PALE)
        for k in range(4):
            p.box(x + 0.07, 0.35, 1.72 - k * 0.19, x + p.rng.uniform(0.25, 0.43), 0.38, 1.78 - k * 0.19, DARK)
        p.box(x + 0.17, 0.35, 2.08, x + 0.33, 0.42, 2.24, VOID)
    p.save()


def lamps():
    for lit in (False, True):
        name = "lamp_lit" if lit else "lamp_dark"
        what = "Street and gate lamp, lit." if lit else "Street and gate lamp, dead: pane smashed, head drooping."
        p = Piece(name, 1, 1, what, "Town")
        p.box(0.28, 0.28, 0, 0.72, 0.72, 0.4, MID)
        p.rod((0.5, 0.5, 0.4), (0.5, 0.5, 4.3), 0.09, DARK, sides=6)
        p.rod((0.5, 0.5, 3.6), (0.5, 0.15, 4.0), 0.04, DARK, sides=4)
        droop = 0.0 if lit else 0.45
        turn = (0.0, droop, 0.0)
        p.hull((0.34, 0.34, 0.66, 0.66), (0.2, 0.2, 0.8, 0.8), 4.3, 4.45, DARK)
        for x, y in ((0.24, 0.24), (0.7, 0.24), (0.24, 0.7), (0.7, 0.7)):
            p.box(x, y, 4.45, x + 0.06, y + 0.06, 5.0, DARK)
        p.box(0.14, 0.14, 5.0, 0.86, 0.86, 5.12, MID, turn=turn)
        if lit:
            p.box(0.29, 0.29, 4.46, 0.71, 0.71, 4.99, PALE, "glow", jitter=0)
        else:
            p.box(0.42, 0.42, 4.46, 0.58, 0.58, 4.62, VOID)
        p.save()


def water_tank():
    for full in (False, True):
        name = "water_tank" if full else "water_tank_stand"
        what = "Water tank, standing and piped (Water project)." if full else "Bare tank stand, before the pipes."
        p = Piece(name, 5, 5, what, "Town")
        for x in (0.8, 4.0):
            for y in (0.8, 4.0):
                p.box(x, y, 0, x + 0.2, y + 0.2, 3.2, DARK)
        for y in (0.82, 4.02):
            p.rod((0.9, y, 0.2), (4.1, y, 3.0), 0.06, DARK, sides=4)
            p.rod((4.1, y, 0.2), (0.9, y, 3.0), 0.06, DARK, sides=4)
        p.box(0.5, 0.5, 3.2, 4.5, 4.5, 3.4, MID, jitter=0)
        if full:
            p.rod((2.5, 2.5, 3.4), (2.5, 2.5, 6.0), 1.85, BODY, sides=12)
            for z in (3.6, 4.6, 5.6):
                p.rod((2.5, 2.5, z), (2.5, 2.5, z + 0.12), 1.92, DARK, sides=12)
            p.rod((2.5, 2.5, 6.0), (2.5, 2.5, 6.9), 2.0, MID, sides=12, top=0.15)
            p.rod((2.5, 0.55, 3.4), (2.5, 0.55, 0.9), 0.12, LIGHT)
            p.rod((2.5, 0.55, 0.9), (2.5, 0.1, 0.9), 0.12, LIGHT)
            p.box(1.9, 0.0, 0, 3.1, 0.7, 0.45, MID)
        else:
            p.rod((1.0, 0.3, 0.12), (3.8, 0.45, 0.12), 0.12, LIGHT)
            p.rod((2.5, 2.3, 3.4), (2.5, 2.3, 3.9), 0.12, LIGHT)
        p.save()


def stall():
    p = Piece("sutter_stall", 4, 3, "Sutter's kitchen stall: counter, pot, sagging awning, a lantern (glow).", "Town", seed=8)
    for x, y, h in ((0.1, 0.2, 2.5), (3.75, 0.2, 2.5), (0.1, 2.7, 2.9), (3.75, 2.7, 2.9)):
        p.box(x, y, 0, x + 0.14, y + 0.14, h, DARK)
    for i in range(8):
        a = i * 0.5
        sag = 0.14 * math.sin(math.pi * (i + 0.5) / 8)
        p.box(a, -0.05, 2.66 - sag, a + 0.52, 3.05, 2.74 - sag, LIGHT if i % 2 else MID, turn=(0.14, 0, 0))
    p.box(0.25, 0.3, 0, 3.75, 0.95, 0.9, MID)
    p.box(0.15, 0.2, 0.9, 3.85, 1.05, 1.02, LIGHT)
    p.rod((0.9, 0.62, 1.02), (0.9, 0.62, 1.42), 0.3, DARK, sides=12)
    p.rod((0.9, 0.62, 1.42), (0.9, 0.62, 1.52), 0.33, MID, sides=12, top=0.1)
    for i in range(5):
        x = 1.6 + i * 0.4
        p.rod((x, 0.6, 1.02), (x, 0.6, 1.14), 0.13, PALE, top=0.17)
    p.box(2.7, 2.1, 0, 3.6, 2.8, 0.8, BODY)
    p.box(0.4, 2.0, 0, 1.3, 2.7, 1.3, DARK)  # stove
    p.rod((0.85, 2.35, 1.3), (0.85, 2.35, 3.5), 0.12, DARK)
    p.box(2.0, 0.28, 1.95, 2.24, 0.52, 2.28, PALE, "glow")
    p.box(2.1, 0.38, 2.28, 2.14, 0.42, 2.5, DARK)
    p.save()


def fence():
    p = Piece("town_fence", 3, 1, "Town edge: posts, sheet and wire.", "Town", seed=12)
    for x in (0.0, 1.45, 2.86):
        p.box(x, 0.4, 0, x + 0.14, 0.56, 1.7 + p.rng.uniform(0, 0.25), DARK)
    for z in (0.55, 1.25):
        p.box(0, 0.45, z, 3, 0.5, z + 0.06, MID)
    x = 0.1
    while x < 2.6:
        run = p.rng.uniform(0.35, 0.8)
        if p.rng.random() < 0.6:
            p.box(x, 0.5, 0, min(x + run, 2.9), 0.56, p.rng.uniform(0.7, 1.35), p.rng.choice((MID, BODY, LIGHT)),
                  turn=(0, p.rng.uniform(-0.05, 0.05), 0))
        x += run + 0.08
    p.save()


# ---- The tower above the walls ------------------------------------------------------------------------------------

# Half width, half depth, top. Heights are skyline.png at 5 px a metre. The first tier stands back from the wall faces
# (x 4..72) so the buttresses stand clear of it; its corner is on the buttress's diagonal.
TIERS = ((30.0, 20.0, 28.0), (25.5, 17.0, 50.0), (20.5, 14.0, 69.0), (15.5, 11.0, 86.0), (10.5, 7.5, 99.0))
# Window bands, bottom up: the foot of the lower of its two rows and the tier it is on.
BANDS = ((12.0, 0), (20.5, 0), (37.0, 1), (57.0, 2), (75.0, 3), (90.0, 4))


def skyline():
    p = Piece("tower_skyline", 76, 56, "Everything of the tower above the walls; see the node list below.", "Backdrop", blocks=False, seed=2)
    cx, cy = 38.0, 28.0
    # For a view from where the wall pieces are not drawn; hide it when they are.
    p.box(cx - 33.4, cy - 25.4, 0, cx + 33.4, cy + 25.4, WALL, DARK, "base", jitter=0)
    p.box(cx - 33.0, cy - 24.0, WALL - 0.5, cx + 33.0, cy + 24.0, WALL, VOID + 0.05, jitter=0)  # roof of the ground floor
    z = WALL
    for i, (hw, hd, top) in enumerate(TIERS):
        p.box(cx - hw, cy - hd, z, cx + hw, cy + hd, top, DARK + 0.015 * i, jitter=0)
        p.box(cx - hw - 0.6, cy - hd - 0.6, top - 1.1, cx + hw + 0.6, cy + hd + 0.6, top, MID, jitter=0)
        # Ribs: a mirrored vertical rhythm on all four faces, which keeps the mass from reading as stacked crates.
        x = 5.0
        while x < hw - 2:
            for s in (-1, 1):
                for face in (-1, 1):
                    p.box(cx + s * x - 0.45, cy + face * hd - 0.45, z, cx + s * x + 0.45, cy + face * hd + 0.45, top - 1.1, MID, jitter=0)
            x += 5.0
        for s in (-1, 1):
            for face in (-1, 1):  # corner piers, proud of the tier and rising past it
                p.box(cx + s * hw - 1.4, cy + face * hd - 1.4, z, cx + s * hw + 1.4, cy + face * hd + 1.4, top + 2.2, DARK, jitter=0)
        z = top
    top = TIERS[-1][2]
    for s in (-1, 1):
        p.hull((cx + s * 5.5 - 1.8, cy - 1.8, cx + s * 5.5 + 1.8, cy + 1.8), (cx + s * 5.5 - 0.1, cy - 0.1, cx + s * 5.5 + 0.1, cy + 0.1),
               top, 114.0, DARK)
    p.rod((cx, cy, top), (cx, cy, 109.0), 0.55, MID, sides=6)

    # The lift track up the middle of the south face, stepping back tier by tier.
    z = WALL
    for hw, hd, high in TIERS:
        for s in (-1, 1):
            p.box(cx + s * 1.3 - 0.3, cy - hd - 1.0, z, cx + s * 1.3 + 0.3, cy - hd, high, LIGHT, "lift_track", jitter=0)
        rung = z + 1.5
        while rung < high - 0.5:
            p.box(cx - 1.3, cy - hd - 0.7, rung, cx + 1.3, cy - hd - 0.4, rung + 0.25, MID, "lift_track", jitter=0)
            rung += 6.0
        z = high

    # Windows: dead recesses always, and a lit pane over each as its band's own mesh.
    for band, (z, tier) in enumerate(BANDS, start=1):
        hw, hd, _ = TIERS[tier]
        node = f"windows_{band}_glow"
        for half, place in (
            (hw, lambda a, out: (cx + a, cy - hd - out, True)),
            (hw, lambda a, out: (cx + a, cy + hd + out, True)),
            (hd, lambda a, out: (cx - hw - out, cy + a, False)),
            (hd, lambda a, out: (cx + hw + out, cy + a, False)),
        ):
            # Two windows between each pair of ribs, mirrored about the centre of the face.
            columns = []
            bay = 0.0
            while bay < half - 2:
                columns += [c for c in (bay + 1.6, bay + 3.5) if c + 0.6 < half - 1.6]
                bay += 5.0
            for row in (0.0, 4.0):
                for column in columns:
                    dead = p.rng.random() < 0.14
                    for s in (-1, 1):
                        for out, thick, tone, mesh in ((0.0, 0.12, VOID, ""), (0.14, 0.05, PALE, node)):
                            if mesh and dead:
                                continue
                            x, y, faces_y = place(s * column, out)
                            wide, deep = (0.6, thick) if faces_y else (thick, 0.6)
                            p.box(x - wide, y - deep, z + row, x + wide, y + deep, z + row + 2.5, tone, mesh, jitter=0)

    hw, hd, _ = TIERS[2]
    p.box(cx - 1.6, cy - hd - 2.2, 62.0, cx + 1.6, cy - hd - 0.9, 67.0, BODY, "lift_track", jitter=0)
    p.box(cx - 1.1, cy - hd - 2.35, 63.0, cx + 1.1, cy - hd - 2.2, 66.0, PALE, "lift_car_glow", jitter=0)
    p.rod((cx, cy, 109.0), (cx, cy, 112.0), 1.4, PALE, "beacon_glow", sides=8, top=1.4)
    p.save()


def manifest():
    lines = [
        "# Dead Tower grey-box kit",
        "",
        "Generated by `tools/blender/tower_kit.py` (do not edit; the command is in its docstring). Design:",
        "`docs/world/tower/pitch.md`. Grey drafts, not placed in `content/`.",
        "",
        "## Placing",
        "- Footprint is width (east) x length (north), unturned, fronts facing south. The origin is the middle of the anchor",
        "  (south-west) tile. Turns are counter-clockwise: turn 1 faces east, turn 3 faces west. A turned w x l piece",
        "  anchored at (x, y) covers: turn 1, x-l+1..x by y..y+w-1; turn 2, x-w+1..x by y-l+1..y; turn 3, x..x+l-1 by",
        "  y-w+1..y.",
        "- Meshes: `<name>` stays; `<name>_high` is what to hide or cut when it stands between camera and player; `*_glow`",
        "  is lit state (show or hide by flag). Dark/lit and full/empty pairs share a footprint.",
        "- Tower, with its south-west tile at (X, Y), 76 x 56 (east = X+75, north = Y+55):",
        "  - `tower_buttress`: (X, Y); turn 1 at (X+75, Y); turn 2 at (X+75, Y+55); turn 3 at (X, Y+55).",
        "  - South wall (4 deep, rows Y+2..Y+5): three `tower_wall_8` from X+10, three from X+42. Gap X+34..X+41:",
        "    `tower_gate_lintel` at (X+34, Y+2); `tower_gate_pier` at (X+32, Y) and (X+42, Y).",
        "  - North wall: seven `tower_wall_8`, turn 2, anchors (X+17+8i, Y+53).",
        "  - East wall (6 deep, rows Y+10..Y+45): four `tower_wall_8x6` turn 1 at (X+71, Y+10+8i), one `tower_wall_4x6`",
        "    turn 1 at (X+71, Y+42). West wall: turn 3 at (X+4, Y+17+8i) and (X+4, Y+45).",
        "  - `tower_skyline`: (X, Y), turn 0, not blocking.",
        "- `tower_skyline` meshes: `tower_skyline` (mass and dead windows), `tower_skyline_base` (0 to 10 m stand-in: hide it",
        "  where the walls are placed), `tower_skyline_lift_track`, `windows_1_glow` .. `windows_6_glow` (bands bottom up,",
        "  at about " + ", ".join(f"{z:g}" for z, _ in BANDS) + " m), `lift_car_glow`, `beacon_glow`.",
        "  Hide all of it while the player is inside.",
        "- Already in the game, so not rebuilt here: cot, workbench, crate, covered car, scrap heap, cable spool, laundry line.",
        "",
        "## Pieces",
        "Height is the top of the model in metres. \"no\" under blocks means `blocks_walk = false`.",
        "",
        "| Name | Footprint w x l | Height | Blocks | Tris | What it is |",
        "|---|---|---|---|---|---|",
    ]
    group = None
    for found, name, width, length, height, blocks, triangles, what in MANIFEST:
        if found != group:
            group = found
            lines.append(f"| **{group}** | | | | | |")
        lines.append(f"| `{name}` | {width} x {length} | {height:.1f} | {'yes' if blocks else 'no'} | {triangles} | {what} |")
    (OUT / "README.md").write_text("\n".join(lines) + "\n", encoding="utf-8", newline="\n")


wall("tower_wall_8", 8, 4, "Outer wall, south and north sides.")
wall("tower_wall_4", 4, 4, "Outer wall, half segment.")
wall("tower_wall_8x6", 8, 6, "Outer wall, east and west sides (turn 1 or 3).")
wall("tower_wall_4x6", 4, 6, "Outer wall, east and west, half segment.")
buttress()
gate()
inner_walls()
fountain()
cart()
shutters()
pumps()
cells()
shack("shack_large", 8, 6, "Shack for Reeve or the store; window panes are glow.", 21)
shack("shack_small", 6, 5, "Shack with the cot; window panes are glow.", 33)
shelter()
barrel_fire()
build_board()
lamps()
water_tank()
stall()
fence()
skyline()
manifest()
print("TOWER_KIT_OK", len(MANIFEST), "pieces")
