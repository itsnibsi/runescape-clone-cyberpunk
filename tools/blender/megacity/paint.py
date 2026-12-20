"""Tiling textures and windows, generated with numpy."""

import math
import numpy as np

from .config import S


def rnd(seed):
    return np.random.default_rng(seed)


def noise(seed, cell):
    """Tiling value noise in 0..1."""
    r = rnd(seed)
    n = S // cell
    g = r.random((n, n))
    x = np.arange(S) / cell
    i = x.astype(int) % n
    j = (i + 1) % n
    f = x - x.astype(int)
    f = f * f * (3 - 2 * f)
    top = g[np.ix_(i, i)] * (1 - f)[None, :] + g[np.ix_(i, j)] * f[None, :]
    bot = g[np.ix_(j, i)] * (1 - f)[None, :] + g[np.ix_(j, j)] * f[None, :]
    return top * (1 - f)[:, None] + bot * f[:, None]


def fbm(seed):
    return noise(seed, 64) * 0.5 + noise(seed + 1, 16) * 0.3 + noise(seed + 2, 4) * 0.2


def solid(hex_colour):
    c = np.array([int(hex_colour[i:i + 2], 16) / 255 for i in (1, 3, 5)])
    return np.ones((S, S, 3)) * c


def mix(img, hex_colour, mask):
    c = np.array([int(hex_colour[i:i + 2], 16) / 255 for i in (1, 3, 5)])
    m = np.clip(mask, 0, 1)[:, :, None]
    return img * (1 - m) + c * m


def streaks(seed, width=3):
    """Dirt running down from the top: rust and rain."""
    r = rnd(seed)
    out = np.zeros((S, S))
    for _ in range(40):
        x, y0, length = r.integers(0, S), r.integers(0, S), r.integers(20, 150)
        for k in range(length):
            y = (y0 + k) % S
            out[y, x:min(x + r.integers(1, width + 1), S)] = max(0.0, 1 - k / length) * r.uniform(0.4, 1)
    return out


def cracks(seed, count=14):
    r = rnd(seed)
    out = np.zeros((S, S))
    for _ in range(count):
        x, y = r.integers(0, S), r.integers(0, S)
        a = r.uniform(0, 6.28)
        for _ in range(r.integers(20, 90)):
            out[int(y) % S, int(x) % S] = 1
            a += r.uniform(-0.6, 0.6)
            x += math.cos(a)
            y += math.sin(a)
    return out


def tex_asphalt():
    img = solid("#2B3036") + (noise(1, 2)[:, :, None] - 0.5) * 0.12
    img = mix(img, "#1c2024", (fbm(3) - 0.55) * 3)
    img = mix(img, "#3d4249", (fbm(9) - 0.68) * 4)
    return mix(img, "#15181b", cracks(4, 22) * 0.9)


def tex_paving():
    img = solid("#6E7276") + (noise(21, 2)[:, :, None] - 0.5) * 0.08
    img = mix(img, "#50545a", (fbm(22) - 0.55) * 2.5)
    lines = np.zeros((S, S))
    step = S // 4
    lines[::step, :] = 1
    lines[1::step, :] = 1
    lines[:, ::step] = 1
    lines[:, 1::step] = 1
    img = mix(img, "#3a3e43", lines)
    return mix(img, "#2c3034", cracks(23, 10))


def tex_concrete():
    img = solid("#7b7d7c") + (noise(31, 2)[:, :, None] - 0.5) * 0.07
    img = mix(img, "#55585a", (fbm(32) - 0.5) * 2)
    img = mix(img, "#3d3f41", streaks(33) * 0.6)
    img = mix(img, "#59483D", streaks(34, 2) * 0.35)
    return mix(img, "#2e3032", cracks(35, 8) * 0.8)


def tex_panel():
    """Precast facade panels: seams every storey and bay, stains under each."""
    img = tex_concrete() * 0.93
    lines = np.zeros((S, S))
    lines[:, ::S // 2] = 1
    lines[:, 1::S // 2] = 1
    lines[::S // 2, :] = 1
    lines[1::S // 2, :] = 1
    lines[2::S // 2, :] = 0.6
    return mix(img, "#232528", lines)


def tex_corrugated(colour, seed):
    img = solid(colour)
    wave = np.sin(np.arange(S) / S * 2 * math.pi * 24)
    img = img * (1 + 0.28 * wave)[None, :, None]
    patchy = noise(seed, 128) * 0.55 + noise(seed + 1, 32) * 0.3 + noise(seed + 2, 4) * 0.15
    img = mix(img, "#59311f", np.clip((patchy - 0.62) * 3, 0, 0.75))
    img = mix(img, "#3f2a20", streaks(seed + 5, 3) * 0.35 * noise(seed + 6, 64))
    return np.clip(img, 0, 1)


def tex_steel():
    img = solid("#394047") + (noise(41, 2)[:, :, None] - 0.5) * 0.05
    img = mix(img, "#59483D", (fbm(42) - 0.58) * 3.5)
    return mix(img, "#22262a", streaks(43) * 0.4)


def tex_rust():
    img = solid("#59483D") + (noise(51, 4)[:, :, None] - 0.5) * 0.2
    img = mix(img, "#7a4527", (fbm(52) - 0.5) * 2.5)
    return mix(img, "#2c2420", (fbm(55) - 0.6) * 3)


def window(lit, seed):
    """One window: frame, mullions; a lit one shows shelves and a figure-shaped shadow, a dark one cracked glass."""
    r = rnd(seed)
    if lit:
        img = solid("#FFC98A") * (0.55 + 0.45 * np.linspace(1, 0.55, S)[:, None, None])
        for y in (int(S * 0.35), int(S * 0.62)):
            img[y:y + 6, 20:S - 20] *= 0.45
            for x in range(24, S - 30, 26):
                h = r.integers(14, 36)
                img[y - h:y, x:x + r.integers(10, 20)] *= r.uniform(0.4, 0.75)
        img[:int(S * r.uniform(0.0, 0.45)), :] *= 0.55  # a half-drawn blind
    else:
        img = solid("#151A1F") + (fbm(seed)[:, :, None] - 0.5) * 0.08
        sky = np.linspace(0.12, 0.0, S)[:, None]
        img = mix(img, "#4a5a6a", sky * np.ones((S, S)))
        if r.random() < 0.55:
            img = mix(img, "#8d9aa3", cracks(seed + 1, 3) * 0.3)
        if r.random() < 0.3:  # boarded
            for y in range(30, S - 30, 62):
                img[y:y + 44, 10:S - 10] = np.array([0.23, 0.18, 0.13]) * (0.8 + 0.4 * noise(seed + 2, 4)[y:y + 44, 10:S - 10])[:, :, None]
    for x in (0, S // 2 - 4, S - 10):
        img[:, x:x + 10] = 0.10
    for y in (0, int(S * 0.45), S - 10):
        img[y:y + 10, :] = 0.10
    return np.clip(img, 0, 1)


def tex_glass():
    """Curtain wall of a working tower: dark blue glass in a fine grid, a few bays lit cyan-white."""
    img = solid("#1b2833") + (fbm(61)[:, :, None] - 0.5) * 0.05
    r = rnd(62)
    cell = S // 8
    for i in range(8):
        for j in range(8):
            if r.random() < 0.16:
                img[i * cell:(i + 1) * cell, j * cell:(j + 1) * cell] = np.array([0.55, 0.85, 0.86]) * r.uniform(0.5, 0.95)
    for k in range(0, S, cell):
        img[k:k + 3, :] = 0.35
        img[:, k:k + 2] = 0.30
    return img


def tex_lot():
    """A cleared lot: broken slab, packed dirt and gravel. Quiet on purpose: a repeating blotch reads as wallpaper."""
    img = solid("#3f4346") + (noise(36, 2)[:, :, None] - 0.5) * 0.12
    img = mix(img, "#47413a", (noise(38, 16) * 0.55 + noise(37, 8) * 0.45 - 0.5) * 1.6)
    img = mix(img, "#46503a", (noise(40, 4) * noise(44, 32) - 0.45) * 2.5)
    return mix(img, "#202326", cracks(45, 16) * 0.55)


def tex_yellow():
    img = solid("#b58a2c") + (noise(93, 2)[:, :, None] - 0.5) * 0.2
    return mix(img, "#3a3e44", (fbm(94) - 0.5) * 2.2)


def tex_brass():
    """Anodised metal that still gets cleaned."""
    img = solid("#8d6f3c") + (noise(95, 2)[:, :, None] - 0.5) * 0.06
    return np.clip(mix(img, "#6b5330", streaks(96, 3) * 0.3), 0, 1)


def tex_car(colour, seed):
    """Paint that is looked after about as well as its owner can afford."""
    img = solid(colour) + (noise(seed, 2)[:, :, None] - 0.5) * 0.03
    return np.clip(mix(img, "#3b3430", (fbm(seed + 1) - 0.66) * 1.6), 0, 1)


def tex_shutter():
    img = solid("#58606a") * (1 + 0.22 * np.sin(np.arange(S) / S * 2 * math.pi * 14))[:, None, None]
    img = mix(img, "#59483D", (fbm(71) - 0.52) * 3)
    img = mix(img, "#2e2a2a", streaks(72, 5) * 0.5)
    return np.clip(img, 0, 1)


def tex_glyphs(colour, seed):
    """A sign in an unreadable script: blocks and strokes, never blank."""
    r = rnd(seed)
    img = solid("#14181c")
    on = np.zeros((S, S))
    for row in range(3):
        x = 14
        while x < S - 40:
            w = r.integers(22, 36)
            y = 30 + row * 76
            for _ in range(r.integers(4, 7)):
                if r.random() < 0.5:
                    yy = y + r.integers(0, 44)
                    on[yy:yy + 7, x:x + w] = 1
                else:
                    xx = x + r.integers(0, w - 5)
                    on[y:y + r.integers(20, 50), xx:xx + 7] = 1
            x += w + 12
    on[:8, :] = on[-8:, :] = on[:, :8] = on[:, -8:] = 1
    return mix(img, colour, on)


def tex_hazard():
    y, x = np.mgrid[0:S, 0:S]
    img = solid("#c99a2e")
    img = mix(img, "#1c1e20", (((x + y) // 40) % 2).astype(float))
    return mix(img, "#59483D", (fbm(81) - 0.6) * 3)


def tex_paint():
    img = solid("#b9bbb2") + (noise(91, 2)[:, :, None] - 0.5) * 0.15
    return mix(img, "#3a3e44", (fbm(92) - 0.45) * 2.2)


def tex_tarp(colour, seed):
    img = solid(colour) + (noise(seed, 16)[:, :, None] - 0.5) * 0.25
    return mix(img, "#22262a", (fbm(seed + 1) - 0.6) * 2)
