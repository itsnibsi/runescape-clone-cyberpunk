"""Writes client/areas/grainlands/the_west.tscn: the land west of Brakeman's Cross in grey (the river, the dead solar
field, the wheat plain and Grainhold), from `docs/world/blueprints/world-west-preview.svg`. It also opens the Line out
of the outskirts' west side. Run with `python tools/world/grainlands.py`, then export the maps. Re-running replaces it."""
import math
import random
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "client/areas/grainlands/the_west.tscn"
OUTSKIRTS = ROOT / "client/areas/rust_belt/outskirts.tscn"

WEST, EAST, SOUTH, NORTH = -704, -64, -64, 128
RAIL_Y = 46
RIVER_W, RIVER_E = -88, -73
SOLAR_W, SOLAR_E = -270, -98
ROAD = [(-64, 26), (-120, 26), (-160, 20), (-230, 20), (-275, 27), (-398, 27)]


def road_distance(x, y):
    best = 1e9
    for (ax, ay), (bx, by) in zip(ROAD, ROAD[1:]):
        dx, dy = bx - ax, by - ay
        t = min(1.0, max(0.0, ((x - ax) * dx + (y - ay) * dy) / (dx * dx + dy * dy)))
        best = min(best, math.hypot(x - ax - dx * t, y - ay - dy * t))
    return best


TOWN = (-437, -19, -349, 66)


def split_fields(r, x0, y0, x1, y1):
    """Cuts the plain into fields of uneven size. Every cut wanders and leans a little, and is a track, a hedgerow, a
    fence line or nothing at all (two crops meeting)."""
    w, h = x1 - x0, y1 - y0
    if w * h < r.uniform(650, 2900) or max(w, h) < 34:
        return {"id": r.random()}
    upright = w > h if r.random() < 0.8 else w <= h
    if (w if upright else h) < 34:
        upright = not upright
    t = r.uniform(0.3, 0.7)
    node = {"upright": upright, "at": x0 + w * t if upright else y0 + h * t, "mid": (y0 + y1) / 2 if upright else (x0 + x1) / 2,
            "lean": r.uniform(-0.16, 0.16), "amp": r.uniform(0.6, 3.2), "period": r.uniform(9, 24), "phase": r.uniform(0, 7),
            "kind": r.choices(["track", "hedge", "fence", "none"], [4, 3, 2.5, 2])[0], "span": (y0, y1) if upright else (x0, x1)}
    cut = int(node["at"])
    if upright:
        node["lo"], node["hi"] = split_fields(r, x0, y0, cut, y1), split_fields(r, cut, y0, x1, y1)
    else:
        node["lo"], node["hi"] = split_fields(r, x0, y0, x1, cut), split_fields(r, x0, cut, x1, y1)
    return node


def cut_at(node, along):
    return node["at"] + node["lean"] * (along - node["mid"]) + node["amp"] * math.sin(along / node["period"] + node["phase"])


def field_at(x, y):
    """The field a point lies in, and the nearest boundary that bounds it: (field, how far, what kind)."""
    node, near, kind = FIELDS, 1e9, "none"
    while "id" not in node:
        off = x - cut_at(node, y) if node["upright"] else y - cut_at(node, x)
        if abs(off) < near:
            near, kind = abs(off), node["kind"]
        node = node["lo"] if off < 0 else node["hi"]
    return node, near, kind


def cuts(node):
    if "id" not in node:
        yield node
        yield from cuts(node["lo"])
        yield from cuts(node["hi"])


FIELDS = split_fields(random.Random(204), WEST, SOUTH, SOLAR_W, NORTH)


def river_shift(y):
    return round(4 * math.sin(y / 31.0))


rng = random.Random(16)
paint = {}
objects = []  # (key, x, y, yaw or None[, False for a turn in quarter steps, kept on the grid])
taken = set()


def put(key, x, y, yaw=None, w=1, l=1):
    objects.append((key, x, y, yaw))
    for i in range(w):
        for j in range(l):
            taken.add((x + i, y + j))


def reserve(x0, y0, w, l):
    taken.update((x0 + i, y0 + j) for i in range(w) for j in range(l))


def ground(letter, x0, y0, w, l):
    for x in range(x0, x0 + w):
        for y in range(y0, y0 + l):
            if (x, y) in paint:
                paint[x, y] = letter


def solid(x0, y0, w, l):
    for i in range(w):
        for j in range(l):
            put("object.grey_block", x0 + i, y0 + j)


# ---- ground
fields = {}
for y in range(SOUTH, NORTH):
    for x in range(WEST, EAST):
        s = river_shift(y)
        if x >= -97:
            letter = "m"
            if RIVER_W + s <= x <= RIVER_E + s:
                letter = "w"
            elif RIVER_W + s - 3 <= x <= RIVER_E + s + 3:
                letter = "d"
        elif x >= SOLAR_W:
            letter = "d" if (x // 7 + y // 5) % 5 else "g"
        else:
            cell = (x // 32, y // 32)
            if cell not in fields:
                fields[cell] = rng.random() < 0.6
            _, edge, kind = field_at(x + .5, y + .5)
            in_town = TOWN[0] <= x < TOWN[2] and TOWN[1] <= y < TOWN[3]
            letter = "d" if not in_town and edge < {"track": 1.15, "fence": 0.55}.get(kind, 0) else "m"
        d = road_distance(x + .5, y + .5)
        if d < 2.3:
            letter = "c" if letter == "w" else "g"
        if RAIL_Y - 2 <= y <= RAIL_Y + 2:
            letter = "g"
        paint[x, y] = letter


def line_of_rail(y, x0, x1):
    for x in range(x0, x1):
        put("object.line_rail", x, y)
    for x in range(x0 + 1, x1 - 6, 8):
        put("object.line_track", x, y, yaw=0)


line_of_rail(RAIL_Y, -569, EAST)

# ---- Grainhold
line_of_rail(RAIL_Y - 4, -428, -350)                   # passing siding
ground("g", -428, RAIL_Y - 5, 78, 3)
ground("c", -424, 10, 27, 20)                          # the square
ground("c", -395, 48, 33, 3)                           # platform
ground("d", -436, 2, 86, 3)                            # the lane in front of the cottages
ground("d", -387, 10, 33, 2)

put("object.elevator", -432, 50, w=9, l=10)
put("object.water_tower", -404, 57, w=4, l=4)
put("object.station_kitchen", -392, 51, w=16, l=6)
put("object.cookfire", -394, 49)
put("object.bench", -374, 49, w=2)
put("object.hen_wagon", -372, 58, w=6, l=4)
put("object.coop_hall", -421, 30, w=10, l=10)
put("object.freight_bank", -408, 30, w=9, l=9)
put("object.seed_exchange", -395, 13, w=8, l=10)
put("object.grain_clinic", -433, 16, w=7, l=7)
for i, k in enumerate("abca"):
    put(f"object.cottage_{k}", -433 + i * 11, -8, w=8, l=8)
put("object.village_pump", -412, 17, w=3, l=3)
put("object.market_bench", -419, 14)
put("object.market_crates", -402, 27)
for p_ in [(-424, 10), (-398, 10), (-424, 28), (-398, 29), (-384, 24), (-366, 24), (-378, 5), (-432, 5)]:
    put("object.street_lamp", *p_)
for r in range(3):                                     # the allotments
    for c in range(4):
        put(f"object.bed_{['greens', 'beans', 'squash'][(r + c) % 3]}", -383 + c * 7, -16 + r * 7, w=5, l=4)
ground("d", -385, -18, 29, 23)
reserve(-386, -19, 31, 25)
reserve(-437, -10, 88, 76)

npcs = [("npc.grainhold_banker", -404, 28), ("npc.grainhold_shopkeeper", -416, 28)]
for _, nx, ny in npcs:
    taken.add((nx, ny))
flock = []

# ---- farmsteads: no two alike. Each has its own arrangement, turn and trees; positions are tiles from the farm's origin.
SIZES = {"farmhouse_a": (9, 9), "farmhouse_b": (9, 9), "barn": (10, 7), "machine_shed": (10, 7), "grain_bin": (4, 4),
         "windpump": (4, 3), "tractor_wreck": (4, 3), "hay_bales": (2, 2)}
POPLARS = ["poplar", "poplar", "poplar_old", "poplar_young"]
LEAFY = ["broadleaf", "broadleaf_round", "broadleaf_old"]
farm_rng = random.Random(31)


def build(fx, fy, key, dx, dy, turn=0):
    """A building with the south-west corner of its footprint, as turned, at (dx, dy). Turn 90 faces it west, 180 north,
    270 east."""
    w, l = SIZES[key]
    sx, sy = fx + dx, fy + dy
    ax, ay = {0: (sx, sy), 90: (sx, sy + w - 1), 180: (sx + w - 1, sy + l - 1), 270: (sx + l - 1, sy)}[turn]
    objects.append((f"object.{key}", ax, ay, (360 - turn) % 360 or None, False))  # the scene's yaw runs anticlockwise
    tw, tl = (w, l) if turn in (0, 180) else (l, w)
    reserve(sx - 1, sy - 1, tw + 2, tl + 2)


def plant(kinds, x, y):
    x, y = round(x), round(y)
    if (x, y) in taken or (x, y) not in paint or road_distance(x + .5, y + .5) < 3.5 or abs(y - RAIL_Y) < 5 or x >= SOLAR_W - 1:
        return
    objects.append((f"object.{farm_rng.choice(kinds)}", x, y, farm_rng.uniform(0, 360)))
    taken.add((x, y))


def yard(cx, cy, rx, ry, letter="d", worn=1.0):
    """Trodden ground, round-ish and ragged."""
    ph = farm_rng.uniform(0, 7)
    for x in range(int(cx - rx - 4), int(cx + rx + 5)):
        for y in range(int(cy - ry - 4), int(cy + ry + 5)):
            a = math.atan2(y - cy, x - cx)
            edge = 1 + 0.17 * math.sin(3 * a + ph) + 0.11 * math.sin(5 * a + 2 * ph)
            if ((x - cx) / rx) ** 2 + ((y - cy) / ry) ** 2 < edge ** 2 and (x, y) in paint:
                taken.add((x, y))
                if farm_rng.random() < worn:
                    paint[x, y] = letter


def clutter_yard(fx, fy, kinds, spots):
    for kind, (dx, dy) in zip(kinds, spots):
        objects.append((f"object.market_{kind}", fx + dx, fy + dy, farm_rng.uniform(0, 360)))


def paddock(x0, y0, w, l):
    for i in range(2, w, 4):
        for y in (y0, y0 + l):
            if farm_rng.random() < 0.85:
                objects.append(("object.wire_fence", x0 + i, y, farm_rng.uniform(-5, 5)))
    for j in range(2, l, 4):
        for x in (x0, x0 + w):
            if farm_rng.random() < 0.8:
                objects.append(("object.wire_fence", x, y0 + j, 90 + farm_rng.uniform(-5, 5)))
    reserve(x0, y0, w + 1, l + 1)


# 0: the old windbreak, two staggered ranks of poplars with gaps where they came down
fx, fy = -332, 96
build(fx, fy, "farmhouse_a", 0, 0)
build(fx, fy, "barn", 15, -7, 90)
build(fx, fy, "grain_bin", 11, 7)
build(fx, fy, "grain_bin", 17, 8)
build(fx, fy, "hay_bales", 6, -8)
clutter_yard(fx, fy, ["sacks", "crates", "pallets", "lantern"], [(10, 0), (11, -1), (13, 4), (6, -2)])
yard(fx + 11, fy + 1, 14, 10)
x = -9.0
while x < 28:
    if farm_rng.random() < 0.78:
        plant(POPLARS if farm_rng.random() < 0.88 else ["dead_tree"], fx + x, fy + 15 + 2.2 * math.sin(x / 7) + farm_rng.choice((0, 0, 2, 3)))
    x += farm_rng.uniform(1.6, 3.8)
for _ in range(5):
    plant(["bush", "poplar_young"], fx + farm_rng.uniform(-9, -3), fy + farm_rng.uniform(2, 15))

# 1: the orchard, rows that have lost a third of their trees
fx, fy = -304, -38
build(fx, fy, "farmhouse_b", -4, 0, 270)
build(fx, fy, "machine_shed", 9, 7)
build(fx, fy, "windpump", 22, 4)
build(fx, fy, "grain_bin", 21, 11)
clutter_yard(fx, fy, ["baskets", "baskets", "crates", "barrels", "bench"], [(7, 1), (9, -1), (12, 5), (20, 7), (6, 7)])
yard(fx + 10, fy + 5, 13, 8)
for col in range(5):
    for row in range(4):
        if farm_rng.random() < 0.7:
            plant(["broadleaf_round", "broadleaf_round", "broadleaf"] if farm_rng.random() < 0.92 else ["dead_tree"],
                  fx + 3 + col * 5 + row * 0.8 + farm_rng.uniform(-.7, .7), fy - 20 + row * 4.6 + col * 0.5 + farm_rng.uniform(-.7, .7))

# 2: the house under one very old tree
fx, fy = -424, -48
build(fx, fy, "farmhouse_a", 6, 4, 180)
build(fx, fy, "barn", -7, -11)
build(fx, fy, "hay_bales", 6, -9)
build(fx, fy, "hay_bales", 10, -11)
build(fx, fy, "grain_bin", 19, -3)
clutter_yard(fx, fy, ["bench", "barrels", "baskets", "lantern"], [(3, 8), (16, 3), (2, 6), (8, 2)])
yard(fx + 6, fy - 1, 14, 9)
plant(["broadleaf_old"], fx + 1, fy + 12)
plant(["broadleaf_old"], fx + 20, fy + 12)
plant(["broadleaf"], fx + 23, fy + 9)
for _ in range(9):
    plant(["bush"], fx + farm_rng.uniform(-8, 26), fy + farm_rng.uniform(10, 17))

# 3: the pine shelterbelt, a ragged wood against the west wind
fx, fy = -355, -47
build(fx, fy, "farmhouse_b", 10, -6, 90)
build(fx, fy, "machine_shed", -2, -4, 270)
build(fx, fy, "grain_bin", -1, 10)
build(fx, fy, "grain_bin", 4, 12)
build(fx, fy, "windpump", 20, 8)
clutter_yard(fx, fy, ["pallets", "pallets", "crates", "barrels", "sacks"], [(6, -5), (7, -7), (6, 7), (19, 5), (9, 10)])
yard(fx + 9, fy + 2, 13, 11)
for _ in range(46):
    y = farm_rng.uniform(-14, 22)
    plant(["pine", "pine", "pine_small", "dead_tree"] if farm_rng.random() < 0.9 else ["fallen_log"], fx - 7 - abs(farm_rng.gauss(0, 3.6)) + y * 0.12, fy + y)
for _ in range(10):
    plant(["pine_small", "bush"], fx + farm_rng.uniform(-6, 16), fy + farm_rng.uniform(17, 23))

# 4: nobody home. The yard has gone back to grass
fx, fy = -316, 68
build(fx, fy, "farmhouse_a", 2, 2)
build(fx, fy, "barn", 17, -7, 270)
build(fx, fy, "tractor_wreck", -4, -7)
clutter_yard(fx, fy, ["pallets", "barrels", "crates"], [(12, 1), (14, 12), (0, 0)])
yard(fx + 9, fy + 1, 14, 10, worn=0.16)
for _ in range(7):
    plant(["dead_tree"], fx + farm_rng.uniform(-10, 28), fy + farm_rng.uniform(-10, 17))
for _ in range(26):
    plant(["bush", "bush", "broadleaf", "poplar_young"], fx + farm_rng.uniform(-9, 29), fy + farm_rng.uniform(-11, 17))
weeds = {(fx + farm_rng.randint(-9, 28), fy + farm_rng.randint(-10, 16)) for _ in range(60)}
for wx, wy in sorted(weeds):
    objects.append(("object.weeds_dry", wx, wy, farm_rng.uniform(0, 360)))

# 5: the avenue, poplars down both sides of the drive
fx, fy = -434, 99
build(fx, fy, "farmhouse_b", 8, 9)
build(fx, fy, "barn", -5, 4, 90)
build(fx, fy, "grain_bin", 21, 13)
build(fx, fy, "windpump", 23, 5)
clutter_yard(fx, fy, ["sign", "crates", "sacks", "lantern", "baskets"], [(16, -18), (19, 10), (3, 8), (10, 6), (18, 7)])
yard(fx + 11, fy + 10, 15, 8)
for y in range(-24, 5):
    bend = 2.6 * math.sin(y / 9)
    for x in range(int(fx + 11 + bend), int(fx + 14 + bend)):
        if (x, fy + y) in paint:
            paint[x, fy + y] = "d"
            taken.add((x, fy + y))
for side in (-3, 4):
    y = -22.0 + farm_rng.uniform(0, 2)
    while y < 3:
        if farm_rng.random() < 0.85:
            plant(["poplar", "poplar_old", "poplar"], fx + 12 + 2.6 * math.sin(y / 9) + side, fy + y)
        y += farm_rng.uniform(3.2, 5.2)

# 6: behind its hedge, with trees grown up out of it
fx, fy = -518, 74
build(fx, fy, "farmhouse_a", -1, -1, 270)
build(fx, fy, "barn", 12, -10, 180)
build(fx, fy, "grain_bin", 15, 7)
clutter_yard(fx, fy, ["barrels", "bench", "sacks", "crates"], [(9, 6), (9, -1), (10, -5), (13, 2)])
yard(fx + 10, fy, 12, 9)
for i in range(64):
    a = i / 64 * math.tau
    if 4.3 < a < 5.1 or farm_rng.random() < 0.18:  # the way in, and where the hedge has died
        continue
    r = 1 + 0.12 * math.sin(3 * a + 1)
    plant(["bush"] * 6 + LEAFY, fx + 10 + math.cos(a) * 19 * r, fy + 0 + math.sin(a) * 15 * r)

# 7: a working yard with no time for trees: paddock, stacked bales, everything left where it was last used
fx, fy = -503, -28
build(fx, fy, "farmhouse_b", 15, 2, 90)
build(fx, fy, "machine_shed", -5, 9)
build(fx, fy, "barn", -7, -10, 90)
build(fx, fy, "grain_bin", 7, 13)
build(fx, fy, "grain_bin", 12, 15)
build(fx, fy, "tractor_wreck", 3, -6, 90)
for dx, dy in [(19, 15), (22, 15), (21, 18), (25, 16)]:
    build(fx, fy, "hay_bales", dx, dy)
clutter_yard(fx, fy, ["pallets", "barrels", "barrels", "crates", "sacks", "pallets"], [(6, 7), (2, 6), (3, 7), (12, 1), (12, 11), (9, -2)])
yard(fx + 8, fy + 3, 15, 12)
paddock(fx + 8, fy - 27, 22, 14)
plant(["broadleaf_old"], fx + 25, fy - 20)

# ---- the small things: what gets left against walls in town
prop_rng = random.Random(59)
town_props = [("crates", -422, 29), ("sacks", -411, 29), ("barrels", -410, 36), ("baskets", -417, 28), ("lantern", -419, 28),
              ("sacks", -423, 49), ("sacks", -424, 48), ("pallets", -422, 47), ("barrels", -377, 56), ("crates", -393, 49),
              ("baskets", -396, 15), ("crates", -387, 14), ("lantern", -391, 12), ("sign", -398, 24), ("barrels", -434, 15),
              ("bench", -404, 14), ("baskets", -430, -10), ("barrels", -419, -10), ("crates", -408, -10), ("sacks", -397, -10),
              ("pallets", -386, 58), ("lantern", -385, 49), ("crates", -532, 52), ("barrels", -525, 57)]
for kind, px_, py_ in town_props:
    objects.append((f"object.market_{kind}", px_, py_, prop_rng.uniform(-25, 25)))
for _ in range(220):
    px_, py_ = prop_rng.randint(-438, -352), prop_rng.randint(-10, 62)
    if paint.get((px_, py_)) == "m" and (px_, py_) not in taken:
        objects.append(("object.weeds_dry", px_, py_, prop_rng.uniform(0, 360)))

# ---- the scarecrow parliament, in a mown square of its own
ground("d", -323, -12, 25, 17)
reserve(-324, -13, 27, 19)
for row in range(3):
    for col in range(5):
        if (row, col) in ((0, 2), (2, 4)):
            continue
        put(f"object.scarecrow_{'abc'[(row + col) % 3]}", -320 + col * 4, -9 + row * 4)

put("object.combine_wreck", -346, 31, w=8, l=4)
reserve(-348, 30, 12, 7)

# ---- Last Siding, where the walkable west ends for now
line_of_rail(RAIL_Y + 4, -548, -504)

# ---- Greenhouse Seven, up its own track north of Grainhold
put("object.greenhouse_seven", -404, 80, w=24, l=10)
ground("g", -406, 76, 28, 4)
ground("d", -389, 61, 3, 16)
reserve(-407, 74, 31, 19)

# ---- the sheep that count, in a walled fold with a gap on the south
fold_x, fold_y = -568, 92
for i in range(0, 32, 4):
    put("object.drystone", fold_x + i, fold_y + 24, w=4)
    if i != 16:
        put("object.drystone", fold_x + i, fold_y, w=4)
for j in range(3, 24, 6):
    objects.append(("object.wire_fence", fold_x, fold_y + j, 90))
    objects.append(("object.wire_fence", fold_x + 32, fold_y + j, 90))
reserve(fold_x - 2, fold_y - 3, 36, 30)
sheep_rng = random.Random(77)
flock = []
for n_ in range(12):
    flock.append((f"npc.grainhold_sheep_{'abcd'[n_ % 4]}", fold_x + 3 + (n_ % 4) * 7 + sheep_rng.randint(0, 3), fold_y + 5 + (n_ // 4) * 6 + sheep_rng.randint(0, 2)))

# ---- the Western Range: four columns of hillside, and the tunnel the Line comes out of
for col in range(4):
    for row_ in range(6):
        put(f"object.range_{col}{row_}", -576 - 32 * (col + 1), -64 + 32 * row_, w=32, l=32)
taken.difference_update((x, y) for x in range(-592, -576) for y in range(RAIL_Y - 8, RAIL_Y + 8))
put("object.portal", -576, RAIL_Y - 7, w=8, l=15)
put("object.siding_hut", -530, 53, w=5, l=4)
put("object.windpump", -522, 53, w=4, l=3)
put("object.street_lamp", -524, 51)
ground("d", -534, 51, 20, 8)
ground("d", -516, 26, 82, 3)
reserve(-536, 50, 24, 10)

# ---- the Line's stops
put("object.station_grainhold", -377, 49)
put("object.station_array", -196, 49)
put("object.station_last_siding", -512, 48)

# ---- Array Halt
put("object.array_halt", -193, RAIL_Y + 3, w=14, l=6)
ground("d", -189, 20, 3, RAIL_Y - 17)
ground("c", -200, RAIL_Y + 3, 28, 2)
reserve(-200, RAIL_Y + 2, 28, 12)

# ---- the dead solar field: what stands in it besides the tables first, then the rows fill in round it
for x, y in [(-240, 84), (-150, 90), (-226, -18), (-134, -36)]:
    put("object.inverter_hut", x, y, w=5, l=4)
    ground("g", x - 2, y - 2, 9, 8)
    reserve(x - 2, y - 2, 9, 8)
    put("object.combiner", x + 6, y - 2)
    put("object.flood_mast", x - 2, y + 5)
for x, y in [(-214, 66), (-124, -8)]:
    put("object.scav_camp", x, y, w=5, l=3)
    ground("d", x - 2, y - 2, 10, 7)
    reserve(x - 2, y - 2, 10, 7)
    put("object.panel_stack", x + 6, y + 1, w=2, l=2)
for x, y in [(-176, 58), (-205, -2), (-156, 4), (-246, 30)]:
    put("object.panel_stack", x, y, w=2, l=2)
    reserve(x - 1, y - 1, 4, 4)
put("object.wreck_truck", -143, 27, w=6, l=3)
reserve(-144, 26, 8, 5)
put("object.field_sign", -100, 30, w=2)
put("object.field_sign", -268, 33, w=2)
for x in (-250, -215, -180, -145, -110):
    put("object.flood_mast", x, 15 if x > -160 else 12)

put("object.last_light", -166, -24, w=5, l=3)
reserve(-171, -30, 15, 12)

for y in range(SOUTH + 3, NORTH - 4, 6):
    for x in range(SOLAR_W + 3, SOLAR_E - 5, 6):
        if abs(y + 1 - RAIL_Y) < 7 or road_distance(x + 2.5, y + 1.5) < 5.5:
            continue
        if any((x + i, y + j) in taken for i in range(5) for j in range(3)):
            continue
        r = rng.random()
        ruin = 0.5 + 0.5 * math.sin(x * 0.047 + 1.7) * math.sin(y * 0.061 + 0.4)  # whole acres in better or worse shape
        if r < 0.04 + 0.16 * ruin:
            if rng.random() < 0.5:
                put("object.combiner", x + 2, y + 1)
            continue
        if r < 0.12 + 0.34 * ruin:
            kind = rng.choice(["solar_fallen_a", "solar_fallen_b"])
        else:
            kind = rng.choices(["solar_table_a", "solar_table_b", "solar_table_c", "solar_table_d"],
                               [4 - 3 * ruin, 1 + 2 * ruin, 1 + ruin, 1.2])[0]
        if kind.startswith("solar_table"):  # walked under, and drawn in batches
            objects.append((f"object.{kind}", x + 2, y + 1, 0))
        else:
            put(f"object.{kind}", x, y, w=5, l=3)

clutter = random.Random(23)
for y in range(SOUTH + 1, NORTH - 1):
    for x in range(SOLAR_W, SOLAR_E):
        if (x, y) in taken and clutter.random() < 0.85:
            continue
        if abs(y - RAIL_Y) < 3:
            continue
        r = clutter.random()
        near_road = road_distance(x + .5, y + .5) < 2.5
        if r < (0.015 if near_road else 0.07):
            objects.append(("object.weeds_dry", x, y, clutter.uniform(0, 360)))
        elif r < (0.025 if near_road else 0.095):
            objects.append(("object.broken_glass", x, y, clutter.uniform(0, 360)))
        elif r < (0.03 if near_road else 0.11):
            objects.append(("object.dead_cable", x, y, clutter.uniform(0, 360)))

# ---- what grows in each field: wheat (thin in places), stubble with bales left out, plough, or nothing this year
crop_rng = random.Random(41)


def crop_of(field):
    r = field["id"]
    return "wheat" if r < 0.55 else "stubble" if r < 0.74 else "furrow" if r < 0.89 else "fallow"


for y in range(SOUTH + 1, NORTH - 1, 2):
    for x in range(WEST + 3, SOLAR_W - 2, 2):
        if paint.get((x, y)) != "m":
            continue
        if any((x + i, y + j) in taken for i in (-1, 0, 1) for j in (-1, 0, 1)):
            continue
        if road_distance(x + .5, y + .5) < 3.5 or abs(y - RAIL_Y) < 5:
            continue
        field, edge, kind = field_at(x + 1, y + 1)
        if kind == "hedge" and edge < 1.6:
            continue
        crop = crop_of(field)
        ph = field["id"] * 40
        patch = math.sin(x * 0.19 + ph) * math.sin(y * 0.23 + 2 * ph) + 0.35 * math.sin((x + y) * 0.09 + ph)
        if crop == "fallow":
            if crop_rng.random() < 0.3:
                objects.append((f"object.{crop_rng.choice(['weeds_dry', 'weeds_dry', 'grass_tuft', 'bush'])}", x + crop_rng.randint(0, 1), y + crop_rng.randint(0, 1), crop_rng.uniform(0, 360)))
            continue
        if crop == "wheat" and patch < -0.62 + crop_rng.uniform(-0.1, 0.1):  # laid flat by hail, or never came up
            objects.append(("object.stubble", x, y, crop_rng.choice((0, 90, 180, 270))))
            continue
        if crop == "furrow":
            for i in (0, 1):
                for j in (0, 1):
                    if paint.get((x + i, y + j)) == "m":
                        paint[x + i, y + j] = "d"
            objects.append(("object.furrow", x, y, (0, 90)[int(field["id"] * 1000) % 2] or None))
            continue
        objects.append((f"object.{crop}", x, y, crop_rng.choice((0, 90, 180, 270))))
        if crop == "stubble" and crop_rng.random() < 0.012:
            put("object.hay_bales", x, y, w=2, l=2)

# what stands on the boundaries: hedgerows in clumps with the odd tree, fences with stretches missing
for cut in cuts(FIELDS):
    if cut["kind"] not in ("hedge", "fence"):
        continue
    along = cut["span"][0] + crop_rng.uniform(0, 4)
    while along < cut["span"][1]:
        off = cut_at(cut, along)
        x, y = (off, along) if cut["upright"] else (along, off)
        step = 4.0 if cut["kind"] == "fence" else crop_rng.uniform(1.2, 4.5)
        xi, yi = math.floor(x), math.floor(y)
        mine = abs(field_at(x, y)[1]) < 0.05  # not cut off by a later boundary
        free = (mine and WEST + 2 < xi < SOLAR_W - 2 and SOUTH + 1 < yi < NORTH - 1 and (xi, yi) not in taken
                and road_distance(x, y) > 4 and abs(yi - RAIL_Y) > 5)
        if free and cut["kind"] == "fence" and crop_rng.random() < 0.6:
            slope = cut["lean"] + cut["amp"] / cut["period"] * math.cos(along / cut["period"] + cut["phase"])
            angle = math.degrees(math.atan(slope))
            objects.append(("object.wire_fence", xi, yi, (90 + angle if cut["upright"] else -angle) + crop_rng.uniform(-3, 3)))
        elif free and cut["kind"] == "hedge" and math.sin(along * 0.11 + cut["phase"] * 3) > -0.45:
            key = crop_rng.choices(["bush", "broadleaf", "broadleaf_round", "broadleaf_old", "dead_tree", "poplar_young"], [9, 1.2, 1.4, 0.5, 0.7, 0.6])[0]
            objects.append((f"object.{key}", xi, yi, crop_rng.uniform(0, 360)))
            taken.add((xi, yi))
        along += step

# ---- bridges
put("object.rail_bridge", -88, RAIL_Y - 2, w=24, l=5)
for x in (-87, -83, -79, -75):
    for y in (23, 29):
        objects.append(("object.road_railing", x, y, 0))

# ---- trees along the river
for y in range(SOUTH + 1, NORTH - 1):
    for x in range(-97, EAST - 1):
        if paint[x, y] != "m" or (x, y) in taken or road_distance(x + .5, y + .5) < 4 or abs(y - RAIL_Y) < 5:
            continue
        if rng.random() < 0.07:
            put("object.broadleaf" if rng.random() < .6 else "object.bush", x, y)

# ---- write
out = ['[gd_scene format=3]', '',
       '[ext_resource type="Script" path="res://addons/map_export/nodes/map_area.gd" id="1"]',
       '[ext_resource type="Script" path="res://addons/map_export/nodes/map_paint.gd" id="2"]',
       '[ext_resource type="Script" path="res://addons/map_export/nodes/map_object.gd" id="3"]',
       '[ext_resource type="Script" path="res://addons/map_export/nodes/map_npc_spawn.gd" id="5"]', '',
       '[node name="TheWest" type="Node3D"]', 'script = ExtResource("1")', 'area = "the_west"', '',
       '[node name="Paint" type="Node3D" parent="."]',
       f'transform = Transform3D(1, 0, 0, 0, 1, 0, 0, 0, 1, {WEST}, 0, {-SOUTH})', 'script = ExtResource("2")']
rows = ['"' + "".join(paint[x, y] for x in range(WEST, EAST)) + '"' for y in range(NORTH - 1, SOUTH - 1, -1)]
out.append("rows = PackedStringArray(" + ", ".join(rows) + ")")
out += ['', '[node name="Objects" type="Node3D" parent="."]']
for i, (key, x, y, yaw, *grid) in enumerate(objects):
    name = key.split(".")[1] + f"_{i}"
    extra = [] if yaw is None or grid else ["loose = true"]
    c, sn = math.cos(math.radians(yaw or 0)), math.sin(math.radians(yaw or 0))
    basis = f"{c:.6f}, 0, {sn:.6f}, 0, 1, 0, {-sn:.6f}, 0, {c:.6f}"
    out += ['', f'[node name="{name}" type="Node3D" parent="Objects"]',
            f'transform = Transform3D({basis}, {x + .5}, 0, {-(y + .5)})', 'script = ExtResource("3")',
            f'key = "{key}"'] + extra
WANDER = {"npc.grainhold_farmhand": 6, "npc.grainhold_hauler": 7, "npc.grainhold_shepherd": 5, "npc.grainhold_panel_picker": 4}
npcs += [("npc.grainhold_cook", -387, 48), ("npc.grainhold_weigher", -429, 48), ("npc.grainhold_seedkeeper", -392, 10),
         ("npc.grainhold_doctor", -428, 13), ("npc.grainhold_farmhand", -408, 7), ("npc.grainhold_hauler", -384, 27),
         ("npc.grainhold_shepherd", -550, 88), ("npc.grainhold_siding_keeper", -526, 51), ("npc.grainhold_panel_picker", -208, 63)]
for dx_, dy_ in [(-232, 98), (-229, 95), (-146, 106), (-143, 103), (-238, -40), (-235, -43), (-126, -48), (-123, -45)]:
    npcs.append(("npc.feral_dog", dx_, dy_))
    WANDER["npc.feral_dog"] = 5
for rx_, ry_ in [(-437, 56), (-436, 60), (-421, 62)]:
    npcs.append(("npc.slag_rat", rx_, ry_))
    WANDER["npc.slag_rat"] = 4
for fy_ in (-28, 4, 72, 98):
    wet = [x_ for x_ in range(-100, EAST) if paint.get((x_, fy_)) == "w"]
    if wet:
        npcs.append(("npc.fishing_spot", min(wet), fy_))
npcs += flock
for i, (key, x, y) in enumerate(npcs):
    out += ['', f'[node name="Npc{i}" type="Node3D" parent="Objects"]',
            f'transform = Transform3D(1, 0, 0, 0, 1, 0, 0, 0, 1, {x + .5}, 0, {-(y + .5)})', 'script = ExtResource("5")',
            f'key = "{key}"'] + ([f"wander = {WANDER[key]}"] if key in WANDER else ["wander = 4"] if "sheep" in key else [])
OUT.write_text("\n".join(out) + "\n", encoding="utf-8", newline="\n")
print(len(objects), "objects")

# ---- the outskirts: no tunnel, and the Line carries on west
text = OUTSKIRTS.read_text(encoding="utf-8")
nodes = re.split(r"(?=\n\[node )", text)
keep = []
rails = set()
clear = ("pine", "pine_small", "bush", "boulder", "broadleaf", "dead_tree", "fallen_log", "grey_tunnel")
for node in nodes:
    if 'name="GreyHill_292"' in node:  # the mound the old tunnel went into
        continue
    k = re.search(r'key = "object\.([a-z_0-9]+)"', node)
    t = re.search(r"Transform3D\(([^)]*)\)", node)
    if k and t:
        v = [float(n) for n in t.group(1).split(",")]
        x, y = math.floor(v[9]), math.floor(-v[11])
        if k.group(1) == "line_rail" and y == RAIL_Y:
            rails.add(x)
        if k.group(1) in clear and x < -12 and RAIL_Y - 4 <= y <= RAIL_Y + 4:
            continue
        if k.group(1) in clear and x < 0 and 23 <= y <= 30:  # the road west
            continue
    keep.append(node)
head = re.search(r'path="res://addons/map_export/nodes/map_object.gd" id="([^"]+)"', text).group(1)
added = [f'\n[node name="LineWest_{-x}" type="Node3D" parent="."]\ntransform = Transform3D(1, 0, 0, 0, 1, 0, 0, 0, 1, {x + .5}, 0, {-(RAIL_Y + .5)})\nscript = ExtResource("{head}")\nkey = "object.line_rail"\n'
         for x in range(EAST, -20) if x not in rails]
if "LineWestTrack" not in text:
    added += [f'\n[node name="LineWestTrack_{-x}" type="Node3D" parent="."]\ntransform = Transform3D(1, 0, 0, 0, 1, 0, 0, 0, 1, {x + .5}, 0, {-(RAIL_Y + .5)})\nscript = ExtResource("{head}")\nkey = "object.line_track"\nloose = true\n'
              for x in range(EAST + 1, -16, 8)]

def road_west(match):
    rows_ = re.findall(r'"([^"]*)"', match.group(2))
    for r, row in enumerate(rows_):
        if 25 <= 127 - r <= 27:
            cells = list(row)
            for c in range(64 + 2):
                if cells[c] in "md":
                    cells[c] = "g"
            rows_[r] = "".join(cells)
    return match.group(1) + ", ".join(f'"{row}"' for row in rows_) + ")"


body = re.sub(r'(name="Paint".*?rows = PackedStringArray\()(.*?)\)', road_west, "".join(keep), count=1, flags=re.S)
OUTSKIRTS.write_text(body.rstrip("\n") + "\n" + "".join(added), encoding="utf-8", newline="\n")
print(len(nodes) - len(keep), "outskirts objects cleared,", len(added), "rails added")
