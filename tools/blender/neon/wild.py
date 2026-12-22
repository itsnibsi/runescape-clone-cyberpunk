"""Wild kit: what grows over the old world, and the countryside between the settlements. See nk.py.

Plants are drawn by the thousand, so they are cheap: faceted leaf clumps with dark undersides and pale tops, grass of single
triangles. They are not built with `surface("#rrggbb")`, which makes paint (paint grows rust patches in the shader); `tri`
below files every leaf, stone and stalk as matte or cloth, with its own colour.
"""

import math
import os
import sys

from mathutils import Vector

sys.path.insert(0, os.path.dirname(__file__))
import nk  # noqa: E402

TAU = math.tau

# Night foliage: (top, side, underside). Dusty, never cartoon green.
PINE = ("#66775C", "#46584A", "#26332F")
LEAF = ("#86905F", "#5C6947", "#313B2D")
LEAF2 = ("#948B5A", "#6B6942", "#3A3A2A")   # turning
OLD = ("#76855A", "#4E5D42", "#2A342A")
BIRCH = ("#A2A468", "#777C4C", "#434A33")
WILLOW = ("#98A072", "#6E7752", "#3E4634")
BUSH = ("#788562", "#525F46", "#2D372C")
DRY = ("#A08C5E", "#766748", "#443C2E")
STONE = ("#8A8D8A", "#6A6E70", "#484D52")
MOSSY = ("#6F7F4E", "#6A6E70", "#454B4C")
CONCRETE = ("#8C8E8C", "#6E7276", "#4A4F55")
BARK = ["#57463A", "#4C3E34", "#635042"]
BARK_PINE = ["#5C4438", "#50392F"]
BARK_DEAD = ["#8B847A", "#7A746C", "#99928A"]
BARK_SILVER = ["#C4C3B6", "#B2B2A8", "#D0CEC0"]


# -- helpers ---------------------------------------------------------------------------------------------------------
def tri(m, pts, colour, cls=nk.CLOTH, shade=1.0, cols=None):
    """One flat face of any hex colour, matte or cloth; `cols` gives a colour a corner (for blades, dark at the foot)."""
    k = shade * m.rng.uniform(0.93, 1.07) * getattr(m, "lift", 1.0)
    lin = [min(c * k, 1.0) for c in nk.linear(colour)] if cols is None else [1, 1, 1]
    part = m._part("nk_main")
    start = len(part["c"])
    m.face(pts, lin, ((cls + 0.5) / 16, m.rng.random()), False)
    if cols is not None:
        for i, h in enumerate(cols):
            c = nk.linear(h)
            part["c"][start + i] = (min(c[0] * k, 1), min(c[1] * k, 1), min(c[2] * k, 1), 1.0)


def two(m, pts, colour, cls=nk.CLOTH, cols=None):
    """Seen from both sides."""
    tri(m, pts, colour, cls, cols=cols)
    tri(m, pts[::-1], colour, cls, 0.85, cols=cols[::-1] if cols else None)


def pick(pal, nz):
    return pal[0] if nz > 0.45 else (pal[2] if nz < -0.2 else pal[1])


_P = (1 + 5 ** 0.5) / 2
ICO_V = [Vector(v).normalized() for v in [(-1, _P, 0), (1, _P, 0), (-1, -_P, 0), (1, -_P, 0), (0, -1, _P), (0, 1, _P),
                                          (0, -1, -_P), (0, 1, -_P), (_P, 0, -1), (_P, 0, 1), (-_P, 0, -1), (-_P, 0, 1)]]
ICO_F = [(0, 11, 5), (0, 5, 1), (0, 1, 7), (0, 7, 10), (0, 10, 11), (1, 5, 9), (5, 11, 4), (11, 10, 2), (10, 7, 6),
         (7, 1, 8), (3, 9, 4), (3, 4, 2), (3, 2, 6), (3, 6, 8), (3, 8, 9), (4, 9, 5), (2, 4, 11), (6, 2, 10), (8, 6, 7), (9, 8, 1)]


def _sub(verts, faces):
    verts, mids, out = list(verts), {}, []

    def mid(a, b):
        key = (min(a, b), max(a, b))
        if key not in mids:
            mids[key] = len(verts)
            verts.append((verts[a] + verts[b]).normalized())
        return mids[key]
    for a, b, c in faces:
        ab, bc, ca = mid(a, b), mid(b, c), mid(c, a)
        out += [(a, ab, ca), (b, bc, ab), (c, ca, bc), (ab, bc, ca)]
    return verts, out


ICO2 = _sub(ICO_V, ICO_F)


def blob(m, centre, radii, pal, jitter=0.28, fine=False, floor=None, cls=nk.CLOTH, turn=0.0):
    """A faceted clump: an icosahedron knocked out of shape, pale on top and dark beneath. `floor` flattens what would go
    below it (rocks, mounds)."""
    verts, faces = ICO2 if fine else (ICO_V, ICO_F)
    c = Vector(centre)
    a = turn or m.rng.uniform(0, TAU)
    ca, sa = math.cos(a), math.sin(a)
    pts = []
    for v in verts:
        k = 1 + m.rng.uniform(-jitter, jitter)
        x, y = v.x * ca - v.y * sa, v.x * sa + v.y * ca
        p = c + Vector((x * radii[0] * k, y * radii[1] * k, v.z * radii[2] * k))
        if floor is not None:
            p.z = max(p.z, floor)
        pts.append(p)
    for f in faces:
        a_, b_, d_ = (pts[i] for i in f)
        n = (b_ - a_).cross(d_ - a_)
        if n.length < 1e-7:
            continue
        tri(m, [a_, b_, d_], pick(pal, n.normalized().z), cls)


def fringe(m, centre, radii, pal, count=10, size=0.3, low=-0.7):
    """Loose leaves round a clump, so its outline is ragged."""
    c = Vector(centre)
    for _ in range(count):
        d = Vector((m.rng.uniform(-1, 1), m.rng.uniform(-1, 1), m.rng.uniform(low, 0.8))).normalized()
        p = c + Vector((d.x * radii[0], d.y * radii[1], d.z * radii[2])) * 0.92
        side = d.orthogonal().normalized() * size * 0.5
        tip = p + d * size * m.rng.uniform(0.7, 1.4) - Vector((0, 0, size * 0.25))
        two(m, [p - side, p + side, tip], pick(pal, d.z + 0.15))


def clump(m, centre, r, pal, flat=0.68, leaves=9, fine=False):
    radii = (r, r * m.rng.uniform(0.8, 1.05), r * flat)
    blob(m, centre, radii, pal, 0.42, fine)
    fringe(m, centre, radii, pal, leaves + 5, r * 0.46)


def limb(m, pts, r0, r1, colours, sides=5, cls=None):
    """A trunk or branch through `pts`, thinning from r0 to r1."""
    cls = cls if cls is not None else (nk.MATTE if colours is BARK_DEAD else nk.WOOD)
    pts = [Vector(p) for p in pts]
    n = len(pts) - 1
    rings = []
    for i, p in enumerate(pts):
        along = (pts[min(i + 1, n)] - pts[max(i - 1, 0)]).normalized()
        side = along.cross(Vector((0, 1, 0)) if abs(along.y) < 0.9 else Vector((1, 0, 0))).normalized()
        up = along.cross(side)
        r = r0 + (r1 - r0) * i / n
        rings.append([p + (side * math.cos(k * TAU / sides) + up * math.sin(k * TAU / sides)) * r for k in range(sides)])
    colour = m.rng.choice(colours)
    for low, high in zip(rings, rings[1:]):
        for k in range(sides):
            j = (k + 1) % sides
            tri(m, [low[k], low[j], high[j], high[k]], colour, cls, 1.0 if k % 2 else 0.85)


def blade(m, base, tip, width, foot, top):
    b, t = Vector(base), Vector(tip)
    d = t - b
    side = d.cross(Vector((0, 0, 1)))
    if side.length < 1e-4:
        side = Vector((1, 0, 0))
    side = side.normalized() * width / 2
    two(m, [b - side, b + side, t], foot, cols=[foot, foot, top])


def tuft(m, x, y, count, height, spread, foot, top, width=0.07, lean=(0, 0), z=0.0):
    width *= 1.45
    for i in range(count):
        a = i * TAU / count + m.rng.uniform(-0.5, 0.5)
        r = m.rng.uniform(0.02, 0.09)
        h = height * m.rng.uniform(0.55, 1.15)
        o = spread * m.rng.uniform(0.3, 1.0)
        base = (x + math.cos(a) * r, y + math.sin(a) * r, z)
        blade(m, base, (base[0] + math.cos(a) * o + lean[0], base[1] + math.sin(a) * o + lean[1], z + h), width, foot, top)


def flat(m, x0, y0, x1, y1, z, colour, cls=nk.MATTE):
    tri(m, [(x0, y0, z), (x1, y0, z), (x1, y1, z), (x0, y1, z)], colour, cls)


class Wild(nk.Model):
    """As `nk.Model`, but a hex colour is clean faded plastic: nk files it as paint, which the shader eats with rust."""

    def surface(self, spec):
        if spec.startswith("#"):
            return nk.linear(spec), ((nk.PLASTIC + 0.5) / 16, self.rng.random()), False
        return super().surface(spec)


LOW = ("grass", "fern", "bush", "bramble", "weeds", "flowers", "ivy")  # small things that sink into a night ground


def model(name, seed, soft=False, grime=0.35, ao=True):
    m = Wild(name, seed, grime=0.0 if soft else grime, ao=False if soft else ao)
    if name.startswith(LOW):
        m.lift = 1.22
    return m


def gem(m, p, r, spec, squash=1.3):
    """A small lamp or spore as eight triangles."""
    m.lathe(p, [(0.0, -r * squash), (r, 0.0), (0.0, r * squash)], spec, 4)


# -- conifers ---------------------------------------------------------------------------------------------------------
def skirt(m, z, radius, pal, n=8, droop=0.35, gap=0.0, bare=None, at=(0, 0)):
    """One ragged tier of a pine: a star of drooping boughs round the trunk. `bare` is (angle, half width) left empty."""
    a0 = m.rng.uniform(0, TAU)
    top = Vector((at[0], at[1], z + radius * 0.42))
    under = Vector((at[0], at[1], z - 0.05))
    ring = []
    for i in range(n * 2):
        a = a0 + i * TAU / (n * 2) + m.rng.uniform(-0.12, 0.12)
        r = radius * (m.rng.uniform(0.8, 1.2) if i % 2 == 0 else m.rng.uniform(0.38, 0.55))
        dz = -radius * droop * (1.0 if i % 2 == 0 else 0.3) + m.rng.uniform(-0.08, 0.08)
        lost = gap and i % 2 == 0 and m.rng.random() < gap
        if bare and abs((a - bare[0] + math.pi) % TAU - math.pi) < bare[1]:
            r, dz, lost = 0.12, 0.0, False
        if lost:
            r *= 0.35
        ring.append(Vector((at[0] + r * math.cos(a), at[1] + r * math.sin(a), z + dz)))
    for i in range(n * 2):
        a, b = ring[i], ring[(i + 1) % (n * 2)]
        tri(m, [top, a, b], pal[0] if (i // 2) % 3 == 0 else pal[1])
        tri(m, [under, b, a], pal[2])


def pine(name, seed, height, base, tiers, bare=None, gap=0.15, lean=0.15, pal=PINE):
    m = model(name, seed)
    lx = lean
    limb(m, [(0, 0, 0), (lx * 0.3, 0, height * 0.45), (lx, 0, height * 0.97)], height * 0.035, 0.025, BARK_PINE, 6)
    for i in range(tiers):
        t = i / (tiers - 1)
        z = height * 0.27 + (height * 0.66) * t + m.rng.uniform(-0.12, 0.12)
        r = base * (1 - t * 0.66) * m.rng.uniform(0.85, 1.12)
        skirt(m, z, r, pal, 7 if t < 0.6 else 5, gap=gap, bare=bare if 0.05 < t < 0.8 else None,
              at=(lx * t * t + m.rng.uniform(-0.08, 0.08), m.rng.uniform(-0.08, 0.08)))
    blade(m, (lx, 0, height * 0.93), (lx * 1.15, 0, height * 1.04), 0.4, pal[1], pal[0])
    if bare:
        for k in range(4):
            z = height * (0.32 + 0.13 * k)
            a = bare[0] + m.rng.uniform(-0.5, 0.5)
            d = base * (0.75 - 0.12 * k)
            limb(m, [(0, 0, z), (math.cos(a) * d, math.sin(a) * d, z - 0.1)], 0.045, 0.008, BARK_DEAD, 4)
    for a in (0.4, 2.5, 4.4):
        limb(m, [(0, 0, 0.3), (math.cos(a) * 0.38, math.sin(a) * 0.38, 0.0)], 0.1, 0.03, BARK_PINE, 4)
    return m


def pine_a():
    return pine("pine_a", 11, 7.6, 1.65, 8, gap=0.22, lean=0.3)


def pine_b():
    return pine("pine_b", 23, 8.4, 1.55, 9, bare=(-0.3, 1.2), gap=0.3, lean=-0.35)


def pine_small():
    return pine("pine_small", 5, 3.4, 1.1, 6, gap=0.1, lean=0.1, pal=("#76855E", "#526248", "#2E3A30"))


def pine_dead():
    m = model("pine_dead", 31)
    limb(m, [(0, 0, 0), (0.05, 0, 2.6), (-0.1, 0.05, 4.8), (0.12, 0, 6.1)], 0.24, 0.05, BARK_DEAD, 6)
    for k in range(17):
        z = 1.4 + k * 0.27 + m.rng.uniform(-0.1, 0.1)
        a = k * 2.4 + m.rng.uniform(-0.3, 0.3)
        d = (1.6 - k * 0.065) * m.rng.uniform(0.6, 1.15)
        mid = (math.cos(a) * d * 0.55, math.sin(a) * d * 0.55, z - 0.12)
        limb(m, [(0, 0, z), mid, (math.cos(a) * d, math.sin(a) * d, z - 0.15 + m.rng.uniform(-0.1, 0.3))], 0.085, 0.015, BARK_DEAD, 3)
    for z, r in ((3.0, 0.8), (4.2, 0.55)):
        skirt(m, z, r, DRY, 5, gap=0.5, bare=(2.0, 1.8))
    tri(m, [(0.02, 0, 6.05), (0.22, 0, 6.1), (0.14, 0.02, 6.6)], "#B0A690")
    return m


# -- broadleaves ------------------------------------------------------------------------------------------------------
def crown(m, trunk_top, clumps, pal, bark, r_branch=0.11):
    for (x, y, z, r) in clumps:
        mid = ((trunk_top[0] + x) / 2, (trunk_top[1] + y) / 2, (trunk_top[2] + z) / 2 - 0.1)
        limb(m, [trunk_top, mid, (x, y, z - r * 0.2)], r_branch, 0.03, bark, 4)
        clump(m, (x, y, z), r, pal)


def roots(m, r, count, colours):
    for k in range(count):
        a = k * TAU / count + m.rng.uniform(-0.4, 0.4)
        limb(m, [(0, 0, r * 2.2), (math.cos(a) * r * 2.6, math.sin(a) * r * 2.6, 0.0)], r * 0.55, 0.03, colours, 4)


def broadleaf_a():
    m = model("broadleaf_a", 41)
    limb(m, [(0, 0, 0), (0.1, 0, 1.3), (-0.05, 0.05, 2.5)], 0.25, 0.16, BARK, 7)
    roots(m, 0.16, 4, BARK)
    crown(m, (-0.05, 0.05, 2.4), [(-1.05, -0.2, 3.5, 1.05), (0.85, 0.3, 4.0, 1.15), (-0.15, 0.5, 4.8, 1.0),
                                  (0.35, -0.8, 3.3, 0.7), (-0.7, 0.6, 3.9, 0.65)], LEAF, BARK)
    return m


def broadleaf_b():
    m = model("broadleaf_b", 47)
    limb(m, [(0, 0, 0), (-0.2, 0, 1.0), (0.25, 0, 2.1), (0.2, 0, 3.0)], 0.22, 0.1, BARK, 7)
    roots(m, 0.15, 3, BARK)
    crown(m, (0.2, 0, 2.4), [(1.25, 0.0, 3.6, 0.95), (1.7, -0.3, 3.0, 0.62), (0.35, 0.3, 4.4, 1.05),
                             (-0.75, -0.2, 3.9, 0.7)], LEAF2, BARK)
    limb(m, [(-0.05, 0, 1.6), (-1.0, -0.1, 2.3), (-1.4, -0.1, 3.0)], 0.08, 0.015, BARK_DEAD, 4)
    limb(m, [(-1.0, -0.1, 2.3), (-1.55, 0, 2.4)], 0.04, 0.01, BARK_DEAD, 3)
    return m


def tyre(m, centre, r, tube, colour="#24272A"):
    """A hanging tyre, facing front."""
    c = Vector(centre)
    n = 10
    ring = lambda rr, dy: [c + Vector((math.cos(k * TAU / n) * rr, dy, math.sin(k * TAU / n) * rr)) for k in range(n)]
    of, inf, ob, inb = ring(r, -tube), ring(r - tube * 1.8, -tube), ring(r, tube), ring(r - tube * 1.8, tube)
    for k in range(n):
        j = (k + 1) % n
        tri(m, [inf[k], of[k], of[j], inf[j]], colour, nk.MATTE, 1.25)
        tri(m, [inb[j], ob[j], ob[k], inb[k]], colour, nk.MATTE)
        tri(m, [of[k], ob[k], ob[j], of[j]], colour, nk.MATTE, 1.6)
        tri(m, [inf[j], inb[j], inb[k], inf[k]], colour, nk.MATTE, 0.8)


def broadleaf_old():
    m = model("broadleaf_old", 53)
    m.push((0.5, 0.5, 0))
    limb(m, [(0, 0, 0), (0.05, 0, 0.9), (-0.1, 0.05, 2.0), (0.0, 0, 3.1)], 0.62, 0.38, BARK, 9)
    roots(m, 0.34, 6, BARK)
    top = (0, 0, 2.9)
    crown(m, top, [(-2.0, -0.1, 4.6, 1.3), (1.9, 0.4, 4.9, 1.4), (0.1, 1.0, 6.4, 1.5), (-0.9, -0.6, 5.9, 1.1),
                   (1.0, -0.9, 5.7, 1.0), (-0.3, 0.3, 7.4, 0.95), (1.2, 0.9, 6.6, 0.9)], OLD, BARK, 0.26)
    # The long low bough the swing hangs from.
    limb(m, [(0.1, -0.1, 2.3), (1.1, -0.55, 3.0), (2.3, -0.75, 3.25)], 0.2, 0.07, BARK, 6)
    clump(m, (2.55, -0.7, 3.55), 0.65, OLD)
    for x in (1.55, 1.85):
        m.rod((x, -0.66, 3.05), (1.7, -0.66, 1.1), 0.016, "cloth_cream", 4)
    tyre(m, (1.7, -0.66, 0.78), 0.4, 0.09)
    # A cable the tree has swallowed, still ending in an insulator and a dead junction box.
    m.cable((-2.9, -0.5, 4.3), (-0.45, -0.45, 2.1), 0.5, 0.035)
    m.pipe([(-0.45, -0.45, 2.1), (0.05, -0.58, 1.75), (0.5, -0.38, 1.45), (0.55, 0.1, 1.1)], 0.035, "rubber", 5, False)
    m.box((-0.35, -0.62, 1.2), (0.3, 0.14, 0.4), "paint_grey", 0.02, turn=(0, 14, 0))
    m.box((-0.31, -0.7, 1.32), (0.04, 0.02, 0.04), "pulse:amber*3", 0)
    m.cyl((-2.9, -0.5, 4.3), 0.09, 0.14, "paint_white", sides=6)
    for k in range(7):
        tuft(m, math.cos(k * 1.1) * 0.95, math.sin(k * 1.1) * 0.95, 4, 0.35, 0.18, "#333D2C", "#7E875A")
    return m.pop()


def dead_a():
    m = model("dead_a", 61)
    limb(m, [(0, 0, 0), (0.12, 0, 1.1), (-0.05, 0, 2.2)], 0.27, 0.16, BARK_DEAD, 7)
    roots(m, 0.17, 4, BARK_DEAD)
    for chain, r in (([(-0.05, 0, 2.1), (-0.8, 0, 3.0), (-1.5, -0.1, 3.3), (-1.75, -0.15, 3.9)], 0.13),
                     ([(-0.05, 0, 2.2), (0.3, 0.1, 3.3), (0.1, 0.15, 4.2), (0.45, 0.1, 5.0)], 0.13),
                     ([(0.08, 0, 1.6), (0.9, -0.1, 2.3), (1.45, -0.2, 2.35), (1.75, -0.2, 2.8)], 0.11),
                     ([(-0.8, 0, 3.0), (-0.85, 0.3, 3.8), (-1.2, 0.4, 4.3)], 0.07),
                     ([(0.3, 0.1, 3.3), (1.0, 0.2, 3.9), (1.1, 0.25, 4.6)], 0.07),
                     ([(0.1, 0.15, 4.2), (-0.35, 0.0, 4.75), (-0.3, 0, 5.2)], 0.05),
                     ([(1.45, -0.2, 2.35), (1.95, -0.3, 2.15)], 0.04),
                     ([(-1.5, -0.1, 3.3), (-2.0, -0.2, 3.15)], 0.04)):
        limb(m, chain, r, 0.008, BARK_DEAD, 4)
    m.cable((-1.45, -0.1, 3.3), (1.4, -0.2, 2.36), 0.9, 0.012)
    return m


def dead_b():
    m = model("dead_b", 67)
    limb(m, [(0, 0, 0), (-0.25, 0, 0.8), (-0.15, 0, 1.6), (0.3, 0, 2.3)], 0.34, 0.2, BARK_DEAD, 7)
    roots(m, 0.19, 5, BARK_DEAD)
    # Three claws bent the same way by the wind.
    for chain in ([(0.3, 0, 2.3), (0.9, 0, 3.1), (1.7, 0, 3.35), (2.1, 0, 2.95)],
                  [(0.3, 0, 2.3), (0.3, 0.3, 3.5), (0.85, 0.4, 4.3), (1.55, 0.4, 4.35), (1.8, 0.4, 3.95)],
                  [(-0.15, 0, 1.6), (-0.85, -0.2, 2.6), (-0.65, -0.3, 3.55), (0.05, -0.35, 3.9), (0.4, -0.35, 3.6)]):
        limb(m, chain, 0.17, 0.01, BARK_DEAD, 5)
        for p in chain[1:-1]:
            q = Vector(p)
            limb(m, [q, q + Vector((m.rng.uniform(0.0, 0.5), m.rng.uniform(-0.3, 0.3), m.rng.uniform(0.3, 0.7)))], 0.045, 0.005,
                 BARK_DEAD, 3)
    m.box((-0.15, -0.3, 1.1), (0.24, 0.05, 0.55), "black", 0, turn=(0, -8, 0))
    return m


def birch():
    m = model("birch", 71, grime=0.15)
    for (x, y, h, lx, r) in ((-0.1, 0.0, 5.6, -0.5, 0.13), (0.18, 0.12, 4.5, 0.65, 0.1)):
        pts = [(x, y, 0), (x + lx * 0.2, y, h * 0.35), (x + lx * 0.6, y, h * 0.7), (x + lx, y, h)]
        limb(m, pts, r, 0.025, BARK_SILVER, 6, nk.MATTE)
        for i in range(8):
            t = 0.08 + i * 0.09
            z = h * t
            px = x + lx * (0.2 * t / 0.35 if t < 0.35 else 0.2 + (t - 0.35) / 0.35 * 0.4)
            rr = r - (r - 0.025) * t + 0.006
            a = m.rng.uniform(-2.6, -0.5)
            tri(m, [(px + rr * math.cos(a - 0.6), y + rr * math.sin(a - 0.6), z), (px + rr * math.cos(a + 0.6), y + rr * math.sin(a + 0.6), z),
                    (px + rr * math.cos(a), y + rr * math.sin(a), z + 0.09)], "#2B2A28", nk.MATTE)
    for (x, y, z, r) in ((-0.85, 0, 4.0, 0.68), (-0.35, 0.3, 4.9, 0.75), (-0.6, -0.1, 5.7, 0.65), (0.7, 0, 3.6, 0.6),
                         (0.9, 0.2, 4.5, 0.68), (0.2, -0.3, 4.3, 0.55)):
        limb(m, [(x * 0.3, y * 0.3, z - 0.7), (x, y, z - 0.1)], 0.035, 0.01, BARK_SILVER, 3)
        clump(m, (x, y, z), r, BIRCH, 0.8, 8)
    return m


def poplar():
    m = model("poplar", 79)
    limb(m, [(0, 0, 0), (0, 0, 2.0), (0.3, 0, 6.8)], 0.2, 0.04, BARK, 6)
    for i, (z, r) in enumerate(((1.9, 0.55), (2.8, 0.75), (3.8, 0.72), (4.8, 0.66), (5.8, 0.52), (6.7, 0.36), (7.4, 0.22))):
        x = 0.3 * max(z - 2, 0) / 4.8 + (0.09 if i % 2 else -0.09)
        blob(m, (x, m.rng.uniform(-0.1, 0.1), z), (r * 0.95, r * 0.85, r * 1.5), LEAF, 0.3)
        fringe(m, (x, 0, z), (r, r, r), LEAF, 7, 0.35)
    for a, z in ((0.3, 1.5), (3.4, 1.9)):
        limb(m, [(0, 0, z - 0.4), (math.cos(a) * 0.55, math.sin(a) * 0.3, z + 0.3)], 0.05, 0.01, BARK, 3)
    return m


def strands(m, centre, r, low, count, pal):
    """Hanging withies round a clump."""
    cx, cy, cz = centre
    for i in range(count):
        a = i * TAU / count + m.rng.uniform(-0.2, 0.2)
        rr = r * m.rng.uniform(0.75, 1.05)
        x, y = cx + math.cos(a) * rr, cy + math.sin(a) * rr
        x2, y2 = cx + math.cos(a) * rr * 1.14, cy + math.sin(a) * rr * 1.14
        z0 = cz + m.rng.uniform(-0.1, 0.3)
        z1 = low + m.rng.uniform(0.0, 0.9)
        mid = (z0 + z1) / 2
        side = Vector((-math.sin(a), math.cos(a), 0)) * 0.11
        p, q, t = Vector((x, y, z0)), Vector((x2, y2, mid)), Vector((x2, y2, z1))
        col = pal[0] if i % 3 == 0 else pal[1]
        two(m, [p - side * 0.4, q - side, q + side, p + side * 0.4], col)
        two(m, [q - side, t, q + side], col)


def willow():
    m = model("willow", 83)
    limb(m, [(0, 0, 0), (0.2, 0, 1.2), (0.05, 0, 2.4), (-0.2, 0, 3.2)], 0.34, 0.14, BARK, 7)
    roots(m, 0.2, 5, BARK)
    for (x, y, z, r, n) in ((-0.3, 0.1, 4.2, 1.2, 20), (0.9, -0.1, 3.6, 0.85, 14), (-1.15, -0.2, 3.3, 0.7, 10)):
        limb(m, [(0, 0, 2.5), (x * 0.6, y, z + 0.1), (x, y, z)], 0.12, 0.04, BARK, 4)
        clump(m, (x, y, z), r, WILLOW, 0.6, 1)
        strands(m, (x, y, z), r, 0.9, n, WILLOW)
    return m


def tree_wired():
    m = model("tree_wired", 89)
    limb(m, [(0, 0, 0), (-0.12, 0, 1.3), (0.1, 0, 2.6), (0.0, 0, 3.6)], 0.34, 0.15, BARK_DEAD, 8)
    roots(m, 0.2, 5, BARK)
    tips = [(-1.6, -0.3, 3.6), (1.55, -0.35, 3.25), (-0.95, 0.2, 4.9), (0.95, 0.3, 4.6), (0.1, 0.0, 5.6)]
    for x, y, z in tips:
        limb(m, [(0, 0, 2.3), (x * 0.55, y * 0.5, z - 0.55), (x, y, z)], 0.13, 0.025, BARK, 5)
    for (x, y, z), r in zip(tips[2:], (0.7, 0.75, 0.7)):
        clump(m, (x, y + 0.2, z + 0.25), r, LEAF2, 0.6, 8)
    # Strings of salvaged lamps from bough to bough, each string one colour of whatever was found.
    runs = [(tips[0], (0.0, -0.35, 2.9)), ((0.0, -0.35, 2.9), tips[1]), (tips[0], tips[4]), (tips[4], tips[1]),
            (tips[2], tips[3])]
    for k, (a, b) in enumerate(runs):
        a, b = Vector(a), Vector(b)
        m.cable(a, b, 0.45, 0.01, 1, "rubber", 5)
        for i in range(1, 5):
            t = i / 5
            p = a.lerp(b, t) - Vector((0, 0, 4 * 0.45 * t * (1 - t) + 0.08))
            colour = "amber" if (i + k) % 4 else ("cyan" if k % 2 else "red")
            gem(m, p, 0.065, "glow:%s*4" % colour)
            if i % 2:
                m.halo(p + Vector((0, -0.08, 0)), 0.45, colour, 0.2)
    # Prayer tags: cloth, circuit boards and dog tags on threads.
    for i in range(18):
        a, b = runs[i % len(runs)]
        t = m.rng.uniform(0.1, 0.9)
        p = Vector(a).lerp(Vector(b), t) - Vector((0, 0, 4 * 0.45 * t * (1 - t)))
        drop = m.rng.uniform(0.2, 0.7)
        q = p - Vector((0, 0, drop))
        m.rod(p, q, 0.005, "black", 3, cap=False)
        col = m.rng.choice(["#B9B09A", "#9A3B3B", "#3E6E74", "#C08F3A", "#B9B09A"])
        two(m, [q + Vector((-0.07, 0, 0)), q + Vector((0.07, 0, 0)), q + Vector((0.06, 0, -0.24)), q + Vector((-0.06, 0, -0.22))], col)
    # A shrine at the foot: a crate, a battery and two candle lamps.
    m.box((0.0, -0.4, 0.14), (0.55, 0.18, 0.28), "wood", 0.02, turn=(0, 0, 6))
    m.box((-0.36, -0.4, 0.1), (0.18, 0.14, 0.2), "paint_yellow", 0.02)
    for x in (-0.14, 0.14):
        m.cyl((x, -0.42, 0.34), 0.035, 0.12, "paint_white", sides=6)
        gem(m, (x, -0.42, 0.43), 0.03, "flicker:amber*5", 1.8)
    m.sign("screen_wave", (0.08, -0.33, 0.95), width=0.3, power=0.8, depth=0.06)
    m.pool((0, -0.6, 0), 3.4, "amber", 0.18)
    m.halo((0, -0.55, 0.5), 1.0, "amber", 0.16)
    return m


def tree_glow():
    m = model("tree_glow", 97)
    trunk = [(0, 0, 0), (0.18, 0, 1.0), (-0.15, 0, 2.2), (0.05, 0, 3.3)]
    limb(m, trunk, 0.34, 0.15, ["#33363C", "#2D3036"], 7)
    roots(m, 0.22, 6, ["#33363C"])
    pal = ("#4F6F62", "#344E4A", "#1D2C30")
    clumps = [(-1.1, -0.1, 3.9, 0.85), (1.1, 0.1, 3.5, 0.75), (0.2, 0.3, 4.8, 1.0), (-0.45, -0.4, 4.6, 0.6)]
    crown(m, (0.0, 0, 2.6), clumps, pal, ["#33363C"])

    def vein(pts, spec="glow:green*2.5", r=0.022):
        for a, b in zip(pts, pts[1:]):
            m.rod(a, b, r, spec, 3, cap=False)
    vein([(0.1, -0.34, 0.05), (0.25, -0.3, 0.7), (0.12, -0.3, 1.2), (-0.1, -0.26, 1.9), (-0.05, -0.2, 2.6)])
    vein([(0.25, -0.3, 0.7), (0.38, -0.12, 1.2), (0.2, -0.2, 1.7)])
    vein([(-0.1, -0.26, 1.9), (-0.55, -0.2, 3.0), (-1.0, -0.2, 3.5)], r=0.018)
    vein([(-0.05, -0.2, 2.6), (0.55, -0.12, 3.05), (1.0, -0.05, 3.3)], r=0.018)
    for a in (-2.2, -0.7, 0.9):
        vein([(math.cos(a) * 0.3, math.sin(a) * 0.3, 0.3), (math.cos(a) * 0.62, math.sin(a) * 0.62, 0.03)], r=0.018)
    for x, y, z, r in clumps:
        for _ in range(9):
            d = Vector((m.rng.uniform(-1, 1), m.rng.uniform(-1, 0.3), m.rng.uniform(-0.9, 0.2))).normalized() * r * 0.95
            p = (x + d.x, y + d.y, z + d.z * 0.7)
            drop = m.rng.uniform(0.15, 0.5)
            m.rod(p, (p[0], p[1], p[2] - drop), 0.006, "gunmetal", 3, cap=False)
            gem(m, (p[0], p[1], p[2] - drop), 0.05, "glow:%s*3.5" % ("cyan" if m.rng.random() < 0.3 else "green"))
    m.halo((0, -0.5, 1.3), 2.0, "green", 0.14)
    m.halo((0.1, -0.6, 4.1), 3.4, "green", 0.08)
    m.pool((0, -0.3, 0), 3.6, "green", 0.14)
    return m


# -- low growth --------------------------------------------------------------------------------------------------------
def grass_a():
    m = model("grass_a", 101, soft=True)
    tuft(m, -0.12, -0.05, 8, 0.38, 0.2, "#46523A", "#9AA066", 0.085)
    tuft(m, 0.2, 0.15, 6, 0.27, 0.16, "#46523A", "#8C9660", 0.08)
    return m


def grass_b():
    m = model("grass_b", 103, soft=True)
    tuft(m, 0.14, -0.14, 6, 0.3, 0.22, "#4B5238", "#A8A066", 0.08, (0.08, 0))
    tuft(m, -0.2, 0.12, 5, 0.22, 0.17, "#424E39", "#86946A", 0.07)
    tuft(m, 0.12, 0.25, 3, 0.18, 0.12, "#424E39", "#8E9866", 0.06)
    return m


def grass_tall():
    m = model("grass_tall", 107, soft=True)
    tuft(m, 0, 0, 9, 0.85, 0.24, "#424E36", "#A8AE72", 0.085, (0.14, 0))
    tuft(m, 0.2, 0.18, 4, 0.55, 0.18, "#424E36", "#969C68", 0.07, (0.1, 0))
    return m


def grass_dry():
    m = model("grass_dry", 109, soft=True)
    tuft(m, -0.05, 0, 10, 0.45, 0.3, "#62543A", "#C4AA6C", 0.065, (0.12, 0.03))
    tuft(m, 0.24, -0.2, 5, 0.26, 0.17, "#62543A", "#AC9666", 0.055, (0.07, 0))
    return m


def fern():
    m = model("fern", 113, soft=True)
    for i in range(7):
        a = i * TAU / 7 + m.rng.uniform(-0.2, 0.2)
        out = Vector((math.cos(a), math.sin(a), 0))
        side = Vector((-math.sin(a), math.cos(a), 0))
        ln = m.rng.uniform(0.38, 0.5)
        h = m.rng.uniform(0.3, 0.48)
        p0 = Vector((0, 0, 0.03))
        p1 = out * ln * 0.55 + Vector((0, 0, h))
        p2 = out * ln + Vector((0, 0, h * 0.55))
        col = m.rng.choice(["#5F7A50", "#6E8456", "#556E4A"])
        two(m, [p0, p1 - side * 0.11, p1, p1 + side * 0.11], col)
        two(m, [p1 - side * 0.11, p2, p1 + side * 0.11], col)
    tri(m, [(-0.05, 0, 0), (0.05, 0, 0), (0.02, -0.02, 0.4)], "#8A7A48")
    return m


def shrub(m, spots, pal, leaves=8, size=0.16):
    for (x, y, z, r) in spots:
        blob(m, (x, y, z), (r, r, r * 0.8), pal, 0.3, floor=0.0)
        fringe(m, (x, y, z), (r, r, r * 0.8), pal, leaves, size, 0.1)


def bush_a():
    m = model("bush_a", 127)
    shrub(m, [(-0.12, 0.02, 0.24, 0.36), (0.2, 0.1, 0.17, 0.27), (-0.02, -0.02, 0.54, 0.23)], BUSH)
    for x, y in ((-0.3, -0.25), (0.28, -0.2)):
        tuft(m, x, y, 4, 0.28, 0.12, "#2F3829", "#8A905C")
    return m


def bush_b():
    m = model("bush_b", 131)
    shrub(m, [(0.08, 0.0, 0.3, 0.34), (-0.25, 0.14, 0.2, 0.24), (0.22, -0.12, 0.15, 0.2)], ("#8C7F55", "#66603F", "#39392A"), 9)
    for i in range(7):
        x, y = m.rng.uniform(-0.28, 0.3), m.rng.uniform(-0.28, 0.1)
        z = 0.34 + m.rng.uniform(-0.05, 0.22)
        tri(m, [(x - 0.035, y - 0.1, z), (x + 0.035, y - 0.1, z), (x, y - 0.1, z + 0.055)], "#B2503A")
    return m


def twigs(m, count, reach, height, colours, r=0.042):
    for i in range(count):
        a = i * TAU / count + m.rng.uniform(-0.3, 0.3)
        o = reach * m.rng.uniform(0.5, 1.0)
        h = height * m.rng.uniform(0.6, 1.0)
        base = Vector((m.rng.uniform(-0.08, 0.08), m.rng.uniform(-0.08, 0.08), 0))
        mid = base + Vector((math.cos(a) * o * 0.4, math.sin(a) * o * 0.4, h * 0.65))
        end = base + Vector((math.cos(a + 0.3) * o, math.sin(a + 0.3) * o, h))
        limb(m, [base, mid, end], r, 0.006, colours, 3)
        if i % 2 == 0:
            limb(m, [mid, mid + Vector((math.cos(a - 1) * o * 0.4, math.sin(a - 1) * o * 0.4, h * 0.3))], r * 0.6, 0.004, colours, 3)


def bush_dead():
    m = model("bush_dead", 137)
    twigs(m, 8, 0.48, 0.75, BARK_DEAD)
    tri(m, [(0.1, -0.2, 0.42), (0.34, -0.22, 0.5), (0.24, -0.18, 0.28)], "#8A8F96")  # a rag of plastic
    tri(m, [(0.24, -0.18, 0.28), (0.34, -0.22, 0.5), (0.1, -0.2, 0.42)], "#8A8F96")
    return m


def bramble():
    m = model("bramble", 139, soft=True)
    for i in range(6):
        a = i * 1.07 + m.rng.uniform(-0.2, 0.2)
        x, y = math.cos(a) * 0.34, math.sin(a) * 0.34
        top = Vector((m.rng.uniform(-0.2, 0.2), m.rng.uniform(-0.2, 0.2), m.rng.uniform(0.35, 0.6)))
        end = Vector((-x * 1.3, -y * 1.3, 0.04))
        pts = [Vector((x, y, 0)), top, end.lerp(top, 0.4) + Vector((0, 0, 0.06)), end]
        limb(m, pts, 0.026, 0.016, ["#6A3C40", "#543234"], 3)
        for c in (pts[0].lerp(pts[1], 0.6), pts[1], pts[2]):  # leaves grow on the canes
            b = m.rng.uniform(0, TAU)
            two(m, [c, c + Vector((0.14 * math.cos(b), 0.14 * math.sin(b), 0.04)),
                    c + Vector((0.14 * math.cos(b + 1.1), 0.14 * math.sin(b + 1.1), -0.02))],
                m.rng.choice(["#66704A", "#7A8254", "#6E5644"]))
        if i % 2:
            gem(m, pts[2] + Vector((0, -0.02, 0.03)), 0.03, "plastic_red", 1.0)
    return m


def reed_clump(m, spots, heads="#6B4A33", glow=False):
    for x, y, n, h in spots:
        for i in range(n):
            bx, by = x + m.rng.uniform(-0.13, 0.13), y + m.rng.uniform(-0.13, 0.13)
            hh = h * m.rng.uniform(0.7, 1.15)
            tx, ty = bx + m.rng.uniform(0.0, 0.2), by + m.rng.uniform(-0.1, 0.1)
            blade(m, (bx, by, 0), (tx, ty, hh), 0.085, "#46543E", "#B2AC76" if i % 3 else "#8E9A6C")
            if i % 3 == 0:
                z = hh * 0.82
                px, py = bx + (tx - bx) * 0.82, by + (ty - by) * 0.82
                if glow:
                    m.rod((px, py, z), (px, py, z + 0.12), 0.022, "glow:green*1.8", 4)
                else:
                    m.rod((px, py, z), (px, py, z + 0.2), 0.042, "wood", 5)


def reeds():
    m = model("reeds", 149, soft=True)
    reed_clump(m, [(-0.15, -0.05, 7, 1.15), (0.2, 0.15, 6, 0.9), (0.15, -0.25, 4, 0.6)])
    return m


def reeds_glow():
    m = model("reeds_glow", 151, soft=True)
    reed_clump(m, [(0.1, 0.05, 7, 1.0), (-0.22, -0.12, 5, 0.75), (-0.05, 0.25, 4, 0.6)], glow=True)
    m.pool((0, 0, 0), 1.6, "green", 0.14)
    return m


def shroom(m, x, y, h, r, cap, lit=False, lean=0.0):
    m.rod((x, y, 0), (x + lean, y, h), r * 0.28, "composite", 4, cap=False)
    n = 6
    ring = [(x + lean + r * math.cos(k * TAU / n), y + r * math.sin(k * TAU / n), h - r * 0.15) for k in range(n)]
    for k in range(n):
        tri(m, [ring[k], ring[(k + 1) % n], (x + lean, y, h + r * 0.55)], cap)
        if lit:  # the rim of the gills shows from above
            a, b = Vector(ring[k]), Vector(ring[(k + 1) % n])
            c = Vector((x + lean, y, h - r * 0.15))
            out_a, out_b = c + (a - c) * 1.12 - Vector((0, 0, 0.012)), c + (b - c) * 1.12 - Vector((0, 0, 0.012))
            m.face([a, out_a, out_b, b], nk.linear(nk.LIGHTS["cyan"]), ((nk.GLOW + 0.5) / 16, 0.13), True)
        else:
            tri(m, [ring[(k + 1) % n], ring[k], (x + lean, y, h - r * 0.05)], "#4A4038")


def mushrooms():
    m = model("mushrooms", 157, soft=True)
    m.box((0.02, 0.02, 0.035), (0.7, 0.55, 0.05), "#22392F", 0, turn=(4, -5, 18))
    for x, y, sx, sy in ((-0.18, -0.08, 0.14, 0.14), (0.18, 0.14, 0.2, 0.09), (0.18, -0.14, 0.08, 0.08)):
        m.box((x, y, 0.08), (sx, sy, 0.04), "plastic_black", 0, turn=(4, -5, 18))
    for i in range(6):
        m.box((-0.26 + i * 0.065, -0.2 + i * 0.022, 0.066), (0.03, 0.08, 0.012), "brass", 0, turn=18)
    for x, y, h, r, lean in ((0.0, 0.05, 0.34, 0.16, 0.03), (-0.17, 0.14, 0.22, 0.11, -0.05), (0.14, -0.03, 0.18, 0.1, 0.06),
                             (-0.05, -0.17, 0.12, 0.065, 0.0), (0.27, 0.06, 0.1, 0.055, 0.02)):
        shroom(m, x, y, h, r, m.rng.choice(["#A87C58", "#96684A", "#B49070"]), True, lean)
    m.pool((0, 0, 0.04), 1.2, "cyan", 0.14)
    return m


def flower(m, x, y, h, colour, r=0.072):
    blade(m, (x, y, 0), (x + 0.03, y, h), 0.055, "#4A563C", "#7C8658")
    c = Vector((x + 0.03, y, h))
    n = 5
    ring = [c + Vector((r * math.cos(k * TAU / n), r * math.sin(k * TAU / n), r * 0.35)) for k in range(n)]
    for k in range(n):
        tri(m, [c, ring[k], ring[(k + 1) % n]], colour)


def flowers():
    m = model("flowers", 163, soft=True)
    tuft(m, 0, 0, 9, 0.24, 0.24, "#46523A", "#88945E", 0.09)
    for i in range(9):
        a = i * 2.4
        d = 0.06 + i * 0.038
        flower(m, math.cos(a) * d, math.sin(a) * d, m.rng.uniform(0.2, 0.42), ["#C9C6B4", "#C9A24A", "#C9C6B4", "#9A6A9E"][i % 4])
    return m


def leaves_on(m, centre, radii, count, colours, size=0.11):
    """Flat leaves lying on the surface of a mound."""
    c = Vector(centre)
    for _ in range(count):
        d = Vector((m.rng.uniform(-1, 1), m.rng.uniform(-1, 1), m.rng.uniform(0.0, 1.0))).normalized()
        p = c + Vector((d.x * radii[0], d.y * radii[1], d.z * radii[2])) * 1.08
        u = d.orthogonal().normalized()
        v = d.cross(u)
        a = m.rng.uniform(0, TAU)
        e, f = (u * math.cos(a) + v * math.sin(a)) * size, (v * math.cos(a) - u * math.sin(a)) * size * 0.6
        tri(m, [p - e, p - f, p + e, p + f], m.rng.choice(colours))


def ivy_mound():
    """Ivy over something that was once a hydrant and a crate."""
    m = model("ivy_mound", 167)
    blob(m, (-0.08, 0, 0.18), (0.42, 0.38, 0.34), ("#55673F", "#3F4F35", "#253027"), 0.25, floor=0.0)
    blob(m, (0.2, 0.1, 0.1), (0.28, 0.26, 0.2), ("#55673F", "#3F4F35", "#253027"), 0.3, floor=0.0)
    leaves_on(m, (0.2, 0.1, 0.1), (0.28, 0.26, 0.2), 14, ["#6E8250", "#5C7046", "#81905C"])
    leaves_on(m, (-0.08, 0, 0.18), (0.42, 0.38, 0.34), 38, ["#6E8250", "#5C7046", "#81905C"])
    m.cyl((-0.14, -0.06, 0.58), 0.09, 0.2, "paint_red", sides=7)
    m.cyl((-0.14, -0.06, 0.7), 0.11, 0.05, "rust", sides=7)
    for k in range(5):
        a = k * TAU / 5 + 0.4
        for i in range(3):
            r = 0.36 + i * 0.09
            x, y = math.cos(a + i * 0.2) * r, math.sin(a + i * 0.2) * r
            two(m, [(x - 0.07, y, 0.03), (x, y - 0.06, 0.05), (x + 0.07, y, 0.03), (x, y + 0.07, 0.06)], ["#6E8250", "#5C7046", "#81905C"][i])
    for k in range(3):
        two(m, [(-0.24 + k * 0.08, -0.17, 0.5), (-0.19 + k * 0.08, -0.19, 0.62 + 0.04 * k), (-0.14 + k * 0.08, -0.17, 0.5)], "#7A8C58")
    return m


def weeds_a():
    m = model("weeds_a", 173, soft=True)
    for x, y, h in ((-0.15, 0.0, 0.5), (0.18, 0.12, 0.34), (0.08, -0.2, 0.22)):
        m.rod((x, y, 0), (x + 0.04, y, h), 0.012, "#6A6A44", 3, cap=False)
        for i in range(5):
            z = h * (0.2 + 0.17 * i)
            a = i * 2.3
            e = Vector((math.cos(a), math.sin(a), 0.15)) * 0.17
            p = Vector((x + 0.04 * z / h, y, z))
            s = Vector((-e.y, e.x, 0)) * 0.3
            two(m, [p, p + e * 0.6 - s, p + e, p + e * 0.6 + s], "#77835A" if i % 2 else "#63704C")
        two(m, [(x, y, h), (x + 0.09, y, h + 0.03), (x + 0.04, y + 0.05, h + 0.08)], "#A89A66")
    return m


def weeds_b():
    """A rosette of broad dock leaves and one rusty seed head."""
    m = model("weeds_b", 179, soft=True)
    for i in range(11):
        a = i * 2.4
        ln = 0.46 - i * 0.022
        e = Vector((math.cos(a), math.sin(a), 0))
        s = Vector((-e.y, e.x, 0)) * ln * 0.24
        p = Vector((0, 0, 0.02))
        q = e * ln * 0.55 + Vector((0, 0, 0.06 + i * 0.022))
        t = e * ln + Vector((0, 0, 0.03 + i * 0.016))
        col = m.rng.choice(["#73835A", "#86885A", "#617250"])
        two(m, [p, q - s, t, q + s], col)
    blade(m, (0, 0, 0), (0.05, 0.02, 0.55), 0.05, "#4A4230", "#8A5E3E")
    two(m, [(0.05, 0.02, 0.38), (0.11, 0.02, 0.48), (0.05, 0.02, 0.6), (-0.01, 0.02, 0.48)], "#8A5A3C")
    return m


# -- field tiles: each fills its tile, and rows run on into the next ----------------------------------------------------
def rows(n):
    return [-0.5 + (i + 0.5) / n for i in range(n)]


def crop_wheat():
    m = model("crop_wheat", 181, soft=True)
    flat(m, -0.5, -0.5, 0.5, 0.5, 0.015, "#57462F")
    for y in rows(4):
        for x in rows(5):
            x2, y2 = x + m.rng.uniform(-0.05, 0.05), y + m.rng.uniform(-0.04, 0.04)
            h = m.rng.uniform(0.5, 0.68)
            a = m.rng.uniform(0, 3.14)
            s = Vector((math.cos(a), math.sin(a), 0)) * 0.085
            top = Vector((x2 + 0.07, y2, h))
            foot = Vector((x2, y2, 0.0))
            two(m, [foot, top - s, top + s], "#8A7440", cols=["#665432", "#BEA262", "#BEA262"])
            two(m, [top - s * 0.3, top + Vector((-0.02, 0, 0.08)) - s * 0.6, top + Vector((0.05, 0, 0.19)), top + Vector((0.02, 0, 0.08)) + s * 0.6], "#E3C478")
    return m


def crop_stubble():
    m = model("crop_stubble", 191, soft=True)
    flat(m, -0.5, -0.5, 0.5, 0.5, 0.015, "#66543A")
    for y in rows(4):
        flat(m, -0.5, y - 0.05, 0.5, y + 0.05, 0.02, "#8A744A")
        for x in rows(4):
            tuft(m, x + m.rng.uniform(-0.05, 0.05), y, 3, 0.18, 0.07, "#9A8250", "#E0C684", 0.055)
    return m


def crop_furrow():
    m = model("crop_furrow", 193, soft=True)
    n = 3
    for i in range(n):
        y0 = -0.5 + i / n
        xs = [-0.5, -0.27, -0.04, 0.2, 0.5]
        ridge = [0.15] + [m.rng.uniform(0.11, 0.19) for _ in range(3)] + [0.15]  # equal at both edges
        sway = [0.0] + [m.rng.uniform(-0.035, 0.035) for _ in range(3)] + [0.0]
        for k in range(4):
            def cut(j):
                return [(xs[j], y0, 0.02), (xs[j], y0 + 0.16 + sway[j], ridge[j]), (xs[j], y0 + 1 / n, 0.02)]
            a, b = cut(k), cut(k + 1)
            tri(m, [a[0], b[0], b[1], a[1]], "#7C604A", nk.MATTE)
            tri(m, [a[1], b[1], b[2], a[2]], "#4E3C2F", nk.MATTE)
    for i in range(8):
        x, y = m.rng.uniform(-0.42, 0.42), -0.5 + (m.rng.randrange(3) + 0.5) / 3 + m.rng.uniform(-0.05, 0.05)
        gem(m, (x, y, 0.15), 0.06, "#8A6E56", 0.7)
    for x, y in ((-0.2, 0.3), (0.28, -0.35)):
        tuft(m, x, y, 3, 0.11, 0.07, "#46523A", "#8C9C62", 0.04, z=0.08)
    return m


def crop_greens():
    m = model("crop_greens", 197, soft=True)
    flat(m, -0.5, -0.5, 0.5, 0.5, 0.015, "#382E26")
    for j, y in enumerate(rows(3)):
        flat(m, -0.5, y - 0.11, 0.5, y + 0.11, 0.025, "#453829")
        for x in rows(3):
            col = ("#6F8A64", "#4F6A4C", "#2F4234") if j != 1 else ("#8A6472", "#6A4658", "#3E2C3A")
            ring = [(x + 0.12 * math.cos(k * TAU / 5 + x), y + 0.12 * math.sin(k * TAU / 5 + x), 0.08) for k in range(5)]
            for k in range(5):  # the head
                tri(m, [ring[k], ring[(k + 1) % 5], (x, y, 0.19)], col[k % 2])
            for k in range(3):
                a = k * TAU / 3 + m.rng.uniform(-0.3, 0.3)
                tri(m, [(x, y, 0.04), (x + 0.16 * math.cos(a - 0.45), y + 0.16 * math.sin(a - 0.45), 0.1),
                        (x + 0.16 * math.cos(a + 0.45), y + 0.16 * math.sin(a + 0.45), 0.1)], col[1])
    return m


# -- stone and wreckage -----------------------------------------------------------------------------------------------
def rock(m, at, radii, pal=MOSSY, fine=True, jitter=0.24, turn=0.0):
    blob(m, at, radii, pal, jitter, fine, floor=0.0, cls=nk.MATTE, turn=turn)


def scrub(m, spots, h=0.3):
    for x, y in spots:
        tuft(m, x, y, 5, h, h * 0.55, "#424E39", "#8E9866", 0.055)


def rock_a():
    m = model("rock_a", 211)
    rock(m, (-0.03, 0.02, 0.22), (0.44, 0.38, 0.46))
    rock(m, (0.3, -0.24, 0.08), (0.18, 0.17, 0.16), fine=False)
    scrub(m, [(-0.38, -0.22), (0.34, 0.24)], 0.24)
    return m


def rock_b():
    m = model("rock_b", 223)
    m.push((0.5, 0.5, 0))
    rock(m, (-0.2, 0.1, 0.55), (0.78, 0.68, 1.05))
    rock(m, (0.52, -0.25, 0.28), (0.5, 0.48, 0.55))
    rock(m, (-0.55, -0.6, 0.1), (0.3, 0.26, 0.24), fine=False)
    # Somebody's cairn and survey tag on top.
    for i, r in enumerate((0.17, 0.12, 0.085)):
        rock(m, (-0.22, 0.05, 1.6 + i * 0.14), (r, r, r * 0.55), STONE, False, 0.2)
    m.box((0.24, -0.53, 0.85), (0.2, 0.04, 0.12), "paint_orange", 0, turn=(-20, 0, 18))
    scrub(m, [(0.1, -0.75), (-0.85, 0.35), (0.75, 0.45)], 0.34)
    return m.pop()


def rock_c():
    m = model("rock_c", 227)
    m.push((1.0, 0.5, 0))
    rock(m, (-0.55, 0.15, 0.45), (0.9, 0.72, 1.3), turn=0.3)
    rock(m, (0.4, 0.05, 0.4), (0.9, 0.68, 0.85), turn=1.1)
    rock(m, (1.12, -0.25, 0.18), (0.38, 0.45, 0.45))
    rock(m, (0.05, -0.62, 0.1), (0.35, 0.3, 0.25), fine=False)
    # A car door half swallowed by the rock.
    m.box((0.45, -0.58, 0.7), (0.85, 0.07, 0.62), "paint_teal", 0.03, turn=(-12, 14, 6))
    m.box((0.42, -0.64, 0.86), (0.6, 0.03, 0.24), "glass", 0, turn=(-12, 14, 6))
    m.box((0.68, -0.64, 0.62), (0.14, 0.03, 0.035), "galv", 0, turn=(-12, 14, 6))
    scrub(m, [(-1.3, -0.45), (0.95, -0.7), (-0.2, 0.75)], 0.4)
    return m.pop()


def rock_slab():
    m = model("rock_slab", 229)
    m.push((0.5, 0, 0))
    for (x, z, sx, sy, sz, roll) in ((-0.1, 0.14, 1.65, 0.82, 0.24, 6), (0.12, 0.36, 1.3, 0.7, 0.2, -4)):
        outline = [(-sx / 2, -sy * 0.3), (-sx * 0.25, -sy / 2), (sx * 0.34, -sy * 0.44), (sx / 2, -sy * 0.05),
                   (sx * 0.36, sy / 2), (-sx * 0.3, sy * 0.42)]
        m.push((x, 0, z - sz / 2), (0, roll, m.rng.uniform(-8, 8)))
        top = [Vector((a, b, sz)) for a, b in outline]
        low = [Vector((a * 0.94, b * 0.94, 0)) for a, b in outline]
        for i in range(1, 5):
            tri(m, [top[0], top[i], top[i + 1]], "#868986", nk.MATTE)
        for i in range(6):
            j = (i + 1) % 6
            tri(m, [low[i], low[j], top[j], top[i]], "#62666A", nk.MATTE)
        m.pop()
    blob(m, (-0.45, 0.12, 0.44), (0.24, 0.2, 0.055), ("#6F7F4E", "#56633F", "#38422F"), 0.35)
    scrub(m, [(-0.75, -0.36), (0.8, 0.3)], 0.26)
    return m.pop()


def chunk(m, at, size, turn, surface="concrete"):
    m.box(at, size, surface, 0.04, turn=turn)


def rebar(m, start, reach, r=0.022):
    a = Vector(start)
    b = a + Vector(reach) * 0.6
    c = a + Vector(reach) + Vector((m.rng.uniform(-0.25, 0.25), m.rng.uniform(-0.25, 0.25), -0.12))
    m.rod(a, b, r, "rust", 4, cap=False)
    m.rod(b, c, r, "rust", 4)


def debris(m, count, rx, ry, surfaces=("concrete", "concrete_dark", "concrete")):
    for i in range(count):
        s = m.rng.uniform(0.1, 0.26)
        x, y = m.rng.uniform(-rx, rx), m.rng.uniform(-ry, ry)
        m.box((x, y, s * 0.3), (s, s * m.rng.uniform(0.7, 1.4), s * 0.65), m.rng.choice(surfaces), 0,
              turn=(m.rng.uniform(-25, 25), m.rng.uniform(-25, 25), m.rng.uniform(0, 180)))


def rubble_a():
    m = model("rubble_a", 233)
    m.push((0.5, 0.5, 0))
    chunk(m, (-0.2, 0.1, 0.35), (1.2, 0.95, 0.3), (18, -24, 20))
    chunk(m, (0.35, 0.25, 0.3), (0.85, 0.7, 0.45), (-8, 16, -30), "concrete_dark")
    chunk(m, (0.2, -0.45, 0.2), (0.7, 0.5, 0.28), (6, 8, 44))
    chunk(m, (-0.6, -0.4, 0.14), (0.45, 0.4, 0.3), (0, -10, 10), "brick")
    chunk(m, (0.0, 0.15, 0.72), (0.55, 0.45, 0.22), (26, 12, 8))
    for a, r in (((-0.72, 0.15, 0.55), (-0.2, 0.05, 0.6)), ((-0.6, -0.1, 0.5), (-0.3, -0.2, 0.4)),
                 ((0.55, 0.35, 0.5), (0.3, 0.1, 0.7)), ((0.05, 0.2, 0.8), (0.1, -0.25, 0.55))):
        rebar(m, a, r)
    debris(m, 9, 0.85, 0.85)
    scrub(m, [(0.75, -0.6), (-0.75, 0.65)])
    return m.pop()


def rubble_b():
    m = model("rubble_b", 239)
    m.push((1.0, 0.5, 0))
    # A leaning piece of wall with a window hole, the rest of the floor under it.
    m.push((-0.65, 0.25, 0.0), (-6, -11, 8))
    for x, z, w, h in ((-0.42, 0.8, 0.34, 1.6), (0.42, 0.55, 0.34, 1.1), (0.0, 0.25, 0.5, 0.5), (0.0, 1.38, 0.5, 0.36)):
        m.box((x, 0, z), (w, 0.26, h), "brick", 0.02)
    m.box((-0.42, -0.14, 1.2), (0.3, 0.03, 0.6), "plaster_teal", 0)
    m.box((0.0, -0.02, 0.53), (0.6, 0.34, 0.07), "concrete", 0)
    rebar(m, (-0.45, 0, 1.6), (0.1, 0.0, 0.55))
    rebar(m, (-0.3, 0, 1.55), (0.25, -0.1, 0.35))
    m.pop()
    chunk(m, (0.5, 0.05, 0.42), (1.6, 1.0, 0.28), (10, 22, -12))
    chunk(m, (0.8, -0.45, 0.2), (0.75, 0.55, 0.35), (-10, 0, 35), "concrete_dark")
    chunk(m, (-0.2, -0.45, 0.16), (0.8, 0.45, 0.25), (4, -8, -20))
    chunk(m, (1.0, 0.45, 0.2), (0.6, 0.6, 0.4), (14, 6, 18), "brick_dark")
    for a, r in (((1.25, 0.15, 0.72), (0.25, 0.0, 0.5)), ((1.2, -0.2, 0.68), (0.2, -0.25, 0.3)), ((0.3, 0.45, 0.5), (0.05, 0.1, 0.8))):
        rebar(m, a, r)
    m.cyl((0.15, -0.72, 0.16), 0.17, 0.5, "paint_white", "x", 10)  # an old water heater
    m.pipe([(-1.2, -0.5, 0.06), (-0.4, -0.75, 0.1), (0.2, -0.4, 0.5)], 0.045, "rust", 6)
    debris(m, 12, 1.35, 0.85, ("concrete", "brick", "concrete_dark"))
    scrub(m, [(-1.3, -0.6), (1.35, -0.1), (0.1, 0.8)])
    return m.pop()


def pillar_broken():
    m = model("pillar_broken", 241, grime=0.7)
    m.push((0.5, 0.5, 0))
    n = 8
    ang = [(k + 0.5) * TAU / n for k in range(n)]
    ring = lambda r, zs: [Vector((r * math.cos(a), r * 0.85 * math.sin(a), z)) for a, z in zip(ang, zs)]
    m.box((0, 0, 0.18), (1.85, 1.7, 0.36), "concrete_dark", 0.06)
    tops = [6.9, 6.3, 5.5, 5.9, 5.2, 5.7, 6.1, 7.1]
    low, mid, high = ring(0.74, [0.3] * n), ring(0.66, [4.4] * n), ring(0.68, tops)
    for a, b in ((low, mid), (mid, high)):
        for k in range(n):
            j = (k + 1) % n
            tri(m, [a[k], a[j], b[j], b[k]], "#70757A" if k % 2 else "#666B70", nk.MATTE)
    heart = Vector((0, 0, 5.4))
    for k in range(n):
        tri(m, [high[k], high[(k + 1) % n], heart], "#8E8C86", nk.MATTE)
    for k in range(n):
        rebar(m, high[k] * 0.86 + Vector((0, 0, high[k].z * 0.14 - 0.15)), (math.cos(ang[k]) * 0.3, math.sin(ang[k]) * 0.3, m.rng.uniform(0.4, 1.0)), 0.028)
    # The stub of the deck it once carried.
    m.box((-0.95, 0.05, 5.0), (0.8, 1.0, 0.45), "concrete", 0.07, turn=(0, -13, 0))
    for y in (-0.25, 0.35):
        rebar(m, (-1.3, y, 4.9), (-0.45, 0, -0.55), 0.028)
    m.box((0, -0.64, 2.9), (0.5, 0.05, 0.42), "paint_blue", 0.01)
    m.sign("way_tower", (0, -0.69, 2.9), width=0.9, housing=None, power=0)
    m.sign("graffiti_2", (0, -0.66, 1.3), width=0.9, housing=None, power=0)
    m.cable((0.55, -0.35, 5.3), (0.72, -0.5, 0.3), -0.02, 0.03)
    for i in range(34):  # ivy climbing one side
        z = m.rng.uniform(0.2, 3.9)
        a = m.rng.uniform(-0.6, 0.75) - z * 0.06
        p = Vector((0.73 * math.cos(a), 0.62 * math.sin(a), z))
        t = Vector((-math.sin(a), math.cos(a), 0)) * 0.17
        out = Vector((math.cos(a), math.sin(a), 0)) * 0.07
        two(m, [p - t + out * 0.4, p + Vector((0, 0, -0.16)) + out, p + t + out * 0.4, p + Vector((0, 0, 0.15))],
            m.rng.choice(["#5C7046", "#6E8250", "#4A5C3A"]))
    debris(m, 8, 0.9, 0.9)
    scrub(m, [(-0.85, -0.75), (0.9, 0.6)], 0.4)
    return m.pop()


def road_slab():
    m = model("road_slab", 251)
    m.push((1.0, 1.0, 0))
    out = [(-1.4, -0.9), (-0.7, -1.3), (0.4, -1.15), (1.3, -1.35), (1.42, -0.2), (1.15, 0.5), (1.38, 1.2),
           (0.2, 1.38), (-0.5, 1.1), (-1.35, 1.3), (-1.2, 0.2)]
    m.push((0, 0, 0.42), (13, -8, 0))
    m.prism(out, 0.24, "asphalt", (0, 0, 0))
    m.prism([(x * 0.96, y * 0.96) for x, y in out], 0.2, "concrete_dark", (0, 0, -0.2))
    for y in (-0.95, -0.2, 0.55):
        flat(m, -0.09, y - 0.25, 0.09, y + 0.25, 0.248, "#C9A948")
    flat(m, 0.95, -1.2, 1.06, 1.2, 0.247, "#B9BCB6")
    for pts in ([(-1.2, -0.3), (-0.6, -0.1), (-0.5, 0.35), (-0.1, 0.5)], [(0.3, -1.15), (0.55, -0.6), (0.4, -0.3)]):
        for (ax, ay), (bx, by) in zip(pts, pts[1:]):
            d = Vector((bx - ax, by - ay, 0)).normalized().cross(Vector((0, 0, 1))) * 0.028
            tri(m, [Vector((ax, ay, 0.246)) + d, Vector((ax, ay, 0.246)) - d, Vector((bx, by, 0.246))], "#121417", nk.MATTE)
    for x, y in ((-1.1, 1.0), (0.75, 0.95)):
        tuft(m, x, y, 6, 0.35, 0.2, "#424E39", "#A8AE72", 0.055, z=0.23)
    for p, r in (((-1.3, -0.9, -0.05), (-0.3, -0.25, 0.1)), ((1.4, -0.2, -0.05), (0.3, 0.0, 0.2)), ((0.4, -1.25, -0.05), (0.05, -0.3, 0.1))):
        rebar(m, p, r)
    m.pop()
    chunk(m, (0.6, 0.7, 0.2), (0.9, 0.8, 0.5), (0, 0, 24), "concrete_dark")
    chunk(m, (-0.7, 0.5, 0.15), (0.6, 0.5, 0.35), (8, 0, -15))
    debris(m, 10, 1.45, 1.45, ("asphalt", "concrete_dark"))
    scrub(m, [(-1.3, -1.2), (1.3, -1.1), (-1.35, 0.9)], 0.45)
    return m.pop()


def sign_road():
    m = model("sign_road", 257)
    m.push((0.5, 0, 0))
    m.box((-0.85, 0.05, 0.1), (0.4, 0.4, 0.2), "concrete", 0.04)
    m.box((0.85, 0.05, 0.1), (0.4, 0.4, 0.2), "concrete", 0.04, turn=(0, 9, 0))
    m.rod((-0.85, 0.05, 0.1), (-0.85, 0.05, 3.45), 0.09, "galv", 8)
    m.pipe([(0.85, 0.05, 0.1), (0.98, 0.05, 1.45), (0.62, -0.02, 2.55)], 0.09, "galv", 8)
    m.push((-0.02, -0.08, 2.72), (0, 11, 0))
    m.box((0, 0.02, 0), (2.25, 0.09, 1.1), "paint_green", 0.02)
    m.sign("way_concord", (-0.08, -0.05, 0.22), width=1.75, housing=None, power=0)
    m.sign("way_market", (0.1, -0.05, -0.28), width=1.45, housing=None, power=0)
    m.sign("graffiti_1", (0.7, -0.062, -0.12), width=0.55, housing=None, power=0)
    for x in (-0.75, 0.65):
        m.box((x, 0.1, 0), (0.07, 0.07, 1.25), "gunmetal", 0)
    m.box((0, 0.05, 0.6), (2.3, 0.12, 0.07), "gunmetal", 0)
    m.pop()
    m.rod((-0.85, 0.05, 3.4), (0.2, 0.05, 3.55), 0.05, "galv", 6)
    m.box((-0.5, 0.05, 3.55), (0.22, 0.14, 0.11), "paint_black", 0.02)
    m.box((-0.5, -0.03, 3.55), (0.04, 0.02, 0.04), "pulse:amber*3", 0)
    m.cable((-0.82, 0.1, 3.4), (-1.15, -0.1, 0.05), 0.25, 0.018)
    scrub(m, [(-1.1, -0.2), (0.6, -0.15), (1.15, 0.2)], 0.45)
    return m.pop()


def log_ring(m, x, r, centre_z, n=9):
    return [Vector((x, math.cos(k * TAU / n) * r, centre_z + math.sin(k * TAU / n) * r)) for k in range(n)]


def log():
    m = model("log", 263)
    m.push((1.0, 0, 0), -9)
    n = 9
    xs = (-1.42, -0.5, 0.45, 1.35)
    rings = [[p + Vector((0, y, 0)) for p in log_ring(m, x, r, r * 0.92)]
             for x, r, y in zip(xs, (0.38, 0.32, 0.34, 0.26), (-0.04, 0.08, 0.06, -0.08))]
    for i, (a, b) in enumerate(zip(rings, rings[1:])):
        for k in range(n):
            j = (k + 1) % n
            up = math.sin((k + 0.5) * TAU / n)
            moss = up > 0.7 or (up > 0.1 and (k + i) % 3 == 0)
            bark = "#86694F" if up > 0.3 else ("#685040" if up > -0.3 else "#3C2E24")
            tri(m, [a[k], a[j], b[j], b[k]], m.rng.choice(["#84975A", "#6C804A"]) if moss else bark, nk.MATTE)
    for ring, flip, deep in ((rings[0], False, 0.16), (rings[-1], True, 0.02)):
        c = sum(ring, Vector()) / n
        inner = [c + (p - c) * 0.66 for p in ring]
        for k in range(n):
            j = (k + 1) % n
            face = [ring[k], ring[j], inner[j], inner[k]]
            tri(m, face[::-1] if not flip else face, "#C29C6C" if flip else "#8A6E4A", nk.MATTE)
            hole = [inner[k], inner[j], c + Vector((deep if not flip else -deep, 0, 0))]
            tri(m, hole[::-1] if not flip else hole, "#241C16" if not flip else "#A07E54", nk.MATTE)
    for k in range(6):
        a = k * TAU / 6 + 0.3
        limb(m, [(-1.3, 0, 0.36), (-1.55, math.cos(a) * 0.34, 0.4 + math.sin(a) * 0.34), (-1.5, math.cos(a) * 0.55, max(0.4 + math.sin(a) * 0.6, 0.02))],
             0.09, 0.015, BARK, 4)
    for x, y, z in ((-0.55, 0.05, 0.6), (0.7, -0.1, 0.55)):
        limb(m, [(x, y, z - 0.1), (x + 0.15, y - 0.12, z + 0.28)], 0.075, 0.03, BARK, 5)
    for i, (x, z, r) in enumerate(((0.15, 0.42, 0.14), (0.34, 0.32, 0.11), (-0.02, 0.27, 0.09))):
        pts = [Vector((x + r * math.cos(a), -0.3 - r * 0.8 * math.sin(a), z)) for a in (0, 0.8, 1.6, 2.4, math.pi)]
        for k in range(4):
            tri(m, [Vector((x, -0.27, z + 0.045)), pts[k + 1], pts[k]], "#B08A5E" if i % 2 == 0 else "#9C744E")
    scrub(m, [(-1.2, -0.32), (0.9, -0.34), (1.25, 0.3)], 0.3)
    return m.pop()


def stump():
    m = model("stump", 269)
    n = 9
    low = [Vector((math.cos(k * TAU / n) * 0.4, math.sin(k * TAU / n) * 0.4, 0)) for k in range(n)]
    high = [Vector((math.cos(k * TAU / n) * 0.29, math.sin(k * TAU / n) * 0.29, 0.5 + 0.03 * (k % 2))) for k in range(n)]
    heart = Vector((0, 0, 0.5))
    for k in range(n):
        j = (k + 1) % n
        tri(m, [low[k], low[j], high[j], high[k]], m.rng.choice(BARK), nk.WOOD)
        a, b = high[k] * 0.62 + heart * 0.38, high[j] * 0.62 + heart * 0.38
        tri(m, [high[k], high[j], b, a], "#A0825A", nk.MATTE)
        tri(m, [a, b, heart], "#8A6E4A", nk.MATTE)
    roots(m, 0.18, 5, BARK)
    for x, z in ((-0.22, 0.5), (-0.27, 0.62)):
        tri(m, [(x, 0.12, 0.45), (x + 0.1, 0.14, 0.45), (x, 0.13, z + 0.18)], BARK[0], nk.WOOD)
    # A hatchet somebody left.
    m.rod((0.06, 0.0, 0.52), (0.3, -0.12, 0.92), 0.028, "wood", 5)
    m.box((0.08, -0.01, 0.55), (0.2, 0.05, 0.12), "steel", 0.015, turn=(0, -28, -26))
    for x, y, h in ((0.34, -0.2, 0.12), (0.4, -0.08, 0.08)):
        shroom(m, x, y, h, 0.06, "#A87C58")
    scrub(m, [(-0.36, -0.28), (0.3, 0.32)], 0.22)
    return m


def pipe_half_buried():
    m = model("pipe_half_buried", 271)
    m.push((2.0, 0.5, 0))
    n, r0, r1, cz = 14, 0.98, 0.82, 0.62
    def ring(x, r):
        return [Vector((x, math.cos(k * TAU / n) * r, max(cz + math.sin(k * TAU / n) * r, 0.02))) for k in range(n)]
    for x0, x1, tone in ((-2.3, -0.8, "#777B7C"), (-0.76, 0.75, "#6C7074"), (0.79, 2.25, "#73767A")):
        a, b = ring(x0, r0), ring(x1, r0)
        c, d = ring(x0, r1), ring(x1, r1)
        for k in range(n):
            j = (k + 1) % n
            angle = (k + 0.5) * 360 / n
            if x0 < -2 and 60 < angle < 215:
                continue
            top = math.sin((k + 0.5) * TAU / n) > 0.8 and x0 > 0
            tri(m, [a[k], a[j], b[j], b[k]], "#5F6E48" if top else tone, nk.MATTE)
            tri(m, [c[j], c[k], d[k], d[j]], "#3E4044", nk.MATTE)
            tri(m, [c[k], c[j], a[j], a[k]], "#8E8F8C", nk.MATTE)
            tri(m, [b[k], b[j], d[j], d[k]], "#8E8F8C", nk.MATTE)
    # Someone lives in the west end: pallet, bedroll, a sleeper, a lantern and a curtain.
    m.box((-1.45, 0, 0.1), (1.6, 1.0, 0.12), "wood", 0.02)
    m.box((-1.35, 0.05, 0.22), (1.3, 0.66, 0.14), "tarp_green", 0.06)
    m.ball((-1.5, 0.05, 0.3), 0.26, "cloth_red", 8, 4, 0.75)
    m.ball((-1.15, 0.05, 0.28), 0.22, "cloth_red", 8, 4, 0.7)
    m.ball((-1.88, 0.05, 0.36), 0.15, "#B48A6E", 8, 5)
    m.ball((-1.9, 0.06, 0.41), 0.155, "cloth_black", 8, 4, 0.8)
    for y in (-0.06, 0.14):
        m.box((-0.66, y, 0.3), (0.22, 0.12, 0.14), "rubber", 0.03)
    m.cyl((-2.14, -0.52, 0.33), 0.085, 0.22, "gunmetal", sides=8)
    m.cyl((-2.14, -0.52, 0.5), 0.065, 0.13, "flicker:warm*3.5", sides=8)
    m.cyl((-2.14, -0.52, 0.59), 0.085, 0.04, "gunmetal", sides=8)
    m.halo((-2.2, -0.65, 0.5), 1.1, "warm", 0.22)
    m.pool((-2.0, -0.1, 0.15), 2.2, "warm", 0.3)
    m.quad((-2.32, 0.12, 0.2), (-2.32, 0.76, 0.2), (-2.32, 0.55, 1.42), (-2.32, 0.02, 1.55), "tarp_orange", True)
    m.rod((-2.33, -0.75, 1.35), (-2.33, 0.75, 1.35), 0.02, "galv")
    # Roof of the camp: a panel on top feeding a battery.
    m.box((-0.2, 0.05, 1.66), (0.9, 0.7, 0.05), "panels_dark", 0.01, turn=(14, 0, 8))
    m.rod((-0.2, 0.05, 1.55), (-0.2, 0.05, 1.66), 0.04, "galv")
    m.cable((-0.1, -0.3, 1.6), (-0.4, -0.85, 0.25), -0.15, 0.015)
    m.box((-0.4, -0.85, 0.14), (0.3, 0.22, 0.28), "plastic_black", 0.02)
    m.box((-0.33, -0.97, 0.2), (0.04, 0.02, 0.04), "pulse:green*3", 0)
    m.sign("graffiti_3", (0.55, -0.99, 0.72), width=1.0, housing=None, power=0)
    blob(m, (1.95, -0.6, 0.0), (0.62, 0.45, 0.42), ("#5C5242", "#4A4236", "#332E28"), 0.25, floor=0.0, cls=nk.MATTE)
    blob(m, (2.0, 0.6, 0.0), (0.5, 0.45, 0.36), ("#5C5242", "#4A4236", "#332E28"), 0.25, floor=0.0, cls=nk.MATTE)
    scrub(m, [(1.9, -0.85), (2.25, 0.15), (0.2, -0.95), (-2.1, 0.85), (1.2, 0.9)], 0.42)
    return m.pop()


def drain_outfall():
    m = model("drain_outfall", 277, grime=0.6)
    m.push((1.0, 1.0, 0))
    n, r, cz = 16, 0.78, 0.9
    hole = [Vector((math.cos(k * TAU / n) * r, 0.0, cz + math.sin(k * TAU / n) * r)) for k in range(n)]
    def edge(k):  # where the ray from the hole's middle leaves the headwall
        c, s = math.cos(k * TAU / n), math.sin(k * TAU / n)
        t = min(1.45 / max(abs(c), 1e-6), (2.05 - cz) / s if s > 1e-6 else (cz / -s if s < -1e-6 else 1e9))
        return Vector((c * t, 0.0, cz + s * t))
    y = 0.15
    for k in range(n):
        j = (k + 1) % n
        lift = Vector((0, y, 0))
        tri(m, [hole[k] + lift, edge(k) + lift, edge(j) + lift, hole[j] + lift], "#6E7276" if k % 2 else "#676C70", nk.MATTE)
        deep = Vector((0, 1.1, 0))
        tri(m, [hole[k] + lift, hole[j] + lift, hole[j] + deep, hole[k] + deep], "#2B2F30", nk.MATTE)
        tri(m, [hole[j] + deep, Vector((0, 1.1, cz)), hole[k] + deep], "#0C0E10", nk.MATTE)
        out = Vector((0, y - 0.1, 0))
        big = [Vector((p.x * 1.2, 0, cz + (p.z - cz) * 1.2)) for p in (hole[k], hole[j])]
        tri(m, [hole[j] + out, hole[k] + out, big[0] + out, big[1] + out], "#8C8E8C", nk.MATTE)
        tri(m, [big[1] + out, big[0] + out, big[0] + lift, big[1] + lift], "#74777A", nk.MATTE)
    m.box((0, 0.75, 2.12), (2.98, 1.3, 0.16), "concrete_dark", 0.04)
    m.box((0, 0.17, 2.24), (2.96, 0.24, 0.14), "concrete", 0.04)
    for side in (-1, 1):
        m.box((side * 1.32, 0.75, 1.02), (0.3, 1.3, 2.05), "concrete_dark", 0.05)
        m.push((side * 1.34, 0.1, 0))
        m.prism([(-1.2, 0.0), (0.05, 0.0), (0.05, 1.75), (-1.2, 0.45)], 0.24, "concrete", (-0.12, 0, 0), axis="x")
        m.pop()
    # A bent grate, two bars cut away.
    for i, x in enumerate((-0.6, -0.4, -0.2, 0.0, 0.2, 0.4, 0.6)):
        h = math.sqrt(max(r * r - x * x, 0.0))
        if i in (4, 5):
            m.rod((x, 0.12, cz + h), (x + 0.08, -0.1, cz + h - 0.45), 0.03, "rust", 5)
        else:
            m.rod((x, 0.12, cz - h), (x, 0.12, cz + h), 0.03, "rust", 5)
    m.rod((-0.75, 0.09, cz), (0.1, 0.09, cz), 0.035, "rust", 5)
    # Water spilling into a basin, sick with something that glows a little.
    water = "#1F3A36"
    tri(m, [(-0.35, 0.14, cz - r + 0.1), (0.35, 0.14, cz - r + 0.1), (0.25, -0.12, cz - r + 0.1), (-0.25, -0.12, cz - r + 0.1)][::-1], water, nk.GLASS)
    tri(m, [(-0.25, -0.12, 0.22), (0.25, -0.12, 0.22), (0.25, -0.12, 0.23), (-0.25, -0.12, 0.23)], water, nk.GLASS)
    for x0, x1 in ((-0.22, -0.06), (0.02, 0.2)):
        two(m, [(x0, -0.12, cz - r + 0.1), (x1, -0.12, cz - r + 0.1), (x1 + 0.04, -0.3, 0.03), (x0 - 0.04, -0.3, 0.03)], "#5E8A80", nk.GLASS)
    pts = [(1.15 * math.cos(a) * m.rng.uniform(0.75, 1.0), -0.65 + 0.7 * math.sin(a) * m.rng.uniform(0.8, 1.0), 0.02) for a in
           (k * TAU / 10 for k in range(10))]
    for k in range(10):
        tri(m, [(0, -0.6, 0.02), pts[k], pts[(k + 1) % 10]], water, nk.GLASS)
    for x, yy, s in ((-0.15, -0.35, 0.05), (0.25, -0.5, 0.035), (0.05, -0.75, 0.025)):
        gem(m, (x, yy, 0.05), s, "glow:green*1.6", 0.6)
    m.pool((0, -0.55, 0.02), 1.7, "green", 0.09)
    for x, yy in ((-1.1, -0.5), (-0.85, -1.05), (0.95, -0.9), (1.15, -0.35)):
        rock(m, (x, yy, 0.07), (0.2, 0.17, 0.17), fine=False)
    reed_clump(m, [(-0.9, -0.75, 4, 0.75), (1.0, -0.65, 5, 0.95)])
    m.sign("hazard", (-0.9, 0.11, 1.75), width=0.5, housing=None, power=0)
    leaves_on(m, (0.7, 0.5, 2.1), (0.6, 0.5, 0.25), 16, ["#6E8250", "#5C7046", "#4A5C3A"], 0.16)
    for i in range(6):
        x = 0.75 + i * 0.11
        two(m, [(x - 0.07, 0.03, 2.18), (x, 0.03, 1.55 + (i % 3) * 0.17), (x + 0.07, 0.03, 2.18)], "#5C7046")
    return m.pop()


def billboard_dead():
    m = model("billboard_dead", 281)
    m.push((3.0, 0, 0))
    for x in (-2.6, 0.1, 2.7):
        m.box((x, 0.1, 0.12), (0.55, 0.5, 0.24), "concrete", 0.05)
        m.rod((x, 0.1, 0.1), (x, 0.1, 4.6), 0.09, "gunmetal", 7)
        m.rod((x, 0.1, 2.0), (x + 0.0, 0.45, 0.02), 0.05, "gunmetal", 5)
    for z in (1.95, 3.25, 4.55):
        m.box((0.05, 0.1, z), (6.6, 0.09, 0.09), "rust", 0)
    for x0, x1, a, b in ((-2.6, -1.25, 1.95, 3.25), (-1.25, 0.1, 3.25, 1.95), (0.1, 1.4, 1.95, 3.25), (1.4, 2.7, 3.25, 4.55),
                         (1.4, 2.7, 1.95, 3.25), (-2.6, -1.25, 4.55, 3.25)):
        m.rod((x0, 0.12, a), (x1, 0.12, b), 0.028, "rust", 4)
    # What is left of the advertisement, and the sheet metal behind it.
    m.box((-1.25, 0.06, 3.25), (2.8, 0.05, 2.55), "corrugated", 0.01)
    m.sign("poster_tidewell", (-1.4, 0.02, 3.3), height=2.4, housing=None, power=0)
    m.box((0.62, 0.06, 3.9), (0.9, 0.05, 1.25), "corrugated_rust", 0.01, turn=(0, 4, 0))
    m.box((1.55, 0.06, 2.55), (1.0, 0.05, 1.15), "panels", 0.01, turn=(0, -17, 0))
    m.sign("graffiti_0", (1.55, 0.02, 2.55), width=0.8, housing=None, power=0, tilt=0)
    # Paper peeling off in curls.
    for x, z, w, drop in ((-2.3, 4.45, 0.55, 0.9), (-0.55, 4.4, 0.4, 0.55), (-1.1, 2.2, 0.6, 0.65)):
        two(m, [(x - w / 2, 0.0, z), (x + w / 2, 0.0, z), (x + w * 0.2, -0.28, z - drop * 0.6), (x - w * 0.3, -0.22, z - drop * 0.5)], "#B5AD98")
        two(m, [(x - w * 0.3, -0.22, z - drop * 0.5), (x + w * 0.2, -0.28, z - drop * 0.6), (x, -0.2, z - drop)], "#8E8878")
    m.box((0.05, -0.2, 1.82), (6.4, 0.45, 0.06), "galv", 0.01)
    for x in (-2.2, -0.4, 1.9):
        m.rod((x, -0.2, 1.85), (x, -0.55, 2.05), 0.025, "gunmetal", 4)
        m.box((x, -0.6, 2.08), (0.3, 0.16, 0.12), "paint_black", 0.02, turn=(30, 0, 0))
    m.box((-2.2, -0.6, 2.12), (0.22, 0.1, 0.03), "flicker:amber*3", 0, turn=(30, 0, 0))
    m.halo((-2.2, -0.3, 2.45), 1.5, "amber", 0.14)
    for z in (0.4, 0.75, 1.1, 1.45):
        m.rod((2.55, -0.02, z), (2.85, -0.02, z), 0.022, "galv", 4)
    m.cable((-2.6, 0.2, 4.55), (-3.2, 0.3, 0.05), 0.2, 0.02)
    m.cable((0.1, 0.1, 4.55), (1.9, 0.1, 4.55), 0.5, 0.015)
    scrub(m, [(-3.0, -0.2), (-1.4, 0.05), (0.6, -0.15), (1.9, 0.1), (3.2, -0.2)], 0.55)
    shrub(m, [(1.2, 0.08, 0.28, 0.34), (-2.1, 0.12, 0.2, 0.26)], BUSH, 7)
    return m.pop()


def satellite_dish():
    m = model("satellite_dish", 283)
    m.push((2.0, 2.0, 0))
    # The broken mast it fell from.
    m.box((0.7, 1.2, 0.25), (1.7, 1.7, 0.5), "concrete", 0.08)
    m.rod((0.7, 1.2, 0.4), (0.65, 1.15, 1.9), 0.32, "paint_white", 10)
    for k in range(5):
        a = k * TAU / 5
        rebar(m, (0.65 + 0.26 * math.cos(a), 1.15 + 0.26 * math.sin(a), 1.85), (0.2 * math.cos(a), 0.2 * math.sin(a), 0.35), 0.03)
    # The bowl, tipped toward the front with its rim in the ground.
    n = 16
    m.push((-0.25, -0.1, 1.38), (36, -9, 0))
    radii = (0.35, 1.05, 1.7, 2.3)
    z = lambda r: 0.19 * r * r - 0.05
    rings = [[Vector((r * math.cos(k * TAU / n), r * math.sin(k * TAU / n), z(r))) for k in range(n)] for r in radii]
    gone = {(2, 2), (2, 3), (2, 9), (1, 9), (2, 14)}
    for i, (a, b) in enumerate(zip(rings, rings[1:])):
        for k in range(n):
            j = (k + 1) % n
            if (i, k) in gone:
                m.rod(a[k], b[k], 0.035, "rust", 4, cap=False)
                m.rod(b[k], b[j], 0.035, "rust", 4, cap=False)
                continue
            tone = m.rng.choice(["#B4B7AF", "#A6AAA2", "#BEC0B6", "#989C94"])
            if i == 0 or (k in (11, 12, 13) and i < 2) or m.rng.random() < 0.1:
                tone = m.rng.choice(["#64754A", "#56653F", "#718252"])
            tri(m, [a[k], b[k], b[j], a[j]], tone, nk.MATTE)
            back = Vector((0, 0, -0.07))
            tri(m, [a[j] + back, b[j] + back, b[k] + back, a[k] + back], "#565C62", nk.MATTE)
    core = Vector((0, 0, z(radii[0]) - 0.03))
    for k in range(n):
        tri(m, [core, rings[0][k], rings[0][(k + 1) % n]], "#4C5A3C", nk.MATTE)
        m.rod(rings[-1][k], rings[-1][(k + 1) % n], 0.05, "galv", 4, cap=False)
    focus = Vector((0.1, -0.15, 1.75))
    for k in (1, 6, 12):
        m.rod(rings[2][k], focus, 0.04, "gunmetal", 5)
    m.cyl(focus, 0.17, 0.34, "paint_white", sides=10)
    m.box(focus + Vector((0, 0, -0.2)), (0.14, 0.14, 0.07), "gunmetal", 0.02)
    m.box(focus + Vector((0.0, -0.18, 0.05)), (0.05, 0.03, 0.05), "pulse:red*4", 0)
    for x, y in ((-0.6, -0.45), (0.35, -0.55), (-0.2, 0.2)):
        tuft(m, x, y, 7, 0.38, 0.22, "#424E39", "#A8AE72", 0.06, z=z(math.hypot(x, y)))
    m.pop()
    m.cable((0.7, 1.0, 1.7), (-1.6, -1.4, 0.05), -0.1, 0.045, 2)
    # A tree has come up beside it, and the ground has had its way.
    limb(m, [(-1.6, 1.3, 0), (-1.75, 1.35, 1.4), (-1.5, 1.3, 2.7)], 0.15, 0.06, BARK, 6)
    for (x, y, zz, r) in ((-1.55, 1.3, 3.1, 0.75), (-1.95, 1.0, 2.4, 0.5), (-1.05, 1.65, 2.6, 0.55)):
        limb(m, [(-1.65, 1.33, 1.5), (x, y, zz - 0.2)], 0.06, 0.02, BARK, 4)
        clump(m, (x, y, zz), r, LEAF, 0.7, 5)
    for x, y, r in ((-1.9, -1.3, 0.35), (1.9, -0.9, 0.5), (1.6, -1.9, 0.25), (-0.6, -2.0, 0.22)):
        rock(m, (x, y, r * 0.3), (r, r * 0.85, r * 0.75), fine=False)
    shrub(m, [(1.75, 0.2, 0.3, 0.45), (-1.9, 0.0, 0.24, 0.36), (1.9, 1.9, 0.25, 0.4)], BUSH, 7)
    scrub(m, [(-1.1, -1.75), (0.3, -1.95), (1.35, -1.35), (-2.1, -0.6), (2.1, 1.0), (-0.4, 1.9), (0.9, -1.55)], 0.5)
    m.box((1.55, -1.45, 0.5), (0.08, 0.08, 1.0), "galv", 0)
    m.box((1.55, -1.5, 1.05), (0.7, 0.05, 0.42), "paint_yellow", 0.02, turn=(0, -8, 0))
    m.sign("hazard", (1.55, -1.54, 1.05), width=0.55, housing=None, power=0)
    return m.pop()


def rack(m, x, y, turn, lean, height=2.0, alive=3):
    m.push((x, y, -0.05), (lean[0], lean[1], turn))
    m.box((0, 0, height / 2), (0.66, 0.6, height), "paint_black", 0.04)
    m.box((0, 0, height + 0.03), (0.7, 0.64, 0.06), "galv", 0.01)
    for side in (-1, 1):
        m.box((side * 0.3, -0.31, height / 2), (0.04, 0.03, height - 0.1), "galv", 0)
    u = 0.16
    while u < height - 0.2:
        h = m.rng.choice((0.1, 0.16, 0.24))
        if m.rng.random() < 0.82:
            pull = -0.16 if m.rng.random() < 0.12 else 0.0
            m.box((0, -0.3 + pull, u + h / 2), (0.54, 0.05 - pull * 0.5, h - 0.025), m.rng.choice(["paint_grey", "gunmetal", "panels"]), 0)
            if alive > 0 and m.rng.random() < 0.5:
                alive -= 1
                colour = m.rng.choice(["green", "green", "cyan", "amber"])
                for i in range(m.rng.randint(2, 4)):
                    m.box((-0.2 + i * 0.07, -0.335 + pull, u + h / 2), (0.03, 0.012, 0.03), "%s:%s*4" % (m.rng.choice(["glow", "pulse"]), colour), 0)
        u += h
    m.pop()


def shelf_fungus(m, x, y, z, r, facing, colour="#B59A6E"):
    """A half disc growing out of a face; `facing` is the angle it sticks out at."""
    a0 = facing - math.pi / 2
    pts = [Vector((x + r * math.cos(a0 + i * math.pi / 4), y + r * math.sin(a0 + i * math.pi / 4), z)) for i in range(5)]
    crest = Vector((x, y, z + r * 0.35))
    for k in range(4):
        tri(m, [crest, pts[k], pts[k + 1]], colour)
        tri(m, [Vector((x, y, z - r * 0.2)), pts[k + 1], pts[k]], "#6E5A40")


def server_grove():
    m = model("server_grove", 293)
    m.push((1.0, 1.0, 0))
    m.box((0, 0, 0.04), (2.9, 2.8, 0.08), "concrete_dark", 0.02)
    rack(m, -0.85, 0.35, 8, (0, -5), 2.2, 4)
    rack(m, -0.1, 0.7, -4, (3, 0), 2.0, 3)
    rack(m, 0.8, 0.35, -16, (0, 9), 2.1, 4)
    rack(m, 0.55, -0.55, 28, (-4, 14), 1.45, 3)
    # One lies where it fell.
    m.push((-0.65, -0.75, 0.38), (-90, 0, 74))
    rack(m, 0, 0, 0, (0, 0), 1.5, 1)
    m.pop()
    # A tree up through the middle, holding the racks apart.
    limb(m, [(0.05, 0.05, 0), (-0.15, 0.1, 1.3), (0.15, 0.2, 2.6), (0.05, 0.15, 3.6)], 0.24, 0.1, BARK, 7)
    roots(m, 0.19, 5, BARK)
    limb(m, [(-0.3, 0.0, 0.6), (-0.7, 0.05, 1.6), (-0.9, 0.3, 2.45)], 0.06, 0.02, BARK, 4)
    for (x, y, z, r) in ((-0.75, 0.2, 3.5, 0.85), (0.7, 0.3, 3.9, 0.95), (0.0, 0.25, 4.7, 0.8), (-1.0, 0.35, 2.55, 0.45)):
        limb(m, [(0.1, 0.18, 2.5), (x, y, z - 0.25)], 0.09, 0.03, BARK, 4)
        clump(m, (x, y, z), r, OLD, 0.66, 5)
    for x, y, z, r in ((-1.0, 0.02, 1.25, 0.2), (-0.88, 0.0, 1.5, 0.14), (-1.1, 0.04, 0.95, 0.13), (0.98, -0.01, 1.6, 0.18),
                       (0.9, -0.04, 1.35, 0.12), (-0.05, 0.38, 1.75, 0.16)):
        shelf_fungus(m, x, y, z, r, -math.pi / 2)
    for x, y, h, r in ((-0.15, -0.55, 0.3, 0.13), (0.05, -0.65, 0.2, 0.1), (1.15, -0.65, 0.25, 0.11), (-1.2, -0.1, 0.18, 0.09)):
        shroom(m, x, y, h, r, "#A87C58", True, 0.03)
    leaves_on(m, (-0.85, 0.4, 2.1), (0.45, 0.4, 0.2), 14, ["#6E8250", "#5C7046"], 0.14)
    for x in (-1.05, -0.92, -0.78, 0.92):
        two(m, [(x - 0.06, 0.0, 2.18), (x, -0.06, 1.55 + abs(x) % 0.3), (x + 0.06, 0.0, 2.18)], "#5C7046")
    m.cable((-0.85, 0.05, 2.15), (0.55, -0.65, 1.35), 0.75, 0.022, 3)
    m.cable((0.8, 0.05, 2.0), (1.3, -0.9, 0.08), 0.3, 0.022, 2)
    m.cable((-0.6, -0.9, 0.3), (0.5, -1.0, 0.08), 0.05, 0.025, 2)
    m.sign("screen_boot", (0.12, -1.08, 0.35), width=0.55, power=1.0, tilt=-30)
    m.box((0.12, -1.02, 0.14), (0.5, 0.24, 0.16), "plastic_black", 0.02)
    for x, y in ((-1.3, -1.25), (1.25, -1.15), (1.3, 0.9), (-1.35, 1.1), (0.45, -1.25)):
        tuft(m, x, y, 7, 0.4, 0.2, "#424E39", "#8E9866", 0.055)
    for i, (x, y) in enumerate(((-0.5, -0.25), (0.25, -0.2), (1.05, -0.15))):
        rock(m, (x, y, 0.08), (0.28, 0.24, 0.14), ("#64754A", "#4E5D3A", "#333D2A"), False)
    m.halo((-0.1, -0.7, 1.0), 2.4, "green", 0.08)
    m.pool((0, -0.7, 0.08), 2.8, "green", 0.1)
    return m.pop()


# -- countryside buildings ----------------------------------------------------------------------------------------------
def gable(m, x0, x1, y0, y1, eave, rise, roof, end, over=0.3, thick=0.1):
    """A pitched roof, ridge along x, with its two end walls. Returns (slope angle in degrees, slope length)."""
    half, mid, cx, w = (y1 - y0) / 2, (y0 + y1) / 2, (x0 + x1) / 2, x1 - x0
    a = math.atan2(rise, half)
    length = (half + over) / math.cos(a)
    for s in (-1, 1):
        y = mid + s * (half + over) / 2
        z = eave + rise - (half + over) / 2 * math.tan(a) + thick / 2
        m.box((cx, y, z), (w + over * 1.4, length, thick), roof, 0.02, turn=(-s * math.degrees(a), 0, 0))
    for x in (x0 + 0.06, x1 - 0.06):
        m.prism([(y0, eave - 0.02), (y1, eave - 0.02), (mid, eave + rise)], 0.1, end, (x - 0.05, 0, 0), axis="x")
    m.box((cx, mid, eave + rise + thick), (w + over * 1.4 + 0.04, 0.22, 0.1), "gunmetal", 0.02)
    return math.degrees(a), length


def on_slope(y0, y1, eave, rise, t, lift=0.14):
    """A point up the front slope of a gable: t 0 at the eave, 1 at the ridge."""
    mid = (y0 + y1) / 2
    return y0 + (mid - y0) * t, eave + rise * t + lift


def solar(m, x, y, z, w, h, angle):
    m.box((x, y, z), (w, h, 0.05), "galv", 0, turn=(angle, 0, 0))
    a = math.radians(angle)
    up = Vector((0, -math.sin(a), math.cos(a))) * 0.035
    m.box(Vector((x, y, z)) + up, (w - 0.1, h - 0.1, 0.02), "panels_dark", 0, turn=(angle, 0, 0))
    for i in (-1, 1):
        m.box(Vector((x + i * w / 6, y, z)) + up * 1.5, (0.025, h - 0.1, 0.012), "paint_blue", 0, turn=(angle, 0, 0))


def door(m, x, y, z=0.0, surface="paint_teal", w=1.0, h=2.3):
    m.box((x, y, z + h / 2), (w + 0.16, 0.08, h + 0.08), "gunmetal", 0.01)
    m.box((x, y - 0.035, z + h / 2), (w, 0.05, h - 0.04), surface, 0.02)
    m.box((x + w * 0.32, y - 0.08, z + 1.05), (0.06, 0.04, 0.16), "brass", 0)


def lamp(m, x, y, z, colour="warm", size=0.9):
    """A wall lantern, on the -y face."""
    m.box((x, y - 0.06, z + 0.1), (0.16, 0.14, 0.05), "gunmetal", 0)
    m.box((x, y - 0.08, z), (0.1, 0.1, 0.14), "glow:%s*4" % colour, 0)
    m.halo((x, y - 0.18, z), size, colour, 0.25)


def turbine(m, x, y, z0, mast, blade_len, angles, broken=None, mast_r=0.06, width=0.22):
    """A rotor facing front on a mast; `broken` is the index of a snapped blade."""
    top = z0 + mast
    m.rod((x, y, z0), (x, y, top), mast_r, "galv", 8, top=mast_r * 0.65)
    r = mast_r * 1.6
    m.box((x, y + r, top), (r * 2.2, r * 4.5, r * 2.0), "paint_white", r * 0.4)
    hub = Vector((x, y - r * 1.5, top))
    m.cyl(hub, r * 0.8, r * 0.8, "paint_orange", "y", 8, top=r * 0.3)
    for i, deg in enumerate(angles):
        a = math.radians(deg)
        d = Vector((math.cos(a), 0, math.sin(a)))
        s = Vector((-math.sin(a), 0, math.cos(a)))
        ln = blade_len * (0.42 if i == broken else 1.0)
        p0, p1 = hub + d * r, hub + d * ln * 0.28
        p2 = hub + d * ln
        w = blade_len * width / 2
        if i == broken:
            pts = [p0, p1 + s * w, p2 + s * w * 0.8, p2 - d * blade_len * 0.08, p2 + d * blade_len * 0.04 - s * w * 0.5, p1 - s * w * 0.3]
            for k in range(1, 5):
                two(m, [pts[0], pts[k], pts[k + 1]], "#AEB1AA", nk.MATTE)
        else:
            two(m, [p0, p1 - s * w * 0.3, p1 + s * w], "#B9BCB6", nk.MATTE)
            two(m, [p1 - s * w * 0.3, p2, p2 + s * w * 0.18, p1 + s * w], "#B9BCB6", nk.MATTE)
            two(m, [p2 - d * ln * 0.12 + s * w * 0.02 - Vector((0, 0.01, 0)), p2 - Vector((0, 0.01, 0)), p2 + s * w * 0.18 - Vector((0, 0.01, 0)),
                    p2 - d * ln * 0.12 + s * w * 0.4 - Vector((0, 0.01, 0))], "#B4542E", nk.MATTE)


def tank(m, x, y, z, r, h, surface="paint_blue"):
    m.cyl((x, y, z + h / 2), r, h, surface, sides=12)
    for zz in (z + h * 0.25, z + h * 0.75):
        m.cyl((x, y, zz), r + 0.03, 0.06, "gunmetal", sides=12, cap=False)
    m.cyl((x, y, z + h + 0.08), r * 0.9, 0.16, surface, sides=12, top=r * 0.3)


def yard(m, x0, x1, y0, y1, colour="#4C4634"):
    flat(m, x0, y0, x1, y1, 0.012, colour)


def farmhouse_a():
    m = model("farmhouse_a", 301, grime=0.8)
    m.push((3.0, 2.5, 0))
    yard(m, -3.45, 3.45, -2.95, 2.95, "#453C30")
    # The old prefab, with a porch.
    m.box((-1.05, 0.55, 0.12), (4.5, 3.7, 0.24), "concrete", 0.04)
    m.box((-1.05, 0.55, 1.62), (4.2, 3.4, 2.8), "plaster", 0.04)
    y0, y1 = -1.15, 2.25
    gable(m, -3.15, 1.05, y0, y1, 3.02, 1.35, "corrugated_rust", "wood")
    for x, t in ((-2.45, 0.45), (-1.3, 0.45), (-0.15, 0.45)):
        yy, zz = on_slope(y0, y1, 3.02, 1.35, t, 0.17)
        solar(m, x, yy, zz, 1.05, 1.15, 38.4)
    m.window((-2.35, -1.18, 1.65), 1.15, 1.1, cells=(2, 2), lit=1.0)
    m.window((0.25, -1.18, 1.65), 0.8, 1.1, cells=(1, 2), lit=0.5)
    m.window((-3.18, 0.6, 1.65), 1.3, 1.0, facing="-x", cells=(2, 1), lit=0.6)
    door(m, -0.95, -1.17, 0.24)
    lamp(m, -0.2, -1.15, 2.2, size=1.1)
    m.pool((-0.6, -1.9, 0), 3.4, "warm", 0.28)
    # Porch: boards, posts and a patched awning.
    m.box((-1.3, -1.6, 0.2), (3.5, 0.9, 0.12), "wood", 0.02)
    m.box((-1.3, -1.65, 2.72), (3.8, 1.15, 0.06), "corrugated_green", 0.01, turn=(10, 0, 0))
    for x in (-3.0, 0.4):
        m.box((x, -2.02, 1.4), (0.11, 0.11, 2.5), "wood", 0.015)
    m.box((-2.35, -1.7, 0.45), (0.9, 0.36, 0.38), "wood", 0.02)
    for x in (-2.65, -2.35, -2.05):
        blob(m, (x, -1.7, 0.73), (0.16, 0.14, 0.15), BUSH, 0.3)
    # A container bolted on the side, with a glasshouse grown on its roof.
    m.box((2.2, 0.35, 1.3), (2.2, 4.3, 2.6), "corrugated_blue", 0.05)
    for y in (-1.82, 2.52):
        for x in (1.14, 3.26):
            m.box((x, y, 1.3), (0.14, 0.1, 2.66), "gunmetal", 0.01)
    door(m, 2.55, -1.81, 0.0, "paint_orange", 0.8, 2.1)
    m.window((1.65, -1.83, 1.5), 0.55, 0.7, cells=(1, 1), lit=0.2)
    m.vent((3.32, 1.2, 1.9), (0.9, 0.5), "+x")
    m.fan_unit((3.3, -0.4, 1.3), 0.8, "+x")
    for y in (-1.2, 0.0, 1.2):
        for x in (1.25, 3.15):
            m.rod((x, y, 2.6), (x, y, 3.45), 0.03, "galv", 5)
        m.rod((1.25, y, 3.45), (2.2, y, 4.0), 0.03, "galv", 5)
        m.rod((2.2, y, 4.0), (3.15, y, 3.45), 0.03, "galv", 5)
        blob(m, (1.7, y, 2.85), (0.3, 0.4, 0.3), LEAF, 0.3)
        blob(m, (2.7, y + 0.3, 2.8), (0.28, 0.36, 0.25), BUSH, 0.3)
    for a, b in (((1.25, 3.45), (2.2, 4.0)), ((2.2, 4.0), (3.15, 3.45)), ((1.25, 3.45), (1.25, 3.45))):
        m.rod((a[0], -1.2, a[1]), (a[0], 1.2, a[1]), 0.025, "galv", 4)
    m.quad((2.2, -0.0, 4.0), (3.15, -0.0, 3.45), (3.15, 1.2, 3.45), (2.2, 1.2, 4.0), "glass", True)
    m.quad((1.25, 1.2, 2.62), (3.15, 1.2, 2.62), (3.15, 1.2, 3.45), (1.25, 1.2, 3.45), "glass", True)
    m.box((2.2, -1.1, 3.55), (1.5, 0.08, 0.06), "glow:green*2", 0)
    m.halo((2.2, -1.25, 3.2), 2.0, "green", 0.14)
    # Power: a little turbine on the gable and a battery shed; water off the roof.
    turbine(m, -2.9, 1.0, 3.6, 2.3, 1.25, (100, 220, 340), mast_r=0.05)
    m.box((0.2, 1.6, 4.5), (0.4, 0.4, 1.1), "brick_dark", 0.02)
    m.cyl((0.2, 1.6, 5.12), 0.13, 0.2, "gunmetal", sides=8)
    tank(m, -3.0, -2.45, 0, 0.42, 1.2)
    m.pipe([(-3.0, -2.45, 1.45), (-3.0, -2.2, 1.9), (-3.15, -1.45, 3.0)], 0.04, "galv", 6)
    m.cable((-2.9, 1.0, 4.2), (1.2, -1.75, 2.6), 0.5, 0.018, 2)
    m.cable((1.2, -1.6, 2.6), (-0.3, -1.2, 2.9), 0.15, 0.015)
    m.junction_box((1.45, -1.83, 1.9), led="green")
    m.sign("poster_union", (3.33, 0.6, 1.1), width=0.6, facing="+x", housing=None, power=0)
    scrub(m, [(3.2, -2.5), (0.9, -2.6), (-3.2, 2.7), (2.4, 2.8)], 0.45)
    m.light((-0.6, -1.9, 2.1), "warm", 1.5, 6.0)
    return m.pop()


def farmhouse_b():
    m = model("farmhouse_b", 307, grime=0.8)
    m.push((3.5, 2.5, 0))
    yard(m, -3.95, 3.95, -2.95, 2.95, "#453C30")
    # Two containers stacked askew: home below, the watch room above.
    m.box((-0.5, 0.6, 1.3), (4.8, 2.6, 2.6), "corrugated_rust", 0.05)
    m.box((-1.3, 0.85, 3.92), (3.8, 2.5, 2.55), "corrugated_ochre", 0.05)
    for x in (-2.9, 1.9):
        m.box((x, -0.72, 1.3), (0.14, 0.1, 2.66), "gunmetal", 0.01)
    for x in (-3.18, 0.58):
        m.box((x, -0.42, 3.92), (0.13, 0.1, 2.6), "gunmetal", 0.01)
    m.window((-1.7, -0.73, 1.55), 1.6, 1.05, cells=(3, 1), lit=1.0)
    m.window((-2.2, -0.43, 4.0), 1.1, 1.0, cells=(2, 2), lit=0.7)
    m.window((-0.4, -0.43, 4.0), 1.1, 1.0, cells=(2, 2), lit=0.2)
    m.window((0.62, 0.9, 4.0), 1.1, 0.9, facing="+x", cells=(2, 1), lit=0.6)
    door(m, 0.35, -0.72, 0.0, "paint_red", 0.95, 2.2)
    lamp(m, 1.15, -0.7, 2.0, size=1.1)
    m.pool((0.7, -1.7, 0), 3.4, "warm", 0.28)
    m.box((0.4, -1.0, 2.42), (1.9, 0.75, 0.05), "tarp_green", 0.01, turn=(14, 0, 0))
    # Stair up the side to the roof deck, and a rail along it.
    for i in range(10):
        m.box((3.2 - i * 0.16, -1.0, 0.25 + i * 0.25), (0.34, 0.75, 0.06), "galv", 0)
    m.rod((3.3, -1.38, 0.2), (1.75, -1.38, 2.6), 0.05, "gunmetal", 5)
    m.rod((3.3, -1.36, 1.15), (1.75, -1.36, 3.55), 0.025, "galv", 4)
    for t in (0.0, 0.5, 1.0):
        x, z = 3.3 - 1.55 * t, 0.2 + 2.4 * t
        m.rod((x, -1.36, z), (x, -1.36, z + 0.95), 0.022, "galv", 4)
    for x in (0.75, 1.85):
        m.rod((x, -0.65, 2.6), (x, -0.65, 3.55), 0.025, "galv", 4)
    m.rod((0.65, -0.65, 3.55), (1.85, -0.65, 3.55), 0.025, "galv", 4)
    tank(m, 1.3, 1.2, 2.6, 0.55, 1.1, "paint_teal")
    # Mono-pitch roof of panels on the top box.
    m.box((-1.3, 0.75, 5.45), (4.2, 3.0, 0.08), "corrugated_blue", 0.01, turn=(12, 0, 0))
    for i, x in enumerate((-2.6, -1.3, 0.0)):
        solar(m, x, 0.62, 5.56, 1.15, 1.9, 12)
    # A lean-to glasshouse on the end, warm with seedlings.
    m.box((2.9, 0.9, 0.3), (1.95, 2.9, 0.6), "brick", 0.03)
    for y in (-0.5, 0.45, 1.4, 2.3):
        m.rod((3.85, y, 0.6), (3.85, y, 1.7), 0.03, "galv", 5)
        m.rod((3.85, y, 1.7), (1.95, y, 2.55), 0.03, "galv", 5)
    for x, z in ((3.85, 1.7), (2.9, 2.12), (1.95, 2.55)):
        m.rod((x, -0.5, z), (x, 2.3, z), 0.025, "galv", 4)
    m.quad((3.85, 0.45, 1.7), (3.85, 2.3, 1.7), (1.95, 2.3, 2.55), (1.95, 0.45, 2.55), "glass", True)
    m.quad((1.95, 2.3, 0.6), (3.85, 2.3, 0.6), (3.85, 2.3, 1.7), (1.95, 2.3, 2.55), "glass", True)
    for x in (2.4, 3.35):
        for y in (-0.15, 0.6, 1.35):
            blob(m, (x, y, 0.82), (0.3, 0.3, 0.3), LEAF if y > 0 else BUSH, 0.3)
    m.box((2.9, -0.5, 1.72), (1.5, 0.07, 0.05), "glow:green*2", 0)
    m.halo((2.9, -0.65, 1.3), 1.8, "green", 0.16)
    # Its own wind: a tall mast, stayed with wire.
    m.box((-3.45, -1.7, 0.12), (0.5, 0.5, 0.24), "concrete", 0.04)
    turbine(m, -3.45, -1.7, 0.1, 6.6, 1.5, (80, 200, 320), mast_r=0.07)
    for x, y in ((-3.9, -2.8), (-3.9, 0.2), (-2.4, -1.7)):
        m.rod((-3.45, -1.7, 4.4), (x, y, 0.05), 0.01, "galv", 3)
    m.cable((-3.4, -1.65, 4.0), (-2.9, -0.7, 2.5), 0.3, 0.018, 2)
    # Washing, a bench, a crate of jars.
    m.cable((-2.95, -1.0, 2.35), (-0.9, -1.0, 2.45), 0.14, 0.008)
    for x, c in ((-2.5, "cloth_red"), (-1.9, "cloth_cream"), (-1.35, "tarp_blue")):
        m.quad((x - 0.2, -1.0, 1.72), (x + 0.2, -1.0, 1.75), (x + 0.2, -1.0, 2.28), (x - 0.2, -1.0, 2.27), c, True)
    m.box((-1.6, -1.6, 0.42), (1.3, 0.35, 0.07), "wood", 0.01)
    for x in (-2.1, -1.1):
        m.box((x, -1.6, 0.2), (0.1, 0.3, 0.4), "gunmetal", 0)
    m.sign("graffiti_3", (-0.55, -0.73, 0.85), width=0.9, housing=None, power=0)
    m.fan_unit((-2.93, 1.2, 1.6), 0.9, "-x")
    scrub(m, [(3.7, -2.4), (1.0, -2.7), (-2.0, -2.6), (-3.7, 2.6), (3.6, 2.7)], 0.45)
    m.light((0.7, -1.5, 2.0), "warm", 1.5, 6.0)
    return m.pop()


def barn():
    m = model("barn", 311, grime=0.8)
    m.push((4.0, 3.0, 0))
    yard(m, -4.45, 4.45, -3.45, 3.45, "#453C30")
    n = 12
    arc = [(4.15, 0.0), (4.15, 1.6)]
    for k in range(1, n):
        a = k * math.pi / n
        arc.append((4.15 * math.cos(a), 1.6 + 3.5 * math.sin(a) ** 0.85))
    arc += [(-4.15, 1.6), (-4.15, 0.0)]
    lengths = ((-2.7, -0.7), (-0.7, 1.2), (1.2, 3.2))
    for i, ((xa, za), (xb, zb)) in enumerate(zip(arc, arc[1:])):
        for j, (y0, y1) in enumerate(lengths):
            surface = "corrugated_rust" if (i * 3 + j * 5) % 7 < 3 else ("corrugated" if (i + j) % 5 else "corrugated_green")
            if i in (6, 7) and j == 1:
                surface = "glass"  # a skylight of salvaged panes
            m.quad((xa, y0, za), (xa, y1, za), (xb, y1, zb), (xb, y0, zb), surface)
    for y in (-2.72, 3.22):
        for (xa, za), (xb, zb) in zip(arc, arc[1:]):
            m.rod((xa * 1.01, y, za + 0.03), (xb * 1.01, y, zb + 0.03), 0.07, "gunmetal", 5, cap=False)
    for y, flip in ((-2.62, False), (3.12, True)):
        pts = [(x * 0.99, y, z * 0.99) for x, z in arc]
        for a, b in zip(pts, pts[1:]):
            ring = [(0, y, 0.0), b, a]
            tri(m, ring[::-1] if flip else ring, "#7A6248", nk.WOOD)
    for x in (-3.3, -2.5, 2.5, 3.3):
        m.box((x, -2.66, 1.5), (0.09, 0.07, 3.0), "rust", 0)
    # The big door, one leaf slid half off its rail; lamp light and bales inside.
    m.box((0.0, -2.66, 1.55), (3.0, 0.04, 3.1), "black", 0)
    m.box((-1.65, -2.76, 1.55), (1.6, 0.09, 3.1), "wood", 0.02)
    m.box((1.95, -2.82, 1.55), (1.6, 0.09, 3.1), "wood", 0.02, turn=(0, 3, 0))
    for x, roll in ((-1.65, 0), (1.95, 3)):
        for a in (-28, 28):
            m.box((x, -2.86, 1.55), (0.1, 0.04, 3.0), "gunmetal", 0, turn=(0, a + roll, 0))
    m.box((0.15, -2.78, 3.2), (5.4, 0.12, 0.12), "gunmetal", 0.02)
    for x, z in ((-0.25, 0.3), (0.5, 0.3), (0.12, 0.85)):
        m.box((x, -2.72, z), (0.7, 0.14, 0.52), "#A88E4E", 0.05)
    lamp(m, 0.55, -2.68, 2.55, "amber", 1.3)
    m.halo((0.3, -2.75, 1.4), 2.4, "amber", 0.13)
    m.pool((0.2, -3.6, 0), 3.8, "amber", 0.26)
    # Loft hatch, hoist beam and block.
    m.box((0, -2.68, 4.05), (1.1, 0.07, 0.95), "wood", 0.02)
    m.window((0, -2.73, 4.05), 0.8, 0.65, cells=(2, 1), light="amber", lit=0.8)
    m.box((0, -3.1, 4.9), (0.14, 1.0, 0.16), "gunmetal", 0.02)
    m.rod((0, -3.5, 4.85), (0, -3.5, 3.6), 0.012, "rubber", 4)
    m.box((0, -3.5, 3.5), (0.16, 0.12, 0.2), "paint_yellow", 0.02)
    m.sign("shop_parts", (-2.95, -2.7, 2.6), width=1.4, power=0.7)
    m.sign("poster_kestrel", (3.0, -2.68, 1.5), width=0.7, housing=None, power=0)
    # Gear against the walls, vents on the ridge.
    for y in (-1.2, 1.4):
        m.cyl((0, y, 5.2), 0.32, 0.34, "galv", sides=10)
        m.cyl((0, y, 5.45), 0.45, 0.18, "gunmetal", sides=10, top=0.05)
    tank(m, -3.85, -3.05, 0, 0.36, 1.0, "paint_orange")
    tyre(m, (3.55, -2.95, 0.55), 0.55, 0.12)
    tyre(m, (4.0, -3.2, 0.4), 0.4, 0.1)
    m.pipe([(3.9, -2.7, 0.0), (3.9, -2.7, 1.9), (3.3, -2.7, 3.6)], 0.05, "rust", 6)
    scrub(m, [(-4.3, -3.2), (-2.4, -3.3), (2.7, -3.3), (4.3, -2.6)], 0.5)
    return m.pop()


def greenhouse():
    m = model("greenhouse", 313, grime=0.6)
    m.push((3.5, 2.0, 0))
    m.box((0, 0, 0.06), (7.9, 4.9, 0.12), "concrete_dark", 0.02)
    w, d, eave, ridge = 3.8, 2.25, 2.3, 3.6
    for y, h in ((-d, 0.42), (d, 0.75)):
        for x0, x1 in ((-w, -0.65), (0.65, w)):
            m.box(((x0 + x1) / 2, y, h / 2 + 0.1), (x1 - x0, 0.2, h), "brick", 0.02)
    m.box((0, d, 0.47), (1.3, 0.2, 0.75), "brick", 0.02)
    for x in (-w, w):
        m.box((x, 0, 0.35), (0.2, 2 * d, 0.5), "brick", 0.02)
    xs = [-w + i * (2 * w / 6) for i in range(7)]
    for x in xs:
        for y in (-d, d):
            m.rod((x, y, 0.1), (x, y, eave), 0.045, "galv", 5)
            m.rod((x, y, eave), (x, 0, ridge), 0.04, "galv", 5)
    for y, z in ((-d, eave), (d, eave), (0, ridge), (-d / 2, (eave + ridge) / 2), (d / 2, (eave + ridge) / 2), (-d, 1.55), (d, 1.55)):
        if y == -d and z == 1.55:
            for a, b in ((-w, -0.65), (0.65, w)):
                m.rod((a, y, z), (b, y, z), 0.028, "galv", 4)
        else:
            m.rod((-w, y, z), (w, y, z), 0.035, "galv", 4)
    # Glass where it survives: the back, the back slope and the ends. The front stands open to the eye.
    for i, (a, b) in enumerate(zip(xs, xs[1:])):
        if i != 4:
            m.quad((a, d, 0.85), (b, d, 0.85), (b, d, eave), (a, d, eave), "#547078", True)
        if i not in (1, 4):
            m.quad((a, d, eave), (b, d, eave), (b, d / 2, (eave + ridge) / 2), (a, d / 2, (eave + ridge) / 2), "#547078", True)
        if i == 5:
            m.quad((a, -d, eave), (b, -d, eave), (b, -d / 2, (eave + ridge) / 2), (a, -d / 2, (eave + ridge) / 2), "#547078", True)
    m.quad((xs[4], d - 0.1, 0.85), (xs[5], d - 0.3, 0.9), (xs[5], d - 0.1, 1.4), (xs[4], d, 1.9), "tarp_blue", True)
    for x in (-w, w):
        m.quad((x, 0, eave), (x, d, eave), (x, d, eave + 0.02), (x, 0, ridge), "#547078", True)
        m.rod((x, -d, eave), (x, d, eave), 0.035, "galv", 4)
    # Beds, stakes and what grows in them.
    for x in (-2.35, 2.35):
        for y in (-1.15, 0.95):
            m.box((x, y, 0.37), (2.5, 0.9, 0.5), "wood", 0.03)
            m.box((x, y, 0.63), (2.36, 0.76, 0.05), "soil", 0)
            for i in range(5):
                px = x - 0.92 + i * 0.46 + m.rng.uniform(-0.05, 0.05)
                tall = y > 0
                r = m.rng.uniform(0.19, 0.27)
                blob(m, (px, y, 0.8 + (0.3 if tall else 0)), (r, r, r * (2.0 if tall else 0.9)), ("#9BBE62", "#66884A", "#35503A"), 0.35)
                if tall:
                    m.rod((px, y, 0.65), (px, y, 1.75), 0.015, "wood", 3)
                    if i % 2:
                        gem(m, (px + 0.08, y - 0.24, 1.0), 0.06, "plastic_red", 1.0)
    # Grow bars on chains, the pump, the barrel, the keeper's terminal.
    for x in (-2.35, 2.35):
        for y in (-1.15, 0.95):
            m.box((x, y, 2.06), (2.2, 0.22, 0.09), "gunmetal", 0.02)
            m.box((x, y, 2.0), (2.05, 0.14, 0.03), "glow:violet*4", 0)
            for s in (-0.9, 0.9):
                m.rod((x + s, y, 2.1), (x + s, y * 0.9, 2.75), 0.008, "black", 3)
        m.pool((x, -0.1, 0.14), 3.4, "violet", 0.3)
        m.halo((x, -1.3, 1.5), 2.4, "violet", 0.2)
    door(m, -0.62, -d - 0.02, 0.1, "paint_teal", 0.04, 2.1)
    m.box((-1.05, -d - 0.45, 1.05), (0.75, 0.07, 2.0), "paint_teal", 0.02, turn=(0, 0, 38))
    tank(m, 0.0, 1.55, 0.1, 0.45, 1.3)
    m.pipe([(0.0, 1.1, 0.5), (0.0, 0.2, 0.2), (-1.0, 0.2, 0.2)], 0.05, "copper", 6)
    m.box((0.4, -d - 0.02, 1.0), (0.12, 0.12, 1.8), "gunmetal", 0.01)
    m.sign("screen_bars", (0.4, -d - 0.09, 1.55), width=0.42, power=1.1, depth=0.08)
    m.box((0.0, -d - 0.08, 2.45), (0.5, 0.04, 0.28), "paint_white", 0.01)
    for x in (-0.09, 0.09):
        m.box((x, -d - 0.11, 2.45), (0.07, 0.01, 0.17), "paint_black", 0)
    m.box((3.25, -2.35, 0.35), (0.6, 0.25, 0.45), "plastic_black", 0.03)
    m.cable((3.25, -2.35, 0.55), (3.8, -2.25, 2.3), -0.1, 0.02)
    m.box((3.25, -2.49, 0.45), (0.04, 0.02, 0.04), "pulse:green*3", 0)
    scrub(m, [(-3.7, -2.4), (-2.0, -2.4), (2.0, -2.4), (3.8, 0.3)], 0.32)
    m.light((0, -0.3, 2.1), "violet", 2.2, 6.5)
    return m.pop()


def grain_elevator():
    """The co-op's elevator, 9 x 10: four concrete silos about a work tower, stairs and lit catwalks, a head house with
    somebody still up there, and the emblem. The camera cuts the top, so the story is in the first twelve metres."""
    m = nk.Model("grain_elevator", 414)
    m.push((4.0, 4.5, 0))
    m.box((0, 0, 0.15), (8.9, 9.9, 0.3), "concrete_dark", 0.05)
    # Silos, two a side, with their hoops and the rust that ran off them.
    for x in (-2.85, 2.85):
        for y in (-1.35, 1.9):
            m.cyl((x, y, 8.4), 1.55, 16.2, "concrete", sides=18)
            for z in (0.7, 4.0, 7.6, 11.2, 14.8):
                m.cyl((x, y, z), 1.6, 0.16, "rust" if z in (4.0, 11.2) else "gunmetal", sides=18, cap=False)
            m.cyl((x, y, 17.2), 1.62, 1.4, "corrugated_rust", sides=18, top=0.3)
        for i in range(9):
            a = math.radians(-90 + m.rng.uniform(-55, 55))
            z = m.rng.choice((4.0, 7.6, 11.2, 14.8))
            long = m.rng.uniform(0.8, 2.6)
            m.box((x + 1.56 * math.cos(a), -1.35 + 1.56 * math.sin(a), z - long / 2), (m.rng.uniform(0.07, 0.2), 0.03, long),
                  "rust", 0, turn=(0, 0, math.degrees(a) + 90))
    # The work tower, the head house and the beacon.
    m.box((0, 0.35, 9.6), (2.9, 4.5, 18.6), "concrete", 0.08)
    for z in (6.2, 12.4):
        m.box((0, 0.35, z), (3.0, 4.6, 0.18), "gunmetal", 0.02)
    m.box((0, 0.3, 20.7), (5.0, 4.4, 3.6), "corrugated", 0.06)
    for y in (-1.95, 2.55):
        m.box((0, y, 22.5), (5.2, 0.14, 0.2), "rust", 0)
    m.box((0, 0.3, 22.9), (5.3, 4.8, 0.5), "corrugated_rust", 0.1, taper=0.7)
    m.window((0, -1.92, 21.1), 4.0, 1.3, cells=(4, 1), lit=0.95)
    for x, f in ((-2.52, "-x"), (2.52, "+x")):
        m.window((x, 0.3, 21.1), 3.0, 1.0, facing=f, cells=(3, 1), lit=0.7)
    m.rod((0, 0.3, 23.1), (0, 0.3, 24.6), 0.07, "galv")
    m.ball((0, 0.3, 24.7), 0.17, "pulse:red*6", 8, 6)
    m.halo((0, 0.1, 24.7), 1.8, "red", 0.45)
    # Galleries along the silo tops.
    for x in (-2.85, 2.85):
        m.box((x, 0.3, 17.95), (1.1, 4.6, 0.8), "corrugated_blue", 0.04)
    # Catwalks across the front, railed and lamped.
    for z in (5.0, 10.6):
        m.box((0, -3.35, z), (8.6, 0.8, 0.12), "gunmetal", 0.01)
        for k in range(9):
            x = -4.25 + k * 1.0625
            m.rod((x, -3.72, z), (x, -3.72, z + 0.95), 0.028, "galv", 4)
        m.rod((-4.25, -3.72, z + 0.95), (4.25, -3.72, z + 0.95), 0.04, "paint_yellow", 4)
        m.box((0, -3.76, z - 0.04), (8.5, 0.03, 0.06), "glow:amber*3", 0)
        for x in (-3.9, -1.5, 1.5, 3.9):
            m.box((x, -3.05, z + 1.5), (0.22, 0.14, 0.16), "glow:warm*5", 0)
            m.halo((x, -3.2, z + 1.5), 1.3, "warm", 0.3)
        for x in (-2.85, 2.85):
            m.rod((x, -2.8, z - 1.1), (x, -3.65, z - 0.06), 0.05, "rust", 4)
    # Stairs up both sides to the first walk, a ladder on to the second.
    for s in (-1, 1):
        for k in range(15):
            x = s * (1.55 + 2.6 * (1 - k / 14))
            z = 0.3 + (k + 1) * 0.31
            m.box((x, -3.95, z), (0.3, 0.62, 0.07), "galv", 0)
        m.rod((s * 4.15, -4.28, 1.3), (s * 1.55, -4.28, 5.9), 0.035, "paint_yellow", 4)
        m.rod((s * 4.15, -4.28, 0.3), (s * 4.15, -4.28, 1.3), 0.035, "galv", 4)
        for dx in (-0.2, 0.2):
            m.rod((s * 3.9 + dx, -3.0, 5.0), (s * 3.9 + dx, -3.0, 11.6), 0.028, "galv", 4)
        for k in range(16):
            m.rod((s * 3.9 - 0.2, -3.0, 5.4 + k * 0.38), (s * 3.9 + 0.2, -3.0, 5.4 + k * 0.38), 0.016, "galv", 4)
    # The emblem, the loading door and its hood.
    m.box((0, -1.94, 7.9), (2.8, 0.06, 2.8), "plaster", 0.02)
    m.sign("coop_emblem", (0, -1.99, 7.9), width=2.6, housing=None, power=0.15)
    m.box((0, -1.93, 1.75), (2.2, 0.1, 2.9), "black", 0)
    m.box((0, -1.98, 2.55), (1.95, 0.05, 1.1), "corrugated_rust", 0)
    m.box((0, -1.97, 1.0), (1.95, 0.03, 1.4), "glow:warm*2", 0)
    for x in (-0.55, 0.15, 0.6):
        m.box((x, -2.05, 0.55 + 0.1 * abs(x)), (0.45, 0.2, 0.5), "cloth_cream", 0.12)
    m.box((0, -2.4, 3.55), (2.8, 1.0, 0.1), "corrugated_rust", 0, turn=(14, 0, 0))
    m.box((0, -2.2, 3.28), (0.7, 0.12, 0.14), "glow:warm*5", 0)
    m.halo((0, -2.4, 3.1), 2.0, "warm", 0.3)
    m.pool((0, -3.6, 0.3), 5.5, "warm", 0.3)
    # The conveyor bridge from the yard up to the gallery, and the spout down to the siding.
    for a, b, r in (((4.25, 4.6, 0.6), (2.85, 2.6, 17.6), 0.34), ((-0.9, -2.0, 14.6), (-3.6, -4.5, 6.8), 0.2)):
        m.pipe([a, b], r, "corrugated_ochre" if r > 0.3 else "galv", 8, joints=False)
    for t in (0.25, 0.55):
        x, y, z = 4.25 - 1.4 * t, 4.6 - 2.0 * t, 0.6 + 17.0 * t
        m.rod((x + 0.15, y + 0.3, 0.3), (x, y, z), 0.07, "rust", 4)
    m.light((0, -3.4, 3.0), "warm", 2.6, 11.0)
    m.light((0, -5.0, 8.4), "warm", 1.3, 9.0)
    return m.pop()


# -- the suburbs: one house, sold three times over ----------------------------------------------------------------------
def siding(m, x0, x1, y, z0, z1, colour="#2C3234"):
    z = z0 + 0.3
    while z < z1:
        m.box(((x0 + x1) / 2, y - 0.012, z), (x1 - x0, 0.012, 0.025), colour, 0)
        z += 0.34


def lawn(m, dead="#7E7047"):
    yard(m, -3.95, 3.95, -3.45, 3.45, "#4F4632")
    for y in (-3.15, -2.6, -2.05):
        m.box((-0.3, y, 0.035), (0.85, 0.42, 0.04), "concrete", 0, turn=(0, 0, m.rng.uniform(-5, 5)))
    for i in range(18):
        x, y = m.rng.uniform(-3.7, 3.7), m.rng.uniform(-3.3, -1.9)
        if abs(x + 0.3) > 0.7:
            tuft(m, x, y, 3, 0.16, 0.11, "#5C5034", dead, 0.05)


def mailbox_drone(m, x, y, colour, flag="paint_red", downed=False):
    """The Home Owners' Delight mailbox: a post, a box and its own little drone."""
    m.box((x, y, 0.55), (0.09, 0.09, 1.1), "paint_white", 0.01)
    m.box((x, y, 1.2), (0.42, 0.56, 0.26), colour, 0.06)
    m.cyl((x, y, 1.33), 0.21, 0.56, colour, "y", 10)
    m.box((x, y - 0.29, 1.2), (0.3, 0.02, 0.2), "galv", 0)
    m.box((x + 0.23, y - 0.05, 1.45), (0.02, 0.16, 0.14), flag, 0)
    z = 0.1 if downed else 1.82
    dx = x + (0.55 if downed else 0.0)
    m.box((dx, y, z), (0.22, 0.22, 0.12), "composite", 0.04)
    for sx in (-1, 1):
        for sy in (-1, 1):
            m.rod((dx, y, z), (dx + sx * 0.22, y + sy * 0.18, z + 0.04), 0.015, "gunmetal", 4)
            m.cyl((dx + sx * 0.22, y + sy * 0.18, z + 0.07), 0.11, 0.012, "paint_grey", sides=8)
    if not downed:
        m.box((dx, y - 0.12, z), (0.05, 0.02, 0.04), "pulse:cyan*3", 0)
        m.rod((x, y, 1.53), (dx, y, z - 0.06), 0.012, "galv", 4)


def shell(m, body, trim, windows, lit_door=True, roof="paint_red", caved=False):
    """The catalogue house: gabled box left, garage right, two windows and a door. `windows` is the share lit in each."""
    m.box((-1.0, 0.6, 0.1), (4.9, 3.9, 0.2), "concrete", 0.04)
    m.box((-1.0, 0.6, 1.6), (4.6, 3.6, 2.8), body, 0.04)
    siding(m, -3.3, 1.3, -1.2, 0.2, 3.0)
    for x in (-3.3, 1.3):
        m.box((x, -1.2, 1.6), (0.13, 0.08, 2.82), trim, 0.01)
    y0, y1 = -1.2, 2.4
    if caved:
        gable(m, -3.3, -0.85, y0, y1, 3.0, 1.45, roof, body, 0.3)
    else:
        gable(m, -3.3, 1.3, y0, y1, 3.0, 1.45, roof, body, 0.3)
    for i, lit in enumerate(windows):
        x = -2.4 if i == 0 else 0.35
        m.window((x, -1.23, 1.6), 1.25, 1.1, cells=(2, 2), lit=lit)
        m.box((x, -1.3, 0.98), (1.45, 0.16, 0.07), trim, 0.01)
        for s in (-1, 1):
            m.box((x + s * 0.82, -1.25, 1.6), (0.24, 0.05, 1.18), trim, 0.01)
    door(m, -1.0, -1.22, 0.2, trim)
    m.halo((-1.0, -1.45, 2.3), 2.6, "warm", 0.14)
    m.box((-1.0, -1.45, 2.72), (1.6, 0.6, 0.09), trim, 0.02, turn=(12, 0, 0))
    # Garage.
    m.box((2.55, 0.3, 1.25), (2.5, 3.0, 2.5), body, 0.04)
    m.box((2.55, 0.3, 2.57), (2.75, 3.3, 0.14), "gunmetal", 0.02)
    siding(m, 1.35, 3.75, -1.2, 2.25, 2.5)
    m.box((2.55, -1.22, 1.05), (2.0, 0.05, 2.1), "paint_white", 0.01)
    for z in (0.45, 0.95, 1.45, 1.95):
        m.box((2.55, -1.255, z), (1.96, 0.012, 0.03), "paint_grey", 0)
    m.box((-2.8, 1.6, 4.4), (0.45, 0.45, 1.2), "brick", 0.03)


def shingles(m, xs, lost=()):
    """Solar shingles on the front slope."""
    a = math.degrees(math.atan2(1.45, 1.8))
    for row, t in enumerate((0.3, 0.68)):
        for i, x in enumerate(xs):
            if (row, i) in lost:
                continue
            y, z = on_slope(-1.2, 2.4, 3.0, 1.45, t, 0.16)
            solar(m, x, y, z, 0.86, 0.78, a)


def suburb_a():
    """Mint. Boarded and sandbagged, a lookout nailed to the garage."""
    m = model("suburb_a", 331, grime=0.7)
    m.push((3.5, 3.0, 0))
    lawn(m)
    shell(m, "#A6D6BC", "#E4DEC4", (0.0, 0.8))
    shingles(m, (-2.75, -1.8, -0.85, 0.1, 0.75), ((1, 1), (0, 3)))
    for z, roll in ((1.95, 8), (1.55, -12), (1.2, 4)):
        m.box((-2.4, -1.36, z), (1.55, 0.05, 0.2), "wood", 0.01, turn=(0, roll, 0))
    for row in range(3):
        for i in range(5 - row):
            m.box((-0.1 + i * 0.46 + row * 0.23, -1.75, 0.13 + row * 0.19), (0.44, 0.34, 0.2), "cloth_cream", 0.08)
    # The lookout: scaffold, plank floor, shield of road signs, a lamp.
    for x in (1.6, 3.5):
        for y in (-0.6, 1.2):
            m.rod((x, y, 2.6), (x, y, 4.0), 0.045, "galv", 5)
    m.box((2.55, 0.3, 4.0), (2.2, 2.1, 0.1), "wood", 0.02)
    m.box((2.1, -0.72, 4.42), (1.1, 0.07, 0.75), "paint_green", 0.01, turn=(0, 5, 0))
    m.box((3.2, -0.72, 4.35), (0.95, 0.07, 0.65), "paint_yellow", 0.01, turn=(0, -7, 0))
    m.sign("hazard", (3.2, -0.77, 4.4), width=0.7, housing=None, power=0)
    m.sign("way_market", (2.1, -0.77, 4.45), width=0.85, housing=None, power=0)
    for x in (1.6, 3.5):
        m.rod((x, 1.2, 4.0), (x, 1.2, 5.2), 0.04, "galv", 5)
    m.box((2.55, 0.9, 5.22), (2.3, 1.2, 0.05), "tarp_orange", 0.01, turn=(10, 0, 0))
    m.box((3.45, -0.6, 5.0), (0.24, 0.2, 0.18), "gunmetal", 0.03)
    m.box((3.45, -0.71, 5.0), (0.16, 0.02, 0.11), "glow:warm*4", 0)
    m.rod((3.45, -0.6, 4.0), (3.45, -0.6, 4.95), 0.03, "galv", 4)
    m.halo((3.45, -0.85, 5.0), 1.1, "warm", 0.25)
    for i in range(7):
        m.box((3.82, -0.9, 0.3 + i * 0.55), (0.04, 0.4, 0.04), "galv", 0)
    # Wire across the front.
    for x in (-3.8, -2.5, -1.2, 1.1, 2.4, 3.7):
        m.rod((x, -2.4, 0), (x, -2.4, 0.8), 0.035, "rust", 5)
    for a, b in ((-3.8, -1.2), (1.1, 3.7)):
        for z in (0.45, 0.72):
            m.cable((a, -2.4, z), (b, -2.4, z), 0.06, 0.012, 1, "galv")
    mailbox_drone(m, -1.35, -3.1, "#A6D6BC", downed=True)
    lamp(m, -0.3, -1.2, 2.2, size=0.9)
    m.pool((-0.6, -2.1, 0), 2.6, "warm", 0.2)
    m.sign("sticker_no", (-1.0, -1.3, 1.75), width=0.4, housing=None, power=0)
    scrub(m, [(-3.7, 2.8), (3.8, 2.4), (-3.6, -1.6)], 0.5)
    return m.pop()


def suburb_b():
    """Peach. The roof fell in years ago; a tree and a tarp have moved in."""
    m = model("suburb_b", 337, grime=0.7)
    m.push((3.5, 3.0, 0))
    lawn(m, "#8E7C4C")
    shell(m, "#E6AE96", "#AFCBD8", (0.0, 1.0), caved=True)
    shingles(m, (-2.75, -1.8), ((1, 1),))
    m.box((0.9, -0.3, 3.3), (1.3, 1.9, 0.1), "paint_red", 0.01, turn=(34, -22, 10))
    m.box((-0.3, 0.4, 3.1), (1.2, 1.5, 0.1), "paint_red", 0.01, turn=(-20, 26, -15))
    for x0, x1, z in ((-0.85, 0.4, 4.3), (-0.85, 1.3, 3.4)):
        m.rod((x0, 0.6, z), (x1, -0.9, z - 0.7), 0.06, "wood", 5)
    limb(m, [(0.3, 1.0, 0.2), (0.5, 0.9, 2.6), (0.25, 0.8, 4.4)], 0.2, 0.08, BARK, 6)
    for x, y, z, r in ((0.2, 0.7, 4.9, 0.9), (1.1, 0.5, 4.2, 0.65), (-0.5, 1.0, 4.3, 0.55)):
        limb(m, [(0.4, 0.9, 3.4), (x, y, z - 0.2)], 0.07, 0.025, BARK, 4)
        clump(m, (x, y, z), r, LEAF, 0.7, 6)
    m.quad((-3.45, -1.5, 3.05), (-1.9, -1.55, 3.0), (-1.8, -0.2, 4.2), (-3.45, -0.1, 4.28), "tarp_blue", True)
    for x, y in ((-3.3, -1.35), (-2.1, -1.4), (-2.3, -0.3)):
        m.box((x, y, 3.22 + (y + 1.4) * 0.82), (0.24, 0.3, 0.12), "brick", 0.02)
    m.box((-2.4, -1.34, 1.6), (1.4, 0.04, 1.2), "black", 0)
    m.quad((-3.0, -1.37, 1.0), (-2.45, -1.37, 1.05), (-2.75, -1.4, 2.2), (-3.05, -1.37, 2.15), "cloth_cream", True)
    m.sign("graffiti_0", (2.55, -1.27, 1.2), width=1.5, housing=None, power=0)
    m.sign("poster_missing", (1.15, -1.25, 1.5), width=0.3, housing=None, power=0)
    # A dead runabout on blocks in the drive.
    m.box((2.5, -2.4, 0.55), (1.9, 1.05, 0.45), "paint_teal", 0.16)
    m.box((2.35, -2.4, 0.98), (1.0, 0.95, 0.42), "paint_teal", 0.14)
    m.box((2.35, -2.89, 1.0), (0.8, 0.03, 0.26), "glass", 0)
    for x in (1.85, 3.15):
        m.box((x, -2.4, 0.16), (0.3, 0.9, 0.3), "concrete", 0.02)
    tyre(m, (3.15, -2.98, 0.5), 0.27, 0.07)
    tuft(m, 1.5, -2.6, 8, 0.6, 0.25, "#4A4A2E", "#9A8E58")
    mailbox_drone(m, -1.35, -3.1, "#E6AE96", "paint_yellow", downed=True)
    lamp(m, 0.0, -1.2, 2.25, "amber", 0.7)
    shrub(m, [(-3.3, -1.6, 0.35, 0.45), (-2.75, -1.65, 0.2, 0.3), (3.6, 2.2, 0.4, 0.4)], BUSH, 8)
    return m.pop()


def suburb_c():
    """Butter yellow, still pretending: shutters, cameras, its own power and a perfect plastic lawn square."""
    m = model("suburb_c", 347, grime=0.35)
    m.push((3.5, 3.0, 0))
    lawn(m)
    shell(m, "#EAD78C", "#9CCBC2", (1.0, 0.6))
    shingles(m, (-2.75, -1.8, -0.85, 0.1, 0.75))
    # Steel shutters half down.
    for x in (-2.4, 0.35):
        m.box((x, -1.34, 2.3), (1.42, 0.14, 0.22), "galv", 0.02)
        for i in range(2):
            m.box((x, -1.32, 2.1 - i * 0.16), (1.3, 0.04, 0.14), "gunmetal", 0)
    # The square of lawn that is still perfect, with its little fence.
    flat(m, -3.55, -3.2, -1.7, -1.9, 0.04, "#3F7A4A", nk.CLOTH)
    for i in range(7):
        for y in (-3.25, -1.85):
            m.box((-3.55 + i * 0.31, y, 0.24), (0.09, 0.05, 0.42), "paint_white", 0.01)
    for x in (-3.3, -2.0):
        flower(m, x, -2.9, 0.3, "#D46A8A", 0.09)
        flower(m, x + 0.25, -2.75, 0.24, "#E2B93A", 0.08)
    gnome(m, (-2.65, -2.45, 0.03), 0.8)
    # A welcome board that will not stop smiling.
    m.box((3.3, -2.9, 0.6), (0.1, 0.1, 1.2), "gunmetal", 0.01)
    m.sign("poster_concord", (3.3, -2.98, 1.45), width=0.75, power=1.1, depth=0.09)
    # Cameras, floodlight, generator, tank, mast.
    for x, y, z in ((-3.35, -1.35, 2.85), (3.7, -1.3, 2.75)):
        m.box((x, y - 0.05, z), (0.2, 0.32, 0.17), "composite", 0.03, turn=(20, 0, 0))
        m.box((x, y - 0.22, z - 0.07), (0.09, 0.02, 0.07), "pulse:red*4", 0)
    m.box((1.45, -1.32, 2.95), (0.4, 0.14, 0.24), "gunmetal", 0.03)
    m.box((1.45, -1.4, 2.93), (0.32, 0.02, 0.16), "glow:white*3", 0)
    m.halo((1.45, -1.55, 2.9), 1.0, "white", 0.2)
    m.pool((2.4, -2.3, 0), 3.0, "white", 0.14)
    tank(m, 3.2, 1.15, 2.64, 0.45, 0.9, "paint_white")
    m.rod((1.75, 1.5, 2.6), (1.75, 1.5, 5.4), 0.035, "galv", 5)
    for i, z in enumerate((5.35, 5.05, 4.75)):
        m.box((1.75, 1.5, z), (0.8 - i * 0.14, 0.03, 0.03), "galv", 0)
    m.box((3.55, -1.55, 0.35), (0.6, 0.5, 0.7), "paint_red", 0.05)
    m.vent((3.55, -1.82, 0.4), (0.4, 0.35))
    m.cable((3.5, -1.5, 0.7), (1.5, -1.3, 2.85), -0.15, 0.018)
    lamp(m, -0.3, -1.2, 2.2, size=0.8)
    m.pool((-0.6, -2.0, 0), 2.4, "warm", 0.2)
    mailbox_drone(m, -1.25, -3.1, "#EAD78C")
    shrub(m, [(-3.4, 2.9, 0.35, 0.4), (0.9, -1.5, 0.22, 0.26)], BUSH, 7)
    return m.pop()


# -- farm things ---------------------------------------------------------------------------------------------------------
def windpump():
    m = model("windpump", 353, grime=0.6)
    m.push((1.0, 1.0, 0))
    top = 9.8
    feet = [(-1.25, -1.25), (1.25, -1.25), (1.25, 1.25), (-1.25, 1.25)]
    at = lambda i, t: Vector((feet[i][0] * (1 - 0.82 * t), feet[i][1] * (1 - 0.82 * t), top * t))
    for i in range(4):
        m.box((feet[i][0], feet[i][1], 0.1), (0.4, 0.4, 0.2), "concrete", 0.04)
        m.rod(at(i, 0), at(i, 1), 0.065, "galv", 5)
    for level in (0.0, 0.27, 0.52, 0.76):
        for i in range(4):
            j = (i + 1) % 4
            m.rod(at(i, level + 0.24), at(j, level + 0.24), 0.028, "rust", 4)
            m.rod(at(i, level + (0.02 if (i + int(level * 4)) % 2 else 0.24)), at(j, level + (0.24 if (i + int(level * 4)) % 2 else 0.02)),
                  0.022, "gunmetal", 4)
    m.box((0, 0, top + 0.05), (0.75, 0.75, 0.1), "wood", 0.02)
    m.box((0, 0, top + 0.5), (0.4, 0.6, 0.45), "paint_red", 0.07)
    hub = Vector((0, -0.55, top + 0.62))
    m.cyl(hub, 0.2, 0.25, "gunmetal", "y", 8)
    spokes = 14
    for k in range(spokes):
        a = k * TAU / spokes
        if k in (4, 5):
            m.rod(hub, hub + Vector((math.cos(a), 0, math.sin(a))) * 1.0, 0.02, "rust", 4)
            continue
        p = lambda ang, r: hub + Vector((math.cos(ang) * r, -0.05, math.sin(ang) * r))
        two(m, [p(a - 0.05, 0.4), p(a + 0.05, 0.4), p(a + 0.17, 1.85), p(a - 0.13, 1.85)], "#A9ADA8" if k % 7 else "#A8552E", nk.MATTE)
    for r in (0.75, 1.65):
        for k in range(spokes):
            a, b = k * TAU / spokes, (k + 1) * TAU / spokes
            m.rod(hub + Vector((math.cos(a) * r, 0, math.sin(a) * r)), hub + Vector((math.cos(b) * r, 0, math.sin(b) * r)), 0.022, "galv", 3, cap=False)
    m.rod((0, 0.2, top + 0.55), (0, 1.7, top + 0.7), 0.04, "galv", 5)
    m.quad((0, 1.15, top + 0.35), (0, 2.15, top + 0.2), (0, 2.15, top + 1.45), (0, 1.15, top + 1.05), "paint_red", True)
    m.rod((0, 0, 0), (0, 0, top + 0.4), 0.03, "steel", 5)
    tank(m, 0.45, 0.45, 0, 0.6, 1.2, "corrugated")
    m.pipe([(0, 0, 1.5), (0.45, 0.45, 1.55)], 0.045, "copper", 6)
    m.box((-0.55, -0.75, 0.22), (1.1, 0.45, 0.38), "galv", 0.04)
    flat(m, -1.05, -0.92, -0.05, -0.58, 0.42, "#24484A", nk.GLASS)
    m.pipe([(0, 0, 0.8), (-0.4, -0.7, 0.75), (-0.4, -0.75, 0.55)], 0.035, "copper", 6)
    m.box((0, -0.45, 4.9), (0.16, 0.14, 0.18), "gunmetal", 0.02)
    m.box((0, -0.54, 4.9), (0.08, 0.02, 0.09), "pulse:amber*4", 0)
    scrub(m, [(-1.3, -0.3), (1.2, -0.8), (-0.9, 1.3), (1.3, 0.9)], 0.45)
    return m.pop()


def wind_turbine():
    m = model("wind_turbine", 359, grime=0.6)
    m.push((1.0, 1.0, 0))
    m.cyl((0, 0, 0.25), 1.35, 0.5, "concrete", sides=10)
    m.lathe((0, 0, 0.5), [(0.62, 0), (0.55, 3.0), (0.45, 8.0), (0.3, 16.5)], "composite", 10)
    for z in (3.5, 8.5, 13.0):
        m.lathe((0, 0, z), [(0.58 - z * 0.019, 0), (0.575 - z * 0.019, 0.3)], "rust", 10)
    turbine(m, 0, 0, 16.4, 1.1, 6.8, (88, 208, 328), broken=2, mast_r=0.28, width=0.19)
    m.box((0, 0.5, 18.0), (0.14, 0.14, 0.14), "pulse:red*6", 0)
    m.halo((0, 0.3, 18.05), 1.2, "red", 0.25)
    door(m, 0, -0.63, 0.5, "paint_grey", 0.62, 1.7)
    for i in range(34):
        m.box((0.0, 0.6 - i * 0.004, 0.9 + i * 0.4), (0.34, 0.05, 0.035), "galv", 0)
    m.box((0.95, -0.6, 0.95), (0.55, 0.4, 0.9), "paint_grey", 0.04)
    m.box((1.05, -0.81, 1.2), (0.05, 0.02, 0.05), "pulse:green*4", 0)
    m.sign("sticker_volt", (0.9, -0.815, 0.9), width=0.26, housing=None, power=0)
    m.cable((0.95, -0.4, 1.4), (0.35, -0.45, 3.0), -0.1, 0.03, 2)
    m.cable((1.1, -0.65, 0.55), (1.45, -1.4, 0.05), 0.0, 0.04)
    m.sign("graffiti_2", (0, -0.645, 3.0), width=0.8, housing=None, power=0)
    # The piece that came off.
    m.push((-0.5, -1.2, 0.56), (8, 0, 12))
    two(m, [(-0.8, -0.2, -0.02), (0.9, 0.05, 0.05), (1.2, 0.3, -0.02), (-0.5, 0.35, 0.02)], "#AEB1AA", nk.MATTE)
    m.pop()
    scrub(m, [(-1.3, -0.4), (1.3, 0.6), (-0.6, 1.35), (0.4, -1.35)], 0.5)
    return m.pop()


def silo_grain():
    m = model("silo_grain", 367, grime=0.8)
    m.push((1.5, 1.5, 0))
    m.box((0, 0, 0.1), (3.9, 3.9, 0.2), "concrete_dark", 0.03)
    for x, y, r, h, body, roof in ((-0.6, 0.45, 1.3, 5.6, "corrugated", "galv"), (1.15, -0.2, 0.75, 4.0, "corrugated_rust", "rust")):
        m.cyl((x, y, h / 2 + 0.2), r, h, body, sides=16)
        for k in range(1, 4):
            m.cyl((x, y, 0.2 + h * k / 3.6), r + 0.035, 0.07, "gunmetal", sides=16, cap=False)
        m.cyl((x, y, h + 0.55), r + 0.1, 0.7, roof, sides=16, top=r * 0.18)
        m.cyl((x, y, h + 1.0), r * 0.2, 0.22, "gunmetal", sides=8)
    for z in [0.5 + i * 0.32 for i in range(17)]:
        m.box((-0.95, -0.82 - 0.07, z), (0.34, 0.04, 0.035), "galv", 0)
    for x in (-1.13, -0.77):
        m.rod((x, -0.9, 0.2), (x, -0.9, 6.1), 0.025, "galv", 4)
    # The auger up to the big one, and a hopper feeding sacks.
    m.pipe([(0.2, -1.55, 0.6), (-0.4, -0.6, 6.1), (-0.6, 0.35, 6.7)], 0.13, "paint_yellow", 8)
    m.box((0.25, -1.55, 0.55), (0.6, 0.6, 0.45), "paint_yellow", 0.04)
    for x in (0.9, 1.6):
        for y in (-1.6, -1.1):
            m.rod((x, y, 0.2), (x, y, 1.4), 0.035, "galv", 4)
    m.cyl((1.25, -1.35, 1.6), 0.12, 0.6, "rust", sides=8, top=0.5)
    m.pipe([(1.25, -1.35, 1.9), (1.15, -0.95, 2.6)], 0.1, "rust", 8)
    for x, y, z, t in ((1.25, -1.35, 0.42, 0), (-1.55, -1.45, 0.42, 20), (-1.2, -1.65, 0.36, -30), (-1.4, -1.5, 0.82, 8)):
        m.box((x, y, z), (0.55, 0.36, 0.42), "cloth_cream", 0.13, turn=(0, 0, t))
    m.sign("hazard", (-0.2, -0.87, 1.5), width=0.8, housing=None, power=0, tilt=0)
    m.sign("poster_moss", (1.15, -0.97, 2.0), width=0.55, housing=None, power=0)
    lamp(m, -0.25, -0.86, 2.4, "amber", 1.1)
    m.pool((-0.3, -1.6, 0.2), 2.6, "amber", 0.22)
    m.box((1.15, -0.2, 5.4), (0.12, 0.12, 0.12), "pulse:green*4", 0)
    scrub(m, [(-1.8, 1.6), (1.75, 1.5), (-1.85, -0.6)], 0.5)
    return m.pop()


def scarecrow():
    """A retired service android, crucified on a fence post and still twitching one eye."""
    m = model("scarecrow", 373)
    m.rod((0, 0.08, 0), (0.03, 0.08, 1.9), 0.06, "wood", 6)
    m.rod((-0.78, 0.07, 1.55), (0.8, 0.07, 1.62), 0.04, "wood", 5)
    m.box((0.02, -0.03, 1.33), (0.42, 0.22, 0.52), "composite", 0.08, turn=(0, 4, 0))
    m.box((0.02, -0.15, 1.38), (0.2, 0.03, 0.2), "black", 0, turn=(0, 4, 0))
    m.box((0.05, -0.17, 1.4), (0.05, 0.02, 0.05), "pulse:amber*3", 0)
    m.box((0.02, -0.02, 0.99), (0.26, 0.18, 0.14), "gunmetal", 0.03)
    m.box((0.05, -0.03, 1.82), (0.27, 0.25, 0.3), "composite", 0.09, turn=(0, 14, 0))
    m.box((0.05, -0.16, 1.82), (0.22, 0.02, 0.09), "black", 0, turn=(0, 14, 0))
    m.box((-0.0, -0.18, 1.835), (0.055, 0.02, 0.05), "flicker:red*5", 0)
    m.halo((-0.0, -0.22, 1.835), 0.35, "red", 0.25)
    for s in (-1, 1):
        m.rod((s * 0.22, -0.02, 1.54), (s * 0.55, -0.01, 1.58), 0.05, "composite", 6)
        m.ball((s * 0.56, -0.01, 1.58), 0.06, "gunmetal", 6, 4)
        m.rod((s * 0.56, -0.01, 1.58), (s * 0.72, -0.01, 1.28 + 0.06 * s), 0.035, "gunmetal", 5)
        for k in range(3):
            m.cable((s * 0.72, -0.01, 1.28 + 0.06 * s), (s * (0.68 + 0.06 * k), -0.04, 1.02 + 0.05 * k + 0.06 * s), 0.02, 0.008, 1, "rubber", 3)
    # One leg left, one trailing wires; a straw hat and a rag of a coat.
    m.rod((-0.09, -0.03, 0.95), (-0.16, -0.08, 0.45), 0.055, "composite", 6)
    m.rod((-0.16, -0.08, 0.45), (-0.1, -0.06, 0.08), 0.04, "gunmetal", 5)
    for k in range(3):
        m.cable((0.1, -0.03, 0.95), (0.14 + 0.06 * k, -0.08, 0.5 - 0.07 * k), 0.0, 0.01, 1, ["rubber", "copper", "plastic_red"][k], 3)
    m.quad((-0.3, -0.16, 0.75), (-0.04, -0.17, 0.95), (-0.13, -0.16, 1.55), (-0.22, -0.1, 1.55), "cloth_red", True)
    m.quad((0.26, -0.1, 1.56), (0.16, -0.16, 1.55), (0.12, -0.17, 1.02), (0.34, -0.14, 0.82), "cloth_red", True)
    m.cyl((0.07, -0.03, 2.0), 0.3, 0.035, "#B99E5A", sides=10, turn=(0, 16, 0))
    m.cyl((0.1, -0.03, 2.09), 0.16, 0.16, "#A88E4E", sides=8, top=0.1, turn=(0, 16, 0))
    tuft(m, 0.1, -0.1, 6, 0.3, 0.2, "#4A3F2C", "#C0A668", 0.05)
    tuft(m, -0.2, 0.18, 5, 0.24, 0.15, "#4A3F2C", "#C0A668", 0.05)
    return m


def round_bale(m, x, y, z, r, w, turn):
    m.push((x, y, z), turn)
    m.cyl((0, 0, 0), r, w, "#A98F4C", "x", 10)
    for s in (-w * 0.28, w * 0.28):
        m.cyl((s, 0, 0), r + 0.015, 0.06, "#4E5B52", "x", 10, cap=False)
    for k, rr in enumerate((r * 0.72, r * 0.44, r * 0.18)):
        for s in (-1, 1):
            m.cyl((s * (w / 2 + 0.004 * (k + 1)), 0, 0), rr, 0.008, "#7E6832" if k % 2 == 0 else "#B89E5C", "x", 10)
    m.pop()


def hay_bales():
    m = model("hay_bales", 379)
    m.push((0.5, 0.5, 0))
    round_bale(m, -0.35, 0.3, 0.55, 0.55, 0.9, 62)
    round_bale(m, 0.5, 0.35, 0.55, 0.55, 0.85, 105)
    round_bale(m, 0.06, 0.34, 1.45, 0.48, 0.85, 80)
    for x, y, z, t in ((-0.3, -0.55, 0.22, 8), (0.5, -0.6, 0.22, -24), (-0.25, -0.55, 0.66, 26)):
        m.box((x, y, z), (0.78, 0.46, 0.43), "#B29956", 0.07, turn=(0, 0, t))
        for s in (-0.2, 0.2):
            a = math.radians(t)
            m.box((x + s * math.cos(a), y + s * math.sin(a), z), (0.04, 0.48, 0.45), "#4E5B52", 0, turn=(0, 0, t))
    m.rod((0.55, -0.3, 0.05), (0.8, 0.0, 1.45), 0.025, "wood", 5)
    for x in (0.73, 0.8, 0.87):
        m.rod((0.8, 0.0, 1.45), (x, 0.04, 1.75), 0.012, "steel", 4)
    scrub(m, [(-0.85, -0.6), (0.9, 0.0), (-0.7, 0.85)], 0.28)
    tuft(m, 0.1, -0.85, 8, 0.12, 0.25, "#6A5634", "#C0A668", 0.05)
    return m.pop()


def beehive_server():
    m = model("beehive_server", 383)
    for x in (-0.28, 0.28):
        for y in (-0.22, 0.22):
            m.rod((x, y, 0), (x, y, 0.36), 0.025, "galv", 5)
    m.box((0, 0, 0.72), (0.68, 0.56, 0.74), "paint_black", 0.04)
    for i in range(4):
        z = 0.45 + i * 0.17
        m.box((0, -0.29, z), (0.58, 0.03, 0.14), "paint_grey" if i != 2 else "#B98A2E", 0)
        if i != 2:
            m.box((0.22, -0.31, z), (0.03, 0.01, 0.03), "%s*3" % ("pulse:green" if i else "glow:amber"), 0)
            m.box((-0.08, -0.31, z), (0.26, 0.012, 0.035), "black", 0)
    # The drawer they moved into: comb, and a slot of light.
    m.box((-0.06, -0.315, 0.79), (0.34, 0.012, 0.035), "glow:amber*3", 0)
    for i in range(7):
        m.cyl((-0.2 + i * 0.065, -0.305, 0.72 + 0.02 * (i % 2)), 0.035, 0.04, "#D9A93C", "y", 6)
    m.box((0, -0.34, 0.66), (0.5, 0.11, 0.025), "wood", 0)
    m.box((0.02, 0.0, 1.17), (0.86, 0.72, 0.05), "corrugated_ochre", 0.01, turn=(9, 0, 5))
    m.box((0.05, 0.05, 1.23), (0.3, 0.2, 0.08), "brick", 0.02, turn=(0, 0, 20))
    m.cable((0.34, 0.2, 0.9), (0.44, 0.34, 0.02), 0.05, 0.015)
    for i in range(10):
        a = i * 2.4
        gem(m, (math.cos(a) * (0.2 + 0.03 * i), -0.3 - 0.1 * abs(math.sin(a)), 0.7 + 0.35 * math.sin(a * 1.7)), 0.022, "#E0B23C", 0.8)
    m.halo((0, -0.42, 0.75), 0.8, "amber", 0.16)
    flower(m, -0.36, -0.3, 0.26, "#C9C6B4")
    flower(m, 0.38, -0.24, 0.32, "#9A6A9E")
    tuft(m, -0.3, 0.3, 6, 0.3, 0.15, "#424E39", "#8E9866")
    return m


def tractor_wreck():
    m = model("tractor_wreck", 389, grime=0.6)
    m.push((1.5, 1.0, 0))
    m.box((0.05, 0, 0.78), (2.7, 0.75, 0.3), "gunmetal", 0.05)
    m.box((-0.85, 0, 1.17), (1.45, 0.82, 0.55), "paint_orange", 0.14)
    m.vent((-1.59, 0, 1.15), (0.6, 0.4), "-x")
    m.vent((-0.95, -0.43, 1.18), (0.7, 0.32))
    for y in (-0.22, 0.22):
        m.box((-1.62, y, 1.33), (0.05, 0.15, 0.1), "black" if y > 0 else "glow:amber*2", 0)
    m.rod((-0.4, 0.2, 1.4), (-0.4, 0.2, 2.45), 0.07, "rust", 8)
    # The cab nobody ever needed: an open cage with a sensor crown.
    for x in (0.25, 1.35):
        for y in (-0.5, 0.5):
            m.rod((x, y, 0.95), (x, y, 2.45), 0.045, "gunmetal", 5)
    m.box((0.8, 0, 2.52), (1.4, 1.2, 0.13), "paint_orange", 0.05, turn=(0, 4, 0))
    m.box((0.8, 0.42, 1.55), (1.1, 0.07, 0.9), "paint_orange", 0.03)
    m.box((0.95, 0, 1.2), (0.45, 0.45, 0.1), "cloth_black", 0.04)
    m.rod((0.45, 0, 2.55), (0.45, 0, 2.95), 0.04, "galv", 5)
    m.cyl((0.45, 0, 3.02), 0.19, 0.16, "composite", sides=10)
    m.box((0.45, -0.19, 3.02), (0.12, 0.02, 0.05), "pulse:amber*4", 0)
    for y in (-0.72, 0.72):
        tyre(m, (0.95, y, 0.85), 0.86, 0.19)
        m.cyl((0.95, y, 0.85), 0.42, 0.18, "paint_yellow", "y", 10)
        m.box((0.95, y, 1.78), (1.25, 0.42, 0.07), "paint_orange", 0.02)
        for s, a in ((-0.74, -42), (0.74, 42)):
            m.box((0.95 + s, y, 1.6), (0.45, 0.42, 0.07), "paint_orange", 0.02, turn=(0, a, 0))
    tyre(m, (-1.25, -0.55, 0.45), 0.46, 0.13)
    m.cyl((-1.25, -0.55, 0.45), 0.2, 0.12, "paint_yellow", "y", 8)
    m.cyl((-1.25, 0.5, 0.46), 0.15, 0.2, "rust", "y", 8)  # the wheel that went
    m.box((-1.25, 0.55, 0.18), (0.45, 0.45, 0.36), "brick", 0.02)
    tyre(m, (-1.65, 0.95, 0.46), 0.46, 0.13)
    # A plough blade, still hitched.
    m.rod((1.3, 0, 0.75), (2.0, 0, 0.4), 0.06, "rust", 6)
    for y in (-0.6, 0.0, 0.6):
        m.prism([(1.85, 0.0), (2.35, 0.05), (2.15, 0.55)], 0.07, "rust", (0, y, 0), axis="y")
    m.box((2.02, 0, 0.45), (0.14, 1.45, 0.12), "gunmetal", 0.02)
    leaves_on(m, (-0.7, 0.15, 1.3), (0.7, 0.45, 0.25), 16, ["#6E8250", "#5C7046", "#81905C"], 0.15)
    m.cable((-0.4, 0.2, 2.2), (0.3, -0.45, 1.3), 0.3, 0.02, 2, "plastic_black")
    m.sign("sticker_union", (0.8, 0.375, 1.7), width=0.35, housing=None, power=0)
    shrub(m, [(-1.55, -0.95, 0.2, 0.3), (1.9, 0.95, 0.3, 0.4)], BUSH, 7)
    scrub(m, [(-0.3, -1.15), (0.3, 1.2), (1.95, -0.95), (-1.9, -0.2)], 0.55)
    return m.pop()


def irrigation_arm():
    m = model("irrigation_arm", 397, grime=0.6)
    m.push((3.5, 0.5, 0))
    def tower(x, z, lean):
        for y in (-0.8, 0.8):
            m.rod((x, y, 0.35), (x + lean, 0, z), 0.05, "galv", 5)
            tyre(m, (x, y, 0.36), 0.36, 0.1)
            m.cyl((x, y, 0.36), 0.12, 0.14, "paint_yellow", "y", 8)
        m.rod((x, -0.8, 0.4), (x, 0.8, 0.4), 0.05, "rust", 5)
        m.box((x + lean * 0.5, 0, (z + 0.35) / 2), (0.34, 0.24, 0.3), "paint_grey", 0.04)
        m.box((x + lean * 0.5, -0.13, (z + 0.35) / 2 + 0.08), (0.05, 0.02, 0.05), "pulse:green*3" if z > 2 else "glow:red*2", 0)
    tower(-3.2, 2.5, 0.0)
    tower(0.2, 2.5, 0.0)
    tower(3.3, 1.15, 0.25)
    span = [(-3.9, 2.45), (-3.2, 2.55), (-1.5, 2.85), (0.2, 2.55), (1.8, 2.5), (3.55, 1.2), (3.9, 0.9)]
    m.pipe([(x, 0, z) for x, z in span], 0.085, "galv", 7)
    for (xa, za), (xb, zb) in ((span[1], span[3]), (span[3], span[5])):
        mx = (xa + xb) / 2
        low = (za + zb) / 2 - 0.45
        m.rod((xa, 0, za), (mx, 0, low), 0.02, "rust", 4)
        m.rod((mx, 0, low), (xb, 0, zb), 0.02, "rust", 4)
        m.rod((mx, 0, low), (mx, 0, (za + zb) / 2 + 0.25), 0.02, "rust", 4)
    for i, x in enumerate((-2.6, -2.0, -1.4, -0.8, -0.3, 0.8, 1.4, 2.1)):
        z = 2.62 if x < 0.3 else 2.45 - max(x - 1.8, 0) * 0.6
        if x < 0:
            z = 2.82 - abs(x + 1.5) * 0.17
        ln = 0.7 if i % 3 else 1.1
        m.cable((x, 0, z), (x + 0.04, -0.05, z - ln), 0.0, 0.016, 1, "rubber", 2)
        m.cyl((x + 0.04, -0.05, z - ln - 0.05), 0.07, 0.1, "brass", sides=6, top=0.03)
    m.box((-3.85, 0, 0.55), (0.55, 0.6, 1.0), "paint_blue", 0.06)
    m.pipe([(-3.85, 0, 1.05), (-3.9, 0, 2.45)], 0.07, "galv", 6)
    m.sign("screen_wave", (-3.85, -0.32, 0.75), width=0.34, power=0.9, depth=0.05)
    scrub(m, [(-2.4, 0.3), (-1.1, -0.4), (1.3, 0.3), (2.6, -0.45), (3.85, 0.4)], 0.42)
    return m.pop()


def mailbox():
    m = model("mailbox", 401)
    mailbox_drone(m, 0, 0, "#8FA9B6")
    m.box((0.0, -0.06, 0.82), (0.3, 0.03, 0.14), "paint_yellow", 0.01, turn=(0, 7, 0))
    tuft(m, 0.1, 0.05, 6, 0.28, 0.16, "#4A3F2C", "#B49E64", 0.05)
    return m


def fence_wire():
    m = model("fence_wire", 409)
    y = 0.5
    m.rod((0.0, y, 0), (0.04, y, 1.22), 0.05, "wood", 5)
    m.rod((-0.42, y, 0), (-0.42, y, 0.98), 0.018, "rust", 4)
    for z in (0.35, 0.68, 1.02):
        m.rod((-0.5, y, z), (0.02, y, z - 0.035), 0.012, "galv", 3, cap=False)
        m.rod((0.02, y, z - 0.035), (0.5, y, z), 0.012, "galv", 3, cap=False)
        for x in (-0.25, 0.27):
            tri(m, [(x - 0.03, y - 0.01, z - 0.05), (x + 0.03, y - 0.01, z + 0.01), (x - 0.01, y - 0.01, z + 0.02)], "#9AA0A8", nk.MATTE)
    m.cyl((0.03, y - 0.06, 1.02), 0.025, 0.06, "paint_white", sides=6)
    tri(m, [(0.24, y - 0.02, 0.66), (0.36, y - 0.02, 0.64), (0.27, y - 0.03, 0.42)], "#8A4A40", nk.CLOTH)
    return m


def hedge():
    """Clipped once, years ago: a rough square run that joins its neighbours, with new shoots out of the top."""
    m = model("hedge", 419, soft=True)
    y, d = 0.5, 0.19
    xs = [-0.5, -0.25, 0.0, 0.25, 0.5]
    hs = [1.12, 1.24, 1.06, 1.3, 1.12]  # the ends match, so a run of them is seamless
    ds = [0.0, 0.05, -0.03, 0.04, 0.0]
    for i in range(4):
        a = [(xs[i], y - d - ds[i], 0), (xs[i], y - d - ds[i] * 0.3, hs[i] * 0.6), (xs[i], y - d * 0.6, hs[i]),
             (xs[i], y + d * 0.6, hs[i]), (xs[i], y + d, 0)]
        b = [(xs[i + 1], y - d - ds[i + 1], 0), (xs[i + 1], y - d - ds[i + 1] * 0.3, hs[i + 1] * 0.6),
             (xs[i + 1], y - d * 0.6, hs[i + 1]), (xs[i + 1], y + d * 0.6, hs[i + 1]), (xs[i + 1], y + d, 0)]
        for k, col in enumerate(("#4C5A40", "#5A6A49", "#76855A", "#3A4632")):
            tri(m, [a[k], b[k], b[k + 1], a[k + 1]], col)
    for i in range(20):
        x, z = m.rng.uniform(-0.45, 0.45), m.rng.uniform(0.15, 1.15)
        e, a = m.rng.uniform(0.09, 0.15), m.rng.uniform(0, TAU)
        two(m, [(x + e * math.cos(a + k), y - d - (0.1 if k == 0 else 0.02), z + e * math.sin(a + k)) for k in (0, 2.5, 3.8)],
            m.rng.choice(["#6E7E52", "#44513A", "#808A5C"]))
    for x in (-0.3, 0.08, 0.33):
        blade(m, (x, y, 1.08), (x + m.rng.uniform(-0.1, 0.1), y, 1.45), 0.09, "#4C5A40", "#8C9664")
    return m


def gnome(m, at, scale=1.0):
    m.push(at, 0, scale)
    for x in (-0.09, 0.09):
        m.box((x, -0.02, 0.06), (0.13, 0.2, 0.12), "#3A2A22", 0.04)
    m.lathe((0, 0, 0.1), [(0.19, 0), (0.17, 0.18), (0.09, 0.36)], "#3F6E8C", 8)
    m.box((0, -0.17, 0.24), (0.34, 0.04, 0.05), "#2A2620", 0)
    m.ball((0, -0.01, 0.53), 0.12, "#C89272", 8, 5)
    m.lathe((0, -0.07, 0.32), [(0.02, 0), (0.12, 0.13), (0.1, 0.2)], "#DAD8CE", 8)
    m.ball((0, -0.13, 0.53), 0.035, "#B8705A", 6, 4)
    for x in (-0.05, 0.05):
        m.box((x, -0.12, 0.575), (0.028, 0.012, 0.022), "black", 0)
    m.lathe((0.0, 0.0, 0.6), [(0.15, 0), (0.09, 0.14), (0.0, 0.38)], "#B83A2E", 8, turn=0)
    for s in (-1, 1):
        m.rod((s * 0.13, 0, 0.4), (s * 0.2, -0.09, 0.26), 0.04, "#3F6E8C", 5)
    m.pop()


def garden_gnome():
    """Still on duty: an antenna through the hat, and it reports to somebody."""
    m = model("garden_gnome", 421)
    gnome(m, (0, 0, 0.04), 1.15)
    m.cyl((0, 0, 0.02), 0.27, 0.05, "concrete", sides=10)
    m.rod((0.04, 0.03, 1.0), (0.16, 0.05, 1.52), 0.012, "galv", 4)
    m.box((0.17, 0.05, 1.55), (0.055, 0.055, 0.055), "pulse:red*5", 0)
    m.rod((0.08, 0.04, 1.2), (0.22, 0.04, 1.3), 0.008, "galv", 3)
    m.box((0.24, -0.12, 0.08), (0.14, 0.12, 0.12), "paint_grey", 0.02)
    m.box((0.24, -0.19, 0.1), (0.03, 0.01, 0.03), "glow:green*3", 0)
    m.cable((0.2, -0.1, 0.14), (0.1, 0.1, 0.5), -0.05, 0.01)
    tuft(m, -0.28, -0.12, 6, 0.22, 0.12, "#424E39", "#8E9866", 0.045)
    return m


def flowerbed():
    m = model("flowerbed", 431)
    m.push((0.5, 0, 0))
    for y in (-0.38, 0.38):
        m.box((0, y, 0.1), (1.85, 0.1, 0.2), "wood", 0.02)
    for x in (-0.9, 0.9):
        m.box((x, 0, 0.1), (0.1, 0.86, 0.2), "wood", 0.02)
    flat(m, -0.86, -0.34, 0.86, 0.34, 0.14, "#32281F")
    cols = ["#D46A8A", "#E2B93A", "#D8D5C4", "#8E6AB0", "#C9573E"]
    for i in range(13):
        x = -0.75 + i * 0.125
        y = (-0.18, 0.12, 0.0)[i % 3] + m.rng.uniform(-0.05, 0.05)
        flower(m, x, y, m.rng.uniform(0.24, 0.44), cols[(i * 2) % 5], 0.08)
    for x in (-0.55, 0.05, 0.6):
        tuft(m, x, 0.05, 6, 0.2, 0.15, "#46523A", "#7E925A", 0.07, z=0.13)
    # A boot planter and a solar stake.
    m.box((0.78, -0.2, 0.26), (0.14, 0.24, 0.24), "plastic_yellow", 0.05)
    m.rod((-0.78, 0.2, 0.1), (-0.78, 0.2, 0.55), 0.014, "galv", 4)
    gem(m, (-0.78, 0.2, 0.6), 0.055, "glow:warm*3.5", 1.0)
    m.halo((-0.78, 0.14, 0.6), 0.45, "warm", 0.2)
    return m.pop()


BUILDERS = [
    pine_a, pine_b, pine_small, pine_dead, broadleaf_a, broadleaf_b, broadleaf_old, dead_a, dead_b, birch, poplar, willow,
    tree_wired, tree_glow,
    grass_a, grass_b, grass_tall, grass_dry, fern, bush_a, bush_b, bush_dead, bramble, reeds, reeds_glow, mushrooms,
    flowers, ivy_mound, weeds_a, weeds_b, crop_wheat, crop_stubble, crop_furrow, crop_greens,
    rock_a, rock_b, rock_c, rock_slab, rubble_a, rubble_b, pillar_broken, road_slab, sign_road, log, stump,
    pipe_half_buried, drain_outfall, billboard_dead, satellite_dish, server_grove,
    farmhouse_a, farmhouse_b, barn, greenhouse, grain_elevator, suburb_a, suburb_b, suburb_c, windpump, wind_turbine, silo_grain,
    scarecrow, hay_bales, beehive_server, tractor_wreck, irrigation_arm, mailbox, fence_wire, hedge, garden_gnome, flowerbed,
]

if __name__ == "__main__":
    nk.run("wild", {f.__name__: f for f in BUILDERS})
