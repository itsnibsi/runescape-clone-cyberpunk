"""Builds the megacity prototype kit, textures included, from the district layout.

Run: python tools/world/megacity.py
     blender --background --python tools/blender/megacity_kit.py -- client/models/city

Metres, Z up, front faces -Y, origin at the middle of the footprint on the ground (these are workbench drafts, not yet
placed on tiles). Textures are generated here (numpy) and packed into each .glb as JPEG. Footprints and heights come from
layout.json, so a model cannot drift from what the layout checked.
"""

import json
import math
import random
import shutil
import sys
import tempfile
from pathlib import Path

import bmesh
import bpy
import numpy as np
from mathutils import Matrix, Vector

sys.path.insert(0, str(Path(__file__).resolve().parent))
sys.dont_write_bytecode = True
import megacity_art as art  # noqa: E402

OUT = Path(sys.argv[sys.argv.index("--") + 1]).resolve()
ONLY = sys.argv[sys.argv.index("--") + 2:]
LAYOUT = json.loads((OUT / "layout.json").read_text(encoding="utf8"))
CAT = LAYOUT["catalog"]
# Its own folder: the workbench may rebuild while a build by hand is still running.
TEX_DIR = Path(tempfile.mkdtemp(prefix="megacity_tex_"))
S = 256

# ------------------------------------------------------------------ textures


def rnd(seed):
    return np.random.default_rng(seed)


def noise(seed, cell):
    """Tiling value noise in 0..1."""
    r = rnd(seed)
    n = S // cell
    g = r.random((n, n))
    x = np.arange(S) / cell
    i = x.astype(int) % n
    j = (i + 1) % n
    f = x - x.astype(int)
    f = f * f * (3 - 2 * f)
    top = g[np.ix_(i, i)] * (1 - f)[None, :] + g[np.ix_(i, j)] * f[None, :]
    bot = g[np.ix_(j, i)] * (1 - f)[None, :] + g[np.ix_(j, j)] * f[None, :]
    return top * (1 - f)[:, None] + bot * f[:, None]


def fbm(seed):
    return noise(seed, 64) * 0.5 + noise(seed + 1, 16) * 0.3 + noise(seed + 2, 4) * 0.2


def solid(hex_colour):
    c = np.array([int(hex_colour[i:i + 2], 16) / 255 for i in (1, 3, 5)])
    return np.ones((S, S, 3)) * c


def mix(img, hex_colour, mask):
    c = np.array([int(hex_colour[i:i + 2], 16) / 255 for i in (1, 3, 5)])
    m = np.clip(mask, 0, 1)[:, :, None]
    return img * (1 - m) + c * m


def streaks(seed, width=3):
    """Dirt running down from the top: rust and rain."""
    r = rnd(seed)
    out = np.zeros((S, S))
    for _ in range(40):
        x, y0, length = r.integers(0, S), r.integers(0, S), r.integers(20, 150)
        for k in range(length):
            y = (y0 + k) % S
            out[y, x:min(x + r.integers(1, width + 1), S)] = max(0.0, 1 - k / length) * r.uniform(0.4, 1)
    return out


def cracks(seed, count=14):
    r = rnd(seed)
    out = np.zeros((S, S))
    for _ in range(count):
        x, y = r.integers(0, S), r.integers(0, S)
        a = r.uniform(0, 6.28)
        for _ in range(r.integers(20, 90)):
            out[int(y) % S, int(x) % S] = 1
            a += r.uniform(-0.6, 0.6)
            x += math.cos(a)
            y += math.sin(a)
    return out


def tex_asphalt():
    img = solid("#2B3036") + (noise(1, 2)[:, :, None] - 0.5) * 0.12
    img = mix(img, "#1c2024", (fbm(3) - 0.55) * 3)
    img = mix(img, "#3d4249", (fbm(9) - 0.68) * 4)
    return mix(img, "#15181b", cracks(4, 22) * 0.9)


def tex_paving():
    img = solid("#6E7276") + (noise(21, 2)[:, :, None] - 0.5) * 0.08
    img = mix(img, "#50545a", (fbm(22) - 0.55) * 2.5)
    lines = np.zeros((S, S))
    step = S // 4
    lines[::step, :] = 1
    lines[1::step, :] = 1
    lines[:, ::step] = 1
    lines[:, 1::step] = 1
    img = mix(img, "#3a3e43", lines)
    return mix(img, "#2c3034", cracks(23, 10))


def tex_concrete():
    img = solid("#7b7d7c") + (noise(31, 2)[:, :, None] - 0.5) * 0.07
    img = mix(img, "#55585a", (fbm(32) - 0.5) * 2)
    img = mix(img, "#3d3f41", streaks(33) * 0.6)
    img = mix(img, "#59483D", streaks(34, 2) * 0.35)
    return mix(img, "#2e3032", cracks(35, 8) * 0.8)


def tex_panel():
    """Precast facade panels: seams every storey and bay, stains under each."""
    img = tex_concrete() * 0.93
    lines = np.zeros((S, S))
    lines[:, ::S // 2] = 1
    lines[:, 1::S // 2] = 1
    lines[::S // 2, :] = 1
    lines[1::S // 2, :] = 1
    lines[2::S // 2, :] = 0.6
    return mix(img, "#232528", lines)


def tex_corrugated(colour, seed):
    img = solid(colour)
    wave = np.sin(np.arange(S) / S * 2 * math.pi * 24)
    img = img * (1 + 0.28 * wave)[None, :, None]
    patchy = noise(seed, 128) * 0.55 + noise(seed + 1, 32) * 0.3 + noise(seed + 2, 4) * 0.15
    img = mix(img, "#59311f", np.clip((patchy - 0.62) * 3, 0, 0.75))
    img = mix(img, "#3f2a20", streaks(seed + 5, 3) * 0.35 * noise(seed + 6, 64))
    return np.clip(img, 0, 1)


def tex_steel():
    img = solid("#394047") + (noise(41, 2)[:, :, None] - 0.5) * 0.05
    img = mix(img, "#59483D", (fbm(42) - 0.58) * 3.5)
    return mix(img, "#22262a", streaks(43) * 0.4)


def tex_rust():
    img = solid("#59483D") + (noise(51, 4)[:, :, None] - 0.5) * 0.2
    img = mix(img, "#7a4527", (fbm(52) - 0.5) * 2.5)
    return mix(img, "#2c2420", (fbm(55) - 0.6) * 3)


def window(lit, seed):
    """One window: frame, mullions; a lit one shows shelves and a figure-shaped shadow, a dark one cracked glass."""
    r = rnd(seed)
    if lit:
        img = solid("#FFC98A") * (0.55 + 0.45 * np.linspace(1, 0.55, S)[:, None, None])
        for y in (int(S * 0.35), int(S * 0.62)):
            img[y:y + 6, 20:S - 20] *= 0.45
            for x in range(24, S - 30, 26):
                h = r.integers(14, 36)
                img[y - h:y, x:x + r.integers(10, 20)] *= r.uniform(0.4, 0.75)
        img[:int(S * r.uniform(0.0, 0.45)), :] *= 0.55  # a half-drawn blind
    else:
        img = solid("#151A1F") + (fbm(seed)[:, :, None] - 0.5) * 0.08
        sky = np.linspace(0.12, 0.0, S)[:, None]
        img = mix(img, "#4a5a6a", sky * np.ones((S, S)))
        if r.random() < 0.55:
            img = mix(img, "#8d9aa3", cracks(seed + 1, 3) * 0.3)
        if r.random() < 0.3:  # boarded
            for y in range(30, S - 30, 62):
                img[y:y + 44, 10:S - 10] = np.array([0.23, 0.18, 0.13]) * (0.8 + 0.4 * noise(seed + 2, 4)[y:y + 44, 10:S - 10])[:, :, None]
    for x in (0, S // 2 - 4, S - 10):
        img[:, x:x + 10] = 0.10
    for y in (0, int(S * 0.45), S - 10):
        img[y:y + 10, :] = 0.10
    return np.clip(img, 0, 1)


def tex_glass():
    """Curtain wall of a working tower: dark blue glass in a fine grid, a few bays lit cyan-white."""
    img = solid("#1b2833") + (fbm(61)[:, :, None] - 0.5) * 0.05
    r = rnd(62)
    cell = S // 8
    for i in range(8):
        for j in range(8):
            if r.random() < 0.16:
                img[i * cell:(i + 1) * cell, j * cell:(j + 1) * cell] = np.array([0.55, 0.85, 0.86]) * r.uniform(0.5, 0.95)
    for k in range(0, S, cell):
        img[k:k + 3, :] = 0.35
        img[:, k:k + 2] = 0.30
    return img


def tex_lot():
    """A cleared lot: broken slab, packed dirt and gravel. Quiet on purpose: a repeating blotch reads as wallpaper."""
    img = solid("#3f4346") + (noise(36, 2)[:, :, None] - 0.5) * 0.12
    img = mix(img, "#47413a", (noise(38, 16) * 0.55 + noise(37, 8) * 0.45 - 0.5) * 1.6)
    img = mix(img, "#46503a", (noise(40, 4) * noise(44, 32) - 0.45) * 2.5)
    return mix(img, "#202326", cracks(45, 16) * 0.55)


def tex_yellow():
    img = solid("#b58a2c") + (noise(93, 2)[:, :, None] - 0.5) * 0.2
    return mix(img, "#3a3e44", (fbm(94) - 0.5) * 2.2)


def tex_brass():
    """Anodised metal that still gets cleaned."""
    img = solid("#8d6f3c") + (noise(95, 2)[:, :, None] - 0.5) * 0.06
    return np.clip(mix(img, "#6b5330", streaks(96, 3) * 0.3), 0, 1)


def tex_car(colour, seed):
    """Paint that is looked after about as well as its owner can afford."""
    img = solid(colour) + (noise(seed, 2)[:, :, None] - 0.5) * 0.03
    return np.clip(mix(img, "#3b3430", (fbm(seed + 1) - 0.66) * 1.6), 0, 1)


def tex_shutter():
    img = solid("#58606a") * (1 + 0.22 * np.sin(np.arange(S) / S * 2 * math.pi * 14))[:, None, None]
    img = mix(img, "#59483D", (fbm(71) - 0.52) * 3)
    img = mix(img, "#2e2a2a", streaks(72, 5) * 0.5)
    return np.clip(img, 0, 1)


def tex_glyphs(colour, seed):
    """A sign in an unreadable script: blocks and strokes, never blank."""
    r = rnd(seed)
    img = solid("#14181c")
    on = np.zeros((S, S))
    for row in range(3):
        x = 14
        while x < S - 40:
            w = r.integers(22, 36)
            y = 30 + row * 76
            for _ in range(r.integers(4, 7)):
                if r.random() < 0.5:
                    yy = y + r.integers(0, 44)
                    on[yy:yy + 7, x:x + w] = 1
                else:
                    xx = x + r.integers(0, w - 5)
                    on[y:y + r.integers(20, 50), xx:xx + 7] = 1
            x += w + 12
    on[:8, :] = on[-8:, :] = on[:, :8] = on[:, -8:] = 1
    return mix(img, colour, on)


def tex_hazard():
    y, x = np.mgrid[0:S, 0:S]
    img = solid("#c99a2e")
    img = mix(img, "#1c1e20", (((x + y) // 40) % 2).astype(float))
    return mix(img, "#59483D", (fbm(81) - 0.6) * 3)


def tex_paint():
    img = solid("#b9bbb2") + (noise(91, 2)[:, :, None] - 0.5) * 0.15
    return mix(img, "#3a3e44", (fbm(92) - 0.45) * 2.2)


def tex_tarp(colour, seed):
    img = solid(colour) + (noise(seed, 16)[:, :, None] - 0.5) * 0.25
    return mix(img, "#22262a", (fbm(seed + 1) - 0.6) * 2)


# name: (generator, metres per texture tile, roughness, emission strength)
TEXTURES = {
    "asphalt": (tex_asphalt, 6.0, 0.22, 0),
    "paving": (tex_paving, 3.2, 0.42, 0),
    "lot": (tex_lot, 9.0, 0.92, 0),
    "yellow": (tex_yellow, 2.0, 0.8, 0),
    "brass": (tex_brass, 3.0, 0.35, 0),
    "concrete": (tex_concrete, 4.0, 0.9, 0),
    "panel": (tex_panel, 6.4, 0.9, 0),
    "steel": (tex_steel, 2.0, 0.55, 0),
    "rust": (tex_rust, 2.0, 0.8, 0),
    "iron_red": (lambda: tex_corrugated("#6b3a2e", 101), 3.6, 0.65, 0),
    "iron_green": (lambda: tex_corrugated("#4f6152", 111), 3.6, 0.65, 0),
    "iron_blue": (lambda: tex_corrugated("#3d5466", 121), 3.6, 0.65, 0),
    "iron_grey": (lambda: tex_corrugated("#7a7e80", 131), 3.6, 0.6, 0),
    "win_lit": (lambda: window(True, 141), 0, 0.3, 0.9),
    "win_lit_b": (lambda: window(True, 151), 0, 0.3, 0.7),
    "win_dark": (lambda: window(False, 161), 0, 0.15, 0),
    "win_dark_b": (lambda: window(False, 171), 0, 0.15, 0),
    "glass": (tex_glass, 12.0, 0.12, 0.55),
    "shutter": (tex_shutter, 2.5, 0.6, 0),
    "sign_cyan": (lambda: tex_glyphs("#00D9D0", 181), 0, 0.4, 1.3),
    "sign_magenta": (lambda: tex_glyphs("#F05BCE", 191), 0, 0.4, 1.3),
    "sign_amber": (lambda: tex_glyphs("#FF9D43", 201), 0, 0.4, 1.1),
    "sign_dead": (lambda: tex_glyphs("#5d5a52", 211), 0, 0.6, 0),
    "hazard": (tex_hazard, 1.0, 0.8, 0),
    "paint": (tex_paint, 2.0, 0.8, 0),
    "tarp_blue": (lambda: tex_tarp("#2f5266", 221), 2.0, 0.9, 0),
    "tarp_ochre": (lambda: tex_tarp("#8a6a32", 231), 2.0, 0.9, 0),
    "black": (lambda: solid("#14161a"), 1.0, 0.7, 0),
}
# painted by megacity_art: nothing tiles, each card shows one whole picture
TEXTURES.update({f"board_{k}": (lambda k=k: art.board(k), 0, 0.4, 1.2) for k in art.BOARDS})
TEXTURES.update({f"blade_{k}": (lambda k=k: art.blade(k), 0, 0.4, 1.2) for k in art.BLADES})
TEXTURES.update({f"ad_{k}": (lambda k=k: art.ad(k), 0, 0.3, 1.3) for k in art.ADS})
TEXTURES.update({f"mural_{k}": (lambda k=k: art.mural(k, np.kron(fbm(401), np.ones((2, 2)))), 0, 0.9, 0) for k in art.MURALS})
TEXTURES.update({f"shop_{k}": (lambda k=k: art.interior(k), 0, 0.3, 0.9) for k in art.INTERIORS})
TEXTURES.update({k: (lambda k=k: art.facade(k, np.kron(fbm(len(k) * 31), np.ones((2, 2))),
                                            np.kron(streaks(len(k) * 7, 4), np.ones((2, 2)))), 0, 0.85, 1.6)
                 for k in art.FACADE_STYLES})
FACADES = set(art.FACADE_STYLES)
CAR_PAINTS = {"red": "#8e2f2a", "blue": "#2c4f74", "teal": "#1f6a68", "cream": "#c9c2ac", "black": "#1b1d22",
              "green": "#4d5f43", "yellow": "#c79a24", "grey": "#6d737a"}
TEXTURES.update({f"car_{k}": (lambda v=v, i=i: tex_car(v, 500 + i * 3), 2.0, 0.22, 0) for i, (k, v) in enumerate(CAR_PAINTS.items())})
GLOWS = {"glow_amber": ("#FF8C38", 4.0), "glow_cyan": ("#00D9D0", 2.5), "glow_red": ("#E04A3A", 3.0),
         "glow_warm": ("#FFC98A", 2.0), "glow_green": ("#C7FF48", 2.0)}


_SAVED = set()


def save_texture(name, pixels=None):
    path = TEX_DIR / f"{name}.jpg"
    if name in _SAVED:  # once a run: a texture from an older run may be out of date
        return path
    img = np.clip(TEXTURES[name][0]() if pixels is None else pixels, 0, 1)
    high, wide = img.shape[:2]
    rgba = np.ones((high, wide, 4), dtype=np.float32)
    rgba[:, :, :3] = img[::-1]  # Blender's rows run bottom up
    out = bpy.data.images.new(name, wide, high, alpha=True)
    out.pixels.foreach_set(rgba.ravel())
    out.filepath_raw = str(path)
    out.file_format = "JPEG"
    TEX_DIR.mkdir(parents=True, exist_ok=True)
    out.save()
    bpy.data.images.remove(out)
    _SAVED.add(name)
    return path


def material(name):
    found = bpy.data.materials.get(name)
    if found:
        return found
    mat = bpy.data.materials.new(name)
    mat.use_nodes = True
    nodes, links = mat.node_tree.nodes, mat.node_tree.links
    shader = nodes["Principled BSDF"]
    if name in GLOWS:
        colour, strength = GLOWS[name]
        c = [(int(colour[i:i + 2], 16) / 255) ** 2.2 for i in (1, 3, 5)]
        shader.inputs["Base Color"].default_value = (0, 0, 0, 1)
        shader.inputs["Emission Color"].default_value = (*c, 1)
        shader.inputs["Emission Strength"].default_value = strength
        return mat
    _, _, rough, glow = TEXTURES[name]
    if name in FACADES:
        base, emit = TEXTURES[name][0]()
        shader.inputs["Roughness"].default_value = rough
        for socket, key, pixels in (("Base Color", name, base), ("Emission Color", name + "_light", emit)):
            tex = nodes.new("ShaderNodeTexImage")
            tex.image = bpy.data.images.load(str(save_texture(key, pixels) if key != name else save_texture(name, pixels)), check_existing=True)
            links.new(tex.outputs["Color"], shader.inputs[socket])
        shader.inputs["Emission Strength"].default_value = glow
        return mat
    tex = nodes.new("ShaderNodeTexImage")
    tex.image = bpy.data.images.load(str(save_texture(name)), check_existing=True)
    links.new(tex.outputs["Color"], shader.inputs["Base Color"])
    shader.inputs["Roughness"].default_value = rough
    if glow:
        links.new(tex.outputs["Color"], shader.inputs["Emission Color"])
        shader.inputs["Emission Strength"].default_value = glow
    return mat


# ------------------------------------------------------------------ geometry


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


# ------------------------------------------------------------------ pieces of a building

FLOOR = 3.2
GROUND_FLOOR = 4.0


def ac_unit(m, x, y, z, facing_sign=-1):
    m.box((x, y + facing_sign * 0.2, z), (0.9, 0.4, 0.55), "iron_grey")
    m.box((x, y + facing_sign * 0.41, z), (0.5, 0.02, 0.42), "black")
    m.rod((x + 0.4, y + facing_sign * 0.1, z - 0.27), (x + 0.4, y + facing_sign * 0.02, z - 1.6), 0.025, "black", 5)


def facade(m, w, y, floors, base, facing, lit_chance, wall, damage_from=99):
    """Windows, sills and the odd AC unit on one face. `y` is the face's plane; facing is front or back."""
    sign = -1 if facing == "front" else 1
    bays = max(2, int(w // 2.3))
    pitch = w / bays
    for f in range(floors):
        z = base + f * FLOOR + 1.75
        for b in range(bays):
            x = -w / 2 + (b + 0.5) * pitch
            lit = m.rng.random() < lit_chance and f < damage_from
            mat = m.rng.choice(["win_lit", "win_lit_b"]) if lit else m.rng.choice(["win_dark", "win_dark_b"])
            if f >= damage_from and m.rng.random() < 0.6:
                m.panel("black", (x, y + sign * 0.02, z), 1.3, 1.55, facing)
                m.box((x, y + sign * 0.03, z + 1.1), (1.5, 0.05, m.rng.uniform(0.4, 0.9)), "black")  # soot
                continue
            m.panel(mat, (x, y + sign * 0.02, z), 1.3, 1.55, facing)
            m.box((x, y + sign * 0.10, z - 0.84), (1.5, 0.2, 0.09), "concrete")
            m.box((x, y + sign * 0.06, z + 0.83), (1.46, 0.12, 0.12), wall)
            roll = m.rng.random()
            if roll < 0.16:
                ac_unit(m, x + 0.1, y, z - 1.17, sign)
            elif roll < 0.24:
                m.box((x, y + sign * 0.07, z + 0.35), (1.34, 0.04, 0.8), m.rng.choice(["tarp_blue", "tarp_ochre", "iron_red"]), tilt=sign * -6)


def balcony(m, x, y, z, width):
    m.box((x, y - 0.5, z), (width, 1.0, 0.14), "concrete")
    for i in range(int(width / 0.3) + 1):
        px = x - width / 2 + i * width / int(width / 0.3)
        m.rod((px, y - 0.98, z + 0.07), (px, y - 0.98, z + 1.0), 0.015, "rust", 4)
    m.rod((x - width / 2, y - 0.98, z + 1.0), (x + width / 2, y - 0.98, z + 1.0), 0.03, "rust", 5)


def roof_kit(m, w, d, top, seed_bias):
    for side, x, y, sx, sy in (("s", 0, -d / 2 + 0.12, w, 0.24), ("n", 0, d / 2 - 0.12, w, 0.24),
                               ("w", -w / 2 + 0.12, 0, 0.24, d - 0.48), ("e", w / 2 - 0.12, 0, 0.24, d - 0.48)):
        m.box((x, y, top + 0.4), (sx, sy, 0.8), "concrete")
    r = m.rng
    # stair head
    m.box((w / 2 - 1.6, d / 2 - 1.8, top + 1.25), (2.4, 2.6, 2.5), "panel", top="steel")
    m.panel("shutter", (w / 2 - 1.6, d / 2 - 3.11, top + 1.0), 0.9, 2.0)
    # water tank on legs
    tx, ty = -w / 2 + 1.7, d / 2 - 1.9
    for dx in (-0.7, 0.7):
        for dy in (-0.7, 0.7):
            m.rod((tx + dx, ty + dy, top), (tx + dx, ty + dy, top + 1.4), 0.06, "rust", 6)
    m.rod((tx, ty, top + 1.4), (tx, ty, top + 3.0), 1.0, "rust", 12)
    m.rod((tx, ty, top + 3.0), (tx, ty, top + 3.3), 0.55, "steel", 12)
    # solar, leaning south
    for i in range(r.randint(2, 4)):
        px = -w / 2 + 1.2 + i * 1.7
        if px < w / 2 - 1.0:
            m.box((px, -d / 2 + 1.6, top + 0.6), (1.5, 1.2, 0.06), "glass", tilt=22)
            m.rod((px, -d / 2 + 2.0, top), (px, -d / 2 + 2.0, top + 0.8), 0.04, "steel", 5)
    # mast, dish, loose cable
    mx = r.uniform(-1.0, 1.0)
    m.rod((mx, 0, top), (mx, 0, top + 4.5 + seed_bias), 0.05, "steel", 6)
    for k in (2.6, 3.4, 4.2):
        m.rod((mx - 0.5, 0, top + k), (mx + 0.5, 0, top + k), 0.02, "steel", 4)
    m.box((mx, 0, top + 4.6 + seed_bias), (0.14, 0.14, 0.14), "glow_red")
    m.rod((mx + 1.5, 0.4, top + 0.9), (mx + 1.5, -0.1, top + 1.3), 0.55, "iron_grey", 14)
    m.rod((mx + 1.5, 0.5, top), (mx + 1.5, 0.4, top + 0.9), 0.06, "steel", 6)


def shopfront(m, w, d, kind, ox):
    """One shop of the street level: what is behind the glass, the board over it and what stands out front."""
    y = -d / 2
    r = m.rng
    for x in (ox - w / 2 + 0.25, ox + w / 2 - 0.25):
        m.box((x, y - 0.06, GROUND_FLOOR / 2), (0.5, 0.14, GROUND_FLOOR), r.choice(["concrete", "panel", "steel"]))
    inner = w - 1.0
    door_w = 1.3
    door_x = ox - inner / 2 + door_w / 2 + 0.1
    m.panel("black", (door_x, y - 0.01, 1.2), door_w, 2.4)
    m.box((door_x, y - 0.05, 2.45), (door_w + 0.2, 0.12, 0.12), "steel")
    rest = inner - door_w - 0.5
    rx = door_x + door_w / 2 + 0.3 + rest / 2
    m.box((ox, y - 0.09, 3.45), (w - 1.1, 0.16, 0.8), "black")
    if kind == "shut":
        m.panel("shutter", (rx, y - 0.03, 1.45), rest, 2.9)
        m.panel("mural_tags", (rx, y - 0.05, 1.4), rest - 0.4, 2.2)
        m.box((rx, y - 0.08, 2.95), (rest + 0.2, 0.2, 0.3), "steel")
    else:
        inside = SHOPS[kind]
        m.panel("shop_" + inside, (rx, y - 0.02, 1.55), rest, 2.3)
        m.panel("board_" + kind, (ox, y - 0.19, 3.45), min(w - 1.3, 4.6), 0.82)
        if kind in ("noodle", "bar", "moss"):  # a counter, stools and lanterns
            m.box((rx, y - 0.35, 0.5), (rest, 0.7, 1.0), "rust" if kind == "noodle" else "black", top="steel")
            for i in range(3):
                sx = rx - rest / 2 + (i + 0.5) * rest / 3
                m.rod((sx, y - 1.05, 0.0), (sx, y - 1.05, 0.62), 0.05, "steel", 5)
                m.rod((sx, y - 1.05, 0.62), (sx, y - 1.05, 0.7), 0.2, "iron_red", 8)
                m.rod((sx, y - 0.9, 2.45), (sx, y - 0.9, 2.85), 0.17, "glow_warm" if kind == "moss" else "glow_red", 8)
        elif kind in ("pawn", "cells"):  # bars over the glass
            for i in range(9):
                gx = rx - rest / 2 + i * rest / 8
                m.rod((gx, y - 0.1, 0.35), (gx, y - 0.1, 2.75), 0.02, "black", 4)
            m.box((rx, y - 0.1, 0.22), (rest, 0.25, 0.44), "hazard")
        else:
            m.box((rx, y - 0.12, 0.22), (rest, 0.25, 0.44), "steel")
    style = r.choice(["flat", "flat", "curve", "none"])
    cloth = r.choice(["iron_grey", "iron_red", "tarp_blue", "tarp_ochre", "iron_green"])
    if style == "flat":
        m.box((ox, y - 0.6, 2.98), (w - 0.6, 1.2, 0.07), cloth, tilt=r.uniform(6, 16))
    elif style == "curve":
        for k, (off, z) in enumerate(((0.25, 3.0), (0.65, 2.88), (1.0, 2.66))):
            m.box((ox, y - off, z), (w - 0.7, 0.45, 0.06), cloth, tilt=10 + k * 18)
    m.box((ox, y - 0.15, 0.06), (w - 0.6, 0.4, 0.12), "paving")
    m.rod((ox + w / 2 - 0.55, y - 0.14, 1.0), (ox + w / 2 - 0.55, y - 0.14, 7.4), 0.03, "black", 5)


# what is behind the glass of each kind of shop
SHOPS = {"noodle": "noodle", "clinic": "clinic", "pawn": "goods", "optics": "screens", "moss": "goods",
         "cells": "goods", "sleep": "red", "bar": "red", "repair": "goods", "games": "screens"}

BAY, TILE = 19.2, 25.6  # metres covered by one facade texture, across and up


def skin(m, mat, cx, cy, w, d, z0, z1):
    """Four walls of facade between two heights, each face starting at its own bay so no two line up."""
    x0, x1, y0, y1 = cx - w / 2, cx + w / 2, cy - d / 2, cy + d / 2
    for a, b in (((x0, y0), (x1, y0)), ((x1, y0), (x1, y1)), ((x1, y1), (x0, y1)), ((x0, y1), (x0, y0))):
        u, v = m.rng.randrange(8) / 8, m.rng.randrange(8) / 8
        du, dv = math.dist(a, b) / BAY, (z1 - z0) / TILE
        m.quad(mat, [Vector((*a, z0)), Vector((*b, z0)), Vector((*b, z1)), Vector((*a, z1))],
               [(u, v), (u + du, v), (u + du, v + dv), (u, v + dv)])


def drum(m, mat, cx, cy, radius, z0, z1, sides=16):
    """A round tower: facade wrapped about it, and a lid."""
    ring = [(cx + math.cos(i / sides * math.tau) * radius, cy + math.sin(i / sides * math.tau) * radius) for i in range(sides)]
    u, dv = 0.0, (z1 - z0) / TILE
    for a, b in zip(ring, ring[1:] + ring[:1]):
        du = math.dist(a, b) / BAY
        m.quad(mat, [Vector((*a, z0)), Vector((*b, z0)), Vector((*b, z1)), Vector((*a, z1))],
               [(u, 0), (u + du, 0), (u + du, dv), (u, dv)])
        u += du
    m.rod((cx, cy, z1 - 0.1), (cx, cy, z1 + 0.5), radius + 0.25, "concrete", sides)


def screen(m, tex, x, y, z, w, h):
    m.box((x, y + 0.2, z), (w + 0.4, 0.3, h + 0.4), "steel")
    m.panel(tex, (x, y, z), w, h)
    for sx in (-w / 2, w / 2):
        m.rod((x + sx, y + 0.3, z + h / 2), (x + sx, y + 1.6, z + h / 2 + 1.0), 0.07, "steel", 5)


def on_side(m, tex, side, x, y, z, w, h):
    """A picture flat on an east (+1) or west (-1) face."""
    m.box((x + side * 0.2, y, z), (0.25, w + 0.3, h + 0.3), "black")
    m.panel(tex, (x + side * 0.34, y, z), w, h, "right" if side > 0 else "left")


def blade_sign(m, key, x, y, z, width=1.1):
    """A sign hung out from the wall on brackets, readable from both ways along the street. `z` is its foot."""
    word, _, _, mark, strange = art.BLADES[key]
    high = width * ((112 if mark else 24) + (5 if strange else len(word)) * 92 + 24) / 112
    out = width / 2 + 0.25
    m.box((x, y - out, z + high / 2), (0.16, width + 0.12, high + 0.15), "black")
    m.panel("blade_" + key, (x - 0.1, y - out, z + high / 2), width, high, "left")
    m.panel("blade_" + key, (x + 0.1, y - out, z + high / 2), width, high, "right")
    for k in (0.1, high - 0.1):
        m.rod((x, y, z + k), (x, y - 0.3, z + k), 0.05, "steel", 5)


def pipes(m, xs, y, z0, z1, mats=("rust", "steel")):
    for x in xs:
        m.rod((x, y, z0), (x, y, z1), m.rng.uniform(0.12, 0.3), m.rng.choice(mats), 8)
        z = z0 + 2.0
        while z < z1:
            m.box((x, y + 0.15, z), (0.75, 0.3, 0.14), "steel")
            z += m.rng.uniform(3.0, 6.0)


def cables(m, w, y, z0, z1, n):
    r = m.rng
    for _ in range(n):
        x, z = r.uniform(-w / 2, w / 2), r.uniform(z0, z1)
        m.rod((x, y, z), (x + r.uniform(-5, 5), y, z - r.uniform(0.5, 3)), 0.03, "black", 4)


def fire_stair(m, side, x, y, z0, floors):
    """A zig-zag stair up an east or west face."""
    for f in range(floors):
        z = z0 + f * FLOOR
        way = 1 if f % 2 else -1
        m.box((x + side * 0.65, y, z), (1.3, 6.0, 0.1), "steel")
        for k in range(8):
            m.box((x + side * 0.65, y + way * (-2.0 + k * 0.57), z + (k + 1) * FLOOR / 9), (1.1, 0.34, 0.08), "rust")
        m.rod((x + side * 1.28, y - 3.0, z + 1.0), (x + side * 1.28, y + 3.0, z + 1.0), 0.03, "rust", 4)
        for yy in (-3.0, 0.0, 3.0):
            m.rod((x + side * 1.28, y + yy, z), (x + side * 1.28, y + yy, z + 1.0), 0.025, "rust", 4)


def mast(m, x, y, z, high):
    m.rod((x, y, z), (x, y, z + high), 0.12, "steel", 6)
    for k in (0.45, 0.62, 0.8):
        m.rod((x - 0.7, y, z + high * k), (x + 0.7, y, z + high * k), 0.03, "steel", 4)
    m.box((x, y, z + high), (0.35, 0.35, 0.35), "glow_red")


def tank(m, x, y, z, radius, high):
    for dx in (-0.7, 0.7):
        for dy in (-0.7, 0.7):
            m.rod((x + dx * radius, y + dy * radius, z), (x + dx * radius, y + dy * radius, z + 1.4), 0.08, "rust", 6)
    m.rod((x, y, z + 1.4), (x, y, z + 1.4 + high), radius, "rust", 12)
    m.rod((x, y, z + 1.4 + high), (x, y, z + 1.8 + high), radius * 0.55, "steel", 12)


def street_level(m, w, d, shops):
    m.box((0, 0.3, GROUND_FLOOR / 2), (w - 0.2, d - 0.6, GROUND_FLOOR), "concrete", faces=("front", "back", "left", "right"))
    m.box((0, 0, GROUND_FLOOR + 0.2), (w, d, 0.4), "concrete")  # the lid the cutaway leaves
    if m.far:
        return
    bay = w / len(shops)
    for i, kind in enumerate(shops):
        shopfront(m, bay, d - 0.6, kind, -w / 2 + (i + 0.5) * bay)
    m.box((0, -d / 2 + 0.3, GROUND_FLOOR + 0.3), (w + 0.3, 1.6, 0.6), "concrete")
    # the flanks of the street level: painted over, and a vent
    for side in (-1, 1):
        x = side * (w / 2 - 0.08)
        for y in (-d / 4, d / 5):
            m.panel("mural_tags", (x + side * 0.02, y, 1.9), 6.0, 3.4, "right" if side > 0 else "left")
        m.box((x + side * 0.3, d / 2 - 4, 2.6), (0.6, 2.4, 1.2), "iron_grey")


def slab(m, mat, cx, cy, w, d, z0, z1):
    """A plain volume with a lid and a low parapet."""
    skin(m, mat, cx, cy, w, d, z0, z1)
    m.box((cx, cy, z0), (w + 0.3, d + 0.3, 0.35), "concrete")
    m.box((cx, cy, z1), (w + 0.2, d + 0.2, 0.6), "concrete")


OUTLINES = {
    "rect": [(-0.5, 0), (0.5, 0), (0.5, 1), (-0.5, 1)],
    "arch": [(-0.5, 0), (0.5, 0)] + [(0.5 * math.cos(a), 0.66 + 0.34 * math.sin(a)) for a in np.linspace(0, math.pi, 9)],
    "lancet": [(-0.5, 0), (0.5, 0), (0.5, 0.6), (0.3, 0.86), (0, 1), (-0.3, 0.86), (-0.5, 0.6)],
    "round": [(0.5 * math.cos(a), 0.5 + 0.5 * math.sin(a)) for a in np.linspace(0, math.tau, 17)[:-1]],
    "trapezoid": [(-0.5, 0), (0.5, 0), (0.28, 1), (-0.28, 1)],
}


def shaped_window(m, kind, x, y, z, w, h, lit, frame="paint"):
    """A window standing proud of a front wall, its glass and frame in its own shape. `z` is the sill."""
    pts = [(x + u * w, z + v * h) for u, v in OUTLINES[kind]]
    mat = m.rng.choice(["win_lit", "win_lit_b"]) if lit else m.rng.choice(["win_dark", "win_dark_b"])
    bm = m._bm(mat)
    face = bm.faces.new([bm.verts.new((px, y - 0.06, pz)) for px, pz in pts])
    layer = bm.loops.layers.uv.active
    for loop, (px, pz) in zip(face.loops, pts):
        loop[layer].uv = ((px - x) / w + 0.5, (pz - z) / h)
    for (ax, az), (bx, bz) in zip(pts, pts[1:] + pts[:1]):
        m.rod((ax, y - 0.09, az), (bx, y - 0.09, bz), 0.07, frame, 4)
    m.box((x, y - 0.14, z - 0.06), (w + 0.3, 0.26, 0.1), "concrete")


def shaped_floors(m, kind, w, y, base, floors, bays, ww, wh, lit_chance, frame="paint"):
    for f in range(floors):
        for b in range(bays):
            x = -w / 2 + (b + 0.5) * w / bays
            shaped_window(m, kind, x, y, base + f * FLOOR + 0.75, ww, wh, m.rng.random() < lit_chance, frame)


# ------------------------------------------------------------------ what moves

def prism(m, mat, profile, width, x=0.0):
    """A side profile of (along, up) points, counter-clockwise seen from the east, drawn out to a width."""
    left = [Vector((x - width / 2, a, u)) for a, u in profile]
    right = [Vector((x + width / 2, a, u)) for a, u in profile]
    bm = m._bm(mat)
    for ring in (list(reversed(left)), right):
        bm.faces.new([bm.verts.new(p) for p in ring])
    for i in range(len(profile)):
        j = (i + 1) % len(profile)
        m.quad(mat, [left[i], left[j], right[j], right[i]])


def wheels(m, width, ys, radius=0.34):
    for x in (-width / 2 + 0.1, width / 2 - 0.1):
        for y in ys:
            m.rod((x - 0.13, y, radius), (x + 0.13, y, radius), radius, "black", 12)
            m.rod((x - 0.14, y, radius), (x + 0.14, y, radius), radius * 0.45, "steel", 8)


def lamps(m, width, front, back, z):
    """Head lamps forward (-Y), tail lamps behind."""
    for x in (-width / 2 + 0.3, width / 2 - 0.3):
        m.box((x, front - 0.02, z), (0.34, 0.05, 0.12), "glow_warm")
        m.box((x, back + 0.02, z), (0.34, 0.05, 0.12), "glow_red")


def car(name, body, style, seed):
    m = Model(seed)
    if style == "hatch":
        w, l = 1.75, 3.5
        prism(m, body, [(-1.75, 0.34), (1.75, 0.34), (1.75, 1.0), (1.55, 1.55), (-0.35, 1.6), (-1.0, 1.0), (-1.75, 0.82)], w)
        prism(m, "black", [(-0.92, 1.03), (1.5, 1.03), (1.4, 1.46), (-0.36, 1.5)], w + 0.03)
    elif style == "sedan":
        w, l = 1.85, 4.6
        prism(m, body, [(-2.3, 0.34), (2.3, 0.34), (2.3, 0.95), (1.45, 1.0), (0.9, 1.45), (-0.55, 1.47), (-1.2, 0.98), (-2.3, 0.78)], w)
        prism(m, "black", [(-1.08, 1.0), (1.3, 1.0), (0.82, 1.37), (-0.55, 1.39)], w + 0.03)
    else:  # a low wedge somebody keeps polished
        w, l = 1.95, 4.4
        prism(m, body, [(-2.2, 0.3), (2.2, 0.3), (2.2, 0.98), (1.2, 1.06), (0.2, 1.22), (-0.4, 1.18), (-2.2, 0.55)], w)
        prism(m, "black", [(-0.85, 0.99), (1.05, 1.05), (0.2, 1.245), (-0.38, 1.21)], w + 0.03)
        m.box((0, 2.0, 1.2), (w, 0.4, 0.06), body)
        for x in (-w / 2 - 0.01, w / 2 + 0.01):
            m.box((x, 0, 0.45), (0.03, l * 0.55, 0.05), "glow_cyan")
    wheels(m, w, (-l * 0.3, l * 0.3))
    lamps(m, w, -l / 2, l / 2, 0.7)
    m.save(name)


def van(name, body, seed, taxi=False):
    m = Model(seed)
    w, l = 2.0, 4.8
    prism(m, body, [(-2.4, 0.4), (2.4, 0.4), (2.4, 2.3), (-1.4, 2.35), (-2.0, 1.55), (-2.4, 1.3)], w)
    prism(m, "black", [(-2.08, 1.45), (-1.2, 1.45), (-1.2, 2.1), (-1.62, 2.1)], w + 0.03)
    if taxi:
        prism(m, "black", [(-1.0, 1.45), (1.9, 1.45), (1.9, 2.05), (-1.0, 2.05)], w + 0.03)
        m.box((0, -0.3, 2.5), (0.9, 0.35, 0.22), "glow_warm")
    else:
        for x in (-w / 2 - 0.02, w / 2 + 0.02):
            m.panel("board_repair" if seed % 2 else "board_noodle", (x, 0.6, 1.5), 2.6, 0.55, "right" if x > 0 else "left")
        m.box((0, 0.4, 2.42), (1.6, 2.4, 0.1), "steel")
    wheels(m, w, (-1.6, 1.6), 0.38)
    lamps(m, w, -l / 2, l / 2, 0.75)
    m.save(name)


def truck(name, seed):
    m = Model(seed)
    w = 2.4
    prism(m, "car_teal", [(-3.9, 0.55), (-1.9, 0.55), (-1.9, 3.0), (-3.3, 3.0), (-3.9, 2.0)], w)
    prism(m, "black", [(-3.82, 2.02), (-2.6, 2.02), (-2.6, 2.75), (-3.36, 2.75)], w + 0.03)
    m.box((0, 1.0, 0.8), (w - 0.3, 5.8, 0.3), "steel")
    m.box((0, 1.1, 2.15), (w, 5.4, 2.4), "iron_red" if seed % 2 else "iron_blue", top="rust")
    for x in (-w / 2 - 0.02, w / 2 + 0.02):
        m.panel("mural_tags", (x, 1.1, 2.1), 3.6, 1.8, "right" if x > 0 else "left")
    for x in (-w / 2 + 0.05, w / 2 - 0.05):
        m.rod((x, -1.75, 1.2), (x, -1.75, 3.5), 0.09, "rust", 8)
    wheels(m, w, (-3.0, 1.6, 3.0), 0.55)
    lamps(m, w, -3.9, 3.85, 0.9)
    m.save(name)


def bus(name, seed):
    m = Model(seed)
    w, l = 2.55, 10.0
    prism(m, "car_cream", [(-5.0, 0.45), (5.0, 0.45), (5.0, 3.05), (-4.6, 3.1), (-5.0, 2.5)], w)
    m.box((0, 0.1, 1.95), (w + 0.04, l - 1.0, 0.95), "win_lit")
    for i in range(7):
        m.box((0, -3.6 + i * 1.25, 1.95), (w + 0.07, 0.14, 0.98), "iron_grey")
    m.box((0, -l / 2 - 0.01, 1.95), (w - 0.3, 0.04, 1.0), "black")
    for x in (-w / 2 - 0.03, w / 2 + 0.03):
        m.box((x, 0, 1.2), (0.03, l - 0.4, 0.28), "iron_red")
    m.panel("board_cells", (0, -l / 2 - 0.05, 2.75), 1.7, 0.34)
    wheels(m, w, (-3.4, 3.2), 0.48)
    lamps(m, w, -l / 2, l / 2, 0.8)
    m.save(name)


def trike(name, seed):
    """A cargo tricycle with a motor bolted on: how most things are moved."""
    m = Model(seed)
    m.rod((-0.12, -1.2, 0.33), (0.12, -1.2, 0.33), 0.33, "black", 12)
    for x in (-0.62, 0.62):
        m.rod((x - 0.08, 0.7, 0.33), (x + 0.08, 0.7, 0.33), 0.33, "black", 12)
    m.rod((0, -1.2, 0.33), (0, -0.85, 1.15), 0.05, "steel", 5)
    m.rod((-0.3, -0.85, 1.15), (0.3, -0.85, 1.15), 0.035, "steel", 5)
    m.rod((0, -0.85, 0.6), (0, 0.3, 0.6), 0.06, "rust", 5)
    m.box((0, 0.7, 0.75), (1.2, 1.3, 0.5), "iron_blue", top="steel")
    for i in range(6):
        s = m.rng.uniform(0.25, 0.5)
        m.box((m.rng.uniform(-0.35, 0.35), m.rng.uniform(0.3, 1.1), 1.0 + s / 2), (s, s, s),
              m.rng.choice(["tarp_ochre", "rust", "iron_green", "tarp_blue"]), turn=m.rng.uniform(0, 90))
    m.box((0, -0.35, 1.05), (0.42, 0.3, 0.65), "iron_red", tilt=14)  # the rider
    m.box((0, -0.42, 1.55), (0.28, 0.28, 0.28), "black")
    for x in (-0.14, 0.14):
        m.rod((x, -0.25, 0.8), (x, -0.55, 0.3), 0.08, "black", 5)
    m.box((0, -1.4, 0.8), (0.18, 0.06, 0.12), "glow_warm")
    m.box((0, 1.37, 0.7), (0.5, 0.04, 0.08), "glow_red")
    m.save(name)


def av(name, body, seed):
    """A flying car, for those above the street."""
    m = Model(seed)
    prism(m, body, [(-2.6, 0.2), (1.8, 0.0), (2.6, 0.6), (1.6, 1.0), (0.4, 1.35), (-0.9, 1.2), (-2.6, 0.55)], 1.7)
    prism(m, "black", [(-1.55, 0.92), (0.95, 1.07), (0.38, 1.38), (-0.85, 1.23)], 1.73)
    for x in (-1.3, 1.3):
        for y in (-1.3, 1.5):
            m.box((x, y, 0.45), (0.8, 1.1, 0.34), "steel")
            m.box((x, y, 0.26), (0.55, 0.8, 0.05), "glow_cyan")
    lamps(m, 1.7, -2.6, 2.6, 0.45)
    m.box((0, 1.9, 1.1), (0.14, 0.14, 0.14), "glow_red")
    m.save(name)


def train(name, seed):
    """One car of the Line's city service, astride its beam; z = 0 is the top of the beam."""
    m = Model(seed)
    w, l = 2.5, 10.4
    prism(m, "car_cream", [(-5.2, 0.15), (5.2, 0.15), (5.2, 2.5), (4.5, 3.05), (-4.5, 3.05), (-5.2, 2.5)], w)
    m.box((0, 0, 1.75), (w + 0.04, l - 1.6, 0.9), "win_lit_b")
    for i in range(9):
        m.box((0, -4.2 + i * 1.05, 1.75), (w + 0.07, 0.12, 0.93), "paint")
    for x in (-w / 2 - 0.03, w / 2 + 0.03):
        m.box((x, 0, 0.95), (0.04, l - 0.3, 0.3), "iron_red")
        m.box((x * 0.82, 0, -0.35), (0.3, l - 1.0, 1.0), "steel")  # skirts round the beam
    for y in (-l / 2 - 0.02, l / 2 + 0.02):
        m.box((0, y, 1.9), (w - 0.6, 0.03, 0.8), "black")
    lamps(m, w, -l / 2 - 0.02, l / 2 + 0.02, 0.6)
    m.save(name)


def monorail():
    """26 m of the Line's viaduct over Cistern Street: two beams on a pylon that stands on the west footway."""
    m = Model(31)
    for x in (-1.75, 1.75):
        m.box((x, 0, 19.0), (0.85, 26.0, 0.8), "concrete")
        m.box((x, 0, 19.42), (0.3, 26.0, 0.06), "steel")
    m.box((-5.7, 0, 9.4), (0.8, 1.2, 18.8), "concrete")
    m.box((-5.7, 0, 0.5), (1.1, 1.5, 1.0), "concrete")
    m.box((-5.7, -0.62, 1.7), (0.82, 0.04, 1.0), "hazard")
    m.box((-1.7, 0, 18.3), (8.8, 1.0, 0.65), "concrete")
    m.rod((-5.4, 0, 14.5), (-2.0, 0, 18.0), 0.22, "steel", 8)
    m.box((-5.27, 0, 7.0), (0.06, 0.2, 2.6), "glow_cyan")
    m.save("monorail")


def station():
    """The platform east of the beams: canopy, edge lights, a board, and the stair tower down to the footway."""
    m = Model(32)
    m.box((4.6, 0, 19.3), (2.6, 24.0, 0.35), "concrete", top="paving")
    m.box((3.38, 0, 19.5), (0.12, 24.0, 0.06), "glow_amber")
    for y in range(-11, 12, 4):
        m.rod((5.7, y, 19.4), (5.7, y, 22.8), 0.08, "steel", 6)
        m.box((4.6, y, 22.75), (0.14, 0.14, 0.1), "glow_warm")
    m.box((4.7, 0, 22.95), (2.9, 24.4, 0.16), "iron_red", top="steel")
    m.box((5.85, 0, 20.0), (0.08, 24.0, 0.9), "panel")
    for y in (-6.0, 6.0):
        m.panel("board_sleep" if y < 0 else "board_optics", (5.8, y, 21.5), 4.0, 0.8, "left")
    m.box((5.1, 12.8, 10.0), (2.0, 1.8, 20.0), "steel")
    m.box((5.1, 11.88, 1.3), (1.2, 0.05, 2.5), "win_lit_b")
    for z in range(4, 19, 3):
        m.box((5.1, 11.88, z), (1.5, 0.04, 0.5), "glow_warm")
    m.panel("board_cells", (5.1, 11.82, 3.0), 1.8, 0.36)
    m.save("station")


# ------------------------------------------------------------------ eight kinds of block, none built like another

def tenement(m, w, d, h):
    """Old brick walk-ups grown upwards: cornices, iron balconies, fire stairs, laundry and water tanks."""
    r, front = m.rng, -d / 2
    mid, top = h * 0.42, h * 0.7
    slab(m, "facade_brick", 0, 0, w, d, GROUND_FLOOR + 0.4, mid)
    slab(m, "facade_ochre", -w * 0.2, d * 0.05, w * 0.55, d * 0.8, mid, h)
    slab(m, "facade_brick", w * 0.27, d * 0.12, w * 0.42, d * 0.66, mid, top)
    for z in (mid, top):
        m.box((0, front - 0.3, z - 0.2), (w + 0.8, 0.9, 0.5), "paint")
    tank(m, w * 0.27, d * 0.05, top + 0.3, 2.0, 3.0)
    tank(m, -w * 0.3, d * 0.2, h + 0.3, 1.5, 2.4)
    tank(m, -w * 0.05, -d * 0.15, h + 0.3, 1.1, 1.8)
    mast(m, -w * 0.2, 0, h, 11)
    for side in (-1, 1):
        fire_stair(m, side, side * w / 2, side * d * 0.18, GROUND_FLOOR + 1.0, int((mid - 8) // FLOOR))
        on_side(m, "mural_fish" if side > 0 else "ad_moss", side, side * w / 2, -d * 0.22, mid - 9.0, 8.0, 12.0)
    screen(m, "ad_tidewell", w * 0.27, d * 0.12 - d * 0.33 - 0.7, top - 8.0, 7.5, 10.0)
    if m.far:
        return
    for f in range(1, int((mid - GROUND_FLOOR) // FLOOR)):
        z = GROUND_FLOOR + f * FLOOR + 0.1
        for x in (-w * 0.28, w * 0.2):
            balcony(m, x + r.uniform(-1, 1), front, z, r.uniform(3.0, 5.0))
            if r.random() < 0.55:
                m.rod((x - 2, front - 1.0, z + 1.4), (x + 2, front - 1.0, z + 1.4), 0.012, "black", 4)
                for k in range(5):
                    m.box((x - 1.6 + k * 0.8, front - 1.0, z + 0.95), (0.55, 0.05, r.uniform(0.6, 0.9)),
                          r.choice(["tarp_blue", "tarp_ochre", "iron_red", "paint", "iron_green"]))
    shaped_floors(m, "arch", w - 1.0, front - 0.02, GROUND_FLOOR + 0.4, 3, 7, 1.25, 2.0, 0.45)
    for key, x in (("noodle", -w / 2 + 1.0), ("baths", -w * 0.08), ("loans", w / 2 - 1.0)):
        blade_sign(m, key, x, front, r.uniform(5.0, 7.0))


def hive(m, w, d, h):
    """A capsule stack: pods plugged into two cores, some pulled out, one core taller than the other."""
    r, front = m.rng, -d / 2
    slab(m, "facade_capsule", 0, d * 0.12, w * 0.62, d * 0.62, GROUND_FLOOR + 0.4, h * 0.86)
    for x, tall in ((-w * 0.22, h), (w * 0.22, h * 0.78)):
        m.box((x, -d * 0.22, GROUND_FLOOR + (tall - GROUND_FLOOR) / 2), (3.0, 4.0, tall - GROUND_FLOOR), "panel")
        mast(m, x, -d * 0.22, tall, 7)
        m.box((x, -d * 0.22 - 2.05, tall - 8), (0.25, 0.1, 14.0), "glow_amber")
        z = GROUND_FLOOR + 1.9
        while z < tall - 4:
            for dx, dy in ((-3.4, -1.0), (3.4, -1.0), (0.0, -3.6), (-3.4, 3.2), (3.4, 3.2)):
                if r.random() < 0.55:
                    cx, cy = x + dx + r.uniform(-0.3, 0.3), -d * 0.22 + dy
                    if abs(cx) > w / 2 - 1.6:
                        continue
                    mat = r.choice(["paint", "paint", "paint", "iron_grey", "iron_red", "tarp_ochre"])
                    m.box((cx, cy, z), (3.0, 3.0, 2.6), mat)
                    m.rod((cx, cy - 1.5, z), (cx, cy - 1.6, z), 0.9, "steel", 12)
                    m.rod((cx, cy - 1.6, z), (cx, cy - 1.64, z), 0.72, r.choice(["glow_warm", "black", "black"]), 12)
            z += 3.0
    for side in (-1, 1):
        on_side(m, "ad_halcyon" if side > 0 else "mural_face", side, side * w * 0.31, d * 0.12, h * 0.55, 10.0, 14.0)
        pipes(m, [side * w * 0.45], d * 0.3, GROUND_FLOOR, h * 0.4)
    if not m.far:
        blade_sign(m, "sleep", -w / 2 + 0.8, front, 6.0, 1.5)
        blade_sign(m, "hotel", w / 2 - 0.8, front, 9.0, 1.2)
        cables(m, w, front - 0.2, 6, h * 0.4, 20)


def corporate(m, w, d, h):
    """The one that still has money: bronze glass, gold fins, clean setbacks and a logo the whole street can see."""
    front = -d / 2
    m.box((0, 0, 7.2), (w, d, 5.6), "black")
    m.box((0, front - 0.6, 9.6), (w + 0.4, 1.4, 0.35), "brass")
    skin(m, "facade_bronze", 0, 0.6, w - 2.4, d - 3.0, 10.0, h * 0.62)
    skin(m, "facade_black", 0, 1.6, w - 6.0, d - 8.0, h * 0.62, h * 0.9)
    skin(m, "facade_bronze", 0, 2.4, w - 10.0, d - 14.0, h * 0.9, h)
    for z, fw, fd, cy in ((h * 0.62, w - 2.4, d - 3.0, 0.6), (h * 0.9, w - 6.0, d - 8.0, 1.6), (h, w - 10.0, d - 14.0, 2.4)):
        m.box((0, cy, z), (fw + 0.5, fd + 0.5, 0.8), "black")
        m.box((0, cy - fd / 2 - 0.3, z - 0.55), (fw + 0.5, 0.1, 0.25), "glow_warm")
    for i in range(6):
        x = -(w - 2.4) / 2 + i * (w - 2.4) / 5
        m.box((x, front + 0.55, (10.0 + h * 0.62) / 2), (0.22, 1.4, h * 0.62 - 10.0), "brass")
    for side in (-1, 1):
        x = side * (w / 2 - 1.2)
        for k in range(7):
            m.box((x + side * 0.4, -d * 0.38 + k * d * 0.13, (10.0 + h * 0.62) / 2), (0.8, 0.22, h * 0.62 - 10.0), "brass")
        on_side(m, "ad_orrery", side, side * (w / 2 - 3.0), d * 0.05, h * 0.76, 10.0, 13.0)
        mast(m, side * 2.5, 2.4, h, 14)
    screen(m, "ad_orrery", 0, 1.6 - (d - 8.0) / 2 - 0.9, h * 0.76, 10.0, 13.4)
    if not m.far:
        m.panel("shop_screens", (0, front - 0.03, 2.2), 11.0, 3.6)
        for x in (-6.5, -2.2, 2.2, 6.5):
            m.box((x, front - 0.3, 2.0), (0.4, 0.6, 4.0), "brass")
        m.panel("board_optics", (0, front - 0.2, 6.6), 9.0, 1.7)


def stacked(m, w, d, h):
    """Burnt-out flats repaired with shipping containers, scaffold and tarpaulin: the cheapest way to live."""
    r, front = m.rng, -d / 2
    slab(m, "facade_loft", 0, d * 0.15, w * 0.8, d * 0.62, GROUND_FLOOR + 0.4, h * 0.6)
    boxes = ["iron_red", "iron_green", "iron_blue", "iron_grey", "rust"]
    z, level = GROUND_FLOOR + 0.5, 0
    while z < h - 3:
        for cx in (-w * 0.28, w * 0.2):
            if r.random() < 0.82 - level * 0.035:
                wide = r.uniform(5.5, 8.5)
                x = max(-w / 2 + wide / 2, min(w / 2 - wide / 2, cx + r.uniform(-1.6, 1.6)))
                deep = r.uniform(3.0, 5.0)
                y = front + deep / 2 + r.uniform(-0.9, 1.2)
                m.box((x, y, z + 1.35), (wide, deep, 2.6), r.choice(boxes), turn=r.uniform(-3, 3))
                m.panel(r.choice(["win_lit", "win_lit_b", "win_dark", "win_dark_b"]),
                        (x + r.uniform(-1.5, 1.5), y - deep / 2 - 0.22, z + 1.4), 1.4, 1.2)
                if r.random() < 0.4:
                    m.box((x, y - deep / 2 - 0.5, z + 2.55), (wide * 0.7, 1.0, 0.06),
                          r.choice(["tarp_blue", "tarp_ochre"]), tilt=14)
        for side in (-1, 1):
            if r.random() < 0.55:
                m.box((side * (w / 2 - 1.7), r.uniform(-d * 0.2, d * 0.35), z + 1.35), (3.4, 6.0, 2.6), r.choice(boxes))
        z += 2.8
        level += 1
    for x in (-w / 2 + 0.1, -w * 0.05, w / 2 - 0.1):
        m.rod((x, front - 1.0, GROUND_FLOOR), (x, front - 1.0, h * 0.8), 0.09, "rust", 6)
    for k in range(int(h * 0.8 // 5.6) - 1):
        zz = GROUND_FLOOR + k * 5.6
        m.rod((-w / 2, front - 1.0, zz), (-w * 0.05, front - 1.0, zz + 5.6), 0.04, "rust", 4)
        m.rod((w / 2, front - 1.0, zz), (-w * 0.05, front - 1.0, zz + 5.6), 0.04, "rust", 4)
    m.rod((-w * 0.2, 0, h * 0.6), (-w * 0.2, 0, h + 10), 0.3, "rust", 6)
    m.rod((-w * 0.45, -d * 0.1, h + 9), (w * 0.4, -d * 0.1, h + 9), 0.2, "yellow", 6)
    m.rod((w * 0.35, -d * 0.1, h + 9), (w * 0.35, -d * 0.1, h - 4), 0.03, "black", 4)
    screen(m, "ad_volt", w * 0.18, front - 1.7, h * 0.52, 6.0, 8.0)
    if not m.far:
        for key, x, zz in (("script_red", -w / 2 + 0.7, 8.0), ("script_white", w * 0.02, 13.0), ("clinic", w / 2 - 0.7, 5.5)):
            blade_sign(m, key, x, front - 0.9, zz)
        cables(m, w, front - 1.2, 5, h * 0.7, 34)
    pipes(m, [-w / 2 - 0.2], -d * 0.1, GROUND_FLOOR, h * 0.5)


def brutalist(m, w, d, h):
    """A municipal megablock: ribbed concrete, open galleries round it, a painted block number, few windows."""
    front = -d / 2
    slab(m, "facade_bunker", 0, 0, w - 1.6, d - 1.6, GROUND_FLOOR + 0.4, h)
    if not m.far:
        shaped_floors(m, "trapezoid", w - 3.0, front + 0.78, GROUND_FLOOR + 0.6, 2, 5, 2.0, 1.9, 0.4, "concrete")
    z = GROUND_FLOOR + FLOOR * 3
    while z < h - 4:
        m.box((0, 0, z), (w, d, 0.3), "concrete")
        m.box((0, -d / 2 + 0.05, z + 0.65), (w, 0.14, 1.0), "panel")
        for side in (-1, 1):
            m.box((side * (w / 2 - 0.05), 0, z + 0.65), (0.14, d, 1.0), "panel")
        m.box((0, -d / 2 + 0.75, z + 2.4), (w - 2.0, 0.08, 0.14), "glow_warm" if m.rng.random() < 0.35 else "steel")
        z += FLOOR * 3
    for x in (-w / 2 + 0.7, -w * 0.18, w * 0.18, w / 2 - 0.7):
        m.box((x, front + 0.1, (h + 8) / 2), (1.2, 1.4, h - 8 + 4), "concrete")
    for side in (-1, 1):
        for y in (-d * 0.36, d * 0.36):
            m.box((side * (w / 2 - 0.2), y, h / 2 + 3), (1.0, 3.0, h - 4), "concrete")
        on_side(m, "mural_number", side, side * (w / 2 - 0.1), 0.0, h - 11.0, 10.0, 16.0)
    m.box((0, 0, h + 2.0), (w * 0.7, d * 0.5, 4.0), "panel", top="steel")
    for x in (-w * 0.22, 0.0, w * 0.22):
        m.rod((x, -d * 0.1, h + 4), (x, -d * 0.1, h + 6.5), 2.0, "iron_grey", 12)
        m.rod((x, -d * 0.1, h + 6.5), (x, -d * 0.1, h + 6.8), 1.5, "black", 12)
    m.box((0, front - 0.5, 14.0), (10.4, 0.5, 6.0), "black")
    m.panel("mural_number", (-3.2, front - 0.77, 14.0), 3.4, 5.6)
    m.panel("ad_kestrel", (0.6, front - 0.77, 14.0), 4.0, 5.4)
    if not m.far:
        for x in (4.6, -6.5):
            blade_sign(m, "script_green", x, front, 19.0, 1.3)
        cables(m, w, front - 0.7, 5, 22, 10)


def round_hotel(m, w, d, h):
    """Two white drums out of a terraced base, ringed with light, gardens gone wild on the ledges."""
    r, front = m.rng, -d / 2
    slab(m, "facade_white", 0, 0, w, d, GROUND_FLOOR + 0.4, 14.0)
    if not m.far:
        shaped_floors(m, "round", w - 1.0, front - 0.02, GROUND_FLOOR + 0.4, 2, 6, 1.9, 1.9, 0.5, "steel")
    slab(m, "facade_ribbon", 0, d * 0.08, w - 3, d - 5, 14.0, 20.0)
    for x, y, radius, tall in ((-2.0, -d * 0.14, 7.0, h), (3.0, d * 0.22, 6.0, h * 0.78)):
        drum(m, "facade_white", x, y, radius, 20.0, tall)
        z = 27.0
        while z < tall:
            m.rod((x, y, z), (x, y, z + 0.45), radius + 0.6, "concrete", 16)
            z += FLOOR * 3
        m.rod((x, y, tall - 2.2), (x, y, tall - 1.7), radius + 0.15, "glow_cyan", 16)
        m.rod((x, y, tall), (x, y, tall + 3), radius * 0.5, "steel", 12)
        mast(m, x, y, tall + 3, 8)
    for z, inset in ((14.3, 0.6), (20.3, 2.0)):
        for _ in range(26):
            x = r.uniform(-w / 2 + 0.6, w / 2 - 0.6)
            y = front + inset + r.uniform(0, 1.0)
            for k in range(5):
                m.rod((x, y, z), (x + r.uniform(-0.6, 0.6), y - r.uniform(0, 0.8), z + r.uniform(-1.4, 1.0)), 0.05, "iron_green", 4)
    screen(m, "ad_halcyon", -2.0, -d * 0.14 - 7.9, h * 0.62, 7.5, 10.0)
    for side in (-1, 1):
        on_side(m, "ad_eye" if side > 0 else "ad_tidewell", side, side * w / 2, -d * 0.1, 9.0, 6.0, 8.0)
    screen(m, "ad_eye", w * 0.18, front - 0.8, 10.0, 6.0, 8.0)
    if not m.far:
        blade_sign(m, "hotel", -w / 2 + 1.0, front, 5.0, 1.4)
        blade_sign(m, "bar", w / 2 - 1.0, front, 5.0, 1.2)


def works(m, w, d, h):
    """A plant still making something: tanks, ducts, chimneys, catwalks and lamps, hardly a window."""
    r, front = m.rng, -d / 2
    slab(m, "facade_loft", 0, 0, w, d * 0.86, GROUND_FLOOR + 0.4, h * 0.4)
    if not m.far:
        shaped_floors(m, "arch", w - 1.0, -d * 0.43 - 0.02, GROUND_FLOOR + 0.4, 2, 4, 3.0, 2.4, 0.3, "rust")
    slab(m, "facade_grey", -w * 0.2, d * 0.1, w * 0.5, d * 0.5, h * 0.4, h * 0.62)
    x, radius, tall = w * 0.22, 4.2, h * 0.3
    m.rod((x, -d * 0.16, h * 0.4), (x, -d * 0.16, h * 0.4 + tall), radius, "rust", 16)
    m.rod((x, -d * 0.16, h * 0.4 + tall), (x, -d * 0.16, h * 0.4 + tall + 1), radius * 0.6, "steel", 16)
    for k in (0.2, 0.55, 0.9):
        m.rod((x, -d * 0.16, h * 0.4 + tall * k), (x, -d * 0.16, h * 0.4 + tall * k + 0.25), radius + 0.2, "steel", 16)
    for x, y, tall in ((-w * 0.3, d * 0.2, h + 14), (-w * 0.05, d * 0.24, h + 4)):
        m.rod((x, y, h * 0.4), (x, y, tall), 1.2, "iron_grey", 12)
        for k in range(3):
            m.rod((x, y, tall - 1.5 - k * 3), (x, y, tall - 0.6 - k * 3), 1.26, "iron_red" if k % 2 == 0 else "paint", 12)
        m.box((x, y, tall + 0.2), (0.5, 0.5, 0.4), "glow_red")
    for i in range(7):
        x = -w / 2 + 1.0 + i * (w - 2.0) / 6
        z = r.uniform(9, h * 0.38)
        mat = r.choice(["iron_grey", "rust", "yellow", "steel"])
        radius = r.uniform(0.2, 0.55)
        m.rod((x, front + 0.9, GROUND_FLOOR), (x, front + 0.9, z), radius, mat, 10)
        m.rod((x, front + 0.9, z), (max(-w / 2, min(w / 2, x + r.uniform(-5, 5))), front + 0.9, z), radius, mat, 10)
    for z in (10.0, h * 0.4 + 0.4):
        m.box((0, front + 0.3, z), (w + 0.4, 1.2, 0.12), "steel")
        m.rod((-w / 2, front - 0.3, z + 1.0), (w / 2, front - 0.3, z + 1.0), 0.04, "yellow", 5)
        for k in range(11):
            m.rod((-w / 2 + k * w / 10, front - 0.3, z), (-w / 2 + k * w / 10, front - 0.3, z + 1.0), 0.025, "yellow", 4)
        for x in (-w * 0.3, w * 0.3):
            m.box((x, front - 0.3, z - 0.3), (0.5, 0.3, 0.25), "glow_amber")
    for side in (-1, 1):
        x = side * w / 2
        m.rod((x + side * 0.8, -d * 0.35, 8.0), (x + side * 0.8, d * 0.35, 8.0), 0.7, "iron_grey", 12)
        pipes(m, [x + side * 0.4], d * 0.1 * side, GROUND_FLOOR, h * 0.4)
        on_side(m, "mural_tags" if side > 0 else "ad_volt", side, x, -d * 0.2, h * 0.27, 8.0, 10.0)
    screen(m, "ad_volt", -w * 0.2, d * 0.1 - d * 0.25 - 0.8, h * 0.51, 6.0, 8.0)


def eaves(m, w, d, h):
    """A market tower: every few floors a tiled eave and lanterns, red posts, the other script down the front."""
    front = -d / 2
    z, step, fw, fd = GROUND_FLOOR + 0.4, 0, w - 1.0, d - 1.0
    while z < h - 6:
        high = FLOOR * 3
        cy = step * 0.45
        skin(m, "facade_hive" if step % 3 else "facade_ochre", 0, cy, fw, fd, z, z + high)
        if step == 0 and not m.far:
            shaped_floors(m, "lancet", fw - 1.0, cy - fd / 2 - 0.02, z, 3, 8, 1.1, 2.2, 0.5, "iron_red")
        z += high
        m.box((0, cy, z), (fw + 0.4, fd + 0.4, 0.5), "iron_red")
        for side in (-1, 1):
            m.box((0, cy + side * (fd / 2 + 0.6), z - 0.15), (fw + 2.4, 1.6, 0.14), "iron_green", tilt=-side * 18)
            m.box((side * (fw / 2 + 0.6), cy, z - 0.15), (1.6, fd + 2.0, 0.14), "iron_green")
        for x in (-fw / 2, fw / 2):
            m.box((x, cy - fd / 2, z - high / 2), (0.35, 0.35, high), "iron_red")
        if not m.far:
            for k in range(7):
                x = -fw / 2 + 0.8 + k * (fw - 1.6) / 6
                if m.rng.random() < 0.7:
                    m.rod((x, cy - fd / 2 - 1.15, z - 1.1), (x, cy - fd / 2 - 1.15, z - 0.6), 0.24, "glow_red", 8)
        fw *= 0.94
        fd *= 0.92
        step += 1
    m.box((0, step * 0.45, z + 1.4), (fw * 0.55, fd * 0.4, 2.8), "iron_red")
    m.box((0, step * 0.45, z + 3.0), (fw * 0.75, fd * 0.55, 0.3), "iron_green")
    mast(m, 0, step * 0.45, z + 3.0, 9)
    screen(m, "ad_script", -w * 0.2, front - 0.9, h * 0.4, 6.0, 8.0)
    for side in (-1, 1):
        on_side(m, "ad_script" if side > 0 else "ad_moss", side, side * (w / 2 - 0.4), d * 0.08, h * 0.55, 8.0, 11.0)
    if not m.far:
        for key, x, zz in (("script_red", w / 2 - 0.7, 6.0), ("script_white", -w / 2 + 0.7, 7.0), ("noodle", w * 0.15, 15.0)):
            blade_sign(m, key, x, front, zz, 1.4)
        cables(m, w, front - 1.0, 5, h * 0.5, 18)


KINDS = {
    "a": (tenement, 511, ["noodle", "pawn", "shut"]),
    "b": (hive, 512, ["sleep", "cells", "noodle"]),
    "c": (corporate, 513, None),
    "d": (stacked, 514, ["repair", "shut", "moss"]),
    "e": (brutalist, 515, ["clinic", "shut", "games"]),
    "f": (round_hotel, 516, ["optics", "bar", "games"]),
    "g": (works, 517, ["cells", "repair", "shut"]),
    "h": (eaves, 518, ["moss", "noodle", "bar"]),
}


def block(name, key, far):
    """One megablock; its far copy leaves out what cannot be seen from the district."""
    w, d = CAT[name]["size"]
    build, seed, shops = KINDS[key]
    m = Model(seed, far)
    if shops is not None:
        street_level(m, w, d, shops)
    else:
        m.box((0, 0, GROUND_FLOOR / 2), (w - 0.2, d - 0.2, GROUND_FLOOR), "black", faces=("front", "back", "left", "right"))
        m.box((0, 0, GROUND_FLOOR + 0.2), (w, d, 0.4), "concrete")
    build(m, w, d, CAT[name]["h"])
    m.save(f"far_{key}" if far else name)


def holo_koi():
    """An advertisement swimming over the junction: a fish drawn in light, rib by rib."""
    m = Model(21)
    previous = None
    for i in range(22):
        t = i / 21
        x = -5.5 + t * 11.0
        y = math.sin(t * 5.0) * 1.1
        ry = math.sin(min(1.0, t * 1.25) * math.pi * 0.86) * 1.25 + 0.12
        ring = [(x, y + math.cos(a) * ry * 0.55, math.sin(a) * ry * 1.25) for a in (k / 14 * math.tau for k in range(14))]
        mat = "glow_amber" if 5 < i < 10 or i > 17 else "glow_cyan"
        for p, q in zip(ring, ring[1:] + ring[:1]):
            m.rod(p, q, 0.035, mat, 3)
        if previous:
            for k in (0, 4, 7, 11):
                m.rod(previous[k], ring[k], 0.025, mat, 3)
        previous = ring
    for dz in (-2.0, -0.8, 0.8, 2.0):  # the tail
        m.rod((-5.5, 0, 0), (-7.6, -0.5, dz), 0.05, "glow_amber", 3)
    for dy in (-1.9, 1.9):
        m.rod((0.5, 0, 0), (-1.0, dy, -1.2), 0.05, "glow_amber", 3)
    m.box((4.3, -0.55, 0.45), (0.3, 0.12, 0.3), "glow_warm")
    m.save("holo_koi")


def holo_ring():
    """Orrery's mark turning above a roofline."""
    m = Model(22)
    for tilt, radius, mat in ((0, 3.6, "glow_cyan"), (62, 4.2, "glow_warm"), (-55, 2.8, "glow_cyan")):
        rot = Matrix.Rotation(math.radians(tilt), 3, "Y")
        ring = [rot @ Vector((math.cos(k / 28 * math.tau) * radius, 0, math.sin(k / 28 * math.tau) * radius)) for k in range(28)]
        for p, q in zip(ring, ring[1:] + ring[:1]):
            m.rod(p, q, 0.08, mat, 4)
    m.box((0, 0, 0), (1.1, 1.1, 1.1), "glow_warm", turn=45, tilt=45)
    m.save("holo_ring")


def highway(name, broken):
    """One 24 m span of expressway; its pier at the west end stands in the road's median."""
    m = Model(401 if broken else 400)
    r = m.rng
    m.box((-12, 0, 5.9), (1.1, 0.85, 11.8), "concrete")
    m.box((-12, -0.45, 1.2), (1.1, 0.04, 1.2), "hazard")
    m.box((-12, 0, 11.9), (1.5, 10.6, 0.9), "concrete")
    span, mid = (13.0, -5.5) if broken else (24.0, 0.0)
    m.box((mid, 0, 13.05), (span, 11.0, 0.6), "concrete", top="asphalt")
    for y in (-4.6, -1.6, 1.6, 4.6):
        m.box((mid, y, 12.4), (span, 0.5, 0.8), "steel")
    for y in (-5.4, 5.4):
        m.box((mid, y, 13.95), (span, 0.3, 1.2), "concrete")
        m.rod((mid - span / 2, y * 1.04, 12.6), (mid + span / 2, y * 1.04, 12.6), 0.2, "rust", 8)
        for x in (-8.0, 0.0, 8.0):
            if x < mid + span / 2:
                m.rod((x, y, 14.5), (x, y, 18.0), 0.09, "steel", 6)
                m.box((x, y * 0.86, 18.0), (0.25, 1.4, 0.14), "steel")
                m.box((x, y * 0.75, 17.92), (0.2, 0.5, 0.05), "glow_amber" if r.random() < 0.5 else "black")
    for x in (-6.0, 6.0):
        if x < mid + span / 2:
            m.box((x, 0, 11.95), (0.5, 1.4, 0.18), "glow_amber")
    if broken:
        for i in range(26):
            y = r.uniform(-5.3, 5.3)
            z = r.uniform(12.2, 13.2)
            m.rod((1.0, y, z), (1.0 + r.uniform(0.4, 2.4), y + r.uniform(-0.5, 0.5), z - r.uniform(0.2, 2.2)), 0.04, "rust", 4)
        m.box((2.6, 1.5, 10.6), (0.4, 4.0, 2.6), "concrete", turn=12, tilt=24)
        m.rod((1.0, 1.5, 13.0), (2.6, 1.5, 11.8), 0.05, "rust", 4)
    elif r.random() < 2:
        m.box((0, -5.82, 12.9), (6.0, 0.12, 1.4), "black")
        m.panel("board_cells", (0, -5.9, 12.9), 5.6, 1.1)
    m.save(name)


def bridge(name, seed):
    """An enclosed footbridge between two blocks, lit inside."""
    w = CAT[name]["size"][0]
    m = Model(seed)
    m.box((0, 0, 0.25), (w, 3.6, 0.5), "steel")
    m.box((0, 0, 3.35), (w, 3.8, 0.35), "iron_grey")
    for y in (-1.75, 1.75):
        for i in range(int(w // 1.9)):
            x = -w / 2 + (i + 0.5) * w / int(w // 1.9)
            m.box((x, y, 1.9), (w / int(w // 1.9) - 0.25, 0.08, 2.4), "iron_grey" if i % 4 == seed % 4 else "black")
            if i % 4 != seed % 4:
                m.box((x, y * 1.04, 2.15), (w / int(w // 1.9) - 0.7, 0.03, 1.2), "glow_warm" if m.rng.random() < 0.6 else "black")
        m.rod((-w / 2, y, 0.1), (w / 2, y, 0.1), 0.18, "rust", 8)
        for k in range(int(w // 4)):
            x = -w / 2 + k * 4
            m.rod((x, y * 1.08, 0.3), (x + 4, y * 1.08, 3.3), 0.07, "rust", 5)
    for _ in range(9):
        x = m.rng.uniform(-w / 2, w / 2)
        m.rod((x, m.rng.uniform(-1.6, 1.6), 0.0), (x + m.rng.uniform(-1.5, 1.5), m.rng.uniform(-1.6, 1.6), -m.rng.uniform(0.6, 3.0)), 0.03, "black", 4)
    m.save(name)


def tower_dead():
    name = "tower_dead"
    w, d = CAT[name]["size"]
    m = Model(71)
    solid_floors, total = 24, 33
    solid_top = GROUND_FLOOR + solid_floors * FLOOR
    # lobby: columns, dark glazing set back, a canopy that has half come down
    for x in np.linspace(-w / 2 + 0.6, w / 2 - 0.6, 6):
        for y in (-d / 2 + 0.6, d / 2 - 0.6):
            m.box((x, y, GROUND_FLOOR / 2), (1.0, 1.0, GROUND_FLOOR), "concrete")
    m.box((0, 0.4, GROUND_FLOOR / 2), (w - 3.0, d - 3.6, GROUND_FLOOR), "black")
    m.box((-4.0, -d / 2 - 1.2, 3.6), (9.0, 2.6, 0.25), "steel", tilt=4)
    m.box((5.0, -d / 2 - 1.0, 2.0), (6.0, 2.4, 0.2), "rust", tilt=58)
    core = solid_top
    m.box((0, 0, GROUND_FLOOR + (core - GROUND_FLOOR) / 2), (w - 0.6, d - 0.6, core - GROUND_FLOOR), "panel",
          faces=("front", "back", "left", "right"))
    m.box((0, 0, core), (w, d, 0.3), "concrete")
    for f in range(solid_floors):
        z = GROUND_FLOOR + f * FLOOR
        m.box((0, 0, z), (w, d, 0.34), "concrete")
        for sign, y, facing in ((-1, -d / 2 + 0.28, "front"), (1, d / 2 - 0.28, "back")):
            for i in range(8):
                x = -w / 2 + (i + 0.5) * w / 8
                roll = m.rng.random()
                lit = roll < 0.05
                mat = "win_lit_b" if lit else ("win_dark" if roll < 0.7 else "black")
                m.panel(mat, (x, y, z + 1.7), w / 8 - 0.45, 2.3, facing)
                if roll > 0.9:
                    m.box((x, y + sign * 0.1, z + 1.3), (w / 8 - 0.3, 0.08, 2.0), m.rng.choice(["tarp_blue", "tarp_ochre", "iron_green"]))
        for sign, x, facing in ((-1, -w / 2 + 0.28, "left"), (1, w / 2 - 0.28, "right")):
            for i in range(6):
                y = -d / 2 + (i + 0.5) * d / 6
                m.panel("win_dark_b" if m.rng.random() < 0.75 else "black", (x, y, z + 1.7), d / 6 - 0.45, 2.3, facing)
    for x in np.linspace(-w / 2 + 0.2, w / 2 - 0.2, 5):
        for y in (-d / 2 + 0.05, d / 2 - 0.05):
            m.box((x, y, (core + GROUND_FLOOR) / 2), (0.4, 0.35, core - GROUND_FLOOR), "concrete")
    # the broken top: bare frame, slabs that stop partway, rebar
    for f in range(solid_floors, total):
        z = GROUND_FLOOR + f * FLOOR
        keep = 1.0 - (f - solid_floors) / (total - solid_floors + 0.5)
        m.box((-w / 2 + w * keep / 2, d * 0.06, z), (w * keep, d * (0.55 + keep * 0.35), 0.34), "concrete")
        for x in np.linspace(-w / 2 + 0.5, -w / 2 + w * keep, 4):
            for y in (-d / 2 + 2.0, 0.0, d / 2 - 1.0):
                m.box((x, y, z + FLOOR / 2), (0.5, 0.5, FLOOR), "concrete")
    top = GROUND_FLOOR + total * FLOOR
    for i in range(40):
        x, y = m.rng.uniform(-w / 2, 0), m.rng.uniform(-d / 2 + 1.5, d / 2 - 1)
        z0 = GROUND_FLOOR + m.rng.randint(solid_floors + 1, total) * FLOOR - 0.5 * FLOOR
        m.rod((x, y, z0), (x + m.rng.uniform(-0.9, 0.9), y + m.rng.uniform(-0.6, 0.6), z0 + m.rng.uniform(0.8, 2.4)), 0.035, "rust", 4)
    # a dead crane still standing on it
    m.rod((-7, 3, solid_top), (-7, 3, top + 8), 0.28, "rust", 6)
    m.rod((-12, 3, top + 7.6), (6, 3, top + 7.6), 0.2, "rust", 6)
    m.rod((-7, 3, top + 10), (6, 3, top + 7.6), 0.05, "black", 4)
    m.rod((5, 3, top + 7.6), (5, 3, top - 6), 0.04, "black", 4)
    m.box((5, 3, top - 6.6), (2.2, 1.2, 1.2), "iron_red")
    # containers someone bolted on to live in
    for x, f, mat in ((-w / 2 + 3, 3, "iron_green"), (w / 2 - 3.5, 5, "iron_red"), (w / 2 - 3.2, 6, "iron_blue")):
        z = GROUND_FLOOR + f * FLOOR + 1.3
        m.box((x, -d / 2 - 1.0, z), (5.4, 2.2, 2.5), mat)
        m.panel("win_lit", (x - 0.8, -d / 2 - 2.12, z + 0.15), 1.1, 1.2)
        for bx in (x - 2.4, x + 2.4):
            m.rod((bx, -d / 2 - 2.0, z - 1.25), (bx, -d / 2, z - 3.0), 0.08, "steel", 5)
    m.box((3.0, -d / 2 - 0.45, 24.0), (8.6, 0.4, 5.4), "steel")
    m.panel("mural_tags", (3.0, -d / 2 - 0.67, 24.0), 8.2, 5.0)
    m.save(name)


def tower_corp():
    name = "tower_corp"
    w, d = CAT[name]["size"]
    h = CAT[name]["h"]
    m = Model(81)
    m.box((0, 0, 2.8), (w, d, 5.6), "panel")
    m.panel("win_lit_b", (0, -d / 2 - 0.02, 2.0), 6.0, 3.4)
    m.box((0, -d / 2 - 1.0, 4.1), (7.4, 2.0, 0.22), "steel")
    m.box((0, -d / 2 - 1.95, 4.0), (7.4, 0.08, 0.08), "glow_cyan")
    for x in (-2.0, 2.0):
        m.box((x, -d / 2 - 0.12, 1.3), (0.12, 0.2, 2.6), "steel")
    m.box((0, 0, 5.6 + (h - 5.6) / 2), (w - 1.6, d - 1.6, h - 5.6), "glass", faces=("front", "back", "left", "right"))
    z = 5.6
    while z < h:
        m.box((0, 0, z), (w - 1.3, d - 1.3, 0.22), "steel")
        z += 6.4
    for x in (-w / 2 + 0.8, w / 2 - 0.8):
        for y in (-d / 2 + 0.8, d / 2 - 0.8):
            m.box((x, y, h / 2 + 2), (0.55, 0.55, h - 3), "steel")
    m.box((-w / 2 + 0.79, -d / 2 + 0.55, (h + 5.6) / 2), (0.12, 0.08, h - 5.6), "glow_cyan")
    m.box((0, 0, h + 0.4), (w - 1.2, d - 1.2, 0.8), "panel", top="concrete")
    m.box((0, 0, h + 2.0), (6.0, 5.0, 2.4), "iron_grey")
    for x in (-4.5, 4.5):
        m.rod((x, 3.5, h + 0.8), (x, 3.5, h + 6.0), 0.07, "steel", 6)
        m.box((x, 3.5, h + 6.1), (0.2, 0.2, 0.2), "glow_red")
    m.box((0, -d / 2 + 0.62, h - 3.2), (8.4, 0.3, 3.4), "black")
    m.panel("board_optics", (0, -d / 2 + 0.45, h - 3.2), 8.0, 1.6)
    for x in (-w / 2 + 0.4, w / 2 - 0.4):
        m.box((x, -d / 2 + 0.2, 5.2), (0.28, 0.5, 0.3), "iron_grey")  # cameras
        m.box((x, -d / 2 - 0.08, 5.2), (0.12, 0.08, 0.12), "glow_red")
    screen(m, "ad_orrery", 0, -d / 2 + 0.2, 24.0, 11.0, 15.0)
    m.save(name)


def tower_far(name, seed):
    w, d = CAT[name]["size"]
    h = CAT[name]["h"]
    m = Model(seed, far=True)
    if seed == 102:  # twin slabs joined near the top
        for x in (-w * 0.28, w * 0.28):
            tall = h if x < 0 else h * 0.86
            skin(m, "facade_black", x, 0, w * 0.4, d * 0.8, 0, tall)
            m.box((x, 0, tall), (w * 0.4 + 1, d * 0.8 + 1, 2.0), "steel")
            m.box((x - w * 0.2, -d * 0.4, tall / 2), (0.5, 0.5, tall), "glow_cyan")
        m.box((0, 0, h * 0.7), (w * 0.3, d * 0.3, 6.0), "steel")
        screen(m, "ad_tidewell", -w * 0.28, -d * 0.4 - 0.8, h * 0.62, w * 0.34, w * 0.45)
    else:
        z, fw, fd = 0.0, w, d
        styles = ["facade_teal", "facade_white", "facade_slit"] if seed == 101 else ["facade_bronze", "facade_grey", "facade_ribbon"]
        for step in (0.5, 0.3, 0.2):
            part = h * step
            skin(m, m.rng.choice(styles), 0, 0, fw, fd, z, z + part)
            m.box((0, 0, z + part), (fw + 1, fd + 1, 1.5), "steel")
            for x in (-fw / 2, fw / 2):
                m.box((x, -fd / 2, z + part / 2), (1.6, 1.6, part), "panel")
            z += part
            fw *= 0.74
            fd *= 0.74
        if seed == 101:  # a lit disc for a crown
            m.rod((0, 0, z), (0, 0, z + 6), 2.0, "steel", 8)
            m.rod((0, 0, z + 6), (0, 0, z + 8), w * 0.42, "steel", 18)
            m.rod((0, 0, z + 6.6), (0, 0, z + 7.4), w * 0.43, "glow_amber", 18)
        else:  # a stepped spire, red edged
            for k in range(5):
                m.box((0, 0, z + k * 5 + 2.5), (fw * (1 - k * 0.18), fd * (1 - k * 0.18), 5.0), "steel")
                m.box((0, -fd * (1 - k * 0.18) / 2 - 0.1, z + k * 5 + 4.6), (fw * (1 - k * 0.18), 0.2, 0.5), "glow_red")
            screen(m, "ad_kestrel", 0, -d / 2 - 0.8, h * 0.4, w * 0.45, w * 0.6)
        m.rod((0, 0, z), (0, 0, z + 34), 0.5, "steel", 6)
        m.box((0, 0, z + 34), (1.6, 1.6, 1.6), "glow_red")
    m.save(name)


def viaduct(fallen):
    name = "viaduct_fallen" if fallen else "viaduct"
    w, length = CAT["viaduct"]["size"]
    deck_top = CAT["viaduct"]["h"]
    m = Model(95 if fallen else 94)

    def pier(y):
        for x in (-w / 2 + 0.55, w / 2 - 0.55):
            m.box((x, y, (deck_top - 1.6) / 2), (0.9, 1.4, deck_top - 1.6), "concrete")
            m.box((x, y, 0.25), (1.2, 1.8, 0.5), "concrete")
            m.box((x, y - 0.71, 1.1), (0.92, 0.04, 1.1), "hazard")
        m.box((0, y, deck_top - 1.3), (w, 1.5, 0.6), "concrete")

    def deck(y, span, z, tilt=0.0):
        m.box((0, y, z - 0.45), (w + 0.8, span, 0.5), "concrete", tilt=tilt, top="asphalt")
        for x in (-w / 2, -w / 6, w / 6, w / 2):
            m.box((x, y, z - 0.9), (0.45, span, 0.5), "steel", tilt=tilt)
        for x in (-w / 2 - 0.3, w / 2 + 0.3):
            m.box((x, y, z + 0.2), (0.3, span, 0.85), "concrete", tilt=tilt)

    pier(-length / 2 + 0.8)
    if fallen:
        # the span has dropped at the far end: it hangs from the near pier down to the ground
        angle = math.degrees(math.asin(min((deck_top - 1.0) / (length - 3), 0.9)))
        mid_y, mid_z = 0.3, deck_top / 2 + 0.3
        deck(mid_y, length - 2.5, mid_z, -angle)
        for i in range(24):
            x, y = m.rng.uniform(-w / 2, w / 2), m.rng.uniform(length / 2 - 6, length / 2)
            s = m.rng.uniform(0.3, 1.5)
            m.box((x, y, s * 0.3), (s, s * 0.8, s * 0.6), "concrete", turn=m.rng.uniform(0, 180), tilt=m.rng.uniform(-20, 20))
        for i in range(16):
            x = m.rng.uniform(-w / 2, w / 2)
            m.rod((x, length / 2 - 3, 0.3), (x + m.rng.uniform(-1, 1), length / 2 - m.rng.uniform(0, 2), 1.8), 0.035, "rust", 4)
    else:
        pier(length / 2 - 0.8)
        deck(0, length, deck_top)
        for y in (-6.0, 4.0):
            m.rod((w / 2 + 0.55, y, deck_top), (w / 2 + 0.55, y, deck_top + 3.0), 0.08, "rust", 6)
        # underside conduit and a few work lamps over the market
        m.rod((-w / 2 + 1.4, -length / 2, deck_top - 1.2), (-w / 2 + 1.4, length / 2, deck_top - 1.2), 0.1, "black", 6)
        for y in (-6.0, 1.0, 7.0):
            m.rod((-2.5, y, deck_top - 1.2), (-2.5, y, deck_top - 3.2), 0.02, "black", 4)
            m.box((-2.5, y, deck_top - 3.35), (0.42, 0.42, 0.22), "steel")
            m.box((-2.5, y, deck_top - 3.5), (0.3, 0.3, 0.08), "glow_amber")
    m.save(name)


def stall(name, awning, sign, seed):
    w, d = CAT[name]["size"]
    m = Model(seed)
    for x in (-w / 2 + 0.1, w / 2 - 0.1):
        for y in (-d / 2 + 0.1, d / 2 - 0.1):
            m.rod((x, y, 0), (x, y, 2.4 if y < 0 else 2.7), 0.05, "rust", 6)
    m.box((0, 0, 2.62), (w + 0.2, d + 0.5, 0.06), awning, tilt=7)
    m.box((0, -d / 2 + 0.45, 0.95), (w - 0.25, 0.75, 0.1), "steel")
    m.box((0, -d / 2 + 0.55, 0.45), (w - 0.35, 0.5, 0.9), "iron_grey")
    for i in range(14):
        x, s = m.rng.uniform(-w / 2 + 0.3, w / 2 - 0.3), m.rng.uniform(0.1, 0.3)
        y = -d / 2 + m.rng.uniform(0.2, 0.65)
        m.box((x, y, 1.0 + s / 2), (s, s, s), m.rng.choice(["rust", "iron_blue", "iron_green", "tarp_ochre", "hazard"]), turn=m.rng.uniform(0, 90))
    m.box((0, d / 2 - 0.25, 1.1), (w - 0.3, 0.3, 0.08), "steel")
    m.box((0, d / 2 - 0.1, 1.6), (w - 0.3, 0.06, 1.9), "iron_red" if seed % 2 else "tarp_blue")
    m.panel(sign, (0, -d / 2 - 0.02, 2.15), 1.8, 0.4)
    m.box((0.9, -d / 2 + 0.2, 2.2), (0.22, 0.22, 0.14), "glow_warm")
    m.save(name)


def streetlight():
    m = Model(1)
    h = CAT["streetlight"]["h"]
    m.box((0, 0, 0.25), (0.4, 0.4, 0.5), "concrete")
    m.rod((0, 0, 0.4), (0, 0, h - 0.3), 0.11, "steel", 9)
    m.rod((0, 0, h - 0.3), (0, -0.7, h), 0.075, "steel", 7)
    m.rod((0, -0.7, h), (0, -2.0, h), 0.07, "steel", 7)
    m.box((0, -2.25, h - 0.04), (0.38, 0.8, 0.2), "iron_grey")
    m.box((0, -2.3, h - 0.16), (0.26, 0.55, 0.05), "glow_amber")
    m.box((0, -0.13, 1.4), (0.18, 0.06, 0.5), "iron_grey")
    m.save("streetlight")


def pole():
    m = Model(2)
    m.rod((0, 0, 0), (0, 0, 10.0), 0.17, "rust", 9)
    m.box((0, 0, 9.45), (1.55, 0.14, 0.14), "steel")
    m.box((0, 0, 9.45), (0.14, 1.55, 0.14), "steel")
    for off in (-0.6, 0.0, 0.6):
        for p in ((off, 0, 9.55), (0, off, 9.55)):
            m.rod(p, (p[0], p[1], 9.75), 0.05, "paint", 6)
    m.rod((0, -0.42, 7.0), (0, -0.42, 8.1), 0.3, "steel", 12)
    m.box((0, -0.2, 7.5), (0.2, 0.3, 0.1), "steel")
    m.rod((0, -0.42, 8.1), (0, 0, 9.4), 0.02, "black", 4)
    m.box((0, -0.19, 2.2), (0.3, 0.04, 0.4), "hazard")
    m.save("pole")


def signal_dead():
    m = Model(3)
    m.rod((0, 0, 0), (0, 0, 5.6), 0.09, "steel", 8)
    m.rod((0, 0, 5.5), (0, -1.0, 5.5), 0.06, "steel", 6)
    m.box((0, -1.1, 5.0), (0.34, 0.3, 0.95), "black", turn=8)
    for z, mat in ((5.3, "black"), (5.0, "glow_amber"), (4.7, "black")):
        m.rod((0, -1.26, z), (0, -1.28, z), 0.11, mat, 10)
    m.box((0, -0.11, 1.3), (0.2, 0.08, 0.28), "hazard")
    m.save("signal_dead")


def vehicle(name, length, width, body, windows_z, seed):
    m = Model(seed)
    bus = name == "wreck_bus"
    for x in (-width / 2 + 0.12, width / 2 - 0.12):
        for y in (-length / 2 + length * 0.18, length / 2 - length * 0.18):
            m.rod((x - 0.14, y, 0.36), (x + 0.14, y, 0.36), 0.36, "black", 12)
            m.rod((x - 0.15, y, 0.36), (x + 0.15, y, 0.36), 0.14, "rust", 8)
    low = 1.55 if bus else 0.85
    m.box((0, 0, 0.42 + (low - 0.42) / 2), (width, length, low - 0.42), body)
    if bus:
        m.box((0, 0, 2.6), (width, length, 0.5), body, top="rust")
        for i in range(8):
            y = -length / 2 + 0.7 + i * (length - 1.4) / 7
            m.box((0, y, 1.95), (width - 0.06, 0.12, 0.85), body)
        m.box((0, 0, 1.95), (width - 0.2, length - 0.3, 0.82), "black")
        m.panel("board_repair", (0, -length / 2 - 0.02, 2.6), 1.6, 0.34)
    else:
        m.box((0, 0.25, 1.12), (width - 0.12, length * 0.5, 0.55), "black")
        m.box((0, 0.35, 1.44), (width - 0.16, length * 0.38, 0.1), body)
        for x in (-width / 2 + 0.12, width / 2 - 0.12):
            for y in (-0.85, 0.3, 1.3):
                m.box((x, y, 1.14), (0.08, 0.1, 0.55), body)
    m.box((0, -length / 2, 0.55), (width, 0.14, 0.2), "steel")
    m.box((0, length / 2, 0.55), (width, 0.14, 0.2), "steel")
    for x in (-width / 2 + 0.3, width / 2 - 0.3):
        m.box((x, length / 2 + 0.03, 0.72), (0.3, 0.03, 0.14), "glow_red" if not bus else "black")
    for _ in range(5):
        x, y = m.rng.uniform(-width / 2, width / 2), m.rng.uniform(-length / 2, length / 2)
        m.box((x, y, low + 0.02), (m.rng.uniform(0.2, 0.7), m.rng.uniform(0.2, 0.9), 0.03), "rust", turn=m.rng.uniform(0, 90))
    m.save(name)


def lot_things():
    m = Model(61)
    w = CAT["fence"]["size"][0]
    for i in range(5):
        x = -w / 2 + 0.06 + i * (w - 0.12) / 4
        m.rod((x, 0, 0), (x, 0, 2.2), 0.05, "rust", 5)
    for i in range(8):
        x = -w / 2 + (i + 0.5) * w / 8
        if i != 5:  # a sheet is missing: the way people actually go in
            m.box((x, m.rng.uniform(-0.04, 0.04), 1.05), (w / 8 - 0.04, 0.05, m.rng.uniform(1.8, 2.05)),
                  m.rng.choice(["iron_grey", "iron_grey", "iron_red", "iron_green"]), turn=m.rng.uniform(-2, 2))
    m.save("fence")

    m = Model(62)
    for _ in range(46):
        x, y = max(-1.3, min(1.3, m.rng.gauss(0, 0.6))), max(-1.3, min(1.3, m.rng.gauss(0, 0.6)))
        high = max(0.1, 1.1 - math.hypot(x, y) * 0.6)
        m.box((x, y, m.rng.uniform(0.05, high)), (m.rng.uniform(0.15, 0.8), m.rng.uniform(0.1, 0.5), m.rng.uniform(0.08, 0.3)),
              m.rng.choice(["rust", "steel", "iron_red", "iron_green", "iron_blue", "black"]), turn=m.rng.uniform(0, 180), tilt=m.rng.uniform(-35, 35))
    for i in range(3):
        m.rod((-0.8 + i * 0.7, -0.9, 0.2), (-0.8 + i * 0.7, -0.9, 0.4), 0.34, "black", 12)
    m.save("scrap_pile")


def small_things():
    m = Model(4)
    m.box((0, 0, 0.45), (2.0, 0.55, 0.3), "concrete")
    m.box((0, 0, 0.75), (2.0, 0.28, 0.5), "concrete")
    m.box((0, -0.16, 0.78), (1.6, 0.03, 0.22), "hazard")
    m.save("barrier")

    m = Model(5)
    for i in range(34):
        x, y = m.rng.gauss(0, 1.1), m.rng.gauss(0, 0.55)
        x, y = max(-2.2, min(2.2, x)), max(-1.2, min(1.2, y))
        s = m.rng.uniform(0.2, 0.9) * (1.2 - abs(x) / 3)
        m.box((x, y, s * 0.3), (s, s * 0.7, s * 0.55), m.rng.choice(["concrete", "concrete", "panel"]), turn=m.rng.uniform(0, 180), tilt=m.rng.uniform(-25, 25))
    for i in range(10):
        x = m.rng.uniform(-1.6, 1.6)
        m.rod((x, 0, 0.2), (x + m.rng.uniform(-0.7, 0.7), m.rng.uniform(-0.7, 0.7), m.rng.uniform(0.6, 1.5)), 0.03, "rust", 4)
    m.save("rubble")

    # the substation yard: fence all round with a gate on the front, transformers inside
    w, d = CAT["substation_yard"]["size"]
    m = Model(6)
    m.box((0, 0, 0.06), (w, d, 0.12), "concrete")
    for side in range(4):
        along = w if side in (0, 2) else d
        for i in range(int(along // 1.25) + 1):
            t = -along / 2 + 0.1 + i * (along - 0.2) / int(along // 1.25)
            p = {0: (t, -d / 2 + 0.1), 2: (t, d / 2 - 0.1), 1: (w / 2 - 0.1, t), 3: (-w / 2 + 0.1, t)}[side]
            m.rod((p[0], p[1], 0), (p[0], p[1], 2.4), 0.035, "steel", 5)
        for z in (0.35, 1.0, 1.7, 2.35):
            a, b = {0: ((-w / 2, -d / 2), (w / 2, -d / 2)), 2: ((-w / 2, d / 2), (w / 2, d / 2)),
                    1: ((w / 2, -d / 2), (w / 2, d / 2)), 3: ((-w / 2, -d / 2), (-w / 2, d / 2))}[side]
            inset = lambda p: (max(-w / 2 + 0.1, min(w / 2 - 0.1, p[0])), max(-d / 2 + 0.1, min(d / 2 - 0.1, p[1])))
            a, b = inset(a), inset(b)
            m.rod((a[0], a[1], z), (b[0], b[1], z), 0.018, "steel", 4)
    m.box((0, -d / 2 + 0.06, 1.55), (0.7, 0.04, 0.5), "hazard")
    for x in (-2.6, 1.8):
        m.box((x, 0.6, 1.2), (2.4, 1.8, 2.0), "steel")
        for i in range(7):
            m.box((x - 1.0 + i * 0.33, -0.4, 1.2), (0.1, 0.2, 1.6), "rust")
        for k in (-0.7, 0.0, 0.7):
            m.rod((x + k, 0.6, 2.2), (x + k, 0.6, 2.9), 0.1, "paint", 8)
            m.rod((x + k, 0.6, 2.9), (x + k, 0.6, 3.6), 0.025, "black", 4)
    m.rod((-3.6, 0.6, 3.6), (2.8, 0.6, 3.6), 0.04, "rust", 5)
    m.box((4.0, -2.2, 0.9), (0.9, 0.7, 1.6), "iron_grey")
    m.box((4.0, -2.56, 1.3), (0.4, 0.03, 0.25), "glow_cyan")
    m.save("substation_yard")

    m = Model(7)
    for x in (-1.3, 1.3):
        for y in (-1.3, 1.3):
            m.rod((x * 1.25, y * 1.25, 0), (x, y, 6.0), 0.11, "rust", 6)
    for z in (2.0, 4.0):
        for a, b in (((-1.5, -1.5), (1.5, -1.5)), ((1.5, -1.5), (1.5, 1.5)), ((1.5, 1.5), (-1.5, 1.5)), ((-1.5, 1.5), (-1.5, -1.5))):
            m.rod((*a, z), (*b, z), 0.05, "rust", 4)
    m.rod((0, 0, 6.0), (0, 0, 8.4), 1.9, "iron_grey", 16)
    m.rod((0, 0, 8.4), (0, 0, 8.9), 1.2, "rust", 16)
    m.rod((0.4, -1.95, 0), (0.4, -1.95, 6.0), 0.1, "steel", 6)
    m.save("water_tank")

    m = Model(8)
    m.box((0, 0, 0.1), (2.0, 1.2, 0.2), "steel")
    m.box((-0.25, 0, 0.75), (1.3, 1.0, 1.1), "iron_green")
    for i in range(6):
        m.box((-0.7 + i * 0.17, -0.51, 0.75), (0.07, 0.03, 0.8), "black")
    m.rod((0.7, 0, 0.2), (0.7, 0, 1.0), 0.32, "rust", 12)
    m.rod((-0.7, 0.2, 1.3), (-0.7, 0.2, 2.1), 0.07, "black", 7)
    m.box((0.2, -0.52, 1.05), (0.22, 0.02, 0.12), "glow_amber")
    m.save("generator")

    m = Model(9)
    for x in (-2.6, 2.6):
        m.rod((x, 0, 0), (x, 0, 4.4), 0.14, "steel", 8)
    m.box((0, 0, 6.5), (7.0, 0.35, 4.2), "steel")
    m.panel("ad_moss", (-1.75, -0.19, 6.5), 2.85, 3.8)
    m.panel("ad_volt", (1.75, -0.19, 6.5), 2.85, 3.8)
    m.box((0, -0.55, 4.4), (7.0, 0.8, 0.08), "rust")
    for x in (-2.4, 0, 2.4):
        m.box((x, -0.9, 4.5), (0.3, 0.3, 0.16), "steel")
    m.save("billboard")

    m = Model(10)
    m.box((0, 0, 1.0), (1.05, 0.72, 2.0), "iron_red")
    m.panel("win_lit_b", (-0.12, -0.37, 1.25), 0.65, 1.1)
    m.panel("board_moss", (0, -0.37, 1.9), 0.95, 0.18)
    m.box((0.38, -0.37, 1.15), (0.2, 0.03, 0.5), "black")
    m.box((-0.12, -0.37, 0.4), (0.65, 0.03, 0.22), "black")
    m.save("vending")

    m = Model(11)
    m.box((0, 0, 0.55), (0.55, 0.45, 1.1), "steel")
    m.box((0, -0.03, 1.38), (0.75, 0.3, 0.6), "iron_grey", tilt=-12)
    m.panel("shop_screens", (0, -0.22, 1.38), 0.6, 0.42)
    m.rod((0.28, 0.2, 1.6), (0.28, 0.2, 2.2), 0.015, "black", 4)
    m.save("terminal")

    m = Model(12)
    for x in (-0.8, 0.8):
        m.box((x, 0, 0.22), (0.14, 0.5, 0.45), "concrete")
    for y in (-0.18, 0.02, 0.2):
        m.box((0, y, 0.47), (2.0, 0.16, 0.05), "rust")
    m.box((0, 0.27, 0.78), (2.0, 0.06, 0.28), "rust")
    m.save("bench")

    m = Model(13)
    m.rod((0, 0, 0), (0, 0, 1.0), 0.28, "iron_green", 12)
    m.rod((0, 0, 1.0), (0, 0, 1.08), 0.31, "steel", 12)
    m.save("bin")

    m = Model(14)
    m.rod((0, 0, 0), (0, 0, 0.65), 0.15, "iron_red", 10)
    m.rod((0, 0, 0.65), (0, 0, 0.78), 0.18, "rust", 10)
    m.rod((-0.24, 0, 0.45), (0.24, 0, 0.45), 0.08, "rust", 8)
    m.save("hydrant")

    m = Model(15)
    m.box((0, 0, 0.65), (2.1, 1.1, 1.0), "iron_green")
    m.box((0, -0.05, 1.22), (2.15, 1.15, 0.08), "black", tilt=5)
    for x in (-0.85, 0.85):
        for y in (-0.42, 0.42):
            m.rod((x - 0.05, y, 0.1), (x + 0.05, y, 0.1), 0.1, "black", 8)
    m.save("dumpster")

    m = Model(16)
    m.box((0, 0, 0.012), (0.7, 0.4, 0.02), "black")
    for i in range(5):
        m.box((-0.27 + i * 0.135, 0, 0.025), (0.05, 0.36, 0.012), "steel")
    m.save("drain")

    m = Model(17)
    m.rod((0, 0, 0.0), (0, 0, 0.02), 0.4, "rust", 16)
    m.rod((0, 0, 0.02), (0, 0, 0.028), 0.3, "steel", 16)
    m.save("manhole")


# ------------------------------------------------------------------ the ground and the wires, straight from the layout


def bl(x, z, up=0.0):
    """Layout (east, south) to Blender (x, y); the export turns -Y into the workbench's south."""
    return (x, -z, up)


def flat(m, mat, rect, up):
    x0, z0, x1, z1 = rect
    m.quad(mat, [Vector(bl(x0, z1, up)), Vector(bl(x1, z1, up)), Vector(bl(x1, z0, up)), Vector(bl(x0, z0, up))])


def raised(m, mat, rect, height):
    x0, z0, x1, z1 = rect
    m.box(((x0 + x1) / 2, -(z0 + z1) / 2, height / 2), (x1 - x0, z1 - z0, height), "concrete", top=mat)


def ground(name="ground", kerb=None):
    """The game's own copy lies almost flat (people stand at 0 there) and stops at the district's west edge."""
    m = Model(33)
    w, h = LAYOUT["size"]
    west_open = kerb is None
    kerb = LAYOUT["kerb"] if kerb is None else kerb
    flat(m, "lot", (-260, -260, 390, 370), -0.02)  # the lots: old slab, everything sits on it
    for road in LAYOUT["carriageways"]:
        x0, z0, x1, z1 = road["rect"]
        flat(m, "asphalt", road["rect"], 0.004)
        along_x = road["axis"] == "x"
        other = [c["rect"] for c in LAYOUT["carriageways"] if c is not road]
        crossing = LAYOUT["crossings"]

        def marking(rect, mat="paint"):
            # no lane lines through a junction or across a crossing
            if not any(rect[0] < o[2] and o[0] < rect[2] and rect[1] < o[3] and o[1] < rect[3] for o in other + crossing):
                flat(m, mat, rect, 0.008)

        if along_x:
            if road["median"]:
                for lo, hi in ((road["median"][0], road["median"][0] + 0.14), (road["median"][1] - 0.14, road["median"][1])):
                    for i in range(int((x1 - x0) / 2)):
                        marking((x0 + i * 2, lo, x0 + i * 2 + 2, hi), "yellow")
                lane_lines = [(z0 + road["median"][0]) / 2, (road["median"][1] + z1) / 2]
            else:
                lane_lines = [(z0 + z1) / 2]
            for zc in lane_lines:
                for i in range(int((x1 - x0) / 6)):
                    marking((x0 + i * 6, zc - 0.07, x0 + i * 6 + 3, zc + 0.07))
            for zc in (z0 + 0.3, z1 - 0.3):
                for i in range(int((x1 - x0) / 2)):
                    marking((x0 + i * 2, zc - 0.06, x0 + i * 2 + 2, zc + 0.06))
        else:
            xc = (x0 + x1) / 2
            for i in range(int((z1 - z0) / 6)):
                marking((xc - 0.07, z0 + i * 6, xc + 0.07, z0 + i * 6 + 3))
    for c in LAYOUT["crossings"]:
        x0, z0, x1, z1 = c
        if (x1 - x0) < (z1 - z0):  # across an east-west road: bars run east-west
            z = z0 + 0.4
            while z + 0.5 < z1:
                flat(m, "paint", (x0, z, x1, z + 0.5), 0.009)
                z += 1.0
            road_edge = x0 - 1.0 if x0 < 63 else x1 + 0.7
            flat(m, "paint", (road_edge, 55.5 if x0 < 63 else 48.3, road_edge + 0.3, 61.7 if x0 < 63 else 54.5), 0.009)
        else:
            x = x0 + 0.4
            while x + 0.5 < x1:
                flat(m, "paint", (x, z0, x + 0.5, z1), 0.009)
                x += 1.0
    for f in LAYOUT["footways"]:
        raised(m, "paving", f, kerb)
    for x0, z0, x1, z1 in LAYOUT["beyond"]["roads"]:
        if x1 <= 0 and not west_open:
            continue
        flat(m, "asphalt", (x0, z0, x1, z1), 0.004)
        along_x = x1 - x0 > z1 - z0
        for i in range(int((x1 - x0 if along_x else z1 - z0) / 6)):
            if along_x:
                for zc in (51.25, 58.75):
                    flat(m, "paint", (x0 + i * 6, zc - 0.07, x0 + i * 6 + 3, zc + 0.07), 0.008)
                flat(m, "yellow", (x0 + i * 6, 54.5, x0 + i * 6 + 6, 54.64), 0.008)
                flat(m, "yellow", (x0 + i * 6, 55.36, x0 + i * 6 + 6, 55.5), 0.008)
            else:
                flat(m, "paint", (63.43, z0 + i * 6, 63.57, z0 + i * 6 + 3), 0.008)
    for f in LAYOUT["beyond"]["footways"]:
        if f[2] <= 0 and not west_open:
            continue
        raised(m, "paving", f, kerb)
    # weeds and oil along the gutters: life and neglect
    r = m.rng
    for _ in range(260):
        f = r.choice(LAYOUT["footways"])
        x, z = r.uniform(f[0], f[2]), r.uniform(f[1], f[3])
        for k in range(5):
            a = r.uniform(0, 6.28)
            m.rod(bl(x, z, kerb), bl(x + math.cos(a) * 0.12, z + math.sin(a) * 0.12, kerb + r.uniform(0.08, 0.3)), 0.012, "iron_green", 3)
    for _ in range(46):
        road = r.choice(LAYOUT["carriageways"])
        x0, z0, x1, z1 = road["rect"]
        x, z, rad = r.uniform(x0 + 1, x1 - 1), r.uniform(z0 + 1, z1 - 1), r.uniform(0.3, 1.2)
        ring = [bl(x + math.cos(i / 9 * math.tau) * rad * r.uniform(0.5, 1.2), z - math.sin(i / 9 * math.tau) * rad * r.uniform(0.3, 0.8), 0.006) for i in range(9)]
        bm = m._bm("black")
        bm.faces.new([bm.verts.new(p) for p in reversed(ring)])
    m.save(name)


def wires():
    m = Model(44)
    for w in LAYOUT["wires"]:
        a, b = w["a"], w["b"]
        pts = []
        for i in range(13):
            t = i / 12
            p = [a[k] + (b[k] - a[k]) * t for k in range(3)]
            p[1] -= w["sag"] * 4 * t * (1 - t)
            pts.append(Vector(bl(p[0], p[2], p[1])))
        radius = 0.022 if w["kind"] == "span" else 0.035
        for p, q in zip(pts, pts[1:]):
            m.rod(p, q, radius, "black", 4)
    m.save("wires")


BUILDERS = {
    **{f"mega_{k}": (lambda k=k: block(f"mega_{k}", k, False)) for k in "abcdefgh"},
    **{f"far_{k}": (lambda k=k: block(f"mega_{k}", k, True)) for k in "abcdefgh"},
    "highway": lambda: highway("highway", False), "highway_broken": lambda: highway("highway_broken", True),
    "bridge_short": lambda: bridge("bridge_short", 61), "bridge_long": lambda: bridge("bridge_long", 62),
    "tower_dead": tower_dead, "tower_corp": tower_corp,
    "tower_far": lambda: tower_far("tower_far", 101), "tower_far_b": lambda: tower_far("tower_far_b", 102),
    "tower_far_c": lambda: tower_far("tower_far_c", 103),
    "viaduct": lambda: viaduct(False), "viaduct_fallen": lambda: viaduct(True),
    "stall_food": lambda: stall("stall_food", "tarp_ochre", "board_noodle", 15),
    "stall_parts": lambda: stall("stall_parts", "tarp_blue", "board_repair", 16),
    "streetlight": streetlight, "pole": pole, "signal_dead": signal_dead,
    "wreck_car": lambda: vehicle("wreck_car", 4.4, 1.9, "iron_blue", 1.2, 17),
    "wreck_bus": lambda: vehicle("wreck_bus", 10.8, 2.5, "iron_red", 1.9, 18),
    "holo_koi": holo_koi, "holo_ring": holo_ring,
    "car_hatch": lambda: car("car_hatch", "car_blue", "hatch", 1), "car_sedan": lambda: car("car_sedan", "car_cream", "sedan", 2),
    "car_sport": lambda: car("car_sport", "car_red", "sport", 3), "car_old": lambda: car("car_old", "car_black", "sedan", 4),
    "car_green": lambda: car("car_green", "car_teal", "hatch", 5),
    "van": lambda: van("van", "car_grey", 6), "van_food": lambda: van("van_food", "car_green", 7),
    "taxi": lambda: van("taxi", "car_yellow", 8, True), "truck": lambda: truck("truck", 9), "truck_b": lambda: truck("truck_b", 10),
    "bus": lambda: bus("bus", 11), "trike": lambda: trike("trike", 12),
    "av": lambda: av("av", "car_black", 13), "av_police": lambda: av("av_police", "car_cream", 14),
    "train": lambda: train("train", 15), "monorail": monorail, "station": station,
    "lot": lot_things, "small": small_things, "ground": ground, "ground_game": lambda: ground("ground_game", 0.03), "wires": wires,
}

for key, build in BUILDERS.items():
    if not ONLY or key in ONLY:
        build()
        print("built", key)

# The textures are packed into each model; the loose copies are only the way there.
shutil.rmtree(TEX_DIR, ignore_errors=True)
