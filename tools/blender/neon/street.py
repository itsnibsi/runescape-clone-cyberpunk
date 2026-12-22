"""Street kit: lamps and the things that stand on a pavement. See nk.py."""

import os
import sys

sys.path.insert(0, os.path.dirname(__file__))
import nk  # noqa: E402


def street_lamp():
    """A dead city lamp with somebody's own sodium head strapped to it."""
    m = nk.Model("street_lamp", 3)
    m.box((0, 0, 0.14), (0.52, 0.52, 0.28), "concrete", 0.05)
    m.lathe((0, 0, 0.28), [(0.17, 0), (0.17, 0.5), (0.11, 0.62), (0.085, 0.7)], "gunmetal", 8)
    m.rod((0, 0, 0.9), (0, 0, 4.9), 0.075, "gunmetal", 8, top=0.055)
    m.box((0, -0.12, 0.62), (0.22, 0.06, 0.34), "paint_yellow", 0.01)
    m.sign("sticker_volt", (0, -0.155, 0.64), width=0.15, housing=None, power=0)
    m.pipe([(0, 0, 4.85), (0, -0.25, 5.15), (0, -1.15, 5.3)], 0.045, "gunmetal")
    m.box((0, -1.3, 5.27), (0.36, 0.72, 0.13), "paint_grey", 0.03, turn=(6, 0, 0))
    m.box((0, -1.3, 5.19), (0.26, 0.56, 0.03), "glow:sodium*7", 0, turn=(6, 0, 0))
    m.cable((0.05, 0, 3.2), (0.03, -1.0, 5.28), 0.15, 0.014)
    m.box((0.1, 0, 3.1), (0.18, 0.2, 0.34), "plastic_black")
    m.box((0.16, -0.105, 3.2), (0.03, 0.01, 0.03), "pulse:green*4", 0)
    for z in (2.95, 3.25):
        m.cyl((0, 0, z), 0.085, 0.035, "galv", sides=8)
    m.box((0, 0.11, 2.2), (0.42, 0.02, 0.6), "paint_white", 0)
    m.sign("poster_missing", (0, -0.085, 1.75), width=0.3, housing=None, power=0)
    m.beam((0, -1.3, 5.18), 1.9, 5.0, "sodium", 0.05)
    m.halo((0, -1.3, 5.1), 1.5, "sodium", 0.5)
    m.pool((0, -1.3, 0), 7.5, "sodium", 0.22)
    m.light((0, -1.3, 4.7), "sodium", 2.6, 8.5)
    return m


def noodle_cart():
    """A cart that never moves: steam, stools, one very good sign."""
    m = nk.Model("noodle_cart", 5)
    m.push((0.5, 0.3, 0))
    m.box((0, 0, 0.55), (2.5, 1.0, 0.85), "corrugated_rust", 0.03)
    m.box((0, -0.12, 1.02), (2.7, 1.3, 0.07), "steel", 0.02)
    m.box((0, 0.42, 1.55), (2.4, 0.1, 1.0), "panels_dark")
    for x in (-1.2, 1.2):
        for y in (-0.55, 0.45):
            m.rod((x, y, 0.2), (x, y, 2.5), 0.035, "galv")
    m.box((0, -0.05, 2.52), (2.9, 1.8, 0.05), "corrugated_blue", 0.01, turn=(-7, 0, 0))
    m.quad((-1.45, -0.94, 2.15), (1.45, -0.94, 2.15), (1.45, -0.92, 2.42), (-1.45, -0.92, 2.42), "cloth_red", True)
    m.sign("shop_noodles", (0, -0.98, 2.68), width=2.2, power=1.6)
    for i, x in enumerate((-0.8, 0.1)):
        m.lathe((x, 0.1, 1.05), [(0.24, 0), (0.25, 0.3), (0.27, 0.31)], "steel", 12)
        m.cyl((x, 0.1, 1.33), 0.23, 0.02, "food", sides=12)
        m.halo((x, 0.1, 1.55), 0.8, "warm", 0.10)
    for x in (-0.95, -0.35, 0.3, 0.9):
        m.lathe((x, -0.5, 1.06), [(0.05, 0), (0.1, 0.08)], "paint_white", 8)
        m.cyl((x, -0.5, 1.12), 0.085, 0.01, "food", sides=8)
        m.cyl((x, -1.05, 0.55), 0.17, 0.06, "plastic_red", sides=10)
        m.rod((x, -1.05, 0), (x, -1.05, 0.53), 0.03, "steel")
        m.cyl((x, -1.05, 0.02), 0.15, 0.03, "steel", sides=10)
    for x in (-0.9, 0, 0.9):
        m.rod((x, -0.6, 2.4), (x, -0.6, 2.12), 0.01, "black")
        m.ball((x, -0.6, 2.04), 0.09, "glow:amber*5", 8, 5, 1.2)
        m.halo((x, -0.62, 2.04), 0.6, "amber", 0.35)
    m.cyl((1.05, 0.5, 0.35), 0.16, 0.6, "paint_orange", sides=10)
    m.sign("poster_volt", (-1.28, 0, 1.0), width=0.42, facing="-x", housing=None, power=0)
    m.pool((0, -1.2, 0), 5, "amber", 0.25)
    m.light((0, -0.9, 1.9), "amber", 1.6, 5.0)
    return m.pop()


def vending():
    m = nk.Model("vending", 7)
    m.box((0, 0.05, 1.0), (1.05, 0.8, 2.0), "paint_blue", 0.05)
    m.box((0, -0.36, 1.92), (1.0, 0.05, 0.22), "black")
    m.sign("shop_charge", (0, -0.4, 1.9), width=0.78, housing=None, power=1.5)
    m.box((-0.12, -0.35, 1.18), (0.66, 0.04, 1.1), "black", 0)
    for row in range(4):
        m.box((-0.12, -0.38, 0.72 + row * 0.27), (0.62, 0.03, 0.015), "glow:cyan*2", 0)
        for col in range(5):
            m.cyl((-0.36 + col * 0.12, -0.39, 0.83 + row * 0.27), 0.035, 0.14, m.rng.choice(["plastic_red", "plastic_yellow", "paint_teal", "paint_white"]), sides=6)
    m.box((0.36, -0.37, 1.35), (0.2, 0.03, 0.34), "steel")
    m.sign("screen_error", (0.36, -0.39, 1.42), width=0.17, housing=None, power=1.4)
    m.box((-0.1, -0.36, 0.36), (0.6, 0.05, 0.22), "black", 0)
    m.sign("graffiti_1", (0.53, 0.05, 0.9), width=0.6, facing="+x", housing=None, power=0)
    m.halo((0, -0.6, 1.3), 1.9, "cyan", 0.12)
    m.pool((0, -1.0, 0), 2.6, "cyan", 0.16)
    m.cable((0.45, 0.4, 0.3), (0.8, 0.5, 0.0), 0.1, 0.02)
    return m


def test_block():
    """The kit's look in one piece: every surface, a window wall, signs, a hologram."""
    m = nk.Model("test_block", 9)
    m.box((0, 3, 3), (8, 5, 6), "brick", 0.05)
    m.box((0, 0.42, 1.6), (8.2, 0.3, 3.2), "panels")
    m.window((-2.2, 0.24, 1.5), 2.6, 1.7, cells=(3, 1), lit=0.9)
    m.window((1.6, 0.24, 1.5), 1.4, 1.7, cells=(2, 2), lit=0.3)
    for x in (-3, -1, 1, 3):
        m.window((x, 0.47, 4.6), 1.2, 1.3, cells=(1, 1), lit=0.5)
    m.sign("shop_chrome", (-2.2, 0.1, 2.9), width=3.0, power=2)
    m.sign("blade_glyph_a", (3.9, -0.3, 4.2), height=3.2, power=2, back=True)
    m.sign("holo_koi", (0.5, -0.8, 5.8), width=3, holo=True, power=2)
    m.sign("ticker_news", (0, 0.2, 3.5), width=8, power=1.5)
    for i, s in enumerate(["corrugated", "tiles_teal", "wood", "rust", "paint_orange", "composite", "steel", "concrete", "tarp_blue"]):
        m.box((-4 + i, -1.2, 0.4), (0.8, 0.8, 0.8), s)
    m.fan_unit((2.6, 0.3, 3.6))
    m.junction_box((3.4, 0.25, 1.4))
    return m


if __name__ == "__main__":
    nk.run("street", {f.__name__: f for f in (street_lamp, noodle_cart, vending, test_block)})
