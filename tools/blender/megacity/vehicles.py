"""Cars, vans, trucks, buses, trikes, air vehicles, trains and wrecks."""

from mathutils import Vector

from .model import Model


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
