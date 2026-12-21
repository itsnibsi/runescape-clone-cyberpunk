"""Sector briefs as data: the courts of a sector, what stands in them and why, checked and drawn as a black-and-white
plan. The brief (`docs/world/city/sectors/*.md`) is the words; this is the same sector as numbers, so that the
generator can build from it later and the paper and the build cannot drift apart.

    python tools/world/sectors.py            # checks every sector and draws its plan next to its brief

Metres, as `axis_plan.py`: x east, z south (the Line is z = 0), so a sector north of the Procession has negative z.
Every name is a placeholder.
"""
import json
import math
import sys
from pathlib import Path

OUT = Path(__file__).resolve().parents[2] / "docs/world/city/sectors"

# What can stand in a court: name -> (width along the court, depth across it, glyph, what it is). Metres.
KINDS = {
    "stall_food": (3.0, 2.0, "F", "food stall (existing model)"),
    "stall_parts": (3.0, 2.0, "P", "parts stall (existing model)"),
    "generator": (1.6, 1.6, "G", "shared generator (existing model)"),
    "bench": (2.0, 0.7, "B", "bench (existing model)"),
    "bin": (0.7, 0.7, "b", "bin (existing model)"),
    "terminal": (0.9, 0.7, "T", "housing terminal (existing model)"),
    "notice": (2.4, 0.3, "N", "notice board, on a wall (new)"),
    "washer": (1.2, 1.0, "W", "street washer, coin and token (new)"),
    "tap": (0.6, 0.6, "S", "standpipe (new)"),
    "planter": (2.2, 1.0, "H", "allotment planter under a grow lamp (new)"),
    "bike": (1.9, 0.7, "K", "parked hover bike (new)"),
    "crate": (1.0, 1.0, "C", "crates (new)"),
    "lamp": (0.4, 0.4, "L", "caged work light on a bracket"),
    "scanner": (0.8, 0.8, "X", "Authority scanner post, at a court mouth (new)"),
}

SECTORS = {
    "S1": {
        "name": "Sector 1: tenements",
        "slabs": [(84, 101), (110, 127), (136, 153), (162, 179)],  # x ranges; all run z -146 to -62
        "z": (-146, -62),
        "lane": 3.0,  # the clear walking lane down the middle of every court, metres
        "courts": {
            "C1 the Wash Court": {
                "x": (101, 110), "mood": "damp, domestic, loud with machines",
                "things": [  # (kind, z, side)  side: w = against the west wall, e = east wall
                    ("scanner", -64, "w"), ("scanner", -64, "e"), ("notice", -68, "e"),
                    ("bench", -74, "e"), ("bin", -76, "w"), ("lamp", -78, "w"),
                    ("washer", -84.5, "e"), ("washer", -87.5, "e"), ("washer", -90.5, "e"), ("washer", -93.5, "e"),
                    ("tap", -96, "w"), ("lamp", -100, "e"), ("planter", -104, "w"), ("bench", -108, "w"),
                    ("bin", -111, "e"), ("lamp", -114, "w"), ("crate", -116.5, "e"), ("bike", -125, "w"),
                    ("lamp", -128, "e"), ("planter", -132, "e"), ("tap", -138, "w"), ("lamp", -142, "w"),
                ],
            },
            "C2 the Stall Court": {
                "x": (127, 136), "mood": "the market: steam, amber, haggling, the night's busiest place",
                "things": [
                    ("scanner", -64, "w"), ("scanner", -64, "e"),
                    ("stall_food", -70, "w"), ("stall_parts", -70, "e"), ("lamp", -73, "w"), ("lamp", -73, "e"),
                    ("stall_food", -77, "w"), ("stall_parts", -77, "e"),
                    ("stall_food", -84, "w"), ("stall_parts", -84, "e"), ("lamp", -87, "w"), ("lamp", -87, "e"),
                    ("stall_food", -91, "w"), ("stall_food", -98, "w"), ("bike", -90, "e"),
                    ("lamp", -101, "w"), ("bench", -109, "e"), ("bench", -106, "w"),
                    ("bin", -108, "w"), ("bin", -111.5, "e"), ("generator", -114.5, "e"), ("tap", -115, "w"),
                    ("terminal", -124, "e"), ("lamp", -122, "w"), ("crate", -127, "e"), ("lamp", -130, "e"),
                    ("notice", -144, "w"),
                ],
            },
            "C3 the Allotment Court": {
                "x": (153, 162), "mood": "quiet and green under grow lamps, children, the best-kept place",
                "things": [
                    ("scanner", -64, "w"), ("scanner", -64, "e"), ("notice", -68, "w"),
                    ("planter", -72, "w"), ("planter", -72, "e"), ("planter", -76, "w"), ("planter", -76, "e"),
                    ("bench", -86, "w"), ("lamp", -84, "e"), ("planter", -88, "e"), ("tap", -92, "w"),
                    ("planter", -96, "w"), ("planter", -96, "e"), ("lamp", -100, "w"), ("bench", -104, "e"),
                    ("crate", -108, "w"), ("planter", -112, "w"), ("planter", -112, "e"), ("lamp", -116, "e"),
                    ("bike", -125, "w"), ("bin", -124, "e"), ("planter", -128, "e"), ("lamp", -132, "w"),
                    ("terminal", -136, "w"), ("planter", -140, "e"),
                ],
            },
        },
        # the landmark options of the brief, so the plan shows where each would stand: (key, label, x, z, w, d)
        "chosen": "C",  # the user's pick, 2026-12-21: the Lantern Stair
        "landmarks": {
            "A": ("Notice Wall", "A", 131.5, -146.5, 9.0, 1.5),
            "B": ("Cistern on legs", "B", 131.5, -112.0, 5.0, 5.0),
            "C": ("Lantern Stair", "C", 134.6, -100.5, 2.8, 11.0),
        },
        "doors": [-80, -120],  # lobby doors on every court face, at these z; each needs 1 m clear and a margin
        "shops": [("Close Shave (barber)", 101.2, -73.0)],
        "people": ["tenant", "errand kid", "stallholder", "laundress", "courier", "off-shift clerk", "elder on a bench",
                   "patrol (walks through)"],
    },
}


def place(court, thing, sector):
    """The footprint (x0, z0, x1, z1) of a thing: its width runs along the court, its depth out from its wall."""
    kind, z, side = thing
    w, d = KINDS[kind][:2]
    x0, x1 = court["x"]
    if kind in ("notice",) and z < sector["z"][0] + 6:
        return (x0 + 0.5, z - 0.15, x1 - 0.5, z + 0.15)
    if side == "w":
        return (x0 + 0.2, z - w / 2, x0 + 0.2 + d, z + w / 2)
    return (x1 - 0.2 - d, z - w / 2, x1 - 0.2, z + w / 2)


def court_rects():
    """Every court of every sector as (x0, z0, x1, z1): what the older shanty fill must leave empty."""
    return [(c["x"][0], s["z"][0], c["x"][1], s["z"][1]) for s in SECTORS.values() for c in s["courts"].values()]


def inside(x, z, margin=0.0):
    return any(a - margin <= x <= c + margin and b - margin <= z <= d + margin for a, b, c, d in court_rects())


def court_things():
    """(kind, centre x, centre z, side) for every thing in every court."""
    out = []
    for sector in SECTORS.values():
        for court in sector["courts"].values():
            for thing in court["things"]:
                b = place(court, thing, sector)
                out.append((thing[0], (b[0] + b[2]) / 2, (b[1] + b[3]) / 2, thing[2]))
    return out


def footprint_points(box, step=0.5):
    """Sample points inside a footprint, for turning it into the tiles it covers."""
    x0, z0, x1, z1 = box
    xs = [x0 + 0.05 + i * step for i in range(int((x1 - x0 - 0.1) / step) + 1)]
    zs = [z0 + 0.05 + i * step for i in range(int((z1 - z0 - 0.1) / step) + 1)]
    return [(x, z) for x in xs for z in zs]


def solid_footprints(decor=("lamp", "notice")):
    """Footprints of everything in the courts that stands on the ground (lamps and notice boards hang on walls)."""
    out = []
    for sector in SECTORS.values():
        for court in sector["courts"].values():
            for thing in court["things"]:
                if thing[0] in KINDS and thing[0] not in decor:
                    out.append(place(court, thing, sector))
        key = sector.get("chosen")
        if key:
            _, _, x, z, w, d = sector["landmarks"][key]
            out.append((x - w / 2, z - d / 2, x + w / 2, z + d / 2))
    return out


def wall_things():
    """(kind, x, z, turn, at the head wall?) for lamps and notice boards, and the court-mouth frames (kind 'frame')."""
    out = []
    for sector in SECTORS.values():
        z0, z1 = sector["z"]
        for court in sector["courts"].values():
            mid = (court["x"][0] + court["x"][1]) / 2
            out.append(("frame", mid, z1 - 6.0, 0))
            for thing in court["things"]:
                kind, z, side = thing
                if kind not in ("lamp", "notice"):
                    continue
                b = place(court, thing, sector)
                if kind == "notice" and z < z0 + 6:
                    out.append(("notice", mid, z0 + 0.2, 0))
                else:
                    out.append((kind, b[0] if side == "w" else b[2], (b[1] + b[3]) / 2, 90 if side == "w" else -90))
    return out


def check():
    """Everything stands in its court, leaves the lane clear, and nothing stands in anything else."""
    faults = []
    for code, sector in SECTORS.items():
        for cname, court in sector["courts"].items():
            x0, x1 = court["x"]
            mid = (x0 + x1) / 2
            boxes = []
            for thing in court["things"]:
                kind, z, _ = thing
                if kind not in KINDS:
                    faults.append(f"{code} {cname}: unknown kind {kind}")
                    continue
                b = place(court, thing, sector)
                if not (x0 <= b[0] and b[2] <= x1 and sector["z"][0] <= b[1] and b[3] <= sector["z"][1]):
                    faults.append(f"{code} {cname}: {kind} at z {z} is outside the court")
                head = kind == "notice" and z < sector["z"][0] + 6
                if kind != "scanner" and not head and b[0] < mid + sector["lane"] / 2 and b[2] > mid - sector["lane"] / 2:
                    faults.append(f"{code} {cname}: {kind} at z {z} is in the walking lane")
                for other, ob in boxes:
                    if b[0] < ob[2] and ob[0] < b[2] and b[1] < ob[3] and ob[1] < b[3]:
                        faults.append(f"{code} {cname}: {kind} at z {z} overlaps {other}")
                boxes.append((kind, b))
                head = kind == "notice" and z < sector["z"][0] + 6
                if kind != "scanner" and not head:
                    for door in sector.get("doors", []):
                        if abs((b[1] + b[3]) / 2 - door) < KINDS[kind][0] / 2 + 1.5:
                            faults.append(f"{code} {cname}: {kind} at z {z} is in front of a lobby door (z {door})")
            for key in [sector.get("chosen")]:
                if key and key in sector["landmarks"]:
                    label, _, lx, lz, lw, ld = sector["landmarks"][key]
                    lb = (lx - lw / 2, lz - ld / 2, lx + lw / 2, lz + ld / 2)
                    if x0 <= lx <= x1:
                        if lb[0] < mid + sector["lane"] / 2 and lb[2] > mid - sector["lane"] / 2:
                            faults.append(f"{code} {label}: stands in {cname}'s walking lane")
                        for other, ob in boxes:
                            if lb[0] < ob[2] and ob[0] < lb[2] and lb[1] < ob[3] and ob[1] < lb[3]:
                                faults.append(f"{code} {label}: overlaps {other} in {cname}")
                        for door in sector.get("doors", []):
                            if lb[1] - 1.5 < door < lb[3] + 1.5:
                                faults.append(f"{code} {label}: covers a lobby door (z {door})")
    return faults


def draw():
    from PIL import Image, ImageDraw, ImageFont
    for code, sector in SECTORS.items():
        px = 16
        west, east, south, north = 72, 192, -12, -154  # the sheet's metres; north is up
        left, top = 60, 150  # paper margin and title block, in pixels
        side = 640  # the legend column
        W, H = (east - west) * px + left * 2 + side, (south - north) * px + top + 90
        img = Image.new("RGB", (W, H), "#fbfaf6")
        g = ImageDraw.Draw(img)

        def face(size, bold=False):
            for name in (("arialbd.ttf" if bold else "arial.ttf"), "DejaVuSans.ttf"):
                try:
                    return ImageFont.truetype(name, size)
                except OSError:
                    pass
            return ImageFont.load_default()

        small, mid, big, huge = face(18), face(22, True), face(30, True), face(44, True)

        def at(x, z):
            return ((x - west) * px + left, (z - north) * px + top)

        def box(b):
            (a, c), (d, e) = at(b[0], b[1]), at(b[2], b[3])
            return a, c, d, e

        def rect(b, fill=None, outline="#111111", width=2):
            g.rectangle(box(b), fill=fill, outline=outline, width=width)

        def hatch(b, gap=9, tone="#777777"):
            a, c, d, e = box(b)
            layer = Image.new("L", (int(d - a) + 1, int(e - c) + 1), 0)
            ld = ImageDraw.Draw(layer)
            w, h = layer.size
            for k in range(-h, w, gap):
                ld.line([k, h, k + h, 0], fill=255, width=1)
            img.paste(Image.new("RGB", layer.size, tone), (int(a), int(c)), layer)

        def dashed(p, q, tone="#555555", dash=10, width=2):
            n = max(1, int(math.dist(p, q) / dash))
            for i in range(0, n, 2):
                s, e = i / n, min(1.0, (i + 1) / n)
                g.line([p[0] + (q[0] - p[0]) * s, p[1] + (q[1] - p[1]) * s, p[0] + (q[0] - p[0]) * e, p[1] + (q[1] - p[1]) * e],
                       fill=tone, width=width)

        def tag(x, y, words, font, fill="#111111", halo=True):
            if halo:
                w = g.textlength(words, font=font)
                g.rectangle([x - 3, y - 1, x + w + 3, y + font.size + 3], fill="#fbfaf6")
            g.text((x, y), words, fill=fill, font=font)

        # title block
        g.rectangle([left, 24, W - left, top - 30], outline="#111111", width=3)
        g.text((left + 18, 34), f"{sector['name'].upper()}", fill="#111111", font=huge)
        g.text((left + 18, 92), "Black-and-white plan, 1:1 in metres (16 px a metre). North is up. Every name is a placeholder.",
               fill="#333333", font=small)
        g.text((W - left - 520, 40), "Brief: s1-tenements.md", fill="#111111", font=mid)
        g.text((W - left - 520, 74), "Checked by tools/world/sectors.py", fill="#333333", font=small)

        # the street and the arcade, south of the sector
        z0, z1 = sector["z"]
        rect((west, z1, east, south), "#ecebe6", "#bbbbbb", 1)
        rect((west, -50, east, -44), "#dddcd6", "#999999", 1)
        dashed(at(west, -47), at(east, -47), "#888888")
        tag(*at(west + 2, -49.2), "arcade street (the courts open onto it)", small, "#444444", False)
        rect((78, -40, 178, -20), "#cfcfc9", "#111111", 3)
        hatch((78, -40, 178, -20), 12, "#aaaaa0")
        tag(*at(84, -33), "NORTH RATION ARCADE: licensed shops, the only colour on the axis", mid)
        tag(*at(84, -10.5), "THE PROCESSION (no vehicles) is south of the arcade", mid, "#444444", False)

        # the slabs: outline, stepped tiers, a core, the name and the heights
        names = "ABCD"
        for i, (x0, x1) in enumerate(sector["slabs"]):
            rect((x0, z0, x1, z1), "#e2e1dc", "#111111", 4)
            rect((x0 + 2, z0 + 6, x1 - 2, z1 - 6), None, "#555555", 2)
            rect((x0 + 5, z0 + 14, x1 - 5, z1 - 14), "#c9c8c2", "#333333", 2)
            core = (x0 + 6.5, (z0 + z1) / 2 - 3, x1 - 6.5, (z0 + z1) / 2 + 3)
            rect(core, "#ffffff", "#111111", 2)
            a, c, d, e = box(core)
            g.line([a, c, d, e], fill="#111111", width=2)
            g.line([a, e, d, c], fill="#111111", width=2)
            tag(*at(x0 + 3.0, z0 + 7.2), f"SLAB {names[i]}", mid, "#111111", False)
            tag(*at(x0 + 3.0, z0 + 10.2), "67 m, then 96, then 112", small, "#333333", False)
        # the sector's outer slab faces are the walls of the sector; the lobby doors face the courts
        for x0, x1 in sector["slabs"]:
            for z in (-80, -120):
                for x in (x0, x1):
                    a, c = at(x, z)
                    g.rectangle([a - 6, c - 9, a + 6, c + 9], fill="#ffffff", outline="#111111", width=3)

        # the courts
        for cname, court in sector["courts"].items():
            x0, x1 = court["x"]
            rect((x0, z0, x1, z1), "#ffffff", "#111111", 2)
            mid_x = (x0 + x1) / 2
            half = sector["lane"] / 2
            dashed(at(mid_x - half, z0), at(mid_x - half, z1), "#999999")
            dashed(at(mid_x + half, z0), at(mid_x + half, z1), "#999999")
            title, _, rest = cname.partition(" ")
            a, _ = at(x0, z0)
            tag(a - 40, at(0, z0)[1] - 84, title, big, "#111111", False)
            tag(a - 40, at(0, z0)[1] - 48, rest, mid, "#111111", False)
            for z in range(-78, -142, -12):  # laundry across the court
                dashed(at(x0, z), at(x1, z), "#8a8a8a", 5, 1)
            for thing in court["things"]:
                kind = thing[0]
                b = place(court, thing, sector)
                rect(b, "#9a9a95" if kind not in ("lamp", "scanner") else "#111111", "#111111", 1)
                a, c = at((b[0] + b[2]) / 2, (b[1] + b[3]) / 2)
                dx = -22 if thing[2] == "w" else 8
                tag(a + dx, c - 10, KINDS[kind][2], small, "#111111", True)
            # the width of the court, as a dimension line
            p, q = at(x0, z1 + 4.5), at(x1, z1 + 4.5)
            g.line([p, q], fill="#111111", width=2)
            tag((p[0] + q[0]) / 2 - 12, p[1] - 22, "9 m", small, "#111111", False)

        # the landmark options; the chosen one is solid
        chosen = sector.get("chosen", "")
        for key, (label, glyph, x, z, w, d) in sector["landmarks"].items():
            b = (x - w / 2, z - d / 2, x + w / 2, z + d / 2)
            on = key == chosen
            if on:
                rect(b, "#ffe9a8", "#111111", 5)
                hatch(b, 7, "#b08a1c")
            else:
                a, c, e, f = box(b)
                for s, tt in ((0, 1),):
                    dashed((a, c), (e, c), "#111111", 8, 3)
                    dashed((e, c), (e, f), "#111111", 8, 3)
                    dashed((e, f), (a, f), "#111111", 8, 3)
                    dashed((a, f), (a, c), "#111111", 8, 3)
            ax, ay = at(x, z)
            g.ellipse([ax - 17, ay - 17, ax + 17, ay + 17], fill="#ffffff", outline="#111111", width=3)
            g.text((ax - 8, ay - 14), glyph, fill="#111111", font=mid)
            tag(ax + 26, ay + (6 if key == "A" else -14), f"{label}{'  (CHOSEN)' if on else '  (not chosen)'}",
                mid if on else small, "#111111" if on else "#666666")
        for label, x, z in sector["shops"]:
            a, c = at(x, z)
            g.ellipse([a - 11, c - 11, a + 11, c + 11], outline="#111111", width=4)
            tag(a - 235, c - 12, label, small)

        # north arrow and scale
        ax, ay = W - left - side + 60, top + 800
        g.polygon([(ax, ay - 50), (ax - 16, ay), (ax + 16, ay)], fill="#111111")
        g.text((ax - 8, ay + 6), "N", fill="#111111", font=mid)
        p, q = (ax - 50 + 40, ay + 90), (ax - 50 + 40 + 20 * px, ay + 90)
        g.line([p, q], fill="#111111", width=5)
        g.text((p[0], p[1] + 8), "20 m", fill="#111111", font=small)

        # the legend
        lx = (east - west) * px + left + 50
        y = top
        g.text((lx, y), "LEGEND", fill="#111111", font=big)
        y += 48
        for kind, (w, d, glyph, what) in KINDS.items():
            g.rectangle([lx, y + 2, lx + 24, y + 22], fill="#9a9a95" if kind not in ("lamp", "scanner") else "#111111",
                        outline="#111111")
            g.text((lx + 36, y), f"{glyph}   {what}", fill="#111111", font=small)
            y += 30
        y += 14
        for line in ("dashed pair = the 3 m walking lane, always clear", "thin dashes across = laundry lines overhead",
                     "white blocks on a slab = lobby doors", "crossed box = a slab's lift and stair core",
                     "tiers = the slab steps back at 67 m and 96 m", "ringed dot = the licensed barber's door",
                     "lettered circles = the landmark options"):
            g.text((lx, y), line, fill="#333333", font=small)
            y += 28
        img.save(OUT / f"{code.lower()}-plan.png")


def reach(step=0.5, clear=0.6):
    """Flood the walkable ground of every court from the arcade street, with everything eroded by `clear` metres of body
    width, and report what cannot be reached: lobby doors, shops and the landmark's foot. Returns (faults, stats)."""
    faults, stats = [], {}
    for code, sector in SECTORS.items():
        z0, z1 = sector["z"]
        xs0, xs1 = sector["slabs"][0][0], sector["slabs"][-1][1]
        nx, nz = int((xs1 - xs0) / step), int((z1 - z0 + 8) / step)
        solid = [[True] * nx for _ in range(nz)]
        for court in sector["courts"].values():
            for j in range(nz):
                z = z0 + j * step
                for i in range(nx):
                    x = xs0 + i * step
                    if court["x"][0] <= x < court["x"][1] and z <= z1 + 8:
                        solid[j][i] = False
        for j in range(nz):  # the arcade strip south of the slabs is open ground
            if z0 + j * step >= z1:
                solid[j] = [False] * nx
        boxes = []
        for court in sector["courts"].values():
            boxes += [place(court, th, sector) for th in court["things"]
                      if th[0] in KINDS and not (th[0] == "notice" and th[1] < z0 + 6)]  # head-wall boards hang flat
        for key in [sector.get("chosen")]:
            if key:
                _, _, lx, lz, lw, ld = sector["landmarks"][key]
                boxes.append((lx - lw / 2, lz - ld / 2, lx + lw / 2, lz + ld / 2))
        for b in boxes:
            for j in range(nz):
                z = z0 + j * step
                if b[1] - clear < z < b[3] + clear:
                    for i in range(nx):
                        x = xs0 + i * step
                        if b[0] - clear < x < b[2] + clear:
                            solid[j][i] = True
        # walls: erode the court edges
        for court in sector["courts"].values():
            for j in range(nz):
                for i in range(nx):
                    x = xs0 + i * step
                    if court["x"][0] <= x < court["x"][0] + clear or court["x"][1] - clear <= x < court["x"][1]:
                        if z0 + j * step < z1:
                            solid[j][i] = True
        start = [(j, i) for j in range(nz) for i in range(nx) if z0 + j * step >= z1 + 2 and not solid[j][i]]
        seen, todo = set(start), list(start)
        while todo:
            j, i = todo.pop()
            for dj, di in ((1, 0), (-1, 0), (0, 1), (0, -1)):
                a, c = j + dj, i + di
                if 0 <= a < nz and 0 <= c < nx and (a, c) not in seen and not solid[a][c]:
                    seen.add((a, c))
                    todo.append((a, c))
        free = sum(1 for j in range(nz) for i in range(nx) if not solid[j][i] and z0 + j * step < z1)
        got = sum(1 for j, i in seen if z0 + j * step < z1)
        stats[code] = {"open_m2": round(free * step * step), "reached_m2": round(got * step * step)}
        if got < free:
            lost = [(round(xs0 + i * step, 1), round(z0 + j * step, 1)) for j in range(nz) for i in range(nx)
                    if not solid[j][i] and z0 + j * step < z1 and (j, i) not in seen]
            faults.append(f"{code}: {round((free - got) * step * step)} m2 of open court ground is cut off from the street, "
                          f"around x {lost[0][0]}..{lost[-1][0]}, z {min(z for _, z in lost)}..{max(z for _, z in lost)}")
        for cname, court in sector["courts"].items():
            mid = (court["x"][0] + court["x"][1]) / 2
            for door in sector.get("doors", []):
                j, i = int((door - z0) / step), int((mid - xs0) / step)
                if (j, i) not in seen:
                    faults.append(f"{code} {cname}: the lane at z {door} cannot be walked to from the street")
    return faults, stats


def sight(code="S1"):
    """How far one can see down each court's lane from the arcade (to the first thing in the way), in metres."""
    sector = SECTORS[code]
    out = {}
    for cname, court in sector["courts"].items():
        mid = (court["x"][0] + court["x"][1]) / 2
        z0, z1 = sector["z"]
        blockers = [b for th in court["things"] if th[0] in KINDS for b in [place(court, th, sector)]
                    if KINDS[th[0]][0] and b[0] < mid + 0.2 and b[2] > mid - 0.2]
        for key in [sector.get("chosen")]:
            if key:
                _, _, lx, lz, lw, ld = sector["landmarks"][key]
                if lx - lw / 2 < mid < lx + lw / 2:
                    blockers.append((lx - lw / 2, lz - ld / 2, lx + lw / 2, lz + ld / 2))
        nearest = max([b[3] for b in blockers], default=z0)
        out[cname] = round(z1 - nearest, 1)
    return out


def geojson(path):
    """The plan as GeoJSON in plan metres (x east, z south), for QGIS or any GIS: slabs, courts, things, landmarks, shops."""
    feats = []

    def poly(b, **props):
        x0, z0, x1, z1 = b
        feats.append({"type": "Feature", "properties": props,
                      "geometry": {"type": "Polygon", "coordinates": [[[x0, z0], [x1, z0], [x1, z1], [x0, z1], [x0, z0]]]}})
    for code, sector in SECTORS.items():
        z0, z1 = sector["z"]
        for i, (x0, x1) in enumerate(sector["slabs"]):
            poly((x0, z0, x1, z1), layer="slab", sector=code, name=f"Slab {'ABCD'[i]}", floors_m="67/96/112")
        for cname, court in sector["courts"].items():
            poly((court["x"][0], z0, court["x"][1], z1), layer="court", sector=code, name=cname, mood=court["mood"])
            for th in court["things"]:
                if th[0] in KINDS:
                    poly(place(court, th, sector), layer="thing", sector=code, kind=th[0], what=KINDS[th[0]][3])
        for key, (label, _, x, z, w, d) in sector["landmarks"].items():
            poly((x - w / 2, z - d / 2, x + w / 2, z + d / 2), layer="landmark", sector=code, name=label,
                 chosen=(key == sector.get("chosen")))
        for label, x, z in sector["shops"]:
            feats.append({"type": "Feature", "properties": {"layer": "shop", "sector": code, "name": label},
                          "geometry": {"type": "Point", "coordinates": [x, z]}})
    Path(path).write_text(json.dumps({"type": "FeatureCollection", "name": "axis-sectors", "features": feats}), encoding="utf8")


def main():
    faults = check()
    walk, stats = reach()
    faults += walk
    for f in faults:
        print("FAULT", f)
    for code, s in stats.items():
        print(f"{code}: {s['open_m2']} m2 of court ground, {s['reached_m2']} m2 reachable from the street; "
              f"sight down each court: {sight(code)}")
    OUT.mkdir(parents=True, exist_ok=True)
    geojson(OUT / "sectors.geojson")
    counts = {c: sum(len(ct["things"]) for ct in s["courts"].values()) for c, s in SECTORS.items()}
    print(f"sectors: {counts}, {len(faults)} fault(s)")
    if "--no-draw" not in sys.argv:
        draw()
    return 1 if faults else 0


if __name__ == "__main__":
    sys.exit(main())
