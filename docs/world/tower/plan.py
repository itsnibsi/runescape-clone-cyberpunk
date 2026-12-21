"""Draws plan.png (ground level, in tiles, north up) and skyline.png (the view from the town).

Run: python plan.py  (needs Pillow)
"""

from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

OUT = Path(__file__).resolve().parent
S = 10  # pixels per tile
W, H = 128, 140  # tiles
MARGIN = 40
TOP = 90
SIDE = 420

BLACK, WHITE = 0, 255


def font(size, bold=False):
    for name in (("arialbd.ttf" if bold else "arial.ttf"), "DejaVuSans.ttf"):
        try:
            return ImageFont.truetype(name, size)
        except OSError:
            continue
    return ImageFont.load_default(size)


def plan():
    img = Image.new("L", (W * S + MARGIN * 2 + SIDE, H * S + TOP + MARGIN), WHITE)
    d = ImageDraw.Draw(img)

    def p(x, y):
        return MARGIN + x * S, TOP + y * S

    def rect(x0, y0, x1, y1, fill=None, outline=BLACK, width=2):
        d.rectangle([p(x0, y0), p(x1, y1)], fill=fill, outline=outline, width=width)

    def label(x, y, text, size=15, bold=False, back=WHITE):
        f = font(size, bold)
        box = d.multiline_textbbox(p(x, y), text, font=f, anchor="mm", align="center", spacing=2)
        d.rectangle([box[0] - 9, box[1] - 6, box[2] + 9, box[3] + 6], fill=back)
        d.multiline_text(p(x, y), text, font=f, fill=BLACK, anchor="mm", align="center", spacing=2)

    def marker(x, y, n):
        cx, cy = p(x, y)
        d.ellipse([cx - 11, cy - 11, cx + 11, cy + 11], fill=BLACK)
        d.text((cx, cy), str(n), font=font(13, True), fill=WHITE, anchor="mm")

    d.text((MARGIN, 18), "FOOTING AND THE CONCORD TOWER, ground level", font=font(30, True), fill=BLACK)
    d.text((MARGIN, 56), "1 square = 8 x 8 tiles. North is up. Placeholder names.", font=font(17), fill=BLACK)

    # Grid and the wild: tufts everywhere, then built things are painted over.
    for x in range(0, W + 1, 8):
        d.line([p(x, 0), p(x, H)], fill=215)
    for y in range(0, H + 1, 8):
        d.line([p(0, y), p(W, y)], fill=215)
    for x in range(3, W - 1, 5):
        for y in range(3, H - 1, 5):
            cx, cy = p(x + (y % 3) - 1, y + (x % 2))
            d.line([cx - 5, cy + 4, cx, cy - 5, cx + 5, cy + 4], fill=140, width=2)

    # West: the moat. East: the fallen blocks.
    d.polygon([p(x, y) for x, y in [(8, 56), (22, 58), (26, 76), (20, 96), (24, 114), (10, 118), (4, 90), (6, 72)]],
              fill=190, outline=BLACK)
    label(15, 84, "THE MOAT\nflooded\ntrench", 16, True)
    for x, y, w, h in [(104, 62, 9, 6), (115, 72, 7, 9), (102, 80, 10, 5), (112, 92, 11, 7), (104, 104, 7, 8),
                       (117, 108, 6, 6)]:
        rect(x, y, x + w, y + h, fill=165)
        d.line([p(x, y + h), p(x + w, y)], fill=BLACK, width=2)
    label(112, 88, "FALLEN BLOCKS\nfree salvage", 16, True)

    # Tower: symmetrical about x = 64.
    rect(30, 2, 98, 54, fill=90, width=3)  # outer wall
    rect(36, 6, 92, 50, fill=WHITE, width=2)  # floor 1, 56 x 44
    for x0 in (26, 92):  # corner buttresses, mirrored
        for y0 in (0, 46):
            rect(x0, y0, x0 + 10, y0 + 10, fill=90, width=3)

    rect(36, 6, 52, 20, fill=235)
    label(44, 13, "PUMP HALL\npipe, motors\nsweepers", 14, True, 235)
    rect(76, 6, 92, 20, fill=235)
    label(84, 13, "CELL ROOM\ncells\ndrones", 14, True, 235)
    rect(52, 6, 76, 20, fill=205)
    rect(60, 8, 68, 14, fill=90)
    label(64, 17, "CORE: lift, stair up", 14, True, 205)

    for x0, x1, name in ((36, 50, "WEST ARCADE\nshutters\nrats"), (78, 92, "EAST ARCADE\nfittings\nrats, dog")):
        for y in (22, 29, 36):
            rect(x0 if x0 == 36 else x1 - 5, y, x0 + 5 if x0 == 36 else x1, y + 5, fill=215)
        label((x0 + x1) / 2 + (2.5 if x0 == 36 else -2.5), 32, name.replace(" ", "\n"), 14, True)
    rect(52, 22, 76, 40, outline=BLACK)
    d.ellipse([p(60, 27), p(68, 35)], outline=BLACK, width=3, fill=225)
    label(64, 24.5, "ATRIUM: one sweeper loops", 13)
    label(64, 37.5, "dead fountain", 13)
    rect(52, 42, 76, 50, fill=235)
    label(64, 46, "GATE HALL (safe)", 14, True, 235)
    rect(60, 50, 68, 54, fill=WHITE)  # the gate
    label(44, 46, "FLOOR 1\nthe Concourse", 16, True)

    # The road on the axis, and the town.
    rect(60, 54, 68, 134, fill=228, width=1)
    label(64, 62, "THE CAUSEWAY", 15, True, 228)
    d.rounded_rectangle([p(34, 70), p(94, 126)], radius=30, fill=WHITE, outline=BLACK, width=3)
    for x in range(34, 94, 3):  # fence posts
        for y in (70, 126):
            if not 58 < x < 68:
                rect(x, y - 0.5, x + 1, y + 0.5, fill=BLACK)
    rect(59, 69, 69, 71, fill=228, outline=228)
    rect(36, 92, 92, 100, fill=228, width=1)  # cross street
    label(48, 96, "LAMP STREET", 14, True, 228)

    def house(x0, y0, x1, y1, name, stage):
        rect(x0, y0, x1, y1, fill=WHITE if stage == 0 else 232, width=3 if stage == 0 else 2)
        label((x0 + x1) / 2, (y0 + y1) / 2, name, 13, stage == 0, WHITE if stage == 0 else 232)

    house(44, 76, 57, 87, "Reeve\nbuild board", 0)
    house(71, 76, 84, 87, "bank crate\nworkbench", 0)
    house(46, 104, 57, 113, "shack\ncot", 0)
    house(71, 104, 82, 113, "shack", 0)
    house(38, 82, 43, 90, "1\nstall", 1)
    house(85, 82, 92, 90, "1\nIbby", 1)
    house(38, 103, 45, 115, "2\nclinic", 2)
    house(84, 103, 92, 115, "2\ntank", 2)
    house(46, 116, 58, 123, "3 market", 3)
    house(70, 116, 82, 123, "3 store", 3)
    d.ellipse([p(62.5, 89), p(65.5, 92)], fill=BLACK)
    label(75, 90, "barrel fire", 13)
    label(64, 130, "SOUTH ROAD (start here)", 15, True)

    for n, (x, y) in enumerate(
        [(64, 56), (55, 66), (73, 66), (24, 66), (24, 104), (100, 68), (100, 112), (64, 11)], start=1
    ):
        marker(x, y, n)

    # Wild edge labels.
    label(17, 30, "THE WILDS\ntrees through\nthe old roads", 17, True)
    label(113, 30, "THE WILDS\nferal dogs\nat night", 17, True)
    label(20, 132, "WILD EDGE", 17, True)
    label(108, 132, "WILD EDGE", 17, True)

    # Legend.
    lx, ly = MARGIN * 2 + W * S - 6, TOP

    def line(text, size=16, bold=False, gap=8):
        nonlocal ly
        f = font(size, bold)
        d.multiline_text((lx, ly), text, font=f, fill=BLACK, spacing=4)
        ly = d.multiline_textbbox((lx, ly), text, font=f, spacing=4)[3] + gap

    line("MARKERS", 20, True, 12)
    for text in (
        "1  Tower gate: the only way in",
        "2  Two wrecks: first salvage (steel)",
        "3  Signpost and the welcome speaker",
        "4  Fishing: upper bank",
        "5  Fishing: lower bank, better after\n    stage 2",
        "6  Block salvage, safe side",
        "7  Block salvage, far side: richer,\n    dogs",
        "8  Stair to floor 2 (warden machine);\n    lift opens at stage 4",
    ):
        line(text)
    ly += 16
    line("BUILDINGS", 20, True, 12)
    line("Thick outline, white: there at the start.\nGrey with a number: appears at that\ntown stage.")
    ly += 16
    line("SYMMETRY", 20, True, 12)
    line("Tower, floor 1 and causeway mirror\neast to west. The wilds do not.")
    ly += 16
    line("SCALE", 20, True, 12)
    line("Tower 76 x 56 tiles. Floor 1 56 x 44.\nGate to fire about 36 tiles.")
    d.line([(lx, ly + 16), (lx + 16 * S, ly + 16)], fill=BLACK, width=4)
    d.text((lx, ly + 26), "16 tiles", font=font(15), fill=BLACK)

    img.save(OUT / "plan.png")


def skyline():
    w, h = 1200, 700
    img = Image.new("L", (w, h + 60), WHITE)
    d = ImageDraw.Draw(img)

    def panel(ox, title, restored):
        half = w // 2
        cx = ox + half // 2
        ground = 610
        d.rectangle([ox, 0, ox + half - 1, ground], fill=225)
        # Stepped, mirrored tiers: (half width, top).
        tiers = [(190, 470), (150, 360), (116, 265), (84, 180), (52, 115)]
        base = ground
        for hw, top in tiers:
            d.rectangle([cx - hw, top, cx + hw, base], fill=45)
            base = top
        for s in (-1, 1):  # twin crown spines and buttresses
            d.polygon([(cx + s * 20, 115), (cx + s * 34, 115), (cx + s * 27, 45)], fill=45)
            d.polygon([(cx + s * 190, ground), (cx + s * 250, ground), (cx + s * 190, 420)], fill=45)
        d.line([cx, 115, cx, 70], fill=45, width=6)
        d.line([cx, 180, cx, ground], fill=110, width=5)  # lift track
        d.rectangle([cx - 26, ground - 46, cx + 26, ground], fill=0)  # gate
        if restored:
            for y, hw in ((550, 165), (505, 165), (415, 128), (312, 94), (220, 62), (145, 32)):
                for x in range(cx - hw, cx + hw - 6, 18):
                    if abs(x + 4 - cx) > 8 and (x + y) % 5:
                        d.rectangle([x, y, x + 9, y + 12], fill=WHITE)
            d.ellipse([cx - 11, 48, cx + 11, 70], fill=WHITE, outline=0, width=3)
            for dx, dy in ((-60, 0), (60, 0), (-45, -30), (45, -30), (0, -40)):
                d.line([cx + dx * 0.4, 59 + dy * 0.4, cx + dx, 59 + dy], fill=0, width=3)
            d.rectangle([cx - 7, 330, cx + 7, 354], fill=WHITE, outline=0, width=2)  # lift car
        d.rectangle([ox, ground, ox + half - 1, 660], fill=150)
        # Wild treeline, then roofs in front.
        for i in range(ox, ox + half - 20, 26):
            top = 545 + (i * 7) % 30
            if abs(i + 13 - cx) > 215:
                d.polygon([(i, ground), (i + 13, top), (i + 30, ground)], fill=110)
        roofs = [(110, 40), (170, 30), (380, 34), (440, 46)]
        if restored:
            roofs += [(30, 56), (515, 50), (70, 66), (230, 28), (322, 28), (478, 70)]
        for x, height in roofs:
            x0, y0 = ox + x, 660 - height
            d.rectangle([x0, y0, x0 + 46, 660], fill=20)
            d.polygon([(x0 - 6, y0), (x0 + 23, y0 - 18), (x0 + 52, y0)], fill=20)
            if restored:
                d.rectangle([x0 + 10, y0 + 10, x0 + 20, y0 + 22], fill=WHITE)
        d.rectangle([ox, 660, ox + half - 1, h], fill=20)
        if restored:
            for x in range(ox + 30, ox + half, 90):
                d.line([x, 690, x, 660], fill=170, width=3)
                d.ellipse([x - 6, 650, x + 6, 662], fill=WHITE)
        else:
            d.ellipse([cx - 9, 664, cx + 9, 682], fill=WHITE)  # the one barrel fire
        d.text((cx, h + 30), title, font=font(24, True), fill=BLACK, anchor="mm")

    panel(0, "Stage 0: one fire, dead tower", False)
    panel(w // 2, "Stage 5: the town brought it back", True)
    d.line([w // 2, 0, w // 2, h + 60], fill=WHITE, width=10)
    img.save(OUT / "skyline.png")


if __name__ == "__main__":
    plan()
    skyline()
