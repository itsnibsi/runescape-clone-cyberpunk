"""Street furniture, stalls, yard clutter and overhead wires."""

from mathutils import Vector
import math

from .config import CAT, LAYOUT
from .ground import bl
from .model import Model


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
