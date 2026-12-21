"""The Axis at the size of the whole City region: a concept, as a skyline view, a view from the street and a plan.

    python tools/world/city_grand.py      draw docs/world/city/concept-e-*.png

Metres: x east, z south, z = 0 is the Line and the axis of symmetry. The region is 384 m by 600 m.
"""

import math
import random
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

from city_axis import octagon, rect

OUT = Path(__file__).resolve().parents[2] / "docs/world/city"
CORE = (250, 0)
SOLIDS = []  # (footprint, base, top, kind)
SHANTY = []


def add(poly, top, kind="block", base=0.0, both=True):
    SOLIDS.append((poly, base, top, kind))
    if both:
        SOLIDS.append(([(x, -z) for x, z in reversed(poly)], base, top, kind))


def long(x0, z0, x1, z1, top, kind="wall", both=True):
    """A long thing in short pieces, so the painter can sort it."""
    n = max(1, int(max(x1 - x0, z1 - z0) / 28) + 1)
    for i in range(n):
        if x1 - x0 > z1 - z0:
            add(rect(x0 + (x1 - x0) * i / n, z0, x0 + (x1 - x0) * (i + 1) / n, z1), top, kind, both=both)
        else:
            add(rect(x0, z0 + (z1 - z0) * i / n, x1, z0 + (z1 - z0) * (i + 1) / n), top, kind, both=both)


# ------------------------------------------------------------------ the city, north half mirrored south

WALL = [(0, -18), (0, -240), (60, -300), (330, -300), (384, -240), (384, 240), (330, 300), (60, 300), (0, 240), (0, 18)]
for (ax, az), (bx, bz) in zip(WALL, WALL[1:]):
    n = int(math.dist((ax, az), (bx, bz)) / 24) + 1
    for i in range(n):
        p = (ax + (bx - ax) * i / n, az + (bz - az) * i / n)
        q = (ax + (bx - ax) * (i + 1) / n, az + (bz - az) * (i + 1) / n)
        length = math.dist(p, q)
        ox, oz = -(q[1] - p[1]) / length * 4, (q[0] - p[0]) / length * 4
        add([(p[0] - ox, p[1] - oz), (q[0] - ox, q[1] - oz), (q[0] + ox, q[1] + oz), (p[0] + ox, p[1] + oz)], 42, "wall", both=False)
for x, z in [(0, -240), (60, -300), (195, -300), (330, -300), (384, -240), (384, -120)]:
    add(octagon(x, z, 11), 84, "tower")

add(rect(-6, -36, 18, -18), 120, "gate")
add(rect(-6, -18, 18, 18), 96, "gate", base=62, both=False)  # the arch the Line comes in under
add(rect(26, -52, 56, -16), 46, "block")
add(rect(40, -16, 56, 16), 46, "gate", base=24, both=False)  # the checkpoint over the axis
add(rect(16, -200, 56, -130), 30, "block")
add(rect(16, -120, 56, -68), 58, "block")

for x in range(84, 180, 18):
    add(octagon(x, -13, 1.2), 44, "mast")
long(80, -38, 176, -22, 14, "arcade")

# sectors: identical slabs in ranks, stepped back, joined by decks at the mid-level
def sector(x0, z0, z1, height, count=4):
    for i in range(count):
        x = x0 + i * 26
        add(rect(x, z0, x + 17, z1), height * 0.6)
        add(rect(x + 2, z0 + 6, x + 15, z1 - 6), height * 0.86, base=height * 0.6)
        add(rect(x + 5, z0 + 14, x + 12, z1 - 14), height, base=height * 0.86)
        if i:
            for z in (z0 + 14, z1 - 20):
                add(rect(x - 9, z, x, z + 6), height * 0.42 + 4, "deck", base=height * 0.42)


sector(84, -146, -62, 112)
sector(84, -256, -174, 84)
sector(200, -148, -82, 150)
sector(200, -256, -174, 100)
for z in (-105, -215):  # the works, far east: cooling towers and stacks
    add(octagon(336, z, 17), 30, "tower")
    add(octagon(336, z, 13), 62, "tower", base=30)
    add(octagon(336, z, 15), 78, "tower", base=62)
    for dz in (-32, 30):
        add(octagon(348, z + dz, 3.5), 135, "tower")

add(rect(326, -30, 356, -8), 104, "gate")
for a in (22.5, 67.5, 112.5, 157.5):  # the buttresses round the Spire
    x, z = CORE[0] + 50 * math.cos(math.radians(a)), -50 * math.sin(math.radians(a))
    add(octagon(x, z, 6), 190, "spire")
for radius, base, top in [(54, 0, 46), (42, 46, 120), (31, 120, 230), (22, 230, 330), (13, 330, 420), (3, 420, 520)]:
    add(octagon(*CORE, radius), top, "spire", base=base, both=False)

_r = random.Random(4)
for x0 in (101.5, 127.5, 153.5, 217.5, 243.5, 269.5):
    for half in (1, -1):
        for start, stop in ((66, 142), (176, 252)):
            z = start
            while z < stop:
                w, d = _r.uniform(3, 7.5), _r.uniform(3, 6)
                if _r.random() < 0.6:
                    SHANTY.append((rect(x0, half * z - d / 2, x0 + w, half * z + d / 2), 0, _r.uniform(3, 9), "shanty"))
                z += d + _r.uniform(0.5, 3)

RING = [(72, -270), (340, -270), (366, -240), (366, 240), (340, 270), (72, 270), (72, -270)]
CIRCLE = octagon(*CORE, 66)
ROADS = [RING, CIRCLE + CIRCLE[:1]]
for h in (1, -1):
    ROADS += [[(72, 48 * h), (189, 48 * h)], [(311, 48 * h), (366, 48 * h)], [(72, 160 * h), (366, 160 * h)],
              [(189, 25 * h), (189, 270 * h)], [(311, 25 * h), (311, 270 * h)]]
MONO = [RING, octagon(*CORE, 66) + octagon(*CORE, 66)[:1]]
PROCESSION = rect(18, -14, 189, 14)


# ------------------------------------------------------------------ a camera

def render(name, title, eye, look, size, focal, horizon, everything):
    W, H = size
    fx, fy = look[0] - eye[0], look[1] - eye[1]
    n = math.hypot(fx, fy)
    fx, fy = fx / n, fy / n

    def camera(x, up, z):  # right, rise, depth
        dx, dy = x - eye[0], up - eye[1]
        return (z - eye[2], -dx * fy + dy * fx, dx * fx + dy * fy)

    image = Image.new("RGB", size)
    d = ImageDraw.Draw(image)
    for y in range(H):
        tone = int(46 + 150 * (y / H) ** 1.2)
        d.line([(0, y), (W, y)], fill=(tone,) * 3)

    def face(points, fill, outline=(14, 14, 14), width=1):
        pts = [camera(*q) for q in points]
        near = 1.5
        clipped = []
        for a, b in zip(pts, pts[1:] + pts[:1]):
            if a[2] >= near:
                clipped.append(a)
            if (a[2] >= near) != (b[2] >= near):
                t = (near - a[2]) / (b[2] - a[2])
                clipped.append(tuple(a[k] + (b[k] - a[k]) * t for k in range(3)))
        if len(clipped) < 3:
            return
        screen = [(W / 2 + focal * r / depth, H * horizon - focal * up / depth) for r, up, depth in clipped]
        d.polygon(screen, fill=(fill,) * 3, outline=outline)

    def haze(tone, distance):
        t = min(0.72, max(0.0, (distance - 120) / 1400))
        return int(tone * (1 - t) + 150 * t)

    ground = lambda poly, tone: face([(x, 0, z) for x, z in poly], tone, outline=None)
    ground(rect(-500, -900, 900, 900), 92)
    ground(WALL, 118)
    ground(PROCESSION, 158)
    for road in ROADS:
        for (ax, az), (bx, bz) in zip(road, road[1:]):
            length = math.dist((ax, az), (bx, bz))
            ox, oz = -(bz - az) / length * 4.5, (bx - ax) / length * 4.5
            ground([(ax + ox, az + oz), (bx + ox, bz + oz), (bx - ox, bz - oz), (ax - ox, az - oz)], 48)
    for x in range(-200, 30, 4):
        ground(rect(x, -2.5, x + 1.5, 2.5), 30)

    def order(solid):
        poly, base, _, _ = solid
        cx = sum(q[0] for q in poly) / len(poly)
        cz = sum(q[1] for q in poly) / len(poly)
        return (-round(math.hypot(cx - eye[0], cz - eye[2]), 1), base)

    for poly, base, top, kind in sorted(everything, key=order):
        cx = sum(q[0] for q in poly) / len(poly)
        cz = sum(q[1] for q in poly) / len(poly)
        away = math.hypot(cx - eye[0], cz - eye[2])
        for a, b in zip(poly, poly[1:] + poly[:1]):
            nx, nz = b[1] - a[1], a[0] - b[0]
            if nx * ((a[0] + b[0]) / 2 - cx) + nz * ((a[1] + b[1]) / 2 - cz) < 0:
                nx, nz = -nx, -nz
            if nx * (eye[0] - a[0]) + nz * (eye[2] - a[1]) <= 0:
                continue
            lit = max(0.0, -nx / math.hypot(nx, nz))
            tone = haze(int((96 if kind == "shanty" else 24) + 44 * lit), away)
            face([(a[0], base, a[1]), (b[0], base, b[1]), (b[0], top, b[1]), (a[0], top, a[1])], tone)
            if kind in ("block", "spire", "gate"):  # rows of lit windows, floor after identical floor
                length = math.dist(a, b)
                bays = max(1, int(length / 4))
                floor = base + 5
                while floor < top - 3:
                    for k in range(bays):
                        t0, t1 = (k + 0.3) / bays, (k + 0.62) / bays
                        p, q = [(a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t) for t in (t0, t1)]
                        face([(p[0], floor, p[1]), (q[0], floor, q[1]), (q[0], floor + 0.8, q[1]), (p[0], floor + 0.8, p[1])],
                             haze(190, away), outline=None)
                    floor += 7
        if eye[1] > top:
            face([(x, top, z) for x, z in poly], haze(150 if kind == "shanty" else 86, away))
    d.text((30, 24), title, fill=(255, 255, 255), font=ImageFont.load_default(size=34))
    image.save(OUT / f"concept-e-{name}.png", optimize=True)


def plan():
    s = 3
    left, top = -70, -330
    image = Image.new("RGB", ((410 - left) * s, (330 - top) * s), "white")
    d = ImageDraw.Draw(image)
    p = lambda q: ((q[0] - left) * s, (q[1] - top) * s)

    def text(q, words, size=20):
        d.text(p(q), words, fill="black", font=ImageFont.load_default(size=size), anchor="mm", stroke_width=4,
               stroke_fill="white", align="center")

    d.polygon([p(q) for q in PROCESSION], fill=(232, 232, 232))
    for road in ROADS:
        d.line([p(q) for q in road], fill=(185, 185, 185), width=9 * s, joint="curve")
    for poly, base, _, kind in SHANTY + SOLIDS:
        if kind != "deck" and (base == 0 or kind == "gate"):
            d.polygon([p(q) for q in poly], fill=(130,) * 3 if kind == "shanty" else (28,) * 3)
    for poly, base, _, kind in SOLIDS:
        if kind == "deck":
            d.polygon([p(q) for q in poly], fill=(90,) * 3)
    for loop in MONO:
        for a, b in zip(loop, loop[1:]):
            n = max(1, int(math.dist(a, b) / 9))
            for i in range(n):
                d.line([p((a[0] + (b[0] - a[0]) * (i + t) / n, a[1] + (b[1] - a[1]) * (i + t) / n)) for t in (0, 0.55)],
                       fill="black", width=3)
    d.line([p((-70, 0)), p((24, 0))], fill="black", width=5)
    old = (84, 80, 260, 256)  # the district as it stands today, to scale
    for a, b in [((old[0], old[1]), (old[2], old[1])), ((old[2], old[1]), (old[2], old[3])),
                 ((old[2], old[3]), (old[0], old[3])), ((old[0], old[3]), (old[0], old[1]))]:
        for i in range(0, int(math.dist(a, b)), 12):
            t0, t1 = i / math.dist(a, b), min(1, (i + 7) / math.dist(a, b))
            d.line([p((a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t)) for t in (t0, t1)], fill=(230, 40, 40), width=6)
    text((172, 80), "size of today's whole district")
    for q, words in [((250, 0), "THE\nSPIRE"), ((132, 0), "THE PROCESSION"), ((-30, -12), "THE LINE"),
                     ((132, -104), "SECTOR 1"), ((132, 104), "SECTOR 2"), ((132, -215), "SECTOR 3"),
                     ((132, 215), "SECTOR 4"), ((250, -115), "SECTOR 5"), ((250, 115), "SECTOR 6"),
                     ((250, -215), "SECTOR 7"), ((250, 215), "SECTOR 8"), ((338, -130), "WORKS"), ((338, 130), "WORKS"),
                     ((341, 0), "TRIB-\nUNAL"), ((36, -165), "AUTHORITY"), ((36, 165), "EXCHANGE")]:
        text(q, words)
    d.text((20, 16), "E: THE AXIS, full size", fill="black", font=ImageFont.load_default(size=32))
    d.line([p((300, 318)), p((400, 318))], fill="black", width=5)
    text((350, 309), "100 m")
    image.save(OUT / "concept-e-plan.png", optimize=True)


if __name__ == "__main__":
    OUT.mkdir(parents=True, exist_ok=True)
    everything = SOLIDS + SHANTY
    render("skyline", "E: from high over the Line", (-640, 520, 0), (220, 90, 0), (2000, 1400), 2150, 0.56, everything)
    render("street", "E: from the Procession, at head height", (62, 2.2, 0), (300, 2.2, 0), (2000, 1300), 1150, 0.88, everything)
    plan()
    print("drawn", len(everything))
