"""Draws plan_grey.png: the grey town and floor 1 on the world's own tiles, north up, and measures the walk.

Run: python plan_grey.py  (needs Pillow)
"""

from collections import deque
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

S = 12  # pixels per tile
X0, X1 = -24, 67  # world tiles drawn, both included
Y0, Y1 = 48, 173
MARGIN, TOP, SIDE = 40, 96, 560
BLACK, WHITE = 0, 255

# Everything is x0, y0, x1, y1 in world tiles, both ends included. The axis is the line between tiles 21 and 22.
TOWN = (-8, 57, 51, 96)
FLOOR = (-6, 122, 49, 165)
TOWER = (-16, 116, 59, 171)
GATE = (18, 116, 25, 121)

START = {  # there from the beginning, blocks the way
    "REEVE\nboard-keeper": (6, 83, 13, 88),
    "WORKS\nbench, bank": (30, 83, 37, 88),
    "SHACK\nyour cot": (8, 64, 13, 68),
    "SHACK\nshut": (30, 64, 35, 68),
}
STAGE_1 = {"1\nKITCHEN": (-3, 83, 2, 88)}
STAGE_2 = {"2\nTANK": (41, 63, 46, 68)}
LATER = {"later\nCLINIC": (-3, 63, 2, 68), "later\nIBBY": (41, 83, 46, 88)}
STATUES = [(11, 91, 14, 94), (29, 91, 32, 94)]
FIRE = (21, 76, 22, 77)
BOARD = (15, 84, 15, 86)
GATE_LAMPS = [(16, 96), (27, 96)]
STREET_LAMPS = [(x, y) for x in (-5, 4, 13, 30, 39, 48) for y in (73, 80)]

PUMP = (-6, 152, 9, 165)
CORE = (10, 152, 33, 165)
CELLS = (34, 152, 49, 165)
WEST = (-6, 130, 7, 151)
HALL = (10, 122, 33, 129)
PHARMACY = (38, 122, 49, 126)
FOUNTAIN = (18, 137, 25, 144)
SHUTTERS = [(46, y, 49, y + 2) for y in (149, 145, 141, 137, 133, 129)]
COLUMNS = [(x, y, x + 1, y + 1) for x in (10, 16, 26, 32) for y in (132, 148)]
WRECKS = [(18, 106, 19, 108), (24, 106, 25, 108)]  # on the causeway, a lane four wide between them


def mirror(r):
    return 43 - r[2], r[1], 43 - r[0], r[3]


def inside(r, x, y):
    return r[0] <= x <= r[2] and r[1] <= y <= r[3]


def walkable(x, y):
    """The plan as the player walks it, from the start of the game: later things leave their plots empty."""
    solid = [*START.values(), *STATUES, FIRE, BOARD]
    if inside(TOWN, x, y):
        edge = y in (TOWN[1], TOWN[3]) or x in (TOWN[0], TOWN[2])
        return (not edge or 18 <= x <= 25) and not any(inside(r, x, y) for r in solid)
    if inside((18, 48, 25, 121), x, y):  # road, causeway, gate
        return not any(inside(r, x, y) for r in WRECKS)
    if not inside(FLOOR, x, y):
        return False
    if any(inside(r, x, y) for r in [CORE, WEST, PHARMACY, FOUNTAIN, *SHUTTERS, *COLUMNS]):
        return False
    for room, doors in ((HALL, ((20, 129), (21, 129), (22, 129), (23, 129), (33, 125), (33, 126), (10, 125), (10, 126))),
                        (PUMP, ((8, 152), (9, 152))), (CELLS, ((34, 152), (35, 152)))):
        wall = inside(room, x, y) and (y == room[1] if room is not HALL else (y == room[3] or x in (room[0], room[2])))
        if wall and (x, y) not in doors:
            return False
    return True


def steps(a, b):
    """Tiles from `a` to `b`, eight ways, no cutting corners."""
    seen, queue = {a: 0}, deque([a])
    while queue:
        x, y = queue.popleft()
        if (x, y) == b:
            return seen[b]
        for dx in (-1, 0, 1):
            for dy in (-1, 0, 1):
                n = (x + dx, y + dy)
                if n not in seen and walkable(*n) and walkable(x + dx, y) and walkable(x, y + dy):
                    seen[n] = seen[x, y] + 1
                    queue.append(n)
    raise SystemExit(f"no way from {a} to {b}")


def font(size, bold=False):
    for name in ("arialbd.ttf" if bold else "arial.ttf", "DejaVuSans.ttf"):
        try:
            return ImageFont.truetype(name, size)
        except OSError:
            continue
    return ImageFont.load_default(size)


def main():
    stops = {"fire": (22, 75), "bench": (33, 82), "board": (16, 85), "gate": (22, 121), "shutter": (45, 138),
             "cells": (40, 158), "pumps": (2, 158), "cart": (28, 140), "Cross": (22, 50)}
    walk = {pair: steps(stops[pair[0]], stops[pair[1]]) for pair in (
        ("fire", "gate"), ("gate", "shutter"), ("shutter", "bench"), ("bench", "board"), ("gate", "cells"),
        ("gate", "pumps"), ("pumps", "bench"), ("Cross", "fire"))}
    for (a, b), n in walk.items():
        print(f"{a} to {b}: {n} tiles, {n * 0.45:.0f} s at 0.45 s a tile")

    w, h = X1 - X0 + 1, Y1 - Y0 + 1
    img = Image.new("L", (w * S + MARGIN * 2 + SIDE, h * S + TOP + MARGIN), WHITE)
    d = ImageDraw.Draw(img)

    def box(r):
        return MARGIN + (r[0] - X0) * S, TOP + (Y1 - r[3]) * S, MARGIN + (r[2] + 1 - X0) * S, TOP + (Y1 + 1 - r[1]) * S

    def rect(r, fill=None, width=2, outline=BLACK):
        d.rectangle(box(r), fill=fill, outline=outline, width=width)

    def hatch(r, gap, fill=WHITE):
        """Diagonal lines: not there at the start."""
        x0, y0, x1, y1 = box(r)
        tile = Image.new("L", (x1 - x0, y1 - y0), fill)
        t = ImageDraw.Draw(tile)
        for k in range(-(y1 - y0), x1 - x0, gap):
            t.line([(k, y1 - y0), (k + y1 - y0, 0)], fill=BLACK)
        img.paste(tile, (x0, y0))
        d.rectangle((x0, y0, x1, y1), outline=BLACK, width=2)

    def label(r, text, size=14, back=WHITE, fill=BLACK, bold=True):
        x0, y0, x1, y1 = box(r)
        at, f = ((x0 + x1) / 2, (y0 + y1) / 2), font(size, bold)
        b = d.multiline_textbbox(at, text, font=f, anchor="mm", align="center", spacing=2)
        if back is not None:
            d.rectangle([b[0] - 4, b[1] - 3, b[2] + 4, b[3] + 3], fill=back)
        d.multiline_text(at, text, font=f, fill=fill, anchor="mm", align="center", spacing=2)

    def lamp(x, y, stage):
        x0, y0, x1, y1 = box((x, y, x, y))
        d.ellipse([x0 - 2, y0 - 2, x1 + 2, y1 + 2], fill=WHITE, outline=BLACK, width=2)
        d.text(((x0 + x1) / 2, (y0 + y1) / 2), str(stage), font=font(11, True), fill=BLACK, anchor="mm")

    def marker(x, y, letter):
        x0, y0, x1, y1 = box((x, y, x, y))
        cx, cy = (x0 + x1) / 2, (y0 + y1) / 2
        d.ellipse([cx - 11, cy - 11, cx + 11, cy + 11], fill=BLACK)
        d.text((cx, cy), letter, font=font(13, True), fill=WHITE, anchor="mm")

    d.text((MARGIN, 18), "FOOTING AND FLOOR 1, grey blockout", font=font(30, True), fill=BLACK)
    d.text((MARGIN, 58), "1 square = 8 x 8 tiles, on the world's own tiles. North is up. Placeholder names.",
           font=font(17), fill=BLACK)
    for x in range(X0, X1 + 2):
        if x % 8 == 0:
            px = MARGIN + (x - X0) * S
            d.line([(px, TOP), (px, TOP + h * S)], fill=215)
            d.text((px, TOP + h * S + 4), str(x), font=font(12), fill=90, anchor="ma")
    for y in range(Y0, Y1 + 2):
        if y % 8 == 0:
            py = TOP + (Y1 + 1 - y) * S
            d.line([(MARGIN, py), (MARGIN + w * S, py)], fill=215)
            d.text((MARGIN - 4, py), str(y), font=font(12), fill=90, anchor="rm")

    # The land as it is: basin, causeway, the Cross's gatehouse.
    rect((5, 99, 38, 112), fill=205)
    rect((18, 54, 25, 115), fill=235, width=1)
    rect((16, 51, 26, 53), fill=90)
    label((27, 48, 50, 53), "The gatehouse of BRAKEMAN'S CROSS,\nas it is today. The Cross is south of it.", 14)
    label((-22, 100, 4, 110), "THE BASIN\none fishing spot", 15)

    # The town.
    rect(TOWN, fill=WHITE, width=5)
    rect((-7, 74, 50, 79), fill=235, width=1)
    rect((18, 57, 25, 96), fill=235, width=1)
    label((-6, 75, 10, 78), "LAMP STREET", 14, 235)
    for text, r in START.items():
        rect(r, fill=WHITE, width=5)
        label(r, text, 13, None)
    for text, r in STAGE_1.items():
        hatch(r, 12)
        label(r, text, 13)
    for text, r in STAGE_2.items():
        hatch(r, 6)
        label(r, text, 13)
    for text, r in LATER.items():
        rect(r, width=1, outline=130)
        label(r, text, 13, bold=False)
    for r in STATUES:
        rect(r, fill=165)
    rect(FIRE, fill=BLACK)
    rect(BOARD, fill=BLACK)
    for x, y in GATE_LAMPS + STREET_LAMPS:
        lamp(x, y, 1)

    # The tower: walls, then what is inside.
    rect(TOWER, fill=70, width=3)
    rect(FLOOR, fill=WHITE)
    rect(GATE, fill=WHITE)
    label((18, 117, 25, 120), "GATE", 14, None)
    rect(PUMP, fill=WHITE, width=4)
    label(PUMP, "2  PUMP HALL\nsteel, 2 sweepers\ndoor opens: Lights done", 14)
    rect(CORE, fill=165, width=4)
    label(CORE, "CORE\nlift shaft, sealed", 14, 165)
    rect(CELLS, fill=WHITE, width=4)
    label(CELLS, "1  CELL ROOM\ncell racks, rats\ndoor opens: gate lamp", 14)
    rect(WEST, fill=165, width=4)
    label(WEST, "WEST ARCADE\nsealed", 14, 165)
    rect(HALL, fill=WHITE, width=4)
    label(HALL, "GATE HALL\none wreck, not safe", 14)
    rect(PHARMACY, fill=165, width=4)
    label(PHARMACY, "PHARMACY, later", 13, 165)
    for r in SHUTTERS:
        rect(r, fill=205)
    for r in COLUMNS:
        rect(r, fill=70)
    rect(FOUNTAIN, fill=165)
    label(FOUNTAIN, "dry\nfountain", 13, 165)
    label((11, 145, 32, 147), "ATRIUM, open to the arcades", 14)
    label((36, 137, 44, 143), "EAST\nARCADE\n6 shutters\nrats", 13)
    for r, doors in ((HALL, (20, 129, 23, 129)), (HALL, (33, 125, 33, 126)), (HALL, (10, 125, 10, 126)),
                     (PUMP, (8, 152, 9, 152)), (CELLS, (34, 152, 35, 152))):
        rect(doors, fill=WHITE, width=1)

    for x, y, letter in ((18, 107, "A"), (25, 107, "A"), (12, 124, "B"), (29, 140, "C"), (17, 101, "D")):
        marker(x, y, letter)

    lx, ly = MARGIN + w * S + 32, TOP

    def text(s, size=15, bold=False, gap=6):
        nonlocal ly
        f = font(size, bold)
        d.multiline_text((lx, ly), s, font=f, fill=BLACK, spacing=3)
        ly = d.multiline_textbbox((lx, ly), s, font=f, spacing=3)[3] + gap

    def head(s):
        nonlocal ly
        ly += 14
        text(s, 19, True, 8)

    head("HOW TO READ IT")
    text("Thick outline: there at the start.\nHatched: appears. 1 = stage 1, 2 = stage 2.\n"
         "Thin outline: empty plot in this build.\nDark: solid. Circles with 1: lamps that come on.")
    head("THE TOWN, 60 x 40, and why each is there")
    text("Fire: the one light at the start. Cook here.\n"
         "Reeve and the board: what the town needs.\nHand in here; first thing on the way back.\nKnocked out, you wake beside Reeve.\n"
         "Works: bench and bank crate under one roof.\nMake it, store it, 17 tiles from the board.\n"
         "Your shack: a roof and a cot.\nShut shack: opens when residents move in.\n"
         "The Residents: today's two statues, kept.\nWall: everything inside it is safe.")
    head("STAGE 1, LIGHTS")
    text("8 steel + 6 cable coil: gate lamps on,\n     cell room opens\n2 cell packs: twelve street lamps on\n"
         "5 cooked fish: the kitchen stands; Sutter\n     moves in from the fire, two diners come\n"
         "1 charge cell: lowest band of tower windows\nAll four: the pump hall door opens")
    head("STAGE 2, WATER")
    text("6 pipe lengths: the tank stands\n2 servo motors: water runs; the shut shack\n"
         "     opens, two residents move in, washing\n     lines cross the south end")
    head("FLOOR 1, 56 x 44")
    text("A  Causeway wrecks: thin steel, no enemies\nB  Gate-hall wreck: thin steel\n"
         "C  Delivery cart: much steel, by the sweeper\nD  Fishing spot in the basin\n"
         "The shell mirrors east to west. Only the\neast half and the two back rooms open.")
    head("THE ROUND, in tiles (seconds at 0.45 s a tile)")
    trip = walk["fire", "gate"] + walk["gate", "shutter"] + walk["shutter", "bench"] + walk["bench", "board"]
    for a, b in walk:
        text(f"{a} to {b}: {walk[a, b]}  ({walk[a, b] * 0.45:.0f} s)", gap=2)
    text(f"Fire, shutters, bench, board: {trip}  ({trip * 0.45:.0f} s)", bold=True)
    head("SCALE")
    d.line([(lx, ly + 6), (lx + 16 * S, ly + 6)], fill=BLACK, width=5)
    d.text((lx, ly + 14), "16 tiles, about 16 m", font=font(15), fill=BLACK)

    for r in (*STATUES, *WRECKS, FIRE, HALL, FOUNTAIN, *COLUMNS):  # the promise of symmetry, checked
        assert mirror(r) in (*STATUES, *WRECKS, FIRE, HALL, FOUNTAIN, *COLUMNS), r
    assert mirror(TOWN) == TOWN and mirror(TOWER) == TOWER and mirror(FLOOR) == FLOOR
    img.save(Path(__file__).resolve().parent / "plan_grey.png")


if __name__ == "__main__":
    main()
