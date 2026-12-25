"""Cuts the gameplay collage from the frames of `client/films/collage.txt`: `collage.py picture`, `<python with numpy> collage.py sound`,
`collage.py join`, or `collage.py still 3,14.5 out.jpg`. Everything lands on a beat: 120 a minute, two seconds a bar. Needs Pillow and ffmpeg.
"""
import os, subprocess, sys, wave
from concurrent.futures import ProcessPoolExecutor

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "../.."))
SHOTS, OUT = f"{ROOT}/target/film/collage", f"{ROOT}/target/film"
FONTS = f"{ROOT}/client/assets/third_party/fonts"
W, H, RATE, LENGTH, GAP = 1920, 1080, 30, 38.0, 8
TITLE = 34.0
WALL = ["market", "fields", "coke", "gate", "chase", "acres", "deer", "canal", "city2"]


def columns(names, start, step):
    wide = (W - GAP * (len(names) - 1)) // len(names)
    return [(start + i * step, name, second, (i * (wide + GAP), 0, wide, H)) for i, (name, second) in enumerate(names)]


def wall(start, step):
    wide, high = (W - 2 * GAP) // 3, (H - 2 * GAP) // 3
    order = [4, 0, 8, 2, 6, 1, 7, 3, 5]
    return [(start + order.index(i) * step, name, 0.4, (i % 3 * (wide + GAP), i // 3 * (high + GAP), wide, high)) for i, name in enumerate(WALL)]


FULL = (0, 0, W, H)
# from, to, then each piece: when it appears, shot, second of the shot it starts on, where (x, y, width, height)
SCENES = [
    (0, 2, [(0, "tower", 0.2, FULL)]), (2, 4, [(2, "market", 1.2, FULL)]), (4, 5, [(4, "coke", 0.3, FULL)]), (5, 6, [(5, "acres", 1.6, FULL)]),
    (6, 7, [(6, "deer", 3.4, FULL)]), (7, 8, [(7, "fields", 2.3, FULL)]),
    (8, 12, columns([("canal", 0.2), ("gate", 0.3), ("city2", 0.3), ("coke", 1.0)], 8, 0.5)),
    (12, 16, [(12, "chase", 1.0, FULL)]), (16, 18, [(16, "swerve", 0.5, FULL)]), (18, 22, [(18, "fight", 0.0, FULL)]),
    (22, 24, [(22, "sweeper", 7.1, FULL)]), (24, 28, columns([("fish", 2.0), ("salvage", 0.4)], 24, 1.0)),
    (28, TITLE, wall(28, 0.25)),
]
WORDS = [("Run anywhere", 0.5, 4), ("Any road", 8, 12), ("They keep up now", 12.5, 16), ("Turn", 17, 18), ("Fight", 18.5, 22), ("Read the blow, step out", 22.25, 24),
         ("Live off it", 25, 28)]


def piece(shot, second, box):
    from PIL import Image
    count = len(os.listdir(f"{SHOTS}/{shot}"))
    names = sorted(os.listdir(f"{SHOTS}/{shot}"))
    picture = Image.open(f"{SHOTS}/{shot}/{names[min(max(int(second * RATE + 0.5), 0), count - 1)]}").convert("RGB")
    _, _, w, h = box
    share = max(w / W, h / H)
    cut_w, cut_h = w / share, h / share
    left, top = (W - cut_w) / 2, (H - cut_h) / 2
    return picture.resize((w, h), Image.LANCZOS, box=(left, top, left + cut_w, top + cut_h))


def draw(number):
    from PIL import Image, ImageDraw, ImageEnhance, ImageFilter, ImageFont
    now = number / RATE
    canvas = Image.new("RGB", (W, H), (8, 9, 11))
    for start, end, pieces in SCENES:
        if not start <= now < end:
            continue
        for at, shot, second, box in pieces:
            if now + 1e-6 < at:
                continue
            tile = piece(shot, second + now - at, box)
            fresh = 1 - (now - at) / 0.2
            if fresh > 0 and at > 0:  # each lands with a short flare on its beat
                tile = ImageEnhance.Brightness(tile).enhance(1 + 0.8 * fresh)
            canvas.paste(tile, box[:2])
    for text, start, end in WORDS:
        if start <= now < end:
            face = ImageFont.truetype(f"{FONTS}/barlow_condensed/BarlowCondensed-SemiBold.ttf", 104)
            high = 60 if text == "Fight" else H - 200  # clear of the chat box
            shade = Image.new("L", (W, H))
            ImageDraw.Draw(shade).text((90, high), text, font=face, fill=255, stroke_width=6)
            canvas = Image.composite(Image.new("RGB", (W, H)), canvas, shade.filter(ImageFilter.GaussianBlur(10)).point(lambda v: v * 7 // 10))
            ImageDraw.Draw(canvas).text((90, high), text, font=face, fill=(240, 238, 230))
    if now >= TITLE:
        face = ImageFont.truetype(f"{FONTS}/barlow_condensed/BarlowCondensed-SemiBold.ttf", 280)
        sign = Image.new("RGB", (W, H))
        ImageDraw.Draw(sign).text((W / 2, H / 2), "LAST NEON", font=face, fill=(255, 196, 128), anchor="mm")
        since = now - TITLE
        lit = 0.2 if since < 0.5 and number % 5 in (1, 2) else 1.0
        glow = sign.filter(ImageFilter.GaussianBlur(40))
        canvas = Image.blend(Image.new("RGB", (W, H)), Image.composite(sign, glow, sign.convert("L")), lit * min(1, max(0, (LENGTH - now) / 0.8)))
    return canvas


def stretch(job):
    index, start, end = job
    path = f"{OUT}/collage_{index:02d}.mp4"
    pipe = subprocess.Popen(["ffmpeg", "-y", "-loglevel", "error", "-f", "rawvideo", "-pix_fmt", "rgb24", "-s", f"{W}x{H}", "-r", str(RATE), "-i", "-",
                             "-c:v", "libx264", "-preset", "medium", "-crf", "23", "-pix_fmt", "yuv420p", path], stdin=subprocess.PIPE)
    for number in range(start, end):
        pipe.stdin.write(draw(number).tobytes())
    pipe.stdin.close()
    if pipe.wait():
        raise SystemExit(f"ffmpeg would not write {path}")
    return path


def sound():
    import numpy as np
    sr = 48000
    n = int(LENGTH * sr)
    rng = np.random.default_rng(7)
    music, drums = np.zeros((2, n)), np.zeros((2, n))
    ducked = np.ones(n)

    def tone(midi):
        return 440 * 2 ** ((midi - 69) / 12)

    def put(track, wave_, at, gain, pan=0.0):
        i = int(at * sr)
        m = min(len(wave_), n - i)
        if m > 0:
            track[0, i:i + m] += wave_[:m] * gain * (1 - pan) ** 0.5
            track[1, i:i + m] += wave_[:m] * gain * (1 + pan) ** 0.5

    def band(x, low, high):
        size = len(x)
        f = np.fft.rfftfreq(size, 1 / sr)
        return np.fft.irfft(np.fft.rfft(x) / (1 + (f / high) ** 4) * (1 - 1 / (1 + (f / low) ** 4)), size)

    def saw(freq, seconds, cutoff):
        s = np.arange(int(seconds * sr)) / sr
        return band(sum(2 * ((freq * d * s + rng.random()) % 1) - 1 for d in (0.994, 1.0, 1.006)) / 3, 30, cutoff)

    s = np.arange(int(0.4 * sr)) / sr
    kick = np.sin(2 * np.pi * (48 * s + 9 * (1 - np.exp(-s * 28)))) * np.exp(-s * 9)
    clap = band(rng.standard_normal(len(s)), 900, 6000) * np.exp(-s * 18)
    hat = band(rng.standard_normal(len(s)), 7000, 15000) * np.exp(-s * 60)
    s2 = np.arange(int(3 * sr)) / sr
    boom = np.sin(2 * np.pi * (34 * s2 + 12 * (1 - np.exp(-s2 * 9)))) * np.exp(-s2 * 1.6) + 0.35 * band(rng.standard_normal(len(s2)), 60, 900) * np.exp(-s2 * 4)
    chords = [(38, (62, 65, 69, 72)), (34, (62, 65, 70, 74)), (41, (60, 65, 69, 72)), (36, (60, 64, 67, 74))]
    for bar in range(int(TITLE / 2)):
        at = bar * 2.0
        root, notes = chords[bar % 4]
        full = bar >= 4
        quiet = bar in (12, 13)  # the work scenes breathe
        bright = 900 + 160 * bar
        for note in notes:
            pad = saw(tone(note - 12), 2.0, bright)
            edge = np.minimum(1, np.minimum(np.arange(len(pad)) / (0.05 * sr), np.arange(len(pad))[::-1] / (0.05 * sr)))
            put(music, pad * edge, at, 0.12, (note % 5 - 2) / 4)
        for eighth in range(8):
            low = saw(tone(root - (0 if eighth % 4 == 3 else 12)), 0.24, 420 + 40 * bar)
            put(music, low * np.exp(-np.arange(len(low)) / sr * 5), at + eighth * 0.25, 0.55)
        for sixteenth in range(16):
            note = saw(tone(notes[(sixteenth * 3) % 4] + (12 if sixteenth % 8 > 4 else 0)), 0.22, 2600)
            line = note * np.exp(-np.arange(len(note)) / sr * 16)
            put(music, line, at + sixteenth * 0.125, 0.22, 0.6 if sixteenth % 2 else -0.6)
            put(music, line, at + sixteenth * 0.125 + 0.375, 0.08, -0.6 if sixteenth % 2 else 0.6)
            if bar >= 2 and not quiet:
                put(drums, hat, at + sixteenth * 0.125, 0.10 if sixteenth % 4 == 2 else 0.05, 0.2)
        for beat in range(4):
            if not quiet or beat == 0:
                put(drums, kick, at + beat * 0.5, 0.85)
                i = int((at + beat * 0.5) * sr)
                m = min(int(0.3 * sr), n - i)
                ducked[i:i + m] = np.minimum(ducked[i:i + m], 0.35 + 0.65 * np.arange(m) / m)
            if full and not quiet and beat % 2:
                put(drums, clap, at + beat * 0.5, 0.4)
    for at in (0, 8, 12, 16, 22, 28, TITLE):
        put(drums, boom, at, 0.8)
    for end in (8, 12, 28, TITLE):  # a breath in before the big cuts
        m = int(1.5 * sr)
        put(drums, band(rng.standard_normal(m), 800, 7000) * np.linspace(0, 1, m) ** 3, end - 1.5, 0.35)
    for note in (38, 50, 57, 62, 65, 69):
        last = saw(tone(note), LENGTH - TITLE, 1300)
        put(music, last * np.exp(-np.arange(len(last)) / sr * 0.9), TITLE, 0.2)
    mix = np.tanh((music * ducked + drums) * 0.9)
    mix[:, -sr:] *= np.linspace(1, 0, sr)
    mix *= 0.85 / np.abs(mix).max()
    with wave.open(f"{OUT}/collage.wav", "wb") as w:
        w.setnchannels(2)
        w.setsampwidth(2)
        w.setframerate(sr)
        w.writeframes((mix.T * 32767).astype(np.int16).tobytes())


if __name__ == "__main__":
    what = sys.argv[1]
    if what == "still":
        from PIL import Image
        marks = [float(m) for m in sys.argv[2].split(",")]
        sheet = Image.new("RGB", (640 * 3, 360 * ((len(marks) + 2) // 3)))
        for i, mark in enumerate(marks):
            sheet.paste(draw(int(mark * RATE)).resize((640, 360)), (i % 3 * 640, i // 3 * 360))
        sheet.save(sys.argv[3], quality=88)
    elif what == "picture":
        total, step = int(LENGTH * RATE), 190
        with ProcessPoolExecutor(6) as crew:
            parts = list(crew.map(stretch, [(i, a, min(a + step, total)) for i, a in enumerate(range(0, total, step))]))
        with open(f"{OUT}/collage_parts.txt", "w") as f:
            f.write("".join(f"file '{p}'\n" for p in parts))
        subprocess.run(["ffmpeg", "-y", "-loglevel", "error", "-f", "concat", "-safe", "0", "-i", f"{OUT}/collage_parts.txt", "-c", "copy",
                        f"{OUT}/collage_picture.mp4"], check=True)
        for part in parts:
            os.remove(part)
    elif what == "sound":
        sound()
    elif what == "join":
        subprocess.run(["ffmpeg", "-y", "-loglevel", "error", "-i", f"{OUT}/collage_picture.mp4", "-i", f"{OUT}/collage.wav", "-c:v", "copy", "-c:a", "aac",
                        "-b:a", "192k", "-movflags", "+faststart", f"{OUT}/last-neon-collage.mp4"], check=True)
