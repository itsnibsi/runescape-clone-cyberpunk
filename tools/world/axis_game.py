"""The Axis in the game, from the same plan that draws and checks it (`axis_plan.py`).

    python tools/world/axis_game.py
    blender --background --python tools/blender/axis_kit.py -- client/models/axis
    python tools/audio/city_jingles.py
    godot --headless --path client --import
    godot --headless --path client -s res://tools/make_city.gd      (then export the maps, content-check --write)

Writes `client/models/axis/layout.json` (what the Blender kit builds), `client/models/city/district.json` (what
`city_district.gd` draws and moves), `client/tools/city_map.json` (ground, objects and people for `make_city.gd`),
`content/data/objects/city.toml` and the click boxes. Metres: x east, z south, z = 0 is the Line.
Game tiles: x = 896 + floor(x), y = 46 + floor(0.5 - z). Names and lines are placeholders.
"""

import json
import math
import random

import axis_plan as plan
import sectors
import city_grand as city
from axis_blockout import EAST, SOUTH, blocked

ROOT = plan.ROOT
WEST, LINE_Y = 896, 46
ORIGIN_Z = -46.5  # world z of the district's z = 0: the middle of the Line's row of tiles
LANE = 2.3  # from a road's middle to the middle of its right-hand lane
RAIL_END = 28  # the buffers, metres east of the wall

# the older shanty fill gives way wherever a sector brief has planned its courts
city.SHANTY[:] = [s for s in city.SHANTY if not sectors.inside(sum(p[0] for p in s[0]) / len(s[0]), sum(p[1] for p in s[0]) / len(s[0]), 2.0)]

NAMES = {  # register code -> (name on a click, examine)
    "G": ("The Great Gate", "A hundred and twenty metres of welcome. None of it is for you."),
    "2N": ("Arrivals hall", "Every board says ON TIME. The floor says otherwise."),
    "2S": ("Pass control", "Twelve booths, one open, a queue for each."),
    "3N": ("Transit Authority", "Permits are issued here, in the sense that they exist."),
    "3S": ("The Exchange", "Money goes in. Some of it is recognised on the way out."),
    "4N": ("Arrivals hostel", "Sleep by the hour while your papers age."),
    "4S": ("Bonded depot", "The Line's freight, counted twice and released once."),
    "5N": ("Ration arcade", "Permitted colour, licensed cheer."),
    "5S": ("Ration arcade", "The same as across the way, and proud to say otherwise."),
    "S1": ("Tenement slab", "Forty floors of identical windows, none of them identically curtained."),
    "S2": ("Container slab", "Freight that never left. The doors have numbers and doormats."),
    "S3": ("Clinic block", "The logo is on everything except the bandages."),
    "S4": ("Works housing", "Steam from the baths, noise from the rest."),
    "S5": ("Corporate slab", "Brass on the outside, so the inside feels deserved."),
    "S6": ("Staff quarters", "Housing for those who keep the Spire's calendar."),
    "S7": ("Guard barracks", "Every window watches the same way."),
    "S8": ("Municipal estate", "Poured for heroes. Heroes were not consulted."),
    "SP": ("The Spire", "It has no door you can find and no window you can see into."),
    "T": ("Tribunal", "You can hear it decide things."),
    "WN": ("Filter works", "Water goes in brown and comes out billable."),
    "WS": ("Power works", "Hums. The fence explains what the hum will do to you."),
    "W": ("The wall", "Forty-two metres, to keep something in."),
    "shack": ("Court shack", "Built without permission, which is why it has a doormat."),
}
STYLES = {  # register code -> facade paints of its solids, lower then upper
    "G": ("facade_black", "facade_black"), "2N": ("facade_grey", "facade_ribbon"), "2S": ("facade_grey", "facade_ribbon"),
    "3N": ("facade_ribbon", "facade_white"), "3S": ("facade_bronze", "facade_bronze"), "4N": ("facade_capsule", "facade_capsule"),
    "4S": ("facade_loft", "facade_loft"), "5N": ("facade_brick", "facade_brick"), "5S": ("facade_ochre", "facade_ochre"),
    "S1": ("facade_brick", "facade_ochre"), "S2": ("facade_loft", "facade_hive"), "S3": ("facade_white", "facade_capsule"),
    "S4": ("facade_ochre", "facade_hive"), "S5": ("facade_bronze", "facade_teal"), "S6": ("facade_ribbon", "facade_teal"),
    "S7": ("facade_bunker", "facade_slit"), "S8": ("facade_bunker", "facade_grey"), "SP": ("facade_black", "facade_black"),
    "T": ("facade_grey", "facade_slit"), "WN": ("panel", "concrete"), "WS": ("panel", "concrete"), "W": ("panel", "panel"),
}


def tile(x, z):
    return WEST + math.floor(x), LINE_Y + math.floor(0.5 - z)


def middle(poly):
    return sum(p[0] for p in poly) / len(poly), sum(p[1] for p in poly) / len(poly)


def code_of(poly, kind):
    x, z = middle(poly)
    if kind == "wall" or (kind == "tower" and (x < 70 or x > 370 or abs(z) > 280)):
        return "W"
    for code, _, areas, *_ in plan.REGISTER:
        if any(a[0] <= x <= a[2] and a[1] <= z <= a[3] for a in areas):
            return code
    return "S1" if z < 0 else "S2"  # masts and the walkways between slabs


def rects(cells):
    """Cover a set of tiles with few rectangles (x, y, width, length), none longer than 16."""
    left = set(cells)
    for x, y in sorted(cells):
        if (x, y) not in left:
            continue
        w = 1
        while w < 16 and (x + w, y) in left:
            w += 1
        high = 1
        while high < 16 and all((x + i, y + high) in left for i in range(w)):
            high += 1
        left -= {(x + i, y + j) for i in range(w) for j in range(high)}
        yield x, y, w, high


def cells_of(poly):
    """Tiles whose middle lies inside a footprint."""
    xs, zs = [p[0] for p in poly], [p[1] for p in poly]
    return {tile(x + 0.5, z) for x in range(math.floor(min(xs)), math.ceil(max(xs)))
            for z in range(math.floor(min(zs)), math.ceil(max(zs)) + 1) if plan.inside(poly, x + 0.5, z)}


# ------------------------------------------------------------------ traffic

GROUPS = {}  # junction or crossing -> {"cycle", "phases": {approach: [start, green]}}
POSTS = []  # [x, height, z, junction, approach]


def signals():
    for n in plan.JUNCTIONS:
        ways = [a for a in plan.arms(n) if (a, n) in plan.JOINED]
        green = plan.GREEN[len(plan.arms(n))]
        at, phases = 0.0, {}
        for a in ways:
            phases[a] = [at, green]
            at += green + plan.AMBER + plan.CLEAR
        # A road nobody may enter from still takes its turn in the plan's cycle.
        GROUPS[n] = {"cycle": plan.cycle(n), "phases": phases}
    for name, (x, z, way) in plan.MID_CROSSINGS.items():
        GROUPS[name] = {"cycle": 60, "phases": {"road": [20, 37]}}
    for cx, cz, way in plan.zebras():
        ux, uz = math.cos(way), math.sin(way)
        mid = next((k for k, (x, z, _) in plan.MID_CROSSINGS.items() if math.dist((x, z), (cx, cz)) < 1), None)
        if mid:
            who, approach = mid, "road"
        else:  # the arm points away from its junction; traffic comes in from the far end
            who = min(plan.JUNCTIONS, key=lambda n: math.dist(plan.NODES[n], (cx - ux * 9, cz - uz * 9)))
            approach = max((a for a in GROUPS[who]["phases"]), key=lambda a: math.cos(
                math.atan2(plan.NODES[a][1] - plan.NODES[who][1], plan.NODES[a][0] - plan.NODES[who][0]) - way))
        side = 5.6
        POSTS.append([round(cx - uz * side, 2), 3.2, round(cz + ux * side, 2), who, approach])


def route_path(route):
    """The lane a route drives, closed, and where along it each light holds it."""
    points, stops, total = [], [], 0.0

    def add(p):
        nonlocal total
        if points:
            total += math.dist(points[-1], p)
        points.append(p)

    for a, b in plan.edges(route):
        line = plan.JOINED[(a, b)]
        start = total
        shifted = []
        for (ax, az), (bx, bz) in zip(line, line[1:]):
            d = math.dist((ax, az), (bx, bz))
            ux, uz = (bx - ax) / d, (bz - az) / d
            ox, oz = -uz * LANE, ux * LANE  # keep right
            trim = min(2.5, d / 3)
            shifted += [(ax + ux * trim + ox, az + uz * trim + oz), (bx - ux * trim + ox, bz - uz * trim + oz)]
        for p in shifted:
            add(p)
        long = plan.length(line)
        if b in GROUPS and long > 30:
            stops.append([round(total - 11.0, 1), b, a])
        for name, (x, z, _) in plan.MID_CROSSINGS.items():
            for (p, q) in zip(line, line[1:]):
                d = math.dist(p, q)
                t = ((x - p[0]) * (q[0] - p[0]) + (z - p[1]) * (q[1] - p[1])) / (d * d)
                off = math.dist((x, z), (p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t))
                if 0 <= t <= 1 and off < 1.5:
                    before = math.dist(line[0], p) + t * d
                    stops.append([round(start + before - 5.0, 1), name, "road"])
    total += math.dist(points[-1], points[0])
    return points + points[:1], stops, total


def sky():
    """Overhead traffic in layers: low enough to pass over your head, high enough to measure the towers by. Each lane
    runs from far outside the wall to far outside it, so nothing appears where it could be seen."""
    lanes = []

    def lane(path, kind, gap, speed):
        lanes.append({"path": [[round(v, 1) for v in p] for p in path], "kind": kind, "gap": gap, "speed": speed})

    def both(a, b, side, kind, gap, speed):
        """Two streams, keeping right, `side` metres either side of the line from a to b (x, height, z)."""
        d = math.dist((a[0], a[2]), (b[0], b[2]))
        ox, oz = -(b[2] - a[2]) / d * side, (b[0] - a[0]) / d * side
        lane([(a[0] + ox, a[1], a[2] + oz), (b[0] + ox, b[1], b[2] + oz)], kind, gap, speed)
        lane([(b[0] - ox, b[1] + 3, b[2] - oz), (a[0] - ox, a[1] + 3, a[2] - oz)], kind, gap, speed)

    west, east, north, south = -300, 700, -620, 620
    # over the axis: the way in, so you walk under it
    both((west, 17, 0), (east, 17, 0), 7, "flyer_car", 34, 17)
    both((west, 30, 0), (east, 30, 0), 16, "flyer_van", 55, 21)
    both((west, 52, 0), (east, 52, 0), 24, "flyer_hauler", 95, 13)
    for z in (-48, 48):
        both((west, 24, z), (east, 24, z), 4, "flyer_taxi", 48, 19)
    for z in (-160, 160):
        both((west, 36, z), (east, 36, z), 8, "flyer_car", 30, 24)
        both((west, 74, z + 30), (east, 74, z + 30), 12, "flyer_hauler", 110, 12)
    # across it, over the roads
    for x, h in ((72, 27), (189, 42), (311, 63)):
        both((x, h, north), (x, h, south), 6, "flyer_car", 32, 22)
    for x in (130, 250):
        both((x, 96, north), (x, 96, south), 14, "flyer_van", 45, 30)
    both((20, 66, north), (20, 66, south), 12, "flyer_hauler", 120, 11)
    # the freight lanes high up, slantwise, slow enough to be watched
    lane([(west, 68, -34), (east, 68, 30)], "flyer_barge", 210, 8)  # low enough to take the sky over the Procession
    lane([(west, 120, -260), (east, 120, 160)], "flyer_barge", 260, 9)
    lane([(east, 165, -120), (west, 165, 220)], "flyer_barge", 330, 8)
    lane([(150, 230, south), (290, 230, north)], "flyer_barge", 420, 7)
    # everything turns round the Spire
    for radius, h, kind, gap, speed in ((82, 58, "flyer_car", 26, 18), (105, 140, "flyer_van", 40, 24), (70, 260, "flyer_hauler", 90, 14)):
        lane([(city.CORE[0] + radius * math.cos(i / 24 * math.tau), h, -radius * math.sin(i / 24 * math.tau))
              for i in range(25)], kind, gap, speed)
    return lanes


def vehicles_used(moving):
    """The models of the vehicle folder that the district's life uses, loaded with it so none appears late."""
    kinds = {k for r in moving["routes"] for k in r["kinds"]} | {s["kind"] for s in moving["sky"]}
    return sorted(kinds | {c.get("car", "train") for c in moving["loops"]})


def life():
    signals()
    kinds = [["flyer_van", "flyer_car"], ["flyer_car", "flyer_taxi"], ["flyer_taxi", "flyer_van"], ["flyer_car"]]
    routes = []
    for i, (route, count) in enumerate(plan.ROUTES.values()):
        path, stops, total = route_path(route)
        routes.append({"path": [[round(x, 2), round(z, 2)] for x, z in path], "stops": stops, "count": count,
                       "kinds": kinds[i % len(kinds)], "phase": (i * 0.137) % 1.0})
    ring = [list(p) for p in plan.OUTER]
    at, stops = 0.0, []
    for (ax, az), (bx, bz) in zip(ring, ring[1:]):
        d = math.dist((ax, az), (bx, bz))
        for x, z in plan.STOPS.values():
            t = ((x - ax) * (bx - ax) + (z - az) * (bz - az)) / (d * d)
            if 0 <= t <= 1 and math.dist((x, z), (ax + (bx - ax) * t, az + (bz - az) * t)) < 2:
                stops.append(round(at + t * d, 1))
        at += d
    steam = [[x, 0.3, z] for x, z in ((78, -44), (130, 44), (186, -120), (70, 120), (150, -156), (240, 164), (314, -60))]
    steam += [[336, 80, z] for z in (-215, -105, 105, 215)]
    return {"routes": routes, "signals": GROUPS, "posts": POSTS, "sky": sky(), "steam": steam, "rain": True,
            "loops": [{"path": ring, "y": 20.0, "stops": sorted(set(stops)), "count": plan.TRAINS, "cars": 2, "speed": 12.0, "car": "train"}]}


# ------------------------------------------------------------------ what stands where

# Shop signs that are not in an arcade: kind -> (x, z, the way the front faces, in degrees: 0 south, 180 north, 90 east)
OTHER_SHOPS = {"pawn": (36, 127.8, 180), "sleep": (27, -65.8, 0), "laundry": (45, -65.8, 0), "barber": (92.5, -61.8, 0),
               "moss": (92.5, 61.8, 180), "books": (144.5, 61.8, 180), "clinic": (92.5, -173.8, 0),
               "pharmacy": (144.5, -173.8, 0), "pets": (118.5, 173.8, 180)}


def shops():
    """[kind, x, z, facing]"""
    out = [[k, x, z, f] for k, (x, z, f) in OTHER_SHOPS.items()]
    for code, z, facing in (("5N", -21.9, 0), ("5S", 21.9, 180)):
        kinds = next(e for e in plan.REGISTER if e[0] == code)[6]
        for i, kind in enumerate(kinds):
            out.append([kind, round(80 + 96 * (i + 0.5) / len(kinds), 2), z, facing])
    return out


# (model, object key stem, name, examine, options, x, z, turn)
def landmarks():
    """The chosen landmark of every sector that has a brief: (model, wall x, z, size across, size along, lamp heights)."""
    found = []
    for sector in sectors.SECTORS.values():
        key = sector.get("chosen")
        if key == "C":  # the Lantern Stair, 8 flights of 5.2 m, its landings alternating between the ends
            _, _, x, z, w, d = sector["landmarks"][key]
            found.append(("lantern_stair", x + w / 2, z, w, d))
    return found


def landmark_tiles():
    """The tiles under each landmark: what stands in them is the stair's own, and cannot be walked through."""
    out = []
    for _, wall, z, w, d in landmarks():
        out.append({tile(x, zz) for x in [wall - w + 0.25 + i * 0.5 for i in range(int(w / 0.5))]
                    for zz in [z - d / 2 + 0.25 + j * 0.5 for j in range(int(d / 0.5))]})
    return out


def landmark_items():
    """Each landmark as a district item, with a lamp at every landing."""
    out = []
    for model, wall, z, w, d in landmarks():
        lamps = [[round(wall - 1.4, 2), 1.9 + 5.2 * k, round(z + (-4.0, 4.0)[k % 2], 2), "#ffb866", 2.6, 12.0] for k in range(9)]
        out.append({"item": {"model": f"city/{model}.glb", "at": [wall, z], "turn": 180}, "lights": lamps})
    return out


def decor():
    """Wall-hung and overhead pieces of the sector briefs: drawn only, they block nothing."""
    return [(f"city/{ {'lamp': 'court_lamp', 'notice': 'notice_board', 'frame': 'court_frame'}[k] }.glb", round(x, 2), round(z, 2), turn, k)
            for k, x, z, turn in sectors.wall_things()]


def props():
    out = []

    def add(model, stem, x, z, turn=0, name=None, examine=None, options=()):
        out.append((model, stem, name, examine, list(options), x, z, turn))

    for z in (-11, 11):
        for x in (96, 132, 164):
            add("bench", "bench", x, z, 0 if z < 0 else 180, "Bench", "Divided by armrests, so nobody gets comfortable for free.")
        for x in (114, 150):
            add("bin", "bin", x, z, 0, "Litter bin", "Somebody has been through it, professionally.")
    for x, z, turn in ((62, -12, 0), (62, 12, 180), (186 - 8, -8, 90)):
        add("terminal", "terminal", x, z, turn, "City terminal", "The City Authority would like a word. It has many.", ["Read"])
    for x, z in ((86, -17), (158, 17), (108, -64)):
        add("vending", "vending", x, z, 0 if z < 0 else 180, "Vending machine", "Sells a ration bar and a firm opinion about exact change.", ["Buy"])
    for x, z, turn in ((60, -40, 90), (60, 40, 90), (182, -40, -90), (182, 40, -90)):
        add("billboard", "billboard", x, z, turn, "Advertising screen", "It knows you are looking. It bills someone for it.", ["Watch"])
    food = ("stall_food", "food_stall", "Food stall", "The pot has not been emptied since it was first filled. It is better for it.")
    parts = ("stall_parts", "parts_stall", "Parts stall", "Trays of boards, sorted by how likely they are to work.")
    for x in (105.5, 131.5, 157.5):
        for i, z in enumerate((70, 92, 116, 138)):
            for side in (-1, 1):
                kind = food if (i + (side > 0)) % 2 else parts
                add(kind[0], kind[1], x + (1.6 if i % 2 else -1.6), side * z, 0 if side < 0 else 180, kind[2], kind[3])
    for x, z in ((46, -60), (46, 60), (70, -130), (70, 130)):
        add("generator", "generator", x, z, 90, "Generator", "Unlicensed, unmuffled, undeniably on.")
    out = [o for o in out if not sectors.inside(o[5], o[6], 1.0)]
    made = {"stall_food": food, "stall_parts": parts,
            "generator": ("generator", "generator", "Generator", "Unlicensed, unmuffled, undeniably on."),
            "bench": ("bench", "bench", "Bench", "Divided by armrests, so nobody gets comfortable for free."),
            "bin": ("bin", "bin", "Litter bin", "Somebody has been through it, professionally."),
            "terminal": ("terminal", "terminal", "Housing terminal", "The City Authority would like a word. It has many."),
            "scanner": ("scanner_post", "scanner", "Authority scanner", "It reads you, your pass and your mood. Only the pass is required."),
            "washer": ("street_washer", "washer", "Street washer", "Two tokens a cycle. The coin slot has been forced, politely."),
            "tap": ("standpipe", "standpipe", "Standpipe", "Cold, brown for the first minute, and the only water that is free."),
            "planter": ("planter_lamp", "planter", "Allotment planter", "Somebody's whole spring, under somebody else's electricity."),
            "bike": ("hover_bike", "hover_bike", "Hover bike", "Parked, tethered and still humming at the chain."),
            "crate": ("crate_stack", "crates", "Crates", "Stamped for a depot that closed. Still full of something.")}
    for kind, x, z, side in sectors.court_things():
        if kind in made and kind != "terminal" or kind == "terminal":
            m = made[kind]
            add(m[0], m[1], round(x, 2), round(z, 2), 90 if side == "w" else -90, m[2], m[3], ["Read"] if kind == "terminal" else ())
    return out


# ------------------------------------------------------------------ people

# (npc, x, z, wander)
PEOPLE = [
    ("city_warden", 34, -12, 2), ("city_porter", 60, -20, 3), ("city_watcher", 60, 22, 2), ("city_clerk", 34, -126, 2),
    ("city_teller", 34, 125, 0), ("city_resident", 40, -63, 3), ("city_cook", 92, -17, 0), ("city_cook", 140, 17, 0),
    ("city_fixer", 120, -17, 0), ("city_busker", 130, 15, 1), ("city_runner", 100, 5, 6), ("city_tenant", 105, -100, 4),
    ("city_child", 118, -90, 6), ("city_toolman", 105, 68, 0), ("city_tailor", 131, 90, 0), ("city_medic", 92, -171, 1),
    ("city_sweeper", 120, 170, 5), ("city_suit", 225, -76, 4), ("city_suit", 190, -20, 0),
    ("city_cook", 105, -72, 0), ("city_fixer", 131, -94, 0), ("city_cook", 157, 118, 0), ("city_toolman", 157, -140, 0),
    ("city_watcher", 182, -12, 2), ("city_watcher", 182, 12, 2), ("city_clerk", 62, 56, 2),
]
BEATS = []
for _z, _who in ((-7, "city_commuter"), (-3, "city_suit"), (4, "city_commuter"), (8, "city_resident")):
    BEATS += [(_who, [(64, _z), (120, _z)]), (_who, [(176, _z), (122, _z)])]
for _s in (-1, 1):
    for _x, _who in zip((105, 131, 157), ("city_resident", "city_tenant", "city_commuter")):
        BEATS += [(_who, [(_x, _s * 64), (_x, _s * 140)]), ("city_child" if _x == 131 else "city_porter",
                                                             [(_x + 3, _s * 143), (_x + 3, _s * 68)])]
    for _a, _b, _who in ((82, 182, "city_commuter"), (82, 182, "city_tenant")):
        BEATS.append((_who, [(_a, _s * (57 if _who == "city_commuter" else 151)), (_b, _s * (57 if _who == "city_commuter" else 151))]))
    for _z, _who in ((170, "city_resident"), (262, "city_tenant")):
        BEATS.append((_who, [(84, _s * _z), (180, _s * _z)]))
    BEATS += [("city_suit", [(200, _s * 75), (296, _s * 75)]), ("city_watcher", [(200, _s * 167), (296, _s * 167)]),
              ("city_commuter", [(61, _s * 66), (61, _s * 196)]), ("city_resident", [(30, _s * 60), (62, _s * 60)])]


def short_beats():
    for who, (a, b) in BEATS:
        parts = math.ceil(math.dist(a, b) / 30)
        for i in range(parts):
            yield who, [tuple(a[k] + (b[k] - a[k]) * j / parts for k in (0, 1)) for j in (i, i + 1)]


def nearest_free(cell, solid):
    for reach in range(12):
        for dx in range(-reach, reach + 1):
            for dy in range(-reach, reach + 1):
                at = (cell[0] + dx, cell[1] + dy)
                if at not in solid:
                    return at
    raise SystemExit(f"no free tile near {cell}")


def walkable(a, b, solid, window=40):
    """Whether b is reached from a without going further than the server's path search looks."""
    if max(abs(a[0] - b[0]), abs(a[1] - b[1])) > window:
        return False
    seen, todo = {a}, [a]
    for x, y in todo:
        if (x, y) == b:
            return True
        for n in ((x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)):
            if n not in seen and n not in solid and abs(n[0] - a[0]) <= window and abs(n[1] - a[1]) <= window:
                seen.add(n)
                todo.append(n)
    return False


def people(solid):
    out, taken = [], set(solid)
    for key, x, z, wander in PEOPLE:
        at = nearest_free(tile(x, z), taken)
        taken.add(at)
        out.append({"key": f"npc.{key}", "x": at[0], "y": at[1], "wander": wander, "route": []})
    for key, stops in short_beats():
        cells = [nearest_free(tile(x, z), solid) for x, z in stops]
        if all(walkable(p, q, solid) for p, q in zip(cells, cells[1:] + cells[:1])):
            out.append({"key": f"npc.{key}", "x": cells[0][0], "y": cells[0][1], "wander": 0, "route": cells[1:]})
        else:  # the server cannot lead them that far: they potter about where the beat began
            out.append({"key": f"npc.{key}", "x": cells[0][0], "y": cells[0][1], "wander": 6, "route": []})
    return out


# ------------------------------------------------------------------ the map

PYLON_OUT = 6.0


def pylons():
    """Beside the monorail's beam, on the wall side of the ring, clear of crossings."""
    out = []
    zebra = plan.zebras()
    for (ax, az), (bx, bz) in zip(plan.OUTER, plan.OUTER[1:]):
        d = math.dist((ax, az), (bx, bz))
        ux, uz = (bx - ax) / d, (bz - az) / d
        for k in range(int(d // 34)):
            t = 17 + k * 34
            x, z = ax + ux * t + uz * PYLON_OUT, az + uz * t - ux * PYLON_OUT
            if abs(z) < 20 or any(math.dist((x, z), (cx, cz)) < 12 for cx, cz, _ in zebra):
                continue
            out.append([round(x, 1), round(z, 1), round(-uz * PYLON_OUT, 2), round(ux * PYLON_OUT, 2)])
    return out


def lamps():
    """Street lamps on both sides of every road, the arm over the lane."""
    out = []
    zebra = plan.zebras()
    for line in plan.ROADS.values():
        for (ax, az), (bx, bz) in zip(line, line[1:]):
            d = math.dist((ax, az), (bx, bz))
            ux, uz = (bx - ax) / d, (bz - az) / d
            for k in range(int(d // 30)):
                t = 15 + k * 30
                side = 1 if k % 2 else -1
                x, z = ax + ux * t - uz * 6.0 * side, az + uz * t + ux * 6.0 * side
                if any(math.dist((x, z), (cx, cz)) < 7 for cx, cz, _ in zebra):
                    continue
                out.append([round(x, 1), round(z, 1), round(uz * side, 3), round(-ux * side, 3)])
    return out


def geometry():
    """The massing, grouped into one node a building, each prism with the paint it wears."""
    groups = {}
    for poly, base, top, kind in city.SOLIDS:
        code = code_of(poly, kind)
        x, z = middle(poly)
        if kind == "wall":
            name = f"wall_{int(x // 96)}_{int((z + 320) // 96)}"
        elif kind == "deck":
            name = f"deck_{int(x)}_{int(z + 320)}"
        else:
            name = f"b_{code}_{int(x)}_{int(z + 320)}"
        lower, upper = STYLES[code]
        paint = "steel" if kind == "mast" else "facade_slit" if kind == "deck" else (upper if base > 0 else lower)
        groups.setdefault(name, []).append({"poly": [[round(a, 2), round(b, 2)] for a, b in poly], "base": base,
                                            "top": top, "kind": kind, "paint": paint, "code": code})
    return groups


def main():
    faults, _ = plan.check()
    if faults:
        raise SystemExit("\n".join(faults))
    rng = random.Random(9)
    moving = life()

    # ---- what blocks, and what can be looked at
    named, defs, placed = set(), {}, []

    def put(key, w, length, x, y, name=None, examine=None, options=(), rot=0):
        defs.setdefault(key, (w, length, name, examine, tuple(options)))
        placed.append([key, x, y, rot])

    def cover(stem, cells, name=None, examine=None):
        cells = cells - named
        named.update(cells)
        for x, y, w, length in rects(cells):
            put(f"object.city_{stem}_{w}x{length}", w, length, x, y, name, examine)

    rail_row = {(x, LINE_Y) for x in range(576, WEST + RAIL_END)}
    for model, stem, name, examine, options, x, z, turn in props():
        at = tile(x, z)
        if at in named:
            continue
        named.add(at)
        if options:
            put(f"object.city_{stem}", 1, 1, *at, name, examine, options)
        else:
            put(f"object.city_{stem}_1x1", 1, 1, *at, name, examine)
    for tiles in landmark_tiles():  # the chosen landmark of each sector stands on its own tiles
        cover("stair", tiles, "Lantern stair",
              "Built a landing at a time by whoever lived on that floor. The Authority stopped asking for permits somewhere "
              "around the fourth.")
    for poly, base, _, kind in city.SOLIDS:
        if base < 2.5:
            code = code_of(poly, kind)
            cover(code.lower(), cells_of(poly) - rail_row, *NAMES[code])
    for poly, _, _, _ in city.SHANTY:
        cover("shack", cells_of(poly), *NAMES["shack"])
    everything = {tile(x - EAST + 0.5, z - SOUTH + 0.5) for x0, z, x1, _ in blocked() for x in range(x0, x1)}
    # the roads, everywhere but the crossings: traffic is only drawn and would otherwise be walked through
    zebra = plan.zebras()
    road = set()
    for line in plan.ROADS.values():
        for (ax, az), (bx, bz) in zip(line, line[1:]):
            d = math.dist((ax, az), (bx, bz))
            for i in range(int(d * 2) + 1):
                px, pz = ax + (bx - ax) * i / (d * 2), az + (bz - az) * i / (d * 2)
                road |= {tile(x + 0.5, z) for x in range(math.floor(px - 5), math.ceil(px + 5))
                         for z in range(math.floor(pz - 5), math.ceil(pz + 5))
                         if math.hypot(x + 0.5 - px, z - pz) <= plan.ROAD_HALF}
    for cx, cz, way in zebra:
        c, s = math.cos(way), math.sin(way)
        for x in range(int(cx) - 9, int(cx) + 10):
            for z in range(int(cz) - 9, int(cz) + 10):
                dx, dz = x + 0.5 - cx, z - cz
                if abs(dx * c + dz * s) <= 2.2 and abs(dz * c - dx * s) <= plan.ROAD_HALF + 1.2:
                    road.discard(tile(x + 0.5, z))
    posts = pylons()
    extra = set()
    for box in sectors.solid_footprints():  # everything the briefs stand in the courts blocks its whole footprint
        extra |= {tile(x, z) for x, z in sectors.footprint_points(box)}
    extra |= {tile(x, z) for x, z, *_ in posts} | {tile(x, z) for x, _, z, *_ in POSTS}  # lamp poles and signal posts are solid
    cover("fill", (everything | road | extra) - rail_row)

    # ---- ground, rails, people
    north, south = LINE_Y + 300, LINE_Y - 300
    ground = [["concrete", WEST - 16, south - 16, 416, north - south + 33],
              ["gravel", 576, 44, 320, 5], ["concrete", 576, 36, 64, 22]]
    rails = [["object.rail", x, LINE_Y, 0] for x in range(576, WEST + RAIL_END)]
    station = [["object.station_city", WEST + 22, LINE_Y + 3, 0]]
    folk = people(named | {(WEST + 22, LINE_Y + 3), (WEST + 23, LINE_Y + 3)})
    (ROOT / "client/tools/city_map.json").write_text(
        json.dumps({"ground": ground, "objects": rails + station + placed, "npcs": folk}, separators=(",", ":")), encoding="utf8")

    # ---- what the models are made of
    arcade_shops = shops()
    standing = lamps()
    models = ROOT / "client/models/axis"
    models.mkdir(parents=True, exist_ok=True)
    geo = {"catalog": {}, "groups": geometry(),
           "shacks": [{"poly": [[round(a, 2), round(b, 2)] for a, b in poly], "top": round(top, 2)} for poly, _, top, _ in city.SHANTY],
           "roads": [[[round(a, 2), round(b, 2)] for a, b in line] for line in plan.ROADS.values()],
           "road_half": plan.ROAD_HALF, "zebras": [[round(x, 2), round(z, 2), round(w, 4)] for x, z, w in zebra],
           "wall": city.WALL, "shops": arcade_shops, "ring": plan.OUTER, "pylons": posts, "lamps": standing,
           "stops": list(plan.STOPS.values()), "rail_end": RAIL_END}
    (models / "layout.json").write_text(json.dumps(geo, separators=(",", ":")), encoding="utf8")

    # ---- what the client draws
    nodes = list(geo["groups"]) + ["shacks_n", "shacks_s", "shops_n", "shops_s", "street", "monorail"]
    nodes += [f"ground_{i}_{j}" for i in range(3) for j in range(5)]
    nodes += [f"far_{i}" for i in range(4)]
    items = [{"model": "axis/city.glb", "node": n, "at": [0, 0]} for n in nodes]
    for model, _, _, _, _, x, z, turn in props():
        items.append({"model": f"city/{model}.glb", "at": [x, z], "turn": turn})
    lights = []
    for model, x, z, turn, kind in decor():
        items.append({"model": model, "at": [x, z], "turn": turn, "hang": True})  # hung on a wall or overhead: blocks nothing
        if kind == "lamp":
            lights.append([x + (0.4 if turn == 90 else -0.4), 2.8, z, "#ffb866", 1.6, 7.0])
    for item in landmark_items():
        items.append(item["item"])
        lights += item["lights"]
    for x, z, ax, az in standing:
        lights.append([x + ax * 1.5, 5.6, z + az * 1.5, "#ffc98a", 2.2, 17.0])
    for kind, x, z, facing in arcade_shops:
        out = (math.sin(math.radians(facing)), math.cos(math.radians(facing)))
        colour = rng.choice(["#ffb866", "#8fd8ff", "#ff7ac4", "#d8ffcf"])
        lights.append([x + out[0] * 2, 2.8, z + out[1] * 2, colour, 2.0, 9.0])
    lights += [[x, 12.0, z, "#dfe6ff", 2.5, 30.0] for x in range(84, 180, 18) for z in (-13, 13)]
    lights += [[x, 14.0, 0, "#dfe6ff", 2.5, 34.0] for x in (10, 48, 190)]
    sounds = [{"file": "station", "at": [24, 6, 4], "every": 45.0, "range": 60.0},
              {"file": "authority", "at": [50, 14, 0], "every": 90.0, "range": 90.0},
              {"file": "spire", "at": [190, 30, 0], "every": 120.0, "range": 160.0}]
    sounds += [{"file": f"shop_{kind}", "at": [x, 3.0, z], "every": round(rng.uniform(22, 40), 1), "range": 16.0}
               for kind, x, z, _ in arcade_shops]
    sounds += [{"file": "monorail", "at": [x, 20, z], "every": 57.0, "range": 60.0} for x, z in plan.STOPS.values()]
    sounds += [{"file": "crossing", "at": [x, 2, z], "every": 6.0, "range": 9.0, "walk": True}
               for x, z, _ in zebra if abs(z) < 60 and x < 200]
    district = {"west": WEST, "north": north, "size": [385, north - south + 1], "origin": [WEST, -ORIGIN_Z],
                "items": items, "lights": lights, "life": moving, "sounds": sounds, "sound_dir": "city", "arrival": [WEST + 22, LINE_Y + 4],
                "vehicles": "city", "preload": vehicles_used(moving)}
    (ROOT / "client/models/city/district.json").write_text(json.dumps(district, separators=(",", ":")), encoding="utf8")

    # ---- definitions and click boxes
    out = ["# The City. Generated by `tools/world/axis_game.py` from the plan: edit the names there.",
           "# The client draws the district from `models/city/district.json`; these say what blocks and what can be looked",
           "# at, so their models are unseen boxes. Names and examines are placeholders.", ""]
    for key, (w, length, name, examine, options) in sorted(defs.items()):
        out += [f"[{key}]", f'model = "city/spot/{w}x{length}.tscn"' if name else 'model = "line/none.tscn"',
                'category = "buildings"']
        if name:
            out += [f"name = {json.dumps(name)}", f"examine = {json.dumps(examine)}"]
        if options:
            out.append(f"options = {json.dumps(list(options))}")
        if w > 1:
            out.append(f"width = {w}")
        if length > 1:
            out.append(f"length = {length}")
        if name and (w > 4 or length > 4):
            out.append("blocks_projectiles = true")
        out.append("")
    (ROOT / "content/data/objects/city.toml").write_text("\n".join(out), encoding="utf8", newline="\n")
    spots = ROOT / "client/models/city/spot"
    spots.mkdir(parents=True, exist_ok=True)
    wanted = {f"{w}x{length}.tscn": spot(w, length) for w, length, name, *_ in defs.values() if name}
    for old in spots.glob("*.tscn"):
        if old.name not in wanted:
            old.unlink()
    for name, text in wanted.items():
        (spots / name).write_text(text, encoding="utf8", newline="\n")
    workbench_set(items, lights)
    print(f"game: {len(placed)} objects, {len(defs)} definitions, {len(folk)} people, {len(items)} items, "
          f"{len(lights)} lights, {len(sounds)} sound spots")


def workbench_set(items, lights):
    """Sector 1 on the workbench: its block of the City, every prop, lamp and the stair, and a walk grid, in one set (the
    set's own frame starts at the block's north-west corner: plan x - 70, z + 165)."""
    ox, oz = -70.0, 165.0
    inside = lambda x, z: 70 <= x <= 196 and -165 <= z <= -5  # noqa: E731
    out = [{"model": "city/s1_block.glb", "at": [ox, oz]}]
    for it in items:
        if "node" in it or not inside(*it["at"]):
            continue
        out.append({**it, "at": [round(it["at"][0] + ox, 2), round(it["at"][1] + oz, 2)]})
    lamps = [[round(x + ox, 2), y, round(z + oz, 2), c, e, r] for x, y, z, c, e, r in lights if inside(x, z)]
    boxes = []
    for x0, z0, x1, z1 in blocked():
        a, b, c, d = x0 - EAST, z0 - SOUTH, x1 - EAST, z1 - SOUTH
        if c > 70 and a < 196 and d > -165 and b < -5:
            boxes.append([a, b, c, d])
    boxes += list(sectors.solid_footprints())
    boxes = [[round(max(a, 70) + ox, 2), round(max(b, -165) + oz, 2), round(min(c, 196) + ox, 2), round(min(d, -5) + oz, 2)]
             for a, b, c, d in boxes if min(c, 196) > max(a, 70) and min(d, -5) > max(b, -165)]
    data = {"view": [61, 100, 180, 28, 60], "look": "night", "lights": lamps, "items": out,
            "walk": {"start": [61.5, 104.5], "size": [126, 160], "blocked": boxes}}
    (ROOT / "client/workbench_sets/sector1.json").write_text(json.dumps(data, separators=(",", ":")), encoding="utf8")


def spot(w, length):
    """An unseen box over a footprint, which is what a click on the building finds."""
    high = 4.0 if max(w, length) > 4 else 1.8
    return f"""[gd_scene format=3]

[sub_resource type="BoxMesh" id="1"]
size = Vector3({w - 0.1}, {high}, {length - 0.1})

[node name="Spot" type="Node3D"]

[node name="Box" type="MeshInstance3D" parent="."]
transform = Transform3D(1, 0, 0, 0, 1, 0, 0, 0, 1, {(w - 1) / 2}, {high / 2}, {-(length - 1) / 2})
visible = false
mesh = SubResource("1")
"""


if __name__ == "__main__":
    main()
