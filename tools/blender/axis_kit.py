"""The Axis as textured models: one .glb with a node for each building, so the textures are stored once.

Run: python tools/world/axis_game.py
     blender --background --python tools/blender/axis_kit.py -- client/models/axis

Reads `layout.json` in the folder. Layout metres are x east, z south; Blender is x, y = -z, z up.
"""

import math
import shutil
import sys
from pathlib import Path

import bmesh
import bpy
from mathutils import Matrix, Vector

sys.path.insert(0, str(Path(__file__).resolve().parent))
sys.dont_write_bytecode = True
from megacity.config import LAYOUT, OUT, TEX_DIR  # noqa: E402
from megacity.materials import material  # noqa: E402
import megacity.model  # noqa: E402
from megacity.model import Model  # noqa: E402
from megacity.parts import blade_sign, on_side, shopfront, tank  # noqa: E402
from megacity.vehicles import prism as hull  # noqa: E402

BAY, TILE = 19.2, 25.6  # metres one facade picture covers, across and up
NODES = {}  # node name -> Model


def node(name, seed=None):
    if name not in NODES:
        NODES[name] = Model(seed or sum(map(ord, name)))
    return NODES[name]


def bl(x, z, up=0.0):
    return Vector((x, -z, up))


def cap(m, mat, points, up):
    """A flat polygon facing up (or down for a negative up), in layout coordinates."""
    bm = m._bm(mat)
    pts = [bl(x, z, abs(up)) for x, z in points]
    area = sum(a.x * b.y - b.x * a.y for a, b in zip(pts, pts[1:] + pts[:1]))
    if area < 0:
        pts.reverse()
    face = bm.faces.new([bm.verts.new(p) for p in pts])
    layer = bm.loops.layers.uv.active
    for loop in face.loops:
        loop[layer].uv = (loop.vert.co.x / 4.0, loop.vert.co.y / 4.0)


def edges_out(poly):
    """Each edge as (a, b, outward normal), ordered so that a face a->b, up is seen from outside."""
    cx = sum(p[0] for p in poly) / len(poly)
    cz = sum(p[1] for p in poly) / len(poly)
    for a, b in zip(poly, poly[1:] + poly[:1]):
        nx, nz = b[1] - a[1], a[0] - b[0]
        if nx * ((a[0] + b[0]) / 2 - cx) + nz * ((a[1] + b[1]) / 2 - cz) < 0:
            nx, nz = -nx, -nz
        length = math.hypot(nx, nz)
        nx, nz = nx / length, nz / length
        # in layout coordinates the outward side of a->b is (-dz, dx)
        if -(b[1] - a[1]) * nx + (b[0] - a[0]) * nz < 0:
            a, b = b, a
        yield a, b, (nx, nz)


def wall(m, mat, a, b, z0, z1, u=0.0, out=0.0, normal=(0, 0)):
    """One upright face from a to b, the facade picture at its true size."""
    ax, az = a[0] + normal[0] * out, a[1] + normal[1] * out
    bx, bz = b[0] + normal[0] * out, b[1] + normal[1] * out
    du = math.dist(a, b) / BAY
    corners = [bl(ax, az, z0), bl(bx, bz, z0), bl(bx, bz, z1), bl(ax, az, z1)]
    uvs = [(u, z0 / TILE), (u + du, z0 / TILE), (u + du, z1 / TILE), (u, z1 / TILE)]
    across = corners[1] - corners[0]
    if across.cross(Vector((0, 0, 1))).dot(Vector((normal[0], -normal[1], 0))) < 0:
        corners, uvs = [corners[i] for i in (1, 0, 3, 2)], [uvs[i] for i in (1, 0, 3, 2)]
    m.quad(mat, corners, uvs)


def prism(m, part, street_level):
    poly, base, top, paint, kind = part["poly"], part["base"], part["top"], part["paint"], part["kind"]
    foot = 4.4 if base == 0 and kind in ("block", "gate", "arcade", "spire") and street_level else base
    for a, b, n in edges_out(poly):
        long = math.dist(a, b)
        u = m.rng.randrange(8) / 8
        if foot > base:
            wall(m, "panel", a, b, base, foot, u, 0, n)
            wall(m, "black", a, b, base, 0.5, 0, 0.04, n)
            wall(m, "concrete", a, b, foot - 0.45, foot, 0, 0.35, n)
            # doors and lit windows along the pavement
            bays = int(long // 7)
            for k in range(bays):
                t0, t1 = (k + 0.5) / bays - 0.9 / long, (k + 0.5) / bays + 0.9 / long
                p, q = [(a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t) for t in (t0, t1)]
                glass = ("win_dark", "win_lit", "shutter", "win_dark_b")[m.rng.randrange(4)]
                face_card(m, glass, p, q, 0.1, 2.9, n, 0.05)
        wall(m, paint, a, b, foot, top, u, 0, n)
        if kind not in ("mast", "deck"):
            wall(m, "concrete" if paint != "facade_black" else "brass", a, b, top - 0.8, top + 0.5, 0, 0.3, n)
            if top - foot > 40:  # ribs at the corners and every so often: the state builds in bays
                bays = max(1, int(long // 14))
                for k in range(bays + 1):
                    t = k / bays
                    x, z = a[0] + (b[0] - a[0]) * t + n[0] * 0.3, a[1] + (b[1] - a[1]) * t + n[1] * 0.3
                    m.box(tuple(bl(x, z, (foot + top) / 2)), (0.55, 0.55, top - foot), "panel")
    cap(m, "steel" if kind in ("mast", "deck") else "lot", poly, top)
    if base > 2:
        cap(m, "black", poly, -base)


def face_card(m, mat, a, b, z0, z1, n, out):
    """A whole picture on a wall between two points."""
    ax, az = a[0] + n[0] * out, a[1] + n[1] * out
    bx, bz = b[0] + n[0] * out, b[1] + n[1] * out
    corners = [bl(ax, az, z0), bl(bx, bz, z0), bl(bx, bz, z1), bl(ax, az, z1)]
    uvs = [(0, 0), (1, 0), (1, 1), (0, 1)]
    if (corners[1] - corners[0]).cross(Vector((0, 0, 1))).dot(Vector((n[0], -n[1], 0))) < 0:
        corners = [corners[i] for i in (1, 0, 3, 2)]
    m.quad(mat, corners, uvs)


def bounds(poly):
    xs, zs = [p[0] for p in poly], [p[1] for p in poly]
    return min(xs), min(zs), max(xs), max(zs)


def dress_building(m, name, parts):
    """What tells buildings apart: screens, murals, banners, signs and roof clutter."""
    part = parts[0]
    code, top = part["code"], max(p["top"] for p in parts)
    x0, z0, x1, z1 = bounds(part["poly"])
    cx, cz = (x0 + x1) / 2, (z0 + z1) / 2
    r = m.rng
    if part["kind"] == "wall":
        return
    if part["kind"] == "mast":
        m.box(tuple(bl(cx, cz, top + 0.5)), (2.4, 2.4, 1.0), "steel")
        m.box(tuple(bl(cx, cz, top - 0.2)), (2.0, 2.0, 0.3), "glow_warm")
        return
    toward = 1 if cz < 0 else -1  # which of its ends looks at the axis, in layout z
    end = z1 if toward > 0 else z0
    south_face = [(x0 + 1.5, end), (x1 - 1.5, end)]
    n = (0, toward)
    if code.startswith("S") and code != "SP" and x1 - x0 > 12:
        art = r.choice(["ad_orrery", "ad_tidewell", "ad_kestrel", "ad_halcyon", "ad_volt", "ad_eye", "ad_moss",
                        "mural_number", "mural_face", "mural_fish"])
        face_card(m, art, *south_face, 14.0, 34.0, n, 0.55)
        for k in range(3):  # roof: tanks, plant and a mast
            x, z = r.uniform(x0 + 3, x1 - 3), r.uniform(z0 + 8, z1 - 8)
            tank(m, x, -z, top, r.uniform(1.2, 2.4), r.uniform(2.0, 4.0))
        m.rod(tuple(bl(cx, cz, top)), tuple(bl(cx, cz, top + r.uniform(8, 18))), 0.18, "steel", 5)
        m.box(tuple(bl(cx, cz, top + 0.2)), (0.6, 0.6, 0.4), "glow_red")
        for z in (z0 + 10, z1 - 12):  # blade signs low on the courts' side
            key = r.choice(["noodle", "loans", "sleep", "baths", "script_red", "script_white", "hotel"])
            blade_sign(m, key, x1 + 0.6, -z, r.uniform(6.0, 9.0))
    elif code in ("2N", "2S", "3N", "3S", "T") and x1 - x0 > 8:
        for x in (x0 + (x1 - x0) * 0.2, x0 + (x1 - x0) * 0.8):  # banners
            face_card(m, "iron_red", (x - 2.0, end), (x + 2.0, end), 9.0, min(top - 4, 38.0), n, 0.6)
            face_card(m, "board_optics" if code.startswith("3") else "ad_eye", (x - 1.8, end), (x + 1.8, end),
                      min(top - 9, 30.0), min(top - 6, 33.0), n, 0.65)
    elif code == "SP":
        for p in parts:
            a0, b0, a1, b1 = bounds(p["poly"])
            if p["top"] > 40:
                m.box(tuple(bl((a0 + a1) / 2, (b0 + b1) / 2, p["top"] + 0.6)), (a1 - a0 + 1.2, b1 - b0 + 1.2, 1.2), "brass")
                m.box(tuple(bl(a0 - 0.2, (b0 + b1) / 2, p["top"] - 3.0)), (0.3, 1.4, 1.4), "glow_red")
    elif code.startswith("W") and code != "W" and top > 100:
        for z in range(20, int(top), 22):
            m.box(tuple(bl(cx, cz, z)), (x1 - x0 + 0.4, z1 - z0 + 0.4, 1.0), "hazard")
    elif code == "G":
        for z in (20.0, 45.0, 70.0):
            face_card(m, "glow_amber", (x1, cz - 0.3), (x1, cz + 0.3), z, z + 9.0, (1, 0), 0.2)


def shacks():
    for i, shack in enumerate(LAYOUT["shacks"]):
        x0, z0, x1, z1 = bounds(shack["poly"])
        m = node("shacks_n" if z0 < 0 else "shacks_s")
        r = m.rng
        h = shack["top"]
        cx, cz, w, d = (x0 + x1) / 2, (z0 + z1) / 2, x1 - x0, z1 - z0
        skin_mat = r.choice(["iron_red", "iron_blue", "iron_green", "iron_grey", "rust"])
        m.box(tuple(bl(cx, cz, h / 2)), (w, d, h), skin_mat)
        m.box(tuple(bl(cx, cz, h + 0.12)), (w + 0.7, d + 0.5, 0.08), r.choice(["tarp_blue", "tarp_ochre", "iron_grey"]),
              tilt=r.uniform(-9, 9))
        front = x0 if i % 2 else x1
        n = (-1, 0) if i % 2 else (1, 0)
        face_card(m, "black", (front, cz - 0.5), (front, cz + 0.5), 0.05, 2.1, n, 0.03)
        if h > 3.4:
            face_card(m, r.choice(["win_lit", "win_lit_b", "win_dark"]), (front, cz + 0.6), (front, cz + 1.4), 2.2, 3.1, n, 0.04)
        if r.random() < 0.25:
            face_card(m, r.choice(["sign_cyan", "sign_magenta", "sign_amber"]), (front, cz - 1.0), (front, cz + 1.0),
                      2.35, 2.85, n, 0.08)
        m.rod(tuple(bl(x0 + 0.4, z0 + 0.4, h)), tuple(bl(x0 + 0.4, z0 + 0.4, h + r.uniform(0.6, 2.0))), 0.09, "rust", 5)


def shops():
    """Each sign once: built facing south at the origin, then turned and moved onto its wall."""
    for kind, x, z, facing in LAYOUT["shops"]:
        m = Model(sum(map(ord, kind)))
        shopfront(m, 7.0 if abs(z) > 30 else 9.0, 0.0, kind, 0.0)
        turn = Matrix.Translation(bl(x, z)) @ Matrix.Rotation(math.radians(facing), 4, "Z")
        target = node("shops_n" if z < 0 else "shops_s")
        for mat, bm in m.parts.items():
            bmesh.ops.transform(bm, matrix=turn, verts=bm.verts)
            mesh = bpy.data.meshes.new("shop")
            bm.to_mesh(mesh)
            bm.free()
            target._bm(mat).from_mesh(mesh)
            bpy.data.meshes.remove(mesh)


def flat(m, mat, x0, z0, x1, z1, up):
    m.quad(mat, [bl(x0, z1, up), bl(x1, z1, up), bl(x1, z0, up), bl(x0, z0, up)])


def strip(m, mat, a, b, half, up, offset=0.0):
    d = math.dist(a, b)
    ux, uz = (b[0] - a[0]) / d, (b[1] - a[1]) / d
    nx, nz = -uz, ux
    pts = [(a[0] + nx * (offset - half), a[1] + nz * (offset - half)), (b[0] + nx * (offset - half), b[1] + nz * (offset - half)),
           (b[0] + nx * (offset + half), b[1] + nz * (offset + half)), (a[0] + nx * (offset + half), a[1] + nz * (offset + half))]
    cap(m, mat, pts, up)


def chunk(x, z):
    return node(f"ground_{min(2, max(0, int(x // 128)))}_{min(4, max(0, int((z + 320) // 128)))}")


def ground():
    for i in range(3):
        for j in range(5):
            x0, z0 = i * 128.0, -320 + j * 128.0
            m = node(f"ground_{i}_{j}")
            flat(m, "lot", x0, max(z0, -300), min(x0 + 128, 385), min(z0 + 128, 300), 0.012)
    # the Procession and the arrivals yard are paved, with brass lines leading to the Spire
    for x in range(0, 184, 16):
        m = chunk(x + 8, 0)
        flat(m, "paving", x, -20 if x >= 64 else -36, min(x + 16, 184), 20 if x >= 64 else 36, 0.018)
        for z in (-9.0, 9.0):
            if x >= 32:
                flat(m, "brass", x, z - 0.12, x + 16, z + 0.12, 0.022)
    ring = LAYOUT["road_half"]
    for line in LAYOUT["roads"]:
        for a, b in zip(line, line[1:]):
            d = math.dist(a, b)
            steps = max(1, math.ceil(d / 40))
            for k in range(steps):
                p = [a[i] + (b[i] - a[i]) * k / steps for i in (0, 1)]
                q = [a[i] + (b[i] - a[i]) * (k + 1) / steps for i in (0, 1)]
                m = chunk((p[0] + q[0]) / 2, (p[1] + q[1]) / 2)
                strip(m, "paving", p, q, ring + 2.6, 0.02)
                strip(m, "asphalt", p, q, ring, 0.028)
                for off in (-ring + 0.35, ring - 0.35):
                    strip(m, "paint", p, q, 0.07, 0.033, off)
                long = math.dist(p, q)
                for j in range(int(long // 6)):
                    s = [p[i] + (q[i] - p[i]) * (j * 6) / long for i in (0, 1)]
                    e = [p[i] + (q[i] - p[i]) * (j * 6 + 3) / long for i in (0, 1)]
                    strip(m, "yellow", s, e, 0.07, 0.034)
        for x, z in line:  # closes the notch at each bend
            cap(chunk(x, z), "asphalt", [(x + ring * math.cos(i / 10 * math.tau), z + ring * math.sin(i / 10 * math.tau))
                                         for i in range(10)], 0.027)
    for x, z, way in LAYOUT["zebras"]:
        c, s = math.cos(way), math.sin(way)
        m = chunk(x, z)
        for k in range(-3, 4):
            a = (x - c * 2 - s * k * 1.2, z - s * 2 + c * k * 1.2)
            b = (x + c * 2 - s * k * 1.2, z + s * 2 + c * k * 1.2)
            strip(m, "paint", a, b, 0.32, 0.038)
    # the Line: sleepers, rails and the buffers
    end = LAYOUT["rail_end"]
    for x in range(-12, end, 2):
        flat(chunk(max(x, 0), 0), "black", x, -1.4, x + 0.5, 1.4, 0.04)
    m = chunk(8, 0)
    for z in (-0.72, 0.72):
        m.box((end / 2 - 6, -z, 0.09), (end + 12, 0.14, 0.1), "steel")
    m.box((end + 0.2, 0, 0.7), (0.5, 2.6, 1.4), "hazard")
    m.box((end + 0.6, 0, 1.6), (0.2, 0.3, 0.3), "glow_red")
    # platforms' edge lines either side of the track
    for z in (-2.6, 2.6):
        flat(m, "yellow", 4, z - 0.15, end, z + 0.15, 0.03)


def street():
    """Lamps, signal posts and the gate's lintel furniture."""
    m = node("street")
    for x, z, ax, az in LAYOUT["lamps"]:
        m.rod(tuple(bl(x, z, 0)), tuple(bl(x, z, 6.0)), 0.11, "steel", 6)
        m.rod(tuple(bl(x, z, 6.0)), tuple(bl(x + ax * 1.6, z + az * 1.6, 5.8)), 0.07, "steel", 5)
        m.box(tuple(bl(x + ax * 1.6, z + az * 1.6, 5.7)), (0.5, 0.5, 0.18), "glow_warm")


def monorail():
    m = node("monorail")
    ring = LAYOUT["ring"]
    for a, b in zip(ring, ring[1:]):
        d = math.dist(a, b)
        yaw = math.degrees(math.atan2(-(b[1] - a[1]), b[0] - a[0]))
        m.box(tuple(bl((a[0] + b[0]) / 2, (a[1] + b[1]) / 2, 19.0)), (d + 1.0, 1.3, 0.9), "concrete", turn=yaw)
        m.box(tuple(bl((a[0] + b[0]) / 2, (a[1] + b[1]) / 2, 19.5)), (d, 0.35, 0.08), "steel", turn=yaw)
    for x, z, ox, oz in LAYOUT["pylons"]:
        m.box(tuple(bl(x, z, 9.3)), (0.9, 0.9, 18.6), "concrete")
        m.box(tuple(bl(x, z, 0.6)), (1.3, 1.3, 1.2), "hazard")
        m.rod(tuple(bl(x, z, 18.4)), tuple(bl(x + ox, z + oz, 18.6)), 0.4, "concrete", 6)
    for x, z in LAYOUT["stops"]:
        along_x = abs(z) > 250
        size = (22.0, 3.0, 0.35) if along_x else (3.0, 22.0, 0.35)
        dx, dz = (0.0, 3.0 if z < 0 else -3.0) if along_x else (3.0 if x < 200 else -3.0, 0.0)
        m.box(tuple(bl(x + dx, z + dz, 19.3)), size, "concrete", top="paving")
        m.box(tuple(bl(x + dx, z + dz, 22.9)), (size[0] + 0.3, size[1] + 0.3, 0.16), "iron_red")
        for k in (-9, 0, 9):
            px, pz = (x + dx + k, z + dz) if along_x else (x + dx, z + dz + k)
            m.rod(tuple(bl(px, pz, 19.4)), tuple(bl(px, pz, 22.9)), 0.08, "steel", 5)
            m.box(tuple(bl(px, pz, 22.7)), (0.3, 0.3, 0.1), "glow_warm")
        m.box(tuple(bl(x + dx * 1.6, z + dz * 1.6, 9.6)), (1.8, 1.8, 19.2), "steel")


def far():
    """The city beyond the wall: plain towers for the skyline."""
    styles = ["facade_slit", "facade_grey", "facade_black", "facade_ribbon", "facade_bunker"]
    for side in range(4):
        m = node(f"far_{side}")
        r = m.rng
        for i in range(14):
            along = i / 13
            if side < 2:  # north and south
                x, z = -20 + along * 440, (-1 if side == 0 else 1) * r.uniform(345, 460)
            elif side == 2:  # east
                x, z = r.uniform(430, 540), -340 + along * 680
            else:  # west, the Fringe: low
                x, z = r.uniform(-190, -60), -330 + along * 660
                if abs(z) < 40:
                    continue
            w, d = r.uniform(18, 34), r.uniform(18, 34)
            top = r.uniform(4, 14) if side == 3 else r.uniform(60, 210)
            mat = "iron_grey" if side == 3 else r.choice(styles)
            poly = [(x - w / 2, z - d / 2), (x + w / 2, z - d / 2), (x + w / 2, z + d / 2), (x - w / 2, z + d / 2)]
            for a, b, n in edges_out(poly):
                wall(m, mat, a, b, 0, top, r.randrange(8) / 8, 0, n)
            cap(m, "black", poly, top)


def flyers():
    megacity.model.OUT = OUT.parent / "city"  # beside the other things that move
    """Hover craft, nose towards -Y, z = 0 at the underside: a car, a van, a hauler and a barge."""
    def thrusters(m, w, ys, size):
        for x in (-w / 2, w / 2):
            for y in ys:
                m.box((x, y, size * 0.45), (size, size * 1.6, size * 0.6), "steel")
                m.box((x, y, size * 0.12), (size * 0.22, size * 0.9, 0.06), "glow_cyan")

    def tail(m, w, back, z, big):
        for x in (-w * 0.32, w * 0.32):
            m.box((x, back, z), (big, 0.08, big * 0.45), "glow_red")
            m.box((x, -back, z), (big, 0.08, big * 0.35), "glow_warm")

    for name, paint in (("flyer_car", "car_black"), ("flyer_taxi", "car_yellow")):
        m = Model(41)
        hull(m, paint, [(-2.4, 0.3), (-1.4, 0.15), (2.2, 0.25), (2.4, 0.8), (1.2, 1.0), (0.4, 1.4), (-0.9, 1.25), (-2.4, 0.75)], 1.8)
        hull(m, "black", [(-1.3, 1.05), (1.0, 1.08), (0.35, 1.43), (-0.75, 1.3)], 1.84)
        thrusters(m, 2.0, (-1.4, 1.5), 0.55)
        tail(m, 1.8, 2.42, 0.65, 0.4)
        m.save(name)
    m = Model(42)
    hull(m, "car_grey", [(-3.0, 0.3), (3.0, 0.3), (3.0, 2.2), (-1.8, 2.4), (-3.0, 1.3)], 2.2)
    hull(m, "black", [(-2.98, 1.35), (-1.85, 1.35), (-1.82, 2.3)], 2.24)
    thrusters(m, 2.5, (-1.8, 2.0), 0.7)
    tail(m, 2.2, 3.03, 0.8, 0.5)
    m.save("flyer_van")
    m = Model(43)  # a hauler: cab, spine and two containers
    hull(m, "car_red", [(-9.0, 0.8), (-6.0, 0.8), (-6.0, 4.0), (-7.8, 4.0), (-9.0, 2.6)], 4.0)
    m.box((0, 1.5, 1.2), (1.6, 15.0, 0.6), "steel")
    for y, mat in ((-2.0, "iron_blue"), (5.2, "iron_grey")):
        m.box((0, y, 3.0), (4.0, 6.6, 3.0), mat)
    thrusters(m, 5.0, (-6.5, 0.5, 7.5), 1.6)
    for y in range(-8, 10, 4):
        m.box((-2.05, y, 1.6), (0.08, 0.5, 0.25), "glow_amber")
        m.box((2.05, y, 1.6), (0.08, 0.5, 0.25), "glow_amber")
    tail(m, 4.0, 9.0, 2.0, 0.9)
    m.save("flyer_hauler")
    m = Model(44)  # a barge: the thing that takes the sky away
    hull(m, "car_black", [(-30.0, 3.0), (-22.0, 0.0), (26.0, 0.0), (30.0, 2.0), (30.0, 7.0), (10.0, 9.0), (-24.0, 7.0)], 16.0)
    m.box((0, 6.0, 9.8), (9.0, 26.0, 2.4), "iron_grey")
    m.box((0, -12.0, 9.6), (7.0, 6.0, 3.4), "panel")
    for y in range(-20, 26, 5):
        for x in (-8.05, 8.05):
            m.box((x, y, 4.0), (0.1, 2.2, 0.5), "glow_warm")
        m.box((0, y, -0.04), (10.0, 0.35, 0.08), "glow_amber")
    thrusters(m, 18.0, (-18.0, 0.0, 18.0), 4.0)
    tail(m, 16.0, 30.05, 4.0, 3.0)
    m.save("flyer_barge")


def lantern_stair():
    """Sector 1's landmark: a stair-gantry the tenants built up the face of a slab, a landing at a time. Local metres: the
    wall is x = 0 and the stair stands out from it to x = 2.8, 11 m long and centred on y = 0, z = 0 at the ground."""
    megacity.model.OUT = OUT.parent / "city"
    m = Model(61)
    rise, flights, width, deep = 5.2, 8, 2.8, 3.0
    ends = (-4.0, 4.0)  # where the landings sit along the wall
    top = rise * flights
    outer = width - 0.1
    for y in (-5.3, 5.3):  # the legs: tall columns, braced to each other with a lattice
        m.rod((outer, y, 0.0), (outer, y, top + 1.3), 0.11, "steel", 8)
        m.box((outer, y, 0.1), (0.55, 0.55, 0.2), "concrete")
    for k in range(flights):
        h = k * rise
        m.rod((outer + 0.03, -5.3, h), (outer + 0.03, 5.3, h + rise), 0.04, "rust", 6)
        m.rod((outer + 0.03, 5.3, h), (outer + 0.03, -5.3, h + rise), 0.04, "rust", 6)
    pods = ("tarp_ochre", "tarp_blue", "iron_green", "iron_red", "tarp_ochre", "iron_grey")
    for k in range(flights + 1):
        h, yc = k * rise, ends[k % 2]
        if k:  # the ground is the first landing
            m.box((width / 2, yc, h), (width, deep, 0.16), "rust" if k % 2 else "steel")
            m.box((0.1, yc, h - 0.4), (0.2, deep - 0.4, 0.5), "iron_grey")  # the bracket on the wall
            far = yc + (deep / 2 if yc > 0 else -deep / 2)
            m.rod((outer, yc - deep / 2, h + 1.0), (outer, yc + deep / 2, h + 1.0), 0.03, "steel", 6)
            m.rod((0.1, far, h + 1.0), (outer, far, h + 1.0), 0.03, "steel", 6)
            for y in (yc - deep / 2, yc, yc + deep / 2):
                m.rod((outer, y, h), (outer, y, h + 1.0), 0.025, "steel", 5)
            m.box((outer + 0.02, yc, h + 1.9), (0.1, 0.1, 0.3), "steel")
            m.box((outer + 0.12, yc, h + 1.6), (0.3, 0.3, 0.5), "glow_amber")  # the landing's lantern
            if 2 <= k < flights:  # a household's shack on the wall side of the landing
                lit = k in (2, 3, 5, 6, 7)
                x0, hy = 0.7, deep - 0.4
                m.box((x0, yc, h + 1.2), (1.4, hy, 2.2), pods[k % len(pods)])
                m.box((x0, yc, h + 2.35), (1.6, hy + 0.2, 0.12), "steel")
                m.box((1.42, yc, h + 1.35), (0.04, hy * 0.5, 0.8), "glow_warm" if lit else "win_dark")
                m.box((1.42, yc + (hy / 2 - 0.45) * (1 if yc < 0 else -1), h + 0.9), (0.04, 0.6, 1.6), "black")
        if k < flights:  # the flight up to the next landing, along the open side of the wall
            y0, y1 = (ends[k % 2] + (1.5 if k % 2 == 0 else -1.5)), (ends[(k + 1) % 2] + (-1.5 if k % 2 == 0 else 1.5))
            steps = 14
            for i in range(steps):
                s = (i + 0.5) / steps
                m.box((2.05, y0 + (y1 - y0) * s, h + rise * (i + 1) / steps - 0.04), (1.1, abs(y1 - y0) / steps * 1.05, 0.07), "steel")
            for x in (1.5, 2.6):
                m.rod((x, y0, h), (x, y1, h + rise), 0.045, "iron_grey", 6)
            m.rod((outer, y0, h + 1.0), (outer, y1, h + rise + 1.0), 0.03, "steel", 6)
            for i in range(0, steps, 3):  # hanging lights along the rail
                s = (i + 0.5) / steps
                m.box((outer + 0.08, y0 + (y1 - y0) * s, h + rise * s + 0.8), (0.14, 0.14, 0.2), "glow_warm")
    m.save("lantern_stair")


def court_props():
    """Sector 1's new street furniture, each facing -Y with z = 0 at the ground, centred on its footprint (the width along x)."""
    megacity.model.OUT = OUT.parent / "city"

    def scanner():
        m = Model(71)
        m.box((0, 0, 0.08), (0.8, 0.8, 0.16), "concrete")
        m.rod((0, 0, 0.1), (0, 0, 2.5), 0.09, "steel", 8)
        m.box((0, -0.05, 2.45), (0.5, 0.42, 0.5), "black")
        m.box((0, -0.28, 2.5), (0.3, 0.06, 0.3), "glow_red")  # the lens
        m.box((0, -0.28, 2.25), (0.34, 0.05, 0.06), "glow_cyan")  # the seam
        m.box((0, 0.12, 2.8), (0.04, 0.04, 0.5), "steel")  # aerial
        m.box((0, -0.12, 1.2), (0.24, 0.1, 0.34), "iron_grey")  # reader plate
        m.save("scanner_post")

    def washer():
        m = Model(72)
        m.box((0, 0, 0.65), (1.1, 0.9, 1.3), "steel")
        m.box((0, 0, 1.33), (1.15, 0.95, 0.06), "rust")
        m.rod((0, -0.46, 0.7), (0, -0.52, 0.7), 0.34, "glass", 16)  # the porthole
        m.rod((0, -0.5, 0.7), (0, -0.54, 0.7), 0.4, "black", 16)
        m.box((0.3, -0.46, 1.1), (0.34, 0.05, 0.2), "glow_amber")  # the price
        m.box((-0.3, -0.46, 1.12), (0.1, 0.05, 0.16), "black")  # the coin slot
        m.rod((-0.4, 0.4, 0.2), (-0.8, 0.55, 0.1), 0.05, "black", 6)  # waste hose
        m.box((0.55, 0.1, 0.05), (0.1, 0.7, 0.1), "rust")
        m.save("street_washer")

    def tap():
        m = Model(73)
        m.box((0, 0, 0.06), (0.5, 0.5, 0.12), "concrete")
        m.rod((0, 0, 0.1), (0, 0, 1.15), 0.07, "iron_grey", 8)
        m.rod((0, 0, 1.1), (0, -0.2, 1.1), 0.05, "iron_grey", 6)
        m.rod((0, -0.2, 1.1), (0, -0.2, 0.95), 0.04, "iron_grey", 6)
        m.rod((0.08, 0, 0.8), (0.3, 0, 0.8), 0.03, "rust", 6)
        m.rod((0.3, -0.06, 0.8), (0.3, 0.06, 0.8), 0.07, "rust", 8)  # the valve wheel
        m.box((0, -0.18, 0.02), (0.4, 0.4, 0.03), "black")  # the drain
        m.save("standpipe")

    def planter():
        m = Model(74)
        m.box((0, 0, 0.3), (2.1, 0.9, 0.5), "rust")
        m.box((0, 0, 0.56), (1.95, 0.75, 0.08), "black")  # soil
        for i in range(9):
            x = -0.85 + i * 0.21
            m.rod((x, m.rng.uniform(-0.2, 0.2), 0.58), (x + m.rng.uniform(-0.05, 0.05), m.rng.uniform(-0.2, 0.2), 0.9 + m.rng.random() * 0.25), 0.05, "iron_green", 5)
            m.box((x, 0, 0.95 + m.rng.random() * 0.2), (0.22, 0.3, 0.1), "iron_green")
        for x in (-1.0, 1.0):
            m.rod((x, 0.42, 0.0), (x, 0.42, 2.1), 0.04, "steel", 6)
        m.box((0, 0.4, 2.12), (2.2, 0.14, 0.06), "steel")
        m.box((0, 0.3, 2.05), (1.8, 0.22, 0.07), "glow_warm")  # the grow lamp
        m.save("planter_lamp")

    def bike():
        m = Model(75)
        m.box((0, 0, 0.5), (0.34, 1.3, 0.22), "iron_blue")
        m.box((0, -0.65, 0.58), (0.3, 0.55, 0.2), "iron_blue", tilt=-14)
        m.box((0, 0.1, 0.72), (0.36, 0.5, 0.12), "black")  # seat
        m.box((0, 0.7, 0.55), (0.42, 0.4, 0.24), "steel")  # the engine pod
        m.box((0, -0.62, 0.85), (0.5, 0.05, 0.1), "steel")  # bars
        m.box((0, -0.86, 0.6), (0.18, 0.05, 0.1), "glow_warm")  # lamp
        for y in (-0.45, 0.55):
            m.box((0, y, 0.3), (0.5, 0.35, 0.08), "iron_grey")
            m.box((0, y, 0.26), (0.34, 0.24, 0.04), "glow_cyan")  # thrusters
        m.save("hover_bike")

    def crates():
        m = Model(76)
        spec = [((0, 0, 0.35), (1.0, 0.9, 0.7), "rust", 0), ((0.05, 0.05, 1.0), (0.8, 0.8, 0.6), "tarp_ochre", 12),
                ((-0.2, -0.1, 1.55), (0.5, 0.5, 0.5), "iron_grey", -20)]
        for c, s, mat, turn in spec:
            m.box(c, s, mat, turn=turn)
        m.box((0.2, -0.46, 0.4), (0.4, 0.04, 0.3), "hazard")
        m.save("crate_stack")

    def notice():
        m = Model(77)
        m.box((0, 0.1, 1.8), (2.4, 0.08, 1.4), "black")
        for _ in range(22):
            w, h = m.rng.uniform(0.2, 0.55), m.rng.uniform(0.25, 0.5)
            x, z = m.rng.uniform(-1.05, 1.05), m.rng.uniform(1.2, 2.45)
            m.box((x, 0.05, z), (w, 0.02, h), m.rng.choice(["paint", "yellow", "tarp_ochre", "concrete", "sign_dead", "hazard"]),
                  turn=m.rng.uniform(-6, 6))
        m.box((0.7, 0.03, 2.5), (0.5, 0.02, 0.3), "glow_amber")  # the one new notice
        m.rod((-1.1, 0.12, 1.1), (-1.1, 0.12, 1.2), 0.03, "steel", 5)
        m.save("notice_board")

    def lamp():
        m = Model(78)
        m.box((0, 0.2, 3.0), (0.1, 0.1, 0.3), "steel")  # the wall plate
        m.rod((0, 0.2, 3.1), (0, -0.2, 3.1), 0.03, "steel", 6)
        m.rod((0, -0.2, 3.1), (0, -0.2, 2.9), 0.02, "steel", 5)
        m.box((0, -0.2, 2.78), (0.26, 0.26, 0.32), "glow_amber")
        m.box((0, -0.2, 2.95), (0.3, 0.3, 0.04), "black")
        for dx in (-0.13, 0.13):  # the cage
            m.rod((dx, -0.33, 2.62), (dx, -0.33, 2.94), 0.015, "black", 4)
            m.rod((dx, -0.07, 2.62), (dx, -0.07, 2.94), 0.015, "black", 4)
        m.save("court_lamp")

    def frame():
        m = Model(79)
        for x in (-4.3, 4.3):
            m.box((x, 0, 3.0), (0.4, 0.4, 6.0), "concrete")
            m.box((x, 0, 0.1), (0.7, 0.7, 0.2), "steel")
        m.box((0, 0, 6.1), (9.0, 0.5, 0.45), "steel")
        m.box((0, -0.28, 6.1), (8.6, 0.06, 0.12), "glow_cyan")
        for x in (-2.2, 0.0, 2.2):  # hung signs and a cable run
            m.box((x, -0.1, 5.2), (1.4, 0.06, 0.7), "sign_dead" if x else "sign_amber")
            m.rod((x - 0.5, 0, 5.9), (x - 0.5, 0, 5.55), 0.02, "black", 4)
            m.rod((x + 0.5, 0, 5.9), (x + 0.5, 0, 5.55), 0.02, "black", 4)
        m.rod((-4.3, 0.1, 5.6), (4.3, 0.1, 5.4), 0.03, "black", 5)
        m.save("court_frame")

    for build in (scanner, washer, tap, planter, bike, crates, notice, lamp, frame):
        build()


def export():
    for obj in list(bpy.data.objects):
        bpy.data.objects.remove(obj, do_unlink=True)
    for name, m in NODES.items():
        parent = bpy.data.objects.new(name, None)
        bpy.context.collection.objects.link(parent)
        for mat, bm in m.parts.items():
            mesh = bpy.data.meshes.new(f"{name}_{mat}")
            bm.to_mesh(mesh)
            bm.free()
            mesh.materials.append(material(mat))
            obj = bpy.data.objects.new(f"{name}_{mat}", mesh)
            obj.parent = parent
            bpy.context.collection.objects.link(obj)
    bpy.ops.export_scene.gltf(filepath=str(OUT / "city.glb"), export_format="GLB", export_yup=True,
                              export_image_format="JPEG")
    # a block of the City on its own, for the workbench: the buildings that touch sector 1's ground, its arcade and its paving
    wanted = {n for n, parts in LAYOUT["groups"].items()
              if any(70 <= x <= 195 and -165 <= z <= -5 for part in parts for x, z in part["poly"])}
    wanted |= {"shops_n", "street", "ground_0_1", "ground_0_2", "ground_1_1", "ground_1_2"}
    for obj in [o for o in bpy.data.objects if o.parent is None and o.name not in wanted]:
        if True:
            for child in list(obj.children):
                bpy.data.objects.remove(child, do_unlink=True)
            bpy.data.objects.remove(obj, do_unlink=True)
    bpy.ops.export_scene.gltf(filepath=str(OUT.parent / "city" / "s1_block.glb"), export_format="GLB", export_yup=True,
                              export_image_format="JPEG")


for name, parts in LAYOUT["groups"].items():
    m = node(name)
    for part in parts:
        prism(m, part, part["code"] not in ("5N", "5S", "W"))
    dress_building(m, name, parts)
shacks()
shops()
ground()
street()
monorail()
far()
export()
flyers()
lantern_stair()
court_props()
shutil.rmtree(TEX_DIR, ignore_errors=True)
print("built", len(NODES), "nodes")
