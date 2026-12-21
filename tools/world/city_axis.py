"""The City as a regime would draw it: everything mirrored about one axis. A concept, as a plan and a 3D view.

    python tools/world/city_axis.py      draw docs/world/city/concept-d-plan.png and concept-d-view.png

Metres: x east, z south, z = 0 is the Line and the axis of symmetry.
"""

import math
import random
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

OUT = Path(__file__).resolve().parents[2] / "docs/world/city"


def rect(x0, z0, x1, z1):
    return [(x0, z0), (x1, z0), (x1, z1), (x0, z1)]


def octagon(cx, cz, r, n=8):
    return [(cx + r * math.cos(math.tau * (i + 0.5) / n), cz + r * math.sin(math.tau * (i + 0.5) / n)) for i in range(n)]


def mirror(poly):
    return [(x, -z) for x, z in reversed(poly)]


# ------------------------------------------------------------------ the city
WALL = [(0, -62), (30, -86), (182, -86), (210, -58), (210, 58), (182, 86), (30, 86), (0, 62)]
SPIRE = (136, 0)

OUTER = [(56, -66), (170, -66), (192, -44), (192, 44), (170, 66), (56, 66), (56, -66)]
CIRCLE = octagon(*SPIRE, 30)
ROADS = [OUTER, CIRCLE + CIRCLE[:1]]
for half in (1, -1):
    ROADS += [[(56, -22 * half), (119, -22 * half)], [(153, -22 * half), (192, -22 * half)],
              [(136, -66 * half), (136, -28 * half)]]
ZEBRAS = []  # (x, z, axis of travel)
for half in (1, -1):
    ZEBRAS += [(62, -22 * half, "x"), (112, -22 * half, "x"), (160, -22 * half, "x"), (136, -34 * half, "z"),
               (136, -60 * half, "z"), (56, -15 * half, "z"), (192, -15 * half, "z")]
ZEBRAS += [(56, 0, "z"), (106.5, 0, "z"), (165.5, 0, "z"), (192, 0, "z")]
MONO = [(56, -66), (170, -66), (192, -44), (192, 44), (170, 66), (56, 66), (56, -66)]
STOPS = [(96, -66), (96, 66), (192, 0), (56, -40), (56, 40)]

# (footprint, height, kind): the north half, mirrored for the south
NORTH = []


def add(poly, height, kind="slab"):
    NORTH.append((poly, height, kind))


for x, z0 in [(64, -59), (78, -59), (92, -59), (106, -59), (120, -59), (145, -59), (159, -59), (173, -49)]:
    add(rect(x, z0, x + 8, -36 if x in (120, 145) else -29), 46)
add(rect(64, -15.5, 104, -7.5), 9, "arcade")
add(rect(36, -30, 46, -7), 24, "gatehouse")
add(rect(8, -58, 40, -34), 30, "hall")
add(rect(170, -15.5, 182, -5), 58, "hall")
for x in range(44, 166, 11):  # the guards' row under the wall
    add(rect(x, -81, x + 8, -74), 14, "barrack")
for x, z in WALL[:4]:
    add(octagon(x + (3 if x < 100 else -3), z + 2, 4), 34, "tower")
for x in range(70, 104, 11):  # floodlight masts down the axis
    add(octagon(x, -5.5, 0.9), 26, "mast")
for a in (-1, 1):
    add(octagon(SPIRE[0] + a * 14, -14, 3.5), 72, "pylon")

BUILT = NORTH + [(mirror(p), h, k) for p, h, k in NORTH]
BUILT += [(octagon(*SPIRE, 15), 40, "spire"), (octagon(*SPIRE, 10), 110, "spire"), (octagon(*SPIRE, 6), 165, "spire"),
          (octagon(*SPIRE, 1.5), 205, "spire")]

# What people built in the courts: the one thing that is not mirrored.
SHANTY = []
_r = random.Random(3)
for x0 in (72, 86, 100, 114, 153, 167):
    for half in (1, -1):
        z = 31.0
        while z < (46 if x0 > 160 else 56):
            w, d = _r.uniform(2.5, 5.5), _r.uniform(2, 4.5)
            if _r.random() < 0.7:
                SHANTY.append((rect(x0 + 0.3, half * z - d / 2, x0 + 0.3 + w, half * z + d / 2), _r.uniform(2.5, 6), "shanty"))
            z += d + _r.uniform(0.2, 1.5)


# ------------------------------------------------------------------ the plan

def plan():
    s = 8
    left, top, right, bottom = -16, -100, 218, 100
    image = Image.new("RGB", ((right - left) * s, (bottom - top) * s), "white")
    d = ImageDraw.Draw(image)
    p = lambda q: ((q[0] - left) * s, (q[1] - top) * s)

    def line(points, width, ink):
        d.line([p(q) for q in points], fill=ink, width=int(width * s), joint="curve")

    def text(q, words, size=22):
        d.text(p(q), words, fill="black", font=ImageFont.load_default(size=size), anchor="mm", stroke_width=5,
               stroke_fill="white", align="center")

    d.polygon([p(q) for q in rect(44, -5, 121, 5)], fill=(236, 236, 236))
    for z in (-5, 5):
        line([(46, z), (121, z)], 0.25, (110, 110, 110))
    for road in ROADS:
        line(road, 7.8, (50, 50, 50))
    for road in ROADS:
        line(road, 7, (196, 196, 196))
        for x, z in road:
            d.ellipse([p((x - 3.5, z - 3.5)), p((x + 3.5, z + 3.5))], fill=(196, 196, 196))
    for x, z, travel in ZEBRAS:
        for i in range(5):
            o = -3.0 + i * 1.35
            stripe = rect(x - 1.5, z + o, x + 1.5, z + o + 0.6) if travel == "x" else rect(x + o, z - 1.5, x + o + 0.6, z + 1.5)
            d.polygon([p(q) for q in stripe], fill="black")
    for poly, _, kind in SHANTY + BUILT:
        d.polygon([p(q) for q in poly], fill=(120, 120, 120) if kind == "shanty" else (30, 30, 30), outline="black")
    for a, b in zip(MONO, MONO[1:]):
        n = int(math.dist(a, b) / 5)
        for i in range(n):
            line([(a[0] + (b[0] - a[0]) * (i + t) / n, a[1] + (b[1] - a[1]) * (i + t) / n) for t in (0, 0.55)], 0.8, "black")
    for x, z in STOPS:
        d.ellipse([p((x - 3, z - 3)), p((x + 3, z + 3))], fill="white", outline="black", width=4)
        text((x, z), "M", 20)
    d.line([p(q) for q in WALL + WALL[:1]], fill="black", width=20)
    line([(-16, 0), (30, 0)], 0.5, "black")
    for x in range(-15, 30, 2):
        line([(x, -1.5), (x, 1.5)], 0.45, "black")
    line([(30, -3), (30, 3)], 1.2, "black")
    for z in (-5, 2):
        d.rectangle([p((6, z)), p((30, z + 3))], outline="black", width=2)
    for q, words in [((24, -46), "AUTHORITY"), ((24, 46), "EXCHANGE"), ((41, -40), "CHECK-\nPOINT"),
                     ((86, 0), "THE PROCESSION  (on foot)"), ((136, 0), "THE\nSPIRE"), ((176, 0), "TRIB-\nUNAL"),
                     ((68, -44), "A1"), ((82, -44), "A2"), ((96, -44), "A3"), ((110, -44), "A4"), ((124, -44), "A5"),
                     ((68, 44), "B1"), ((82, 44), "B2"), ((96, 44), "B3"), ((110, 44), "B4"), ((124, 44), "B5"),
                     ((84, -11.5), "RATION ARCADE"), ((84, 11.5), "RATION ARCADE"), ((104, -92), "guards' row, towers, double wall")]:
        text(q, words)
    d.text((24, 20), "D: THE AXIS", fill="black", font=ImageFont.load_default(size=40))
    d.text((24, image.height - 40), "black = the state's buildings, mirrored; grey = what people built in the courts; light strip = car-free",
           fill="black", font=ImageFont.load_default(size=22))
    image.save(OUT / "concept-d-plan.png", optimize=True)


# ------------------------------------------------------------------ the view, from high over the Line looking east

EYE = (-150.0, 165.0, 0.0)  # x, up, z
LOOK = (105.0, 10.0, 0.0)
W, H, FOCAL = 1900, 1400, 1850


def view():
    fx, fy = LOOK[0] - EYE[0], LOOK[1] - EYE[1]
    n = math.hypot(fx, fy)
    fx, fy = fx / n, fy / n

    def project(x, up, z):
        dx, dy = x - EYE[0], up - EYE[1]
        depth = dx * fx + dy * fy
        rise = -dx * fy + dy * fx
        return (W / 2 + FOCAL * z / depth, H * 0.68 - FOCAL * rise / depth)

    image = Image.new("RGB", (W, H), (214, 214, 214))
    d = ImageDraw.Draw(image)
    flat = lambda poly, **kw: d.polygon([project(x, 0, z) for x, z in poly], **kw)
    flat(rect(-40, -600, 300, 600), fill=(168, 168, 168))
    flat(WALL, fill=(188, 188, 188))
    flat(rect(44, -5, 121, 5), fill=(214, 214, 214))
    for road in ROADS:
        for (ax, az), (bx, bz) in zip(road, road[1:]):
            length = math.hypot(bx - ax, bz - az)
            ox, oz = -(bz - az) / length * 3.5, (bx - ax) / length * 3.5
            flat([(ax + ox, az + oz), (bx + ox, bz + oz), (bx - ox, bz - oz), (ax - ox, az - oz)], fill=(92, 92, 92))
            for end in ((ax, az), (bx, bz)):
                flat(octagon(*end, 3.6), fill=(92, 92, 92))
    for x in range(-40, 31, 2):
        flat(rect(x, -1.5, x + 0.8, 1.5), fill=(40, 40, 40))

    walls = [([a, b, (b[0] * 0.985 + 1.5, b[1] * 0.97), (a[0] * 0.985 + 1.5, a[1] * 0.97)], 18, "wall")
             for a, b in zip(WALL, WALL[1:] + WALL[:1]) if not (a[0] == 0 and b[0] == 0)]
    walls += [(rect(-1, -62, 2, -5), 18, "wall"), (rect(-1, 5, 2, 62), 18, "wall")]
    lintel = [(rect(36, -7, 46, 7), 24, "lintel")]
    solids = []
    for poly, height, kind in walls + BUILT + SHANTY + lintel:
        base = 16 if kind == "lintel" else 0
        solids.append((poly, base, height, kind))
    for (ax, az), (bx, bz) in zip(MONO, MONO[1:]):  # the monorail beam, in short pieces so it sorts with the rest
        length = math.dist((ax, az), (bx, bz))
        ox, oz = -(bz - az) / length * 0.7, (bx - ax) / length * 0.7
        n = int(length / 8) + 1
        for i in range(n):
            x0, z0 = ax + (bx - ax) * i / n, az + (bz - az) * i / n
            x1, z1 = ax + (bx - ax) * (i + 1) / n, az + (bz - az) * (i + 1) / n
            solids.append(([(x0 + ox, z0 + oz), (x1 + ox, z1 + oz), (x1 - ox, z1 - oz), (x0 - ox, z0 - oz)], 11, 13, "beam"))
    solids.sort(key=lambda s: -math.hypot(sum(q[0] for q in s[0]) / len(s[0]) - EYE[0],
                                          sum(q[1] for q in s[0]) / len(s[0]) - EYE[2]))
    for poly, base, height, kind in solids:
        cx = sum(q[0] for q in poly) / len(poly)
        cz = sum(q[1] for q in poly) / len(poly)
        for a, b in zip(poly, poly[1:] + poly[:1]):
            nx, nz = b[1] - a[1], a[0] - b[0]
            if nx * ((a[0] + b[0]) / 2 - cx) + nz * ((a[1] + b[1]) / 2 - cz) < 0:
                nx, nz = -nx, -nz
            if nx * (EYE[0] - a[0]) + nz * (EYE[2] - a[1]) <= 0:
                continue
            facing = -nx / math.hypot(nx, nz)
            tone = int((150 if kind == "shanty" else 38) + 62 * max(0.0, facing))
            d.polygon([project(a[0], base, a[1]), project(b[0], base, b[1]), project(b[0], height, b[1]),
                       project(a[0], height, a[1])], fill=(tone,) * 3, outline=(15, 15, 15))
            if kind in ("slab", "hall", "spire", "gatehouse"):  # floor after identical floor
                length = math.dist(a, b)
                for floor in range(5, int(height) - 2, 5):
                    bays = max(1, int(length / 2.5))
                    for k in range(bays):
                        t0, t1 = (k + 0.25) / bays, (k + 0.7) / bays
                        d.line([project(a[0] + (b[0] - a[0]) * t, floor, a[1] + (b[1] - a[1]) * t) for t in (t0, t1)],
                               fill=(205, 205, 205), width=2)
        top = 172 if kind == "shanty" else 122
        d.polygon([project(x, height, z) for x, z in poly], fill=(top,) * 3, outline=(15, 15, 15))
    d.text((30, 24), "D: THE AXIS, seen from over the Line", fill="black", font=ImageFont.load_default(size=36))
    image.save(OUT / "concept-d-view.png", optimize=True)


if __name__ == "__main__":
    OUT.mkdir(parents=True, exist_ok=True)
    plan()
    view()
    print("drawn")
