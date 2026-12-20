"""The City district as the game has it, from the same layout the workbench shows.

Run by `megacity.py`. Writes what the client draws (`client/models/city/district.json`), what the map generator builds
(`client/tools/city_map.json`, read by `make_city.gd`) and the object definitions (`content/data/objects/city.toml`).
Game tiles: x = WEST + east, y = NORTH - south - 1, so the Line's track (y 46) runs on into Founders Road.
"""

import json
import math

WEST, NORTH = 896, 101
PLAZA = (884, 40, 896, 58)  # tiles: x0, y0, x1, y1 (ends excluded), where the Line stops
BOARD = (890, 49)

# model -> (object key stem, name, examine, options). Models not listed only block.
NAMED = {
    "mega_a": ("tenement", "Tenement block", "Forty floors of the same flat, lived in forty different ways.", []),
    "mega_b": ("hive", "Capsule hive", "Rooms by the night, the week, or until the card declines.", []),
    "mega_c": ("spire", "Corporate spire", "Brass fins on the outside, so the inside feels deserved.", []),
    "mega_d": ("stacks", "Container stacks", "Freight that never left. The doors have numbers and doormats.", []),
    "mega_e": ("estate", "Authority estate", "Poured for heroes. Heroes were not consulted.", []),
    "mega_f": ("drums", "Round hotel", "Every room is curved. So is the bill.", []),
    "mega_g": ("works", "Old works", "It made something once. The tenants make do.", []),
    "mega_h": ("market_tower", "Market tower", "Forty floors of other people's repairs, stacked.", []),
    "tower_dead": ("dead_tower", "Dead tower", "Stripped from the thirtieth floor up. Someone is still going higher.", []),
    "tower_corp": ("head_office", "Head office", "The lobby is cyan and empty. You are not on the list.", []),
    "stall_food": ("food_stall", "Food stall", "The pot has not been emptied since it was first filled. It is better for it.", []),
    "stall_parts": ("parts_stall", "Parts stall", "Trays of boards, sorted by how likely they are to work.", []),
    "vending": ("vending", "Vending machine", "Sells a ration bar and a firm opinion about exact change.", ["Buy"]),
    "terminal": ("terminal", "City terminal", "The City Authority would like a word. It has many.", ["Read"]),
    "billboard": ("billboard", "Advertising screen", "It knows you are looking. It bills someone for it.", ["Watch"]),
    "bench": ("bench", "Bench", "Divided by armrests, so nobody gets comfortable for free.", []),
    "bin": ("bin", "Litter bin", "Somebody has been through it, professionally.", []),
    "hydrant": ("hydrant", "Hydrant", "Capped, sealed and metered.", []),
    "dumpster": ("skip", "Skip", "One household's end, another's beginning.", []),
    "substation_yard": ("substation", "Substation", "Hums. The fence sign explains what the hum will do to you.", []),
    "water_tank": ("water_tank", "Water tank", "Tidewell water, ninety-nine per cent clean by their count.", []),
    "generator": ("generator", "Generator", "Unlicensed, unmuffled, undeniably on.", []),
    "streetlight": ("lamp", "Street lamp", "One of the few things the Authority still pays for.", []),
    "pole": ("pole", "Power pole", "More taps on it than it has wires.", []),
}


def tile(x, z):
    return WEST + math.floor(x), NORTH - math.floor(z) - 1


def tiles_in(box):
    """The tiles whose middle lies in a box of the set, as (x0, y0, width, length)."""
    x0, z0, x1, z1 = box
    xs = [x for x in range(math.floor(x0), math.ceil(x1)) if x0 - 0.1 <= x + 0.5 <= x1 + 0.1]
    zs = [z for z in range(math.floor(z0), math.ceil(z1)) if z0 - 0.1 <= z + 0.5 <= z1 + 0.1]
    if not xs:
        xs = [math.floor((x0 + x1) / 2)]
    if not zs:
        zs = [math.floor((z0 + z1) / 2)]
    return WEST + xs[0], NORTH - zs[-1] - 1, len(xs), len(zs)


def objects(mc, d):
    """`(placed, defs, solid)`: every map object, the definitions they need and the tiles they fill."""
    placed, defs, solid = [], {}, set()

    def put(key, x, y, rot=0):
        placed.append([key, x, y, rot])

    def fill(key, x, y, w, l, name=None, examine=None, options=()):
        cells = {(x + i, y + j) for i in range(w) for j in range(l)}
        if cells <= solid:
            return
        solid.update(cells)
        defs.setdefault(key, (w, l, name, examine, options))
        put(key, x, y)

    named_boxes = []
    for item in d.items:
        spec = NAMED.get(item["model"])
        kind = mc.CATALOG[item["model"]]["kind"]
        if spec is None or kind in ("flat", "skyline", "viaduct", "elevated"):
            continue
        box = mc.footprint(item)
        named_boxes.append(box)
        if box[0] >= mc.SIZE[0] or box[2] <= 0:
            continue
        box = (max(box[0], 0), max(box[1], 0), min(box[2], mc.SIZE[0]), min(box[3], mc.SIZE[1]))
        x, y, w, l = tiles_in(box)
        stem, name, examine, options = spec
        if options:  # one key each, so scripts have one name to answer to
            fill(f"object.city_{stem}", x, y, 1, 1, name, examine, options)
            for i, j in [(i, j) for i in range(w) for j in range(l) if i or j]:
                fill("object.city_block", x + i, y + j, 1, 1)
        else:
            fill(f"object.city_{stem}_{w}x{l}", x, y, w, l, name, examine)
    # Whatever else is in the way (piers, fences, clutter) only blocks.
    for box in mc.walk(d)["blocked"]:
        if not (0 <= (box[0] + box[2]) / 2 < mc.SIZE[0] and 0 <= (box[1] + box[3]) / 2 < mc.SIZE[1]):
            continue  # piers that run on beyond the district stand where nobody walks
        if any(math.dist(box[:2], other[:2]) < 0.1 and math.dist(box[2:], other[2:]) < 0.1 for other in named_boxes):
            continue
        x, y, w, l = tiles_in(box)
        for i in range(w):
            for j in range(l):
                if (x + i, y + j) not in solid:
                    fill("object.city_block", x + i, y + j, 1, 1)

    # Guard rails along the kerbs of the two main roads: the road is crossed at the zebras and nowhere else.
    def on(box, x, z):
        return box[0] <= x <= box[2] and box[1] <= z <= box[3]

    zebras = mc.CROSSINGS
    founders, cistern = mc.CARRIAGEWAYS[0]["rect"], mc.CARRIAGEWAYS[1]["rect"]
    lanes = [c["rect"] for c in mc.CARRIAGEWAYS[2:]]
    for x in range(0, int(mc.SIZE[0])):
        if cistern[0] <= x + 0.5 <= cistern[2] or any(z[0] <= x + 0.5 <= z[2] and z[3] - z[1] > 8 for z in zebras):
            continue
        put("object.city_rail", WEST + x, tile(x, founders[1])[1], 0)
        put("object.city_rail", WEST + x, tile(x, founders[3] - 1)[1], 2)
    for z in range(0, int(mc.SIZE[1])):
        mid = z + 0.5
        if founders[1] <= mid <= founders[3] or any(lane[1] <= mid <= lane[3] for lane in lanes):
            continue
        if any(c[1] <= mid <= c[3] and c[2] - c[0] <= 8 for c in zebras):
            continue
        put("object.city_rail", WEST + int(cistern[0]), tile(cistern[0], z)[1], 1)
        put("object.city_rail", WEST + int(cistern[2]) - 1, tile(cistern[2], z)[1], 3)
    return placed, defs, solid


def object_toml(defs):
    out = ["# The City district. Generated by `tools/world/megacity.py` from its layout: edit the names there.",
           "# The district is drawn by the client from `models/city/district.json`; these say what blocks and what can be",
           "# looked at, so their models are unseen boxes. Names and examines are placeholders.", "",
           "[object.city_rail]", 'model = "world/bridge_rail.tscn"', 'category = "walls"', 'name = "Guard rail"',
           'examine = "Between you and the traffic, and losing."', 'shape = "wall"', ""]
    for key, (w, l, name, examine, options) in sorted(defs.items()):
        out.append(f"[{key}]")
        # A blocker has no model at all: the client batches unnamed models and would draw a hidden box.
        out.append(f'model = "city/spot/{w}x{l}.tscn"' if name else 'model = "line/none.tscn"')
        out.append('category = "buildings"')
        if name:
            out.append(f"name = {json.dumps(name)}")
            out.append(f"examine = {json.dumps(examine)}")
        if options:
            out.append(f"options = {json.dumps(list(options))}")
        if w > 1:
            out.append(f"width = {w}")
        if l > 1:
            out.append(f"length = {l}")
        if w > 4 or l > 4:
            out.append("blocks_projectiles = true")
        out.append("")
    return "\n".join(out)


def spot(w, l):
    """An unseen box over a footprint, which is what a click on the building finds."""
    high = 4.0 if max(w, l) > 4 else 1.8
    return f"""[gd_scene format=3]

[sub_resource type="BoxMesh" id="1"]
size = Vector3({w - 0.1}, {high}, {l - 0.1})

[node name="Spot" type="Node3D"]

[node name="Box" type="MeshInstance3D" parent="."]
transform = Transform3D(1, 0, 0, 0, 1, 0, 0, 0, 1, {(w - 1) / 2}, {high / 2}, {-(l - 1) / 2})
visible = false
mesh = SubResource("1")
"""


# Who is about: (key, set east, set south, wander) for those who keep a spot, routes for those who walk a beat.
PEOPLE = [
    ("npc.city_warden", -6, 49, 2), ("npc.city_porter", -4, 45, 3), ("npc.city_teller", 122, 45, 0),
    ("npc.city_medic", 88, 45, 1), ("npc.city_cook", 11, 77, 0), ("npc.city_fixer", 11, 29, 0),
    ("npc.city_tailor", 11, 14, 0), ("npc.city_toolman", 11, 89, 0), ("npc.city_busker", 55, 45, 1),
    ("npc.city_clerk", 101, 64, 2), ("npc.city_child", 41, 64, 4), ("npc.city_sweeper", 75, 64, 5),
    ("npc.city_watcher", 58, 66, 2), ("npc.city_runner", 30, 11, 6), ("npc.city_tenant", 50, 11, 5),
    ("npc.city_tenant", 80, 99, 6), ("npc.city_resident", 30, 99, 6), ("npc.city_resident", 115, 64, 4),
    ("npc.city_suit", 110, 45, 4), ("npc.city_suit", 78, 46, 3),
]
BEATS = [
    ("npc.city_commuter", [(2, 46), (55, 46)]), ("npc.city_commuter", [(72, 46), (122, 46)]),
    ("npc.city_resident", [(4, 63), (55, 63)]), ("npc.city_suit", [(72, 63), (122, 63)]),
    ("npc.city_commuter", [(58, 14), (58, 40)]), ("npc.city_tenant", [(68, 14), (68, 40)]),
    ("npc.city_resident", [(58, 70), (58, 96)]), ("npc.city_commuter", [(68, 70), (68, 96)]),
    ("npc.city_runner", [(57, 46), (57, 63)]), ("npc.city_tenant", [(19, 11), (56, 11)]),
    ("npc.city_porter", [(11, 3), (11, 40)]), ("npc.city_porter", [(11, 68), (11, 98)]),
]


def nearest_free(cell, solid):
    """The free tile closest to the one wanted."""
    for reach in range(6):
        for dx in range(-reach, reach + 1):
            for dy in range(-reach, reach + 1):
                at = (cell[0] + dx, cell[1] + dy)
                if at not in solid:
                    return at
    raise SystemExit(f"no free tile near {cell}")


def people(solid, faults):
    out = []
    for key, x, z, wander in PEOPLE:
        at = nearest_free(tile(x, z), solid)
        out.append({"key": key, "x": at[0], "y": at[1], "wander": wander, "route": []})
    for key, stops in BEATS:
        cells = [nearest_free(tile(x, z), solid) for x, z in stops]
        for (ax, ay), (bx, by) in zip(cells, cells[1:]):
            steps = max(abs(bx - ax), abs(by - ay))
            hit = [(ax + (bx - ax) * i // steps, ay + (by - ay) * i // steps) for i in range(steps + 1)]
            if sum(c in solid for c in hit) > steps // 2:
                faults.append(f"{key}'s beat is mostly inside things: {(ax, ay)} to {(bx, by)}")
        out.append({"key": key, "x": cells[0][0], "y": cells[0][1], "wander": 0, "route": cells[1:]})
    return out


def client_life(mc, d, life):
    """The workbench's life, cut to what the game needs: no traffic where the Line comes in, nobody standing about."""
    lanes = []
    for lane in life["lanes"]:
        lane = dict(lane)
        a, b = list(lane["a"]), list(lane["b"])
        if a[1] < 1.0 and a[2] == b[2]:  # Founders Road starts and ends at the district's west edge
            if a[0] < 0:
                if "stop" in lane:
                    lane["stop"] += a[0]
                a[0] = 0
            if b[0] < 0:
                b[0] = 0
        lane["a"], lane["b"] = a, b
        lanes.append(lane)
    crossings = [list(c) for c in mc.CROSSINGS]
    return {**life, "lanes": lanes, "standing": [], "crossings": crossings, "footway": 0.03}


def write(mc, d, set_data, life):
    placed, defs, solid = objects(mc, d)
    faults = []
    folk = people(solid | {BOARD}, faults)
    items = [dict(i) for i in set_data["items"]]
    items[0] = {"model": "city/ground_game.glb", "at": [0, 0]}
    district = {"west": WEST, "north": NORTH, "size": [int(mc.SIZE[0]), int(mc.SIZE[1])], "items": items,
                "lights": set_data["lights"], "life": client_life(mc, d, life)}
    (mc.OUT_DIR / "district.json").write_text(json.dumps(district, separators=(",", ":")), encoding="utf8")

    ground = [["concrete", WEST, NORTH - int(mc.SIZE[1]), int(mc.SIZE[0]), int(mc.SIZE[1])]]
    for road in mc.CARRIAGEWAYS:
        x0, z0, x1, z1 = road["rect"]
        ground.append(["gravel", WEST + int(x0), NORTH - int(z1), int(x1 - x0), int(z1 - z0)])
    ground.append(["concrete", PLAZA[0], PLAZA[1], PLAZA[2] - PLAZA[0], PLAZA[3] - PLAZA[1]])
    # The Line crosses the flooded flats on a causeway from the end of the old road.
    ground += [["water", 576, 36, PLAZA[0] - 576, 22], ["gravel", 576, 44, PLAZA[0] - 576, 5]]
    rails = [["object.rail", x, 46, 0] for x in range(576, BOARD[0] + 6)]
    station = [["object.station_city", BOARD[0], BOARD[1], 0]]
    city_map = {"ground": ground, "objects": rails + station + placed, "npcs": folk}
    (mc.ROOT / "client/tools/city_map.json").write_text(json.dumps(city_map, separators=(",", ":")), encoding="utf8")
    (mc.ROOT / "content/data/objects/city.toml").write_text(object_toml(defs), encoding="utf8", newline="\n")
    spots = mc.OUT_DIR / "spot"
    spots.mkdir(exist_ok=True)
    wanted = {f"{w}x{l}.tscn": spot(w, l) for w, l, name, *_ in defs.values() if name}
    for old in spots.glob("*.tscn"):
        if old.name not in wanted:
            old.unlink()
    for name, text in wanted.items():
        (spots / name).write_text(text, encoding="utf8", newline="\n")
    print(f"game: {len(placed)} objects, {len(defs)} definitions, {len(folk)} people")
    return faults
