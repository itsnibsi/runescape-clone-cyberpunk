"""A model as faces per material, exported to .glb."""

from mathutils import Matrix
from mathutils import Vector
import bmesh
import bpy
import math
import random

from .config import OUT
from .materials import TEXTURES, material


class Model:
    def __init__(self, seed=1, far=False):
        self.far = far
        self.rng = random.Random(seed)
        self.parts = {}

    def _bm(self, mat):
        if mat not in self.parts:
            bm = bmesh.new()
            bm.loops.layers.uv.new("UVMap")
            self.parts[mat] = bm
        return self.parts[mat]

    def quad(self, mat, corners, uvs=None):
        """A face from four corners counter-clockwise seen from outside."""
        bm = self._bm(mat)
        face = bm.faces.new([bm.verts.new(c) for c in corners])
        face.normal_update()
        layer = bm.loops.layers.uv.active
        if uvs is None:
            uvs = self._project(mat, corners, face.normal)
        for loop, uv in zip(face.loops, uvs):
            loop[layer].uv = uv

    def _project(self, mat, corners, normal):
        scale = TEXTURES.get(mat, (None, 1.0))[1] or 1.0
        n = [abs(v) for v in normal]
        axis = n.index(max(n))
        picks = {0: (1, 2), 1: (0, 2), 2: (0, 1)}[axis]
        return [(c[picks[0]] / scale, c[picks[1]] / scale) for c in corners]

    def box(self, centre, size, mat, turn=0.0, tilt=0.0, faces="all", top=None):
        cx, cy, cz = centre
        hx, hy, hz = size[0] / 2, size[1] / 2, size[2] / 2
        rot = Matrix.Rotation(math.radians(turn), 3, "Z") @ Matrix.Rotation(math.radians(tilt), 3, "X")
        c = [Vector((cx, cy, cz)) + rot @ Vector((sx * hx, sy * hy, sz * hz))
             for sz in (-1, 1) for sy in (-1, 1) for sx in (-1, 1)]
        sides = {"bottom": (0, 2, 3, 1), "top": (4, 5, 7, 6), "front": (0, 1, 5, 4), "back": (3, 2, 6, 7),
                 "left": (2, 0, 4, 6), "right": (1, 3, 7, 5)}
        for side, idx in sides.items():
            if faces == "all" or side in faces:
                self.quad(top if (side == "top" and top) else mat, [c[i] for i in idx])

    def panel(self, mat, centre, width, height, facing="front"):
        """A textured card flat on a wall, the whole texture across it."""
        x, y, z = centre
        w, h = width / 2, height / 2
        uv = [(0, 0), (1, 0), (1, 1), (0, 1)]
        corners = {
            "front": [(x - w, y, z - h), (x + w, y, z - h), (x + w, y, z + h), (x - w, y, z + h)],
            "back": [(x + w, y, z - h), (x - w, y, z - h), (x - w, y, z + h), (x + w, y, z + h)],
            "left": [(x, y + w, z - h), (x, y - w, z - h), (x, y - w, z + h), (x, y + w, z + h)],
            "right": [(x, y - w, z - h), (x, y + w, z - h), (x, y + w, z + h), (x, y - w, z + h)],
        }[facing]
        self.quad(mat, [Vector(c) for c in corners], uv)

    def rod(self, a, b, radius, mat, sides=8):
        a, b = Vector(a), Vector(b)
        d = b - a
        if d.length < 1e-4:
            return
        rot = Vector((0, 0, 1)).rotation_difference(d.normalized()).to_matrix()
        ring = [rot @ Vector((math.cos(i / sides * math.tau) * radius, math.sin(i / sides * math.tau) * radius, 0))
                for i in range(sides)]
        for i in range(sides):
            p, q = ring[i], ring[(i + 1) % sides]
            self.quad(mat, [a + p, a + q, b + q, b + p])
        bm = self._bm(mat)
        for centre, pts in ((b, ring), (a, list(reversed(ring)))):
            bm.faces.new([bm.verts.new(centre + p) for p in pts])

    def save(self, name):
        for obj in list(bpy.data.objects):
            bpy.data.objects.remove(obj, do_unlink=True)
        for mat, bm in self.parts.items():
            mesh = bpy.data.meshes.new(f"{name}_{mat}")
            bm.to_mesh(mesh)
            bm.free()
            mesh.materials.append(material(mat))
            bpy.context.collection.objects.link(bpy.data.objects.new(f"{name}_{mat}", mesh))
        self.parts = {}
        OUT.mkdir(parents=True, exist_ok=True)
        bpy.ops.export_scene.gltf(filepath=str(OUT / f"{name}.glb"), export_format="GLB", export_yup=True,
                                  export_image_format="JPEG")
