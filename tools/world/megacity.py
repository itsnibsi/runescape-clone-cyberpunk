"""The megacity prototype district, as data, checked the way a city engineer would check it, then written out for the
workbench. The game has the Axis instead (`axis_game.py`).

    python tools/world/megacity.py            check, write layout.json, the workbench set and the plan drawing
    blender -b --python tools/blender/megacity_kit.py -- client/models/city
    godot --path client res://workbench.tscn -- --set=megacity.json

Coordinates are metres: x east, z south (as the workbench's `at`). A model's front faces south at turn 0; turn 90 faces
east, 180 north, 270 west. Exit code 1 if a rule fails.
"""

import json
import math
import random
import sys
from pathlib import Path

sys.dont_write_bytecode = True

ROOT = Path(__file__).resolve().parents[2]
OUT_DIR = ROOT / "client/models/city"
SET_FILE = ROOT / "client/workbench_sets/megacity.json"
PLAN_FILE = ROOT / "docs/world/megacity-plan.svg"
MODEL_DIR = "city"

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

SIZE = (128.0, 112.0)  # the laid-out core, which the rules below inspect
# What can be walked: the core and the blocks round it, out to the four gates the main roads end in.
BOUNDS = (0, -32, 176, 144)  # x0, z0, x1, z1
GATE_DEPTH = 8.0
HIGHWAY_UNDERSIDE = 11.8

# Rectangles are (x0, z0, x1, z1).
CARRIAGEWAYS = [
    {"name": "Founders Road", "rect": (0, 48, 128, 62), "axis": "x", "median": (54.5, 55.5), "lanes": 4},
    {"name": "Cistern Street", "rect": (60, 0, 67, 112), "axis": "z", "median": None, "lanes": 2},
    {"name": "Kiln Lane", "rect": (17.5, 4, 60, 10), "axis": "x", "median": None, "lanes": 2},
    {"name": "Slag Lane", "rect": (17.5, 100, 60, 106), "axis": "x", "median": None, "lanes": 2},
    {"name": "Lath Lane", "rect": (67, 100, 127, 106), "axis": "x", "median": None, "lanes": 2},
]
FOOTWAYS = [
    (0, 44, 8, 48), (14.5, 44, 60, 48), (67, 44, 128, 48),
    (0, 62, 60, 66), (67, 62, 128, 66),
    (57, 0, 60, 4), (57, 10, 60, 44), (67, 0, 70, 44), (57, 66, 60, 100), (57, 106, 60, 112),
    (67, 66, 70, 100), (67, 106, 70, 112),
    (6, 0, 17.5, 44),  # the undercroft: the viaduct's shadow is a market floor
    (17.5, 1.5, 57, 4), (17.5, 10, 57, 12.5), (17.5, 97.5, 57, 100), (17.5, 106, 57, 108.5),
    (70, 97.5, 127, 100), (70, 106, 127, 108.5),
]
CROSSINGS = [  # zebra crossings, across the carriageway
    (56.2, 48, 59.2, 62), (67.8, 48, 70.8, 62),
    (60, 44.8, 67, 47.6), (60, 62.4, 67, 65.2),
]

# The two main roads run on past the laid-out core to the gates: painted and walked by the traffic, not inspected.
BEYOND = {
    "roads": [(128, 48, 176, 62), (60, -32, 67, 0), (60, 112, 67, 144)],
    "footways": [(128, 44, 176, 48), (128, 62, 176, 66), (57, -32, 60, 0), (67, -32, 70, 0), (57, 112, 60, 144),
                 (67, 112, 70, 144)],
}

# Model catalogue: footprint (width, depth) in metres at turn 0, height, and what kind of thing it is.
CATALOG = {
    # megablocks: a podium of shops and homes with towers stacked on it
    "mega_a": {"size": (19.5, 31.0), "h": 84.0, "kind": "building"},
    "mega_b": {"size": (20.0, 31.0), "h": 62.0, "kind": "building"},
    "mega_c": {"size": (20.0, 36.0), "h": 98.0, "kind": "building"},
    "mega_d": {"size": (20.0, 31.0), "h": 46.0, "kind": "building"},
    "mega_e": {"size": (19.5, 31.0), "h": 40.0, "kind": "building"},
    "mega_f": {"size": (20.0, 31.0), "h": 54.0, "kind": "building"},
    "mega_g": {"size": (20.0, 31.0), "h": 50.0, "kind": "building"},
    "mega_h": {"size": (20.0, 31.0), "h": 58.0, "kind": "building"},
    "tower_dead": {"size": (22.0, 36.0), "h": 115.0, "kind": "building"},
    "tower_corp": {"size": (16.0, 36.0), "h": 150.0, "kind": "building"},
    "gate_road": {"size": (14.6, 8.0), "h": 22.0, "kind": "gate"},
    "gate_street": {"size": (8.6, 8.0), "h": 12.0, "kind": "gate"},
    "tower_far": {"size": (30.0, 30.0), "h": 190.0, "kind": "skyline"},
    "tower_far_b": {"size": (40.0, 26.0), "h": 140.0, "kind": "skyline"},
    "tower_far_c": {"size": (34.0, 34.0), "h": 280.0, "kind": "skyline"},
    # the layers above the street
    "holo_koi": {"size": (12.0, 4.0), "h": 5.0, "kind": "skyline"},  # nothing to walk into
    "holo_ring": {"size": (8.0, 8.0), "h": 8.0, "kind": "skyline"},
    "monorail": {"size": (6.0, 26.0), "h": 20.0, "kind": "elevated"},
    "station": {"size": (6.0, 26.0), "h": 23.0, "kind": "elevated"},
    "highway": {"size": (24.0, 11.0), "h": 14.0, "kind": "elevated"},
    "highway_broken": {"size": (24.0, 11.0), "h": 14.0, "kind": "elevated"},
    "bridge_short": {"size": (13.6, 4.0), "h": 4.0, "kind": "elevated"},
    "bridge_long": {"size": (22.6, 4.0), "h": 4.0, "kind": "elevated"},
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

    # ---- North: street walls of megablocks on Founders Road, no gaps wider than an alley.
    d.put("mega_a", 27.25, 28.5, "S")
    d.put("mega_h", 47.0, 28.5, "S")
    d.put("mega_c", 80.0, 26.0, "S")
    d.put("tower_dead", 101.25, 26.0, "S")
    d.put("tower_corp", 120.75, 26.0, "S")
    d.put("terminal", 105.0, 44.7, "S")
    d.put("bench", 93.0, 44.7, "S")
    d.put("bench", 97.0, 44.7, "S")

    # ---- South: lower, so the evening side of the street is not a closed well.
    d.put("mega_e", 27.25, 81.5, "N")
    d.put("mega_d", 47.0, 81.5, "N")
    d.put("mega_f", 80.0, 81.5, "N")
    d.put("substation_yard", 96.0, 70.2, "N")
    d.put("water_tank", 96.0, 86.0, "S")
    d.put("generator", 93.0, 77.0, "S")
    d.put("dumpster", 99.5, 77.0, "N")
    d.put("mega_g", 112.0, 81.5, "N")
    d.put("holo_koi", 48.0, 47.0, "S", up=19.0)  # light in the air over the junction
    d.put("holo_ring", 39.0, 68.0, "S", up=27.0)

    # ---- Where the roads leave: a tunnel house over each, so traffic goes somewhere and comes from somewhere.
    x0, z0, x1, z1 = BOUNDS
    d.put("gate_road", x0 + GATE_DEPTH / 2, 55.0, "E")
    d.put("gate_road", x1 - GATE_DEPTH / 2, 55.0, "W")
    d.put("gate_street", 63.5, z0 + GATE_DEPTH / 2, "S")
    d.put("gate_street", 63.5, z1 - GATE_DEPTH / 2, "N")

    # The footways end at a cordon, so nobody walks into the edge of the map.
    for z in (45.0, 47.0, 63.0, 65.0):
        d.put("barrier", x1 - 0.4, z, "W")
    for x in (58.5, 68.5):
        d.put("barrier", x, z0 + 0.4, "S")
        d.put("barrier", x, z1 - 0.4, "N")

    # ---- Above the street: the expressway over Founders Road, from gate to gate, and bridges between the blocks.
    for k in range(1, 8):
        d.put("highway", -7.0 + k * 24.0, 55.0, "S")
    # The Line's city service: a beam over Cistern Street, pylons on the west footway, a station south of the junction.
    for k in range(-9, 12):
        d.put("monorail", 63.5, 14.0 + k * 26.0, "S")
    d.put("station", 63.5, 79.0, "S")
    d.put("bridge_short", 63.5, 30.0, "S", up=27.0)
    d.put("bridge_short", 63.5, 22.0, "S", up=47.0)
    d.put("bridge_short", 63.5, 80.0, "S", up=27.0)
    d.put("bridge_long", 33.0, 55.0, turn=90, up=25.0)
    d.put("bridge_long", 80.0, 55.0, turn=90, up=34.0)

    # ---- The viaduct, a market in the dry between its piers, one span gone over the road.
    for z in [10.0, 30.0, 80.0]:
        d.put("viaduct", 11.25, z, "S")
    d.put("viaduct", 11.25, 100.0, "S")
    for i, z in enumerate([72.0, 77.0, 84.0, 89.0, 95.0]):  # the night market on the south side
        d.put("stall_food" if i % 2 else "stall_parts", 8.9, z, "E")
        d.put("stall_parts" if i % 2 else "stall_food", 13.6, z + 1.5, "W")
    for i, z in enumerate([4.0, 9.0, 14.0, 24.0, 29.0, 34.0]):
        d.put("stall_food" if i % 2 == 0 else "stall_parts", 8.9, z, "E")
        d.put("stall_parts" if i % 3 == 0 else "stall_food", 13.6, z + 1.5, "W")
    d.put("vending", 8.4, 39.0, "E")
    d.put("generator", 14.0, 39.5, "W")

    for z in [70.0, 78.0, 86.0, 94.0]:
        d.put("fence", 4.0, z, "E")

    # ---- Street furniture and lights: lamps on the footway behind the kerb, arm over the road, staggered.
    north_kerb, south_kerb = 48.0, 62.0
    for x in [21.0, 46.0, 76.0, 101.0, 124.0, 147.0, 168.0]:
        d.put("streetlight", x, north_kerb - 0.65, "S")
    for x in [33.5, 52.5, 85.5, 112.0, 138.0, 164.0]:
        d.put("streetlight", x, south_kerb + 0.65, "N")
    for z in [-16.0, 12.0, 36.0]:
        d.put("streetlight", 67.0 + 0.65, z, "W")
    for z in [80.0, 108.0, 132.0]:
        d.put("streetlight", 60.0 - 0.65, z, "E")
    for x in [18.0, 58.0, 80.0, 118.0]:
        d.put("drain", x, 48.25, "S")
        d.put("drain", x + 4, 61.75, "S")
    for x, z in [(30.0, 51.6), (75.0, 58.6), (63.5, 24.0), (63.5, 92.0)]:
        d.put("manhole", x, z)
    d.put("hydrant", 55.4, 46.9)
    d.put("bin", 47.6, 45.0)
    d.put("vending", 39.3, 44.5, "S")
    d.put("bin", 88.0, 65.2)

    # ---- Power: a pole line down the south side of Founders Road and one down the east side of Cistern Street.
    d.pole_line("founders", [(x, 65.1) for x in [3.0, 31.0, 56.0, 78.0, 104.0, 127.0]])
    d.pole_line("cistern", [(69.3, z) for z in [2.0, 28.0, 45.0]] + [(69.3, 65.0)] + [(69.3, z) for z in [90.0, 110.0]])
    d.pole_line("undercroft", [(16.5, z) for z in [14.0, 24.0, 43.0]])
    d.pole_line("founders_north", [(x, 45.0) for x in [17.0, 43.0, 58.5, 90.0, 120.0]])
    d.pole_line("lath", [(x, 98.0) for x in [72.0, 100.0, 126.0]])
    d.pole_line("slag", [(x, 98.0) for x in [19.0, 37.0, 56.0]])
    d.pole_line("kiln", [(x, 11.8) for x in [19.0, 37.0, 56.0]])

    # ---- Far skyline: the rest of the city, a kilometre of it, going up into the murk.
    r = random.Random(11)
    for ring, spread in ((95.0, 26.0), (175.0, 45.0), (290.0, 70.0)):
        n = int(ring / 7)
        for i in range(n):
            a = i / n * math.tau + r.uniform(-0.1, 0.1)
            x = 64 + math.cos(a) * (ring + 40 + r.uniform(-spread, spread) / 3)
            z = 56 + math.sin(a) * (ring + 30 + r.uniform(-spread, spread) / 3)
            if 55 < x < 73 or 40 < z < 70 or x < -20:  # west is open water
                continue  # the two main roads run out of sight between them
            model = r.choice(["tower_far", "tower_far", "tower_far_b", "tower_far_b", "tower_far_c" if ring > 120 else "tower_far_b"])
            d.put(model, round(x, 1), round(z, 1), "S" if z < 56 else "N")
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
    solid = [i for i in d.items if CATALOG[i["model"]]["kind"] not in ("flat", "skyline", "viaduct", "elevated", "gate")]

    for n, a in enumerate(solid):
        for b in solid[n + 1:]:
            if overlap(footprint(a), footprint(b)):
                fail(f"overlap: {name(a)} and {name(b)}")

    for i in d.items:
        cat, r = CATALOG[i["model"]], footprint(i)
        kind = cat["kind"]
        if kind not in ("flat", "wreck", "barrier", "viaduct", "skyline", "elevated", "gate") and hits_any(r, carriage):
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
            if reach is None:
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
                if hits_any((p[0] - 0.01, p[1] - 0.01, p[0] + 0.01, p[1] + 0.01), carriage + BEYOND["roads"], 0.0):
                    hit = k * 0.1
                    break
            if hit is None or not (LAMP_KERB_SETBACK[0] <= hit <= LAMP_KERB_SETBACK[1] + 0.05):
                fail(f"lamp not behind a kerb with its arm over the road: {name(i)} ({hit})")
            if not any(inside((i["x"], i["z"]), s) for s in FOOTWAYS + BEYOND["footways"]):
                fail(f"lamp not on a footway: {name(i)}")

    # Up in the air: the expressway's piers stand in the median clear of junctions and crossings, its deck clears the
    # road, and every bridge lands inside a building at both ends.
    median = (0, CARRIAGEWAYS[0]["median"][0], SIZE[0], CARRIAGEWAYS[0]["median"][1])
    buildings = [i for i in d.items if CATALOG[i["model"]]["kind"] == "building"]
    for i in d.items:
        if i["model"].startswith("highway"):
            x, z = i["x"] - 12.0, i["z"]
            pier = (x - 0.6, z - 0.45, x + 0.6, z + 0.45)
            if BOUNDS[0] + GATE_DEPTH <= x <= BOUNDS[2] - GATE_DEPTH:
                if pier[1] < median[1] or pier[3] > median[3]:
                    fail(f"highway pier outside the median at x {x}")
                if hits_any(pier, CROSSINGS + [c["rect"] for c in CARRIAGEWAYS if c["axis"] == "z"], 0.0):
                    fail(f"highway pier in a junction or on a crossing at x {x}")
            if HIGHWAY_UNDERSIDE < CLEAR_OVER_ROAD:
                fail("highway headroom below standard")
        if i["model"].startswith("bridge"):
            r = footprint(i)
            ends = [(r[0] + 0.1, i["z"]), (r[2] - 0.1, i["z"])] if i["turn"] in (0, 180) else [(i["x"], r[1] + 0.1), (i["x"], r[3] - 0.1)]
            for end in ends:
                if not any(inside(end, footprint(o)) and CATALOG[o["model"]]["h"] >= i["up"] + 4 for o in buildings):
                    fail(f"bridge end hangs in the air: {name(i)} at {end}")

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
        if (item["x"], item["z"]) not in fed and item["model"] != "tower_dead":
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
    """The blocks round the core. Those inside the bounds are walked among; the rest is only looked at. West of the
    district there is nothing but the flooded flats the causeway crosses."""
    r = random.Random(7)
    blocks = [f"mega_{k}" for k in "abcdefgh"]
    out = []

    def row(start, end, fixed, along_x, face):
        at = start
        last = ""
        while at < end:
            model = r.choice([b for b in blocks if b != last])
            last = model
            w = CATALOG[model]["size"][0]
            x, z = (at + w / 2, fixed) if along_x else (fixed, at + w / 2)
            # Streets stay open through the backdrop.
            road = any((c["axis"] == "z" and along_x and c["rect"][0] - w / 2 - 3 < x < c["rect"][2] + w / 2 + 3) or
                       (c["axis"] == "x" and not along_x and c["name"] == "Founders Road" and 46 - w / 2 < z < 64 + w / 2)
                       for c in CARRIAGEWAYS)
            if not road and x - w / 2 >= 0.0:
                out.append({"model": model, "x": x, "z": z, "turn": FACE[face], "up": 0.0})
            at += w + r.uniform(0.0, 2.0)

    # turn is chosen so the detailed front looks in at the district
    row(-48, 180, -15.0, True, "S")
    row(-40, 170, 130.0, True, "N")
    row(-32, 112, 147.0, False, "W")

    # Behind those, block after block: no bare ground between here and the haze.
    def clear(x, z):
        in_district = -62 < x < 190 and -44 < z < 156
        on_road = 34 < z < 76 or 47 < x < 80
        return x > -20 and not in_district and not on_road

    z = -190.0
    while z < 300:
        x = -230.0
        while x < 370:
            at = (x + r.uniform(-3, 3), z + r.uniform(-3, 3))
            if clear(*at) and math.dist(at, (64, 56)) < 250:
                out.append({"model": r.choice(blocks), "x": at[0], "z": at[1], "turn": r.choice([0, 90, 180, 270]),
                            "up": r.choice([0.0, 0.0, 0.0, -14.0])})
            x += 30.0
        z += 42.0
    # Something vast stands across the far end of every street, so no vista ends in empty sky.
    for x, z in [(390.0, 55.0), (63.5, -240.0), (63.5, 340.0)]:
        out.append({"model": "tower_far_c", "x": x, "z": z, "turn": 0, "up": 0.0})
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
               "prop": "#9a9a90", "flat": "#111", "elevated": "#9aa4ae", "gate": "#2b3138"}
    for i in d.items:
        kind = CATALOG[i["model"]]["kind"]
        if kind == "skyline":
            continue
        r = footprint(i)
        rect(r, colours[kind], "#000", 'fill-opacity="0.45"' if kind in ("viaduct", "elevated") else "")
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
        elif m.startswith("mega_"):
            depth = CATALOG[m]["size"][1] / 2
            seed = sum(map(ord, m))
            for k, dx in enumerate((-5.0, 4.5)):
                colour = ["#FF9D43", "#F05BCE", "#00D9D0", "#FFC98A"][(seed + k) % 4]
                out.append([x + fx * (depth + 2.0) + fz * dx, 3.0, z + fz * (depth + 2.0) + fx * dx, colour, 2.0, 9.0])
            colour = ["#F05BCE", "#00D9D0", "#FF9D43"][seed % 3]
            out.append([x + fx * (depth + 5.0), 22.0, z + fz * (depth + 5.0), colour, 3.5, 22.0])
        elif m.startswith("highway") and -20 < x < 150:
            for dx in (-6.0, 6.0):
                out.append([x + dx, 10.9, z, "#FF9D43", 2.0, 11.0])
        elif m == "station":
            for dz in (-8.0, 0.0, 8.0):
                out.append([x + 4.6, 22.4, z + dz, "#FFC98A", 1.6, 7.0])
        elif m == "vending":
            out.append([x + fx * 0.9, 1.3, z + fz * 0.9, "#FFC98A", 1.0, 3.5])
        elif m == "terminal":
            out.append([x + fx * 0.6, 1.4, z + fz * 0.6, "#00D9D0", 0.8, 3.0])
        elif m == "billboard":
            out.append([x + fx * 2.0, 6.0, z + fz * 2.0, "#F05BCE", 3.0, 13.0])
        elif m == "tower_corp":
            out.append([x, 3.8, z + 19.5, "#00D9D0", 4.0, 11.0])
        elif m == "generator":
            out.append([x + fx * 0.9, 1.1, z + fz * 0.9, "#FF9D43", 0.6, 2.5])
        elif m == "viaduct":
            for dz in (-6.0, 1.0, 7.0) if z < 45 else (1.0,):
                out.append([x - 2.5, 5.2, z - dz, "#FF9D43", 2.2, 9.0])
    return [[round(v, 2) if isinstance(v, float) else v for v in row] for row in out]


def walked(item):
    """Whether a backdrop block stands inside the bounds, where someone walks up to it."""
    return overlap(footprint(item), BOUNDS)


def dress(item, n):
    """A near block gets its full model, every other one with different tenants; a far one the light copy."""
    if not walked(item):
        return {**item, "model": item["model"].replace("mega_", "far_")}
    other = n % 2 and item["model"] != "mega_c"
    return {**item, "model": item["model"] + "_2" if other else item["model"]}


def set_json(d):
    items = [{"model": f"{MODEL_DIR}/ground.glb", "at": [0, 0]}, {"model": f"{MODEL_DIR}/wires.glb", "at": [0, 0]}]
    far = [dress(i, n) for n, i in enumerate(backdrop())]
    for i in d.items + far:
        items.append({"model": f"{MODEL_DIR}/{i['model']}.glb", "at": [round(i["x"], 2), round(i["z"], 2)],
                      "turn": i["turn"], "up": i["up"]})
    return {"view": [63, 55, 68, 30, 230], "look": "night", "walk": walk(d), "life": life(d), "lights": lights(d), "items": items}


def life(d):
    """What moves, for the workbench: lanes, rails, air routes, people's beats and where steam rises. Metres and seconds.
    Right-hand traffic. A lane with a `signal` stops at `stop` metres along it while that group is red."""
    street = ["car_hatch", "car_sedan", "car_sport", "car_old", "car_green", "van", "van_food", "taxi", "taxi",
              "truck", "bus", "trike", "trike"]
    fast = ["car_sedan", "car_sport", "car_hatch", "taxi", "truck", "truck_b", "van"]
    lanes = []

    def lane(a, b, kinds, spacing, speed, signal=None, stop=0.0):
        lanes.append({"a": a, "b": b, "kinds": kinds, "spacing": spacing, "speed": speed,
                      **({"signal": signal, "stop": stop} if signal else {})})

    # Every road lane runs from inside one gate to inside another. `along` turns a coordinate into metres down the lane.
    x0, z0, x1, z1 = BOUNDS
    west, east, north, south = x0 + 2.0, x1 - 2.0, z0 + 2.0, z1 - 2.0
    for z in (57.1, 60.4):
        lane([west, 0.0, z], [east, 0.0, z], street, 24.0, 9.0, "ew", 55.6 - west)
    for z in (49.6, 52.9):
        lane([east, 0.0, z], [west, 0.0, z], street, 24.0, 9.0, "ew", east - 71.4)
    lane([61.75, 0.0, north], [61.75, 0.0, south], street, 30.0, 8.0, "ns", 44.2 - north)
    lane([65.25, 0.0, south], [65.25, 0.0, north], street, 30.0, 8.0, "ns", south - 65.8)
    # Inside the parapets (49.75 and 60.25): trucks keep to the outer lanes, so two never pass side by side.
    light = [k for k in fast if not k.startswith("truck")]
    for z, kinds in ((51.2, fast), (53.75, light)):
        lane([east, 13.4, z], [west, 13.4, z], kinds, 38.0, 19.0)
    for z, kinds in ((56.25, light), (58.8, fast)):
        lane([west, 13.4, z], [east, 13.4, z], kinds, 38.0, 19.0)

    trains = [{"a": [61.75, 19.45, -220], "b": [61.75, 19.45, 320], "cars": 4, "speed": 16.0, "stop": 79.0, "offset": 285.0},
              {"a": [65.25, 19.45, 320], "b": [65.25, 19.45, -220], "cars": 4, "speed": 16.0, "stop": 79.0, "offset": 205.0}]

    air = []
    r = random.Random(5)
    for y, z, way in ((36, 40, 1), (44, 72, -1), (68, 10, 1), (92, 95, -1), (120, 55, 1), (58, 130, 1)):
        a, b = [-260.0, y, z], [390.0, y, z + r.uniform(-20, 20)]
        air.append({"a": a if way > 0 else b, "b": b if way > 0 else a, "count": 6, "speed": r.uniform(14, 26)})
    for x, y in ((35, 52), (105, 76), (-20, 100)):
        air.append({"a": [x, y, -220.0], "b": [x + 25, y, 320.0], "count": 4, "speed": r.uniform(14, 22)})

    # People's beats: a line they go up and down, how wide they spread, how many.
    walkers = [
        {"path": [[0, 46.0], [58.0, 46.0]], "spread": 0.8, "count": 7},
        {"path": [[68.5, 45.9], [172, 45.9]], "spread": 0.7, "count": 12},
        {"path": [[1, 63.7], [58.0, 63.7]], "spread": 0.6, "count": 11},
        {"path": [[68.5, 63.7], [172, 63.7]], "spread": 0.6, "count": 10},
        {"path": [[58.1, -30], [58.1, 142]], "spread": 0.3, "count": 12},
        {"path": [[68.0, -30], [68.0, 142]], "spread": 0.3, "count": 11},
        {"path": [[11.2, 2], [11.2, 40]], "spread": 0.8, "count": 6},
        {"path": [[11.2, 70], [11.2, 100]], "spread": 0.8, "count": 8},
        {"path": [[18, 11.2], [57, 11.2]], "spread": 0.5, "count": 4},
    ]
    # Those standing about: [east, south, facing degrees].
    standing = []
    for i in d.items:
        if i["model"].startswith("stall_") or i["model"] == "vending":
            fx, fz = front_of(i)
            if r.random() < 0.6:
                standing.append([round(i["x"] + fx * 1.6, 2), round(i["z"] + fz * 1.6 + r.uniform(-0.5, 0.5), 2), i["turn"] + 180])
        elif i["model"] in ("mega_a", "mega_h", "mega_e", "mega_d", "mega_f", "mega_g"):
            fx, fz = front_of(i)
            edge = CATALOG[i["model"]]["size"][1] / 2 + 1.3
            for dx in (-6.0, -1.0, 4.5):
                if r.random() < 0.55:
                    standing.append([round(i["x"] + dx + r.uniform(-1, 1), 2), round(i["z"] + fz * edge, 2),
                                     i["turn"] + 180 + r.randint(-60, 60)])

    signals = [[59.4, 5.2, 47.4, "ew"], [67.6, 5.2, 62.6, "ew"], [59.4, 5.2, 62.6, "ns"], [67.6, 5.2, 47.4, "ns"]]
    steam = [[30.0, 0.1, 51.6], [75.0, 0.1, 58.6], [63.5, 0.1, 24.0], [63.5, 0.1, 92.0], [9.4, 2.4, 9.0], [9.4, 2.4, 29.0],
             [13.2, 2.4, 78.5], [56.0, 0.2, 63.2], [22.0, 4.5, 63.6], [106.0, 58.0, 89.0], [112.0, 50.0, 90.0]]
    # Holograms turn and swim: which child of the set, and how.
    every = [{"model": "ground"}, {"model": "wires"}] + d.items
    move = [[n, i["model"]] for n, i in enumerate(every) if i["model"].startswith("holo_")]
    return {"lanes": lanes, "trains": trains, "air": air, "walkers": walkers, "standing": standing,
            "signals": signals, "steam": steam, "move": move, "rain": True, "crossings": CROSSINGS}


def walk(d):
    """Where someone on the workbench may walk: everything on the ground that is solid, and the piers."""
    blocked = [footprint(i) for i in d.items if CATALOG[i["model"]]["kind"] not in ("flat", "skyline", "viaduct", "elevated")]
    for i in d.items:
        x, z = i["x"], i["z"]
        if i["model"] == "monorail":
            blocked.append((x - 6.25, z - 0.75, x - 5.15, z + 0.75))
        elif i["model"] == "station":
            blocked.append((x + 4.1, z + 11.9, x + 6.1, z + 13.7))
        elif i["model"].startswith("highway"):
            blocked.append((x - 12.6, z - 0.45, x - 11.4, z + 0.45))
        elif i["model"] == "viaduct":
            for px in (-4.45, 4.45):
                for pz in (-9.2, 9.2):
                    blocked.append((x + px - 0.6, z + pz - 0.9, x + px + 0.6, z + pz + 0.9))
        elif i["model"] == "viaduct_fallen":
            blocked.append(footprint(i))
    return {"start": [30.5, 59.5], "size": [int(SIZE[0]), int(SIZE[1])], "blocked": [[round(v, 2) for v in b] for b in blocked]}


def main():
    d = design()
    build_wires(d)
    faults = inspect(d)
    for f in faults:
        print("FAULT", f)
    print(f"district: {len(d.items)} objects, {len(d.wires)} wires, {len(faults)} fault(s)")
    OUT_DIR.mkdir(parents=True, exist_ok=True)
    layout = {"carriageways": CARRIAGEWAYS, "footways": FOOTWAYS, "crossings": CROSSINGS, "size": SIZE,
              "catalog": CATALOG, "wires": d.wires, "kerb": KERB, "beyond": BEYOND}
    (OUT_DIR / "layout.json").write_text(json.dumps(layout, indent=1), encoding="utf8")
    set_data = set_json(d)
    SET_FILE.write_text(json.dumps(set_data, indent=1), encoding="utf8")
    PLAN_FILE.write_text(plan_svg(d), encoding="utf8")
    return 1 if faults else 0


if __name__ == "__main__":
    sys.exit(main())
