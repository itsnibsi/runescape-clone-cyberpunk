"""The City's old buildings (client/models/axis/city.glb): repaints their walls and windows, and hangs depth on them.

The generator that made the file is gone, so this edits it in place. It can be run again: what it added before is
dropped first. The added boxes use the file's own materials, so the district's cut-away still sinks them with their
building.

    python tools/art/city_facades.py
"""

import io
import json
import random
import struct
import zlib
from array import array
from pathlib import Path

from PIL import Image, ImageDraw, ImageFilter

ROOT = Path(__file__).resolve().parents[2]
AXIS = ROOT / "client/models/axis"
GLB = AXIS / "city.glb"
DISTRICT = ROOT / "client/models/city/district.json"
S = 512
# The walkable ground in the model's own axes: {0: x from, to; 2: z from, to}.
WALKED = {0: (0.0, 192.0), 2: (-17.0, 47.0)}

# wall, columns, rows, window width and height as shares of a cell, kind of glazing, masonry courses
STYLES = {
    "brick": ("#3B2D2B", 6, 8, 0.50, 0.60, "sash", True),
    "ochre": ("#40372A", 6, 8, 0.46, 0.62, "pair", False),
    "grey": ("#3A3F45", 6, 8, 0.60, 0.54, "sash", False),
    "black": ("#10141A", 8, 8, 0.90, 0.78, "plain", False),
    "bronze": ("#2C251F", 5, 8, 0.74, 0.56, "pair", False),
    "loft": ("#292828", 4, 5, 0.80, 0.72, "grid", True),
    "hive": ("#302A28", 8, 8, 0.56, 0.56, "mixed", False),
    "capsule": ("#4A4B47", 8, 8, 0.58, 0.48, "plain", False),
    "ribbon": ("#474A45", 4, 8, 0.96, 0.38, "grid", False),
    "slit": ("#2E3136", 8, 8, 0.22, 0.66, "plain", False),
    "teal": ("#1B3034", 8, 4, 0.46, 0.78, "sash", False),
    "white": ("#5B5F61", 4, 8, 0.74, 0.46, "pair", False),
    "bunker": ("#3E3D38", 4, 8, 0.48, 0.42, "sash", False),
}
LIGHT = ["#FFBE73", "#FFBE73", "#E8913C", "#E8913C", "#FFD9A8", "#A9D3E8", "#A9D3E8", "#C4E4C2", "#B46AD0"]


def rgb(h, k=1.0):
    return tuple(min(255, int(int(h[i:i + 2], 16) * k)) for i in (1, 3, 5))


def grain(im, rng, strength):
    """Blotches and speckle, the same on both edges so the picture still tiles."""
    for size, share in ((32, 1.0), (256, 0.6)):
        noise = Image.frombytes("L", (size, size), bytes(rng.randrange(256) for _ in range(size * size)))
        noise = noise.resize((S, S), Image.BICUBIC)
        dark = Image.new("RGB", (S, S), (0, 0, 0))
        im = Image.composite(dark, im, noise.point(lambda v: int(max(0, v - 128) * strength * share)))
    return im


def facade(name, wall, cols, rows, wf, hf, kind, courses):
    rng = random.Random(zlib.crc32(name.encode()))
    im = Image.new("RGB", (S, S), rgb(wall))
    lit = Image.new("RGB", (S, S))
    d, dl = ImageDraw.Draw(im), ImageDraw.Draw(lit)
    cw, ch = S / cols, S / rows
    if courses:
        for y in range(0, S, 8):
            d.line([0, y, S, y], fill=rgb(wall, 0.72))
            for x in range((y // 8 % 2) * 9, S, 18):
                d.line([x, y, x, y + 8], fill=rgb(wall, 0.8))
    im = grain(im, rng, 0.9)
    d = ImageDraw.Draw(im)
    for c in range(cols):  # a shallow pilaster between columns: a lit edge and its shadow
        x = int(c * cw)
        if c % 2 == 0:
            d.rectangle([x, 0, x + 5, S], fill=rgb(wall, 1.12))
            d.rectangle([x + 6, 0, x + 9, S], fill=rgb(wall, 0.55))
    for r in range(rows):  # the floor slab
        y = int(r * ch)
        d.rectangle([0, y, S, y + 3], fill=rgb(wall, 1.3))
        d.rectangle([0, y + 4, S, y + 8], fill=rgb(wall, 0.45))
    for r in range(rows):
        for c in range(cols):
            w, h = cw * wf, ch * hf
            if kind == "mixed":
                w, h = w * rng.uniform(0.65, 1.15), h * rng.uniform(0.6, 1.1)
            x0, y0 = int(c * cw + (cw - w) / 2), int(r * ch + (ch - h) / 2 + 2)
            x1, y1 = int(x0 + w), int(y0 + h)
            d.rectangle([x0 - 3, y0 - 3, x1 + 2, y1 + 2], fill=rgb(wall, 0.4))  # the reveal
            d.rectangle([x0 - 2, y1 + 1, x1 + 3, y1 + 4], fill=rgb(wall, 1.35))  # the sill
            on = rng.random() < 0.2
            boarded = not on and rng.random() < 0.05
            glass = rgb("#141B23", rng.uniform(0.7, 1.35))
            d.rectangle([x0, y0, x1, y1], fill=rgb("#4A3A2C") if boarded else glass)
            if not boarded and w > 14:
                d.polygon([(x0, y0 + h * 0.7), (x0 + w * 0.45, y0), (x0 + w * 0.7, y0), (x0, y1)], fill=rgb("#1B2530"))
            if on:
                colour = rng.choice(LIGHT)
                k = rng.uniform(0.45, 1.0)
                d.rectangle([x0, y0, x1, y1], fill=rgb(colour, k * 0.55))
                dl.rectangle([x0, y0, x1, y1], fill=rgb(colour, k))
                dl.rectangle([x0, y0, x1, y0 + h * 0.18], fill=rgb(colour, k * 0.55))
                if rng.random() < 0.3:  # somebody's shelf, or somebody
                    px = x0 + rng.uniform(0.15, 0.6) * w
                    for layer in (d, dl):
                        layer.rectangle([px, y1 - h * 0.45, px + w * 0.22, y1], fill=rgb(colour, k * 0.25))
            if boarded:
                for i in range(3):
                    d.line([x0, y0 + h * (i + 0.5) / 3, x1, y0 + h * (i + 0.2) / 3], fill=rgb("#6A543C"), width=3)
            elif rng.random() < 0.42:  # blinds, drawn part of the way
                drop = rng.uniform(0.25, 1.0)
                y = y0
                while y < y0 + h * drop:
                    d.line([x0, y, x1, y], fill=rgb("#565A5E" if not on else "#3A2E22"), width=2)
                    if on:
                        dl.line([x0, y, x1, y], fill=(48, 34, 22), width=2)
                    y += 5
            bars = {"sash": [("v", 0.5), ("h", 0.42)], "pair": [("v", 0.5)], "grid": [("v", 0.25), ("v", 0.5), ("v", 0.75), ("h", 0.5)],
                    "mixed": [("v", 0.5)], "plain": []}[kind]
            for way, at in bars:
                line = [x0 + w * at, y0, x0 + w * at, y1] if way == "v" else [x0, y0 + h * at, x1, y0 + h * at]
                d.line(line, fill=rgb(wall, 0.6), width=2)
                dl.line(line, fill=(0, 0, 0), width=2)
            d.line([x0, y0, x1, y0], fill=(0, 0, 0), width=3)
            roll = rng.random()
            if roll < 0.13 and h < ch * 0.7 and w > 16:  # a cooler under the sill
                bx = x0 + rng.uniform(0, max(1, w - 26))
                d.rectangle([bx + 3, y1 + 7, bx + 29, y1 + 20], fill=rgb(wall, 0.3))
                d.rectangle([bx, y1 + 3, bx + 26, y1 + 17], fill=rgb("#565B5E", rng.uniform(0.7, 1.0)))
                d.ellipse([bx + 3, y1 + 5, bx + 13, y1 + 15], fill=rgb("#15181B"))
                for i in range(4):
                    d.line([bx + 16, y1 + 6 + i * 3, bx + 23, y1 + 6 + i * 3], fill=rgb("#202427"))
    # Streaks: rain running off the sills and slabs for a century.
    streaks = Image.new("L", (S, S))
    ds = ImageDraw.Draw(streaks)
    for _ in range(90):
        x, y = rng.randrange(S), int(rng.randrange(rows) * ch) + 8
        length, width = rng.randrange(20, 130), rng.choice((2, 3, 5, 8))
        strength = rng.randrange(40, 110)
        for i in range(8):
            for offset in (0, -S):
                ds.line([x, y + offset + length * i / 8, x, y + offset + length * (i + 1) / 8],
                        fill=int(strength * (1 - i / 8)), width=width)
    streaks = streaks.filter(ImageFilter.GaussianBlur(1.2))
    im = Image.composite(Image.new("RGB", (S, S), (8, 10, 12)), im, streaks)
    for _ in range(3):  # cables
        y, sag = rng.randrange(S), rng.randrange(6, 26)
        points = [(x, y + sag * 4 * (x % (S / 2)) * (S / 2 - x % (S / 2)) / (S / 2) ** 2) for x in range(0, S + 1, 16)]
        ImageDraw.Draw(im).line(points, fill=(6, 7, 9), width=2)
    return im, lit


def flat_window(name, lit):
    """The single windows set into some walls: a blind, a frame, something behind."""
    rng = random.Random(zlib.crc32(name.encode()))
    im = Image.new("RGB", (256, 256), (14, 16, 19))
    d = ImageDraw.Draw(im)
    warm = "#D99A58" if name == "win_lit" else "#8FB4C4"
    for gx in (12, 134):
        for gy in (12, 134):
            if lit:
                k = rng.uniform(0.25, 1.0)
                d.rectangle([gx, gy, gx + 110, gy + 110], fill=rgb(warm, k))
                for y in range(gy, gy + rng.randrange(20, 100), 9):
                    d.rectangle([gx, y, gx + 110, y + 4], fill=rgb(warm, k * 0.35))
                px = gx + rng.randrange(8, 70)
                d.rectangle([px, gy + rng.randrange(50, 80), px + rng.randrange(18, 36), gy + 110], fill=rgb(warm, k * 0.2))
            else:
                d.rectangle([gx, gy, gx + 110, gy + 110], fill=rgb("#131A22", rng.uniform(0.7, 1.3)))
                d.polygon([(gx, gy + 80), (gx + 50, gy), (gx + 80, gy), (gx, gy + 110)], fill=rgb("#1C2733"))
    return grain_small(im, rng)


def grain_small(im, rng):
    noise = Image.frombytes("L", (32, 32), bytes(rng.randrange(256) for _ in range(1024))).resize(im.size, Image.BICUBIC)
    return Image.composite(Image.new("RGB", im.size), im, noise.point(lambda v: max(0, v - 128)))


def pictures():
    out = {}
    for name, style in STYLES.items():
        out[f"facade_{name}"], out[f"facade_{name}_light"] = facade(name, *style)
    for name in ("win_lit", "win_lit_b"):
        out[name] = flat_window(name, True)
    for name in ("win_dark", "win_dark_b"):
        out[name] = flat_window(name, False)
    return out


class Glb:
    def __init__(self, path):
        data = path.read_bytes()
        n = struct.unpack_from("<I", data, 12)[0]
        self.doc = json.loads(data[20:20 + n])
        self.bin = data[28 + n:]
        self.views = [self.bin[v.get("byteOffset", 0):v.get("byteOffset", 0) + v["byteLength"]] for v in self.doc["bufferViews"]]

    def values(self, accessor):
        a = self.doc["accessors"][accessor]
        view = self.doc["bufferViews"][a["bufferView"]]
        code = {5126: "f", 5125: "I", 5123: "H", 5121: "B"}[a["componentType"]]
        width = {"SCALAR": 1, "VEC2": 2, "VEC3": 3, "VEC4": 4}[a["type"]]
        stride = view.get("byteStride") or array(code).itemsize * width
        raw, at = self.views[a["bufferView"]], a.get("byteOffset", 0)
        return [struct.unpack_from("<" + code * width, raw, at + k * stride) for k in range(a["count"])]

    def add(self, values, code, kind, target):
        flat = array(code, [x for v in values for x in v])
        self.views.append(flat.tobytes())
        self.doc["bufferViews"].append({"buffer": 0, "byteLength": len(self.views[-1]), "target": target})
        accessor = {"bufferView": len(self.views) - 1, "componentType": 5126 if code == "f" else 5125, "count": len(values),
                    "type": kind}
        if kind == "VEC3" and target == 34962:
            accessor["min"] = [min(v[i] for v in values) for i in range(3)]
            accessor["max"] = [max(v[i] for v in values) for i in range(3)]
        self.doc["accessors"].append(accessor)
        return len(self.doc["accessors"]) - 1

    def save(self, path):
        """Writes only what is still referred to, so dropped pieces do not pile up in the file."""
        doc = self.doc
        accessors, views, remap_a, remap_v = [], [], {}, {}
        blob = bytearray()

        def view(old):
            if old not in remap_v:
                while len(blob) % 4:
                    blob.append(0)
                entry = dict(doc["bufferViews"][old], byteOffset=len(blob), byteLength=len(self.views[old]))
                blob.extend(self.views[old])
                remap_v[old] = len(views)
                views.append(entry)
            return remap_v[old]

        def accessor(old):
            if old not in remap_a:
                entry = dict(doc["accessors"][old])
                entry["bufferView"] = view(entry["bufferView"])
                remap_a[old] = len(accessors)
                accessors.append(entry)
            return remap_a[old]

        for mesh in doc["meshes"]:
            for p in mesh["primitives"]:
                p["attributes"] = {k: accessor(v) for k, v in p["attributes"].items()}
                p["indices"] = accessor(p["indices"])
        for image in doc["images"]:
            image["bufferView"] = view(image["bufferView"])
        doc["accessors"], doc["bufferViews"] = accessors, views
        while len(blob) % 4:
            blob.append(0)
        doc["buffers"] = [{"byteLength": len(blob)}]
        text = json.dumps(doc, separators=(",", ":")).encode()
        text += b" " * (-len(text) % 4)
        path.write_bytes(struct.pack("<4sII", b"glTF", 2, 28 + len(text) + len(blob)) + struct.pack("<I4s", len(text), b"JSON")
                         + text + struct.pack("<I4s", len(blob), b"BIN\0") + bytes(blob))


class Boxes:
    """Boxes gathered per material, in glTF's axes (y up). A sign's picture covers its broad faces once."""

    def __init__(self):
        self.parts = {}

    def box(self, material, lo, hi):
        p, n, u, i = self.parts.setdefault(material, ([], [], [], []))
        x0, y0, z0 = lo
        x1, y1, z1 = hi
        faces = (((1, 0, 0), [(x1, y0, z1), (x1, y0, z0), (x1, y1, z0), (x1, y1, z1)]),
                 ((-1, 0, 0), [(x0, y0, z0), (x0, y0, z1), (x0, y1, z1), (x0, y1, z0)]),
                 ((0, 0, 1), [(x0, y0, z1), (x1, y0, z1), (x1, y1, z1), (x0, y1, z1)]),
                 ((0, 0, -1), [(x1, y0, z0), (x0, y0, z0), (x0, y1, z0), (x1, y1, z0)]),
                 ((0, 1, 0), [(x0, y1, z1), (x1, y1, z1), (x1, y1, z0), (x0, y1, z0)]),
                 ((0, -1, 0), [(x0, y0, z0), (x1, y0, z0), (x1, y0, z1), (x0, y0, z1)]))
        for normal, quad in faces:
            base = len(p)
            sign = material.startswith("blade")
            for k, point in enumerate(quad):
                p.append(point)
                n.append(normal)
                if sign:
                    u.append(((0, 1), (1, 1), (1, 0), (0, 0))[k])
                else:
                    w = point[2] if normal[0] else point[0]
                    h = point[2] if normal[1] else point[1]
                    u.append((w / 4.0, -h / 4.0))
            i.extend([(base,), (base + 1,), (base + 2,), (base,), (base + 2,), (base + 3,)])


def walls(glb, meshes):
    """The upright faces of a building's facades: (axis of the normal, its sign, plane, along from, to, up from, to)."""
    names = [m["name"] for m in glb.doc["materials"]]
    found = {}
    for mesh in meshes:
        for p in mesh["primitives"]:
            if not names[p["material"]].startswith("facade"):
                continue
            points, normals = glb.values(p["attributes"]["POSITION"]), glb.values(p["attributes"]["NORMAL"])
            for (i,) in glb.values(p["indices"]):
                nx, ny, nz = normals[i]
                if abs(ny) > 0.3:
                    continue
                axis = 0 if abs(nx) > 0.9 else 2 if abs(nz) > 0.9 else None
                if axis is None:
                    continue
                side = 1 if normals[i][axis] > 0 else -1
                key = (axis, side, round(points[i][axis], 1))
                along = points[i][2 - axis]
                box = found.setdefault(key, [along, along, points[i][1], points[i][1]])
                box[0], box[1] = min(box[0], along), max(box[1], along)
                box[2], box[3] = min(box[2], points[i][1]), max(box[3], points[i][1])
    return [(*key, *box) for key, box in found.items()]


def dress(boxes, rng, face):
    axis, side, plane, a0, a1, y0, y1 = face
    if a1 - a0 < 5 or y1 - y0 < 6 or y0 > 20:
        return
    # Only what somebody can stand near and look at: a wall within a street of the walkable ground, turned towards it.
    lo, hi = WALKED[axis]
    other = WALKED[2 - axis]
    ahead = max(lo - plane, plane - hi, 0)
    if ahead > 30 or a1 < other[0] - 10 or a0 > other[1] + 10 or (side > 0 and plane > hi - 1) or (side < 0 and plane < lo + 1):
        return

    def slab(material, along0, along1, up0, up1, out0, out1):
        d0, d1 = sorted((plane + side * out0, plane + side * out1))
        if axis == 0:
            boxes.box(material, (d0, up0, along0), (d1, up1, along1))
        else:
            boxes.box(material, (along0, up0, d0), (along1, up1, d1))

    top = min(y1, y0 + 27)
    y = y0 + 6.0
    while y < top:  # ledges
        slab("concrete", a0, a1, y, y + 0.28, 0, 0.42)
        y += 7.0
    bays = max(1, int((a1 - a0) / 7))
    step = (a1 - a0) / bays
    for k in range(bays + 1):  # buttresses, and a drain beside every other one
        x = min(a1 - 0.45, max(a0 + 0.45, a0 + k * step))
        slab("concrete", x - 0.4, x + 0.4, y0, top, 0, 0.55)
        if k % 2:
            slab("black", x + 0.55, x + 0.72, y0, top, 0.02, 0.2)
    for _ in range(int((a1 - a0) * (top - y0) / 45)):  # coolers
        x, y = rng.uniform(a0 + 0.8, a1 - 1.6), rng.uniform(y0 + 5.6, max(y0 + 5.7, top - 1.5))
        slab("panel", x, x + 0.9, y, y + 0.6, 0, 0.45)
        slab("black", x + 0.12, x + 0.55, y + 0.1, y + 0.5, 0.45, 0.48)
        slab("black", x + 0.7, x + 0.76, y - rng.uniform(0.6, 2.4), y, 0, 0.08)
    for _ in range(max(1, int((a1 - a0) / 9))):  # cables slung across, and the little shelters over windows
        y = rng.uniform(y0 + 5.5, max(y0 + 5.6, top - 1))
        x = rng.uniform(a0, a1 - 4)
        slab("black", x, min(a1, x + rng.uniform(4, 12)), y, y + 0.07, 0.56, 0.63)
        x, y = rng.uniform(a0 + 0.5, a1 - 2.5), rng.uniform(y0 + 6.5, max(y0 + 6.6, top - 1))
        slab("shutter", x, x + 2.0, y, y + 0.1, 0, 0.9)
    signs = ["blade_hotel", "blade_noodle", "blade_loans", "blade_baths", "blade_sleep", "blade_script_red", "blade_script_white"]
    for k in range(int((a1 - a0) / 9)):  # signs stood out from the wall, over the heads of the shops
        x = a0 + (k + 0.5) * 9 + rng.uniform(-2, 2)
        x = min(a1 - 1, max(a0 + 1, x))
        height = rng.uniform(4.2, 6.2)
        y = rng.uniform(y0 + 6.2, max(y0 + 6.3, min(top, y0 + 17) - height))
        slab(rng.choice(signs), x - 0.09, x + 0.09, y, y + height, 0.25, 0.25 + height / 4)
        for h in (y + 0.3, y + height - 0.4):
            slab("black", x - 0.04, x + 0.04, h, h + 0.08, 0, 0.3)


def main():
    glb = Glb(GLB)
    doc = glb.doc
    made = pictures()
    for image in doc["images"]:
        if image["name"] in made:
            out = io.BytesIO()
            made[image["name"]].save(out, "JPEG", quality=90)
            glb.views[image["bufferView"]] = out.getvalue()
            (AXIS / f"city_{image['name']}.jpg").write_bytes(out.getvalue())
    for mesh in doc["meshes"]:
        mesh["primitives"] = [p for p in mesh["primitives"] if not p.get("extras", {}).get("dress")]
    materials = {m["name"]: i for i, m in enumerate(doc["materials"])}
    nodes = {n["name"]: n for n in doc["nodes"]}
    items = {i["node"] for i in json.loads(DISTRICT.read_text(encoding="utf8"))["items"] if "node" in i}
    added = 0
    for name in sorted(items):
        if not name.startswith("b_") or name not in nodes:
            continue
        meshes = [doc["meshes"][doc["nodes"][c]["mesh"]] for c in nodes[name].get("children", []) if "mesh" in doc["nodes"][c]]
        rng = random.Random(zlib.crc32(name.encode()))
        boxes = Boxes()
        for face in sorted(walls(glb, meshes)):
            dress(boxes, rng, face)
        if not boxes.parts:
            continue
        host = meshes[0]["primitives"]
        for material, (p, n, u, i) in boxes.parts.items():
            if material not in materials:
                continue
            host.append({"material": materials[material], "extras": {"dress": 1}, "attributes": {
                "POSITION": glb.add(p, "f", "VEC3", 34962), "NORMAL": glb.add(n, "f", "VEC3", 34962),
                "TEXCOORD_0": glb.add(u, "f", "VEC2", 34962)}, "indices": glb.add(i, "I", "SCALAR", 34963)})
            added += len(i) // 3
    glb.save(GLB)
    print(f"{len(made)} pictures repainted, {added} triangles of depth added")


if __name__ == "__main__":
    main()
