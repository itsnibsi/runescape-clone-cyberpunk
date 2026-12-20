"""Builds the megacity prototype kit, textures included, from the district layout.

Run: python tools/world/megacity.py
     blender --background --python tools/blender/megacity_kit.py -- client/models/drafts/megacity

Metres, Z up, front faces -Y, origin at the middle of the footprint on the ground (these are workbench drafts, not yet
placed on tiles). Textures are generated here (numpy) and packed into each .glb as JPEG. Footprints and heights come from
layout.json, so a model cannot drift from what the layout checked.
"""

import json
import math
import random
import shutil
import sys
from pathlib import Path

import bmesh
import bpy
import numpy as np
from mathutils import Matrix, Vector

OUT = Path(sys.argv[sys.argv.index("--") + 1]).resolve()
ONLY = sys.argv[sys.argv.index("--") + 2:]
LAYOUT = json.loads((OUT / "layout.json").read_text(encoding="utf8"))
CAT = LAYOUT["catalog"]
TEX_DIR = OUT / "textures"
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
    "asphalt": (tex_asphalt, 6.0, 0.72, 0),
    "paving": (tex_paving, 3.2, 0.85, 0),
    "lot": (tex_lot, 9.0, 0.92, 0),
    "yellow": (tex_yellow, 2.0, 0.8, 0),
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
GLOWS = {"glow_amber": ("#FF8C38", 4.0), "glow_cyan": ("#00D9D0", 2.5), "glow_red": ("#E04A3A", 3.0),
         "glow_warm": ("#FFC98A", 2.0), "glow_green": ("#C7FF48", 2.0)}


_SAVED = set()


def save_texture(name):
    path = TEX_DIR / f"{name}.jpg"
    if name in _SAVED:  # once a run: a texture from an older run may be out of date
        return path
    img = np.clip(TEXTURES[name][0](), 0, 1)
    rgba = np.ones((S, S, 4), dtype=np.float32)
    rgba[:, :, :3] = img[::-1]  # Blender's rows run bottom up
    out = bpy.data.images.new(name, S, S, alpha=True)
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
    def __init__(self, seed=1):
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


def shopfront(m, w, d, sign, lit, open_bay, wall):
    y = -d / 2
    # piers either side and in the middle, sign band over, a step
    for x in (-w / 2 + 0.25, w / 2 - 0.25):
        m.box((x, y - 0.06, GROUND_FLOOR / 2), (0.5, 0.14, GROUND_FLOOR), "concrete")
    inner = w - 1.0
    door_w = 1.3
    door_x = -inner / 2 + door_w / 2 + 0.1
    m.panel("black", (door_x, y - 0.01, 1.2), door_w, 2.4)
    m.box((door_x, y - 0.05, 2.45), (door_w + 0.2, 0.12, 0.12), "steel")
    m.box((door_x + 0.5, y - 0.08, 1.15), (0.06, 0.05, 0.3), "steel")
    rest = inner - door_w - 0.5
    rx = door_x + door_w / 2 + 0.3 + rest / 2
    if open_bay:
        m.panel("win_lit" if lit else "win_dark", (rx, y - 0.02, 1.55), rest, 2.3)
        m.box((rx, y - 0.35, 0.45), (rest, 0.7, 0.9), "iron_green", top="steel")  # counter
    else:
        m.panel("shutter", (rx, y - 0.03, 1.45), rest, 2.9)
        m.box((rx, y - 0.08, 2.95), (rest + 0.2, 0.2, 0.3), "steel")
    m.box((0, y - 0.09, 3.45), (w - 1.1, 0.16, 0.72), "black")
    m.panel(sign, (0, y - 0.18, 3.45), min(w - 1.4, 4.2), 0.62)
    m.box((0, y - 0.55, 3.0), (w - 0.6, 1.1, 0.08), "iron_grey" if m.rng.random() < 0.5 else "iron_red", tilt=10)
    m.box((0, y - 0.15, 0.06), (w - 0.6, 0.4, 0.12), "paving")
    m.box((w / 2 - 0.55, y - 0.14, 1.5), (0.45, 0.14, 0.6), "iron_grey")  # meter box
    m.rod((w / 2 - 0.55, y - 0.14, 1.8), (w / 2 - 0.55, y - 0.14, 7.4), 0.03, "black", 5)  # riser to the service drop


def block(name, wall, floors, sign, lit, open_bay, seed, burnt=False, hanging=None):
    w, d = CAT[name]["size"]
    m = Model(seed)
    body_top = GROUND_FLOOR + floors * FLOOR
    m.box((0, 0, body_top / 2), (w, d, body_top), wall, faces=("front", "back", "left", "right"))
    m.box((0, 0, body_top), (w, d, 0.3), "concrete")
    shopfront(m, w, d, "sign_dead" if burnt else sign, lit and not burnt, open_bay and not burnt, wall)
    damage = 2 if burnt else 99
    facade(m, w - 0.4, -d / 2, floors, GROUND_FLOOR, "front", 0.45, wall, damage)
    facade(m, w - 0.4, d / 2, floors, GROUND_FLOOR, "back", 0.3, wall, damage)
    for f in range(1, floors):
        m.box((0, -d / 2 - 0.04, GROUND_FLOOR + f * FLOOR), (w, 0.08, 0.22), "concrete")
    if floors >= 3:
        balcony(m, -w / 6, -d / 2, GROUND_FLOOR + FLOOR + 0.1, w * 0.42)
    # downpipe and conduit
    m.rod((-w / 2 + 0.12, -d / 2 - 0.12, body_top), (-w / 2 + 0.12, -d / 2 - 0.12, 0.2), 0.07, "rust", 7)
    top = body_top + 0.15
    if burnt:
        # the top storey has come in: broken parapet stumps, bent steel
        for i in range(14):
            x, y = m.rng.uniform(-w / 2 + 0.4, w / 2 - 0.4), m.rng.uniform(-d / 2 + 0.4, d / 2 - 0.4)
            m.box((x, y, top + 0.15), (m.rng.uniform(0.4, 1.6), m.rng.uniform(0.3, 1.0), 0.3), "concrete", turn=m.rng.uniform(0, 180))
        for x in (-w / 2 + 0.2, -w / 6, w / 6, w / 2 - 0.2):
            h = m.rng.uniform(0.6, 2.6)
            m.box((x, d / 2 - 0.2, top + h / 2), (0.4, 0.4, h), "concrete")
            m.rod((x, d / 2 - 0.2, top + h), (x + m.rng.uniform(-0.5, 0.5), d / 2 - 0.3, top + h + 0.8), 0.025, "rust", 4)
        m.box((0, -d / 2 + 0.9, top + 0.5), (w * 0.6, 1.8, 0.1), "tarp_blue", tilt=14)
    else:
        roof_kit(m, w, d, top, m.rng.uniform(0, 1.5))
    if hanging:
        x = w / 2 - 1.0
        m.box((x, -d / 2 - 0.2, GROUND_FLOOR + 2 * FLOOR - 0.6), (0.7, 0.28, 3.6), "black")
        m.panel(hanging, (x, -d / 2 - 0.35, GROUND_FLOOR + 2 * FLOOR - 0.6), 0.55, 3.4)
    m.save(name)


def tower_dead():
    name = "tower_dead"
    w, d = CAT[name]["size"]
    m = Model(71)
    solid_floors, total = 11, 16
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
    m.panel("sign_dead", (3.0, -d / 2 - 0.67, 24.0), 8.2, 5.0)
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
    m.panel("sign_cyan", (0, -d / 2 + 0.45, h - 3.2), 8.0, 3.0)
    for x in (-w / 2 + 0.4, w / 2 - 0.4):
        m.box((x, -d / 2 + 0.2, 5.2), (0.28, 0.5, 0.3), "iron_grey")  # cameras
        m.box((x, -d / 2 - 0.08, 5.2), (0.12, 0.08, 0.12), "glow_red")
    m.save(name)


def tower_far(name, seed):
    w, d = CAT[name]["size"]
    h = CAT[name]["h"]
    m = Model(seed)
    z, fw, fd = 0.0, w, d
    for step in (0.55, 0.3, 0.15):
        part = h * step
        m.box((0, 0, z + part / 2), (fw, fd, part), "panel")
        for row in range(int(part // 4)):
            zz = z + 2 + row * 4
            m.box((0, -fd / 2 - 0.06, zz), (fw - 2, 0.05, 1.5), "black")
            for i in range(int(fw // 2.4)):
                if m.rng.random() < 0.06:
                    m.box((-fw / 2 + 1.8 + i * 2.4, -fd / 2 - 0.12, zz), (1.4, 0.04, 1.2), m.rng.choice(["glow_warm", "glow_warm", "glow_cyan"]))
        z += part
        fw *= 0.78
        fd *= 0.78
    m.rod((0, 0, z), (0, 0, z + 14), 0.4, "steel", 6)
    m.box((0, 0, z + 14), (0.9, 0.9, 0.9), "glow_red")
    if seed % 2:
        m.box((0, -d / 2 - 0.2, h * 0.4), (w * 0.55, 0.3, h * 0.12), "black")
        m.panel("sign_magenta", (0, -d / 2 - 0.4, h * 0.4), w * 0.5, h * 0.105)
    m.save(name)


def containers():
    w, d = CAT["containers"]["size"]
    m = Model(91)
    mats = ["iron_red", "iron_green", "iron_blue", "iron_grey"]
    cw, cd, ch = 6.1, 2.45, 2.6
    for level in range(4):
        z = 0.15 + level * (ch + 0.12) + ch / 2
        for slot, x in enumerate((-3.6, 3.0)):
            if level == 3 and slot == 1:
                continue
            x += m.rng.uniform(-0.35, 0.35)
            mat = m.rng.choice(mats)
            y = 0.7
            m.box((x, y, z), (cw, cd * 1.55, ch), mat)
            for ex in (-cw / 2, 0, cw / 2):
                m.box((x + ex, y - cd * 0.775 - 0.03, z), (0.14, 0.08, ch), "steel")
            front = y - cd * 0.775 - 0.04
            m.panel(m.rng.choice(["win_lit", "win_dark", "win_lit_b", "win_dark_b"]), (x - 1.4, front, z + 0.15), 1.2, 1.2)
            m.panel("shutter" if m.rng.random() < 0.3 else "black", (x + 1.3, front, z - 0.25), 0.95, 2.1)
            if m.rng.random() < 0.5:
                m.box((x + 0.1, front - 0.45, z + 1.15), (1.8, 0.9, 0.05), m.rng.choice(["tarp_blue", "tarp_ochre"]), tilt=14)
        # walkway with rail in front of each level above the ground
        if level:
            zz = level * (ch + 0.12) + 0.12
            m.box((0, -1.9, zz), (w - 1.6, 1.2, 0.12), "steel")
            m.rod((-w / 2 + 0.8, -2.45, zz + 1.0), (w / 2 - 0.8, -2.45, zz + 1.0), 0.03, "rust", 5)
            for i in range(14):
                x = -w / 2 + 0.8 + i * (w - 1.6) / 13
                m.rod((x, -2.45, zz), (x, -2.45, zz + 1.0), 0.018, "rust", 4)
    # posts under the walkways and a stair up the east end
    for x in np.linspace(-w / 2 + 0.8, w / 2 - 0.8, 5):
        m.rod((x, -2.4, 0), (x, -2.4, 3 * (ch + 0.12) + 0.1), 0.06, "rust", 6)
    for level in range(3):
        z0 = level * (ch + 0.12) + 0.12 if level else 0.0
        z1 = (level + 1) * (ch + 0.12) + 0.12
        x0, x1 = (w / 2 - 0.3, w / 2 - 0.3)
        y0, y1 = (-3.3, -0.4) if level % 2 == 0 else (-0.4, -3.3)
        for i in range(10):
            t = (i + 0.5) / 10
            m.box((x0, y0 + (y1 - y0) * t, z0 + (z1 - z0) * t), (0.9, 0.3, 0.07), "steel")
        m.rod((x1 + 0.45, y0, z0 + 1.0), (x1 + 0.45, y1, z1 + 1.0), 0.03, "rust", 5)
    for _ in range(3):
        x = m.rng.uniform(-4, 4)
        m.rod((x, 1.0, 11.0), (x, 1.0, 12.4), 0.04, "steel", 5)
    m.rod((5.2, 1.0, 8.4), (5.2, 1.0, 9.6), 0.8, "rust", 12)
    m.save("containers")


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
        m.panel("sign_dead", (0, -length / 2 - 0.02, 2.6), 1.6, 0.34)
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


def shack(name, wall, roof, seed):
    """Built from what was lying about: tin walls, a tarp-patched roof held down by tyres."""
    w, d = CAT[name]["size"]
    m = Model(seed)
    h = CAT[name]["h"] - 0.5
    m.box((0, 0.1, h / 2), (w - 0.3, d - 0.4, h), wall, faces=("front", "back", "left", "right"))
    for x in (-w / 2 + 0.2, w / 2 - 0.2):
        m.rod((x, -d / 2 + 0.25, 0), (x, -d / 2 + 0.25, h + 0.2), 0.06, "rust", 5)
    m.box((0, 0, h + 0.18), (w, d, 0.08), roof, tilt=6)
    m.box((w * 0.18, 0.2, h + 0.3), (w * 0.4, d * 0.5, 0.04), "tarp_blue" if seed % 2 else "tarp_ochre", turn=9, tilt=6)
    for i in range(3):
        m.rod((-w / 3 + i * w / 3, 0.3, h + 0.3), (-w / 3 + i * w / 3, 0.3, h + 0.46), 0.3, "black", 10)
    front = -d / 2 + 0.19
    m.panel("black", (-w * 0.2, front, 1.0), 0.95, 2.0)
    m.panel("win_lit" if seed % 3 else "win_dark", (w * 0.2, front, 1.45), 1.1, 0.9)
    m.rod((w / 2 - 0.6, d / 2 - 0.7, h), (w / 2 - 0.6, d / 2 - 0.7, h + 1.5), 0.1, "rust", 7)
    m.rod((-w / 2 + 0.5, -d / 2 + 0.6, 0), (-w / 2 + 0.5, -d / 2 + 0.6, 0.9), 0.3, "iron_blue", 10)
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
    m.panel("sign_magenta", (0, -0.19, 6.5), 6.6, 3.8)
    m.box((0, -0.55, 4.4), (7.0, 0.8, 0.08), "rust")
    for x in (-2.4, 0, 2.4):
        m.box((x, -0.9, 4.5), (0.3, 0.3, 0.16), "steel")
    m.save("billboard")

    m = Model(10)
    m.box((0, 0, 1.0), (1.05, 0.72, 2.0), "iron_red")
    m.panel("win_lit_b", (-0.12, -0.37, 1.25), 0.65, 1.1)
    m.panel("sign_amber", (0, -0.37, 1.9), 0.95, 0.16)
    m.box((0.38, -0.37, 1.15), (0.2, 0.03, 0.5), "black")
    m.box((-0.12, -0.37, 0.4), (0.65, 0.03, 0.22), "black")
    m.save("vending")

    m = Model(11)
    m.box((0, 0, 0.55), (0.55, 0.45, 1.1), "steel")
    m.box((0, -0.03, 1.38), (0.75, 0.3, 0.6), "iron_grey", tilt=-12)
    m.panel("sign_cyan", (0, -0.22, 1.38), 0.6, 0.42)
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


def ground():
    m = Model(33)
    w, h = LAYOUT["size"]
    kerb = LAYOUT["kerb"]
    flat(m, "lot", (-90, -130, w + 90, h + 80), -0.02)  # the lots: old slab, everything sits on it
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
    m.save("ground")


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
    "block_a": lambda: block("block_a", "panel", 3, "sign_amber", True, True, 11),
    "block_b": lambda: block("block_b", "iron_grey", 2, "sign_magenta", True, False, 12, hanging="sign_magenta"),
    "block_c": lambda: block("block_c", "concrete", 4, "sign_cyan", True, True, 13, hanging="sign_amber"),
    "block_burnt": lambda: block("block_burnt", "panel", 3, "sign_dead", False, False, 14, burnt=True),
    "tower_dead": tower_dead, "tower_corp": tower_corp,
    "tower_far": lambda: tower_far("tower_far", 101), "tower_far_b": lambda: tower_far("tower_far_b", 102),
    "containers": containers,
    "viaduct": lambda: viaduct(False), "viaduct_fallen": lambda: viaduct(True),
    "stall_food": lambda: stall("stall_food", "tarp_ochre", "sign_amber", 15),
    "stall_parts": lambda: stall("stall_parts", "tarp_blue", "sign_cyan", 16),
    "streetlight": streetlight, "pole": pole, "signal_dead": signal_dead,
    "wreck_car": lambda: vehicle("wreck_car", 4.4, 1.9, "iron_blue", 1.2, 17),
    "wreck_bus": lambda: vehicle("wreck_bus", 10.8, 2.5, "iron_red", 1.9, 18),
    "shack_a": lambda: shack("shack_a", "iron_red", "iron_grey", 21),
    "shack_b": lambda: shack("shack_b", "iron_green", "iron_red", 22),
    "lot": lot_things, "small": small_things, "ground": ground, "wires": wires,
}

for key, build in BUILDERS.items():
    if not ONLY or key in ONLY:
        build()
        print("built", key)

# The textures are packed into each model; the loose copies are only the way there.
shutil.rmtree(TEX_DIR, ignore_errors=True)
