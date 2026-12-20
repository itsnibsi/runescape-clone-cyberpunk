"""The city blocks, one builder per shape, and their far-off versions."""

from .config import CAT
from .model import Model
from .parts import (
    FLOOR, GROUND_FLOOR, balcony, blade_sign, cables, drum, fire_stair, mast, on_side, pipes, screen, shaped_floors,
    skin, slab, street_level, tank,
)


def tenement(m, w, d, h):
    """Old brick walk-ups grown upwards: cornices, iron balconies, fire stairs, laundry and water tanks."""
    r, front = m.rng, -d / 2
    mid, top = h * 0.42, h * 0.7
    slab(m, "facade_brick", 0, 0, w, d, GROUND_FLOOR + 0.4, mid)
    slab(m, "facade_ochre", -w * 0.2, d * 0.05, w * 0.55, d * 0.8, mid, h)
    slab(m, "facade_brick", w * 0.27, d * 0.12, w * 0.42, d * 0.66, mid, top)
    for z in (mid, top):
        m.box((0, front - 0.3, z - 0.2), (w + 0.8, 0.9, 0.5), "paint")
    tank(m, w * 0.27, d * 0.05, top + 0.3, 2.0, 3.0)
    tank(m, -w * 0.3, d * 0.2, h + 0.3, 1.5, 2.4)
    tank(m, -w * 0.05, -d * 0.15, h + 0.3, 1.1, 1.8)
    mast(m, -w * 0.2, 0, h, 11)
    for side in (-1, 1):
        fire_stair(m, side, side * w / 2, side * d * 0.18, GROUND_FLOOR + 1.0, int((mid - 8) // FLOOR))
        on_side(m, "mural_fish" if side > 0 else "ad_moss", side, side * w / 2, -d * 0.22, mid - 9.0, 8.0, 12.0)
    screen(m, "ad_tidewell", w * 0.27, d * 0.12 - d * 0.33 - 0.7, top - 8.0, 7.5, 10.0)
    if m.far:
        return
    for f in range(1, int((mid - GROUND_FLOOR) // FLOOR)):
        z = GROUND_FLOOR + f * FLOOR + 0.1
        for x in (-w * 0.28, w * 0.2):
            balcony(m, x + r.uniform(-1, 1), front, z, r.uniform(3.0, 5.0))
            if r.random() < 0.55:
                m.rod((x - 2, front - 1.0, z + 1.4), (x + 2, front - 1.0, z + 1.4), 0.012, "black", 4)
                for k in range(5):
                    m.box((x - 1.6 + k * 0.8, front - 1.0, z + 0.95), (0.55, 0.05, r.uniform(0.6, 0.9)),
                          r.choice(["tarp_blue", "tarp_ochre", "iron_red", "paint", "iron_green"]))
    shaped_floors(m, "arch", w - 1.0, front - 0.02, GROUND_FLOOR + 0.4, 3, 7, 1.25, 2.0, 0.45)
    for key, x in (("noodle", -w / 2 + 1.0), ("baths", -w * 0.08), ("loans", w / 2 - 1.0)):
        blade_sign(m, key, x, front, r.uniform(5.0, 7.0))


def hive(m, w, d, h):
    """A capsule stack: pods plugged into two cores, some pulled out, one core taller than the other."""
    r, front = m.rng, -d / 2
    slab(m, "facade_capsule", 0, d * 0.12, w * 0.62, d * 0.62, GROUND_FLOOR + 0.4, h * 0.86)
    for x, tall in ((-w * 0.22, h), (w * 0.22, h * 0.78)):
        m.box((x, -d * 0.22, GROUND_FLOOR + (tall - GROUND_FLOOR) / 2), (3.0, 4.0, tall - GROUND_FLOOR), "panel")
        mast(m, x, -d * 0.22, tall, 7)
        m.box((x, -d * 0.22 - 2.05, tall - 8), (0.25, 0.1, 14.0), "glow_amber")
        z = GROUND_FLOOR + 1.9
        while z < tall - 4:
            for dx, dy in ((-3.4, -1.0), (3.4, -1.0), (0.0, -3.6), (-3.4, 3.2), (3.4, 3.2)):
                if r.random() < 0.55:
                    cx, cy = x + dx + r.uniform(-0.3, 0.3), -d * 0.22 + dy
                    if abs(cx) > w / 2 - 1.6:
                        continue
                    mat = r.choice(["paint", "paint", "paint", "iron_grey", "iron_red", "tarp_ochre"])
                    m.box((cx, cy, z), (3.0, 3.0, 2.6), mat)
                    m.rod((cx, cy - 1.5, z), (cx, cy - 1.6, z), 0.9, "steel", 12)
                    m.rod((cx, cy - 1.6, z), (cx, cy - 1.64, z), 0.72, r.choice(["glow_warm", "black", "black"]), 12)
            z += 3.0
    for side in (-1, 1):
        on_side(m, "ad_halcyon" if side > 0 else "mural_face", side, side * w * 0.31, d * 0.12, h * 0.55, 10.0, 14.0)
        pipes(m, [side * w * 0.45], d * 0.3, GROUND_FLOOR, h * 0.4)
    if not m.far:
        blade_sign(m, "sleep", -w / 2 + 0.8, front, 6.0, 1.5)
        blade_sign(m, "hotel", w / 2 - 0.8, front, 9.0, 1.2)
        cables(m, w, front - 0.2, 6, h * 0.4, 20)


def corporate(m, w, d, h):
    """The one that still has money: bronze glass, gold fins, clean setbacks and a logo the whole street can see."""
    front = -d / 2
    m.box((0, 0, 7.2), (w, d, 5.6), "black")
    m.box((0, front - 0.6, 9.6), (w + 0.4, 1.4, 0.35), "brass")
    skin(m, "facade_bronze", 0, 0.6, w - 2.4, d - 3.0, 10.0, h * 0.62)
    skin(m, "facade_black", 0, 1.6, w - 6.0, d - 8.0, h * 0.62, h * 0.9)
    skin(m, "facade_bronze", 0, 2.4, w - 10.0, d - 14.0, h * 0.9, h)
    for z, fw, fd, cy in ((h * 0.62, w - 2.4, d - 3.0, 0.6), (h * 0.9, w - 6.0, d - 8.0, 1.6), (h, w - 10.0, d - 14.0, 2.4)):
        m.box((0, cy, z), (fw + 0.5, fd + 0.5, 0.8), "black")
        m.box((0, cy - fd / 2 - 0.3, z - 0.55), (fw + 0.5, 0.1, 0.25), "glow_warm")
    for i in range(6):
        x = -(w - 2.4) / 2 + i * (w - 2.4) / 5
        m.box((x, front + 0.55, (10.0 + h * 0.62) / 2), (0.22, 1.4, h * 0.62 - 10.0), "brass")
    for side in (-1, 1):
        x = side * (w / 2 - 1.2)
        for k in range(7):
            m.box((x + side * 0.4, -d * 0.38 + k * d * 0.13, (10.0 + h * 0.62) / 2), (0.8, 0.22, h * 0.62 - 10.0), "brass")
        on_side(m, "ad_orrery", side, side * (w / 2 - 3.0), d * 0.05, h * 0.76, 10.0, 13.0)
        mast(m, side * 2.5, 2.4, h, 14)
    screen(m, "ad_orrery", 0, 1.6 - (d - 8.0) / 2 - 0.9, h * 0.76, 10.0, 13.4)
    if not m.far:
        m.panel("shop_screens", (0, front - 0.03, 2.2), 11.0, 3.6)
        for x in (-6.5, -2.2, 2.2, 6.5):
            m.box((x, front - 0.3, 2.0), (0.4, 0.6, 4.0), "brass")
        m.panel("board_optics", (0, front - 0.2, 6.6), 9.0, 1.7)


def stacked(m, w, d, h):
    """Burnt-out flats repaired with shipping containers, scaffold and tarpaulin: the cheapest way to live."""
    r, front = m.rng, -d / 2
    slab(m, "facade_loft", 0, d * 0.15, w * 0.8, d * 0.62, GROUND_FLOOR + 0.4, h * 0.6)
    boxes = ["iron_red", "iron_green", "iron_blue", "iron_grey", "rust"]
    z, level = GROUND_FLOOR + 0.5, 0
    while z < h - 3:
        for cx in (-w * 0.28, w * 0.2):
            if r.random() < 0.82 - level * 0.035:
                wide = r.uniform(5.5, 8.5)
                x = max(-w / 2 + wide / 2, min(w / 2 - wide / 2, cx + r.uniform(-1.6, 1.6)))
                deep = r.uniform(3.0, 5.0)
                y = front + deep / 2 + r.uniform(-0.9, 1.2)
                m.box((x, y, z + 1.35), (wide, deep, 2.6), r.choice(boxes), turn=r.uniform(-3, 3))
                m.panel(r.choice(["win_lit", "win_lit_b", "win_dark", "win_dark_b"]),
                        (x + r.uniform(-1.5, 1.5), y - deep / 2 - 0.22, z + 1.4), 1.4, 1.2)
                if r.random() < 0.4:
                    m.box((x, y - deep / 2 - 0.5, z + 2.55), (wide * 0.7, 1.0, 0.06),
                          r.choice(["tarp_blue", "tarp_ochre"]), tilt=14)
        for side in (-1, 1):
            if r.random() < 0.55:
                m.box((side * (w / 2 - 1.7), r.uniform(-d * 0.2, d * 0.35), z + 1.35), (3.4, 6.0, 2.6), r.choice(boxes))
        z += 2.8
        level += 1
    for x in (-w / 2 + 0.1, -w * 0.05, w / 2 - 0.1):
        m.rod((x, front - 1.0, GROUND_FLOOR), (x, front - 1.0, h * 0.8), 0.09, "rust", 6)
    for k in range(int(h * 0.8 // 5.6) - 1):
        zz = GROUND_FLOOR + k * 5.6
        m.rod((-w / 2, front - 1.0, zz), (-w * 0.05, front - 1.0, zz + 5.6), 0.04, "rust", 4)
        m.rod((w / 2, front - 1.0, zz), (-w * 0.05, front - 1.0, zz + 5.6), 0.04, "rust", 4)
    m.rod((-w * 0.2, 0, h * 0.6), (-w * 0.2, 0, h + 10), 0.3, "rust", 6)
    m.rod((-w * 0.45, -d * 0.1, h + 9), (w * 0.4, -d * 0.1, h + 9), 0.2, "yellow", 6)
    m.rod((w * 0.35, -d * 0.1, h + 9), (w * 0.35, -d * 0.1, h - 4), 0.03, "black", 4)
    screen(m, "ad_volt", w * 0.18, front - 1.7, h * 0.52, 6.0, 8.0)
    if not m.far:
        for key, x, zz in (("script_red", -w / 2 + 0.7, 8.0), ("script_white", w * 0.02, 13.0), ("clinic", w / 2 - 0.7, 5.5)):
            blade_sign(m, key, x, front - 0.9, zz)
        cables(m, w, front - 1.2, 5, h * 0.7, 34)
    pipes(m, [-w / 2 - 0.2], -d * 0.1, GROUND_FLOOR, h * 0.5)


def brutalist(m, w, d, h):
    """A municipal megablock: ribbed concrete, open galleries round it, a painted block number, few windows."""
    front = -d / 2
    slab(m, "facade_bunker", 0, 0, w - 1.6, d - 1.6, GROUND_FLOOR + 0.4, h)
    if not m.far:
        shaped_floors(m, "trapezoid", w - 3.0, front + 0.78, GROUND_FLOOR + 0.6, 2, 5, 2.0, 1.9, 0.4, "concrete")
    z = GROUND_FLOOR + FLOOR * 3
    while z < h - 4:
        m.box((0, 0, z), (w, d, 0.3), "concrete")
        m.box((0, -d / 2 + 0.05, z + 0.65), (w, 0.14, 1.0), "panel")
        for side in (-1, 1):
            m.box((side * (w / 2 - 0.05), 0, z + 0.65), (0.14, d, 1.0), "panel")
        m.box((0, -d / 2 + 0.75, z + 2.4), (w - 2.0, 0.08, 0.14), "glow_warm" if m.rng.random() < 0.35 else "steel")
        z += FLOOR * 3
    for x in (-w / 2 + 0.7, -w * 0.18, w * 0.18, w / 2 - 0.7):
        m.box((x, front + 0.1, (h + 8) / 2), (1.2, 1.4, h - 8 + 4), "concrete")
    for side in (-1, 1):
        for y in (-d * 0.36, d * 0.36):
            m.box((side * (w / 2 - 0.2), y, h / 2 + 3), (1.0, 3.0, h - 4), "concrete")
        on_side(m, "mural_number", side, side * (w / 2 - 0.1), 0.0, h - 11.0, 10.0, 16.0)
    m.box((0, 0, h + 2.0), (w * 0.7, d * 0.5, 4.0), "panel", top="steel")
    for x in (-w * 0.22, 0.0, w * 0.22):
        m.rod((x, -d * 0.1, h + 4), (x, -d * 0.1, h + 6.5), 2.0, "iron_grey", 12)
        m.rod((x, -d * 0.1, h + 6.5), (x, -d * 0.1, h + 6.8), 1.5, "black", 12)
    m.box((0, front - 0.5, 14.0), (10.4, 0.5, 6.0), "black")
    m.panel("mural_number", (-3.2, front - 0.77, 14.0), 3.4, 5.6)
    m.panel("ad_kestrel", (0.6, front - 0.77, 14.0), 4.0, 5.4)
    if not m.far:
        for x in (4.6, -6.5):
            blade_sign(m, "script_green", x, front, 19.0, 1.3)
        cables(m, w, front - 0.7, 5, 22, 10)


def round_hotel(m, w, d, h):
    """Two white drums out of a terraced base, ringed with light, gardens gone wild on the ledges."""
    r, front = m.rng, -d / 2
    slab(m, "facade_white", 0, 0, w, d, GROUND_FLOOR + 0.4, 14.0)
    if not m.far:
        shaped_floors(m, "round", w - 1.0, front - 0.02, GROUND_FLOOR + 0.4, 2, 6, 1.9, 1.9, 0.5, "steel")
    slab(m, "facade_ribbon", 0, d * 0.08, w - 3, d - 5, 14.0, 20.0)
    for x, y, radius, tall in ((-2.0, -d * 0.14, 7.0, h), (3.0, d * 0.22, 6.0, h * 0.78)):
        drum(m, "facade_white", x, y, radius, 20.0, tall)
        z = 27.0
        while z < tall:
            m.rod((x, y, z), (x, y, z + 0.45), radius + 0.6, "concrete", 16)
            z += FLOOR * 3
        m.rod((x, y, tall - 2.2), (x, y, tall - 1.7), radius + 0.15, "glow_cyan", 16)
        m.rod((x, y, tall), (x, y, tall + 3), radius * 0.5, "steel", 12)
        mast(m, x, y, tall + 3, 8)
    for z, inset in ((14.3, 0.6), (20.3, 2.0)):
        for _ in range(26):
            x = r.uniform(-w / 2 + 0.6, w / 2 - 0.6)
            y = front + inset + r.uniform(0, 1.0)
            for k in range(5):
                m.rod((x, y, z), (x + r.uniform(-0.6, 0.6), y - r.uniform(0, 0.8), z + r.uniform(-1.4, 1.0)), 0.05, "iron_green", 4)
    screen(m, "ad_halcyon", -2.0, -d * 0.14 - 7.9, h * 0.62, 7.5, 10.0)
    for side in (-1, 1):
        on_side(m, "ad_eye" if side > 0 else "ad_tidewell", side, side * w / 2, -d * 0.1, 9.0, 6.0, 8.0)
    screen(m, "ad_eye", w * 0.18, front - 0.8, 10.0, 6.0, 8.0)
    if not m.far:
        blade_sign(m, "hotel", -w / 2 + 1.0, front, 5.0, 1.4)
        blade_sign(m, "bar", w / 2 - 1.0, front, 5.0, 1.2)


def works(m, w, d, h):
    """A plant still making something: tanks, ducts, chimneys, catwalks and lamps, hardly a window."""
    r, front = m.rng, -d / 2
    slab(m, "facade_loft", 0, 0, w, d * 0.86, GROUND_FLOOR + 0.4, h * 0.4)
    if not m.far:
        shaped_floors(m, "arch", w - 1.0, -d * 0.43 - 0.02, GROUND_FLOOR + 0.4, 2, 4, 3.0, 2.4, 0.3, "rust")
    slab(m, "facade_grey", -w * 0.2, d * 0.1, w * 0.5, d * 0.5, h * 0.4, h * 0.62)
    x, radius, tall = w * 0.22, 4.2, h * 0.3
    m.rod((x, -d * 0.16, h * 0.4), (x, -d * 0.16, h * 0.4 + tall), radius, "rust", 16)
    m.rod((x, -d * 0.16, h * 0.4 + tall), (x, -d * 0.16, h * 0.4 + tall + 1), radius * 0.6, "steel", 16)
    for k in (0.2, 0.55, 0.9):
        m.rod((x, -d * 0.16, h * 0.4 + tall * k), (x, -d * 0.16, h * 0.4 + tall * k + 0.25), radius + 0.2, "steel", 16)
    for x, y, tall in ((-w * 0.3, d * 0.2, h + 14), (-w * 0.05, d * 0.24, h + 4)):
        m.rod((x, y, h * 0.4), (x, y, tall), 1.2, "iron_grey", 12)
        for k in range(3):
            m.rod((x, y, tall - 1.5 - k * 3), (x, y, tall - 0.6 - k * 3), 1.26, "iron_red" if k % 2 == 0 else "paint", 12)
        m.box((x, y, tall + 0.2), (0.5, 0.5, 0.4), "glow_red")
    for i in range(7):
        x = -w / 2 + 1.0 + i * (w - 2.0) / 6
        z = r.uniform(9, h * 0.38)
        mat = r.choice(["iron_grey", "rust", "yellow", "steel"])
        radius = r.uniform(0.2, 0.55)
        m.rod((x, front + 0.9, GROUND_FLOOR), (x, front + 0.9, z), radius, mat, 10)
        m.rod((x, front + 0.9, z), (max(-w / 2, min(w / 2, x + r.uniform(-5, 5))), front + 0.9, z), radius, mat, 10)
    for z in (10.0, h * 0.4 + 0.4):
        m.box((0, front + 0.3, z), (w + 0.4, 1.2, 0.12), "steel")
        m.rod((-w / 2, front - 0.3, z + 1.0), (w / 2, front - 0.3, z + 1.0), 0.04, "yellow", 5)
        for k in range(11):
            m.rod((-w / 2 + k * w / 10, front - 0.3, z), (-w / 2 + k * w / 10, front - 0.3, z + 1.0), 0.025, "yellow", 4)
        for x in (-w * 0.3, w * 0.3):
            m.box((x, front - 0.3, z - 0.3), (0.5, 0.3, 0.25), "glow_amber")
    for side in (-1, 1):
        x = side * w / 2
        m.rod((x + side * 0.8, -d * 0.35, 8.0), (x + side * 0.8, d * 0.35, 8.0), 0.7, "iron_grey", 12)
        pipes(m, [x + side * 0.4], d * 0.1 * side, GROUND_FLOOR, h * 0.4)
        on_side(m, "mural_tags" if side > 0 else "ad_volt", side, x, -d * 0.2, h * 0.27, 8.0, 10.0)
    screen(m, "ad_volt", -w * 0.2, d * 0.1 - d * 0.25 - 0.8, h * 0.51, 6.0, 8.0)


def eaves(m, w, d, h):
    """A market tower: every few floors a tiled eave and lanterns, red posts, the other script down the front."""
    front = -d / 2
    z, step, fw, fd = GROUND_FLOOR + 0.4, 0, w - 1.0, d - 1.0
    while z < h - 6:
        high = FLOOR * 3
        cy = step * 0.45
        skin(m, "facade_hive" if step % 3 else "facade_ochre", 0, cy, fw, fd, z, z + high)
        if step == 0 and not m.far:
            shaped_floors(m, "lancet", fw - 1.0, cy - fd / 2 - 0.02, z, 3, 8, 1.1, 2.2, 0.5, "iron_red")
        z += high
        m.box((0, cy, z), (fw + 0.4, fd + 0.4, 0.5), "iron_red")
        for side in (-1, 1):
            m.box((0, cy + side * (fd / 2 + 0.6), z - 0.15), (fw + 2.4, 1.6, 0.14), "iron_green", tilt=-side * 18)
            m.box((side * (fw / 2 + 0.6), cy, z - 0.15), (1.6, fd + 2.0, 0.14), "iron_green")
        for x in (-fw / 2, fw / 2):
            m.box((x, cy - fd / 2, z - high / 2), (0.35, 0.35, high), "iron_red")
        if not m.far:
            for k in range(7):
                x = -fw / 2 + 0.8 + k * (fw - 1.6) / 6
                if m.rng.random() < 0.7:
                    m.rod((x, cy - fd / 2 - 1.15, z - 1.1), (x, cy - fd / 2 - 1.15, z - 0.6), 0.24, "glow_red", 8)
        fw *= 0.94
        fd *= 0.92
        step += 1
    m.box((0, step * 0.45, z + 1.4), (fw * 0.55, fd * 0.4, 2.8), "iron_red")
    m.box((0, step * 0.45, z + 3.0), (fw * 0.75, fd * 0.55, 0.3), "iron_green")
    mast(m, 0, step * 0.45, z + 3.0, 9)
    screen(m, "ad_script", -w * 0.2, front - 0.9, h * 0.4, 6.0, 8.0)
    for side in (-1, 1):
        on_side(m, "ad_script" if side > 0 else "ad_moss", side, side * (w / 2 - 0.4), d * 0.08, h * 0.55, 8.0, 11.0)
    if not m.far:
        for key, x, zz in (("script_red", w / 2 - 0.7, 6.0), ("script_white", -w / 2 + 0.7, 7.0), ("noodle", w * 0.15, 15.0)):
            blade_sign(m, key, x, front, zz, 1.4)
        cables(m, w, front - 1.0, 5, h * 0.5, 18)


KINDS = {
    "a": (tenement, 511, ["noodle", "pawn", "shut"]),
    "b": (hive, 512, ["sleep", "cells", "noodle"]),
    "c": (corporate, 513, None),
    "d": (stacked, 514, ["repair", "shut", "moss"]),
    "e": (brutalist, 515, ["clinic", "shut", "games"]),
    "f": (round_hotel, 516, ["optics", "bar", "games"]),
    "g": (works, 517, ["cells", "repair", "shut"]),
    "h": (eaves, 518, ["moss", "noodle", "bar"]),
}


def block(name, key, far):
    """One megablock; its far copy leaves out what cannot be seen from the district."""
    w, d = CAT[name]["size"]
    build, seed, shops = KINDS[key]
    m = Model(seed, far)
    if shops is not None:
        street_level(m, w, d, shops)
    else:
        m.box((0, 0, GROUND_FLOOR / 2), (w - 0.2, d - 0.2, GROUND_FLOOR), "black", faces=("front", "back", "left", "right"))
        m.box((0, 0, GROUND_FLOOR + 0.2), (w, d, 0.4), "concrete")
    build(m, w, d, CAT[name]["h"])
    m.save(f"far_{key}" if far else name)
