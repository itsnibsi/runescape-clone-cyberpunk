"""Towers and holograms."""

from mathutils import Matrix
from mathutils import Vector
import math
import numpy as np

from .config import CAT
from .model import Model
from .parts import FLOOR, GROUND_FLOOR, screen, skin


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
