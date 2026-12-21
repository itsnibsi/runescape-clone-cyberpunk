"""Builds the megacity prototype kit, textures included, from the district layout.

Run: python tools/world/megacity.py
     blender --background --python tools/blender/megacity_kit.py -- client/models/city [names]

Metres, Z up, front faces -Y, origin at the middle of the footprint on the ground (these are workbench drafts, not yet
placed on tiles). Textures are generated here (numpy) and packed into each .glb as JPEG. Footprints and heights come from
layout.json, so a model cannot drift from what the layout checked. The models live in `megacity/`, one module per
family; this file lists what there is to build.
"""

import shutil
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
sys.dont_write_bytecode = True
from megacity.blocks import OTHER_SHOPS, block  # noqa: E402
from megacity.config import ONLY, TEX_DIR  # noqa: E402
from megacity.ground import ground  # noqa: E402
from megacity.landmarks import holo_koi, holo_ring, tower_corp, tower_dead, tower_far  # noqa: E402
from megacity.street import lot_things, pole, signal_dead, small_things, stall, streetlight, wires  # noqa: E402
from megacity.transit import bridge, gate, highway, monorail, station, viaduct  # noqa: E402
from megacity.vehicles import av, bus, car, train, trike, truck, van, vehicle  # noqa: E402

BUILDERS = {
    **{f"mega_{k}": (lambda k=k: block(f"mega_{k}", k, False)) for k in "abcdefgh"},
    **{f"far_{k}": (lambda k=k: block(f"mega_{k}", k, True)) for k in "abcdefgh"},
    **{f"mega_{k}_2": (lambda k=k, v=v: block(f"mega_{k}_2", k, False, v)) for k, v in OTHER_SHOPS.items()},
    "gate_road": lambda: gate("gate_road", 14.6, 8.0, 22.0, 2, 13.4), "gate_street": lambda: gate("gate_street", 8.6, 8.0, 12.0, 1, 0.0),
    "highway": lambda: highway("highway", False), "highway_broken": lambda: highway("highway_broken", True),
    "bridge_short": lambda: bridge("bridge_short", 61), "bridge_long": lambda: bridge("bridge_long", 62),
    "tower_dead": tower_dead, "tower_corp": tower_corp,
    "tower_far": lambda: tower_far("tower_far", 101), "tower_far_b": lambda: tower_far("tower_far_b", 102),
    "tower_far_c": lambda: tower_far("tower_far_c", 103),
    "viaduct": lambda: viaduct(False), "viaduct_fallen": lambda: viaduct(True),
    "stall_food": lambda: stall("stall_food", "tarp_ochre", "board_noodle", 15),
    "stall_parts": lambda: stall("stall_parts", "tarp_blue", "board_repair", 16),
    "streetlight": streetlight, "pole": pole, "signal_dead": signal_dead,
    "wreck_car": lambda: vehicle("wreck_car", 4.4, 1.9, "iron_blue", 1.2, 17),
    "wreck_bus": lambda: vehicle("wreck_bus", 10.8, 2.5, "iron_red", 1.9, 18),
    "holo_koi": holo_koi, "holo_ring": holo_ring,
    "car_hatch": lambda: car("car_hatch", "car_blue", "hatch", 1), "car_sedan": lambda: car("car_sedan", "car_cream", "sedan", 2),
    "car_sport": lambda: car("car_sport", "car_red", "sport", 3), "car_old": lambda: car("car_old", "car_black", "sedan", 4),
    "car_green": lambda: car("car_green", "car_teal", "hatch", 5),
    "van": lambda: van("van", "car_grey", 6), "van_food": lambda: van("van_food", "car_green", 7),
    "taxi": lambda: van("taxi", "car_yellow", 8, True), "truck": lambda: truck("truck", 9), "truck_b": lambda: truck("truck_b", 10),
    "bus": lambda: bus("bus", 11), "trike": lambda: trike("trike", 12),
    "av": lambda: av("av", "car_black", 13), "av_police": lambda: av("av_police", "car_cream", 14),
    "train": lambda: train("train", 15), "monorail": monorail, "station": station,
    "lot": lot_things, "small": small_things, "ground": ground, "ground_game": lambda: ground("ground_game", 0.03), "wires": wires,
}

for key, build in BUILDERS.items():
    if not ONLY or key in ONLY:
        build()
        print("built", key)

# The textures are packed into each model; the loose copies are only the way there.
shutil.rmtree(TEX_DIR, ignore_errors=True)
