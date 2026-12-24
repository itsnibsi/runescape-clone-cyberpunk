"""Cuts "One night's work" from the frames of `client/films/contract.txt`: `python contract_cut.py plan|picture|still 72.5,80 out.jpg`.

The music is at 100 beats a minute, so lengths are in beats of 0.6 s. The fights' blows are written down from the film crew's log
(FILM_EVENT), so the sound lands on them: after filming a fight again, change them here. The story: docs/world/trailer.md.
"""
import glob, json, os, random, subprocess, sys
from concurrent.futures import ProcessPoolExecutor
from PIL import Image, ImageChops, ImageDraw, ImageEnhance, ImageFilter

from cut import AMBER, H, OUT, PALE, RATE, ROOT, W, ease, font, lay, showing, spaced, width

SHOTS = os.path.join(ROOT, "target/film/contract")
BEAT, BAR = 0.6, 138
RED = (255, 92, 70)
# what is heard of a blow -> (its sound, how loud)
TELL, TURN, HIT, HURT, HEAVY, FALL = "tell", "parry", "hit", "hurt", "heavy", "fall"

# name of the part it opens, shot, from which second of it, beats, light, blows (second of the shot, what)
CUTS = [
    ("start", None, 0, 4, 1, []), ("eyes", "first_eye", 0.3, 8, 1, []), ("earlier", None, 0, 4, 1, []),
    ("cross", "cross", 0.4, 14, 1.1, []), ("", "walk_in", 0.0, 7, 1.1, []),
    ("halka", "halka", 2.0, 8, 1.15, []), ("", "halka_two", 0.5, 7, 1.15, []),
    ("work", "strip", 1.0, 6, 1.3, []), ("", "dig", 1.0, 6, 1.25, []), ("", "make", 1.0, 6, 1.2, []), ("", "fish", 1.5, 6, 1.15, []),
    ("", "cook", 1.0, 6, 1.1, []), ("ready", "ready", 0.6, 6, 1.2, []),
    ("road", "west", 0.5, 7, 1.15, []), ("", "market", 3.7, 7, 1.15, []), ("", "acres", 3.7, 7, 1.1, []), ("", "grain", 3.7, 7, 1.1, []),
    ("", "city", 3.1, 8, 1.15, []),
    ("dogs", "dogs", 6.8, 7, 1.1, [(7.23, HIT), (7.63, TELL), (8.47, TURN), (8.53, FALL), (10.3, HIT)]),
    ("", "dogs", 11.0, 3, 1.1, [(11.47, TURN), (11.97, FALL)]),
    ("", "scav", 3.3, 5, 1.25, [(3.57, HIT), (3.63, TELL), (4.5, TURN), (5.3, HIT)]),
    ("", "scav", 12.1, 5, 1.25, [(12.3, HIT), (14.1, FALL)]),
    ("night", "works", 0.1, 4, 1.15, []), ("", "manhole", 0.4, 5, 1.2, []),
    ("down", "down", 4.0, 8, 1.45, []), ("", "lamp", 0.2, 6, 1.45, []),
    ("boss", "boss_low", 3.6, 6, 1.45, [(5.77, HIT)]),
    ("", "boss_over", 6.6, 3, 1.50, [(7.17, HIT)]),
    ("red", "boss_over", 8.4, 6, 1.50, [(8.53, TELL), (9.63, HIT), (10.37, HEAVY)]),
    ("", "boss_low", 20.2, 5, 1.45, [(20.4, TELL), (21.53, TURN), (22.7, HIT)]),
    ("", "boss_wide", 25.0, 3, 1.45, [(25.67, HIT)]),
    ("game", "boss_ui", 19.5, 12, 1.35, [(19.73, HIT), (19.93, TELL), (21.17, TURN), (22.07, HIT), (23.57, HURT), (24.47, HIT)]),
    ("half", "boss_over", 27.7, 6, 1.50, [(27.93, TELL), (28.0, HIT), (29.73, HEAVY)]),
    ("", "boss_low", 31.6, 3, 1.45, [(32.27, HIT)]),
    ("", "boss_low", 35.7, 4, 1.45, [(35.87, TELL), (37.13, TURN)]),
    ("", "boss_wide", 43.1, 3, 1.45, [(43.53, TELL), (44.67, TURN)]),
    ("last", "boss_over", 36.0, 10, 1.55, [(36.17, TELL), (37.4, TURN), (37.45, FALL)]),
    ("paid", "paid", 2.8, 7, 1.15, []), ("tower", "tower", 0.0, 19, 1.05, []),
    ("title", None, 0, 12, 1, []), ("two", "two", 0.6, 11, 1.2, []), ("end", None, 0, 2, 1, []),
]
# How far a picture is moved down (up is less than nothing) so that the bars do not take a head off.
SHIFT = {"dogs": 110, "walk_in": -60, "strip": 60, "make": 60, "cook": 90, "ready": 110, "paid": 60, "boss_over": 60, "boss_low": 40, "west": -100}
STARTS, TIMES, BLOWS = [], {}, []
_now = 0.0
for _part, _shot, _from, _beats, _light, _blows in CUTS:
    STARTS.append(_now)
    if _part:
        TIMES[_part] = _now
    BLOWS += [(round(_now + at - _from, 3), what) for at, what in _blows if 0 <= at - _from < _beats * BEAT]
    _now += _beats * BEAT
LENGTH = _now
T = TIMES
BANDS = [T["tower"] + s for s in (3.0, 4.2, 5.4, 6.6, 7.8)]
# part, seconds into it, how long, the line, and the word of it that has the colour of the mark it is about
CARDS = [
    ("work", 0.3, 7.6, "Somebody made everything I carry.", None), ("work", 11.0, 6.4, "Mostly me.", None),
    ("dogs", 0.8, 3.2, "Orange: turn it.", ("Orange", AMBER)), ("red", 0.4, 3.0, "Red: don't be there.", ("Red", RED)),
    ("half", 0.4, 3.0, "At half, it stops being polite.", None),
    ("tower", 1.0, 4.4, "One contract. One night.", None), ("tower", 6.6, 4.4, "What you bring home lights the tower.", None),
]
HALKA = [("halka", 0.6, 3.9, "Down the manhole at the Cokeworks. You will hear it first."), ("halka", 5.1, 3.7, "I don't pay for what somebody else finished."),
         ("paid", 0.4, 3.5, "Counted. The board's got room for your name again.")]
TYPED = [("eyes", 0.4, 3.6, "THE YARD UNDER THE COKEWORKS, 02:14"), ("earlier", 0.2, 2.0, "SIX HOURS EARLIER"), ("two", 3.6, 3.0, "HALKA SAID ONE.")]
PLACES = ["The west road", "The market", "Pleasant Acres", "Grainhold", "The City"]

_files = {}


def frames(shot):
    if shot not in _files:
        _files[shot] = sorted(glob.glob(f"{SHOTS}/{shot}/*.jpg"))
    return _files[shot]


def words(picture, now):
    def card(share, write):
        nonlocal picture
        if share > 0:
            layer = Image.new("RGB", (W, H))
            write(ImageDraw.Draw(layer))
            picture = lay(picture, layer, share)

    for part, after, held, text, tint in CARDS:
        start = T[part] + after

        def line(draw, text=text, tint=tint):
            face, x, y = font("head", 74), 110, H - BAR - 124
            if tint:
                draw.text((x, y), tint[0], font=face, fill=tint[1])
                x += face.getlength(tint[0])
                text = text[len(tint[0]):]
            draw.text((x, y), text, font=face, fill=(240, 238, 230))
        card(showing(now, start, start + held, 0.12, 0.3), line)
    for part, after, held, text in HALKA:
        start = T[part] + after

        def said(draw, text=text):
            spaced(draw, (110, H - BAR - 118), "HALKA", font("head", 30), AMBER, 3)
            draw.text((110, H - BAR - 86), text, font=font("head", 58), fill=(240, 238, 230))
        card(showing(now, start, start + held), said)
    for part, after, held, text in TYPED:
        start = T[part] + after

        def typed(draw, text=text, start=start, part=part):
            face = font("mono", 44)
            y = H / 2 - 24 if part == "earlier" else H - BAR + 46
            draw.text(((W - face.getlength(text)) / 2, y), text[:int((now - start) * 26) + 1], font=face, fill=PALE)
        card(showing(now, start, start + held, 0.1, 0.25), typed)
    for i, text in enumerate(PLACES):
        start = T["road"] + i * 7 * BEAT
        card(showing(now, start + 0.1, start + 7 * BEAT - 0.1, 0.2, 0.2),
             lambda draw, text=text: spaced(draw, (110, H - BAR - 74), text.upper(), font("head", 40), (240, 238, 230), 9))
    return picture


def title(since):
    """The name comes on as the tower's sign does, but by someone who knows which fuse to kick: all of it, nearly at once."""
    text, face, gap = "LAST NEON", font("head", 260), 34
    sign, tube = Image.new("RGB", (W, H)), Image.new("RGB", (W, H))
    a, b = ImageDraw.Draw(sign), ImageDraw.Draw(tube)
    x, y = (W - width(text, face, gap)) / 2, H / 2 - 200
    dice = random.Random(4)
    for letter in text:
        on = dice.uniform(0.0, 0.25)
        a.text((x, y), letter, font=face, fill=(20, 23, 27))
        if since > on and not on + 0.08 < since < on + 0.16:
            b.text((x, y), letter, font=face, fill=(255, 196, 128))
        x += a.textlength(letter, font=face) + gap
    glow = tube.resize((W // 4, H // 4)).filter(ImageFilter.GaussianBlur(14)).resize((W, H))
    near = tube.resize((W // 2, H // 2)).filter(ImageFilter.GaussianBlur(6)).resize((W, H))
    out = ImageChops.add(ImageChops.add(sign, glow.point(lambda v: int(v * 0.75))), near.point(lambda v: int(v * 0.5)))
    out = ImageChops.lighter(out, tube)
    small = font("mono", 40)
    for i, line in enumerate(("Skills that feed each other.", "Fights you can read.", "Nothing for sale.")):
        share = showing(since, 1.8 + 1.2 * i, 9, 0.3, 0.3)
        if share > 0:
            layer = Image.new("RGB", (W, H))
            ImageDraw.Draw(layer).text(((W - small.getlength(line)) / 2, H / 2 + 120 + 58 * i), line, font=small, fill=PALE)
            out = lay(out, layer, share)
    return ImageEnhance.Brightness(out).enhance(ease((12 * BEAT - since) / 0.4))


def draw(number):
    now = number / RATE
    i = max(k for k, start in enumerate(STARTS) if start <= now + 1e-6)
    part, shot, begin, beats, light, _ = CUTS[i]
    since = now - STARTS[i]
    if part == "title":
        picture = title(since)
    elif shot:
        files = frames(shot)
        picture = Image.open(files[min(int(round((since + begin) * RATE)), len(files) - 1)]).convert("RGB")
        picture = ImageEnhance.Brightness(picture).enhance(light)
        if part != "game" and shot in SHIFT:
            picture = ImageChops.offset(picture, 0, SHIFT[shot])
        near = 1.0
        for at, what in BLOWS:  # the picture flinches where a turned or a heavy blow lands
            if what in (TURN, HEAVY, FALL) and STARTS[i] <= at <= now < at + 0.3:
                near = 1 + 0.035 * (1 - (now - at) / 0.3) ** 2
        if near > 1:
            left, top = W * (1 - 1 / near) / 2, H * (1 - 1 / near) / 2
            picture = picture.resize((W, H), Image.BICUBIC, box=(left, top, W - left, H - top))
        if part in ("eyes", "cross", "tower", "two", "down"):
            picture = ImageEnhance.Brightness(picture).enhance(ease(since / 1.0))
    else:
        picture = Image.new("RGB", (W, H))
    grain = Image.effect_noise((W // 2, H // 2), 5).resize((W, H)).convert("RGB")
    picture = ImageChops.add(picture, grain, 1, -128)
    height = BAR
    if part == "game":  # the bars draw back where the interface shows
        height = int(BAR * (1 - min(ease(since / 0.25), ease((beats * BEAT - since) / 0.15))))
    if height > 0:
        d = ImageDraw.Draw(picture)
        d.rectangle((0, 0, W, height), fill=(0, 0, 0))
        d.rectangle((0, H - height, W, H), fill=(0, 0, 0))
    return words(picture, now)


def stretch(job):
    index, start, end = job
    path = f"{OUT}/contract_{index:02d}.mp4"
    pipe = subprocess.Popen(["ffmpeg", "-y", "-loglevel", "error", "-f", "rawvideo", "-pix_fmt", "rgb24", "-s", f"{W}x{H}", "-r", str(RATE),
                             "-i", "-", "-c:v", "libx264", "-preset", "veryfast", "-crf", "15", "-pix_fmt", "yuv420p", path], stdin=subprocess.PIPE)
    for number in range(start, end):
        pipe.stdin.write(draw(number).tobytes())
    pipe.stdin.close()
    if pipe.wait():
        raise SystemExit(f"ffmpeg would not write {path}")
    return path


if __name__ == "__main__":
    what = sys.argv[1]
    json.dump({"length": LENGTH, "times": TIMES, "bands": BANDS, "blows": BLOWS, "cuts": STARTS}, open(f"{OUT}/contract_plan.json", "w"))
    if what == "plan":
        print(f"{LENGTH:.1f} s", {k: round(v, 1) for k, v in TIMES.items()})
        for part, shot, begin, beats, _, _ in CUTS:
            if shot and (begin + beats * BEAT) * RATE > len(frames(shot)) + 1:
                print("too short:", shot, begin + beats * BEAT, len(frames(shot)) / RATE)
    elif what == "still":
        marks = [float(m) for m in sys.argv[2].split(",")]
        wide = 3
        sheet = Image.new("RGB", (640 * wide, 360 * ((len(marks) + wide - 1) // wide)))
        for i, mark in enumerate(marks):
            sheet.paste(draw(int(mark * RATE)).resize((640, 360)), (i % wide * 640, i // wide * 360))
        sheet.save(sys.argv[3], quality=88)
    elif what == "picture":
        total, step = int(LENGTH * RATE), 150
        jobs = [(i, a, min(a + step, total)) for i, a in enumerate(range(0, total, step))]
        with ProcessPoolExecutor(5) as crew:
            parts = list(crew.map(stretch, jobs))
        open(f"{OUT}/contract_parts.txt", "w").write("".join(f"file '{p}'\n" for p in parts))
        subprocess.run(["ffmpeg", "-y", "-loglevel", "error", "-f", "concat", "-safe", "0", "-i", f"{OUT}/contract_parts.txt", "-c", "copy",
                        f"{OUT}/contract_picture.mp4"], check=True)
        for path in parts:
            os.remove(path)
