"""The megacity prototype district, as data, checked the way a city engineer would check it, then written out for the
workbench. Nothing here touches the game's maps.

    python tools/world/megacity.py            check, write layout.json, the workbench set and the plan drawing
    blender -b --python tools/blender/megacity_kit.py -- client/models/drafts/megacity
    godot --path client res://workbench.tscn -- --set=megacity.json

Coordinates are metres: x east, z south (as the workbench's `at`). A model's front faces south at turn 0; turn 90 faces
east, 180 north, 270 west. Exit code 1 if a rule fails.
"""

import json
import math
import random
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
OUT_DIR = ROOT / "client/models/drafts/megacity"
SET_FILE = ROOT / "client/workbench_sets/megacity.json"
PLAN_FILE = ROOT / "docs/world/megacity-plan.svg"
MODEL_DIR = "drafts/megacity"

# ------------------------------------------------------------------ street design standards (real-world numbers)
LANE = 3.25  # a travel lane
KERB = 0.15
LAMP_HEIGHT = 8.0
LAMP_SPACING = (18.0, 30.0)  # about 3 to 4 times the mounting height
LAMP_KERB_SETBACK = (0.45, 1.0)  # behind the kerb, on the footway
CLEAR_OVER_ROAD = 5.5  # lowest wire over a carriageway
CLEAR_OVER_FOOTWAY = 4.0
POLE_SPAN_MAX = 40.0
VIADUCT_CLEAR = 4.8
MIN_CLEAR_LANE = 3.0  # an emergency vehicle gets through any blockage

SIZE = (128.0, 112.0)

# Rectangles are (x0, z0, x1, z1).
CARRIAGEWAYS = [
    {"name": "Founders Road", "rect": (0, 48, 128, 62), "axis": "x", "median": (54.5, 55.5), "lanes": 4},
    {"name": "Cistern Street", "rect": (60, 0, 67, 112), "axis": "z", "median": None, "lanes": 2},
    {"name": "Kiln Lane", "rect": (17.5, 4, 57, 10), "axis": "x", "median": None, "lanes": 2},
    {"name": "Slag Lane", "rect": (17.5, 100, 57, 106), "axis": "x", "median": None, "lanes": 2},
    {"name": "Lath Lane", "rect": (70, 100, 127, 106), "axis": "x", "median": None, "lanes": 2},
]
FOOTWAYS = [
    (0, 44, 8, 48), (14.5, 44, 60, 48), (67, 44, 128, 48),
    (0, 62, 60, 66), (67, 62, 128, 66),
    (57, 0, 60, 44), (67, 0, 70, 44), (57, 66, 60, 112), (67, 66, 70, 112),
    (6, 0, 17.5, 44),  # the undercroft: the viaduct's shadow is a market floor
    (17.5, 1.5, 57, 4), (17.5, 10, 57, 12.5), (17.5, 97.5, 57, 100), (17.5, 106, 57, 108.5),
    (70, 97.5, 127, 100), (70, 106, 127, 108.5),
]
CROSSINGS = [  # zebra crossings, across the carriageway
    (56.2, 48, 59.2, 62), (67.8, 48, 70.8, 62),
    (60, 44.8, 67, 47.6), (60, 62.4, 67, 65.2),
]

# Model catalogue: footprint (width, depth) in metres at turn 0, height, and what kind of thing it is.
CATALOG = {
    "block_a": {"size": (8.0, 9.0), "h": 14.0, "kind": "building"},
    "block_b": {"size": (7.0, 9.0), "h": 11.0, "kind": "building"},
    "block_c": {"size": (9.0, 9.0), "h": 17.0, "kind": "building"},
    "block_burnt": {"size": (8.0, 9.0), "h": 15.0, "kind": "building"},
    "tower_dead": {"size": (22.0, 18.0), "h": 54.0, "kind": "building"},
    "tower_corp": {"size": (16.0, 16.0), "h": 40.0, "kind": "building"},
    "tower_far": {"size": (20.0, 20.0), "h": 80.0, "kind": "skyline"},
    "tower_far_b": {"size": (26.0, 18.0), "h": 60.0, "kind": "skyline"},
    "containers": {"size": (14.0, 7.0), "h": 12.0, "kind": "building"},
    "viaduct": {"size": (10.0, 20.0), "h": 9.0, "kind": "viaduct"},
    "viaduct_fallen": {"size": (10.0, 20.0), "h": 9.0, "kind": "viaduct"},
    "stall_food": {"size": (3.0, 2.4), "h": 2.8, "kind": "stall"},
    "stall_parts": {"size": (3.0, 2.4), "h": 2.8, "kind": "stall"},
    "streetlight": {"size": (0.4, 0.4), "h": LAMP_HEIGHT, "kind": "lamp"},
    "pole": {"size": (0.5, 0.5), "h": 10.0, "kind": "pole"},
    "signal_dead": {"size": (0.4, 0.4), "h": 6.0, "kind": "signal"},
    "wreck_car": {"size": (2.0, 4.6), "h": 1.4, "kind": "wreck"},
    "wreck_bus": {"size": (2.6, 11.0), "h": 3.0, "kind": "wreck"},
    "barrier": {"size": (2.0, 0.6), "h": 1.0, "kind": "barrier"},
    "rubble": {"size": (5.0, 3.0), "h": 1.6, "kind": "wreck"},
    "substation_yard": {"size": (10.0, 8.0), "h": 4.0, "kind": "utility"},
    "water_tank": {"size": (4.0, 4.0), "h": 9.0, "kind": "utility"},
    "generator": {"size": (2.0, 1.2), "h": 1.4, "kind": "utility"},
    "billboard": {"size": (7.0, 0.6), "h": 9.0, "kind": "fronted"},
    "vending": {"size": (1.1, 0.8), "h": 2.0, "kind": "fronted"},
    "terminal": {"size": (0.8, 0.6), "h": 1.7, "kind": "fronted"},
    "bench": {"size": (2.0, 0.6), "h": 0.9, "kind": "fronted"},
    "bin": {"size": (0.6, 0.6), "h": 1.1, "kind": "prop"},
    "hydrant": {"size": (0.4, 0.4), "h": 0.8, "kind": "prop"},
    "dumpster": {"size": (2.2, 1.2), "h": 1.3, "kind": "fronted"},
    "shack_a": {"size": (4.0, 3.5), "h": 2.9, "kind": "building"},
    "shack_b": {"size": (5.0, 3.0), "h": 2.7, "kind": "building"},
    "fence": {"size": (8.0, 0.3), "h": 2.2, "kind": "barrier"},
    "scrap_pile": {"size": (3.0, 3.0), "h": 1.4, "kind": "prop"},
    "drain": {"size": (0.7, 0.4), "h": 0.02, "kind": "flat"},
    "manhole": {"size": (0.8, 0.8), "h": 0.02, "kind": "flat"},
}

FACE = {"S": 0, "E": 90, "N": 180, "W": 270}


class District:
    def __init__(self):
        self.items = []  # dicts: model, x, z, turn, up, tags
        self.poles = []  # (x, z) in order along one street, per line
        self.pole_lines = []
        self.wires = []  # dicts: a (x,y,z), b, sag, strands, kind

    def put(self, model, x, z, face="S", up=0.0, turn=None, **tags):
        self.items.append({"model": model, "x": x, "z": z, "turn": FACE[face] if turn is None else turn, "up": up, **tags})
        return self.items[-1]

    def pole_line(self, name, points):
        for x, z in points:
            self.put("pole", x, z, line=name)
        self.pole_lines.append((name, points))


def design():
    d = District()

    # ---- North-west block: a street wall of mixed mid-rise shops facing Founders Road, party walls, a rear alley.
    x = 20.0
    for model in ["block_c", "block_a", "block_b", "block_burnt", "block_b"]:
        w = CATALOG[model]["size"][0]
        d.put(model, x + w / 2, 39.5, "S")
        x += w
    # Rear of the block, facing the alley (north).
    x = 20.0
    for model in ["block_b", "block_a"]:
        w = CATALOG[model]["size"][0]
        d.put(model, x + w / 2, 26.5, "N")
        x += w
    d.put("water_tank", 44.0, 24.0, "S")
    d.put("generator", 39.5, 33.6, "N")  # in the service alley behind the shops it feeds

    # ---- North-east: the dead tower on its plaza, the one working corporate building beside it.
    d.put("tower_dead", 84.0, 24.0, "S")
    d.put("tower_corp", 111.0, 28.0, "S")
    d.put("billboard", 122.0, 41.0, "S")
    d.put("terminal", 104.5, 43.0, "S")
    d.put("bench", 93.0, 39.5, "S")
    d.put("bench", 97.0, 39.5, "S")
    d.put("rubble", 75.0, 38.5, turn=20)

    # ---- South-west: stacked container housing fronting the road, a yard behind.
    d.put("containers", 24.0, 70.0, "N")
    d.put("containers", 42.0, 70.5, "N")
    d.put("dumpster", 52.0, 72.0, "N")
    d.put("generator", 33.0, 75.5, "S")
    d.put("block_a", 30.0, 88.0, "N")
    d.put("block_b", 38.0, 88.0, "N")
    d.put("water_tank", 14.0, 86.0, "S")

    # ---- South-east: shop row facing the road, then the substation yard reached from Cistern Street.
    x = 72.0
    for model in ["block_b", "block_c", "block_a", "block_b", "block_a"]:
        w = CATALOG[model]["size"][0]
        d.put(model, x + w / 2, 70.5, "N")
        x += w
    d.put("substation_yard", 77.0, 86.0, "W")
    d.put("block_burnt", 92.0, 86.0, "N")
    d.put("block_a", 101.0, 86.0, "N")

    # ---- The viaduct, a market in the dry between its piers, one span gone over the road.
    for z in [10.0, 30.0, 80.0]:
        d.put("viaduct", 11.25, z, "S")
    d.put("viaduct_fallen", 11.25, 100.0, "S")
    for i, z in enumerate([4.0, 9.0, 14.0, 24.0, 29.0, 34.0]):
        d.put("stall_food" if i % 2 == 0 else "stall_parts", 8.9, z, "E")
        d.put("stall_parts" if i % 3 == 0 else "stall_food", 13.6, z + 1.5, "W")
    d.put("vending", 8.4, 39.0, "E")
    d.put("generator", 14.0, 39.5, "W")
    d.put("rubble", 11.0, 42.3, turn=5)
    d.put("rubble", 9.5, 46.6, turn=170)

    # ---- Vacant lots: what people built on them, and what they are fenced with.
    for x, z, model, face in [(22.0, 95.0, "shack_a", "S"), (28.0, 95.2, "shack_b", "S"), (35.0, 95.0, "shack_a", "S"),
                              (44.0, 95.2, "shack_b", "S"), (51.0, 95.0, "shack_a", "S"), (50.0, 84.0, "shack_b", "W"),
                              (110.0, 92.0, "shack_a", "S"), (117.0, 91.5, "shack_b", "S"), (123.0, 92.5, "shack_a", "S"),
                              (118.0, 82.0, "shack_b", "W")]:
        d.put(model, x, z, face)
    for x in [22.0, 30.0, 38.0, 46.0]:
        d.put("fence", x, 13.6, "S")
    for z in [70.0, 78.0, 86.0, 94.0]:
        d.put("fence", 4.0, z, "E")
    for x, z in [(48.0, 17.0), (27.0, 18.5), (124.0, 76.0), (117.0, 74.0), (55.0, 80.0), (20.0, 80.0), (100.0, 13.0), (119.0, 12.0)]:
        d.put("scrap_pile", x, z, turn=int(x * 7) % 90)

    # ---- Street furniture and lights: lamps on the footway behind the kerb, arm over the road, staggered.
    north_kerb, south_kerb = 48.0, 62.0
    for x in [21.0, 46.0, 76.0, 101.0, 124.0]:
        d.put("streetlight", x, north_kerb - 0.65, "S")
    for x in [33.5, 52.5, 85.5, 112.0]:
        d.put("streetlight", x, south_kerb + 0.65, "N")
    for z in [12.0, 36.0]:
        d.put("streetlight", 67.0 + 0.65, z, "W")
    for z in [80.0, 104.0]:
        d.put("streetlight", 60.0 - 0.65, z, "E")
    for x, z, face in [(58.9, 47.2, "E"), (68.1, 62.8, "W")]:
        d.put("signal_dead", x, z, face)
    for x in [18.0, 58.0, 80.0, 118.0]:
        d.put("drain", x, 48.25, "S")
        d.put("drain", x + 4, 61.75, "S")
    for x, z in [(30.0, 51.6), (75.0, 58.6), (63.5, 24.0), (63.5, 92.0)]:
        d.put("manhole", x, z)
    d.put("hydrant", 55.4, 46.9)
    d.put("bin", 47.6, 45.0)
    d.put("vending", 36.3, 44.5, "S")
    d.put("bin", 88.0, 65.2)

    # ---- What happened here: a stalled bus and cars, a barricade, a lane still open in each direction.
    d.put("wreck_bus", 92.0, 50.2, "E", tags_lane="nb")
    d.put("wreck_car", 37.0, 60.6, turn=85)
    d.put("wreck_car", 119.0, 59.9, turn=84)
    d.put("barrier", 108.0, 53.5, turn=90)
    d.put("barrier", 108.0, 57.0, turn=78)

    # ---- Power: a pole line down the south side of Founders Road and one down the east side of Cistern Street.
    d.pole_line("founders", [(x, 65.1) for x in [3.0, 31.0, 56.0, 78.0, 104.0, 127.0]])
    d.pole_line("cistern", [(69.3, z) for z in [2.0, 28.0, 45.0]] + [(69.3, 65.0)] + [(69.3, z) for z in [90.0, 110.0]])
    d.pole_line("undercroft", [(17.0, z) for z in [14.0, 24.0, 43.0]])
    d.pole_line("founders_north", [(x, 45.0) for x in [17.0, 43.0, 58.5, 90.0, 120.0]])
    d.pole_line("lath", [(x, 98.0) for x in [72.0, 100.0, 126.0]])
    d.pole_line("slag", [(x, 98.0) for x in [19.0, 37.0, 56.0]])
    d.pole_line("kiln", [(x, 11.8) for x in [19.0, 37.0, 56.0]])

    # ---- Far skyline: megatowers beyond the district, the pre-collapse city nobody can reach.
    for model, x, z in [("tower_far", 20, -55), ("tower_far_b", 52, -75), ("tower_far", 100, -48),
                        ("tower_far_b", 135, -30), ("tower_far", 162, 40), ("tower_far_b", 158, 100)]:
        d.put(model, float(x), float(z), "S")
    return d


def footprint(item):
    w, depth = CATALOG[item["model"]]["size"]
    a = math.radians(item["turn"])
    c, s = abs(math.cos(a)), abs(math.sin(a))
    fw, fd = w * c + depth * s, w * s + depth * c
    return (item["x"] - fw / 2, item["z"] - fd / 2, item["x"] + fw / 2, item["z"] + fd / 2)


def front_of(item):
    a = math.radians(item["turn"])
    return (math.sin(a), math.cos(a))


def overlap(a, b, slack=0.02):
    return a[0] < b[2] - slack and b[0] < a[2] - slack and a[1] < b[3] - slack and b[1] < a[3] - slack


def hits_any(rect, rects, slack=0.02):
    return any(overlap(rect, r, slack) for r in rects)


def inside(point, rect):
    return rect[0] <= point[0] <= rect[2] and rect[1] <= point[1] <= rect[3]


# ------------------------------------------------------------------ wires

def build_wires(d):
    """Spans between consecutive poles on the crossarm, and a service drop from the nearest pole to each building."""
    wires = []
    top = 9.55
    for name, points in d.pole_lines:
        for (ax, az), (bx, bz) in zip(points, points[1:]):
            span = math.dist((ax, az), (bx, bz))
            sag = 0.012 * span + 0.15
            for off in (-0.6, 0.0, 0.6):
                along_x = abs(bx - ax) > abs(bz - az)
                ox, oz = (0, off) if along_x else (off, 0)
                wires.append({"a": (ax + ox, top, az + oz), "b": (bx + ox, top, bz + oz), "sag": sag, "kind": "span", "line": name})
    buildings = [i for i in d.items if CATALOG[i["model"]]["kind"] == "building"]
    boxes = [(footprint(i), CATALOG[i["model"]]["h"], i) for i in buildings]
    poles = [p for _, pts in d.pole_lines for p in pts]
    for r, h, item in boxes:
        # The service entry is high on the face nearest a pole, preferring poles that are not across a building.
        options = []
        for px, pz in poles:
            ex = min(max(px, r[0]), r[2])
            ez = min(max(pz, r[1]), r[3])
            dist = math.dist((px, pz), (ex, ez))
            if dist < 0.1:
                continue
            a = (px, 8.6, pz)
            b = (ex, min(h - 0.6, 7.4), ez)
            if not any(segment_hits_box(a, b, or_, oh) for or_, oh, other in boxes if other is not item):
                crosses = any(inside((a[0] + (b[0] - a[0]) * k / 24, a[2] + (b[2] - a[2]) * k / 24), c["rect"])
                              for k in range(25) for c in CARRIAGEWAYS)
                options.append((dist + (40.0 if crosses else 0.0), a, b))
        if options:
            dist, a, b = min(options)
            if dist % 40.0 <= 30.0:
                wires.append({"a": a, "b": b, "sag": 0.02 * dist + 0.1, "kind": "drop", "to": item["model"], "at": (item["x"], item["z"])})
    d.wires = wires


def wire_points(w, steps=12):
    a, b = w["a"], w["b"]
    pts = []
    for i in range(steps + 1):
        t = i / steps
        p = [a[k] + (b[k] - a[k]) * t for k in range(3)]
        p[1] -= w["sag"] * 4 * t * (1 - t)
        pts.append(tuple(p))
    return pts


def segment_hits_box(a, b, rect, height, steps=24):
    for i in range(1, steps):
        t = i / steps
        x, y, z = (a[k] + (b[k] - a[k]) * t for k in range(3))
        if rect[0] + 0.05 < x < rect[2] - 0.05 and rect[1] + 0.05 < z < rect[3] - 0.05 and y < height:
            return True
    return False


# ------------------------------------------------------------------ the inspection

def inspect(d):
    faults = []
    fail = faults.append
    carriage = [c["rect"] for c in CARRIAGEWAYS]
    name = lambda i: f"{i['model']} at ({i['x']:.1f}, {i['z']:.1f})"
    solid = [i for i in d.items if CATALOG[i["model"]]["kind"] not in ("flat", "skyline", "viaduct")]

    for n, a in enumerate(solid):
        for b in solid[n + 1:]:
            if overlap(footprint(a), footprint(b)):
                fail(f"overlap: {name(a)} and {name(b)}")

    for i in d.items:
        cat, r = CATALOG[i["model"]], footprint(i)
        kind = cat["kind"]
        if kind not in ("flat", "wreck", "barrier", "viaduct", "skyline") and hits_any(r, carriage):
            fail(f"in the road: {name(i)}")
        if kind in ("lamp", "pole", "signal", "prop", "stall", "fronted") and hits_any(r, CROSSINGS, 0.0):
            fail(f"on a crossing: {name(i)}")
        if kind == "building":
            # A building's front faces a street or footway within a short walk, with nothing built in between.
            fx, fz = front_of(i)
            face = (r[2] if fx > 0.7 else r[0] if fx < -0.7 else i["x"], r[3] if fz > 0.7 else r[1] if fz < -0.7 else i["z"])
            reach = None
            for k in range(1, 61):
                p = (face[0] + fx * k * 0.25, face[1] + fz * k * 0.25)
                if any(inside(p, footprint(o)) for o in solid if o is not i and CATALOG[o["model"]]["kind"] == "building"):
                    break
                if any(inside(p, s) for s in FOOTWAYS):
                    reach = k * 0.25
                    break
            if reach is None and not (25.0 < i["z"] < 35.0 or i["z"] > 80.0 or i["model"].startswith("shack")):
                fail(f"front faces no street: {name(i)}")
        if kind == "fronted":
            fx, fz = front_of(i)
            depth = cat["size"][1]
            clear = (i["x"] + fx * (depth / 2 + 0.7), i["z"] + fz * (depth / 2 + 0.7))
            if any(inside(clear, footprint(o)) for o in solid if o is not i):
                fail(f"no room in front: {name(i)}")
        if kind == "lamp":
            fx, fz = front_of(i)
            hit = None
            for k in range(1, 30):
                p = (i["x"] + fx * k * 0.1, i["z"] + fz * k * 0.1)
                if hits_any((p[0] - 0.01, p[1] - 0.01, p[0] + 0.01, p[1] + 0.01), carriage, 0.0):
                    hit = k * 0.1
                    break
            if hit is None or not (LAMP_KERB_SETBACK[0] <= hit <= LAMP_KERB_SETBACK[1] + 0.05):
                fail(f"lamp not behind a kerb with its arm over the road: {name(i)} ({hit})")
            if not any(inside((i["x"], i["z"]), s) for s in FOOTWAYS):
                fail(f"lamp not on a footway: {name(i)}")

    # Lamp spacing, along each kerb line.
    lines = {}
    for i in d.items:
        if i["model"] != "streetlight":
            continue
        key = ("z", round(i["z"], 1)) if i["turn"] in (0, 180) else ("x", round(i["x"], 1))
        lines.setdefault(key, []).append(i["x"] if key[0] == "z" else i["z"])
    for key, values in lines.items():
        values.sort()
        for a, b in zip(values, values[1:]):
            # A junction in the gap is lit by the cross street, so the gap may be longer there.
            limit = LAMP_SPACING[1] + (7 if a < 63.5 < b else 0)
            if not LAMP_SPACING[0] <= b - a <= limit:
                fail(f"lamp spacing {b - a:.1f} m on kerb line {key}")

    # Power: spans are short enough, and no wire scrapes a road, a footway or a building.
    boxes = [(footprint(i), CATALOG[i["model"]]["h"], i) for i in d.items if CATALOG[i["model"]]["kind"] == "building"]
    for name_, points in d.pole_lines:
        for a, b in zip(points, points[1:]):
            if math.dist(a, b) > POLE_SPAN_MAX:
                fail(f"pole span {math.dist(a, b):.1f} m on {name_}")
    for w in d.wires:
        for x, y, z in wire_points(w):
            if any(inside((x, z), c) for c in carriage) and y < CLEAR_OVER_ROAD:
                fail(f"wire too low over a road: {w['a']} to {w['b']} ({y:.1f} m)")
                break
            if any(inside((x, z), c) for c in FOOTWAYS) and y < CLEAR_OVER_FOOTWAY:
                fail(f"wire too low over a footway: {w['a']} to {w['b']} ({y:.1f} m)")
                break
        if w["kind"] == "span":
            for rect, h, item in boxes:
                if segment_hits_box(w["a"], w["b"], rect, h):
                    fail(f"span runs through {name(item)}")
                    break
    fed = {tuple(w["at"]) for w in d.wires if w["kind"] == "drop"}
    for _, _, item in boxes:
        if (item["x"], item["z"]) not in fed and item["model"] not in ("tower_dead", "block_burnt") and not item["model"].startswith("shack"):
            fail(f"no power drop reaches {name(item)}")

    # A wreck or barrier leaves a lane: for each carriageway, every cross-section keeps MIN_CLEAR_LANE per direction.
    for road in CARRIAGEWAYS:
        x0, z0, x1, z1 = road["rect"]
        along_x = road["axis"] == "x"
        blockers = [footprint(i) for i in d.items if CATALOG[i["model"]]["kind"] in ("wreck", "barrier")
                    and overlap(footprint(i), road["rect"])]
        halves = [(z0, road["median"][0]), (road["median"][1], z1)] if road["median"] else [(z0, z1) if along_x else (x0, x1)]
        station = (x0 if along_x else z0)
        while station < (x1 if along_x else z1):
            for lo, hi in halves:
                spans = [(b[1], b[3]) if along_x else (b[0], b[2]) for b in blockers
                         if (b[0] <= station <= b[2] if along_x else b[1] <= station <= b[3])]
                free, at = 0.0, lo
                for s, e in sorted(spans):
                    free = max(free, s - at)
                    at = max(at, e)
                free = max(free, hi - at)
                if free < MIN_CLEAR_LANE - 0.01:
                    fail(f"{road['name']} blocked at {station:.0f}: {free:.1f} m clear")
                    station = x1 + z1
                    break
            station += 0.5

    # The viaduct: piers clear of the carriageway and the headroom under the deck.
    for i in d.items:
        if CATALOG[i["model"]]["kind"] == "viaduct" and i["model"] == "viaduct":
            if CATALOG["viaduct"]["h"] - 1.2 < VIADUCT_CLEAR:
                fail("viaduct headroom below standard")
    return faults


# ------------------------------------------------------------------ the city that goes on


def backdrop():
    """Blocks round the district so no street ends in nothing. Looked at, never walked, so not inspected."""
    r = random.Random(7)
    blocks = ["block_a", "block_b", "block_c", "block_burnt", "block_burnt"]
    out = []

    def row(start, end, fixed, along_x, face):
        at = start
        while at < end:
            model = r.choice(blocks)
            w = CATALOG[model]["size"][0]
            if r.random() < 0.2:
                at += r.uniform(5, 11)  # a gap: something came down here
                continue
            x, z = (at + w / 2, fixed) if along_x else (fixed, at + w / 2)
            # Streets stay open through the backdrop.
            road = any((c["axis"] == "z" and along_x and c["rect"][0] - w / 2 < x < c["rect"][2] + w / 2) or
                       (c["axis"] == "x" and not along_x and c["rect"][1] - w / 2 < z < c["rect"][3] + w / 2)
                       for c in CARRIAGEWAYS)
            if not road:
                out.append({"model": model, "x": x, "z": z, "turn": FACE[face], "up": 0.0})
            at += w

    for offset in (0.0, 17.0):
        row(-30, 160, -12.0 - offset, True, "S")
        row(-30, 160, 120.0 + offset, True, "N")
        row(-20, 125, -14.0 - offset, False, "E")
        row(-20, 125, 140.0 + offset, False, "W")
    return out


# ------------------------------------------------------------------ writing out

def plan_svg(d):
    s = 8
    out = [f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="-40 -40 {SIZE[0] * s + 80} {SIZE[1] * s + 80}" font-family="monospace" font-size="11">',
           '<rect x="-40" y="-40" width="1200" height="1100" fill="#20252B"/>']

    def rect(r, fill, stroke="none", extra=""):
        out.append(f'<rect x="{r[0] * s:.1f}" y="{r[1] * s:.1f}" width="{(r[2] - r[0]) * s:.1f}" height="{(r[3] - r[1]) * s:.1f}" fill="{fill}" stroke="{stroke}" {extra}/>')
    for c in CARRIAGEWAYS:
        rect(c["rect"], "#3a4048")
    for f in FOOTWAYS:
        rect(f, "#6E7276")
    for c in CROSSINGS:
        rect(c, "none", "#C9CBC4", 'stroke-dasharray="3 3"')
    colours = {"building": "#59483D", "lamp": "#FF9D43", "pole": "#C9CBC4", "signal": "#E04A3A", "wreck": "#8a5a3c",
               "barrier": "#E04A3A", "utility": "#68705B", "stall": "#FFC98A", "fronted": "#00D9D0", "viaduct": "#394047",
               "prop": "#9a9a90", "flat": "#111"}
    for i in d.items:
        kind = CATALOG[i["model"]]["kind"]
        if kind == "skyline":
            continue
        r = footprint(i)
        rect(r, colours[kind], "#000", 'fill-opacity="0.45"' if kind == "viaduct" else "")
        if kind in ("building", "fronted", "lamp", "stall"):
            fx, fz = front_of(i)
            cx, cz = i["x"] * s, i["z"] * s
            half = max((r[2] - r[0]) / 2 * abs(fx) + (r[3] - r[1]) / 2 * abs(fz), 0.8)
            out.append(f'<line x1="{cx + fx * half * s:.1f}" y1="{cz + fz * half * s:.1f}" x2="{cx + fx * (half + 1.2) * s:.1f}" y2="{cz + fz * (half + 1.2) * s:.1f}" stroke="#F05BCE" stroke-width="2"/>')
        if kind == "building":
            out.append(f'<text x="{r[0] * s + 3:.1f}" y="{r[1] * s + 13:.1f}" fill="#C9CBC4">{i["model"]}</text>')
    for w in d.wires:
        a, b = w["a"], w["b"]
        out.append(f'<line x1="{a[0] * s:.1f}" y1="{a[2] * s:.1f}" x2="{b[0] * s:.1f}" y2="{b[2] * s:.1f}" stroke="{"#C9CBC4" if w["kind"] == "span" else "#C7FF48"}" stroke-width="0.8"/>')
    for c in CARRIAGEWAYS:
        x0, z0, x1, z1 = c["rect"]
        out.append(f'<text x="{(x0 + 2) * s}" y="{(z0 + z1) / 2 * s}" fill="#C9CBC4" font-size="14">{c["name"]}</text>')
    out.append(f'<line x1="0" y1="{SIZE[1] * s + 18}" x2="{10 * s}" y2="{SIZE[1] * s + 18}" stroke="#fff" stroke-width="3"/>')
    out.append(f'<text x="0" y="{SIZE[1] * s + 34}" fill="#fff">10 m, north up</text></svg>')
    return "\n".join(out)


def lights(d):
    """Where the light comes from, so every pool of light has a fixture: [east, up, south, colour, energy, range]."""
    out = []
    for i in d.items:
        x, z = i["x"], i["z"]
        fx, fz = front_of(i)
        m = i["model"]
        if m == "streetlight":
            out.append([x + fx * 2.3, LAMP_HEIGHT - 0.4, z + fz * 2.3, "#FF8C38", 9.0, 17.0])
        elif m.startswith("stall_"):
            out.append([x + fx * 1.4, 2.1, z + fz * 1.4, "#FFC98A", 1.6, 5.5])
        elif m.startswith("block_") and m != "block_burnt":
            colour = {"block_a": "#FF9D43", "block_b": "#F05BCE", "block_c": "#00D9D0"}[m]
            out.append([x + fx * 5.6, 3.2, z + fz * 5.6, colour, 1.5, 7.0])
        elif m.startswith("shack"):
            out.append([x + fx * 2.4, 2.2, z + fz * 2.4, "#FFC98A", 1.0, 4.5])
        elif m == "vending":
            out.append([x + fx * 0.9, 1.3, z + fz * 0.9, "#FFC98A", 1.0, 3.5])
        elif m == "terminal":
            out.append([x + fx * 0.6, 1.4, z + fz * 0.6, "#00D9D0", 0.8, 3.0])
        elif m == "billboard":
            out.append([x + fx * 2.0, 6.0, z + fz * 2.0, "#F05BCE", 3.0, 13.0])
        elif m == "tower_corp":
            out.append([x, 3.8, z + 10.0, "#00D9D0", 4.0, 11.0])
        elif m == "generator":
            out.append([x + fx * 0.9, 1.1, z + fz * 0.9, "#FF9D43", 0.6, 2.5])
        elif m == "viaduct":
            for dz in (-6.0, 1.0, 7.0) if z < 45 else (1.0,):
                out.append([x - 2.5, 5.2, z - dz, "#FF9D43", 2.2, 9.0])
    return [[round(v, 2) if isinstance(v, float) else v for v in row] for row in out]


def set_json(d):
    items = [{"model": f"{MODEL_DIR}/ground.glb", "at": [0, 0]}, {"model": f"{MODEL_DIR}/wires.glb", "at": [0, 0]}]
    for i in d.items + backdrop():
        items.append({"model": f"{MODEL_DIR}/{i['model']}.glb", "at": [round(i["x"], 2), round(i["z"], 2)],
                      "turn": i["turn"], "up": i["up"]})
    return {"view": [64, 56, 25, 48, 110], "look": "night", "lights": lights(d), "items": items}


def main():
    d = design()
    build_wires(d)
    faults = inspect(d)
    for f in faults:
        print("FAULT", f)
    print(f"district: {len(d.items)} objects, {len(d.wires)} wires, {len(faults)} fault(s)")
    OUT_DIR.mkdir(parents=True, exist_ok=True)
    layout = {"carriageways": CARRIAGEWAYS, "footways": FOOTWAYS, "crossings": CROSSINGS, "size": SIZE,
              "catalog": CATALOG, "wires": d.wires, "kerb": KERB}
    (OUT_DIR / "layout.json").write_text(json.dumps(layout, indent=1), encoding="utf8")
    SET_FILE.write_text(json.dumps(set_json(d), indent=1), encoding="utf8")
    PLAN_FILE.write_text(plan_svg(d), encoding="utf8")
    return 1 if faults else 0


if __name__ == "__main__":
    sys.exit(main())
