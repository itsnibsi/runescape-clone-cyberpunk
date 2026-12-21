"""Elevated road, footbridges, viaduct, monorail and station."""

import math

from .config import CAT
from .model import Model


def monorail():
    """26 m of the Line's viaduct over Cistern Street: two beams on a pylon that stands on the west footway."""
    m = Model(31)
    for x in (-1.75, 1.75):
        m.box((x, 0, 19.0), (0.85, 26.0, 0.8), "concrete")
        m.box((x, 0, 19.42), (0.3, 26.0, 0.06), "steel")
    m.box((-5.7, 0, 9.4), (0.8, 1.2, 18.8), "concrete")
    m.box((-5.7, 0, 0.5), (1.1, 1.5, 1.0), "concrete")
    m.box((-5.7, -0.62, 1.7), (0.82, 0.04, 1.0), "hazard")
    m.box((-1.7, 0, 18.3), (8.8, 1.0, 0.65), "concrete")
    m.rod((-5.4, 0, 14.5), (-2.0, 0, 18.0), 0.22, "steel", 8)
    m.box((-5.27, 0, 7.0), (0.06, 0.2, 2.6), "glow_cyan")
    m.save("monorail")


def station():
    """The platform east of the beams: canopy, edge lights, a board, and the stair tower down to the footway."""
    m = Model(32)
    m.box((4.6, 0, 19.3), (2.6, 24.0, 0.35), "concrete", top="paving")
    m.box((3.38, 0, 19.5), (0.12, 24.0, 0.06), "glow_amber")
    for y in range(-11, 12, 4):
        m.rod((5.7, y, 19.4), (5.7, y, 22.8), 0.08, "steel", 6)
        m.box((4.6, y, 22.75), (0.14, 0.14, 0.1), "glow_warm")
    m.box((4.7, 0, 22.95), (2.9, 24.4, 0.16), "iron_red", top="steel")
    m.box((5.85, 0, 20.0), (0.08, 24.0, 0.9), "panel")
    for y in (-6.0, 6.0):
        m.panel("board_sleep" if y < 0 else "board_optics", (5.8, y, 21.5), 4.0, 0.8, "left")
    m.box((5.1, 12.8, 10.0), (2.0, 1.8, 20.0), "steel")
    m.box((5.1, 11.88, 1.3), (1.2, 0.05, 2.5), "win_lit_b")
    for z in range(4, 19, 3):
        m.box((5.1, 11.88, z), (1.5, 0.04, 0.5), "glow_warm")
    m.panel("board_cells", (5.1, 11.82, 3.0), 1.8, 0.36)
    m.save("station")


def highway(name, broken):
    """One 24 m span of expressway; its pier at the west end stands in the road's median."""
    m = Model(401 if broken else 400)
    r = m.rng
    m.box((-12, 0, 5.9), (1.1, 0.85, 11.8), "concrete")
    m.box((-12, -0.45, 1.2), (1.1, 0.04, 1.2), "hazard")
    m.box((-12, 0, 11.9), (1.5, 10.6, 0.9), "concrete")
    span, mid = (13.0, -5.5) if broken else (24.0, 0.0)
    m.box((mid, 0, 13.05), (span, 11.0, 0.6), "concrete", top="asphalt")
    for y in (-4.6, -1.6, 1.6, 4.6):
        m.box((mid, y, 12.4), (span, 0.5, 0.8), "steel")
    for y in (-5.4, 5.4):
        m.box((mid, y, 13.95), (span, 0.3, 1.2), "concrete")
        m.rod((mid - span / 2, y * 1.04, 12.6), (mid + span / 2, y * 1.04, 12.6), 0.2, "rust", 8)
        for x in (-8.0, 0.0, 8.0):
            if x < mid + span / 2:
                m.rod((x, y, 14.5), (x, y, 18.0), 0.09, "steel", 6)
                m.box((x, y * 0.86, 18.0), (0.25, 1.4, 0.14), "steel")
                m.box((x, y * 0.75, 17.92), (0.2, 0.5, 0.05), "glow_amber" if r.random() < 0.5 else "black")
    for x in (-6.0, 6.0):
        if x < mid + span / 2:
            m.box((x, 0, 11.95), (0.5, 1.4, 0.18), "glow_amber")
    if broken:
        for i in range(26):
            y = r.uniform(-5.3, 5.3)
            z = r.uniform(12.2, 13.2)
            m.rod((1.0, y, z), (1.0 + r.uniform(0.4, 2.4), y + r.uniform(-0.5, 0.5), z - r.uniform(0.2, 2.2)), 0.04, "rust", 4)
        m.box((2.6, 1.5, 10.6), (0.4, 4.0, 2.6), "concrete", turn=12, tilt=24)
        m.rod((1.0, 1.5, 13.0), (2.6, 1.5, 11.8), 0.05, "rust", 4)
    elif r.random() < 2:
        m.box((0, -5.82, 12.9), (6.0, 0.12, 1.4), "black")
        m.panel("board_cells", (0, -5.9, 12.9), 5.6, 1.1)
    m.save(name)


def bridge(name, seed):
    """An enclosed footbridge between two blocks, lit inside."""
    w = CAT[name]["size"][0]
    m = Model(seed)
    m.box((0, 0, 0.25), (w, 3.6, 0.5), "steel")
    m.box((0, 0, 3.35), (w, 3.8, 0.35), "iron_grey")
    for y in (-1.75, 1.75):
        for i in range(int(w // 1.9)):
            x = -w / 2 + (i + 0.5) * w / int(w // 1.9)
            m.box((x, y, 1.9), (w / int(w // 1.9) - 0.25, 0.08, 2.4), "iron_grey" if i % 4 == seed % 4 else "black")
            if i % 4 != seed % 4:
                m.box((x, y * 1.04, 2.15), (w / int(w // 1.9) - 0.7, 0.03, 1.2), "glow_warm" if m.rng.random() < 0.6 else "black")
        m.rod((-w / 2, y, 0.1), (w / 2, y, 0.1), 0.18, "rust", 8)
        for k in range(int(w // 4)):
            x = -w / 2 + k * 4
            m.rod((x, y * 1.08, 0.3), (x + 4, y * 1.08, 3.3), 0.07, "rust", 5)
    for _ in range(9):
        x = m.rng.uniform(-w / 2, w / 2)
        m.rod((x, m.rng.uniform(-1.6, 1.6), 0.0), (x + m.rng.uniform(-1.5, 1.5), m.rng.uniform(-1.6, 1.6), -m.rng.uniform(0.6, 3.0)), 0.03, "black", 4)
    m.save(name)


def viaduct(fallen):
    name = "viaduct_fallen" if fallen else "viaduct"
    w, length = CAT["viaduct"]["size"]
    deck_top = CAT["viaduct"]["h"]
    m = Model(95 if fallen else 94)

    def pier(y):
        for x in (-w / 2 + 0.55, w / 2 - 0.55):
            m.box((x, y, (deck_top - 1.6) / 2), (0.9, 1.4, deck_top - 1.6), "concrete")
            m.box((x, y, 0.25), (1.2, 1.8, 0.5), "concrete")
            m.box((x, y - 0.71, 1.1), (0.92, 0.04, 1.1), "hazard")
        m.box((0, y, deck_top - 1.3), (w, 1.5, 0.6), "concrete")

    def deck(y, span, z, tilt=0.0):
        m.box((0, y, z - 0.45), (w + 0.8, span, 0.5), "concrete", tilt=tilt, top="asphalt")
        for x in (-w / 2, -w / 6, w / 6, w / 2):
            m.box((x, y, z - 0.9), (0.45, span, 0.5), "steel", tilt=tilt)
        for x in (-w / 2 - 0.3, w / 2 + 0.3):
            m.box((x, y, z + 0.2), (0.3, span, 0.85), "concrete", tilt=tilt)

    pier(-length / 2 + 0.8)
    if fallen:
        # the span has dropped at the far end: it hangs from the near pier down to the ground
        angle = math.degrees(math.asin(min((deck_top - 1.0) / (length - 3), 0.9)))
        mid_y, mid_z = 0.3, deck_top / 2 + 0.3
        deck(mid_y, length - 2.5, mid_z, -angle)
        for i in range(24):
            x, y = m.rng.uniform(-w / 2, w / 2), m.rng.uniform(length / 2 - 6, length / 2)
            s = m.rng.uniform(0.3, 1.5)
            m.box((x, y, s * 0.3), (s, s * 0.8, s * 0.6), "concrete", turn=m.rng.uniform(0, 180), tilt=m.rng.uniform(-20, 20))
        for i in range(16):
            x = m.rng.uniform(-w / 2, w / 2)
            m.rod((x, length / 2 - 3, 0.3), (x + m.rng.uniform(-1, 1), length / 2 - m.rng.uniform(0, 2), 1.8), 0.035, "rust", 4)
    else:
        pier(length / 2 - 0.8)
        deck(0, length, deck_top)
        for y in (-6.0, 4.0):
            m.rod((w / 2 + 0.55, y, deck_top), (w / 2 + 0.55, y, deck_top + 3.0), 0.08, "rust", 6)
        # underside conduit and a few work lamps over the market
        m.rod((-w / 2 + 1.4, -length / 2, deck_top - 1.2), (-w / 2 + 1.4, length / 2, deck_top - 1.2), 0.1, "black", 6)
        for y in (-6.0, 1.0, 7.0):
            m.rod((-2.5, y, deck_top - 1.2), (-2.5, y, deck_top - 3.2), 0.02, "black", 4)
            m.box((-2.5, y, deck_top - 3.35), (0.42, 0.42, 0.22), "steel")
            m.box((-2.5, y, deck_top - 3.5), (0.3, 0.3, 0.08), "glow_amber")
    m.save(name)


def gate(name, width, depth, high, mouths, deck):
    """Where a road leaves the district: an Authority tunnel house over the carriageway, its front facing -Y. `width`
    is across the road; with two mouths a pier stands between them. `deck` is the height the expressway enters at."""
    m = Model(71)
    pier = 1.0
    mouth = (width - pier * (mouths + 1)) / mouths
    top = 4.6
    for i in range(mouths + 1):
        x = -width / 2 + pier / 2 + i * (mouth + pier)
        m.box((x, 0, top / 2), (pier, depth, top), "concrete")
        m.box((x, -depth / 2 - 0.02, 0.9), (pier - 0.1, 0.04, 1.8), "hazard")
    for i in range(mouths):
        x = -width / 2 + pier + mouth / 2 + i * (mouth + pier)
        m.panel("black", (x, depth / 2 - 0.6, top / 2), mouth, top)  # the dark down the tunnel
        m.box((x, -depth / 2 + 0.1, top - 0.18), (mouth, 0.12, 0.2), "glow_amber")
        for y in (-depth / 4, depth / 6):
            m.box((x, y, top - 0.06), (0.25, 1.4, 0.08), "glow_warm")
    lintel_top = deck - 0.6 if deck else high - 0.6
    m.box((0, 0, (top + lintel_top) / 2), (width, depth, lintel_top - top), "panel")
    m.panel("board_gate", (0, -depth / 2 - 0.06, top + 1.1), min(width - 1.0, 7.5), 1.5)
    if deck:  # the upper road's own mouth
        for x in (-width / 2 + pier / 2, width / 2 - pier / 2):
            m.box((x, 0, (lintel_top + deck + 4.4) / 2), (pier, depth, deck + 4.4 - lintel_top), "concrete")
        m.panel("black", (0, depth / 2 - 0.6, deck + 2.2), width - 2 * pier, 4.4)
        m.box((0, 0, (deck + 4.4 + high) / 2), (width, depth, high - deck - 4.4), "panel", top="steel")
        m.box((0, -depth / 2 + 0.1, deck + 4.2), (width - 2 * pier, 0.12, 0.2), "glow_amber")
    m.box((0, 0, high + 0.2), (width + 0.4, depth + 0.4, 0.4), "concrete")
    for x in (-width / 2 + 0.6, width / 2 - 0.6):
        m.box((x, -depth / 2 + 0.3, high + 0.55), (0.2, 0.2, 0.3), "glow_red")
    m.save(name)
