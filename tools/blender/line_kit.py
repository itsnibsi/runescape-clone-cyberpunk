"""Builds the drafts for the Line and its cargo as .glb files, to be judged on the workbench.

Run: blender --background --python tools/blender/line_kit.py -- client/models/drafts/line
(or save this file with the workbench open: it runs it.)

Shapes only for now, in one plain material; colour comes after the shapes are approved. Metres, Z up here, facing -Y.
The origin is the middle of the anchor (south-west) tile; a bigger footprint runs east (+x) and north (+y here).
"""

import math
import random
import sys
from pathlib import Path

import bmesh
import bpy
from mathutils import Matrix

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
    shader.inputs["Roughness"].default_value = 0.9
    mesh.materials.append(material)
    bpy.context.collection.objects.link(bpy.data.objects.new(name, mesh))
    OUT.mkdir(parents=True, exist_ok=True)
    bpy.ops.export_scene.gltf(filepath=str(OUT / f"{name}.glb"), export_format="GLB", export_yup=True)


RAIL = [(-0.065, 0.0), (0.065, 0.0), (0.065, 0.018), (0.012, 0.035), (0.012, 0.1), (0.036, 0.112), (0.036, 0.148),
        (-0.036, 0.148), (-0.036, 0.112), (-0.012, 0.1), (-0.012, 0.035), (-0.065, 0.018)]


def rails(bm, x0, x1, mid=0.0):
    for y in (-0.38, 0.38):
        extrude_x(bm, [(py + mid + y, pz + 0.267) for py, pz in RAIL], x0, x1)


def track(name):
    """One tile of track, running east. Repeats seamlessly: everything that crosses a tile edge is straight."""
    bm = bmesh.new()
    rng = random.Random(7)
    extrude_x(bm, [(-1.15, 0.0), (1.15, 0.0), (0.82, 0.16), (-0.82, 0.16)], -0.5, 0.5)
    for x in (-0.25, 0.25):
        turn = rng.uniform(-0.03, 0.03)
        box(bm, (x, rng.uniform(-0.03, 0.03), 0.19), (0.22, 1.42, 0.11), (0, 0, turn))
        for y in (-0.38, 0.38):
            box(bm, (x, y, 0.256), (0.19, 0.25, 0.022))
            for dx, dy in ((-0.06, -0.09), (0.06, 0.09)):
                box(bm, (x + dx, y + dy, 0.28), (0.035, 0.035, 0.04))
    rails(bm, -0.5, 0.5)
    for _ in range(14):
        side = rng.choice((-1, 1))
        y = side * rng.uniform(0.76, 1.1)
        s = rng.uniform(0.05, 0.11)
        box(bm, (rng.uniform(-0.42, 0.42), y, 0.16 * (1.15 - abs(y)) / 0.33 + s * 0.2), (s, s * 0.8, s * 0.6),
            (rng.random(), rng.random(), rng.random()))
    save(bm, name)


def cargo(name):
    """A two-by-two bay of cargo wall, about 3 m: crates on pallets, a tarp pulled over the top and roped down."""
    bm = bmesh.new()
    rng = random.Random(12)
    cx, cy = 0.5, 0.5
    for px in (-0.48, 0.48):
        for py in (-0.48, 0.48):
            for k in (-0.36, 0.0, 0.36):
                box(bm, (cx + px + k, cy + py, 0.06), (0.14, 0.9, 0.12))
            for k in range(5):
                box(bm, (cx + px, cy + py - 0.38 + k * 0.19, 0.145), (0.92, 0.14, 0.05))
    z = 0.17
    for height in (0.98, 0.9, 0.78):
        for px in (-0.46, 0.46):
            for py in (-0.46, 0.46):
                h = height - rng.uniform(0, 0.1)
                turn = rng.uniform(-0.05, 0.05)
                at = (cx + px + rng.uniform(-0.03, 0.03), cy + py + rng.uniform(-0.03, 0.03))
                box(bm, (*at, z + h / 2), (0.84, 0.84, h - 0.02), (0, 0, turn))
                for dz in (0.07, h - 0.09):
                    box(bm, (*at, z + dz), (0.89, 0.89, 0.09), (0, 0, turn))
        z += height

    # The tarp: a grid over the top that bends down all four sides, sagging between the crates, with an uneven hem.
    top = z + 0.04
    half, steps = 0.96, 28
    drop = 1.25
    reach = half + drop
    grid = []
    for i in range(steps + 1):
        row = []
        for j in range(steps + 1):
            u, v = -reach + 2 * reach * i / steps, -reach + 2 * reach * j / steps
            over_u, over_v = max(abs(u) - half, 0.0), max(abs(v) - half, 0.0)
            over = max(over_u, over_v)
            x, y = max(-half, min(half, u)), max(-half, min(half, v))
            fold = 0.035 * math.sin(7.0 * (u + v)) + 0.02 * math.sin(13.0 * (u - v))
            flare = 0.02 + 0.1 * over / drop + fold * min(over * 3, 1.0)
            if over_u > 0:
                x += math.copysign(flare, u)
            if over_v > 0:
                y += math.copysign(flare, v)
            sag = 0.13 * abs(math.sin(math.pi * x / 0.96)) * abs(math.sin(math.pi * y / 0.96)) if over == 0 else 0.0
            hem = 0.82 + 0.16 * math.sin(2.3 * u + 1.0) + 0.14 * math.sin(3.1 * v)
            row.append(bm.verts.new((cx + x, cy + y, top - sag - over * hem)))
        grid.append(row)
    for i in range(steps):
        for j in range(steps):
            bm.faces.new((grid[i][j], grid[i + 1][j], grid[i + 1][j + 1], grid[i][j + 1]))

    for offset in (-0.42, 0.42):
        out = half + 0.09
        box(bm, (cx + offset, cy, top + 0.02), (0.035, 2 * out, 0.035))
        for side in (-1, 1):
            box(bm, (cx + offset, cy + side * (out + 0.04), top / 2 + 0.05), (0.035, 0.035, top - 0.05), (side * 0.04, 0, 0))
        box(bm, (cx, cy + offset, top + 0.04), (2 * out, 0.035, 0.035))
        for side in (-1, 1):
            box(bm, (cx + side * (out + 0.04), cy + offset, top / 2 + 0.05), (0.035, 0.035, top - 0.05), (0, -side * 0.04, 0))
    save(bm, name)


def crossing(name):
    """Four tiles of level crossing and a ramp tile each side of the track, which runs through the middle row.

    The deck is level with the draft track's rail heads. Loose timber, so no two boards end in the same place.
    """
    bm = bmesh.new()
    rng = random.Random(31)
    x0, x1 = -0.5, 3.5
    mid = 1.0
    rail_top = 0.415
    flange, head = 0.065, 0.036

    def boards(y0, y1, thick=0.075):
        x = x0
        while x < x1 - 0.01:
            length = rng.uniform(1.1, 2.1)
            if x1 - (x + length) < 0.6:
                length = x1 - x
            worn = rng.uniform(0.0, 0.018)
            box(bm, (x + length / 2, mid + (y0 + y1) / 2, rail_top - worn - thick / 2),
                (length - 0.02, y1 - y0 - 0.015, thick))
            x += length

    # Between the rails, short of them by the gap the wheel flanges need.
    inner = 0.38 - head - flange
    for i in range(3):
        boards(-inner + i * 2 * inner / 3, -inner + (i + 1) * 2 * inner / 3)
    for side in (-1, 1):
        start = 0.38 + head + 0.012
        for i in range(2):
            a, b = side * (start + i * 0.215), side * (start + (i + 1) * 0.215)
            boards(min(a, b), max(a, b))

    rails(bm, x0, x1, mid)

    # Old sleepers laid across underneath, carrying the boards.
    for x in (0.0, 1.0, 2.0, 3.0):
        box(bm, (x, mid, 0.29), (0.22, 1.72, 0.1))

    # A steel plate bolted over a board that gave out.
    box(bm, (2.35, mid + 0.03, rail_top + 0.006), (0.78, 0.4, 0.014), (0, 0, 0.04))
    for dx in (-0.33, 0.33):
        for dy in (-0.15, 0.15):
            box(bm, (2.35 + dx, mid + 0.03 + dy, rail_top + 0.022), (0.035, 0.035, 0.022))

    # Ramps of packed fill, with sleepers set into them as treads so carts get a grip.
    lip, foot = 0.38 + head + 0.012 + 0.43, 1.5
    top = rail_top - 0.02
    for side in (-1, 1):
        pts = [(mid + side * lip, 0.0), (mid + side * foot, 0.0), (mid + side * foot, 0.02), (mid + side * lip, top)]
        extrude_x(bm, pts if side > 0 else pts[::-1], x0 + 0.06, x1 - 0.06)
        slope = math.atan2(top - 0.02, foot - lip)
        for t in (0.22, 0.52, 0.82):
            y = lip + t * (foot - lip)
            z = top + t * (0.02 - top)
            x = x0 + 0.06
            for length in (rng.uniform(1.6, 2.2), None):
                length = length or x1 - 0.06 - x
                box(bm, (x + length / 2, mid + side * y, z + 0.012), (length - 0.04, 0.15, 0.06),
                    (-side * slope, 0, rng.uniform(-0.015, 0.015)))
                x += length
        # Timbers on edge hold the fill in at both ends, pinned with cut rail.
        for x in (x0 + 0.03, x1 - 0.03):
            run = math.hypot(foot - lip, top)
            box(bm, (x, mid + side * (lip + foot) / 2, top / 2 + 0.02), (0.09, run, 0.14), (-side * slope, 0, 0))
            for t in (0.3, 0.75):
                h = top * (1 - t) + 0.22
                box(bm, (x + math.copysign(0.08, x - 1.5), mid + side * (lip + t * (foot - lip)), h / 2), (0.06, 0.07, h))
    save(bm, name)


track("track")
crossing("crossing")
cargo("cargo_stack")
print("LINE_KIT_OK")
