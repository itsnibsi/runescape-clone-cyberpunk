"""Builds the drafts for the Line and its cargo as .glb files, to be judged on the workbench.

Run: blender --background --python tools/blender/line_kit.py -- client/models/drafts/line
(or save this file with the workbench open: it runs it.)

A model stays in one plain grey until its shape is approved; after that its colour is baked into vertex colours, as in
town_kit.py. Metres, Z up here, facing -Y.
The origin is the middle of the anchor (south-west) tile; a bigger footprint runs east (+x) and north (+y here).
"""

import math
import random
import sys
from pathlib import Path

import bmesh
import bpy
from mathutils import Matrix, Vector

OUT = Path(sys.argv[sys.argv.index("--") + 1]).resolve()


def box(bm, centre, size, turn=(0, 0, 0)):
    rot = Matrix.Rotation(turn[2], 4, "Z") @ Matrix.Rotation(turn[1], 4, "Y") @ Matrix.Rotation(turn[0], 4, "X")
    bmesh.ops.create_cube(bm, size=1.0, matrix=Matrix.Translation(centre) @ rot @ Matrix.Diagonal((*size, 1.0)))


def extrude_x(bm, profile, x0, x1):
    """A closed (y, z) outline, run straight from x0 to x1."""
    ends = [[bm.verts.new((x, y, z)) for y, z in profile] for x in (x0, x1)]
    n = len(profile)
    for i in range(n):
        bm.faces.new((ends[0][i], ends[0][(i + 1) % n], ends[1][(i + 1) % n], ends[1][i]))
    bm.faces.new(ends[0])
    bm.faces.new(list(reversed(ends[1])))


def save(bm, name):
    for obj in list(bpy.data.objects):
        bpy.data.objects.remove(obj, do_unlink=True)
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    mesh = bpy.data.meshes.new(name)
    bm.to_mesh(mesh)
    bm.free()
    material = bpy.data.materials.new(name)
    material.use_nodes = True
    shader = material.node_tree.nodes["Principled BSDF"]
    shader.inputs["Base Color"].default_value = (0.35, 0.34, 0.32, 1.0)
    if "Col" in mesh.color_attributes:
        attribute = material.node_tree.nodes.new("ShaderNodeVertexColor")
        attribute.layer_name = "Col"
        material.node_tree.links.new(attribute.outputs["Color"], shader.inputs["Base Color"])
    shader.inputs["Roughness"].default_value = 0.9
    mesh.materials.append(material)
    bpy.context.collection.objects.link(bpy.data.objects.new(name, mesh))
    OUT.mkdir(parents=True, exist_ok=True)
    bpy.ops.export_scene.gltf(filepath=str(OUT / f"{name}.glb"), export_format="GLB", export_yup=True)


BED = [(0.36, 0.33, 0.29), (0.32, 0.30, 0.27), (0.39, 0.36, 0.31)]
STONE = [(0.43, 0.41, 0.37), (0.35, 0.34, 0.32), (0.49, 0.46, 0.40), (0.40, 0.32, 0.25)]
SLEEPER = [(0.22, 0.17, 0.12), (0.18, 0.14, 0.11), (0.27, 0.22, 0.16), (0.30, 0.27, 0.22)]
FIXING = [(0.35, 0.19, 0.10), (0.28, 0.16, 0.10), (0.40, 0.23, 0.11)]
RAIL_RUST = (0.36, 0.20, 0.11)
RAIL_TOP = (0.42, 0.37, 0.33)


def tone(bm, since, colour, shade):
    """Colours the faces added after the first `since` in one flat colour. The track is too low for height grime."""
    bm.faces.ensure_lookup_table()
    layer = bm.loops.layers.float_color["Col"]
    for face in bm.faces[since:]:
        for loop in face.loops:
            loop[layer] = (*(min(c * shade, 1.0) ** 2.2 for c in colour), 1.0)


def stone(bm, rng, x, y, z, s):
    rot = Matrix.Rotation(rng.uniform(0, 6.3), 4, "Z") @ Matrix.Rotation(rng.uniform(0, 6.3), 4, "X")
    size = Matrix.Diagonal((s, s * rng.uniform(0.6, 1.0), s * rng.uniform(0.45, 0.75), 1.0))
    bmesh.ops.create_icosphere(bm, subdivisions=1, radius=0.5, matrix=Matrix.Translation((x, y, z)) @ rot @ size)


def track(name):
    """Eight tiles of full-size track, running east, four tiles wide with the middle of the line on a tile edge. The bed
    is periodic over its length, so pieces join end to end, and no two of its tiles are alike."""
    bm = bmesh.new()
    bm.loops.layers.float_color.new("Col")
    rng = random.Random(7)
    tint = random.Random(19)
    length, x0, mid = 8.0, -0.5, 1.5
    turn = 2 * math.pi / length
    crown = 0.25

    def toe(x, side):
        p = 1.3 if side > 0 else 4.1
        return 2.02 + 0.13 * math.sin(turn * x + p) + 0.09 * math.sin(3 * turn * x + 2 * p) + 0.06 * math.sin(7 * turn * x + p)

    def height(x, y):
        d, t = abs(y), toe(x, 1 if y > 0 else -1)
        lumps = 0.022 * math.sin(5 * turn * x + 4.1 * y) + 0.016 * math.sin(11 * turn * x - 6.3 * y)
        return max((crown + lumps) * (1 - smooth((d - 1.3) / (t - 1.3))), 0.0)

    nx, ny = 96, 22
    grid = []
    for i in range(nx + 1):
        x = x0 + length * i / nx
        south, north = -toe(x, -1), toe(x, 1)
        row = []
        for j in range(ny + 1):
            y = south + (north - south) * j / ny
            row.append(bm.verts.new((x, mid + y, height(x, y))))
        grid.append(row)
    for i in range(nx):
        for j in range(ny):
            a, b, c, d = grid[i][j], grid[i + 1][j], grid[i + 1][j + 1], grid[i][j + 1]
            bm.faces.new((a, b, c))
            bm.faces.new((a, c, d))
    for row in (grid[0], grid[-1]):
        bm.faces.new(row)
    layer = bm.loops.layers.float_color["Col"]
    for face in bm.faces:
        c = face.calc_center_median()
        y = abs(c.y - mid)
        shade = 1.0 + 0.1 * math.sin(3 * turn * c.x + 2.3 * c.y) + tint.uniform(-0.07, 0.07)
        shade *= 1.0 - 0.22 * (1 - smooth((y - 0.2) / 0.5))  # oil and dirt down the middle
        colour = BED[int(2.999 * (0.5 + 0.5 * math.sin(5 * turn * c.x - 3.1 * c.y)))]
        for loop in face.loops:
            loop[layer] = (*(min(v * shade, 1.0) ** 2.2 for v in colour), 1.0)

    gauge = 0.75
    count = 13
    for n in range(count):
        x = x0 + (n + 0.5) * length / count + rng.uniform(-0.04, 0.04)
        y = rng.uniform(-0.06, 0.06)
        since = len(bm.faces)
        box(bm, (x, mid + y, 0.245), (0.25, rng.uniform(2.42, 2.58), 0.15), (0, 0, rng.uniform(-0.035, 0.035)))
        tone(bm, since, tint.choice(SLEEPER), tint.uniform(0.88, 1.1))
        for side in (-gauge, gauge):
            since = len(bm.faces)
            box(bm, (x, mid + side, 0.333), (0.22, 0.32, 0.026))
            for dx, dy in ((-0.07, -0.115), (0.07, 0.115)):
                box(bm, (x + dx, mid + side + dy, 0.365), (0.042, 0.042, 0.05))
            tone(bm, since, tint.choice(FIXING), tint.uniform(0.85, 1.1))
    rail = [(-0.075, 0.0), (0.075, 0.0), (0.075, 0.022), (0.015, 0.042), (0.015, 0.12), (0.04, 0.134), (0.04, 0.175),
            (-0.04, 0.175), (-0.04, 0.134), (-0.015, 0.12), (-0.015, 0.042), (-0.075, 0.022)]
    for side in (-gauge, gauge):
        since = len(bm.faces)
        extrude_x(bm, [(py + mid + side, pz + 0.346) for py, pz in rail], x0, x0 + length)
        tone(bm, since, RAIL_RUST, 1.0)
        for face in bm.faces[since:]:
            if all(v.co.z > 0.346 + 0.17 for v in face.verts):
                for loop in face.loops:
                    loop[layer] = (*(c ** 2.2 for c in RAIL_TOP), 1.0)

    # Loose stone: thick on the shoulders, thinning out into the ground beyond the toe.
    for _ in range(520):
        x = rng.uniform(x0 + 0.07, x0 + length - 0.07)
        side = rng.choice((-1, 1))
        y = side * (1.28 + rng.random() ** 1.6 * 1.25)
        s = rng.uniform(0.06, 0.15)
        since = len(bm.faces)
        stone(bm, rng, x, mid + y, height(x, y) + s * 0.12, s)
        tone(bm, since, tint.choice(STONE), tint.uniform(0.85, 1.1))
    save(bm, name)


def wagon_guide(name):
    """Not for the game: the space a freight wagon takes on the track, to check what stands clear of it."""
    bm = bmesh.new()
    mid, rail_top = 1.5, 0.52
    box(bm, (3.5, mid, rail_top + 2.3), (7.2, 3.0, 2.8))
    box(bm, (3.5, mid, rail_top + 0.75), (7.0, 2.3, 0.3))
    for x in (1.3, 5.7):
        for dx in (-0.75, 0.75):
            for y in (-0.75, 0.75):
                box(bm, (x + dx, mid + y, rail_top + 0.42), (0.84, 0.13, 0.84))
    save(bm, name)


def platform_guide(name, height):
    """Not for the game: a plain platform of one height beside the wagon's space, with two people-sized blocks on it."""
    bm = bmesh.new()
    box(bm, (3.5, -2.2, height / 2), (7.6, 4.0, height))
    for x in (2.0, 5.0):
        for leg in (-0.1, 0.1):
            box(bm, (x + leg, -1.0, height + 0.42), (0.15, 0.17, 0.84))
        box(bm, (x, -1.0, height + 1.17), (0.42, 0.24, 0.66))
        for arm in (-0.28, 0.28):
            box(bm, (x + arm, -1.0, height + 1.13), (0.12, 0.15, 0.72))
        box(bm, (x, -1.0, height + 1.67), (0.21, 0.23, 0.27))
    save(bm, name)


def beam(bm, a, b, thick):
    """A square bar from a to b."""
    a, b = Vector(a), Vector(b)
    run = b - a
    if run.length < 1e-5:
        return
    rot = run.to_track_quat("Z", "Y").to_matrix().to_4x4()
    size = Matrix.Diagonal((thick, thick, run.length + thick * 0.6, 1.0))
    bmesh.ops.create_cube(bm, size=1.0, matrix=Matrix.Translation((a + b) / 2) @ rot @ size)


def smooth(t):
    t = max(0.0, min(1.0, t))
    return t * t * (3 - 2 * t)


def along(keys, x):
    """A smooth curve through (position, value) keys."""
    for (x0, v0), (x1, v1) in zip(keys, keys[1:]):
        if x <= x1:
            return v0 + (v1 - v0) * smooth((x - x0) / (x1 - x0))
    return keys[-1][1]


# Colours as they should look; they are stored linear, which is what Godot's glTF material expects.
CRATE = [(0.40, 0.30, 0.18), (0.34, 0.24, 0.14), (0.45, 0.36, 0.23), (0.31, 0.25, 0.17)]
BATTEN = [(0.24, 0.17, 0.10), (0.21, 0.15, 0.10)]
PALLET = [(0.33, 0.29, 0.23), (0.29, 0.25, 0.20), (0.37, 0.33, 0.26)]
ROPE = [(0.15, 0.12, 0.09)]
TARP = (0.27, 0.37, 0.29)
BLEACHED = (0.43, 0.49, 0.37)
PATCH = (0.50, 0.41, 0.25)


def put(face, layer, colour, shade):
    for loop in face.loops:
        dirt = 0.58 + 0.42 * min(max(loop.vert.co.z / 0.9, 0.0), 1.0)
        loop[layer] = (*(min(c * shade * dirt, 1.0) ** 2.2 for c in colour), 1.0)


def paint(bm, since, palette, rng):
    """Colours the faces added after the first `since`, as one piece in one shade of the palette."""
    bm.faces.ensure_lookup_table()
    layer = bm.loops.layers.float_color["Col"]
    colour, shade = rng.choice(palette), rng.uniform(0.84, 1.12)
    for face in bm.faces[since:]:
        put(face, layer, colour, shade)


def paint_tarp(cloth):
    """Faded where the sun gets at it, darker where it hangs, patched in two places with somebody else's canvas."""
    layer = cloth.loops.layers.float_color.new("Col")
    cloth.normal_update()
    for face in cloth.faces:
        c = face.calc_center_median()
        sun = max(abs(face.normal.z), 0.0) ** 2
        colour = tuple(a + (b - a) * sun for a, b in zip(TARP, BLEACHED))
        if (0.055 < c.x < 0.831 and 0.403 < c.y < 1.082 and c.z > 2.6) or (c.x > 3.35 and 0.112 < c.y < 0.791 and 1.08 < c.z < 1.88):
            colour = PATCH
        blotch = 0.09 * math.sin(2.1 * c.x + 1.7 * c.z) + 0.07 * math.sin(3.3 * c.y + 0.6 * c.x + 2.0)
        put(face, layer, colour, 1.0 + blotch)


def cargo(name):
    """A four-by-two bay of cargo wall, about 3 m: crates on pallets under one tarp, which reaches the ground over the
    east end and is hitched up along the front. One crate is gone from the top row and the tarp sags into the gap.
    Roped down to the pallets."""
    bm = bmesh.new()
    bm.loops.layers.float_color.new("Col")
    rng = random.Random(12)
    tint = random.Random(31)
    cx, cy = 1.5, 0.5
    columns, rows = (-1.425, -0.475, 0.475, 1.425), (-0.46, 0.46)
    taken = (0.8, columns[2], rows[0])
    for px in columns:
        for py in rows:
            since = len(bm.faces)
            for k in (-0.36, 0.0, 0.36):
                box(bm, (cx + px + k, cy + py, 0.06), (0.14, 0.9, 0.12))
            for k in range(5):
                box(bm, (cx + px, cy + py - 0.38 + k * 0.19, 0.145), (0.91, 0.14, 0.05))
            paint(bm, since, PALLET, tint)
    z = 0.17
    for height in (0.95, 0.9, 0.8):
        for px in columns:
            for py in rows:
                h = height - rng.uniform(0, 0.07)
                turn = rng.uniform(-0.04, 0.04)
                at = (cx + px + rng.uniform(-0.025, 0.025), cy + py + rng.uniform(-0.025, 0.025))
                if (height, px, py) == taken:
                    continue
                since = len(bm.faces)
                box(bm, (*at, z + h / 2), (0.84, 0.84, h - 0.02), (0, 0, turn))
                paint(bm, since, CRATE, tint)
                since = len(bm.faces)
                for dz in (0.07, h - 0.09):
                    box(bm, (*at, z + dz), (0.89, 0.89, 0.09), (0, 0, turn))
                paint(bm, since, BATTEN, tint)
        z += height

    top = z + 0.1
    x0, x1, y0, y1 = cx - 1.94, cx + 1.94, cy - 0.97, cy + 0.97
    ropes = (cx - 0.95, cx, cx + 0.95)

    def pinch(x):
        return min(min(abs(x - r) / 0.3 for r in ropes), 1.0)

    def roof(x, y):
        u, v = (x - x0) / (x1 - x0), (y - y0) / (y1 - y0)
        dips = abs(math.sin(math.pi * u * 4)) * math.sin(math.pi * v)
        gap = smooth((0.47 - abs(x - cx - taken[1])) / 0.3) * smooth((cy + 0.03 - y) / 0.4)
        return top - 0.065 * dips * (0.35 + 0.65 * pinch(x)) * (1 - gap) - 0.55 * gap

    front = [(x0, 1.45), (ropes[0], 2.12), ((ropes[0] + cx) / 2, 1.82), (cx, 2.18), ((ropes[2] + cx) / 2, 1.78),
             (ropes[2], 1.95), (x1 - 0.5, 0.95), (x1 - 0.15, 0.2), (x1, 0.03)]
    back = [(x0, 1.3), (ropes[0], 0.75), (cx, 0.55), (ropes[2], 0.35), (x1, 0.03)]
    west = [(y0, 1.45), (cy, 1.68), (y1, 1.3)]

    nx, ny = 40, 20
    xs = [x0 + (x1 - x0) * i / nx for i in range(nx + 1)]
    ys = [y0 + (y1 - y0) * j / ny for j in range(ny + 1)]
    cloth = bmesh.new()
    grid = [[cloth.verts.new((x, y, roof(x, y))) for y in ys] for x in xs]

    def quad(a, b, c, d):
        cloth.faces.new((a, b, c))
        cloth.faces.new((a, c, d))

    for i in range(nx):
        for j in range(ny):
            quad(grid[i][j], grid[i + 1][j], grid[i + 1][j + 1], grid[i][j + 1])

    # The skirt hangs from the edge of the top, all the way round, so the corners stay one piece.
    edge = [(i, 0) for i in range(nx)] + [(nx, j) for j in range(ny)] + \
           [(i, ny) for i in range(nx, 0, -1)] + [(0, j) for j in range(ny, 0, -1)]
    drops = 14
    columns_of = []
    for n, (i, j) in enumerate(edge):
        x, y = xs[i], ys[j]
        ox = -1.0 if i == 0 else 1.0 if i == nx else 0.0
        oy = -1.0 if j == 0 else 1.0 if j == ny else 0.0
        length = math.hypot(ox, oy)
        ox, oy = ox / length, oy / length
        if i == nx:
            hem = 0.03
        elif j == 0:
            hem = along(front, x)
        elif j == ny:
            hem = along(back, x)
        else:
            hem = along(west, y)
        loose = pinch(x) if j in (0, ny) else 1.0
        column = [grid[i][j]]
        start = grid[i][j].co.z
        for k in range(1, drops + 1):
            t = k / drops
            h = start + (hem - start) * t
            fallen = (start - h) / top
            fold = math.sin(n * 0.9) * 0.6 + math.sin(n * 0.37 + 1.3) * 0.4
            out = 0.025 + (0.07 + (0.13 if i == nx else 0.075) * fold) * fallen * loose + 0.3 * smooth((0.5 - h) / 0.5) ** 2
            column.append(cloth.verts.new((x + ox * out, y + oy * out, h)))
        columns_of.append(column)
    for n, a in enumerate(columns_of):
        b = columns_of[(n + 1) % len(columns_of)]
        for k in range(drops):
            quad(a[k], b[k], b[k + 1], a[k + 1])

    bmesh.ops.recalc_face_normals(cloth, faces=cloth.faces)
    bmesh.ops.solidify(cloth, geom=cloth.faces[:], thickness=0.02)
    paint_tarp(cloth)
    skin = bpy.data.meshes.new("cloth")
    cloth.to_mesh(skin)
    cloth.free()
    bm.from_mesh(skin)
    bpy.data.meshes.remove(skin)

    # Each rope: up the crates from a front pallet, over the tarp, and down to the pallet behind.
    for x in ropes:
        since = len(bm.faces)
        hf, hb = along(front, x), along(back, x)
        path = [(x, cy - 0.93, 0.13), (x, cy - 0.93, hf - 0.03)]
        for k in range(7):
            t = k / 6
            h = hf + (top - hf) * t
            path.append((x, y0 - 0.05 - 0.07 * (top - h) / top * pinch(x), h))
        for k in range(1, 12):
            y = y0 + (y1 - y0) * k / 12
            path.append((x, y, roof(x, y) + 0.035))
        for k in range(7):
            h = top + (hb - top) * k / 6
            path.append((x, y1 + 0.05 + 0.3 * smooth((0.5 - h) / 0.5) ** 2, h))
        path += [(x, cy + 0.93, hb - 0.03), (x, cy + 0.93, 0.13)]
        for a, b in zip(path, path[1:]):
            beam(bm, a, b, 0.035)
        for y in (cy - 0.93, cy + 0.93):
            box(bm, (x, y, 0.14), (0.11, 0.08, 0.09))
        paint(bm, since, ROPE, tint)
    save(bm, name)


track("track")
wagon_guide("wagon_guide")
for label, height in (("low", 0.5), ("mid", 0.95), ("high", 1.4)):
    platform_guide(f"platform_guide_{label}", height)
cargo("cargo_stack")
print("LINE_KIT_OK")
