"""Cars, vans, trucks, buses, trikes, air vehicles, trains and wrecks."""

import math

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
    for x in (-width / 2 + 0.12, width / 2 - 0.12):
        side = 1 if x > 0 else -1
        for y in ys:
            m.rod((x - 0.13, y, radius), (x + 0.13, y, radius), radius, "black", 16)
            m.rod((x, y, radius), (x + side * 0.142, y, radius), radius * 0.62, "steel", 14)
            m.rod((x, y, radius), (x + side * 0.15, y, radius), radius * 0.48, "black", 14)
            for k in range(5):
                a = k * math.tau / 5
                m.rod((x + side * 0.152, y, radius),
                      (x + side * 0.152, y + math.cos(a) * radius * 0.5, radius + math.sin(a) * radius * 0.5), 0.025, "steel", 4)
            m.rod((x, y, radius), (x + side * 0.17, y, radius), radius * 0.14, "steel", 8)


def lamps(m, width, front, back, z):
    """Head lamps forward (-Y), tail lamps behind."""
    for x in (-width / 2 + 0.3, width / 2 - 0.3):
        m.box((x, front - 0.02, z), (0.34, 0.05, 0.12), "glow_warm")
        m.box((x, back + 0.02, z), (0.34, 0.05, 0.12), "glow_red")


def loft(m, body, stations, glass=(), arches=(), radius=0.34):
    """A rounded body swept along its length. A station is `(y, floor, belt, roof, half width, half roof width)`;
    where the roof meets the belt there is no cabin. `glass` are the `(y0, y1)` stretches with side windows. The floor
    rises over each axle in `arches`, which gives the wheel wells."""
    def lerp(a, b, t):
        return [a[i] + (b[i] - a[i]) * t for i in range(len(a))]

    def at(y):
        for one, two in zip(stations, stations[1:]):
            if one[0] <= y <= two[0]:
                return lerp(one, two, (y - one[0]) / max(two[0] - one[0], 1e-6))
        return list(stations[-1])

    cuts = {s[0] for s in stations}
    for axle in arches:
        cuts |= {axle + k * radius * 1.25 for k in (-1.0, -0.7, -0.35, 0.0, 0.35, 0.7, 1.0)}
    for y0, y1 in glass:
        cuts |= {y0, y1}
    cuts = sorted(c for c in cuts if stations[0][0] <= c <= stations[-1][0])

    def ring(y):
        _, floor, belt, roof, w, rw = at(y)
        for axle in arches:
            t = abs(y - axle) / (radius * 1.25)
            if t < 1.0:
                floor = max(floor, min(radius + radius * 1.25 * (1 - t * t) ** 0.5, belt - 0.08))
        cabin = max(roof - belt, 0.0)
        right = [(0.0, floor), (w * 0.86, floor), (w, floor + (belt - floor) * 0.3), (w, floor + (belt - floor) * 0.8),
                 (w * 0.94, belt), (rw + (w * 0.94 - rw) * 0.12, belt + cabin * 0.9), (rw * 0.82, belt + cabin),
                 (0.0, belt + cabin * 1.04)]
        left = [(-x, z) for x, z in reversed(right[1:-1])]
        return [Vector((x, y, z)) for x, z in right + left]

    rings = [ring(y) for y in cuts]
    n = len(rings[0])
    for (y0, one), (y1, two) in zip(zip(cuts, rings), zip(cuts[1:], rings[1:])):
        middle = (y0 + y1) / 2
        _, _, belt, roof, _, _ = at(middle)
        rise = abs(at(y1)[3] - at(y1)[2] - (at(y0)[3] - at(y0)[2])) / max(y1 - y0, 1e-6)
        for i in range(n):
            j = (i + 1) % n
            mat = body
            side = i in (4, n - 5)  # belt to roof edge
            top = i in (5, 6, n - 7, n - 6)
            if roof - belt > 0.15 and side and any(a <= middle <= b for a, b in glass):
                mat = "black"
            elif top and rise > 0.45:  # a windscreen or rear window: the roof on its way down
                mat = "black"
            elif i in (0, n - 1):
                mat = "black"
            m.quad(mat, [one[i], two[i], two[j], one[j]])
    bm = m._bm(body)
    for end in (rings[0], list(reversed(rings[-1]))):
        bm.faces.new([bm.verts.new(p) for p in end])


def trim(m, w, front, back, z, ys):
    """What makes a shell read as a car: bumpers, grille, lamps, mirrors, plates and door lines."""
    for y, out in ((front, -1), (back, 1)):
        m.box((0, y + out * 0.02, z - 0.28), (w * 0.94, 0.16, 0.22), "black")
    m.box((0, front - 0.02, z - 0.02), (w * 0.4, 0.05, 0.16), "black")
    for i in range(3):
        m.box((0, front - 0.05, z - 0.07 + i * 0.05), (w * 0.36, 0.02, 0.012), "steel")
    for x in (-w * 0.34, w * 0.34):
        m.box((x, front - 0.01, z + 0.02), (w * 0.2, 0.08, 0.11), "glow_warm")
        m.box((x, back + 0.01, z + 0.05), (w * 0.22, 0.08, 0.1), "glow_red")
    m.box((0, back + 0.06, z - 0.14), (0.4, 0.02, 0.14), "paint")
    for x in (-w / 2, w / 2):
        side = 1 if x > 0 else -1
        for y in ys:  # door seams and handles
            m.box((x, y, z + 0.02), (0.012, 0.014, 0.46), "black")
            m.box((x + side * 0.012, y - 0.22, z + 0.14), (0.02, 0.14, 0.035), "steel")
        m.box((x * 0.98, 0, z - 0.31), (0.05, (back - front) * 0.4, 0.09), "black")


def mirrors(m, w, y, z):
    for side in (-1, 1):
        m.rod((side * w * 0.47, y, z - 0.04), (side * (w / 2 + 0.12), y - 0.04, z), 0.022, "black", 5)
        m.box((side * (w / 2 + 0.16), y - 0.04, z + 0.02), (0.12, 0.09, 0.14), "black")


def car(name, body, style, seed):
    m = Model(seed)
    if style == "hatch":
        w, l = 1.75, 3.7
        stations = [(-1.85, 0.42, 0.66, 0.66, 0.74, 0.6), (-1.65, 0.3, 0.8, 0.8, 0.86, 0.7), (-0.95, 0.26, 0.94, 0.94, 0.875, 0.72),
                    (-0.25, 0.26, 0.96, 1.54, 0.875, 0.68), (0.55, 0.26, 0.98, 1.6, 0.875, 0.7), (1.45, 0.26, 1.0, 1.52, 0.87, 0.68),
                    (1.78, 0.32, 0.98, 1.04, 0.84, 0.64), (1.85, 0.45, 0.85, 0.85, 0.76, 0.6)]
        glass, seams = [(-0.55, 0.5), (0.62, 1.5)], (-0.55, 0.55, 1.4)
    elif style == "sedan":
        w, l = 1.85, 4.6
        stations = [(-2.3, 0.42, 0.66, 0.66, 0.78, 0.62), (-2.05, 0.3, 0.78, 0.78, 0.9, 0.74), (-1.1, 0.26, 0.93, 0.93, 0.925, 0.76),
                    (-0.35, 0.26, 0.96, 1.42, 0.925, 0.68), (0.45, 0.26, 0.97, 1.48, 0.925, 0.7), (1.05, 0.26, 0.98, 1.4, 0.925, 0.68),
                    (1.65, 0.26, 1.0, 1.0, 0.915, 0.74), (2.15, 0.32, 0.97, 0.97, 0.88, 0.7), (2.3, 0.48, 0.82, 0.82, 0.78, 0.6)]
        glass, seams = [(-0.7, 0.3), (0.42, 1.3)], (-0.7, 0.36, 1.35)
    else:  # a low wedge somebody keeps polished
        w, l = 1.95, 4.4
        stations = [(-2.2, 0.32, 0.5, 0.5, 0.78, 0.6), (-1.9, 0.24, 0.62, 0.62, 0.94, 0.76), (-0.8, 0.22, 0.82, 0.82, 0.975, 0.8),
                    (-0.05, 0.22, 0.87, 1.2, 0.975, 0.62), (0.6, 0.22, 0.9, 1.22, 0.975, 0.62), (1.45, 0.24, 1.0, 1.02, 0.975, 0.72),
                    (2.05, 0.3, 1.0, 1.0, 0.95, 0.76), (2.2, 0.45, 0.86, 0.86, 0.84, 0.62)]
        glass, seams = [(-0.4, 0.85)], (-0.45, 0.9)
    axles = (-l * 0.3, l * 0.3)
    loft(m, body, stations, glass, axles)
    wheels(m, w, axles)
    trim(m, w, -l / 2, l / 2, 0.72, seams)
    mirrors(m, w, -0.72 if style != "sport" else -0.45, 1.02 if style != "sport" else 0.9)
    if style == "sport":
        for x in (-0.6, 0.6):
            m.box((x, 1.95, 1.06), (0.08, 0.1, 0.14), "black")
        m.box((0, 1.98, 1.15), (w * 0.86, 0.34, 0.05), body)
        for x in (-w / 2 - 0.005, w / 2 + 0.005):
            m.box((x, 0, 0.4), (0.02, l * 0.4, 0.04), "glow_cyan")
    else:
        m.rod((0.5, 0.9, 1.45), (0.55, 1.2, 1.8), 0.008, "black", 4)
    m.save(name)


def van(name, body, seed, taxi=False):
    m = Model(seed)
    w, l = 2.0, 4.8
    roof = 0.86
    stations = [(-2.4, 0.46, 0.8, 0.8, 0.86, 0.7), (-2.2, 0.32, 1.06, 1.06, 0.97, 0.8), (-1.7, 0.3, 1.24, 1.3, 1.0, 0.86),
                (-1.1, 0.3, 1.28, 2.12, 1.0, roof), (-0.7, 0.3, 1.3, 2.3, 1.0, roof), (2.0, 0.3, 1.3, 2.3, 1.0, roof),
                (2.3, 0.34, 1.3, 2.2, 0.98, 0.83), (2.4, 0.5, 1.2, 2.0, 0.9, 0.76)]
    glass = [(-1.45, -0.55), (-0.4, 0.75), (0.9, 1.95)] if taxi else [(-1.45, -0.55)]
    loft(m, body, stations, glass, (-1.6, 1.6), 0.38)
    wheels(m, w, (-1.6, 1.6), 0.38)
    trim(m, w, -l / 2, l / 2, 0.82, (-1.55, -0.45, 0.85))
    mirrors(m, w, -1.45, 1.42)
    if taxi:
        m.box((0, -0.3, 2.42), (0.9, 0.34, 0.2), "glow_warm")
        for x in (-w / 2 - 0.006, w / 2 + 0.006):
            for i in range(12):  # a chequered band
                m.box((x, -1.2 + i * 0.26, 1.12 + (i % 2) * 0.11), (0.012, 0.26, 0.11), "black")
    else:
        for x in (-w / 2 - 0.012, w / 2 + 0.012):
            m.panel("board_repair" if seed % 2 else "board_dumpling", (x, 0.75, 1.62), 2.4, 0.55, "right" if x > 0 else "left")
        for y in (-0.2, 1.3):
            m.rod((-0.75, y, 2.36), (-0.75, y, 2.5), 0.03, "steel", 5)
            m.rod((0.75, y, 2.36), (0.75, y, 2.5), 0.03, "steel", 5)
            m.rod((-0.8, y, 2.5), (0.8, y, 2.5), 0.03, "steel", 5)
        for k in range(3):
            m.box((m.rng.uniform(-0.4, 0.4), 0.0 + k * 0.6, 2.64), (0.6, 0.45, 0.25),
                  m.rng.choice(["tarp_ochre", "tarp_blue", "rust"]), turn=m.rng.uniform(-20, 20))
    m.save(name)


def truck(name, seed):
    m = Model(seed)
    w = 2.4
    cab = [(-3.9, 0.7, 1.3, 1.5, 1.06, 0.9), (-3.72, 0.55, 1.75, 1.9, 1.16, 1.0), (-3.4, 0.55, 1.95, 2.85, 1.2, 1.04),
           (-3.0, 0.55, 1.98, 3.05, 1.2, 1.06), (-2.05, 0.55, 1.98, 3.05, 1.2, 1.06), (-1.9, 0.65, 1.9, 2.85, 1.14, 1.0)]
    loft(m, "car_teal", cab, [(-3.2, -2.3)], (-3.0,), 0.55)
    mirrors(m, w, -3.35, 2.3)
    m.box((0, -3.9, 0.75), (w, 0.2, 0.35), "black")
    m.box((0, -3.92, 1.15), (1.2, 0.05, 0.4), "black")
    for i in range(4):
        m.box((0, -3.95, 1.0 + i * 0.1), (1.1, 0.02, 0.02), "steel")
    for x in (-0.8, 0.8):
        m.box((x, -3.92, 1.15), (0.34, 0.06, 0.18), "glow_warm")
        m.box((x, 3.86, 0.9), (0.34, 0.05, 0.14), "glow_red")
    m.box((0, 1.0, 0.8), (w - 0.3, 5.8, 0.3), "steel")
    cargo = "iron_red" if seed % 2 else "iron_blue"
    m.box((0, 1.1, 2.15), (w, 5.4, 2.4), cargo, top="rust")
    for y in (-1.55, 3.75):
        for x in (-w / 2, w / 2):
            m.box((x, y, 2.15), (0.1, 0.1, 2.46), "steel")
    for z in (0.95, 3.35):
        for x in (-w / 2, w / 2):
            m.box((x, 1.1, z), (0.08, 5.4, 0.08), "steel")
    for x in (-w / 2 - 0.02, w / 2 + 0.02):
        m.panel("mural_tags", (x, 1.1, 2.1), 3.6, 1.8, "right" if x > 0 else "left")
    for x in (-w / 2 + 0.05, w / 2 - 0.05):
        m.rod((x, -1.75, 1.2), (x, -1.75, 3.5), 0.09, "rust", 8)
        m.rod((x * 0.8, -0.6, 0.6), (x * 0.8, 0.5, 0.6), 0.28, "steel", 10)  # tanks
    wheels(m, w, (-3.0, 1.6, 3.0), 0.55)
    m.save(name)


def bus(name, seed):
    m = Model(seed)
    w, l = 2.55, 10.0
    stations = [(-5.0, 0.6, 1.3, 2.7, 1.15, 1.0), (-4.75, 0.42, 1.45, 3.02, 1.26, 1.12), (-4.2, 0.4, 1.5, 3.12, 1.275, 1.15),
                (4.2, 0.4, 1.5, 3.12, 1.275, 1.15), (4.75, 0.42, 1.45, 3.02, 1.26, 1.12), (5.0, 0.6, 1.3, 2.75, 1.15, 1.0)]
    windows = [(-4.55 + i * 1.3, -4.55 + i * 1.3 + 1.14) for i in range(7)]
    loft(m, "car_cream", stations, windows, (-3.4, 3.2), 0.48)
    for y0, y1 in windows[1:6]:  # lit inside
        for x in (-1.21, 1.21):
            m.box((x, (y0 + y1) / 2, 2.0), (0.02, 0.9, 0.55), "win_lit")
    m.box((0, -5.02, 2.05), (w - 0.45, 0.05, 1.15), "black")
    for x in (-w / 2 - 0.01, w / 2 + 0.01):
        m.box((x, 0, 1.22), (0.02, l - 0.5, 0.22), "iron_red")
    for y in (-3.9, 0.4):  # doors on the kerb side
        m.box((w / 2 + 0.012, y, 1.35), (0.02, 1.0, 1.85), "black")
        m.box((w / 2 + 0.026, y, 1.35), (0.012, 0.03, 1.85), "steel")
    m.panel("board_cells", (0, -l / 2 - 0.06, 2.82), 1.7, 0.34)
    m.box((0, 0.8, 3.24), (1.6, 4.0, 0.22), "steel")
    mirrors(m, w, -4.8, 2.35)
    wheels(m, w, (-3.4, 3.2), 0.48)
    lamps(m, w, -l / 2 - 0.02, l / 2 + 0.02, 0.85)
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
