"""The Axis on paper: its building register and its traffic, over the massing of `city_grand.py`.

    python tools/world/axis_plan.py     check, draw docs/world/city/axis-*.png and fill the tables in axis-*.md

Metres: x east, z south, z = 0 is the Line and the axis of symmetry. Nothing here is read by the game yet.
Exit code 1 if a rule fails.
"""

import math
import re
import sys
import tomllib
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

import city_grand as city
from axis_blockout import EAST, SOUTH, blocked

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "docs/world/city"
ROAD_HALF = 4.5
TRACK = (-70.0, -2.5, 30.0, 2.5)

# ------------------------------------------------------------------ the buildings
# (id, name, areas, what it is, why it stands there, who is there, shopfronts)
# An area is (x0, z0, x1, z1); every solid of the massing has its middle in exactly one entry's areas.
REGISTER = [
    ("G", "The Great Gate", [(-12, -42, 20, 42)], "The arch the Line comes in under, buffers inside it",
     "The first thing you see is how small you are", ["city_commuter"], []),
    ("2N", "Arrivals hall", [(22, -55, 58, -15), (38, -15, 58, 15)], "Departures board, tickets, lost property; its bridge is the checkpoint over the axis",
     "Nobody walks into the City without passing under it", ["city_warden", "city_porter"], []),
    ("2S", "Pass control", [(22, 15, 58, 55)], "Permit queues and the booths that stamp them",
     "The mirror of arrivals: one door to come in, one to be allowed to stay", ["city_watcher"], []),
    ("3N", "Transit Authority", [(14, -202, 58, -128)], "Permits and the Line Company's desk",
     "North is the state's money side; the pass quest starts here", ["city_clerk"], []),
    ("3S", "The Exchange", [(14, 128, 58, 202)], "Bank counters and the market hall",
     "World plan: the Exchange stands by the terminus", ["city_teller"], ["pawn"]),
    ("4N", "Arrivals hostel", [(14, -122, 58, -66)], "Capsule rooms by the night, washers below",
     "First bed for anyone still waiting on papers", ["city_resident"], ["sleep", "laundry"]),
    ("4S", "Bonded depot", [(14, 66, 58, 122)], "The Line's freight, and the public baths on its waste heat",
     "Goods leave the train here and are counted", [], []),
    ("5N", "North ration arcade", [(78, -40, 178, -20)], "Licensed shops in one long low row on the Procession",
     "The only colour on the axis, and it is permitted colour", ["city_cook", "city_fixer"],
     ["noodle", "dumpling", "tea", "grocer", "cloth", "shoes", "optics"]),
    ("5S", "South ration arcade", [(78, 20, 178, 40)], "The same row, mirrored",
     "Two rows so that neither side can say it has nothing", ["city_busker", "city_runner"],
     ["bar", "games", "repair", "cells", "radio", "tools"]),
    ("S1", "Sector 1: tenements", [(82, -148, 182, -60)], "Homes; the courts between the slabs are a street market",
     "Closest to the axis on the north side: the model households", ["city_tenant", "city_child"], ["barber"]),
    ("S2", "Sector 2: container courts", [(82, 60, 182, 148)], "Freight turned into flats and workshops",
     "Next to the bonded depot: what fell off the train stayed", ["city_toolman", "city_tailor"], ["moss", "books"]),
    ("S3", "Sector 3: clinic blocks", [(82, -258, 182, -172)], "Housing over the walk-in clinic and pharmacy",
     "Care is kept far from the axis, where queues are not seen", ["city_medic"], ["clinic", "pharmacy"]),
    ("S4", "Sector 4: the night baths", [(82, 172, 182, 258)], "Works housing, bathhouse and pet sellers",
     "Out of sight of the gate, loud after dark", ["city_sweeper"], ["pets"]),
    ("S5", "Sector 5: corporate", [(198, -150, 298, -80)], "Offices and head offices, the tallest slabs",
     "North and upwind of nothing but the Spire", ["city_suit"], []),
    ("S6", "Sector 6: staff quarters", [(198, 80, 298, 150)], "Housing for the Spire's clerks",
     "The mirror of corporate: the same height, a fraction of the pay", [], []),
    ("S7", "Sector 7: guard barracks", [(198, -258, 298, -172)], "The Authority's police and their yards",
     "Between the Spire and the works, able to reach both", [], []),
    ("S8", "Sector 8: municipal estate", [(198, 172, 298, 258)], "Housing for the works' staff",
     "A short walk to the works that need them", [], []),
    ("SP", "The Spire", [(184, -66, 316, 66)], "The seat of whoever runs the City; sealed",
     "Everything points at it", [], []),
    ("T", "Tribunal", [(322, -34, 360, 34)], "Courts, behind the Spire",
     "You see it only once you have got past the Spire", [], []),
    ("WN", "Filter works", [(317, -260, 362, -55)], "Cooling towers and stacks: water",
     "Far east, downwind of everyone who matters", [], []),
    ("WS", "Power works", [(317, 55, 362, 260)], "Cooling towers and stacks: power",
     "The same silhouette as the water side", [], []),
    ("W", "The wall", [], "42 m of wall and its towers", "Nothing runs off the edge of the map", [], []),
]
SHOPS = {"noodle": "Hot Broth", "clinic": "Patch Clinic", "pawn": "Pawn & Loan", "optics": "Second Sight",
         "moss": "Mother Moss", "cells": "Volt Cells", "sleep": "Sleep 40", "bar": "Low Tide", "repair": "We Mend It",
         "games": "Arcade 9", "grocer": "Dry Goods", "barber": "Close Shave", "laundry": "Spin Cycle",
         "cloth": "Second Skin", "books": "Paper Trail", "pharmacy": "Dose", "tools": "Nut & Bolt",
         "dumpling": "Nine Folds", "tea": "Slow Kettle", "radio": "Static", "pets": "Small Friends",
         "shoes": "Sole Trader"}

# ------------------------------------------------------------------ roads
# Columns: W (ring's west side), A and B (either side of the Spire), E (ring's east side).
# Rows, north and south: 3 = ring, 2 = sector street, 1 = arcade back street, c = the Spire circle.
NODES = {}
for side, h in (("n", -1), ("s", 1)):
    for col, x in (("W", 72), ("A", 189), ("B", 311), ("E", 366)):
        for row, z in (("3", 270), ("2", 160), ("1", 48)):
            NODES[f"{col}{side}{row}"] = (x, h * z)
    del NODES[f"E{side}3"]  # the ring cuts its eastern corners
    NODES[f"A{side}c"], NODES[f"B{side}c"] = (189, h * 25.2), (311, h * 25.2)


def arc(a, b, step=12):
    """The Spire circle from angle a to angle b, degrees, 0 = east, growing northwards."""
    n = max(2, int(abs(b - a) / step))
    return [(city.CORE[0] + 66 * math.cos(math.radians(a + (b - a) * i / n)),
             -66 * math.sin(math.radians(a + (b - a) * i / n))) for i in range(n + 1)]


ROADS = {}  # (from, to) -> polyline; both ways unless it is in ONE_WAY
ONE_WAY = set()


def road(a, b, *via):
    ROADS[(a, b)] = [NODES[a], *via, NODES[b]]


for s, h in (("n", -1), ("s", 1)):
    road(f"W{s}3", f"A{s}3")
    road(f"A{s}3", f"B{s}3")
    road(f"B{s}3", f"E{s}2", (340, h * 270), (366, h * 240))
    road(f"E{s}2", f"E{s}1")
    road(f"W{s}3", f"W{s}2")
    road(f"W{s}2", f"W{s}1")
    road(f"W{s}2", f"A{s}2")
    road(f"A{s}2", f"B{s}2")
    road(f"B{s}2", f"E{s}2")
    road(f"W{s}1", f"A{s}1")
    road(f"B{s}1", f"E{s}1")
    for col in "AB":
        road(f"{col}{s}3", f"{col}{s}2")
        road(f"{col}{s}2", f"{col}{s}1")
        road(f"{col}{s}1", f"{col}{s}c")
road("En1", "Es1")
_west = math.degrees(math.acos((189 - 250) / 66))  # the angle of Anc
_east = 180 - _west
for a, b, t0, t1 in [("Bnc", "Anc", _east, _west), ("Anc", "Asc", _west, 360 - _west),
                     ("Asc", "Bsc", 360 - _west, 360 + _east), ("Bsc", "Bnc", -_east, _east)]:
    ROADS[(a, b)] = [NODES[a], *arc(t0, t1)[1:-1], NODES[b]]
    ONE_WAY.add((a, b))

JOINED = {}
for (a, b), line in ROADS.items():
    JOINED[(a, b)] = line
    if (a, b) not in ONE_WAY:
        JOINED[(b, a)] = line[::-1]


def arms(n):
    return sorted({b for a, b in JOINED if a == n} | {a for a, b in JOINED if b == n})


JUNCTIONS = [n for n in NODES if len(arms(n)) > 2]
# Signalled crossings in the middle of a road, not at a junction: (x, z, heading of the road). Two where the axis meets
# the circle, and one at the west end of each arcade, the way from the Procession into sectors 1 and 2.
MID_CROSSINGS = {"Spire west": (184, 0, math.pi / 2), "Spire east": (316, 0, math.pi / 2),
                 "Arcade north": (82, -48, 0.0), "Arcade south": (82, 48, 0.0)}

# ------------------------------------------------------------------ traffic
SPEED, AMBER, CLEAR, GAP = 8.0, 3, 2, 2.2
GREEN = {3: 12, 4: 10}  # seconds, by the number of arms
WALK = 12


def half(s):
    """The routes of one half; `s` is n or s."""
    def r(text):
        return [w[0] + s + w[1] for w in text.split()]

    if s == "n":
        inner = [r("A2 B2 B1 Bc") + ["Anc", "An1"], r("A2 A1 Ac") + ["Asc", "Bsc", "Bnc", "Bn1", "Bn2"]]
    else:
        inner = [r("A2 A1 Ac") + ["Bsc", "Bs1", "Bs2"], r("A2 B2 B1 Bc") + ["Bnc", "Anc", "Asc", "As1"]]
    name = {"n": "North", "s": "South"}[s]
    return {
        f"{name} loop": (r("W2 W3 A3 B3 E2 B2 B3 A3 A2"), 1),
        f"{name} loop, back": (r("W2 A2 A3 B3 B2 E2 B3 A3 W3"), 1),
        f"{name} court 1": (inner[0], 1),
        f"{name} court 2": (inner[1], 1),
        f"{name} works": (r("B1 E1 E2 B2"), 1),
        f"{name} works, back": (r("B1 B2 E2 E1"), 1),
    }


ROUTES = {
    "Ring": (["An1", "Wn1", "Wn2", "Wn3", "An3", "Bn3", "En2", "En1", "Es1", "Es2", "Bs3", "As3", "Ws3", "Ws2",
              "Ws1", "As1", "Asc", "Bsc", "Bnc", "Anc"], 2),
    "Ring, back": (["An1", "Anc", "Asc", "As1", "Ws1", "Ws2", "Ws3", "As3", "Bs3", "Es2", "Es1", "En1", "En2",
                    "Bn3", "An3", "Wn3", "Wn2", "Wn1"], 2),
    **half("n"), **half("s"),
}

# ------------------------------------------------------------------ the first slice
# The part built as a real place first; the rest stands behind it as skyline. Its west yard ends in fences at 60 m each
# side of the axis, and its streets end in barriers, so its traffic is four closed loops of its own.
SLICE = [(0, -60), (67, -60), (67, -155), (184, -155), (184, 155), (67, 155), (67, 60), (0, 60)]
SLICE_ENTRIES = ["G", "2N", "2S", "5N", "5S", "S1", "S2"]
SLICE_CROSSINGS = {"Arcade north": (82, -48), "Arcade south": (82, 48), "East north": (180, -48), "East south": (180, 48)}
SLICE_ROUTES = {}
for _s, _name in (("n", "North"), ("s", "South")):
    _loop = [f"{c}{_s}{r}" for c, r in (("W", 2), ("A", 2), ("A", 1), ("W", 1))]
    SLICE_ROUTES[f"{_name} slice loop"] = (_loop, 2)
    SLICE_ROUTES[f"{_name} slice loop, back"] = (_loop[::-1], 1)

# ------------------------------------------------------------------ monorail
OUTER = city.RING
STOPS = {"Gate north": (72, -104), "Gate south": (72, 104), "North": (230, -270), "South": (230, 270),
         "Works north": (366, -104), "Works south": (366, 104)}
MONO_SPEED, DWELL, TRAINS = 12.0, 15.0, 4

FOOTFALL = [  # where, level, why
    ("The Procession", "very busy", "every arrival, both arcades, the only straight way east"),
    ("Arrivals hall and pass control", "very busy", "queues"),
    ("Courts of sectors 1 and 2", "busy", "markets and workshops, off the gate monorail stops"),
    ("Exchange and Authority forecourts", "steady", "banking and permits"),
    ("Sectors 3, 4 and 8", "moderate", "homes, clinic, baths"),
    ("Sectors 5 to 7", "quiet", "guarded"),
    ("Spire plaza, Tribunal, works", "almost empty", "there is no reason to be there that is good for you"),
]


def edges(route):
    return list(zip(route, route[1:] + route[:1]))


def length(line):
    return sum(math.dist(a, b) for a, b in zip(line, line[1:]))


def cycle(node):
    if node not in JUNCTIONS:
        return 0
    n = len(arms(node))
    return n * GREEN[n] + WALK + (AMBER + CLEAR) * n


def lap(route):
    total = sum(length(JOINED[e]) for e in edges(route) if e in JOINED)
    return total, total / SPEED + sum(cycle(b) * 0.4 for _, b in edges(route))


def demand(a, node):
    """Cars arriving from `a` at `node` in one cycle of its lights."""
    return sum(n * cycle(node) / lap(r)[1] for r, n in ROUTES.values() for e in edges(r) if e == (a, node))


def zebras():
    """(x, z, heading of the road in radians): one on every arm of a junction, and the two on the axis.

    A circle junction and the one 23 m behind it work as one, so the circle end adds only the crossing of the circle
    away from the axis: the link is crossed at its other end, and the axis has its own crossing."""
    out = []
    for n in JUNCTIONS:
        for other in arms(n):
            if n[-1] == "c" and (other[-1] != "c" or other[0] == n[0]):
                continue
            line = JOINED.get((n, other)) or JOINED[(other, n)][::-1]
            (ax, az), (bx, bz) = line[0], line[1]
            way = math.atan2(bz - az, bx - ax)
            far = 17 if n[-1] == "c" else 9  # clear of the link's mouth
            out.append((ax + math.cos(way) * far, az + math.sin(way) * far, way))
    out += MID_CROSSINGS.values()
    return out


def inside(poly, x, z):
    hit = False
    for (ax, az), (bx, bz) in zip(poly, poly[1:] + poly[:1]):
        if (az > z) != (bz > z) and x < ax + (z - az) / (bz - az) * (bx - ax):
            hit = not hit
    return hit


def walk_grid(boundary=city.WALL):
    """Square metres one can stand on inside the wall, and those reached from the arrivals end of the Procession."""
    solid = {(x - EAST, z - SOUTH) for x0, z, x1, _ in blocked() for x in range(x0, x1)}
    tar = set()
    for line in ROADS.values():
        for (ax, az), (bx, bz) in zip(line, line[1:]):
            d = math.dist((ax, az), (bx, bz))
            for i in range(int(d * 2) + 1):
                px, pz = ax + (bx - ax) * i / (d * 2), az + (bz - az) * i / (d * 2)
                for x in range(math.floor(px - ROAD_HALF), math.ceil(px + ROAD_HALF)):
                    for z in range(math.floor(pz - ROAD_HALF), math.ceil(pz + ROAD_HALF)):
                        if math.hypot(x + 0.5 - px, z + 0.5 - pz) <= ROAD_HALF:
                            tar.add((x, z))
    for cx, cz, way in zebras():
        c, s = math.cos(way), math.sin(way)
        for x in range(int(cx) - 9, int(cx) + 10):
            for z in range(int(cz) - 9, int(cz) + 10):
                dx, dz = x + 0.5 - cx, z + 0.5 - cz
                if abs(dx * c + dz * s) <= 2 and abs(dz * c - dx * s) <= ROAD_HALF + 1:
                    tar.discard((x, z))
    track = {(x, z) for x in range(0, int(TRACK[2])) for z in range(-3, 3)}
    free = {(x, z) for x in range(0, 384) for z in range(-300, 300) if inside(boundary, x + 0.5, z + 0.5)}
    free -= solid | tar | track
    start = (60, 0)
    seen, todo = {start} & free, [start]
    while todo:
        x, z = todo.pop()
        for n in ((x + 1, z), (x - 1, z), (x, z + 1), (x, z - 1)):
            if n in free and n not in seen:
                seen.add(n)
                todo.append(n)
    return free, seen


def middle(poly):
    return sum(p[0] for p in poly) / len(poly), sum(p[1] for p in poly) / len(poly)


def check_slice(fail):
    entries = {e[0]: e for e in REGISTER}
    _, seen = walk_grid(SLICE)
    for code in SLICE_ENTRIES:
        for x0, z0, x1, z1 in entries[code][2]:
            if not any(x0 - 3 <= x <= x1 + 3 and z0 - 3 <= z <= z1 + 3 for x, z in seen):
                fail(f"slice: {code} cannot be walked to")
    for name, (x, z) in SLICE_CROSSINGS.items():
        if not any(math.dist((x, z), (cx, cz)) < 1 for cx, cz, _ in zebras()):
            fail(f"slice crossing {name} is not in the plan")
    for name, (route, _) in SLICE_ROUTES.items():
        for i, (a, b) in enumerate(edges(route)):
            if (a, b) not in JOINED:
                fail(f"{name}: no road {a} to {b}")
            if route[(i + 2) % len(route)] == a:
                fail(f"{name} turns back on itself at {b}")


def slice_sheet():
    image, d = sheet("THE AXIS 4: the first slice (axis-4-slice.md)",
                     ["heavy line = what can be walked; grey wash = skyline, seen and not reached",
                      "arrows = the four traffic loops; striped = crossing; codes = register entries"])
    base(d, 150, 215)
    wash = Image.new("L", image.size, 0)
    w = ImageDraw.Draw(wash)
    w.rectangle([p((LEFT, TOP + 20)), p((RIGHT, BOTTOM))], fill=170)
    w.polygon([p(q) for q in SLICE], fill=0)
    image.paste(255, mask=wash)
    d.line([p(q) for q in SLICE + SLICE[:1]], fill=0, width=8, joint="curve")
    for route, _ in SLICE_ROUTES.values():
        for a, b in edges(route):
            line = JOINED[(a, b)]
            (ax, az), (bx, bz) = line[0], line[-1]
            d_ = math.dist((ax, az), (bx, bz))
            ux, uz = (bx - ax) / d_, (bz - az) / d_
            for f in (0.35, 0.7):
                x, z = ax + (bx - ax) * f - uz * 2.2, az + (bz - az) * f + ux * 2.2  # keep right
                d.polygon([p((x + ux * 4, z + uz * 4)), p((x - uz * 2, z + ux * 2)), p((x + uz * 2, z - ux * 2))], fill=0)
    for code in SLICE_ENTRIES:
        x0, z0, x1, z1 = next(e for e in REGISTER if e[0] == code)[2][0]
        text(d, (6, -30) if code == "G" else ((x0 + x1) / 2, (z0 + z1) / 2), code, 34)
    text(d, (130, 0), "THE PROCESSION")
    return image


def check():
    faults = []
    fail = faults.append
    # the register covers the massing, and nothing twice
    used_entries = set()
    for poly, _, _, kind in city.SOLIDS:
        if kind in ("wall", "deck", "mast") or (kind == "tower" and (middle(poly)[0] < 70 or middle(poly)[0] > 370 or abs(middle(poly)[1]) > 280)):
            continue  # the wall and its towers, the walkways between slabs, the floodlights
        x, z = middle(poly)
        owners = [e[0] for e in REGISTER if any(a[0] <= x <= a[2] and a[1] <= z <= a[3] for a in e[2])]
        if len(owners) != 1:
            fail(f"a {kind} at {x:.0f},{z:.0f} is in {len(owners)} register entries {owners}")
        used_entries.update(owners)
    for e in REGISTER:
        if e[2] and e[0] not in used_entries:
            fail(f"register entry {e[0]} has nothing built in it")
    shops = [s for e in REGISTER for s in e[6]]
    for s in SHOPS:
        if shops.count(s) != 1:
            fail(f"shop {s} appears {shops.count(s)} times")
    people = tomllib.loads((ROOT / "content/data/npcs/city.toml").read_text(encoding="utf8"))["npc"]
    placed = {p for e in REGISTER for p in e[5]}
    for p in sorted(set(people) ^ placed):
        fail(f"person {p} is {'in no building' if p in people else 'not in the content'}")
    # roads
    for name, line in ROADS.items():
        for (ax, az), (bx, bz) in zip(line, line[1:]):
            n = int(math.dist((ax, az), (bx, bz))) + 1
            points = [(ax + (bx - ax) * i / n, az + (bz - az) * i / n) for i in range(n + 1)]
            if any(TRACK[0] - ROAD_HALF <= x <= TRACK[2] + ROAD_HALF and abs(z) <= TRACK[3] + ROAD_HALF for x, z in points):
                fail(f"road {name} meets the Line")
            if name != ("En1", "Es1") and "c" not in name[0][-1] + name[1][-1] and any(x < 189 - ROAD_HALF and abs(z) < 14 for x, z in points):
                fail(f"road {name} crosses the Procession")
            for poly, base, _, kind in city.SOLIDS:
                if base < 5 and any(inside(poly, x, z) for x, z in points):
                    fail(f"road {name} runs through a {kind} at {middle(poly)}")
                    break
    for n in NODES:
        if len(arms(n)) < 2:
            fail(f"a street ends into nothing at {n}")
    driven = set()
    for name, (route, _) in ROUTES.items():
        for i, (a, b) in enumerate(edges(route)):
            driven.add((a, b))
            if (a, b) not in JOINED:
                fail(f"route {name}: no road {a} to {b}")
            if route[(i + 2) % len(route)] == a:
                fail(f"route {name} turns back on itself at {b}")
    for e in sorted(set(JOINED) - driven):
        fail(f"no route drives {e[0]} to {e[1]}")
    for node in JUNCTIONS:
        for a in arms(node):
            if (a, node) in JOINED and demand(a, node) > GREEN[len(arms(node))] / GAP:
                fail(f"{node} from {a}: {demand(a, node):.1f} cars a cycle, the green passes {GREEN[len(arms(node))] / GAP:.1f}")
    # walking
    free, seen = walk_grid()
    for e in REGISTER:
        for x0, z0, x1, z1 in e[2]:
            if not any(x0 - 3 <= x <= x1 + 3 and z0 - 3 <= z <= z1 + 3 for x, z in seen):
                fail(f"register entry {e[0]} cannot be walked to")
    lost = len(free - seen)
    if lost > len(free) // 100:
        fail(f"{lost} of {len(free)} walkable square metres cannot be reached")
    check_slice(fail)
    return faults, lost


# ------------------------------------------------------------------ drawing

S, LEFT, TOP, RIGHT, BOTTOM = 4, -60, -336, 404, 320


def sheet(title, legend):
    image = Image.new("L", ((RIGHT - LEFT) * S, (BOTTOM - TOP) * S + 40 + 30 * len(legend)), 255)
    d = ImageDraw.Draw(image)
    d.text((24, 20), title, fill=0, font=ImageFont.load_default(size=34))
    for i, words in enumerate(legend):
        d.text((24, (BOTTOM - TOP) * S + 20 + 30 * i), words, fill=0, font=ImageFont.load_default(size=22))
    return image, d


def p(at):
    return ((at[0] - LEFT) * S, (at[1] - TOP) * S)


def text(d, at, words, size=22):
    d.text(p(at), words, fill=0, font=ImageFont.load_default(size=size), anchor="mm", stroke_width=4, stroke_fill=255,
           align="center")


def base(d, building, road_ink):
    for line in ROADS.values():
        d.line([p(q) for q in line], fill=road_ink, width=int(ROAD_HALF * 2 * S), joint="curve")
    for cx, cz, way in zebras():
        for k in range(-3, 4, 2):
            across = (-math.sin(way) * k, math.cos(way) * k)
            d.line([p((cx + across[0] - math.cos(way) * 2, cz + across[1] - math.sin(way) * 2)),
                    p((cx + across[0] + math.cos(way) * 2, cz + across[1] + math.sin(way) * 2))], fill=0, width=S)
    for poly, b, _, kind in city.SOLIDS + city.SHANTY:
        if kind != "deck" and b == 0:
            d.polygon([p(q) for q in poly], fill=building + 40 if kind == "shanty" else building, outline=90)
    d.line([p((-60, 0)), p((30, 0))], fill=0, width=10)


def building_sheet():
    image, d = sheet("THE AXIS 2: buildings (register in axis-2-buildings.md)",
                     ["code = register entry; N and S, or odd and even sectors, mirror each other in shape, not in use",
                      "dots = shopfronts; small grey blocks = what people built in the courts"])
    base(d, 195, 232)
    for code, _, areas, *_, shops in REGISTER:
        if not areas:
            continue
        x0, z0, x1, z1 = areas[0]
        if code == "G":
            text(d, (6, -30), code, 30)
            continue
        text(d, ((x0 + x1) / 2, (z0 + z1) / 2), code, 34)
        for i in range(len(shops)):
            x = x0 + (x1 - x0) * (i + 1) / (len(shops) + 1)
            z = z1 - 4 if z0 < 0 else z0 + 4
            d.ellipse([p((x - 2, z - 2)), p((x + 2, z + 2))], fill=255, outline=0, width=3)
    text(d, (130, 0), "THE PROCESSION (on foot)")
    text(d, (30, -250), "W: wall")
    return image


def traffic_sheet():
    image, d = sheet("THE AXIS 3: traffic (routes and signals in axis-3-traffic.md)",
                     ["grey band = road, one lane each way; the circle round the Spire is one way (arrows)",
                      "black disc = signalled junction; striped = signalled crossing, the only way over a road",
                      "dashes = monorail, overhead; M = stop", "the Procession, the gate and the Line meet no road"])
    base(d, 150, 215)
    for name in ONE_WAY:
        line = ROADS[name]
        i = len(line) // 2
        a, b = line[i - 1], line[i]
        way = math.atan2(b[1] - a[1], b[0] - a[0])
        d.polygon([p((b[0] + 6 * math.cos(way + t), b[1] + 6 * math.sin(way + t))) for t in (0, 2.5, -2.5)], fill=0)
    for n in JUNCTIONS:
        x, z = NODES[n]
        d.ellipse([p((x - 4, z - 4)), p((x + 4, z + 4))], fill=0)
        text(d, (x + 13, z - 9 if z < 0 else z + 9), n, 18)
    for a, b in zip(OUTER, OUTER[1:]):
        n = int(math.dist(a, b) / 9)
        for i in range(n):
            d.line([p((a[0] + (b[0] - a[0]) * (i + t) / n, a[1] + (b[1] - a[1]) * (i + t) / n)) for t in (0, 0.5)],
                   fill=0, width=5)
    for x, z in STOPS.values():
        d.ellipse([p((x - 7, z - 7)), p((x + 7, z + 7))], fill=255, outline=0, width=4)
        text(d, (x, z), "M")
    text(d, (130, 0), "THE PROCESSION (on foot)")
    return image


# ------------------------------------------------------------------ tables

def table(head, rows):
    return "\n".join(["| " + " | ".join(head) + " |", "|" + "---|" * len(head)]
                     + ["| " + " | ".join(str(c) for c in row) + " |" for row in rows])


def fill(path, mark, body):
    old = path.read_text(encoding="utf8")
    block = f"<!-- {mark} -->\n{body}\n<!-- /{mark} -->"
    new, n = re.subn(rf"<!-- {mark} -->.*?<!-- /{mark} -->", lambda _: block, old, flags=re.S)
    if n != 1:
        raise SystemExit(f"{path.name} has no place for {mark}")
    path.write_text(new, encoding="utf8", newline="\n")


def slice_tables():
    path = OUT / "axis-4-slice.md"
    people = tomllib.loads((ROOT / "content/data/npcs/city.toml").read_text(encoding="utf8"))["npc"]
    held = [e for e in REGISTER if e[0] in SLICE_ENTRIES]
    who = {w for e in held for w in e[5]}
    shops = {s for e in held for s in e[6]}
    fill(path, "in", table(["Code", "Name (placeholder)", "What it is"], [[e[0], e[1], e[3]] for e in held]))
    fill(path, "out", table(["Left outside", "Which"], [
        [f"People ({len(set(people) - who)} of {len(people)})",
         ", ".join(people[w]["name"] for e in REGISTER for w in e[5] if w not in who)],
        [f"Shop signs ({len(SHOPS) - len(shops)} of {len(SHOPS)})",
         ", ".join(SHOPS[s] for e in REGISTER for s in e[6] if s not in shops)]]))
    fill(path, "loops", table(["Loop", "Path", "Vehicles", "Length"],
                              [[n, " → ".join(r + r[:1]), c, f"{sum(length(JOINED[e]) for e in edges(r)):.0f} m"]
                               for n, (r, c) in SLICE_ROUTES.items()]))


def tables():
    buildings, traffic = OUT / "axis-2-buildings.md", OUT / "axis-3-traffic.md"
    people = tomllib.loads((ROOT / "content/data/npcs/city.toml").read_text(encoding="utf8"))["npc"]
    fill(buildings, "register", table(
        ["Code", "Name (placeholder)", "What it is", "Why it is there", "Who", "Shopfronts"],
        [[c, n, what, why, ", ".join(people[w]["name"] for w in who) or "none", ", ".join(SHOPS[s] for s in shops) or "none"]
         for c, n, _, what, why, who, shops in REGISTER]))
    fill(traffic, "routes", table(["Route", "Path", "Vehicles", "Length", "Lap"],
                                  [[name, " → ".join(r + r[:1]), n, f"{lap(r)[0]:.0f} m", f"{lap(r)[1]:.0f} s"]
                                   for name, (r, n) in ROUTES.items()]))
    signals = []
    for count in (3, 4):
        here = [j for j in JUNCTIONS if len(arms(j)) == count]
        if here:
            worst = max(demand(a, j) for j in here for a in arms(j) if (a, j) in JOINED)
            signals.append([f"{count} arms", ", ".join(here), f"{count} × {GREEN[count]} s, then walk {WALK} s",
                            f"{cycle(here[0])} s", f"{worst:.1f} of {GREEN[count] / GAP:.1f}"])
    fill(traffic, "signals", table(["Junction", "Which", "Greens, one approach at a time", "Cycle",
                                    "Busiest approach, cars a cycle"], signals))
    total = length(OUTER)
    round_trip = total / MONO_SPEED + DWELL * len(STOPS)
    fill(traffic, "monorail",
         f"{total:.0f} m loop over the ring, {len(STOPS)} stops ({', '.join(STOPS)}) of {DWELL:.0f} s, {MONO_SPEED:.0f} m/s: "
         f"one lap takes {round_trip:.0f} s, so with {TRAINS} trains one calls at each stop every **{round_trip / TRAINS:.0f} s**.")
    fill(traffic, "footfall", table(["Where", "How busy", "Why"], FOOTFALL))


def main():
    faults, lost = check()
    for f in faults:
        print("FAULT", f)
    for name, image in [("axis-2-buildings", building_sheet()), ("axis-3-traffic", traffic_sheet()),
                        ("axis-4-slice", slice_sheet())]:
        image.save(OUT / f"{name}.png", optimize=True)
    tables()
    slice_tables()
    print(f"axis plan: {len(REGISTER)} entries, {len(SHOPS)} shops, {len(JUNCTIONS)} junctions, "
          f"{sum(n for _, n in ROUTES.values())} vehicles, {lost} m2 out of reach, {len(faults)} fault(s)")
    return 1 if faults else 0


if __name__ == "__main__":
    sys.exit(main())
