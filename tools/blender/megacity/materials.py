"""Which texture each material wears, and saving them for Blender."""

import bpy
import numpy as np

from . import art
from .config import TEX_DIR
from .paint import (
    fbm, solid, streaks, tex_asphalt, tex_brass, tex_car, tex_concrete, tex_corrugated, tex_glass, tex_glyphs,
    tex_hazard, tex_lot, tex_paint, tex_panel, tex_paving, tex_rust, tex_shutter, tex_steel, tex_tarp, tex_yellow,
    window,
)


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
