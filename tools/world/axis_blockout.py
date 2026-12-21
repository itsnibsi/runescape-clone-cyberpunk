"""The grey blockout of the Axis, to walk on the workbench before anything goes into the game.

    python tools/world/axis_blockout.py
    godot --path client res://workbench.tscn -- --set=axis.json --walk

The massing is `city_grand.py`'s. Writes plain glTF files to client/models/blockout/ and the set axis.json.
The buildings round the gate and the Procession are a file each, so the cutaway can sink one at a time.
"""

import json
import math
import struct
from pathlib import Path

import city_grand as city

ROOT = Path(__file__).resolve().parents[2]
MODELS = ROOT / "client/models/blockout"
SET = ROOT / "client/workbench_sets/axis.json"
EAST, SOUTH = 40, 310  # where the city's (0, 0) stands on the bench, so the walk grid starts at zero

# name: (linear colour, emission)
PAINT = {
    "concrete": ((0.22, 0.22, 0.22), 0.0), "dark": ((0.09, 0.09, 0.09), 0.0), "shanty": ((0.30, 0.26, 0.22), 0.0),
    "ground": ((0.12, 0.12, 0.12), 0.0), "paving": ((0.30, 0.30, 0.30), 0.0), "road": ((0.035, 0.035, 0.035), 0.0),
    "window": ((0.34, 0.33, 0.30), 0.35), "rail": ((0.02, 0.02, 0.02), 0.0),
    "zebra": ((0.55, 0.55, 0.55), 0.1),
}


class Mesh:
    def __init__(self):
        self.parts = {}  # paint -> [(position, normal), ...], three to a triangle

    def face(self, paint, points, out):
        """A convex face, turned to look along `out`."""
        a, b, c = points[0], points[1], points[2]
        u, v = [b[i] - a[i] for i in range(3)], [c[i] - a[i] for i in range(3)]
        cross = (u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0])
        if sum(cross[i] * out[i] for i in range(3)) < 0:
            points = points[::-1]
        length = math.hypot(*out)
        normal = tuple(n / length for n in out)
        part = self.parts.setdefault(paint, [])
        for i in range(1, len(points) - 1):
            part += [(points[0], normal), (points[i], normal), (points[i + 1], normal)]

    def prism(self, poly, base, top, paint, windows=False, doors=False):
        cx = sum(p[0] for p in poly) / len(poly)
        cz = sum(p[1] for p in poly) / len(poly)
        self.face(paint, [(x, top, z) for x, z in poly], (0, 1, 0))
        if base > 0:
            self.face(paint, [(x, base, z) for x, z in poly], (0, -1, 0))
        for a, b in zip(poly, poly[1:] + poly[:1]):
            nx, nz = b[1] - a[1], a[0] - b[0]
            if nx * ((a[0] + b[0]) / 2 - cx) + nz * ((a[1] + b[1]) / 2 - cz) < 0:
                nx, nz = -nx, -nz
            length = math.hypot(nx, nz)
            nx, nz = nx / length, nz / length
            self.face(paint, [(a[0], base, a[1]), (b[0], base, b[1]), (b[0], top, b[1]), (a[0], top, a[1])], (nx, 0, nz))
            span = math.dist(a, b)

            def pane(t0, t1, y0, y1, colour):
                p, q = [(a[0] + (b[0] - a[0]) * t + nx * 0.06, a[1] + (b[1] - a[1]) * t + nz * 0.06) for t in (t0, t1)]
                self.face(colour, [(p[0], y0, p[1]), (q[0], y0, q[1]), (q[0], y1, q[1]), (p[0], y1, p[1])], (nx, 0, nz))

            if windows:  # a floor every 4 m: the thing that gives the size away
                bays = max(1, int(span / 4))
                floor = max(base + 1.2, 6.0 if base == 0 else base + 1.2)
                while floor < top - 2.5:
                    for k in range(bays):
                        pane((k + 0.3) / bays, (k + 0.65) / bays, floor, floor + 1.1, "window")
                    floor += 4.0
            if doors and base == 0 and span > 6:
                bays = max(1, int(span / 9))
                for k in range(bays):
                    mid = (k + 0.5) / bays
                    pane(mid - 0.7 / span, mid + 0.7 / span, 0.0, 2.6, "dark")

    def save(self, path):
        blob, views, accessors, primitives, materials = bytearray(), [], [], [], []
        for paint, vertices in self.parts.items():
            colour, glow = PAINT[paint]
            material = {"name": paint, "pbrMetallicRoughness": {"baseColorFactor": [*colour, 1], "metallicFactor": 0,
                                                              "roughnessFactor": 0.95}}
            if glow:
                material["emissiveFactor"] = [glow * c for c in colour]
            materials.append(material)
            attributes = {}
            for which, name in enumerate(("POSITION", "NORMAL")):
                data = [v[which] for v in vertices]
                views.append({"buffer": 0, "byteOffset": len(blob), "byteLength": 12 * len(data), "target": 34962})
                for point in data:
                    blob += struct.pack("<3f", *point)
                accessor = {"bufferView": len(views) - 1, "componentType": 5126, "count": len(data), "type": "VEC3"}
                if name == "POSITION":
                    accessor["min"] = [min(p[i] for p in data) for i in range(3)]
                    accessor["max"] = [max(p[i] for p in data) for i in range(3)]
                attributes[name] = len(accessors)
                accessors.append(accessor)
            primitives.append({"attributes": attributes, "material": len(materials) - 1})
        doc = {"asset": {"version": "2.0"}, "scene": 0, "scenes": [{"nodes": [0]}], "nodes": [{"mesh": 0, "name": path.stem}],
               "meshes": [{"primitives": primitives}], "materials": materials, "accessors": accessors,
               "bufferViews": views, "buffers": [{"byteLength": len(blob)}]}
        head = json.dumps(doc, separators=(",", ":")).encode()
        head += b" " * (-len(head) % 4)
        path.write_bytes(struct.pack("<4sII", b"glTF", 2, 28 + len(head) + len(blob)) + struct.pack("<I4s", len(head), b"JSON")
                         + head + struct.pack("<I4s", len(blob), b"BIN\0") + bytes(blob))


def ground():
    import axis_plan as plan  # it imports this module, so not at the top

    m = Mesh()

    def slab(poly, y, paint):
        m.face(paint, [(x, y, z) for x, z in poly], (0, 1, 0))

    slab(city.rect(-EAST, -SOUTH, 440 - EAST, SOUTH), 0.0, "ground")
    slab(city.PROCESSION, 0.02, "paving")
    for line in plan.ROADS.values():  # the roads and crossings are the traffic plan's
        for (ax, az), (bx, bz) in zip(line, line[1:]):
            length = math.dist((ax, az), (bx, bz))
            ox, oz = -(bz - az) / length * plan.ROAD_HALF, (bx - ax) / length * plan.ROAD_HALF
            slab([(ax + ox, az + oz), (bx + ox, bz + oz), (bx - ox, bz - oz), (ax - ox, az - oz)], 0.03, "road")
        for x, z in line:  # closes the notch at each bend
            slab(city.octagon(x, z, plan.ROAD_HALF), 0.03, "road")
    for x, z, way in plan.zebras():
        c, s = math.cos(way), math.sin(way)
        for k in range(-3, 4):  # stripes lie along the road, side by side across it
            slab([(x + c * u - s * (k * 1.2 + v), z + s * u + c * (k * 1.2 + v))
                  for u, v in ((-2, -0.3), (2, -0.3), (2, 0.3), (-2, 0.3))], 0.05, "zebra")
    for x in range(-40, 30, 2):
        slab(city.rect(x, -1.3, x + 0.5, 1.3), 0.05, "rail")
    for z in (-0.72, 0.72):
        slab(city.rect(-40, z - 0.08, 30, z + 0.08), 0.08, "rail")
    return m


def groups():
    """name -> the solids in it. Names starting with "keep" are never sunk by the cutaway."""
    out = {}
    for poly, base, top, kind in city.SOLIDS + city.SHANTY:
        cx = sum(p[0] for p in poly) / len(poly)
        cz = sum(p[1] for p in poly) / len(poly)
        side = "north" if cz < 0 else "south"
        if kind == "spire":
            name = "keep_spire"
        elif kind in ("mast", "deck") or base > 0 or abs(cz) > 60 or cx > 190 or kind in ("wall", "tower"):
            name = "keep_far"
        elif kind == "arcade":
            name = f"arcade_{side}"
        else:
            name = f"near_{round(cx)}_{side}"
        out.setdefault(name, []).append((poly, base, top, kind))
    return out


def blocked():
    """Every square metre something solid stands on, as runs."""
    cells = set()
    for poly, base, _, _ in city.SOLIDS + city.SHANTY:
        if base > 2.5:
            continue
        for z in range(math.floor(min(p[1] for p in poly)), math.ceil(max(p[1] for p in poly))):
            y = z + 0.5
            cuts = sorted(a[0] + (y - a[1]) / (b[1] - a[1]) * (b[0] - a[0])
                          for a, b in zip(poly, poly[1:] + poly[:1]) if (a[1] > y) != (b[1] > y))
            for x0, x1 in zip(cuts[::2], cuts[1::2]):
                cells |= {(x, z) for x in range(math.ceil(x0 - 0.5), math.floor(x1 - 0.5) + 1)}
    runs = []
    for x, z in sorted(cells, key=lambda c: (c[1], c[0])):
        if runs and runs[-1][3] == z + 1 + SOUTH and runs[-1][2] == x + EAST:
            runs[-1][2] += 1
        else:
            runs.append([x + EAST, z + SOUTH, x + EAST + 1, z + 1 + SOUTH])
    return runs


def main():
    MODELS.mkdir(parents=True, exist_ok=True)
    for old in MODELS.glob("*.glb"):
        old.unlink()
    items, keep = [], []
    floor = ground()
    floor.save(MODELS / "keep_ground.glb")
    keep.append(0)
    items.append("keep_ground")
    for name, solids in sorted(groups().items()):
        m = Mesh()
        for poly, base, top, kind in solids:
            paint = "shanty" if kind == "shanty" else "dark" if kind in ("mast", "wall", "deck") else "concrete"
            m.prism(poly, base, top, paint, windows=kind in ("block", "spire", "gate"),
                    doors=kind in ("block", "gate", "arcade", "shanty"))
        m.save(MODELS / f"{name}.glb")
        if name.startswith("keep"):
            keep.append(len(items))
        items.append(name)
    lights = [[x + EAST, 7.0, side * 13 + SOUTH, "#ffd2a0", 3.0, 22.0] for x in range(62, 186, 18) for side in (-1, 1)]
    lights += [[x + EAST, 14.0, SOUTH, "#dfe6ff", 2.5, 34.0] for x in (8, 48, 188)]
    SET.write_text(json.dumps({
        "look": "night",
        "view": [160, SOUTH, -90, 28, 220],
        "walk": {"start": [EAST + 8, SOUTH], "size": [440, 620], "blocked": blocked(), "keep": keep,
                 "yaw": -90, "distance": 6, "look_up_pitch": -32, "look_up_height": 4.2},
        "items": [{"model": f"blockout/{n}.glb", "at": [EAST, SOUTH]} for n in items],
        "lights": lights,
    }, separators=(",", ":")), encoding="utf8")
    size = sum(f.stat().st_size for f in MODELS.glob("*.glb"))
    print(f"{len(items)} models, {size / 1e6:.1f} MB")


if __name__ == "__main__":
    main()
