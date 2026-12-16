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
    rail = [(-0.065, 0.0), (0.065, 0.0), (0.065, 0.018), (0.012, 0.035), (0.012, 0.1), (0.036, 0.112), (0.036, 0.148),
            (-0.036, 0.148), (-0.036, 0.112), (-0.012, 0.1), (-0.012, 0.035), (-0.065, 0.018)]
    for y in (-0.38, 0.38):
        extrude_x(bm, [(py + y, pz + 0.267) for py, pz in rail], -0.5, 0.5)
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


track("track")
cargo("cargo_stack")
print("LINE_KIT_OK")
