"""Three street shapes for the City to choose from, as black-and-white figure-ground sketches: black is building,
grey is carriageway, white is where you walk. Buildings are filled in along the streets by rule, to show the grain.

    python tools/world/city_concepts.py      draw docs/world/city/concept-*.png

Metres: x east, z south, z = 0 is the Line. Once one is chosen it becomes the layout of `city_plan.py`.
"""

import math
import random
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

OUT = Path(__file__).resolve().parents[2] / "docs/world/city"
S = 7
LEFT, TOP, RIGHT, BOTTOM = -14, -92, 214, 96
FOOT = 4.0


def smooth(points, closed=False, step=2.0):
    """A Catmull-Rom curve through the points, sampled about every `step` metres."""
    pts = list(points)
    pts = [pts[-1]] + pts + pts[:2] if closed else [pts[0]] + pts + [pts[-1]]
    out = []
    for a, b, c, d in zip(pts, pts[1:], pts[2:], pts[3:]):
        n = max(2, int(math.dist(b, c) / step))
        for i in range(n):
            t = i / n
            out.append(tuple(0.5 * (2 * b[k] + (c[k] - a[k]) * t + (2 * a[k] - 5 * b[k] + 4 * c[k] - d[k]) * t * t
                                    + (3 * b[k] - a[k] - 3 * c[k] + d[k]) * t ** 3) for k in (0, 1)))
    out.append(out[0] if closed else points[-1])
    return out


def near(p, line):
    best = 1e9
    for a, b in zip(line, line[1:]):
        dx, dz = b[0] - a[0], b[1] - a[1]
        t = max(0.0, min(1.0, ((p[0] - a[0]) * dx + (p[1] - a[1]) * dz) / (dx * dx + dz * dz or 1)))
        best = min(best, math.dist(p, (a[0] + dx * t, a[1] + dz * t)))
    return best


def inside(p, poly):
    hit = False
    for a, b in zip(poly, poly[1:] + poly[:1]):
        if (a[1] > p[1]) != (b[1] > p[1]) and p[0] < a[0] + (p[1] - a[1]) / (b[1] - a[1]) * (b[0] - a[0]):
            hit = not hit
    return hit


def box(centre, along, w, depth):
    ux, uz = along
    vx, vz = -uz, ux
    return [(centre[0] + ux * sx * w / 2 + vx * sz * depth / 2, centre[1] + uz * sx * w / 2 + vz * sz * depth / 2)
            for sx, sz in ((-1, -1), (1, -1), (1, 1), (-1, 1))]


def apart(a, b, gap):
    for poly in (a, b):
        for p, q in zip(poly, poly[1:] + poly[:1]):
            n = (q[1] - p[1], p[0] - q[0])
            length = math.hypot(*n) or 1
            pa = [(x * n[0] + z * n[1]) / length for x, z in a]
            pb = [(x * n[0] + z * n[1]) / length for x, z in b]
            if max(pa) + gap <= min(pb) or max(pb) + gap <= min(pa):
                return True
    return False


def samples(poly, step=1.5):
    for a, b in zip(poly, poly[1:] + poly[:1]):
        n = max(1, int(math.dist(a, b) / step))
        for i in range(n):
            yield a[0] + (b[0] - a[0]) * i / n, a[1] + (b[1] - a[1]) * i / n
    yield sum(p[0] for p in poly) / len(poly), sum(p[1] for p in poly) / len(poly)


class City:
    def __init__(self, wall, roads, lanes, squares, landmarks, mono, stops, labels):
        self.wall = wall
        self.roads = [(smooth(p, closed), width) for p, width, closed in roads]
        self.lanes = [smooth(p) for p in lanes]
        self.squares = squares
        self.landmarks = landmarks  # (name, polygon)
        self.mono = smooth(mono, True)
        self.stops = stops
        self.labels = labels
        self.built = [poly for _, poly in landmarks]
        self.fill()

    def clear(self, poly, gap):
        if not all(apart(poly, other, gap) for other in self.built):
            return False
        for p in samples(poly):
            if not inside(p, self.wall) or near(p, self.wall + self.wall[:1]) < 1.5:
                return False
            if p[0] < 50 and abs(p[1]) < 11:  # the Line, its platforms and concourse
                return False
            if any(near(p, line) < width / 2 + FOOT - 0.3 for line, width in self.roads):
                return False
            if any(near(p, line) < 2.0 for line in self.lanes):
                return False
            if any(math.dist(p, c) < r for c, r in self.squares):
                return False
        return True

    def fill(self):
        r = random.Random(5)
        # first the frontages, street by street, then whatever fits in what is left, turned to the nearest street
        fronts = [(line, width / 2 + FOOT) for line, width in self.roads] + [(line, 2.2) for line in self.lanes]
        for line, off in fronts:
            for side in (-1, 1):
                at = r.uniform(0, 6)
                k = 0
                run = 0.0
                for a, b in zip(line, line[1:]):
                    length = math.dist(a, b)
                    run += length
                    if run < at or length == 0:
                        continue
                    along = ((b[0] - a[0]) / length, (b[1] - a[1]) / length)
                    for _ in range(4):
                        w, depth = r.uniform(7, 17), r.uniform(8, 17)
                        centre = (b[0] - along[1] * side * (off + depth / 2), b[1] + along[0] * side * (off + depth / 2))
                        poly = box(centre, along, w, depth)
                        if self.clear(poly, 0.25):
                            self.built.append(poly)
                            at = run + w * 0.5
                            k += 1
                            break
        streets = [line for line, _ in self.roads] + self.lanes
        for _ in range(16000):
            c = (r.uniform(0, 200), r.uniform(-86, 86))
            line = min(streets, key=lambda s: near(c, s))
            i = min(range(len(line) - 1), key=lambda i: math.dist(c, line[i]))
            length = math.dist(line[i], line[i + 1]) or 1
            along = ((line[i + 1][0] - line[i][0]) / length, (line[i + 1][1] - line[i][1]) / length)
            poly = box(c, along, r.uniform(4.5, 13), r.uniform(4.5, 13))
            if self.clear(poly, 0.9):
                self.built.append(poly)

    def draw(self, title, note, path):
        image = Image.new("RGB", ((RIGHT - LEFT) * S, (BOTTOM - TOP) * S), "white")
        d = ImageDraw.Draw(image)
        p = lambda q: ((q[0] - LEFT) * S, (q[1] - TOP) * S)

        def line(points, width, ink):
            d.line([p(q) for q in points], fill=ink, width=max(1, int(width * S)), joint="curve")
            for q in (points[0], points[-1]):
                x, z = p(q)
                h = width * S / 2
                d.ellipse([x - h, z - h, x + h, z + h], fill=ink)

        def disc(c, radius, **kw):
            x, z = p(c)
            d.ellipse([x - radius * S, z - radius * S, x + radius * S, z + radius * S], **kw)

        def text(q, words, size, anchor="mm"):
            d.text(p(q), words, fill="black", font=ImageFont.load_default(size=size), anchor=anchor,
                   stroke_width=5, stroke_fill="white")

        for poly in self.built:
            d.polygon([p(q) for q in poly], fill=(38, 38, 38))
        for c, radius in self.squares:
            disc(c, radius, outline=(120, 120, 120), width=2)
        for lane in self.lanes:
            line(lane, 0.35, (150, 150, 150))
        for road, width in self.roads:
            line(road, width + 0.6, (60, 60, 60))
        for road, width in self.roads:
            line(road, width, (196, 196, 196))
        for c, radius in self.squares:
            if radius < 12 and any(near(c, road) < 1 for road, _ in self.roads) is False:
                disc(c, 2.2, fill=(38, 38, 38))
        for name, poly in self.landmarks:
            d.polygon([p(q) for q in poly], fill=(38, 38, 38), outline="black")
            mid = (sum(q[0] for q in poly) / len(poly), sum(q[1] for q in poly) / len(poly))
            text(mid, name, 19)
        for i in range(0, len(self.mono) - 2, 3):
            d.line([p(self.mono[i]), p(self.mono[i + 2])], fill="black", width=5)
        for stop in self.stops:
            disc(stop, 2.6, fill="white", outline="black", width=4)
            text(stop, "M", 18)
        d.line([p(q) for q in self.wall + self.wall[:1]], fill="black", width=10, joint="curve")
        d.line([p((-14, 0)), p((33, 0))], fill="black", width=3)
        for x in range(-14, 33, 2):
            d.line([p((x, -1.4)), p((x, 1.4))], fill="black", width=3)
        d.line([p((33, -2.5)), p((33, 2.5))], fill="black", width=8)
        for z in (-5, 5):
            d.rectangle([p((8, min(z, z * 0.3))), p((33, max(z, z * 0.3)))], outline="black", width=2)
        for q, words in self.labels:
            text(q, words, 21)
        text((LEFT + 2, TOP + 5), title, 34, "lm")
        text((LEFT + 2, BOTTOM - 4), note, 20, "lm")
        d.line([p((188, 92)), p((208, 92))], fill="black", width=4)
        text((198, 88), "20 m", 18)
        image.save(path, optimize=True)


def octagon(c, r, turn=0.0, n=8):
    return [(c[0] + r * math.cos(turn + i * math.tau / n), c[1] + r * math.sin(turn + i * math.tau / n)) for i in range(n)]


def quad(*points):
    return list(points)


def concepts():
    west = [(0, -62), (0, 62)]
    bend = City(
        wall=[west[0], (26, -84), (84, -76), (132, -86), (192, -70), (208, -18), (196, 34), (204, 72), (150, 88),
              (96, 80), (40, 86), west[1]],
        roads=[([(60, -52), (100, -66), (146, -70), (184, -52), (190, -10), (176, 30), (184, 62), (142, 72), (108, 60),
                 (72, 66), (56, 36), (58, 0), (52, -28)], 7, True),
               ([(58, 0), (82, -12), (106, -6), (124, 14), (148, 18), (170, 6), (190, -10)], 7, False),
               ([(146, -70), (130, -40), (106, -6), (102, 28), (108, 60)], 7, False)],
        lanes=[[(60, -30), (84, -40), (100, -66)], [(84, -40), (86, -12)], [(130, -40), (160, -30), (189, -28)],
               [(160, -30), (148, 18)], [(57, 28), (80, 30), (102, 28)], [(80, 30), (86, 63)],
               [(124, 14), (130, 46), (108, 60)], [(130, 46), (178, 42)], [(14, -12), (24, -48), (55, -40)],
               [(14, 12), (30, 40), (55, 30)]],
        squares=[((46, 0), 12), ((106, -6), 13), ((148, 42), 10)],
        landmarks=[("Exchange", quad((18, 14), (40, 13), (42, 30), (24, 36))),
                   ("Authority", quad((20, -34), (41, -28), (40, -13), (18, -14))),
                   ("Market tower", quad((90, -38), (102, -44), (108, -28), (95, -23))),
                   ("Old works", octagon((158, 54), 9, 0.3, 6))],
        mono=[(60, -52), (100, -66), (146, -70), (184, -52), (190, -10), (176, 30), (184, 62), (142, 72), (108, 60),
              (72, 66), (56, 36), (58, 0), (52, -28)],
        stops=[(146, -70), (176, 30), (72, 66), (52, -28)],
        labels=[((45, 0), "Station\nsquare"), ((106, -6), "Crooked\nCross"), ((80, -6), "Founders Road"),
                ((122, 34), "Cistern St")])
    hub = (118, 2)
    circus = City(
        wall=[west[0], (30, -82), (120, -88), (182, -66), (208, 0), (182, 66), (120, 90), (30, 82), west[1]],
        roads=[(octagon(hub, 17, 0.0, 12), 8, True),
               ([(58, 0), (101, 2)], 8, False), ([(135, 2), (190, 0)], 8, False),
               ([(106, -10), (86, -40), (72, -62)], 7, False), ([(130, -10), (150, -38), (168, -58)], 7, False),
               ([(106, 14), (84, 40), (72, 64)], 7, False), ([(130, 14), (150, 40), (166, 58)], 7, False),
               ([(58, 0), (56, -40), (72, -62), (120, -72), (168, -58), (188, -34), (190, 0), (188, 34), (166, 58),
                 (120, 72), (72, 64), (56, 40)], 7, True)],
        lanes=[[(57, -22), (90, -20), (102, 0)], [(78, -51), (112, -46), (118, -16)], [(112, -46), (158, -48)],
               [(134, -6), (160, -24), (188, -30)], [(57, 24), (92, 26)], [(94, 29), (118, 46), (118, 70)],
               [(118, 46), (144, 33)], [(146, 16), (188, 30)], [(14, -12), (28, -50), (55, -44)],
               [(14, 12), (28, 50), (55, 44)]],
        squares=[((46, 0), 12), (hub, 12), ((118, 46), 7)],
        landmarks=[("Exchange", quad((18, 14), (44, 14), (40, 32), (22, 30))),
                   ("Authority", quad((18, -14), (44, -14), (38, -32), (20, -30))),
                   ("Wedge", quad((95, -10), (84, -30), (72, -12))),
                   ("Spire", octagon((153, -16), 8, 0.4)),
                   ("Drums", octagon((154, 20), 8.5, 0.0, 16))],
        mono=[(72, -62), (120, -72), (168, -58), (190, 0), (166, 58), (120, 72), (72, 64), (56, 0)],
        stops=[(120, -72), (190, 0), (120, 72), (56, -18)],
        labels=[(hub, "The\nCircus"), ((45, 0), "Station\nsquare"), ((78, 6), "Founders Road")])
    crescent = City(
        wall=[west[0], (44, -84), (122, -78), (170, -88), (206, -52), (196, 6), (210, 56), (168, 88), (96, 74),
              (48, 88), west[1]],
        roads=[([(58, 0), (64, -34), (90, -58), (128, -66), (166, -62), (188, -40), (180, -8), (188, 28), (180, 58),
                 (150, 70), (116, 56), (88, 60), (64, 36)], 7, True),
               ([(64, 36), (92, 24), (118, 2), (132, -30), (128, -66)], 9, False),
               ([(118, 2), (148, 14), (188, 28)], 7, False)],
        lanes=[[(62, -20), (90, -24), (112, -40), (128, -66)], [(90, -24), (90, -58)], [(90, -24), (108, 10)],
               [(60, 16), (84, 4), (90, -24)], [(132, -30), (160, -36), (187, -38)], [(160, -36), (148, 14)],
               [(92, 24), (100, 58)], [(118, 2), (124, 32), (116, 56)], [(124, 32), (160, 44), (184, 46)],
               [(160, 44), (150, 70)], [(14, -12), (30, -54), (64, -34)], [(14, 12), (32, 56), (64, 36)]],
        squares=[((46, 0), 12), ((90, -24), 12), ((124, 32), 9)],
        landmarks=[("Exchange", quad((18, 14), (42, 14), (50, 26), (30, 38))),
                   ("Authority", quad((18, -14), (44, -14), (48, -30), (24, -36))),
                   ("Head office", quad((137, -24), (164, -20), (156, -2), (139, -8))),
                   ("Old works", octagon((150, 56), 8, 0.2, 7))],
        mono=[(64, -34), (90, -58), (128, -66), (132, -30), (118, 2), (92, 24), (64, 36), (58, 0)],
        stops=[(90, -58), (125, -12), (78, 30)],
        labels=[((90, -24), "Market\nsquare"), ((45, 0), "Station\nsquare"), ((112, 16), "The\nCrescent")])
    return [("a", "A: THE OLD BEND", "crooked streets grown over time; three small squares; wandering back lanes", bend),
            ("b", "B: THE CIRCUS", "a round centre with streets fanning out; wedge-shaped blocks; landmarks at the ends of views", circus),
            ("c", "C: THE CRESCENT", "one sweeping curve from north to south-west; lanes around a market square", crescent)]


if __name__ == "__main__":
    OUT.mkdir(parents=True, exist_ok=True)
    for key, title, note, city in concepts():
        city.draw(title, note, OUT / f"concept-{key}.png")
        print(key, len(city.built), "buildings")
