"""Cuts "Residents at home" from the frames `film_crew.gd` leaves: `python cut.py plan|picture|still 72.5 [out folder]`.

`plan` writes plan.json (what score.py needs), `picture` draws every frame and writes picture.mp4, `still` draws one second-mark.
Needs Pillow and ffmpeg. The story and what each shot is for: docs/world/trailer.md.
"""
import glob, json, math, os, random, subprocess, sys
from concurrent.futures import ProcessPoolExecutor
from PIL import Image, ImageChops, ImageDraw, ImageEnhance, ImageFilter, ImageFont

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "../.."))
SHOTS = os.path.join(ROOT, "target/film/trailer")
OUT = os.path.join(ROOT, "target/film")
W, H, RATE = 1920, 1080, 30
BAR = 138  # black above and below: 2.39 to 1
CHALK, AMBER, PALE = (226, 224, 214), (255, 170, 92), (201, 214, 214)

# when, shot, seconds into the shot it is taken from, how much is made of its light
CUTS = [
    (3.0, "fire", 0.0, 1.0), (13.0, "dark", 0.0, 1.0), (22.5, None, 0, 0),
    (24.0, "walker", 0.6, 1.0), (30.0, "sutter", 0.5, 1.1), (33.0, "reeve", 0.5, 1.1), (37.5, "threshold", 0.6, 1.0),
    (42.0, "gate_hall", 0.0, 1.0), (46.5, "arcade", 0.2, 1.0),
    (51.0, "rats", 1.2, 1.0), (54.0, "sweeper", 4.5, 1.15), (56.25, "sweeper", 11.75, 1.15), (58.5, "sweeper_low", 10.9, 1.15), (61.5, "ui_fight", 0.0, 1.1),
    (67.5, "lamp", 0.0, 1.0),
    (76.5, "ui_salvage", 1.0, 1.0), (78.75, "ui_make", 0.6, 1.0), (81.0, "ui_fish", 2.0, 1.0), (83.25, "ui_cook", 0.8, 1.0),
    (85.5, "ui_board", 0.6, 1.0), (88.5, "street", 1.0, 1.0),
    (94.5, "band", 0.5, 1.0),
    (100.5, "cross", 0.75, 1.0), (103.5, "far_market", 0.75, 1.0), (106.5, "far_works", 0.75, 1.0), (109.5, "far_acres", 0.75, 1.0),
    (112.5, "far_grain", 0.75, 1.0), (115.5, "far_wild", 1.25, 1.0), (118.5, "city", 3.2, 1.0),
    (121.5, "crown", 0.0, 1.0), (135.0, None, 0, 0),
    (142.5, "still", 0.0, 1.15), (157.2, None, 0, 0),
]
LENGTH = 160.5
TITLE_IN = 1.5
TIMES = {"fire": 3.0, "dark": 13.0, "zero": 22.5, "walker": 24.0, "threshold": 37.5, "rats": 51.0, "sweeper": 54.0, "quiet": 67.5,
         "lamp": 70.83, "work": 76.5, "street": 88.5, "band": 94.5, "world": 100.5, "crown": 121.5, "beacon": 127.6, "title": 135.0,
         "still": 142.5, "window": 151.2}
LIGHTS = [89.9, 96.1, 101.4, 104.4, 107.4, 110.4, 113.4, 116.4]
BANDS = [123.1, 123.85, 124.6, 125.35]
BLOWS = [52.4, 55.5, 59.93, 62.33, 67.13]

# file, when, how loud, how worn, how much room; and what it says
VOICE = [
    ("v01", 2.1, 0.75, 1.0, 0.9, "Good evening, residents."), ("v02", 7.2, 0.7, 1.0, 0.9, "Welcome home to Concord."),
    ("v03", 13.8, 0.7, 1.0, 0.9, "This is announcement fourteen thousand, six hundred and two."),
    ("v04", 19.7, 0.75, 1.0, 0.9, "Residents at home tonight:"), ("v05", 22.75, 0.85, 0.8, 0.5, "zero."),
    ("v06", 42.4, 0.7, 0.9, 0.8, "Please have your resident smile ready."),
    ("v07", 46.7, 0.7, 0.9, 0.8, "Shops close early today. We thank you for hurrying."),
    ("v08", 54.2, 0.8, 0.8, 0.6, "Housekeeping is in progress."), ("v09", 57.7, 0.8, 0.8, 0.6, "Kindly, do not be in the way."),
    ("v10", 96.9, 0.75, 0.7, 0.8, "Good evening, residents."), ("v11", 100.9, 0.8, 0.6, 0.8, "Residents at home tonight:"),
    ("v12", 104.6, 0.8, 0.5, 0.7, "counting."), ("v13", 110.6, 0.8, 0.4, 0.7, "Counting."),
    ("v14", 115.9, 0.85, 0.35, 0.7, "Please hold. Counting."), ("v15", 130.2, 1.0, 0.1, 0.7, "Welcome home."),
    ("v16", 143.6, 0.8, 0.7, 0.7, "Correction."), ("v17", 146.0, 0.8, 0.7, 0.7, "Residents at home, last night:"),
    ("v18", 150.2, 0.9, 0.5, 0.5, "one."), ("v19", 153.0, 0.85, 0.5, 0.6, "Floor sixty-one. Someone is still running a bath."),
]
HOLDS = {"v01": 2.4, "v02": 2.6, "v03": 5.2, "v04": 2.6, "v05": 1.0, "v06": 3.3, "v07": 4.2, "v08": 2.8, "v09": 3.0, "v10": 2.6, "v11": 2.6,
         "v12": 1.5, "v13": 1.5, "v14": 3.0, "v15": 2.4, "v16": 1.5, "v17": 3.2, "v18": 1.5, "v19": 5.0}
# who, line, from, to
SPOKEN = [
    ("Sutter", "Eat when you're hurt, love, not when you're dead.", 30.2, 33.0),
    ("Reeve", "Light. Water. A doctor. Patience, mainly.", 33.3, 37.4),
    ("Reeve", "Take this bar. I want it back. I won't get it back.", 38.0, 41.9),
    ("Reeve", "A lamp. I'd forgotten what my handwriting looks like after dark.", 72.2, 76.4),
]
# chalk: text, from, to, struck through at
BOARD = [
    ("Gate lamp. So we can see who's coming.", 67.9, 72.0, 70.83), ("Strip it.", 76.6, 78.75, None), ("Mend it.", 78.85, 81.0, None),
    ("Catch it.", 81.1, 83.25, None), ("Cook it.", 83.35, 85.5, None), ("Carry it home.", 85.6, 88.5, None),
    ("Street. So nobody else finds the ditch.", 88.6, 94.4, 89.9), ("The tower. Just to see.", 94.7, 100.4, 96.2),
]
PLACES = [("Brakeman's Cross", 100.6), ("The market", 103.6), ("The cokeworks", 106.6), ("Pleasant Acres", 109.6), ("Grainhold", 112.6),
          ("The west road", 115.6), ("The City", 118.6)]
OPEN = [(61.5, 67.5), (76.5, 88.5)]  # the bars draw back where the interface shows
# Where the empty tower has windows the game always lights: put out, or "zero" and "one" are not true.
EMPTY = [(870, 320, 1045, 450), (770, 465, 1090, 605), (745, 625, 1160, 775), (1010, 830, 1110, 885), (985, 595, 1025, 632)]
WINDOW = (1003, 387, 8, 10)  # where the one lit window is in `still`

_fonts, _files = {}, {}


def font(name, size):
    if (name, size) not in _fonts:
        path = {"mono": "client/assets/third_party/fonts/ibm_plex_mono/IBMPlexMono-Regular.ttf",
                "head": "client/assets/third_party/fonts/barlow_condensed/BarlowCondensed-SemiBold.ttf"}.get(name)
        _fonts[(name, size)] = ImageFont.truetype(os.path.join(ROOT, path) if path else "C:/Windows/Fonts/Inkfree.ttf", size)
    return _fonts[(name, size)]


def ease(x):
    x = min(max(x, 0.0), 1.0)
    return x * x * (3 - 2 * x)


def showing(now, start, end, rise=0.35, fall=0.35):
    return min(ease((now - start) / rise), ease((end - now) / fall))


def frames(shot):
    if shot not in _files:
        _files[shot] = sorted(glob.glob(f"{SHOTS}/{shot}/*.jpg"))
    return _files[shot]


def spaced(draw, at, text, face, fill, gap):
    x, y = at
    for letter in text:
        draw.text((x, y), letter, font=face, fill=fill)
        x += draw.textlength(letter, font=face) + gap
    return x


def width(text, face, gap):
    return sum(face.getlength(c) + gap for c in text) - gap


def lay(picture, layer, share):
    """Light `layer` (white on black, or in colour) over the picture, with a soft dark edge so it reads on anything."""
    if share <= 0:
        return picture
    mask = layer.convert("L").point(lambda v: min(255, v * 2))
    dark = mask.filter(ImageFilter.GaussianBlur(7)).point(lambda v: int(min(210, v * 2.2) * share))
    picture = Image.composite(Image.new("RGB", (W, H)), picture, dark)
    return Image.composite(layer, picture, mask.point(lambda v: int(v * share)))


def words(picture, now):
    layer = Image.new("RGB", (W, H))
    draw = ImageDraw.Draw(layer)
    drawn = 0.0
    for name, start, _, _, _, text in VOICE:
        share = showing(now, start, start + HOLDS[name] + 0.35, 0.12, 0.3)
        if share > 0:
            typed = text[:int((now - start) * 26) + 1]
            face = font("mono", 44)
            x = (W - face.getlength(text)) / 2
            y = H / 2 - 24 if now < 3 or 22.5 <= now < 24 or now >= 157.2 else H - BAR + 46
            draw.text((x, y), typed, font=face, fill=PALE)
            drawn = max(drawn, share)
    picture = lay(picture, layer, drawn)
    for who, text, start, end in SPOKEN:
        share = showing(now, start, end)
        if share > 0:
            layer = Image.new("RGB", (W, H))
            draw = ImageDraw.Draw(layer)
            y = H - BAR - 118
            spaced(draw, (110, y), who.upper(), font("head", 30), AMBER, 3)
            draw.text((110, y + 32), text, font=font("head", 58), fill=(240, 238, 230))
            picture = lay(picture, layer, share)
    for text, start, end, struck in BOARD:
        share = showing(now, start, end, 0.1, 0.2)
        if share > 0:
            layer = Image.new("RGB", (W, H))
            draw = ImageDraw.Draw(layer)
            face = font("chalk", 84)
            wide = OPEN[1][0] <= now < OPEN[1][1]
            x, y = (110, H - BAR - 150) if not wide else ((W - face.getlength(text)) / 2, 180)
            draw.text((x, y), text[:int((now - start) * 34) + 1], font=face, fill=CHALK, stroke_width=1, stroke_fill=CHALK)
            if struck and now >= struck:
                far = ease((now - struck) / 0.3)
                n, span = 40, face.getlength(text) + 30
                line = [(x - 15 + span * far * i / n, y + 62 + 5 * math.sin(i * 0.55) - 8 * i / n) for i in range(n + 1)]
                draw.line(line, fill=CHALK, width=7, joint="curve")
            grain = Image.effect_noise((W, H), 120).point(lambda v: 255 if v > 92 else 120).convert("RGB")
            picture = lay(picture, ImageChops.multiply(layer, grain), share)
    for text, start in PLACES:
        share = showing(now, start, start + 2.8, 0.25, 0.25)
        if share > 0:
            layer = Image.new("RGB", (W, H))
            spaced(ImageDraw.Draw(layer), (110, H - BAR - 74), text.upper(), font("head", 40), (240, 238, 230), 9)
            picture = lay(picture, layer, share)
    return picture


def title(now):
    """The name comes on the way the sign on the tower is lit: letter by letter, not all at once and not all the first time."""
    since = now - TIMES["title"] - TITLE_IN
    text, face, gap = "LAST NEON", font("head", 260), 34
    sign, tube = Image.new("RGB", (W, H)), Image.new("RGB", (W, H))
    a, b = ImageDraw.Draw(sign), ImageDraw.Draw(tube)
    x, y = (W - width(text, face, gap)) / 2, H / 2 - 200
    dice = random.Random(9)
    for i, letter in enumerate(text):
        on = dice.uniform(0.0, 0.7)
        lit = 0.0 if since < on else 1.0
        if on <= since < on + 0.45 and dice.random() < 0.8:
            lit = 1.0 if math.sin(since * (55 + 9 * i)) > 0.1 else 0.12
        if letter == "O" and since > 0 and not (since > 2.1):  # the dead letter, as on the tower; it comes on last
            lit = 0.0 if since < 1.85 or math.sin(since * 80) > 0 else 1.0
        if since > 0:
            a.text((x, y), letter, font=face, fill=(20, 23, 27))
        if lit:
            c = tuple(int(v * lit) for v in (255, 196, 128))
            b.text((x, y), letter, font=face, fill=c)
        x += a.textlength(letter, font=face) + gap
    glow = tube.resize((W // 4, H // 4)).filter(ImageFilter.GaussianBlur(14)).resize((W, H))
    near = tube.resize((W // 2, H // 2)).filter(ImageFilter.GaussianBlur(6)).resize((W, H))
    out = ImageChops.add(ImageChops.add(sign, glow.point(lambda v: int(v * 0.75))), near.point(lambda v: int(v * 0.5)))
    out = ImageChops.lighter(out, tube)
    share = showing(since, 2.6, 6.0, 0.6, 0.3)
    if share > 0:
        layer = Image.new("RGB", (W, H))
        line, small = "Everything you carry home lights something.", font("mono", 44)
        ImageDraw.Draw(layer).text(((W - small.getlength(line)) / 2, H / 2 + 130), line, font=small, fill=PALE)
        out = lay(out, layer, share)
    return ImageEnhance.Brightness(out).enhance(showing(now, 0, TIMES["still"] - 0.1, 0.1, 0.5))


def draw(number):
    now = number / RATE
    cut = [c for c in CUTS if c[0] <= now + 1e-6]
    shot = cut[-1] if cut else None
    if shot and shot[1]:
        files = frames(shot[1])
        picture = Image.open(files[min(int(round((now - shot[0] + shot[2]) * RATE)), len(files) - 1)]).convert("RGB")
        if shot[1] in ("dark", "still"):
            for box in EMPTY:
                part = picture.crop(box)
                picture.paste(ImageChops.darker(part, Image.new("RGB", part.size, (22, 32, 52))), box)
        if shot[1] == "still" and now >= TIMES["window"]:
            x, y, w, h = WINDOW
            picture = ImageEnhance.Brightness(picture).enhance(1 - 0.3 * ease((now - TIMES["window"]) / 4))
            lamp = Image.new("RGB", (W, H))
            ImageDraw.Draw(lamp).rectangle((x, y, x + w, y + h), fill=(255, 208, 140))
            glow = lamp.crop((x - 90, y - 90, x + 90, y + 90)).filter(ImageFilter.GaussianBlur(14)).point(lambda v: min(255, v * 9))
            halo = Image.new("RGB", (W, H))
            halo.paste(glow, (x - 90, y - 90))
            picture = ImageChops.lighter(ImageChops.add(picture, halo.point(lambda v: v // 2)), lamp)
        if shot[1] == "still":  # closer and closer to that window, before anyone has said why
            near = 1 + 1.5 * ease((now - 144) / 13.5)
            x, y, w, h = WINDOW
            left, top = x * (1 - 1 / near), y * (1 - 1 / near)
            picture = picture.resize((W, H), Image.BICUBIC, box=(left, top, left + W / near, top + H / near))
        if shot[3] != 1.0:
            picture = ImageEnhance.Brightness(picture).enhance(shot[3])
        if shot[1] == "fire":
            picture = ImageEnhance.Brightness(picture).enhance(ease((now - 3) / 1.6))
        if shot[1] == "still":
            picture = ImageEnhance.Brightness(picture).enhance(ease((now - 142.5) / 1.5))
        if shot[1] == "lamp":
            picture = ImageEnhance.Brightness(picture).enhance(0.45 + 0.55 * ease((now - 68.2) / 1.4))
    else:
        picture = Image.new("RGB", (W, H))
    if TIMES["title"] <= now < TIMES["still"]:
        picture = title(now)
    grain = Image.effect_noise((W // 2, H // 2), 5).resize((W, H)).convert("RGB")
    picture = ImageChops.add(picture, grain, 1, -128)
    height = BAR
    for start, end in OPEN:
        if start <= now < end:
            height = int(BAR * (1 - min(ease((now - start) / 0.3), ease((end - now) / 0.15))))
    if height > 0:
        d = ImageDraw.Draw(picture)
        d.rectangle((0, 0, W, height), fill=(0, 0, 0))
        d.rectangle((0, H - height, W, H), fill=(0, 0, 0))
    return words(picture, now)


def stretch(job):
    index, start, end = job
    path = f"{OUT}/part_{index:02d}.mp4"
    pipe = subprocess.Popen(["ffmpeg", "-y", "-loglevel", "error", "-f", "rawvideo", "-pix_fmt", "rgb24", "-s", f"{W}x{H}", "-r", str(RATE),
                             "-i", "-", "-c:v", "libx264", "-preset", "veryfast", "-crf", "14", "-pix_fmt", "yuv420p", path], stdin=subprocess.PIPE)
    for number in range(start, end):
        pipe.stdin.write(draw(number).tobytes())
    pipe.stdin.close()
    if pipe.wait():
        raise SystemExit(f"ffmpeg would not write {path}")
    return path


if __name__ == "__main__":
    what = sys.argv[1]
    json.dump({"length": LENGTH, "times": TIMES, "title_in": TITLE_IN, "lights": LIGHTS, "bands": BANDS, "blows": BLOWS,
               "voices": [v[:5] for v in VOICE]}, open(f"{OUT}/plan.json", "w"))
    if what == "still":
        marks = [float(m) for m in sys.argv[2].split(",")]
        sheet = Image.new("RGB", (960 * 2, 540 * ((len(marks) + 1) // 2)))
        for i, mark in enumerate(marks):
            sheet.paste(draw(int(mark * RATE)).resize((960, 540)), (i % 2 * 960, i // 2 * 540))
        sheet.save(sys.argv[3], quality=88)
    elif what == "picture":
        total, step = int(LENGTH * RATE), 150
        jobs = [(i, a, min(a + step, total)) for i, a in enumerate(range(0, total, step))]
        with ProcessPoolExecutor(7) as crew:
            parts = list(crew.map(stretch, jobs))
        open(f"{OUT}/parts.txt", "w").write("".join(f"file '{p}'\n" for p in parts))
        subprocess.run(["ffmpeg", "-y", "-loglevel", "error", "-f", "concat", "-safe", "0", "-i", f"{OUT}/parts.txt", "-c", "copy",
                        f"{OUT}/picture.mp4"], check=True)
        for part in parts:
            os.remove(part)
