"""Dress a stretch of the world by hand, as text: a script that says what goes where, with the mistakes caught as you go.

    import sys; sys.path.insert(0, "tools/mapkit")
    from mapkit import Area
    a = Area(128, 0, 191, 63)                   # the tiles it may change, both ends included; whole squares are loaded
    a.clear(140, 10, 170, 30, but=["wheat"])    # take away the objects there (never people or items)
    a.ground("p", 140, 10, 170, 30)             # a letter of docs/design/maps.md; `keep="w"` leaves water alone
    a.put("noodle_cart", 150, 18, "S")          # x, y: the SOUTH-WEST tile of what it covers, whichever way it faces
    a.many("street_lamp_nk", (142, 12), (150, 12), face="N")
    a.npc("market_dog", 150, 16, wander=6)      # or route=[[x, y], ...]
    a.check(from_=(156, 21))                    # overlaps, people and things on blocked tiles, places cut off
    a.picture("plan.png"); a.save()             # save() refuses while check() has something to say

Run it from the repository's root. The map files stay the source: a script is thrown away when its place is done.
"""
import glob, pathlib, time, tomllib

ROOT = pathlib.Path(__file__).resolve().parents[2]
MAPS = ROOT / "content/maps"
TURN = {"S": 0, "E": 1, "N": 2, "W": 3}
HEAD = "# World map square. This file is the source: edit it by hand, then run content-check (docs/design/maps.md)."
COLOUR = dict(d="#5a4a37", g="#66635b", c="#8a877f", a="#3b3c42", p="#9a9da4", m="#39432c", w="#2f5d78")


def _patiently(act):
    """Windows holds a file for a moment while a game or a checker reads it."""
    for _ in range(40):
        try:
            return act()
        except OSError as e:
            if e.errno not in (13, 22):
                raise
            time.sleep(0.25)
    return act()


def _load(path):
    return tomllib.loads(_patiently(lambda: path.read_text(encoding="utf8")))


def _value(v):
    if isinstance(v, bool):
        return "true" if v else "false"
    if isinstance(v, str):
        return '"' + v.replace("\\", "\\\\").replace('"', '\\"') + '"'
    if isinstance(v, (list, tuple)):
        return "[" + ", ".join(_value(i) for i in v) + "]"
    if isinstance(v, dict):
        return "{ " + ", ".join(f"{k} = {_value(i)}" for k, i in v.items()) + " }"
    return str(v)


class Area:
    def __init__(self, x0, y0, x1, y1):
        self.box = (x0, y0, x1, y1)
        self.defs = {}
        for f in glob.glob(str(ROOT / "content/data/**/*.toml"), recursive=True):
            data = _load(pathlib.Path(f))
            self.defs |= {"object." + k: v for k, v in data.get("object", {}).items()}
            self.defs |= {"npc." + k: v for k, v in data.get("npc", {}).items()}
        self.squares, self.g, self.h = {}, {}, {}
        self.things = {"object": [], "npc": [], "item": []}
        for sx in range(x0 // 64, x1 // 64 + 1):
            for sy in range(y0 // 64, y1 // 64 + 1):
                path = MAPS / f"{sx}_{sy}.toml"
                if not path.exists():
                    continue
                data = _load(path)
                self.squares[sx, sy] = data
                for i, row in enumerate(data["ground"]["rows"]):
                    for x, letter in enumerate(row):
                        self.g[sx * 64 + x, sy * 64 + 63 - i] = letter
                for i, row in enumerate(data.get("heights", {}).get("rows", [])):
                    for x, height in enumerate(row):
                        self.h[sx * 64 + x, sy * 64 + 63 - i] = height
                for kind in self.things:
                    self.things[kind] += data.get(kind, [])
        self.faults, self.mine = [], set()

    # --- what covers what ---
    def size(self, key, rot=0):
        d = self.defs[key]
        w, l = d.get("width", 1), d.get("length", 1)
        return (w, l) if rot % 2 == 0 else (l, w)

    def covers(self, o):
        """The tiles an object covers. Its anchor is the south-west corner of its own unturned footprint, and it turns about it."""
        d = self.defs[o["key"]]
        w, l = d.get("width", 1), d.get("length", 1)
        x, y, r = o["x"], o["y"], o.get("rot", 0) % 4
        for i in range(w):
            for j in range(l):
                yield {0: (x + i, y + j), 1: (x - j, y + i), 2: (x - i, y - j), 3: (x + j, y - i)}[r]

    def blocks(self, key):
        return self.defs[key].get("blocks_walk", True)

    def blocked(self):
        found = {}
        for o in self.things["object"]:
            if self.blocks(o["key"]) and not self.defs[o["key"]].get("wall"):
                for t in self.covers(o):
                    found.setdefault(t, []).append(o)
        return found

    # --- changing things ---
    def _inside(self, x, y):
        x0, y0, x1, y1 = self.box
        return x0 <= x <= x1 and y0 <= y <= y1

    def ground(self, letter, x0, y0, x1, y1, keep=""):
        for x in range(x0, x1 + 1):
            for y in range(y0, y1 + 1):
                if (x, y) in self.g and self._inside(x, y) and self.g[x, y] not in keep:
                    self.g[x, y] = letter

    def clear(self, x0, y0, x1, y1, only=None, but=()):
        """Take away objects that stand (anchor tile) in the rectangle: all, only these keys, or all but these."""
        def goes(o):
            k = o["key"].removeprefix("object.")
            return x0 <= o["x"] <= x1 and y0 <= o["y"] <= y1 and self._inside(o["x"], o["y"]) and (only is None or k in only) and k not in but
        gone = [o for o in self.things["object"] if goes(o)]
        self.things["object"] = [o for o in self.things["object"] if not goes(o)]
        return gone

    def put(self, key, x, y, face="S", yaw=0, scale=100, nudge=(0, 0), **more):
        key = "object." + key
        if key not in self.defs:
            raise KeyError(f"{key} is not in content/data/objects")
        r = TURN[face]
        d = self.defs[key]
        w, l = d.get("width", 1), d.get("length", 1)
        ax, ay = {0: (x, y), 1: (x + l - 1, y), 2: (x + w - 1, y + l - 1), 3: (x, y + w - 1)}[r]
        o = dict(key=key, x=ax, y=ay, rot=r, **more)
        if tuple(nudge) != (0, 0):
            o["nudge"] = list(nudge)
        if yaw:
            o["yaw"] = yaw
        if scale != 100:
            o["scale"] = scale
        self.things["object"].append(o)
        self.mine.add(id(o))
        return o

    def many(self, key, *spots, **how):
        for x, y in spots:
            self.put(key, x, y, **how)

    def swap(self, old, new, x0=None, y0=None, x1=None, y1=None):
        """Every `old` in the rectangle (the whole area if none is given) becomes `new`, in the same place."""
        b = self.box if x0 is None else (x0, y0, x1, y1)
        for o in self.things["object"]:
            if o["key"] == "object." + old and b[0] <= o["x"] <= b[2] and b[1] <= o["y"] <= b[3] and self._inside(o["x"], o["y"]):
                o["key"] = "object." + new

    def npc(self, key, x, y, wander=None, route=None):
        n = dict(key="npc." + key, x=x, y=y)
        if n["key"] not in self.defs:
            raise KeyError(f"{n['key']} is not in content/data/npcs")
        if wander:
            n["wander"] = wander
        if route:
            n["route"] = [list(p) for p in route]
        self.things["npc"].append(n)
        self.mine.add(id(n))
        return n

    # --- checking ---
    def reach(self, start):
        shut = self.blocked()
        free = lambda t: t not in shut and self.g.get(t, ".") not in "w."
        seen, todo = {start}, [start]
        while todo:
            x, y = todo.pop()
            for t in ((x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)):
                if t not in seen and free(t):
                    seen.add(t)
                    todo.append(t)
        return seen

    def check(self, from_):
        """What is wrong with what this script placed; prints it and returns True when there is nothing."""
        self.faults = []
        shut = self.blocked()
        for t, os in shut.items():
            if len(os) > 1 and any(id(o) in self.mine for o in os):
                self.faults.append(f"{' and '.join(o['key'] + ' @' + str((o['x'], o['y'])) for o in os)} both stand on {t}")
            for o in os:
                if id(o) in self.mine and self.g.get(t, ".") in "w." and self.defs[o["key"]].get("model") != "line/none.tscn":
                    self.faults.append(f"{o['key']} stands in water or nothing at {t}")
        seen = self.reach(from_)
        self.seen = seen
        for kind in ("npc", "item"):
            for n in self.things[kind]:
                water = str(self.defs.get(n["key"], {}).get("model", "")).startswith("spots/")
                for t in [(n["x"], n["y"])] + [tuple(p) for p in n.get("route", [])]:
                    if self._inside(*t) and t not in seen and not water:
                        what = shut[t][0]["key"] if t in shut else self.g.get(t)
                        self.faults.append(f"{n['key']} cannot be at {t}: {what if t in shut else 'cut off, on ' + str(what)}")
        stops = [n for n in self.things["npc"] if n.get("route")]
        for n in stops:
            way = [[n["x"], n["y"]]] + n["route"]
            for p, q in zip(way, way[1:]):
                if max(abs(p[0] - q[0]), abs(p[1] - q[1])) > 40:
                    self.faults.append(f"{n['key']}: {p} to {q} is too long a leg, add a stop between")
        print("\n".join(dict.fromkeys(self.faults)) or "the plan is clean", f"\n{len(seen)} tiles to walk on from {from_}")
        return not self.faults

    def picture(self, path, scale=12, box=None):
        """The plan from above: ground, what blocks (a colour a kind), what does not (a dot), people in pink, cut-off tiles struck out."""
        import zlib
        from PIL import Image, ImageDraw
        x0, y0, x1, y1 = box or self.box
        s = scale
        im = Image.new("RGB", ((x1 - x0 + 1) * s, (y1 - y0 + 1) * s))
        dr = ImageDraw.Draw(im)
        at = lambda x, y: ((x - x0) * s, (y1 - y) * s)
        for (x, y), c in self.g.items():
            if x0 <= x <= x1 and y0 <= y <= y1:
                px, py = at(x, y)
                dr.rectangle((px, py, px + s - 1, py + s - 1), fill=COLOUR.get(c, "#000"))
                if (x, y) not in getattr(self, "seen", {(x, y)}) and c not in "w.":
                    dr.line((px, py, px + s, py + s), fill="#a03020")
        for o in self.things["object"]:
            colour = "#%06x" % (zlib.crc32(o["key"].encode()) & 0xFFFFFF | 0x404040)
            for x, y in self.covers(o):
                px, py = at(x, y)
                if self.blocks(o["key"]):
                    dr.rectangle((px, py, px + s - 2, py + s - 2), fill=colour)
                else:
                    dr.ellipse((px + s // 3, py + s // 3, px + s * 2 // 3, py + s * 2 // 3), fill=colour)
        for n in self.things["npc"]:
            px, py = at(n["x"], n["y"])
            dr.ellipse((px + 2, py + 2, px + s - 2, py + s - 2), fill="#ff40c0")
        im.save(path)

    def save(self, anyway=False):
        if self.faults and not anyway:
            raise SystemExit("not saved: put right what check() found first")
        for (sx, sy), data in self.squares.items():
            out = [HEAD, f"version = {data['version']}", f"square = {_value(data['square'])}"]
            for k, v in data.items():
                if k not in ("version", "square", "ground", "heights", "object", "npc", "item"):
                    out.append(f"{k} = {_value(v)}")
            tiles = lambda i: [(sx * 64 + x, sy * 64 + 63 - i) for x in range(64)]
            out += ["", "[ground]"] + [f"{k} = {_value(v)}" for k, v in data["ground"].items() if k != "rows"]
            out += ["rows = ["] + [f'  "{"".join(self.g[t] for t in tiles(i))}",' for i in range(64)] + ["]", ""]
            if "heights" in data:
                out += ["[heights]", "rows = ["] + ["  [" + ",".join(str(self.h[t]) for t in tiles(i)) + "]," for i in range(64)] + ["]", ""]
            for kind, all_ in self.things.items():
                for e in all_:
                    if (e["x"] // 64, e["y"] // 64) == (sx, sy):
                        out += [f"[[{kind}]]"] + [f"{k} = {_value(v)}" for k, v in e.items()] + [""]
            text = "\n".join(out).rstrip() + "\n"
            path = MAPS / f"{sx}_{sy}.toml"
            _patiently(lambda: path.write_text(text, encoding="utf8", newline="\n"))
        print("saved", ", ".join(f"{x}_{y}" for x, y in self.squares))
