"""The City, designed on paper before anything is built: three black-and-white sheets, their tables and the rules they
must pass. Nothing here is read by the game yet.

    python tools/world/city_plan.py      check, draw docs/world/city/*.png and fill the tables in docs/world/city/*.md

Metres: x east, z south, z = 0 is the Line's track (game tile y 46); x = 0 is the west wall (game tile x 896).
Exit code 1 if a rule fails.
"""

import math
import re
import sys
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

OUT = Path(__file__).resolve().parents[2] / "docs/world/city"

# ------------------------------------------------------------------ the ground
EDGE = (0.0, -81.5, 195.5, 81.5)  # the walkable island: walls on every side
TRACK = (-14.0, -1.0, 33.0, 1.0)  # the Line comes in from the west and stops at buffers
PLATFORMS = [(8.0, -5.5, 33.0, -1.0), (8.0, 1.0, 33.0, 5.5)]

# Road centre lines. Each runs between two named junctions; nothing else is a road.
NODES = {
    "NW": (58, -74), "J4": (123, -74), "NE": (188, -74), "J3": (188, 0), "SE": (188, 74), "J5": (123, 74),
    "SW": (58, 74), "J2": (58, 0), "J1": (123, 0),
}
ROADS = [  # from, to, street, width of carriageway, median
    ("NW", "J4", "North Ring", 7, 0), ("J4", "NE", "North Ring", 7, 0), ("NE", "J3", "East Ring", 7, 0),
    ("J3", "SE", "East Ring", 7, 0), ("SE", "J5", "South Ring", 7, 0), ("J5", "SW", "South Ring", 7, 0),
    ("SW", "J2", "West Ring", 7, 0), ("J2", "NW", "West Ring", 7, 0), ("J2", "J1", "Founders Road", 7, 0),
    ("J1", "J3", "Founders Road", 7, 0), ("J4", "J1", "Cistern Street", 9, 2), ("J1", "J5", "Cistern Street", 9, 2),
]
CROSSINGS = {  # zebra: (rect, junction that signals it)
    "J1 west": ((114.8, -3.5, 117.8, 3.5), "J1"), "J1 east": ((128.2, -3.5, 131.2, 3.5), "J1"),
    "J1 north": ((118.5, -7.2, 127.5, -4.2), "J1"), "J1 south": ((118.5, 4.2, 127.5, 7.2), "J1"),
    "J2 north": ((54.5, -7.2, 61.5, -4.2), "J2"), "J2 south": ((54.5, 4.2, 61.5, 7.2), "J2"),
    "J2 east": ((62.0, -3.5, 65.0, 3.5), "J2"),
    "J3 north": ((184.5, -7.2, 191.5, -4.2), "J3"), "J3 south": ((184.5, 4.2, 191.5, 7.2), "J3"),
    "J3 west": ((181.0, -3.5, 184.0, 3.5), "J3"),
    "J4 west": ((114.8, -77.5, 117.8, -70.5), "J4"), "J4 south": ((118.5, -70.2, 127.5, -67.2), "J4"),
    "J5 west": ((114.8, 70.5, 117.8, 77.5), "J5"), "J5 north": ((118.5, 67.2, 127.5, 70.2), "J5"),
}

# ------------------------------------------------------------------ the buildings
# id: (rect, front, name, model, what it is, why it stands here, who is there, shopfronts)
B = {
    "1": ((35.5, -4.5, 42.5, 4.5), "E", "Ticket hall", "new", "Departures board, ticket windows, lost property",
          "At the buffers, where every arrival walks", "warden, porter", []),
    "2": ((14, -30, 44, -12), "S", "Transit Authority", "new", "Permits, pass checks, the Line Company's desk",
          "The City checks you the moment you step off; the pass quest starts here", "clerk, watcher", []),
    "3": ((14, 12, 44, 30), "N", "The Exchange", "new", "Bank counters and the market hall (stock market later)",
          "World plan: the Exchange stands beside the terminus", "teller", ["pawn"]),
    "4": ((14, -62, 44, -44), "S", "Arrivals market", "stalls + canopy", "Food and parts stalls under a tin roof",
          "Cheap food for people waiting on papers", "cook, fixer", ["noodle", "dumpling", "tea"]),
    "5": ((20, 40, 44, 71), "E", "Platform hostel", "mega_b", "Capsule rooms by the night",
          "Faces the west ring: first bed for anyone without a pass", "resident, porter", ["sleep", "laundry"]),
    "6": ((65.5, -38.5, 85.5, -7.5), "S", "Founders tenement", "mega_a", "Homes over shops",
          "The north side gets the evening sun; people live here", "tenant, child", ["grocer", "barber", "cloth"]),
    "7": ((94.5, -38.5, 114.5, -7.5), "S", "Market tower", "mega_h", "Repair shops on every gallery",
          "Corner of the two main streets: the most passing trade", "busker", ["repair", "cells", "radio"]),
    "8": ((66, -61, 84, -47), "N", "Night baths", "new", "Public bathhouse",
          "Tenements have no hot water; opens on the north ring", "resident", []),
    "9": ((96, -61, 112, -47), "N", "Corner stores", "new", "Grocery depot and pet seller",
          "Deliveries arrive by the ring, not by Founders", "shopkeeper", ["pets", "shoes"]),
    "10": ((131.5, -43.5, 151.5, -7.5), "S", "Corporate spire", "mega_c", "Offices that still have money",
           "North-east is upwind of the works: the clean corner", "suit", ["optics"]),
    "11": ((164.5, -43.5, 180.5, -7.5), "S", "Head office", "tower_corp", "The clinic chain's lobby and showroom",
           "Faces Founders for the frontage; guarded", "suit, guard", []),
    "12": ((135, -63, 157, -51), "N", "Patch clinic", "new", "Walk-in clinic and pharmacy",
           "Under the north monorail stop, reachable from every side", "medic", ["clinic", "pharmacy"]),
    "13": ((65.5, 7.5, 85.5, 38.5), "N", "Container stacks", "mega_d", "Freight turned into flats and workshops",
           "Next to the station: goods came off the Line and stayed", "toolman", ["tools", "moss"]),
    "14": ((94.5, 7.5, 114.5, 38.5), "N", "Round hotel", "mega_f", "Hotel over a bar and an arcade",
           "Junction corner, one stop from the station: nightlife", "runner", ["bar", "games"]),
    "15": ((68, 47, 82, 61), "S", "Tailor's yard", "new", "Sewing loft and second-hand books",
           "Quiet back of the block, on the south ring", "tailor", ["books"]),
    "16": ((131.5, 7.5, 151.5, 38.5), "N", "Municipal estate", "mega_e", "Authority housing for works staff",
           "Between the works and the junction", "tenant", []),
    "17": ((160.5, 7.5, 180.5, 38.5), "N", "Old works", "mega_g", "Still-running plant: filters the district's water",
           "South-east is downwind: smoke leaves the city", "worker", []),
    "18": ((132, 46, 144, 56), "S", "Substation", "substation_yard", "The district's power",
           "Fed from the east, away from homes", "nobody (fenced)", []),
    "19": ((151, 46, 159, 54), "S", "Water tank", "water_tank", "Filtered water for the district",
           "Beside the works that fills it", "nobody", []),
    "20": ((166, 46, 178, 60), "S", "Scrap yard", "new", "Buys scrap: Salvage trade",
           "Beside the works, on the ring for carts", "sweeper", []),
}
SHOPS = {"noodle": "Hot Broth", "clinic": "Patch Clinic", "pawn": "Pawn & Loan", "optics": "Second Sight",
         "moss": "Mother Moss", "cells": "Volt Cells", "sleep": "Sleep 40", "bar": "Low Tide", "repair": "We Mend It",
         "games": "Arcade 9", "grocer": "Dry Goods", "barber": "Close Shave", "laundry": "Spin Cycle",
         "cloth": "Second Skin", "books": "Paper Trail", "pharmacy": "Dose", "tools": "Nut & Bolt",
         "dumpling": "Nine Folds", "tea": "Slow Kettle", "radio": "Static", "pets": "Small Friends",
         "shoes": "Sole Trader"}

# ------------------------------------------------------------------ monorail
MONO = [(123, -74), (188, -74), (188, 74), (123, 74)]  # a closed loop, clockwise
MONO_STOPS = {"Junction": (123, 26), "North": (156, -74), "East": (188, 30), "South": (156, 74)}
MONO_SPEED, MONO_DWELL, MONO_TRAINS = 9.0, 15.0, 2

# ------------------------------------------------------------------ traffic
SPEED = 8.0
# Every vehicle belongs to one closed route and drives it for ever: nothing is spawned or removed.
ROUTES = {
    "A outer ring": (["NW", "J2", "SW", "J5", "SE", "J3", "NE", "J4"], 5),
    "B inner ring": (["NW", "J4", "NE", "J3", "SE", "J5", "SW", "J2"], 4),
    "C north loop": (["J2", "J1", "J3", "NE", "J4", "NW"], 3),
    "D south loop": (["J3", "J1", "J2", "SW", "J5", "SE"], 3),
    "E west cross": (["J4", "J1", "J5", "SW", "J2", "NW"], 2),
    "F east cross": (["J5", "J1", "J4", "NE", "J3", "SE"], 2),
    "G bus": (["J2", "J1", "J5", "SE", "J3", "J1", "J4", "NW"], 2),
}
# Signal plans: (phase, seconds). Each phase frees one approach, so turning cars never meet a car or a walker.
AMBER, CLEAR = 3, 2
PLANS = {
    "J1": [("from west", 12), ("from east", 12), ("from north", 10), ("from south", 10), ("walk, all ways", 14)],
    "J2": [("from east", 12), ("from north", 12), ("from south", 12), ("walk, all ways", 12)],
    "J3": [("from west", 12), ("from north", 12), ("from south", 12), ("walk, all ways", 12)],
    "J4": [("from west", 14), ("from east", 14), ("from south", 10), ("walk, all ways", 12)],
    "J5": [("from west", 14), ("from east", 14), ("from north", 10), ("walk, all ways", 12)],
}

FOOTFALL = [  # corner, level, why
    ("Station forecourt / J2", "very busy", "every arrival crosses here into the city"),
    ("J1, both south corners", "busy", "market tower, bar and arcade, the Junction monorail stop"),
    ("Arrivals market", "busy", "queues for papers eat here"),
    ("Founders Road, north footway", "steady", "shops and homes"),
    ("J3", "moderate", "works shift changes, East monorail stop"),
    ("North-east (spire, head office)", "quiet", "private frontage, guards"),
    ("South-east courts (utilities)", "quiet", "nothing to buy but scrap"),
]


def overlap(a, b):
    return a[0] < b[2] - 0.01 and b[0] < a[2] - 0.01 and a[1] < b[3] - 0.01 and b[1] < a[3] - 0.01


def road_rect(road):
    a, b, _, width, _ = road
    (ax, az), (bx, bz) = NODES[a], NODES[b]
    h = width / 2
    return (min(ax, bx) - h, min(az, bz) - h, max(ax, bx) + h, max(az, bz) + h)


def mono_points(step=22.0):
    for i, (ax, az) in enumerate(MONO):
        bx, bz = MONO[(i + 1) % len(MONO)]
        n = int(math.dist((ax, az), (bx, bz)) // step)
        for k in range(1, n):
            yield ax + (bx - ax) * k / n, az + (bz - az) * k / n, (ax == bx)


def pylons():
    """In Cistern's median; on the ring, in the outer kerb strip with an arm over the road."""
    out = []
    for x, z, northsouth in mono_points():
        if northsouth and x == 188:
            x += 4.0
        elif not northsouth:
            z += -4.0 if z < 0 else 4.0
        box = (x - 0.4, z - 0.4, x + 0.4, z + 0.4)
        if any(overlap(box, r) for r, _ in CROSSINGS.values()) or (x == 123 and abs(z) < 9):
            continue
        out.append(box)
    return out


def stairs():
    spots = {"Junction": (130.0, 22, 131.5, 27), "North": (150, -81.5, 156, -80.0), "East": (194.0, 26, 195.5, 32),
             "South": (150, 80.0, 156, 81.5)}
    return list(spots.values())


# ------------------------------------------------------------------ the rules

def walk_grid():
    """Half-metre cells someone can stand on, and the set reachable from the station."""
    x0, z0, x1, z1 = EDGE
    cell = 0.5
    solid = [b[0] for b in B.values()] + pylons() + stairs() + [(TRACK[0], TRACK[1], TRACK[2], TRACK[3])]
    roads = [road_rect(r) for r in ROADS]
    zebra = [r for r, _ in CROSSINGS.values()]

    def free(i, j):
        x, z = x0 + (i + 0.5) * cell, z0 + (j + 0.5) * cell
        inside = lambda r: r[0] <= x <= r[2] and r[1] <= z <= r[3]
        return not any(map(inside, solid)) and (any(map(inside, zebra)) or not any(map(inside, roads)))

    cells = {(i, j) for i in range(int((x1 - x0) / cell)) for j in range(int((z1 - z0) / cell)) if free(i, j)}
    start = (int((46 - x0) / cell), int((0 - z0) / cell))
    seen, todo = {start} & cells, [start]
    while todo:
        i, j = todo.pop()
        for n in ((i + 1, j), (i - 1, j), (i, j + 1), (i, j - 1)):
            if n in cells and n not in seen:
                seen.add(n)
                todo.append(n)
    return cells, seen, cell


def edges(route):
    return list(zip(route, route[1:] + route[:1]))


def turn(a, b, c):
    (ax, az), (bx, bz), (cx, cz) = NODES[a], NODES[b], NODES[c]
    cross = (bx - ax) * (cz - bz) - (bz - az) * (cx - bx)
    return "right" if cross > 0 else "left" if cross < 0 else "straight"


def approach(a, b):
    (ax, az), (bx, bz) = NODES[a], NODES[b]
    if ax != bx:
        return "from west" if ax < bx else "from east"
    return "from north" if az < bz else "from south"


def cycle(j):
    return sum(t for _, t in PLANS[j]) + (AMBER + CLEAR) * (len(PLANS[j]) - 1)


def lap(route):
    """Seconds round: the driving, plus half a red at each signalled junction on average."""
    length = sum(math.dist(NODES[a], NODES[b]) for a, b in edges(route))
    wait = sum(cycle(b) * 0.4 for _, b in edges(route) if b in PLANS)
    return length, length / SPEED + wait


def demand(j, side):
    """Cars arriving at one approach in one signal cycle."""
    return sum(n * cycle(j) / lap(r)[1] for r, n in ROUTES.values() for a, b in edges(r) if b == j and approach(a, b) == side)


def check():
    faults = []
    fail = faults.append
    roads = [road_rect(r) for r in ROADS]
    for r in roads:
        if overlap(r, TRACK) or any(overlap(r, p) for p in PLATFORMS):
            fail(f"a road meets the Line: {r}")
    for p in pylons():
        if overlap(p, TRACK) or any(overlap(p, r) for r, _ in CROSSINGS.values()):
            fail(f"a pylon on the track or a crossing: {p}")
        for road, r in zip(ROADS, roads):
            median = (122.0, -70.5, 124.0, 70.5)
            if overlap(p, r) and not (road[4] and p[0] >= median[0] and p[2] <= median[2]):
                fail(f"a pylon in the road: {p}")
    degree = {n: sum(n in r[:2] for r in ROADS) for n in NODES}
    for n, d in degree.items():
        if d < 2:
            fail(f"a street ends into nothing at {n}")
    keys = list(B)
    for i, a in enumerate(keys):
        r = B[a][0]
        for other in keys[i + 1:]:
            if overlap(r, B[other][0]):
                fail(f"buildings {a} and {other} overlap")
        if any(overlap(r, road) for road in roads) or overlap(r, TRACK) or any(overlap(r, p) for p in PLATFORMS):
            fail(f"building {a} stands on a road, the track or a platform")
    used = [s for b in B.values() for s in b[7]]
    for s in SHOPS:
        if used.count(s) != 1:
            fail(f"shop {s} appears {used.count(s)} times")
    cells, seen, cell = walk_grid()
    if len(seen) != len(cells):
        lost = sorted(cells - seen)[0]
        fail(f"{len(cells) - len(seen)} walkable cells cannot be reached, e.g. x {lost[0] * cell + EDGE[0]} z {lost[1] * cell + EDGE[1]}")
    for key, (r, front, *_) in B.items():
        mx, mz = (r[0] + r[2]) / 2, (r[1] + r[3]) / 2
        door = {"N": (mx, r[1] - 0.75), "S": (mx, r[3] + 0.75), "E": (r[2] + 0.75, mz), "W": (r[0] - 0.75, mz)}[front]
        if (int((door[0] - EDGE[0]) / cell), int((door[1] - EDGE[1]) / cell)) not in seen:
            fail(f"building {key}'s front cannot be walked to")
    joined = {(a, b) for a, b, *_ in ROADS} | {(b, a) for a, b, *_ in ROADS}
    driven = set()
    for name, (route, _) in ROUTES.items():
        for i, (a, b) in enumerate(edges(route)):
            driven.add((a, b))
            if (a, b) not in joined:
                fail(f"route {name}: no road {a} to {b}")
            if route[(i + 2) % len(route)] == a:
                fail(f"route {name} turns back on itself at {b}")
    for e in sorted(joined - driven):
        fail(f"no route drives {e[0]} to {e[1]}")
    for j, plan in PLANS.items():
        for side, seconds in plan[:-1]:
            if demand(j, side) > seconds / 2.2:
                fail(f"{j} {side}: {demand(j, side):.1f} cars a cycle, the green passes {seconds / 2.2:.1f}")
    for name, (x, z) in NODES.items():
        if name in PLANS and not any(j == name for _, j in CROSSINGS.values()):
            fail(f"{name} has signals and no crossing")
    return faults


# ------------------------------------------------------------------ drawing

S = 9  # pixels per metre
LEFT, TOP, RIGHT, BOTTOM = -16, -92, 210, 92


class Sheet:
    def __init__(self, title, legend):
        self.image = Image.new("L", ((RIGHT - LEFT) * S, (BOTTOM - TOP) * S + 170), 255)
        self.d = ImageDraw.Draw(self.image)
        self.text((LEFT + 3, TOP + 3), title, 30, anchor="lm")
        base = (BOTTOM - TOP) * S + 20
        for i, line in enumerate(legend):
            self.d.text((30 + (i // 5) * 640, base + (i % 5) * 28), line, fill=0, font=self.font(20))
        self.line([(160, 88), (180, 88)], 4)
        self.text((170, 85), "20 m", 18)
        self.line([(202, -80), (202, -90)], 3)
        self.line([(200, -86), (202, -90), (204, -86)], 3)
        self.text((202, -77), "N", 22)

    def font(self, size):
        return ImageFont.load_default(size=size)

    def p(self, at):
        return ((at[0] - LEFT) * S, (at[1] - TOP) * S)

    def rect(self, r, fill=None, outline=0, width=2):
        self.d.rectangle([self.p(r[:2]), self.p(r[2:])], fill=fill, outline=outline, width=width)

    def line(self, points, width=2, ink=0):
        self.d.line([self.p(q) for q in points], fill=ink, width=width, joint="curve")

    def dashed(self, a, b, dash=2.0, width=2, ink=0):
        length = math.dist(a, b)
        for k in range(int(length // (dash * 2)) + 1):
            s, e = k * dash * 2 / length, min((k * dash * 2 + dash) / length, 1)
            if s < 1:
                self.line([(a[0] + (b[0] - a[0]) * s, a[1] + (b[1] - a[1]) * s),
                           (a[0] + (b[0] - a[0]) * e, a[1] + (b[1] - a[1]) * e)], width, ink)

    def circle(self, at, r, fill=None, outline=0, width=2):
        x, y = self.p(at)
        self.d.ellipse([x - r * S, y - r * S, x + r * S, y + r * S], fill=fill, outline=outline, width=width)

    def text(self, at, words, size=18, anchor="mm", ink=0, halo=True):
        self.d.text(self.p(at), words, fill=ink, font=self.font(size), anchor=anchor,
                    stroke_width=4 if halo else 0, stroke_fill=255)

    def arrow(self, a, b, width=3):
        self.line([a, b], width)
        ang = math.atan2(b[1] - a[1], b[0] - a[0])
        self.d.polygon([self.p(b)] + [self.p((b[0] - 2 * math.cos(ang + s), b[1] - 2 * math.sin(ang + s)))
                                      for s in (0.45, -0.45)], fill=0)


def base(sheet, ink=0, names=True):
    """Walls, carriageways, crossings, the Line and the monorail: what every sheet shares."""
    x0, z0, x1, z1 = EDGE
    for a, b in [((x0, z0), (x1, z0)), ((x1, z0), (x1, z1)), ((x1, z1), (x0, z1)), ((x0, z1), (x0, 3)), ((x0, -3), (x0, z0))]:
        sheet.line([a, b], 9, ink)
    # carriageways: outlines first, then the insides painted over them so junctions stay open
    for road in ROADS:
        r = road_rect(road)
        sheet.rect((r[0] - 0.25, r[1] - 0.25, r[2] + 0.25, r[3] + 0.25), fill=ink)
    for road in ROADS:
        sheet.rect(road_rect(road), fill=232, outline=232)
    for road in ROADS:
        a, b = NODES[road[0]], NODES[road[1]]
        sheet.dashed(a, b, 1.5, 1, ink)
    sheet.rect((122, -66, 124, -9), fill=255, outline=ink, width=1)
    sheet.rect((122, 9, 124, 66), fill=255, outline=ink, width=1)
    for r, _ in CROSSINGS.values():
        across_x = (r[2] - r[0]) > (r[3] - r[1])
        along = r[0] if across_x else r[1]
        while along < (r[2] if across_x else r[3]) - 0.4:
            stripe = (along, r[1], along + 0.6, r[3]) if across_x else (r[0], along, r[2], along + 0.6)
            sheet.rect(stripe, fill=ink, outline=ink, width=1)
            along += 1.3
    for r in PLATFORMS:
        sheet.rect(r, outline=ink, width=2)
    for z in (-0.7, 0.7):
        sheet.line([(TRACK[0], z), (TRACK[2], z)], 3, ink)
    x = TRACK[0]
    while x < TRACK[2]:
        sheet.line([(x, -1.2), (x, 1.2)], 2, ink)
        x += 1.2
    sheet.line([(TRACK[2], -1.8), (TRACK[2], 1.8)], 7, ink)
    loop = MONO + MONO[:1]
    for a, b in zip(loop, loop[1:]):
        sheet.dashed(a, b, 3.0, 5, ink)
    for p in pylons():
        sheet.rect(p, fill=ink, outline=ink)
    for name, at in MONO_STOPS.items():
        sheet.circle(at, 2.2, fill=255, outline=ink, width=4)
        sheet.text(at, "M", 22, ink=ink, halo=False)
    for r in stairs():
        sheet.rect(r, fill=200, outline=ink)
    if names:
        for at, words in [((90, -74), "NORTH RING"), ((90, 74), "SOUTH RING"), ((90, 0), "FOUNDERS ROAD"),
                          ((155, 0), "FOUNDERS ROAD"), ((123, -40), "CISTERN ST"), ((123, 48), "CISTERN ST"),
                          ((58, -40), "WEST\nRING"), ((188, -40), "EAST\nRING"), ((-8, -4), "THE LINE")]:
            sheet.text(at, words, 20, ink=ink)
        sheet.text((-8, -40), "THE FRINGE\n(land, later:\nno water)", 18, ink=ink)


def footways(sheet):
    for road in ROADS:
        r = road_rect(road)
        ns = NODES[road[0]][0] == NODES[road[1]][0]
        for o in (-4.0, 4.0):
            a = ((r[0] if o < 0 else r[2]) + o, r[1]) if ns else (r[0], (r[1] if o < 0 else r[3]) + o)
            b = (a[0], r[3]) if ns else (r[2], a[1])
            sheet.line([a, b], 1, 120)


def transport_sheet():
    s = Sheet("SHEET 1: roads, rail and walking", [
        "solid grey band = carriageway (one lane each way)", "thin grey line = back of the footway (4 m)",
        "black stripes = signalled zebra: the only way over a road", "ticked twin line = the Line; bar = buffer stop",
        "heavy dashes = monorail loop, overhead; squares = its pylons", "M = monorail stop, grey box = its stair",
        "heavy border = the wall round the walkable city", "J1..J5 = signalled junctions",
        "walkable = everything that is not road, track or building",
    ])
    base(s)
    footways(s)
    for r, *_ in B.values():
        s.rect(r, outline=170, width=1)
    for name, at in NODES.items():
        if name.startswith("J"):
            s.circle(at, 2.6, fill=255, width=3)
            s.text(at, name, 22, halo=False)
    s.text((38, 8), "concourse", 16)
    return s


def building_sheet():
    s = Sheet("SHEET 2: buildings (register in 2-buildings.md)", [
        "number = building in the register", "heavy side = the front, where the door and shopfronts are",
        "dots on a front = one shopfront each", "stalls, lamps and benches keep to the kerb and frontage strips",
        "2.5 m of every footway stays clear",
    ])
    base(s, ink=150, names=False)
    for key, (r, front, name, *rest) in B.items():
        s.rect(r, fill=215, width=3)
        ends = {"N": ((r[0], r[1]), (r[2], r[1])), "S": ((r[0], r[3]), (r[2], r[3])),
                "E": ((r[2], r[1]), (r[2], r[3])), "W": ((r[0], r[1]), (r[0], r[3]))}[front]
        s.line(list(ends), 9)
        mx, mz = (r[0] + r[2]) / 2, (r[1] + r[3]) / 2
        s.text((mx, mz - 2.2), key, 30)
        words = name.split()
        label = name if r[2] - r[0] >= 14 else "\n".join(words)
        s.text((mx, mz + 1.8), label, 17)
        shops = rest[-1]
        for i in range(len(shops)):
            t = (i + 1) / (len(shops) + 1)
            at = tuple(ends[0][k] + (ends[1][k] - ends[0][k]) * t for k in (0, 1))
            s.circle(at, 0.9, fill=255, width=3)
    return s


def lane_point(a, b, t):
    """A point `t` of the way along the right-hand lane from a to b."""
    (ax, az), (bx, bz) = NODES[a], NODES[b]
    length = math.dist((ax, az), (bx, bz))
    dx, dz = (bx - ax) / length, (bz - az) / length
    off = 2.75 if {a, b} in ({"J4", "J1"}, {"J1", "J5"}) else 1.75
    return ax + (bx - ax) * t - dz * off, az + (bz - az) * t + dx * off


def traffic_sheet():
    s = Sheet("SHEET 3: traffic (routes and signals in 3-traffic.md)", [
        "arrow = direction of a lane (traffic keeps right)", "letters = routes that use that lane",
        "every route is a closed loop: no vehicle is created or removed", "J = junction with its signal cycle in seconds",
        "shading = how busy the footway is (darker = busier)",
    ])
    for r, shade in [((42, -8, 54.5, 8), 150), ((114.5, 7.5, 122, 14), 185), ((128, 7.5, 134, 14), 185),
                     ((14, -44, 44, -32), 185), ((65.5, -7.5, 114.5, -3.5), 215), ((180.5, 7.5, 184.5, 20), 215)]:
        s.rect(r, fill=shade, outline=shade)
    base(s, ink=110, names=False)
    for r, *_ in B.values():
        s.rect(r, outline=190, width=1)
    lanes = {}
    for name, (route, _) in ROUTES.items():
        for e in edges(route):
            lanes.setdefault(e, []).append(name[0])
    for (a, b), letters in lanes.items():
        for t in (0.25, 0.7):
            s.arrow(lane_point(a, b, t), lane_point(a, b, t + 6 / math.dist(NODES[a], NODES[b])), 4)
        at = lane_point(a, b, 0.46)
        ns = NODES[a][0] == NODES[b][0]
        side = lane_point(a, b, 0.46)
        centre = [NODES[a][k] + (NODES[b][k] - NODES[a][k]) * 0.46 for k in (0, 1)]
        push = 4.2 if ns else 3.0
        away = [side[k] - centre[k] for k in (0, 1)]
        norm = math.hypot(*away)
        s.text((at[0] + away[0] / norm * push, at[1] + away[1] / norm * push), "".join(letters), 19)
    for j in PLANS:
        s.circle(NODES[j], 3.4, fill=255, width=3)
        s.text(NODES[j], f"{j}\n{cycle(j)}s", 19, halo=False)
    s.text((48, -10), "very busy", 17)
    s.text((29, -38), "busy (market)", 17)
    return s


# ------------------------------------------------------------------ tables

def fill(path, mark, body):
    text = path.read_text(encoding="utf8")
    block = f"<!-- {mark} -->\n{body}\n<!-- /{mark} -->"
    new, n = re.subn(rf"<!-- {mark} -->.*?<!-- /{mark} -->", lambda _: block, text, flags=re.S)
    if n != 1:
        raise SystemExit(f"{path.name} has no place for {mark}")
    path.write_text(new, encoding="utf8", newline="\n")


def table(head, rows):
    return "\n".join(["| " + " | ".join(head) + " |", "|" + "---|" * len(head)]
                     + ["| " + " | ".join(str(c) for c in row) + " |" for row in rows])


def tables():
    fill(OUT / "2-buildings.md", "register", table(
        ["#", "Name (placeholder)", "Model", "What it is", "Why it is there", "Who", "Shopfronts"],
        [[k, b[2], b[3], b[4], b[5], b[6], ", ".join(SHOPS[s] for s in b[7]) or "none"] for k, b in B.items()]))
    routes = []
    for name, (route, n) in ROUTES.items():
        length, seconds = lap(route)
        routes.append([name, " → ".join(route + route[:1]), n, f"{length:.0f} m", f"{seconds:.0f} s"])
    fill(OUT / "3-traffic.md", "routes", table(["Route", "Path", "Vehicles", "Length", "Lap"], routes))
    turns = []
    for j in PLANS:
        ways = {}
        for name, (route, n) in ROUTES.items():
            for i, (a, b) in enumerate(edges(route)):
                if b == j:
                    ways.setdefault((approach(a, b), turn(a, b, route[(i + 2) % len(route)])), []).append(name[0])
        for (side, way), letters in sorted(ways.items()):
            turns.append([j, side, way, "".join(letters)])
    fill(OUT / "3-traffic.md", "turns", table(["Junction", "Car comes", "Turns", "Routes"], turns))
    signals = []
    for j, plan in PLANS.items():
        load = ", ".join(f"{side} {demand(j, side):.1f}/{t / 2.2:.0f}" for side, t in plan[:-1])
        signals.append([j, " → ".join(f"{p} {t}" for p, t in plan), f"{cycle(j)} s", load])
    fill(OUT / "3-traffic.md", "signals", table(["Junction", "Phases in order (green seconds)", "Cycle", "Cars a cycle / capacity"], signals))
    loop = sum(math.dist(a, b) for a, b in zip(MONO, MONO[1:] + MONO[:1]))
    round_trip = loop / MONO_SPEED + MONO_DWELL * len(MONO_STOPS)
    fill(OUT / "3-traffic.md", "monorail",
         f"{loop:.0f} m loop, {len(MONO_STOPS)} stops of {MONO_DWELL:.0f} s, {MONO_SPEED:.0f} m/s: one lap takes "
         f"{round_trip:.0f} s, so with {MONO_TRAINS} trains one calls at each stop every **{round_trip / MONO_TRAINS:.0f} s**.")
    fill(OUT / "3-traffic.md", "footfall", table(["Where", "How busy", "Why"], FOOTFALL))


def main():
    faults = check()
    for f in faults:
        print("FAULT", f)
    OUT.mkdir(parents=True, exist_ok=True)
    for name, sheet in [("1-layout", transport_sheet()), ("2-buildings", building_sheet()), ("3-traffic", traffic_sheet())]:
        sheet.image.save(OUT / f"{name}.png", optimize=True)
    tables()
    print(f"city plan: {len(B)} buildings, {len(SHOPS)} shops, {sum(n for _, n in ROUTES.values())} vehicles, {len(faults)} fault(s)")
    return 1 if faults else 0


if __name__ == "__main__":
    sys.exit(main())
