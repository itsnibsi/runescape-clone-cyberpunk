"""Builds the west of the junction as .glb files for the client: the dead solar field, the wheat country and Grainhold.

Run: blender --background --python tools/blender/west_kit.py -- client/models/west

Same rules and same `Model` as town_kit.py (read from it, so the two cannot drift): metres, Z up, facing -Y, vertex
colours. Every model is built centred on its footprint; the .tscn beside it stands it on the footprint and carries its
lights. Bare `.glb` files (no .tscn) are small things drawn in batches.
"""

import math
import random
import sys
from pathlib import Path

import bmesh
import bpy
from mathutils import Matrix, Vector

_town = (Path(__file__).parent / "town_kit.py").read_text(encoding="utf-8")
exec(_town.split("\ndef house(")[0])

PI = math.pi
CELL = [(0.035, 0.05, 0.10), (0.045, 0.065, 0.13), (0.03, 0.04, 0.075), (0.055, 0.075, 0.12)]
DUSTY = [(0.27, 0.27, 0.26), (0.33, 0.32, 0.29), (0.22, 0.23, 0.24)]
ALU = [(0.46, 0.47, 0.47), (0.38, 0.39, 0.39)]
GALV = [(0.33, 0.34, 0.33), (0.28, 0.29, 0.29)]
RUST = [(0.33, 0.14, 0.06), (0.26, 0.11, 0.05), (0.39, 0.19, 0.08)]
CONC = [(0.46, 0.44, 0.40), (0.40, 0.39, 0.36), (0.51, 0.48, 0.43)]
VINE = [(0.13, 0.21, 0.06), (0.19, 0.26, 0.08), (0.10, 0.16, 0.05)]
DRY = [(0.52, 0.41, 0.15), (0.45, 0.35, 0.12), (0.58, 0.47, 0.19)]
YELLOW = [(0.62, 0.44, 0.06)]
L_GREENS_S = [(0.24, 0.38, 0.10), (0.33, 0.44, 0.14)]
RED = [(0.40, 0.09, 0.06), (0.34, 0.07, 0.05), (0.45, 0.12, 0.07)]
WHITE = [(0.62, 0.60, 0.53), (0.55, 0.53, 0.47), (0.68, 0.66, 0.59)]
GREEN = [(0.17, 0.28, 0.17), (0.14, 0.23, 0.15), (0.21, 0.32, 0.19)]
WEATHERED = [(0.31, 0.27, 0.22), (0.26, 0.23, 0.19), (0.36, 0.31, 0.25)]
SOIL = [(0.15, 0.10, 0.06), (0.19, 0.13, 0.08)]
DARK = (0.04, 0.05, 0.06)
OUT_RES = "res://models/west/"


def cyl(m, centre, r, height, palette, sides=12, turn=(0, 0, 0), top=None, high=False):
    bm, layer = (m.high, m.high_colour) if high else (m.solid, m.colour)
    rot = Matrix.Rotation(turn[2], 4, "Z") @ Matrix.Rotation(turn[1], 4, "Y") @ Matrix.Rotation(turn[0], 4, "X")
    made = bmesh.ops.create_cone(bm, cap_ends=True, segments=sides, radius1=r, radius2=r if top is None else top,
                                 depth=height, matrix=Matrix.Translation(centre) @ rot)
    base = m.rng.choice(palette) if isinstance(palette, list) else palette
    for face in {f for v in made["verts"] for f in v.link_faces}:
        shade = m.rng.uniform(0.84, 1.1)
        for loop in face.loops:
            dirt = 0.55 + 0.45 * min(max(loop.vert.co.z / m.grime_height, 0.0), 1.0)
            loop[layer] = (*(min(c * shade * dirt, 1.0) for c in base), 1.0)


def beam(m, a, b, thick, palette, high=False):
    a, b = Vector(a), Vector(b)
    d = b - a
    yaw = math.atan2(d.y, d.x)
    pitch = -math.atan2(d.z, math.hypot(d.x, d.y))
    m.box((a + b) / 2, (d.length, thick, thick), palette, (0, pitch, yaw), high=high)


def piece(name, seed, footprint, build, lights=(), grime=1.6):
    """One model and the .tscn that stands it on its footprint. Lights are (east, north, up, energy, reach) from the
    footprint's centre."""
    m = Model(seed, grime_height=grime)
    build(m, m.rng)
    m.save(name)
    x, z = footprint[0] / 2 - 0.5, 0.5 - footprint[1] / 2
    root = "".join(part.title() for part in name.split("_"))
    lines = ["[gd_scene format=3]", "",
             '[ext_resource type="Script" path="res://scripts/models/town_piece.gd" id="1"]',
             f'[ext_resource type="PackedScene" path="{OUT_RES}{name}.glb" id="2"]', "",
             f'[node name="{root}" type="Node3D"]', 'script = ExtResource("1")', "",
             '[node name="Model" parent="." instance=ExtResource("2")]',
             f"transform = Transform3D(1, 0, 0, 0, 1, 0, 0, 0, 1, {x:.2f}, 0, {z:.2f})"]
    for i, (e, n, up, energy, reach) in enumerate(lights):
        lines += ["", f'[node name="Light{i}" type="OmniLight3D" parent="."]',
                  f"transform = Transform3D(1, 0, 0, 0, 1, 0, 0, 0, 1, {x + e:.2f}, {up:.2f}, {z - n:.2f})",
                  "light_color = Color(1, 0.6, 0.26, 1)", f"light_energy = {energy}", f"omni_range = {reach}",
                  "distance_fade_enabled = true", "distance_fade_begin = 48.0", "distance_fade_length = 14.0"]
    (OUT / f"{name}.tscn").write_text("\n".join(lines) + "\n", newline="\n")


def bare(name, seed, build):
    m = Model(seed, grime_height=0.4)
    lin = m.box
    def box(centre, size, palette, *a, **k):
        p = palette if isinstance(palette, list) else [palette]
        lin(centre, size, [tuple(c ** 2.2 for c in q) for q in p], *a, **k)
    m.box = box
    build(m, m.rng)
    m.save(name)


def tuft(m, rng, x, y, palette, h=0.5, n=6, spread=0.3):
    for _ in range(n):
        hh = h * rng.uniform(0.6, 1.2)
        m.box((x + rng.uniform(-spread, spread), y + rng.uniform(-spread, spread), hh / 2), (0.05, 0.03, hh), palette,
              (rng.uniform(-0.3, 0.3), rng.uniform(-0.3, 0.3), rng.uniform(0, PI)))


# ================================================================ the dead solar field
TILT = 0.24


def table_point(u, v, lift=0.0, sag=0.0):
    """A point on a table's sloping top: u east along it, v north up it."""
    z = 2.75 + v * math.sin(TILT) + lift - sag * math.cos(u / 2.4 * PI / 2)
    return (u, v * math.cos(TILT), z)


def solar_table(m, rng, missing=0.08, dusty=0.3, sag=0.0, vines=0, hanging=0):
    for x in (-1.7, 1.7):
        m.box((x, 0, 1.33), (0.14, 0.14, 2.66), GALV)
        m.box((x, 0, 0.12), (0.42, 0.42, 0.24), CONC)
        beam(m, (x, 0, 1.7), (x, 0.85, 2.88), 0.08, GALV)
        beam(m, (x, 0, 1.7), (x, -0.85, 2.47), 0.08, GALV)
    for v in (-1.0, 0.0, 1.0):
        beam(m, table_point(-2.35, v, -0.1), table_point(2.35, v, -0.1), 0.08, GALV)
    gone = 0
    for i in range(6):
        for j in range(3):
            u, v = -1.975 + i * 0.79, -0.93 + j * 0.93
            if rng.random() < missing:
                if gone < hanging:
                    gone += 1
                    x, y, z = table_point(u, v, sag=sag)
                    m.box((x, y, z - 0.55), (0.74, 0.05, 0.88), DUSTY, (0.15, rng.uniform(-0.5, 0.5), 0))
                continue
            droop = sag * math.cos(u / 2.4 * PI / 2)
            turn = (TILT + rng.uniform(-0.02, 0.02), rng.uniform(-0.03, 0.03) - (0.18 * droop * u), 0)
            m.box(table_point(u, v, sag=sag), (0.77, 0.9, 0.04), ALU, turn)
            m.box(table_point(u, v, 0.03, sag), (0.72, 0.85, 0.03), DUSTY if rng.random() < dusty else CELL, turn)
    for _ in range(vines):
        x = rng.choice((-1.7, 1.7)) + rng.uniform(-0.2, 0.2)
        for k in range(7):
            m.box((x + rng.uniform(-0.3, 0.3), rng.uniform(-0.3, 0.3), 0.3 + k * 0.38),
                  (rng.uniform(0.3, 0.7), rng.uniform(0.3, 0.7), 0.45), VINE, (0, 0, rng.uniform(0, PI)))
        for _ in range(5):
            u = rng.uniform(-2.2, 2.2)
            x2, y2, z2 = table_point(u, -1.35)
            hh = rng.uniform(0.5, 1.2)
            m.box((x2, y2, z2 - hh / 2), (0.22, 0.12, hh), VINE)


def solar_fallen(m, rng, scatter):
    lean = 0.95
    for i in range(6):
        for j in range(3):
            if rng.random() < 0.35:
                continue
            s = 0.25 + j * 0.9
            m.box((-1.975 + i * 0.79, -0.7 + s * math.cos(lean), 0.1 + s * math.sin(lean)), (0.75, 0.87, 0.04),
                  DUSTY if rng.random() < 0.6 else CELL, (lean, rng.uniform(-0.08, 0.08), 0))
    for x in (-1.7, 1.7):
        m.box((x, 0.95, 0.95), (0.14, 0.14, 2.1), RUST, (0.5, 0, 0))
        m.box((x, 1.3, 0.12), (0.42, 0.42, 0.24), CONC)
    for _ in range(scatter):
        m.box((rng.uniform(-2.0, 2.0), rng.uniform(-1.1, -0.5), 0.04), (0.7, 0.8, 0.04), DUSTY + CELL,
              (rng.uniform(-0.12, 0.12), rng.uniform(-0.12, 0.12), rng.uniform(0, PI)))
    for _ in range(5):
        tuft(m, rng, rng.uniform(-2, 2), rng.uniform(-1.2, 1.2), DRY)


def inverter_hut(m, rng):
    m.box((0, 0, 0.12), (4.3, 3.3, 0.24), CONC)
    m.box((0, 0, 1.55), (3.9, 2.7, 2.7), CONC)
    m.box((0, 0, 3.0), (4.3, 3.1, 0.2), GALV, (0.05, 0, 0))
    for x in (-1.2, -0.3):
        for k in range(6):
            m.box((x, -1.38, 0.7 + k * 0.2), (0.75, 0.08, 0.09), GALV, (0.5, 0, 0))
    m.box((1.0, -1.4, 1.25), (1.0, 0.1, 2.1), GREEN)
    m.box((1.0, -1.47, 2.0), (0.5, 0.05, 0.4), YELLOW)
    m.box((1.75, -1.42, 2.6), (0.14, 0.14, 0.14), WARM, glow=True)
    for k in range(9):
        m.box((-1.8 + k * 0.45, -1.37, 2.72), (0.22, 0.05, 0.16), YELLOW if k % 2 else [DARK])
    m.box((-2.0, 0.6, 1.3), (0.12, 0.7, 1.9), RUST)
    for _ in range(4):
        tuft(m, rng, rng.uniform(-1.9, 1.9), -1.5, DRY, 0.4, 4, 0.12)


def combiner(m, rng):
    m.box((0, 0, 0.55), (0.1, 0.1, 1.1), GALV)
    m.box((0, -0.05, 1.25), (0.62, 0.26, 0.78), ALU)
    m.box((0, -0.19, 1.45), (0.22, 0.03, 0.2), YELLOW)
    m.box((0.45, -0.05, 0.75), (0.34, 0.04, 0.7), ALU, (0, 0.35, 0.5))
    for k in range(3):
        beam(m, (-0.15 + k * 0.15, 0, 0.9), (-0.35 + k * 0.3, rng.uniform(-0.35, 0.35), 0.02), 0.035, [DARK])


def panel_stack(m, rng):
    for pile, (x, y, n) in enumerate(((-0.42, 0.3, 9), (0.45, 0.25, 6), (0.0, -0.55, 4))):
        for k in range(n):
            m.box((x, y, 0.14 + k * 0.055), (0.78, 0.9, 0.045), DUSTY if k % 3 else CELL, (0, 0, rng.uniform(-0.09, 0.09) + pile))
        m.box((x, y, 0.06), (0.85, 0.7, 0.11), WOOD, (0, 0, pile))


def scav_camp(m, rng):
    for x, y in ((-2.0, -0.6), (0.4, -0.6), (-2.0, 1.2), (0.4, 1.2)):
        m.box((x, y, 1.05 if y < 0 else 0.75), (0.12, 0.12, 2.1 if y < 0 else 1.5), WOOD)
    for i in range(3):
        for j in range(2):
            m.box((-1.62 + i * 0.82, -0.18 + j * 0.92, 1.9 - j * 0.3), (0.8, 0.94, 0.04), DUSTY + CELL, (-0.33, 0, 0))
    m.box((-0.8, 1.22, 0.75), (2.5, 0.05, 1.35), CLOTH[2:3], (0.04, 0, 0))
    m.box((-0.9, 0.55, 0.22), (1.9, 0.75, 0.2), CLOTH[1:2])
    m.box((-1.6, 0.55, 0.38), (0.4, 0.6, 0.14), CLOTH[3:])
    cyl(m, (1.55, -0.55, 0.12), 0.5, 0.24, CONC, 9)
    for k in range(4):
        m.box((1.55, -0.55, 0.32 + k * 0.05), (0.55, 0.12, 0.12), WOOD, (0, 0.2, k * 0.8))
    m.box((1.55, -0.55, 0.42), (0.3, 0.3, 0.22), (1.0, 0.33, 0.06), glow=True)
    m.box((1.75, 0.95, 0.25), (0.55, 0.45, 0.5), WOOD, (0, 0, 0.3))
    cyl(m, (1.1, 1.1, 0.42), 0.29, 0.84, RUST, 10)
    m.box((0.45, -0.62, 1.75), (0.16, 0.16, 0.26), WARM, glow=True)


def wreck_truck(m, rng):
    m.box((0, 0, 0.62), (4.7, 1.75, 0.22), RUST)
    m.box((-1.55, 0, 1.45), (1.55, 1.8, 1.5), WHITE)
    m.box((-2.34, 0, 1.75), (0.06, 1.5, 0.6), [DARK])
    for side in (-1, 1):
        m.box((-1.55, side * 0.92, 1.8), (1.0, 0.05, 0.55), [DARK])
        for x in (-1.6, 1.45):
            cyl(m, (x, side * 0.95, 0.4 if x > 0 or side > 0 else 0.3), 0.43, 0.3, [(0.05, 0.05, 0.05)], 12, (PI / 2, 0, 0))
        m.box((0.85, side * 0.9, 1.05), (2.9, 0.08, 0.7), RUST)
    m.box((2.3, 0, 1.05), (0.08, 1.8, 0.7), RUST, (0, 0.6, 0))
    m.box((0.8, 0, 2.15), (0.12, 0.12, 2.6), YELLOW, (0, 1.15, 0))
    for k in range(3):
        m.box((0.7, 0.1, 0.82 + k * 0.07), (1.8, 0.95, 0.05), DUSTY, (0, 0, rng.uniform(-0.15, 0.15)))
    for _ in range(5):
        tuft(m, rng, rng.uniform(-2.3, 2.3), rng.choice((-1.15, 1.15)), DRY, 0.5, 4, 0.15)


def flood_mast(m, rng):
    m.box((0, 0, 0.2), (0.8, 0.8, 0.4), CONC)
    cyl(m, (0, 0, 4.6), 0.14, 8.8, GALV, 8, top=0.09)
    m.box((0, 0, 9.0), (1.5, 0.12, 0.12), GALV, high=True)
    for x, t in ((-0.6, -0.7), (0.0, -1.25), (0.6, -0.5)):
        m.box((x, -0.12, 9.15), (0.42, 0.3, 0.32), [DARK], (t, 0, 0), high=True)
    for _ in range(6):
        m.box((rng.uniform(-0.2, 0.2), rng.uniform(-0.2, 0.2), rng.uniform(8.6, 9.5)), (0.5, 0.4, 0.14), WEATHERED, (0, 0, rng.uniform(0, PI)), high=True)


def field_sign(m, rng):
    for x in (-0.75, 0.75):
        m.box((x, 0, 1.2), (0.12, 0.12, 2.4), GALV, (0, 0.04, 0))
    m.box((0, -0.09, 1.85), (1.95, 0.07, 1.1), WHITE, (0, 0.05, 0))
    m.box((0, -0.14, 2.2), (1.8, 0.04, 0.24), YELLOW, (0, 0.05, 0))
    for k, w in enumerate((1.4, 1.55, 0.9)):
        m.box((-0.15 + w * 0.05, -0.14, 1.82 - k * 0.22), (w, 0.04, 0.09), [DARK], (0, 0.05, 0))
    m.box((0.45, -0.17, 1.6), (0.75, 0.03, 0.1), RED, (0, -0.45, 0))


def halt(m, rng):
    m.box((0, -1.55, 0.28), (13.6, 2.6, 0.56), CONC)
    for x in range(-6, 7):
        m.box((x, -2.78, 0.59), (0.92, 0.18, 0.06), YELLOW if x % 2 else WHITE)
    for x in (-4.2, -1.4, 1.4, 4.2):
        m.box((x, -0.55, 1.85), (0.16, 0.16, 2.6), GALV)
        beam(m, (x, -0.55, 2.6), (x, -2.2, 3.15), 0.1, GALV)
    for i in range(12):
        for j in range(3):
            if rng.random() < 0.1:
                continue
            m.box((-4.55 + i * 0.83, -2.15 + j * 0.9, 3.33 - j * 0.14), (0.8, 0.9, 0.05), DUSTY if rng.random() < 0.3 else CELL, (-0.15, 0, 0))
    m.box((3.6, 0.95, 1.55), (5.0, 2.1, 3.1), WEATHERED)
    for k in range(11):
        m.box((1.33 + k * 0.45, -0.13, 1.55), (0.42, 0.06, 3.05), SHEET if k % 4 == 1 else WEATHERED)
    m.box((3.6, 0.9, 3.28), (5.5, 2.5, 0.16), SHEET, (0.12, 0, 0))
    m.box((2.4, -0.2, 1.55), (1.0, 0.08, 2.05), GREEN)
    m.box((4.5, -0.2, 2.0), (1.5, 0.08, 0.95), WARM, glow=True)
    m.box((-5.9, -0.6, 1.75), (0.12, 0.12, 2.4), GALV)
    m.box((-4.95, -0.62, 2.65), (2.1, 0.09, 0.55), WHITE)
    m.box((-4.95, -0.68, 2.65), (1.6, 0.04, 0.14), [DARK])
    m.box((-1.4, -0.95, 0.98), (2.0, 0.45, 0.1), WOOD)
    for x in (-2.2, -0.6):
        m.box((x, -0.95, 0.75), (0.12, 0.4, 0.4), STEEL)
    cyl(m, (-3.2, 0.95, 1.15), 0.9, 2.3, RUST, 14)


def weeds_dry(m, rng):
    tuft(m, rng, 0, 0, DRY, 0.55, 10, 0.4)
    tuft(m, rng, 0.2, -0.1, VINE, 0.35, 5, 0.3)


def glass(m, rng):
    for _ in range(9):
        m.box((rng.uniform(-0.6, 0.6), rng.uniform(-0.6, 0.6), 0.03), (rng.uniform(0.15, 0.5), rng.uniform(0.12, 0.4), 0.03),
              CELL + DUSTY, (0, 0, rng.uniform(0, PI)))


def cable(m, rng):
    x, y = -0.9, 0.0
    for _ in range(7):
        nx, ny = x + 0.28, y + rng.uniform(-0.3, 0.3)
        beam(m, (x, y, 0.04), (nx, ny, 0.04), 0.06, [DARK, (0.3, 0.09, 0.04)])
        x, y = nx, ny


bare("solar_table_a", 401, lambda m, r: solar_table(m, r))
bare("solar_table_b", 402, lambda m, r: solar_table(m, r, missing=0.3, dusty=0.55, hanging=2))
bare("solar_table_c", 403, lambda m, r: solar_table(m, r, missing=0.16, dusty=0.45, sag=0.5, hanging=1))
bare("solar_table_d", 404, lambda m, r: solar_table(m, r, missing=0.2, dusty=0.6, vines=2))
piece("solar_fallen_a", 405, (5, 3), lambda m, r: solar_fallen(m, r, 5))
piece("solar_fallen_b", 406, (5, 3), lambda m, r: solar_fallen(m, r, 9))
piece("inverter_hut", 407, (5, 4), inverter_hut, [(1.75, -1.9, 2.5, 1.6, 6.5)])
piece("combiner", 408, (1, 1), combiner)
piece("panel_stack", 409, (2, 2), panel_stack)
piece("scav_camp", 410, (5, 3), scav_camp, [(1.55, 0.55, 1.1, 3.0, 8.0)])
piece("wreck_truck", 411, (6, 3), wreck_truck)
piece("flood_mast", 412, (1, 1), flood_mast)
piece("field_sign", 413, (2, 1), field_sign)
piece("array_halt", 414, (14, 6), halt, [(4.5, -1.0, 2.2, 2.6, 9.0), (-2.0, -1.6, 2.7, 1.8, 8.0)])
for n_, s_, b_ in (("weeds_dry", 420, weeds_dry), ("glass", 421, glass), ("cable", 422, cable)):
    bare(n_, s_, b_)


# ================================================================ wheat country
def clapboard(m, rng, w, d, h, palette, z0=0.0):
    m.box((0, 0, z0 + h / 2), (w - 0.08, d - 0.08, h), palette)
    rows = int(h / 0.32)
    for k in range(rows):
        z = z0 + (k + 0.5) * h / rows
        for side in (-1, 1):
            m.box((0, side * d / 2, z), (w, 0.07, h / rows - 0.03), palette)
            m.box((side * w / 2, 0, z), (0.07, d, h / rows - 0.03), palette)


def gable(m, rng, w, d, eave, rise, palette, wall, over=0.45, solar=False, ridge_x=True):
    """A pitched roof on walls `w` by `d` whose tops are at `eave`, ridge running east-west unless told otherwise."""
    span, run = (d, w) if ridge_x else (w, d)
    slope = math.atan2(rise, span / 2)
    length = math.hypot(span / 2 + over, rise + over * math.tan(slope))
    n = max(3, int((run + 2 * over) / 0.95))
    step = (run + 2 * over) / n
    for side in (-1, 1):
        for i in range(n):
            t = -run / 2 - over + (i + 0.5) * step
            c = side * (span / 2 + over) / 2
            z = eave + rise - (rise + over * math.tan(slope)) / 2 + 0.06
            pal = SHEET if rng.random() < 0.18 else palette
            if solar and side == -1 and 1 <= i < n - 1:
                pal = CELL
            if ridge_x:
                m.box((t, c, z), (step - 0.02, length, 0.09), pal, (-side * slope, 0, 0))
            else:
                m.box((c, t, z), (length, step - 0.02, 0.09), pal, (0, side * slope, 0))
    steps = 9
    for k in range(steps):
        z = eave + (k + 0.5) * rise / steps
        wid = span * (1 - (k + 0.5) / steps)
        size = (run, wid, rise / steps + 0.01) if ridge_x else (wid, run, rise / steps + 0.01)
        m.box((0, 0, z), size, wall)


def window(m, x, y, z, lit, w=1.0, h=1.25, axis="y"):
    out = -1 if (y if axis == "y" else x) < 0 else 1
    def put(dx, dz, sx, sz, depth, pal, glow=False, push=0.0):
        if axis == "y":
            m.box((x + dx, y + out * push, z + dz), (sx, depth, sz), pal, glow=glow)
        else:
            m.box((x + out * push, y + dx, z + dz), (depth, sx, sz), pal, glow=glow)
    put(0, 0, w + 0.22, h + 0.22, 0.12, WHITE, push=0.05)
    put(0, 0, w, h, 0.1, WARM if lit else DARK, lit, push=0.1)
    put(0, 0, 0.07, h, 0.06, WHITE, push=0.16)
    put(0, 0, w, 0.07, 0.06, WHITE, push=0.16)


def door(m, x, y, palette=GREEN, w=1.05, h=2.15):
    m.box((x, y - 0.06, h / 2), (w + 0.2, 0.1, h + 0.12), WHITE)
    m.box((x, y - 0.12, h / 2), (w, 0.1, h), palette)
    m.box((x + w * 0.33, y - 0.2, 1.05), (0.08, 0.08, 0.08), STEEL)


def farmhouse(m, rng, palette, roof, porch_side):
    w, d, h = 7.4, 5.2, 5.4
    yb = 0.8
    old = m.box
    def shifted(c, s, p, t=(0, 0, 0), **k):
        old((c[0], c[1] + yb, c[2]), s, p, t, **k)
    m.box = shifted
    clapboard(m, rng, w, d, h, palette)
    gable(m, rng, w, d, h, 2.3, roof, palette, solar=True)
    for z in (1.75, 4.25):
        for x in (-2.4, 0.0, 2.4):
            if z < 3 and x == 0:
                continue
            window(m, x, -d / 2, z, rng.random() < 0.6)
            window(m, x, d / 2, z, rng.random() < 0.3)
    door(m, 0, -d / 2, RED)
    m.box((porch_side * 2.4, 1.2, 8.0), (0.7, 0.7, 2.6), BRICK)
    m.box = old
    front = -d / 2 + yb
    m.box((0, front - 1.0, 0.2), (w + 0.2, 2.0, 0.4), WEATHERED)
    for x in (-3.55, -1.2, 1.2, 3.55):
        m.box((x, front - 1.85, 1.6), (0.14, 0.14, 2.5), WHITE)
    m.box((0, front - 1.02, 2.95), (w + 0.4, 2.15, 0.1), roof, (0.16, 0, 0))
    m.box((0, front - 1.95, 0.95), (w - 1.6, 0.07, 0.08), WHITE)
    m.box((porch_side * 2.4, front - 0.6, 0.65), (1.5, 0.5, 0.5), WOOD)
    m.box((0.85, front - 0.2, 2.45), (0.2, 0.2, 0.2), WARM, glow=True)


def barn(m, rng):
    w, d, h = 9.4, 6.6, 4.2
    for x in range(12):
        t = -w / 2 + (x + 0.5) * w / 12
        for side in (-1, 1):
            m.box((t, side * d / 2, h / 2), (w / 12 - 0.03, 0.1, h), WEATHERED if rng.random() < 0.15 else RED)
    for y in range(8):
        t = -d / 2 + (y + 0.5) * d / 8
        for side in (-1, 1):
            m.box((side * w / 2, t, h / 2), (0.1, d / 8 - 0.03, h), WEATHERED if rng.random() < 0.15 else RED)
    m.box((0, 0, h / 2), (w - 0.1, d - 0.1, h), RED)
    gable(m, rng, w, d, h, 3.0, GALV, RED, over=0.28)
    for s in (-1, 1):
        m.box((s * 1.2, -d / 2 - 0.1, 1.6), (2.3, 0.1, 3.2), RED)
        for diag in (-1, 1):
            m.box((s * 1.2, -d / 2 - 0.18, 1.6), (3.7, 0.06, 0.16), WHITE, (0, diag * 0.95, 0))
    m.box((0, -d / 2 - 0.12, 3.32), (5.0, 0.12, 0.12), STEEL)
    m.box((0, -d / 2 - 0.12, 4.9), (1.3, 0.12, 1.2), DARK)
    m.box((0, -d / 2 - 0.3, 3.75), (0.22, 0.22, 0.18), WARM, glow=True)


def machine_shed(m, rng):
    w, d = 8.6, 5.6
    for x in (-w / 2, -w / 6, w / 6, w / 2):
        for y in (-d / 2, d / 2):
            m.box((x, y, 1.8 if y < 0 else 1.5), (0.2, 0.2, 3.6 if y < 0 else 3.0), WOOD)
    for i in range(10):
        m.box((-w / 2 - 0.3 + (i + 0.5) * (w + 0.6) / 10, 0, 3.4), ((w + 0.6) / 10 - 0.02, d + 0.9, 0.07),
              SHEET, (-0.105, 0, 0))
        t = -w / 2 + (i + 0.5) * w / 10
        m.box((t, d / 2 + 0.05, 1.5), (w / 10 - 0.02, 0.07, 3.0), SHEET)
    for y in range(6):
        for side in (-1, 1):
            m.box((side * (w / 2 + 0.05), -d / 2 + (y + 0.5) * d / 6, 1.6), (0.07, d / 6 - 0.02, 3.1), SHEET)
    m.box((-2.2, 1.6, 0.5), (2.6, 1.0, 1.0), WOOD)
    cyl(m, (2.9, 1.7, 0.6), 0.55, 1.2, RUST, 10)
    cyl(m, (1.6, 1.9, 0.6), 0.55, 1.2, GREEN, 10)
    m.box((0, -d / 2 + 0.2, 2.9), (0.2, 0.2, 0.25), WARM, glow=True)


def grain_bin(m, rng):
    cyl(m, (0, 0, 0.15), 2.05, 0.3, CONC, 18)
    for k in range(8):
        cyl(m, (0, 0, 0.6 + k * 0.6), 1.9 if k % 2 else 1.93, 0.6, RUST if rng.random() < 0.15 else GALV, 18)
    cyl(m, (0, 0, 5.75), 2.05, 1.5, GALV, 18, top=0.3, high=True)
    cyl(m, (0, 0, 6.65), 0.3, 0.35, STEEL, 8, high=True)
    for k in range(12):
        m.box((0, -1.99, 0.5 + k * 0.4), (0.45, 0.06, 0.06), STEEL)
    m.box((1.2, -1.55, 0.95), (0.7, 0.12, 0.9), STEEL, (0, 0, 0.65))


def windpump(m, rng):
    for x, y in ((-1, -1), (1, -1), (-1, 1), (1, 1)):
        beam(m, (x, y, 0), (x * 0.2, y * 0.2, 8.6), 0.12, GALV)
    for z, s in ((2.2, 0.8), (4.6, 0.58), (6.8, 0.37)):
        for a, b in (((-s, -s), (s, -s)), ((s, -s), (s, s)), ((s, s), (-s, s)), ((-s, s), (-s, -s))):
            beam(m, (*a, z), (*b, z), 0.07, GALV)
    for k in range(14):
        a = k * PI * 2 / 14
        if k in (4, 9):
            continue
        m.box((math.cos(a) * 1.05, -0.55, 9.0 + math.sin(a) * 1.05), (1.25, 0.05, 0.3), ALU, (0, -a, 0), high=True)
    cyl(m, (0, -0.4, 9.0), 0.2, 0.55, STEEL, 8, (PI / 2, 0, 0), high=True)
    beam(m, (0, 0, 9.0), (0, 2.0, 9.0), 0.1, GALV, high=True)
    m.box((0, 2.3, 9.0), (0.05, 1.1, 0.9), RED, high=True)
    cyl(m, (0.75, 0.0, 0.45), 0.95, 0.9, RUST, 14)
    cyl(m, (0.75, 0.0, 0.91), 0.85, 0.04, [(0.10, 0.17, 0.19)], 14)


def tractor(m, rng):
    m.box((0.15, 0, 1.05), (2.9, 0.95, 0.85), RED)
    m.box((-0.75, 0, 1.75), (1.3, 1.25, 0.6), RED)
    for x, y in ((-1.3, -0.58), (-1.3, 0.58), (-0.2, -0.58), (-0.2, 0.58)):
        m.box((x, y, 2.6), (0.09, 0.09, 1.2), STEEL)
    m.box((-0.75, 0, 3.22), (1.4, 1.4, 0.08), DUSTY)
    for side in (-1, 1):
        cyl(m, (-0.85, side * 0.98, 0.9), 0.9, 0.48, [(0.05, 0.05, 0.05)], 16, (PI / 2, 0, 0))
        cyl(m, (-0.85, side * 1.24, 0.9), 0.42, 0.06, YELLOW, 10, (PI / 2, 0, 0))
        cyl(m, (1.3, side * 0.82, 0.5), 0.5, 0.32, [(0.05, 0.05, 0.05)], 14, (PI / 2, 0, 0))
    cyl(m, (0.9, 0.25, 2.2), 0.07, 1.5, RUST, 6)
    for _ in range(6):
        tuft(m, rng, rng.uniform(-1.8, 1.8), rng.choice((-1.35, 1.35)), DRY, 0.6, 4, 0.12)


def combine(m, rng):
    m.box((0.2, 0, 2.1), (4.6, 2.2, 2.0), GREEN)
    m.box((-1.4, 0, 3.6), (1.5, 1.7, 1.2), GREEN)
    m.box((-2.17, 0, 3.7), (0.06, 1.5, 0.85), [DARK])
    m.box((-3.0, 0, 0.75), (1.3, 3.7, 0.75), YELLOW)
    cyl(m, (-3.55, 0, 1.35), 0.55, 3.5, RUST, 6, (PI / 2, 0, 0))
    beam(m, (1.0, 0.9, 3.3), (3.3, 1.2, 4.0), 0.3, YELLOW)
    for side in (-1, 1):
        cyl(m, (-1.3, side * 1.35, 0.95), 0.95, 0.55, [(0.05, 0.05, 0.05)], 16, (PI / 2, 0, 0))
        cyl(m, (1.9, side * 1.25, 0.6), 0.6, 0.4, [(0.05, 0.05, 0.05)], 14, (PI / 2, 0, 0))
    for k in range(7):
        m.box((rng.uniform(-1.5, 2.3), -1.13, rng.uniform(1.3, 2.9)), (rng.uniform(0.3, 0.9), 0.04, rng.uniform(0.2, 0.6)), RUST)


def bales(m, rng):
    for x, y, z, t in ((-0.3, 0.33, 0.55, 0.1), (0.32, -0.32, 0.55, -0.3)):
        cyl(m, (x, y, z), 0.55, 0.95, DRY, 14, (PI / 2, 0, t))
        for off in (-0.3, 0.3):
            cyl(m, (x - math.sin(t) * off, y + math.cos(t) * off, z), 0.565, 0.06, [(0.22, 0.15, 0.06)], 14, (PI / 2, 0, t))


def scarecrow(m, rng, coat, hat):
    m.box((0, 0, 1.15), (0.1, 0.1, 2.3), WOOD, (0, rng.uniform(-0.1, 0.1), 0))
    m.box((0, 0, 1.75), (1.3, 0.09, 0.09), WOOD, (0, rng.uniform(-0.18, 0.18), 0))
    m.box((0, 0, 1.45), (0.55, 0.3, 0.8), coat)
    for s in (-1, 1):
        m.box((s * 0.42, 0, 1.73), (0.36, 0.2, 0.22), coat)
        tuft(m, rng, s * 0.6, 0, DRY, 0.3, 4, 0.05)
    m.box((0, 0, 2.08), (0.3, 0.28, 0.36), [(0.55, 0.46, 0.28)])
    m.box((0, -0.16, 1.55), (0.1, 0.04, 0.5), RED if rng.random() < 0.6 else YELLOW)
    cyl(m, (0, 0, 2.3), 0.42, 0.05, hat, 12)
    cyl(m, (0, 0, 2.45), 0.22, 0.3, hat, 10)
    tuft(m, rng, 0, 0, DRY, 0.55, 7, 0.22)


def poplar(m, rng):
    cyl(m, (0, 0, 1.0), 0.16, 2.0, WEATHERED, 7)
    z, r = 1.5, 0.6
    for k, h in enumerate((1.5, 1.9, 1.9, 1.7, 1.5)):
        cyl(m, (rng.uniform(-0.03, 0.03), rng.uniform(-0.03, 0.03), z + h / 2), r, h, VINE, 7, (0, 0, rng.uniform(0, 1)), top=r * 0.72,
            high=z > 4.6)
        z += h * 0.82
        r = [0.7, 0.68, 0.58, 0.42, 0.28][k]


def blade(m, rng, base, r, top, h, palette, lean, sides):
    """An open cone: a stalk or an ear for a handful of triangles, since a field has a great many."""
    rot = Matrix.Rotation(lean[2], 4, "Z") @ Matrix.Rotation(lean[1], 4, "Y") @ Matrix.Rotation(lean[0], 4, "X")
    made = bmesh.ops.create_cone(m.solid, cap_ends=False, segments=sides, radius1=r, radius2=top, depth=h,
                                 matrix=Matrix.Translation(Vector(base) + rot @ Vector((0, 0, h / 2))) @ rot)
    c = tuple(v ** 2.2 for v in rng.choice(palette))
    for face in {f for v in made["verts"] for f in v.link_faces}:
        k = rng.uniform(0.84, 1.1)
        for loop in face.loops:
            dirt = 0.6 + 0.4 * min(max(loop.vert.co.z / 0.4, 0.0), 1.0)
            loop[m.colour] = (c[0] * k * dirt, c[1] * k * dirt, c[2] * k * dirt, 1.0)
    return rot


def wheat(m, rng, stubble=False):
    for _ in range(34 if not stubble else 16):
        x, y = rng.uniform(-1.0, 1.0), rng.uniform(-1.0, 1.0)
        h = rng.uniform(0.6, 0.82) if not stubble else rng.uniform(0.08, 0.18)
        lean = (rng.uniform(-0.14, 0.14), rng.uniform(0.02, 0.24), rng.uniform(0, PI))
        rot = blade(m, rng, (x, y, 0), 0.016, 0.01, h, [(0.64, 0.49, 0.14), (0.55, 0.41, 0.10)], lean, 3)
        if not stubble:
            blade(m, rng, Vector((x, y, 0)) + rot @ Vector((0, 0, h - 0.02)), 0.024, 0.015, 0.17,
                  [(0.78, 0.58, 0.17), (0.69, 0.49, 0.12), (0.84, 0.66, 0.24)], lean, 4)


def furrow(m, rng):
    for k in range(3):
        for i in range(3):
            m.box((-0.67 + i * 0.667, -0.66 + k * 0.66, -0.02), (0.69, 0.27, 0.27), [(0.25, 0.17, 0.10), (0.30, 0.21, 0.12), (0.21, 0.14, 0.08)],
                  (PI / 4 + rng.uniform(-0.12, 0.12), 0, rng.uniform(-0.04, 0.04)))
        if rng.random() < 0.7:
            m.box((rng.uniform(-0.9, 0.9), -0.33 + k * 0.66, 0.04), (0.16, 0.13, 0.1), [(0.33, 0.25, 0.15), (0.40, 0.36, 0.28)], (0, 0, rng.uniform(0, PI)))


def fence(m, rng):
    for x in (-1.9, 0.0, 1.9):
        m.box((x, 0, 0.6), (0.12, 0.12, 1.2), [(0.27, 0.22, 0.17), (0.33, 0.28, 0.21)], (rng.uniform(-0.1, 0.1), rng.uniform(-0.08, 0.08), 0))
    for z in (0.5, 0.8, 1.07):
        beam(m, (-1.95, 0, z), (1.95, 0, z + rng.uniform(-0.08, 0.04)), 0.025, [(0.2, 0.2, 0.2)])


def raised_bed(m, rng, leaf, h):
    for side in (-1, 1):
        m.box((0, side * 1.6, 0.25), (4.4, 0.12, 0.5), WOOD)
        m.box((side * 2.15, 0, 0.25), (0.12, 3.1, 0.5), WOOD)
    m.box((0, 0, 0.22), (4.2, 3.1, 0.42), SOIL)
    for i in range(6):
        for j in range(4):
            if rng.random() < 0.1:
                continue
            hh = h * rng.uniform(0.7, 1.2)
            m.box((-1.75 + i * 0.7, -1.1 + j * 0.73, 0.43 + hh / 2), (0.38, 0.38, hh), leaf, (0, 0, rng.uniform(0, PI)))


def hen_wagon(m, rng):
    m.box((0, 0, 0.55), (5.6, 1.9, 0.25), STEEL)
    m.box((0, 0, 1.75), (5.4, 2.1, 2.2), RUST)
    for k in range(9):
        m.box((-2.45 + k * 0.61, -1.09, 1.75), (0.5, 0.06, 2.1), RED if k % 3 else RUST)
    m.box((0, 0, 2.98), (5.7, 2.4, 0.16), SHEET)
    m.box((0.6, -1.14, 1.55), (1.5, 0.06, 1.7), DARK)
    m.box((0.6, -1.55, 0.55), (0.6, 1.0, 0.06), WOOD, (0.6, 0, 0))
    for x, y in ((-1.6, -1.55), (-0.7, -1.7), (2.0, -1.6)):
        m.box((x, y, 0.22), (0.34, 0.2, 0.26), WHITE, (0, 0, rng.uniform(0, PI)))
        m.box((x + 0.18, y, 0.42), (0.13, 0.12, 0.16), WHITE)
        m.box((x + 0.2, y, 0.53), (0.1, 0.04, 0.07), RED)


piece("farmhouse_a", 501, (9, 9), lambda m, r: farmhouse(m, r, WHITE, GALV, 1), [(0.8, -3.0, 2.3, 2.2, 8.0)], grime=2.4)
piece("farmhouse_b", 502, (9, 9), lambda m, r: farmhouse(m, r, [(0.55, 0.45, 0.24), (0.49, 0.40, 0.21)], RUST, -1), [(0.8, -3.0, 2.3, 2.2, 8.0)], grime=2.4)
piece("barn", 503, (10, 7), barn, [(0, -4.0, 3.2, 2.0, 8.5)], grime=2.4)
piece("machine_shed", 504, (10, 7), machine_shed, [(0, -2.0, 2.7, 1.8, 7.5)], grime=2.0)
piece("grain_bin", 505, (4, 4), grain_bin, grime=2.4)
piece("windpump", 506, (4, 3), windpump, grime=2.0)
piece("tractor_wreck", 507, (4, 3), tractor)
piece("combine_wreck", 508, (8, 4), combine)
piece("hay_bales", 509, (2, 2), bales)
piece("scarecrow_a", 510, (1, 1), lambda m, r: scarecrow(m, r, [(0.12, 0.13, 0.18)], [(0.06, 0.06, 0.07)]))
piece("scarecrow_b", 511, (1, 1), lambda m, r: scarecrow(m, r, [(0.30, 0.12, 0.10)], [(0.25, 0.18, 0.08)]))
piece("scarecrow_c", 512, (1, 1), lambda m, r: scarecrow(m, r, [(0.20, 0.25, 0.17)], [(0.45, 0.36, 0.14)]))
piece("poplar", 513, (1, 1), poplar, grime=2.0)
piece("bed_greens", 514, (5, 4), lambda m, r: raised_bed(m, r, L_GREENS_S, 0.3))
piece("bed_beans", 515, (5, 4), lambda m, r: raised_bed(m, r, VINE, 0.95))
piece("bed_squash", 516, (5, 4), lambda m, r: raised_bed(m, r, [(0.62, 0.30, 0.05), (0.19, 0.30, 0.08), (0.24, 0.35, 0.10)], 0.25))
piece("hen_wagon", 517, (6, 4), hen_wagon)
for n_, s_, b_ in (("wheat", 520, wheat), ("stubble", 521, lambda m, r: wheat(m, r, True)), ("furrow", 522, furrow),
                   ("wire_fence", 523, fence)):
    bare(n_, s_, b_)


# ================================================================ Grainhold
def signboard(m, x, y, z, w, palette):
    m.box((x, y - 0.1, z), (w, 0.1, 0.62), palette)
    m.box((x, y - 0.17, z + 0.08), (w * 0.72, 0.04, 0.13), WHITE)
    m.box((x, y - 0.17, z - 0.14), (w * 0.45, 0.04, 0.09), WHITE)


def elevator(m, rng):
    # The house: tin-clad cribbing with a headhouse, a concrete annex of two silos, a spout out over the siding.
    for k in range(13):
        z = 1.2 + k * 2.0
        pal = RUST if k in (2, 9) else GALV
        m.box((-1.9, 0, z), (4.3, 8.6, 1.96), pal, high=z > 5.2)
    m.box((-1.9, 0, 27.0), (4.6, 8.9, 0.3), SHEET, high=True)
    for k in range(2):
        m.box((-1.9, 0, 28.2 + k * 2.0), (3.0, 6.4, 1.96), RED, high=True)
    old = m.box
    def hi(c, s, p, t=(0, 0, 0), **kw):
        kw["high"] = True
        old(c, s, p, t, **kw)
    m.box = hi
    gable(m, rng, 3.0, 6.4, 31.2, 1.5, SHEET, RED, over=0.35, ridge_x=False)
    for y in (-2.0, 0.0, 2.0):
        m.box((-0.36, y, 30.2), (0.08, 0.9, 0.9), WARM if y == 0 else DARK, glow=False)
    m.box = old
    m.box((-0.33, 0, 30.2), (0.08, 0.9, 0.9), WARM, glow=True)
    for y in (-3.0, 2.8):
        cyl(m, (2.35, y, 2.5), 2.05, 5.0, CONC, 20)
        for k in range(4):
            cyl(m, (2.35, y, 7.5 + k * 5.0), 2.05 if k % 2 else 2.1, 5.0, CONC, 20, high=True)
        cyl(m, (2.35, y, 26.0), 2.2, 2.0, GALV, 20, top=0.4, high=True)
    beam(m, (-1.5, 0, 27.5), (2.35, 2.8, 26.6), 0.45, GALV, high=True)
    beam(m, (-1.5, 0, 27.5), (2.35, -3.0, 26.6), 0.45, GALV, high=True)
    beam(m, (-1.9, -4.3, 11.0), (-1.9, -6.7, 5.4), 0.4, RUST, high=True)
    m.box((-1.9, -4.36, 1.5), (2.8, 0.12, 3.0), DARK)
    m.box((-1.9, -4.5, 3.4), (0.25, 0.25, 0.22), WARM, glow=True)
    m.box((-1.9, 0, 33.0), (0.22, 0.22, 0.3), (1.0, 0.08, 0.04), glow=True)


def station_kitchen(m, rng):
    w, d, h = 15.0, 4.6, 3.8
    old = m.box
    def shifted(c, s, p, t=(0, 0, 0), **k):
        old((c[0], c[1] + 0.42, c[2]), s, p, t, **k)
    m.box = shifted
    m.box((0, 0, h / 2), (w, d, h), BRICK)
    for row in range(12):
        x = -w / 2 + (0.0 if row % 2 else 0.35)
        while x < w / 2 - 0.1:
            run = min(0.7, w / 2 - x)
            for side in (-1, 1):
                m.box((x + run / 2, side * d / 2, row * 0.31 + 0.15), (run - 0.03, 0.1, 0.28), BRICK)
            x += run
    gable(m, rng, w, d, h, 2.0, SHEET, BRICK)
    for x in (-6.0, -3.2, 3.2, 6.0):
        window(m, x, -d / 2 - 0.05, 2.0, True, 1.4, 1.6)
    door(m, 0, -d / 2 - 0.05, GREEN, 1.6, 2.4)
    m.box((4.6, 0.8, 6.3), (0.75, 0.75, 2.6), BRICK)
    signboard(m, 0, -d / 2 - 0.05, 3.3, 3.4, GREEN)
    m.box = old
    m.box((0, -2.2, 0.82), (2.6, 0.75, 0.09), WOOD)
    for x in (-1.1, 1.1):
        m.box((x, -2.2, 0.4), (0.1, 0.6, 0.78), WOOD)


def coop_hall(m, rng):
    w, d, h = 8.6, 7.6, 5.0
    clapboard(m, rng, w, d, h, RED)
    gable(m, rng, w, d, h, 2.6, GALV, RED, solar=True, ridge_x=False)
    m.box((0, -d / 2 - 0.12, 6.4), (w + 0.3, 0.18, 2.9), RED)
    m.box((0, -d / 2 - 0.24, 7.9), (w + 0.5, 0.2, 0.22), WHITE)
    signboard(m, 0, -d / 2 - 0.2, 6.2, 5.2, DARK)
    for x in (-2.7, 2.7):
        window(m, x, -d / 2 - 0.02, 1.85, True, 1.9, 1.7)
    door(m, 0, -d / 2, WHITE, 1.5, 2.4)
    for y in (-2.0, 0.6):
        for s in (-1, 1):
            window(m, s * (w / 2 + 0.02), y, 2.6, rng.random() < 0.6, axis="x")
    m.box((0, -d / 2 - 0.68, 0.14), (w, 1.3, 0.28), WEATHERED)
    m.box((0, -d / 2 - 0.65, 3.05), (w + 0.3, 1.35, 0.09), GALV, (0.2, 0, 0))
    for x, s in ((-3.6, 0.7), (-2.85, 0.6), (3.5, 0.75)):
        m.box((x, -d / 2 - 0.7, 0.28 + s / 2), (s, s, s), WOOD, (0, 0, rng.uniform(-0.3, 0.3)))


def freight_bank(m, rng):
    w, d, h = 7.8, 6.8, 4.4
    m.box((0, 0, h / 2), (w, d, h), BRICK)
    for row in range(14):
        x = -w / 2 + (0.0 if row % 2 else 0.35)
        while x < w / 2 - 0.1:
            run = min(0.7, w / 2 - x)
            for side in (-1, 1):
                m.box((x + run / 2, side * d / 2, row * 0.31 + 0.15), (run - 0.03, 0.1, 0.28), BRICK)
            x += run
    m.box((0, 0, h + 0.1), (w + 0.3, d + 0.3, 0.22), CONC)
    m.box((0, 0, h + 0.4), (w - 0.5, d - 0.5, 0.4), SHEET)
    for i in range(3):
        m.box((-2.2 + i * 2.2, 0.8, h + 0.95), (1.9, 2.6, 0.06), CELL, (0.3, 0, 0))
    for x in (-2.5, 2.5):
        window(m, x, -d / 2 - 0.05, 2.1, True, 1.3, 1.5)
        for k in range(4):
            m.box((x - 0.48 + k * 0.32, -d / 2 - 0.28, 2.1), (0.05, 0.05, 1.5), STEEL)
    door(m, 0, -d / 2 - 0.05, DARK, 1.3, 2.3)
    signboard(m, 0, -d / 2 - 0.05, 3.55, 3.8, DARK)
    m.box((0, -d / 2 - 0.35, 2.75), (0.25, 0.25, 0.2), WARM, glow=True)


def seed_exchange(m, rng):
    w, d, h = 6.8, 6.6, 4.6
    clapboard(m, rng, w, d, h, GREEN)
    gable(m, rng, w, d, h, 2.2, RUST, GREEN, ridge_x=False)
    for x in (-2.1, 2.1):
        window(m, x, -d / 2 - 0.02, 2.0, True, 1.6, 1.6)
    door(m, 0, -d / 2, YELLOW)
    signboard(m, 0, -d / 2 - 0.02, 3.8, 3.6, WOOD)
    m.box((0, -d / 2 - 0.85, 2.95), (w, 1.7, 0.06), CLOTH[3:], (0.26, 0, 0))
    for x in (-2.6, -1.7, 1.7, 2.6):
        m.box((x, -d / 2 - 0.75, 0.35), (0.7, 0.6, 0.7), WOOD)
        m.box((x, -d / 2 - 0.75, 0.82), (0.55, 0.45, 0.3), VINE if x < 0 else DRY)


def grain_clinic(m, rng):
    w, d, h = 6.0, 4.8, 3.3
    clapboard(m, rng, w, d, h, WHITE)
    gable(m, rng, w, d, h, 1.7, GALV, WHITE, solar=True)
    window(m, -1.8, -d / 2 - 0.02, 1.8, True, 1.5, 1.4)
    door(m, 1.2, -d / 2, GREEN)
    m.box((2.35, -d / 2 - 0.12, 2.55), (0.75, 0.08, 0.22), RED)
    m.box((2.35, -d / 2 - 0.12, 2.55), (0.22, 0.08, 0.75), RED)
    m.box((0, -d / 2 - 0.55, 0.12), (w - 0.4, 1.0, 0.24), WEATHERED)
    m.box((-1.8, -d / 2 - 0.6, 0.65), (1.8, 0.45, 0.1), WOOD)


def cottage(m, rng, palette, roof):
    w, d, h = 6.8, 5.6, 3.5
    clapboard(m, rng, w, d, h, palette)
    gable(m, rng, w, d, h, 2.2, roof, palette, solar=rng.random() < 0.6)
    for x in (-2.2, 2.2):
        window(m, x, -d / 2 - 0.02, 1.9, rng.random() < 0.75)
        window(m, x, d / 2 + 0.02, 1.9, rng.random() < 0.3)
    door(m, 0, -d / 2, rng.choice([RED, GREEN, YELLOW]))
    m.box((0.75, -d / 2 - 0.2, 2.45), (0.18, 0.18, 0.18), WARM, glow=True)
    m.box((-2.3, 0.9, 6.0), (0.6, 0.6, 2.2), BRICK)
    m.box((2.3, -d / 2 - 0.55, 0.3), (1.9, 0.6, 0.6), WOOD)
    for k in range(4):
        m.box((1.6 + k * 0.48, -d / 2 - 0.55, 0.78), (0.35, 0.4, 0.4), VINE)


def pump(m, rng):
    cyl(m, (0, 0, 0.3), 1.35, 0.6, CONC, 16)
    cyl(m, (0, 0, 0.61), 1.15, 0.05, [(0.10, 0.17, 0.19)], 16)
    cyl(m, (0, 0.75, 1.15), 0.13, 2.3, GREEN, 8)
    beam(m, (0, 0.75, 2.05), (0, 0.05, 1.75), 0.11, GREEN)
    beam(m, (0, 0.8, 2.2), (0.95, 1.0, 2.75), 0.09, RED)
    m.box((-0.95, -0.9, 0.78), (0.3, 0.3, 0.36), GALV)


def rail_bridge(m, rng):
    n, span = 8, 24.0
    for s in (-1, 1):
        y = s * 2.3
        beam(m, (-span / 2, y, 0.35), (span / 2, y, 0.35), 0.28, RUST)
        beam(m, (-span / 2 + 2.4, y, 3.7), (span / 2 - 2.4, y, 3.7), 0.26, RUST)
        beam(m, (-span / 2, y, 0.35), (-span / 2 + 2.4, y, 3.7), 0.26, RUST)
        beam(m, (span / 2, y, 0.35), (span / 2 - 2.4, y, 3.7), 0.26, RUST)
        for i in range(1, n):
            x = -span / 2 + i * span / n
            beam(m, (x, y, 0.35), (x, y, 3.7), 0.18, RUST)
            if i < n - 1:
                lo, hi = (0.35, 3.7) if i % 2 else (3.7, 0.35)
                beam(m, (x, y, lo), (x + span / n, y, hi), 0.15, RUST)
    for i in (1, 3, 5, 7):
        x = -span / 2 + i * span / n
        beam(m, (x, -2.3, 3.75), (x, 2.3, 3.75), 0.16, RUST, high=True)


def road_rail(m, rng):
    for x in (-1.7, 0.0, 1.7):
        m.box((x, 0, 0.55), (0.16, 0.16, 1.1), WEATHERED, (rng.uniform(-0.08, 0.08), 0, 0))
    m.box((0, 0, 0.98), (3.8, 0.1, 0.14), WEATHERED, (0, rng.uniform(-0.03, 0.03), 0))
    m.box((0, 0, 0.55), (3.6, 0.08, 0.12), WEATHERED, (0, rng.uniform(-0.05, 0.05), 0))


def last_siding(m, rng):
    clapboard(m, rng, 4.2, 3.0, 2.9, WEATHERED)
    gable(m, rng, 4.2, 3.0, 2.9, 1.3, RUST, WEATHERED)
    window(m, 0.9, -1.52, 1.75, True, 1.1, 1.0)
    door(m, -0.9, -1.5, GREEN, 0.95, 2.0)


piece("elevator", 601, (9, 10), elevator, [(-1.9, -5.8, 3.2, 3.0, 12.0)], grime=9.0)
piece("station_kitchen", 602, (16, 6), station_kitchen, [(-4.5, -3.0, 2.2, 2.2, 9.0), (4.5, -3.0, 2.2, 2.2, 9.0)], grime=2.4)
piece("coop_hall", 603, (10, 10), coop_hall, [(0, -5.6, 2.5, 2.8, 9.5)], grime=2.4)
piece("freight_bank", 604, (9, 9), freight_bank, [(0, -4.6, 2.6, 2.4, 8.5)], grime=2.4)
piece("seed_exchange", 605, (8, 10), seed_exchange, [(0, -5.0, 2.4, 2.4, 8.5)], grime=2.4)
piece("grain_clinic", 606, (7, 7), grain_clinic, [(1.2, -3.7, 2.3, 1.8, 7.0)], grime=2.0)
piece("cottage_a", 607, (8, 8), lambda m, r: cottage(m, r, WHITE, RUST), [(0.7, -3.9, 2.3, 1.6, 6.5)], grime=2.0)
piece("cottage_b", 608, (8, 8), lambda m, r: cottage(m, r, [(0.55, 0.45, 0.24), (0.49, 0.40, 0.21)], GALV), [(0.7, -3.9, 2.3, 1.6, 6.5)], grime=2.0)
piece("cottage_c", 609, (8, 8), lambda m, r: cottage(m, r, GREEN, SHEET), [(0.7, -3.9, 2.3, 1.6, 6.5)], grime=2.0)
piece("village_pump", 610, (3, 3), pump)
piece("rail_bridge", 611, (24, 5), rail_bridge, grime=2.0)
piece("road_railing", 612, (4, 1), road_rail)
piece("siding_hut", 613, (5, 4), last_siding, [(0.9, -2.3, 2.2, 1.8, 7.0)], grime=2.0)


# ================================================================ Greenhouse Seven and the Western Range
GLASS = [(0.42, 0.52, 0.50), (0.36, 0.46, 0.45), (0.48, 0.57, 0.53)]
LEAF = [(0.22, 0.42, 0.08), (0.28, 0.50, 0.10), (0.18, 0.34, 0.08)]
BEAN = [(0.40, 0.58, 0.12), (0.34, 0.52, 0.10), (0.46, 0.62, 0.16)]
LETTUCE = [(0.52, 0.72, 0.24), (0.44, 0.64, 0.18)]
RED_LEAF = [(0.36, 0.08, 0.14), (0.44, 0.12, 0.18)]
BIG_LEAF = [(0.16, 0.36, 0.12), (0.22, 0.44, 0.14)]
TOMATO = [(0.80, 0.08, 0.03), (0.86, 0.20, 0.03), (0.70, 0.05, 0.03)]
SQUASH = [(0.90, 0.42, 0.03), (0.82, 0.54, 0.08), (0.62, 0.66, 0.34)]
STRAW = [(0.56, 0.42, 0.18), (0.44, 0.30, 0.12), (0.62, 0.50, 0.26)]
PVC = [(0.66, 0.66, 0.62), (0.58, 0.57, 0.52), (0.50, 0.53, 0.52)]
HOSE = [(0.16, 0.17, 0.19)]
TAPE = [(0.86, 0.46, 0.05)]
VIOLET = (0.62, 0.34, 0.95)


def leaf(m, at, size, palette, yaw, droop=0.25):
    """A folded leaf from its stalk end: a closed sliver, so that it has no back to lose."""
    ahead = Vector((math.cos(yaw), math.sin(yaw), 0.0))
    side = Vector((-ahead.y, ahead.x, 0.0))
    a = Vector(at)
    mid = a + ahead * size * 0.5
    points = [a, mid + side * size * 0.36 + Vector((0, 0, size * 0.16)), a + ahead * size - Vector((0, 0, size * droop)),
              mid - side * size * 0.36 + Vector((0, 0, size * 0.16))]
    verts = [m.small.verts.new(p) for p in points]
    base = m.rng.choice(palette)
    shade = m.rng.uniform(0.85, 1.12)
    for tri in ((0, 1, 2), (0, 2, 3), (0, 3, 1), (1, 3, 2)):
        face = m.small.faces.new([verts[k] for k in tri])
        for loop in face.loops:
            loop[m.small_colour] = (*(min(c * shade, 1.0) for c in base), 1.0)


def fruit(m, at, r, palette, flat=1.0):
    made = bmesh.ops.create_icosphere(m.small, subdivisions=1, radius=r,
                                      matrix=Matrix.Translation(at) @ Matrix.Diagonal((1.0, 1.0, flat, 1.0)))
    base = m.rng.choice(palette)
    for face in {f for v in made["verts"] for f in v.link_faces}:
        for loop in face.loops:
            loop[m.small_colour] = (*base, 1.0)


def trough(m, rng, x, y, width, soil=True):
    """A raised bed of old boards; the soil's top is at 0.92."""
    for side in (-0.62, 0.62):
        m.box((x, y + side, 0.72), (width, 0.09, 0.44), WOOD if rng.random() < 0.8 else SHEET)
    for end in (-width / 2, width / 2):
        m.box((x + end, y, 0.72), (0.09, 1.2, 0.44), WOOD)
    if soil:
        m.box((x, y, 0.82), (width - 0.1, 1.16, 0.2), SOIL)


def greens(m, rng, x, y, width):
    """Two tiers of gutter on a rack, heads of lettuce in them, some of them picked."""
    for end in (-width / 2 + 0.1, width / 2 - 0.1):
        for side in (-0.55, 0.45):
            m.box((x + end, y + side, 1.05), (0.07, 0.07, 1.1), GALV)
    for dy, z in ((-0.45, 0.82), (0.35, 1.5)):
        m.box((x, y + dy, z), (width - 0.05, 0.42, 0.13), PVC)
        m.box((x, y + dy, z + 0.07), (width - 0.15, 0.3, 0.02), SOIL)
        palette = RED_LEAF if rng.random() < 0.25 else LETTUCE
        for k in range(4):
            if rng.random() < 0.12:
                continue
            at = (x - width / 2 + 0.22 + k * (width - 0.44) / 3, y + dy, z + 0.09)
            turn = rng.uniform(0, PI)
            for n in range(6):
                leaf(m, at, rng.uniform(0.2, 0.27), palette, turn + n * PI / 3, -0.35)
            for n in range(3):
                leaf(m, at, 0.14, palette, turn + n * 2.1, -0.9)


def tomatoes(m, rng, x, y, width):
    """Vines up strings to a wire, red low down where they have ripened."""
    trough(m, rng, x, y, width)
    for end in (-width / 2 + 0.06, width / 2 - 0.06):
        m.box((x + end, y, 1.85), (0.08, 0.08, 1.9), WOOD)
    beam(m, (x - width / 2, y, 2.76), (x + width / 2, y, 2.76), 0.04, GALV)
    for k in range(4):
        px = x - width / 2 + 0.24 + k * (width - 0.48) / 3
        top = 2.76 if rng.random() < 0.85 else 2.0
        lean = rng.uniform(-0.08, 0.08)
        beam(m, (px, y, 0.92), (px + lean, y, 2.76), 0.02, STRAW)
        z = 1.02
        while z < top - 0.1:
            at = (px + lean * (z - 0.92) / 1.84, y, z)
            turn = rng.uniform(0, 2 * PI)
            for n in range(3):
                leaf(m, at, rng.uniform(0.22, 0.34), LEAF, turn + n * 2.1)
            if z < 2.1 and rng.random() < 0.6:
                for n in range(rng.randint(2, 4)):
                    fruit(m, (at[0] + rng.uniform(-0.12, 0.12), y - rng.uniform(0.08, 0.2), z - 0.05 - n * 0.05), 0.065,
                          TOMATO)
            z += 0.19


def beans(m, rng, x, y, width):
    """Canes leaning into each other over the bed, the climbers thick on them."""
    trough(m, rng, x, y, width)
    beam(m, (x - width / 2, y, 2.3), (x + width / 2, y, 2.3), 0.05, WOOD)
    for k in range(4):
        px = x - width / 2 + 0.18 + k * (width - 0.36) / 3
        for side in (-0.5, 0.5):
            foot, head = Vector((px, y + side, 0.9)), Vector((px + rng.uniform(-0.05, 0.05), y - side * 0.12, 2.45))
            beam(m, foot, head, 0.035, STRAW)
            for n in range(10):
                t = (n + rng.random() * 0.6) / 11
                at = foot.lerp(head, t)
                leaf(m, at, rng.uniform(0.17, 0.26), BEAN, rng.uniform(0, 2 * PI))
                if n % 4 == 1:
                    m.box((at.x + 0.06, at.y + side * 0.2, at.z - 0.14), (0.035, 0.035, 0.24), LETTUCE)


def squash(m, rng, x, y, width):
    """Broad leaves over the whole bed and out of it, the fruit under them."""
    trough(m, rng, x, y, width)
    for n in range(26):
        at = (x + rng.uniform(-width / 2 + 0.15, width / 2 - 0.15), y + rng.uniform(-0.45, 0.45), rng.uniform(0.98, 1.3))
        leaf(m, at, rng.uniform(0.32, 0.48), BIG_LEAF, rng.uniform(0, 2 * PI), 0.1)
    for n in range(rng.randint(3, 4)):
        at = (x + rng.uniform(-width / 2 + 0.25, width / 2 - 0.25), y - rng.uniform(0.3, 0.65), 1.08)
        r = rng.uniform(0.15, 0.23)
        fruit(m, at, r, SQUASH, 0.72)
        m.box((at[0], at[1], at[2] + r * 0.76), (0.04, 0.04, 0.09), WOOD)


def dead(m, rng, x, y, width):
    """A bed nobody saved: stalks gone to straw, leaves down, a cane fallen."""
    trough(m, rng, x, y, width)
    for k in range(7):
        px, py = x + rng.uniform(-width / 2 + 0.2, width / 2 - 0.2), y + rng.uniform(-0.4, 0.4)
        top = (px + rng.uniform(-0.3, 0.3), py + rng.uniform(-0.2, 0.2), rng.uniform(1.25, 2.0))
        beam(m, (px, py, 0.9), top, 0.028, STRAW)
        for n in range(3):
            leaf(m, (top[0], top[1], top[2] - n * 0.22), rng.uniform(0.16, 0.26), STRAW, rng.uniform(0, 2 * PI), 1.1)
    beam(m, (x - width / 2, y - 0.5, 0.95), (x + width / 2 - 0.1, y + 0.3, 1.45), 0.04, STRAW)
    for n in range(8):
        leaf(m, (x + rng.uniform(-0.6, 0.6), y + rng.uniform(-0.45, 0.45), 0.95), 0.2, STRAW, rng.uniform(0, 2 * PI), 0.0)


def fallow(m, rng, x, y, width):
    """Dug over and waiting, with what was left on it."""
    trough(m, rng, x, y, width)
    for k in range(3):
        m.box((x - 0.35 + rng.uniform(-0.03, 0.03), y, 0.96 + k * 0.1), (0.55, 0.4, 0.07), PVC if k % 2 else GALV,
              (0, 0, rng.uniform(-0.2, 0.2)))
    cyl(m, (x + 0.35, y - 0.15, 1.08), 0.16, 0.32, GREEN, 10, top=0.19)
    beam(m, (x + 0.1, y + 0.45, 0.95), (x + 0.65, y + 0.2, 1.0), 0.05, WOOD)


def drip(m, rng, x, y, step):
    """The line over a row, a dropper to each plant, taped where it split."""
    z = 1.2
    beam(m, (x - step / 2, y + 0.55, z), (x + step / 2, y + 0.55, z), 0.075, HOSE)
    for k in range(3):
        px = x - step / 3 + k * step / 3
        beam(m, (px, y + 0.55, z), (px, y + 0.2, 1.02), 0.022, HOSE)
    if rng.random() < 0.3:
        m.box((x + rng.uniform(-0.4, 0.4), y + 0.55, z), (0.16, 0.085, 0.085), TAPE)


def lamp(m, rng, x, y, state):
    """A grow lamp on two chains. `state`: lit, out, or hanging by one end."""
    tilt = 0.55 if state == "hung" else rng.uniform(-0.03, 0.03)
    z = 2.98 if state != "hung" else 2.68
    m.box((x, y, z), (1.15, 0.24, 0.09), SHEET if rng.random() < 0.3 else STEEL, (0, tilt, 0))
    if state == "lit":
        m.box((x, y, z - 0.06), (1.02, 0.17, 0.035), VIOLET, (0, tilt, 0), glow=True)
        # the tubes show under the front lip, which is what is seen from above
        m.box((x, y - 0.13, z - 0.035), (1.02, 0.03, 0.06), VIOLET, (0, tilt, 0), glow=True)
    for end in ((-0.5,) if state == "hung" else (-0.5, 0.5)):
        beam(m, (x + end * math.cos(tilt), y, z - end * math.sin(tilt)), (x + end, y, 3.5), 0.018, GALV)


CROPS = {"g": greens, "t": tomatoes, "b": beans, "s": squash, "d": dead, "e": fallow}
# A bay a letter, west to east: the front row is the low one, so that what is behind it shows.
ROWS = ((-2.6, "ggsgeggsdggesg"), (0.0, "bbbdbtbbbetbbd"), (2.6, "ttttbtdttttett"))
LAMPS = ("lllolllhllllol", "lolllllloldlll", "llllhlololllll")


def greenhouse(m, rng):
    w, d, h, rise = 23.0, 9.0, 3.0, 2.2
    m.box((0, 0, 0.25), (w + 0.3, d + 0.3, 0.5), BRICK)
    m.box((0, 0, 0.51), (w - 0.1, d - 0.1, 0.04), WEATHERED)
    n = 14
    step = w / n
    for i in range(n + 1):
        x = -w / 2 + i * step
        for side in (-1, 1):
            m.box((x, side * d / 2, 0.5 + h / 2), (0.12, 0.12, h), WHITE)
            beam(m, (x, side * d / 2, 0.5 + h), (x, 0, 0.5 + h + rise), 0.1, WHITE)
        if i % 2 == 0:
            beam(m, (x, -d / 2, 0.5 + h), (x, d / 2, 0.5 + h), 0.07, GALV)
    beam(m, (-w / 2, 0, 0.5 + h + rise), (w / 2, 0, 0.5 + h + rise), 0.14, WHITE)
    slope = math.atan2(rise, d / 2)
    for i in range(n):
        x = -w / 2 + (i + 0.5) * step
        for side in (-1, 1):
            r = rng.random()
            if r < 0.8:
                if r < 0.07:  # a repair in whatever was to hand
                    m.box((x, side * d / 2, 0.5 + h * 0.72), (step - 0.14, 0.05, h * 0.5), SHEET)
                else:
                    m.box((x, side * d / 2, 0.5 + h * 0.72), (step - 0.14, 0.02, h * 0.5), GLASS, pane=True)
                    m.box((x, side * d / 2, 0.5 + h * 0.72), (0.04, 0.05, h * 0.5), WHITE)
            m.box((x, side * d / 2, 0.5 + h * 0.22), (step - 0.14, 0.05, h * 0.42), WHITE if rng.random() < 0.8 else SHEET)
            if rng.random() < (0.3 if side < 0 else 0.75):
                turn = (-side * slope, 0, 0)
                size = (step - 0.12, math.hypot(d / 2, rise) - 0.1)
                centre = (x, side * d / 4, 0.5 + h + rise / 2)
                if rng.random() < 0.12:
                    m.box(centre, (*size, 0.05), SHEET, turn)
                else:
                    m.box(centre, (*size, 0.02), GLASS, turn, pane=True)
        for row, (y, letters) in enumerate(ROWS):
            crop = letters[i]
            CROPS[crop](m, rng, x, y, step - 0.22)
            drip(m, rng, x, y, step)
            if crop != "e":
                lamp(m, rng, x, y, {"l": "lit", "o": "out", "h": "hung", "d": "out"}[LAMPS[row][i]])
    # The water: a drum at the west end, a pump patched onto it and the header the lines hang from.
    west = -w / 2 + 0.22
    cyl(m, (west + 0.15, -3.85, 1.15), 0.42, 1.2, [(0.05, 0.18, 0.36)], 14)
    m.box((west + 0.15, -3.85, 1.85), (0.4, 0.3, 0.2), YELLOW)
    beam(m, (west + 0.1, -3.85, 1.2), (west + 0.1, 3.15, 1.2), 0.09, PVC)
    m.box((west + 0.1, -1.3, 1.2), (0.13, 0.3, 0.13), TAPE)
    door(m, -6.0, -d / 2 - 0.05, GREEN, 1.6, 2.4)
    m.box((-6.0, -d / 2 - 0.15, 3.15), (1.0, 0.08, 0.85), WHITE)
    m.box((-6.0, -d / 2 - 0.2, 3.45), (0.7, 0.04, 0.14), DARK)
    m.box((-5.78, -d / 2 - 0.2, 3.1), (0.16, 0.04, 0.65), DARK, (0, 0.35, 0))


def drystone(m, rng):
    for row in range(3):
        x = -2.0
        while x < 1.9:
            run = min(rng.uniform(0.35, 0.7), 2.1 - x)
            if row < 2 or rng.random() < 0.75:
                m.box((x + run / 2, rng.uniform(-0.04, 0.04), 0.17 + row * 0.31), (run - 0.04, 0.55 - row * 0.08, 0.3), CONC, (0, 0, rng.uniform(-0.1, 0.1)))
            x += run


def noise(x, y, s):
    return (math.sin(x * 0.11 + s) * math.cos(y * 0.13 + s * 1.7) + 0.5 * math.sin(x * 0.29 + y * 0.17 + s * 2.3)
            + 0.25 * math.cos(x * 0.53 - y * 0.61 + s))


def hillside(m, rng, west, south, s, cut=False):
    """A 32 m square of the range. `west` and `south` are its corner in the range's own coordinates, so neighbours
    meet: the height depends only on where a point is."""
    n = 11
    bm, layer = m.solid, m.colour
    def height(gx, gy):
        t = min(max(gx / 128.0, 0.0), 1.0)          # 0 at the foot (east), 1 deep in the range
        h = 14 + 66 * (t ** 1.15)
        h += noise(gx, gy, s) * (3 + 17 * t)
        if gx < 7:
            h *= 0.04 + 0.96 * math.sin(max(gx, 0.0) / 7 * PI / 2)
        return max(h, 0.3)
    verts = {}
    for i in range(n + 1):
        for j in range(n + 1):
            lx, ly = i * 32 / n, j * 32 / n
            gx, gy = -(west + lx), south + ly
            jit = 0.0 if i in (0, n) or j in (0, n) else 0.9
            px = lx + rng.uniform(-jit, jit)
            py = ly + rng.uniform(-jit, jit)
            verts[i, j] = bm.verts.new((px - 16, py - 16, height(gx, gy)))
    for i in range(n):
        for j in range(n):
            for tri in (((i, j), (i + 1, j), (i + 1, j + 1)), ((i, j), (i + 1, j + 1), (i, j + 1))):
                f = bm.faces.new([verts[k] for k in tri])
                f.normal_update()
                z = sum(v.co.z for v in f.verts) / 3
                up = f.normal.z
                if z > 56 and up > 0.45:
                    pal = [(0.62, 0.60, 0.64), (0.70, 0.67, 0.70)]
                elif up < 0.55:
                    pal = [(0.27, 0.23, 0.24), (0.32, 0.27, 0.27), (0.22, 0.19, 0.21)]
                elif z < 16:
                    pal = [(0.27, 0.28, 0.12), (0.33, 0.31, 0.14), (0.22, 0.24, 0.10)]
                else:
                    pal = [(0.33, 0.28, 0.21), (0.28, 0.25, 0.20), (0.24, 0.25, 0.14)]
                c = rng.choice(pal)
                k = rng.uniform(0.88, 1.08)
                for loop in f.loops:
                    loop[layer] = (c[0] * k, c[1] * k, c[2] * k, 1.0)
    m.box((0, 0, 0.1), (31.9, 31.9, 0.2), [(0.24, 0.24, 0.11)])


def portal(m, rng):
    # Faces east: the Line comes out of it. Masonry in courses, a dark throat, wing walls, a keystone with a lamp.
    for row in range(16):
        z = row * 0.55 + 0.28
        y = -7.0
        while y < 6.9:
            run = min(rng.uniform(0.9, 1.5), 7.1 - y)
            mid = y + run / 2
            open_ = (abs(mid) < 3.0 and z < 4.2) or (mid ** 2 + (z - 4.2) ** 2 < 9.0)
            edge = 8.8 - abs(mid) * 0.45
            if not open_ and z < edge:
                m.box((3.0, mid, z), (1.3, run - 0.05, 0.51), CONC, high=z > 5)
            y += run
    for k in range(9):
        a = k * PI / 8
        m.box((3.5, math.cos(a) * 3.35, 4.2 + math.sin(a) * 3.35), (0.9, 1.05, 0.75), BRICK, (-(PI / 2 - a), 0, 0))
    for s in (-1, 1):
        for k in range(5):
            m.box((3.5, s * 3.35, 0.45 + k * 0.85), (0.9, 0.75, 0.8), BRICK)
        m.box((-0.5, s * 3.2, 2.2), (7.0, 0.5, 4.4), [(0.09, 0.08, 0.08)])
    m.box((-0.5, 0, 6.3), (7.0, 6.6, 0.5), [(0.07, 0.06, 0.06)], high=True)
    m.box((-3.9, 0, 3.0), (0.4, 6.6, 6.2), [(0.012, 0.01, 0.012)])
    m.box((3.75, 0, 8.0), (0.2, 3.6, 0.8), WHITE, high=True)
    m.box((3.88, 0, 8.0), (0.06, 2.6, 0.22), DARK, high=True)
    m.box((4.1, 2.0, 5.4), (0.3, 0.3, 0.36), (1.0, 0.16, 0.05), glow=True)
    m.box((-3.5, 0.6, 2.0), (0.2, 0.25, 0.3), WARM, glow=True)


piece("greenhouse_seven", 701, (24, 10), greenhouse, [(-6, -5.6, 2.6, 2.4, 10.0), (4, -5.4, 2.4, 1.8, 9.0)])
piece("drystone", 702, (4, 1), drystone, grime=0.8)
piece("portal", 703, (8, 15), portal, [(5.5, 2.0, 5.2, 2.0, 9.0)], grime=3.0)
for col in range(4):
    for row in range(6):
        west_, south_ = -32 * (col + 1), 32 * row
        piece(f"range_{col}{row}", 710 + col * 6 + row, (32, 32),
              lambda m, r, w_=west_, s_=south_: hillside(m, r, w_, s_, 3.1), grime=4.0)


def last_light(m, rng):
    solar_table(m, rng, missing=0.0, dusty=0.0)
    beam(m, (0.4, 0, 2.6), (0.4, 0, 2.05), 0.03, [DARK])
    m.box((0.4, 0, 1.95), (0.14, 0.14, 0.2), WARM, glow=True)
    m.box((0.55, -0.15, 0.46), (0.5, 0.5, 0.07), WEATHERED, (0, 0, 0.3))
    m.box((0.48, 0.07, 0.78), (0.5, 0.06, 0.58), WEATHERED, (0, 0, 0.3))
    for dx, dy in ((0.35, -0.35), (0.78, -0.22), (0.3, 0.02), (0.72, 0.14)):
        m.box((dx, dy, 0.22), (0.06, 0.06, 0.44), WOOD)
    m.box((-0.45, -0.2, 0.25), (0.6, 0.45, 0.5), WOOD, (0, 0, -0.2))
    cyl(m, (-0.4, -0.2, 0.58), 0.07, 0.16, WHITE, 8)
    cyl(m, (1.45, -0.3, 0.17), 0.17, 0.34, GALV, 9)
    for _ in range(7):
        x, y = rng.uniform(-1.3, 1.5), rng.uniform(-1.2, -0.9)
        tuft(m, rng, x, y, VINE, 0.3, 4, 0.1)
        m.box((x, y, 0.34), (0.1, 0.1, 0.09), YELLOW)


piece("last_light", 720, (5, 3), last_light, [(0.4, 0, 1.85, 2.6, 7.5)])
