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


def save(bm, name, folder=None):
    out = folder or OUT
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
    out.mkdir(parents=True, exist_ok=True)
    bpy.ops.export_scene.gltf(filepath=str(out / f"{name}.glb"), export_format="GLB", export_yup=True)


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


def track(name, mid=1.5, folder=None, length=8.0, rise=0.0):
    """`length` tiles (eight unless told) of full-size track, running east, four tiles wide with the middle of the line on a tile edge. The bed
    is periodic over its length, so pieces join end to end, and no two of its tiles are alike."""
    bm = bmesh.new()
    bm.loops.layers.float_color.new("Col")
    rng = random.Random(7)
    tint = random.Random(19)
    x0 = -0.5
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
    count = max(round(13 * length / 8.0), 1)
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
    for _ in range(round(520 * length / 8.0)):
        x = rng.uniform(x0 + 0.07, x0 + length - 0.07)
        side = rng.choice((-1, 1))
        y = side * (1.28 + rng.random() ** 1.6 * 1.25)
        s = rng.uniform(0.06, 0.15)
        since = len(bm.faces)
        stone(bm, rng, x, mid + y, height(x, y) + s * 0.12, s)
        tone(bm, since, tint.choice(STONE), tint.uniform(0.85, 1.1))
    for vert in bm.verts:  # a sloping piece: `rise` metres higher at its east end than at its west end
        vert.co.z += rise * (vert.co.x - (x0 + length / 2)) / length
    save(bm, name, folder)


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


def cargo(name, folder=None):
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
    save(bm, name, folder)


OLD_CRATE = [(0.39, 0.36, 0.30), (0.33, 0.30, 0.25), (0.43, 0.39, 0.31), (0.36, 0.29, 0.20)]
OLD_BATTEN = [(0.25, 0.22, 0.18), (0.21, 0.19, 0.16)]
TIN = [(0.45, 0.46, 0.45), (0.39, 0.40, 0.39), (0.41, 0.27, 0.17), (0.34, 0.20, 0.12), (0.47, 0.42, 0.36)]
TIN_PAINTED = [(0.34, 0.43, 0.37)]
TYRE = [(0.11, 0.11, 0.11), (0.15, 0.14, 0.13)]
NEW_TIMBER = [(0.50, 0.39, 0.23), (0.46, 0.34, 0.19)]


def cargo_old(name, folder=None):
    """The oldest cargo, in the same four-by-two bay as `cargo` so they join into one wall. The tarp gave out, so
    somebody put tin on, weighted with tyres, and propped the front. Silvered crates, mismatched sheets, new props."""
    bm = bmesh.new()
    bm.loops.layers.float_color.new("Col")
    rng = random.Random(40)
    tint = random.Random(52)
    cx, cy = 1.5, 0.5
    for px in (-1.425, -0.475, 0.475, 1.425):
        for py in (-0.46, 0.46):
            since = len(bm.faces)
            for k in (-0.36, 0.0, 0.36):
                box(bm, (cx + px + k, cy + py, 0.07), (0.14, 0.9, 0.14))
            for k in range(5):
                box(bm, (cx + px, cy + py - 0.38 + k * 0.19, 0.145), (0.91, 0.14, 0.05))
            paint(bm, since, OLD_BATTEN, tint)
            z = 0.17
            for height in (0.95, 0.9, 0.8):
                h = height - rng.uniform(0, 0.07)
                turn = (0, 0.0, rng.uniform(-0.06, 0.06))
                at = (cx + px, cy + py + rng.uniform(-0.04, 0.04), z + h / 2)
                since = len(bm.faces)
                box(bm, at, (0.84, 0.84, h - 0.02), turn)
                paint(bm, since, OLD_CRATE, tint)
                since = len(bm.faces)
                for dz in (0.07 - h / 2, h / 2 - 0.09):
                    box(bm, (at[0], at[1], at[2] + dz), (0.89, 0.89, 0.09), turn)
                paint(bm, since, OLD_BATTEN, tint)
                z += h

    top, pitch = 2.95, -0.2
    for n in range(14):
        since = len(bm.faces)
        long = 2.35 + (0.25 if n in (3, 9) else 0.0)
        box(bm, (-0.55 + n * 0.3, 0.42, top + (0.035 if n % 2 else 0.0)), (0.31, long, 0.04), (pitch, 0, 0))
        paint(bm, since, TIN_PAINTED if n in (8, 9) else TIN, tint)
    since = len(bm.faces)
    for y in (-0.35, 0.5, 1.3):
        box(bm, (1.5, y, top - 0.08 + (y - 0.42) * math.sin(pitch)), (4.0, 0.1, 0.1))
    paint(bm, since, OLD_BATTEN, tint)
    for x, y in ((0.15, 0.1), (1.55, 0.85), (2.75, 0.2)):
        since = len(bm.faces)
        h = top + 0.13 + (y - 0.42) * math.sin(pitch)
        for k in range(10):
            a = k * math.pi / 5
            box(bm, (x + 0.27 * math.cos(a), y + 0.27 * math.sin(a), h), (0.19, 0.15, 0.17), (pitch, 0, a + math.pi / 2))
        paint(bm, since, TYRE, tint)
    for x in (0.05, 2.95):
        since = len(bm.faces)
        beam(bm, (x, -0.56, 0.0), (x, -0.4, 2.15), 0.13)
        box(bm, (x, -0.57, 0.03), (0.4, 0.22, 0.06))
        paint(bm, since, NEW_TIMBER, tint)
    save(bm, name, folder)


COLUMNS = (-1.425, -0.475, 0.475, 1.425)
ROWS = (-0.46, 0.46)


def new_pallet(bm, x, y):
    for k in (-0.36, 0.0, 0.36):
        box(bm, (x + k, y, 0.06), (0.14, 0.9, 0.12))
    for k in range(5):
        box(bm, (x, y - 0.38 + k * 0.19, 0.145), (0.91, 0.14, 0.05))


def new_crate(bm, x, y, z, h, turn):
    box(bm, (x, y, z + h / 2), (0.84, 0.84, h - 0.02), (0, 0, turn))
    for dz in (0.07, h - 0.09):
        box(bm, (x, y, z + dz), (0.89, 0.89, 0.09), (0, 0, turn))


def sheet(bm, x0, x1, y0, y1, top, hem, roof):
    """A tarp over a block: a top that follows `roof`, and a skirt that hangs from its edge down to `hem(x, y)`."""
    nx, ny, drops = 40, 20, 10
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
    edge = [(i, 0) for i in range(nx)] + [(nx, j) for j in range(ny)] + \
           [(i, ny) for i in range(nx, 0, -1)] + [(0, j) for j in range(ny, 0, -1)]
    hung = []
    for n, (i, j) in enumerate(edge):
        x, y = xs[i], ys[j]
        ox = -1.0 if i == 0 else 1.0 if i == nx else 0.0
        oy = -1.0 if j == 0 else 1.0 if j == ny else 0.0
        length = math.hypot(ox, oy)
        ox, oy = ox / length, oy / length
        column = [grid[i][j]]
        start = grid[i][j].co.z
        for k in range(1, drops + 1):
            t = k / drops
            fold = 0.5 + 0.5 * math.sin(n * 0.8)
            out = 0.02 + 0.07 * t * fold
            column.append(cloth.verts.new((x + ox * out, y + oy * out, start + (hem(x, y) - start) * t)))
        hung.append(column)
    for n, a in enumerate(hung):
        b = hung[(n + 1) % len(hung)]
        for k in range(drops):
            quad(a[k], b[k], b[k + 1], a[k + 1])
    bmesh.ops.recalc_face_normals(cloth, faces=cloth.faces)
    bmesh.ops.solidify(cloth, geom=cloth.faces[:], thickness=0.02)
    skin = bpy.data.meshes.new("cloth")
    cloth.to_mesh(skin)
    cloth.free()
    bm.from_mesh(skin)
    bpy.data.meshes.remove(skin)


def roll(bm, a, b, radius):
    """A rolled tarp lying from a to b."""
    a, b = Vector(a), Vector(b)
    run = b - a
    rot = run.to_track_quat("Z", "Y").to_matrix().to_4x4()
    bmesh.ops.create_cone(bm, cap_ends=True, segments=10, radius1=radius, radius2=radius, depth=run.length,
                          matrix=Matrix.Translation((a + b) / 2) @ rot)


def cargo_new_strapped(name):
    """Newest, option A: a full bay under a tarp still creased from the packet, held with flat ratchet straps, a
    manifest board on the front and a spare tarp left rolled on top."""
    bm = bmesh.new()
    rng = random.Random(61)
    cx, cy = 1.5, 0.5
    for px in COLUMNS:
        for py in ROWS:
            new_pallet(bm, cx + px, cy + py)
            z = 0.17
            for height in (0.95, 0.9, 0.8):
                new_crate(bm, cx + px, cy + py, z, height - rng.uniform(0, 0.03), rng.uniform(-0.015, 0.015))
                z += height
    top = 2.93
    x0, x1, y0, y1 = cx - 1.93, cx + 1.93, cy - 0.95, cy + 0.95

    def roof(x, y):
        u, v = (x - x0) / (x1 - x0), (y - y0) / (y1 - y0)
        crease = min(abs(math.sin(math.pi * u * 5)), abs(math.sin(math.pi * v * 3)))
        return top + 0.045 * (1 - smooth(crease / 0.3))

    sheet(bm, x0, x1, y0, y1, top, lambda x, y: 0.62 + 0.04 * math.sin(3 * x + 2 * y), roof)
    for x in (cx - 1.25, cx, cx + 1.25):
        box(bm, (x, cy, top + 0.07), (0.11, 2.02, 0.025))
        for side in (-1, 1):
            box(bm, (x, cy + side * 1.02, (top + 0.12) / 2), (0.11, 0.025, top - 0.08))
            box(bm, (x, cy + side * 1.045, 1.15), (0.16, 0.06, 0.24))
    box(bm, (cx - 0.63, cy - 1.04, 1.75), (0.5, 0.035, 0.66))
    box(bm, (cx - 0.63, cy - 1.07, 2.03), (0.16, 0.04, 0.07))
    roll(bm, (cx + 0.15, cy + 0.25, top + 0.22), (cx + 1.6, cy - 0.15, top + 0.22), 0.17)
    save(bm, name)


TIMBER_LADDER = [(0.36, 0.29, 0.20)]


def cargo_new_half(name, folder=None):
    """Newest, option B: off the last train and only half put away. The west half is stacked and sheeted, the east
    half steps down in bare crates, the rest of the tarp is rolled along the edge and the ladder is still there."""
    bm = bmesh.new()
    bm.loops.layers.float_color.new("Col")
    tint = random.Random(64)
    rng = random.Random(62)
    cx, cy = 1.5, 0.5
    high = {(0, 0): 3, (0, 1): 3, (1, 0): 3, (1, 1): 3, (2, 0): 2, (2, 1): 2, (3, 0): 1, (3, 1): 2}
    for (i, j), count in high.items():
        px, py = COLUMNS[i], ROWS[j]
        since = len(bm.faces)
        new_pallet(bm, cx + px, cy + py)
        paint(bm, since, PALLET, tint)
        z = 0.17
        for height in (0.95, 0.9, 0.8)[:count]:
            h = height - rng.uniform(0, 0.05)
            loose = 0.02 if i < 2 else 0.07
            since = len(bm.faces)
            new_crate(bm, cx + px, cy + py, z, h, rng.uniform(-loose, loose))
            paint(bm, since, NEW_TIMBER + CRATE[2:3], tint)
            z += height
    top = 2.93
    x0, x1, y0, y1 = cx - 1.93, cx - 0.01, cy - 0.95, cy + 0.95

    def roof(x, y):
        v = (y - y0) / (y1 - y0)
        return top - 0.055 * math.sin(math.pi * v) * abs(math.sin(math.pi * (x - x0)))

    def hem(x, y):
        if x > x1 - 0.02:
            return 2.62
        if y < y0 + 0.02:
            return 0.85 + 1.5 * smooth((x - x0) / (x1 - x0))
        return 0.55

    since = len(bm.faces)
    sheet(bm, x0, x1, y0, y1, top, hem, roof)
    paint(bm, since, [TARP], tint)
    since = len(bm.faces)
    roll(bm, (x1 - 0.12, y0 + 0.08, top + 0.2), (x1 - 0.12, y1 - 0.08, top + 0.2), 0.21)
    paint(bm, since, [BLEACHED], tint)
    since = len(bm.faces)
    for y in (cy - 0.55, cy + 0.55):
        roll(bm, (x1 - 0.12, y - 0.03, top + 0.2), (x1 - 0.12, y + 0.03, top + 0.2), 0.235)
    paint(bm, since, ROPE, tint)
    since = len(bm.faces)
    foot, head = (cx + 0.55, cy - 1.45, 0.0), (cx + 0.45, cy - 0.8, 2.32)
    for dx, dy in ((-0.19, 0.0), (0.19, 0.0)):
        beam(bm, (foot[0] + dx, foot[1] + dy, 0.0), (head[0] + dx, head[1] + dy, head[2]), 0.065)
    for k in range(1, 8):
        t = k / 8
        p = [a + (b - a) * t for a, b in zip(foot, head)]
        beam(bm, (p[0] - 0.19, p[1], p[2]), (p[0] + 0.19, p[1], p[2]), 0.045)
    paint(bm, since, TIMBER_LADDER, tint)
    since = len(bm.faces)
    box(bm, (cx + 1.43, cy - 0.5, 1.16), (0.8, 0.8, 0.045), (0, 0, 0.3))
    paint(bm, since, BATTEN, tint)
    save(bm, name, folder)


def cargo_new_netted(name):
    """Newest, option C: no tarp yet. One course of crates with sacks heaped on them under a cargo net hooked to the
    pallets. About a metre lower than the other two ages."""
    bm = bmesh.new()
    rng = random.Random(63)
    cx, cy = 1.5, 0.5
    for px in COLUMNS:
        for py in ROWS:
            new_pallet(bm, cx + px, cy + py)
            new_crate(bm, cx + px, cy + py, 0.17, 0.95 - rng.uniform(0, 0.04), rng.uniform(-0.03, 0.03))
    for layer, (count, rows, z) in enumerate(((5, 3, 1.28), (4, 2, 1.58), (3, 1, 1.86))):
        for i in range(count):
            for j in range(rows):
                x = cx + (i - (count - 1) / 2) * 0.72 + rng.uniform(-0.05, 0.05)
                y = cy + (j - (rows - 1) / 2) * 0.58 + rng.uniform(-0.05, 0.05)
                rot = Matrix.Rotation(rng.uniform(-0.3, 0.3), 4, "Z")
                size = Matrix.Diagonal((0.76, 0.58, 0.37, 1.0))
                bmesh.ops.create_icosphere(bm, subdivisions=2, radius=0.5,
                                           matrix=Matrix.Translation((x, y, z)) @ rot @ size)

    def over(x, y):
        dx, dy = abs(x - cx), abs(y - cy)
        along_x = 1 - smooth((dx - 0.7) / 1.0)
        along_y = 1 - smooth((dy - 0.15) / 0.7)
        return 1.17 + 0.95 * along_x ** 0.7 * along_y ** 0.7

    def path(points):
        for a, b in zip(points, points[1:]):
            beam(bm, a, b, 0.032)

    ys = [cy - 0.93 + 1.86 * j / 12 for j in range(13)]
    xs = [cx - 1.91 + 3.82 * i / 24 for i in range(25)]
    for n in range(10):
        x = cx - 1.8 + 3.6 * n / 9
        path([(x, cy - 0.96, 0.16)] + [(x, y, over(x, y) + 0.04) for y in ys] + [(x, cy + 0.96, 0.16)])
    for n in range(5):
        y = cy - 0.8 + 1.6 * n / 4
        path([(cx - 1.94, y, 0.16)] + [(x, y, over(x, y) + 0.04) for x in xs] + [(cx + 1.94, y, 0.16)])
    for z in (0.5, 0.85):
        path([(cx - 1.94, cy - 0.96, z), (cx + 1.94, cy - 0.96, z), (cx + 1.94, cy + 0.96, z),
              (cx - 1.94, cy + 0.96, z), (cx - 1.94, cy - 0.96, z)])
    save(bm, name)


TIMBER = [(0.31, 0.24, 0.16), (0.26, 0.20, 0.14), (0.36, 0.29, 0.20), (0.33, 0.30, 0.25)]
EARTH = [(0.37, 0.31, 0.23), (0.34, 0.28, 0.21), (0.40, 0.34, 0.25)]
PLATE = [(0.38, 0.21, 0.11)]
CONCRETE = [(0.43, 0.41, 0.37), (0.39, 0.38, 0.35), (0.46, 0.43, 0.38)]
STAIN = [(0.29, 0.27, 0.24), (0.32, 0.28, 0.23)]


def crossing(name):
    """Four tiles of level crossing over the full-size track, with two tiles of ramp each side.

    The origin is the middle of its west tile on the track's middle row, where the game has raised the ground 0.5 m,
    so everything is built 0.5 m low. The ramps follow that raised ground down to nothing.
    """
    bm = bmesh.new()
    bm.loops.layers.float_color.new("Col")
    rng = random.Random(31)
    tint = random.Random(53)
    x0, x1, sink = -0.5, 3.5, 0.5
    rail_top, head, flange, gauge = 0.521, 0.04, 0.07, 0.75
    deck = rail_top + 0.01

    def piece(palette, centre, size, turn=(0, 0, 0)):
        since = len(bm.faces)
        box(bm, (centre[0], centre[1], centre[2] - sink), size, turn)
        tone(bm, since, tint.choice(palette), tint.uniform(0.86, 1.1))

    def boards(y0, y1, thick=0.09):
        x = x0
        while x < x1 - 0.01:
            length = rng.uniform(1.1, 2.1)
            if x1 - (x + length) < 0.6:
                length = x1 - x
            worn = rng.uniform(0.0, 0.02)
            piece(TIMBER, (x + length / 2, (y0 + y1) / 2, deck - worn - thick / 2),
                  (length - 0.02, y1 - y0 - 0.015, thick))
            x += length

    inner = gauge - head - flange
    for i in range(6):
        boards(-inner + i * 2 * inner / 6, -inner + (i + 1) * 2 * inner / 6)
    outer = gauge + head + 0.012
    for side in (-1, 1):
        for i in range(3):
            a, b = side * (outer + i * (1.5 - outer) / 3), side * (outer + (i + 1) * (1.5 - outer) / 3)
            boards(min(a, b), max(a, b))
    for x in (0.0, 1.0, 2.0, 3.0):
        for y, w in ((0.0, 1.2), (-1.17, 0.64), (1.17, 0.64)):
            piece(SLEEPER, (x, y, 0.38), (0.22, w, 0.12))

    piece(PLATE, (2.35, 0.06, deck + 0.008), (0.85, 0.56, 0.016), (0, 0, 0.04))
    for dx in (-0.36, 0.36):
        for dy in (-0.22, 0.22):
            piece(FIXING, (2.35 + dx, 0.06 + dy, deck + 0.026), (0.04, 0.04, 0.024))

    lip, foot, top = 1.5, 3.5, deck - 0.02
    slope = math.atan2(top - 0.02, foot - lip)
    for side in (-1, 1):
        since = len(bm.faces)
        pts = [(side * lip, -sink), (side * foot, -sink), (side * foot, 0.02 - sink), (side * lip, top - sink)]
        extrude_x(bm, pts if side > 0 else pts[::-1], x0 + 0.06, x1 - 0.06)
        tone(bm, since, EARTH[0], 1.0)
        for t in (0.12, 0.3, 0.49, 0.68, 0.87):
            y, z = lip + t * (foot - lip), top + t * (0.02 - top)
            x = x0 + 0.06
            for length in (rng.uniform(1.6, 2.2), None):
                length = length or x1 - 0.06 - x
                piece(SLEEPER, (x + length / 2, side * y, z + 0.015), (length - 0.04, 0.2, 0.07),
                      (-side * slope, 0, rng.uniform(-0.015, 0.015)))
                x += length
        for x in (x0 + 0.03, x1 - 0.03):
            run = math.hypot(foot - lip, top)
            piece(TIMBER, (x, side * (lip + foot) / 2, top / 2 + 0.03), (0.1, run, 0.16), (-side * slope, 0, 0))
            for t in (0.25, 0.65):
                h = top * (1 - t) + 0.25
                piece(FIXING, (x + math.copysign(0.09, x - 1.5), side * (lip + t * (foot - lip)), h / 2), (0.07, 0.08, h))
    save(bm, name, GAME)


def dock(name):
    """The loading dock at Brakeman's Cross: 20 tiles of poured deck, five deep, with walls down to the street and a
    ramp up from the south near its west end.

    The origin is the middle of the tile third from the south on the west end, where the game has raised the ground
    1.5 m: the deck is at zero and the street is 1.5 m below. The deck reaches a tile past the walkable ground on the
    north, west and east, over the steep ground that holds it up.
    """
    bm = bmesh.new()
    bm.loops.layers.float_color.new("Col")
    rng = random.Random(5)
    tint = random.Random(71)
    west, east, south, north, down = -1.5, 20.5, -3.5, 2.48, 1.55

    def piece(palette, centre, size, turn=(0, 0, 0)):
        since = len(bm.faces)
        box(bm, centre, size, turn)
        tone(bm, since, tint.choice(palette), tint.uniform(0.88, 1.08))

    piece(STAIN, ((west + east) / 2, (north - 2.5) / 2, -down / 2 - 0.02), (east - west - 0.3, north + 2.35, down))
    for a, b in ((west + 0.15, -0.6), (2.6, east - 0.15)):
        piece(STAIN, ((a + b) / 2, -2.95, -down / 2 - 0.02), (b - a, 1.0, down))
        piece(CONCRETE, ((a + b) / 2, -3.0, -0.035), (b - a + 0.25, 1.0, 0.12))
    # The deck, poured in slabs that never quite matched.
    x = west
    while x < east - 0.01:
        w = min(rng.uniform(2.1, 3.3), east - x)
        if east - (x + w) < 1.0:
            w = east - x
        y = -2.5
        while y < north - 0.01:
            d = min(rng.uniform(2.4, 3.6), north - y)
            if north - (y + d) < 1.0:
                d = north - y
            piece(CONCRETE, (x + w / 2, y + d / 2, -0.045 + rng.uniform(0, 0.025)), (w - 0.03, d - 0.03, 0.12))
            y += d
        x += w
    # The painted edge on the rail side, mostly gone.
    x = west + 0.1
    while x < east - 0.3:
        w = rng.uniform(0.5, 1.6)
        piece([(0.60, 0.48, 0.19), (0.52, 0.43, 0.20)], (x + w / 2, north - 0.14, 0.03), (w, 0.16, 0.02))
        x += w + rng.uniform(0.15, 1.1)

    def wall(a, b, fixed, along_x):
        t = a
        while t < b - 0.01:
            w = min(rng.uniform(1.5, 2.2), b - t)
            if b - (t + w) < 0.6:
                w = b - t
            size = (w - 0.03, 0.3, down) if along_x else (0.3, w - 0.03, down)
            centre = (t + w / 2, fixed, -down / 2) if along_x else (fixed, t + w / 2, -down / 2)
            piece(CONCRETE, centre, size)
            t += w

    wall(west, east, north - 0.15, True)
    wall(west, -0.6, south + 0.15, True)
    wall(2.6, east, south + 0.15, True)
    wall(south, north, west + 0.15, False)
    wall(south, north, east - 0.15, False)
    # Old sleepers bolted to the rail face, where wagons used to bump.
    x = west + 0.8
    while x < east - 0.5:
        piece(SLEEPER, (x, north + 0.02, -0.55), (0.24, 0.12, 0.9))
        x += rng.uniform(1.6, 2.6)

    # The ramp: three tiles wide, six long, boards across it for grip.
    r0, r1, top_y, foot_y = 0.0, 3.0, -2.5, -8.5
    since = len(bm.faces)
    extrude_x(bm, [(foot_y, -down), (top_y, -down), (top_y, 0.005), (foot_y, -1.485)], r0 - 0.5, r1 - 0.5)
    tone(bm, since, EARTH[0], 1.0)
    pitch = math.atan2(1.5, top_y - foot_y)
    for n in range(9):
        t = (n + 0.5) / 9
        y = foot_y + t * (top_y - foot_y)
        piece(TIMBER, ((r0 + r1) / 2 - 0.5, y, -1.5 + 1.5 * t + 0.02), (r1 - r0 - 0.2, 0.18, 0.06), (pitch, 0, rng.uniform(-0.02, 0.02)))
    for x in (r0 - 0.55, r1 - 0.45):
        piece(TIMBER, (x, (foot_y + top_y) / 2, -0.66), (0.14, math.hypot(top_y - foot_y, 1.5), 0.3), (pitch, 0, 0))
    save(bm, name, GAME)


GAME = OUT.parents[1] / "line"
track("track", 0.0, GAME)
# One-tile pieces for the embankment ramps (`plans/2026-12-20-underpass.md`): level, and rising a step or two (a step is
# a quarter metre) eastward; a falling tile is a rising one turned half way round.
track("track_tile", 0.0, GAME, length=1.0)
track("track_tile_up1", 0.0, GAME, length=1.0, rise=0.25)
track("track_tile_up2", 0.0, GAME, length=1.0, rise=0.5)
crossing("crossing")
dock("dock")
track("track")
wagon_guide("wagon_guide")
for label, height in (("low", 0.5), ("mid", 0.95), ("high", 1.4)):
    platform_guide(f"platform_guide_{label}", height)
cargo("cargo_stack", GAME)
cargo_old("cargo_old", GAME)
cargo_new_strapped("cargo_new_a")
cargo_new_half("cargo_new_b")
cargo_new_half("cargo_new", GAME)
cargo_new_netted("cargo_new_c")
print("LINE_KIT_OK")
