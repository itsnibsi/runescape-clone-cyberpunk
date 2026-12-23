"""The trailer's sound, made from nothing: `<python with numpy> score.py plan.json voices_dir out.wav`.

`plan.json` comes from cut.py and says when things happen; the music is written to it at 80 beats a minute, three seconds a bar.
"""
import json, sys, wave
import numpy as np

SR = 48000
plan = json.load(open(sys.argv[1]))
N = int(plan["length"] * SR)
rng = np.random.default_rng(61)
dry, wet, said = np.zeros((2, N)), np.zeros((2, N)), np.zeros((2, N))
A4 = {"C": -9, "Db": -8, "D": -7, "Eb": -6, "E": -5, "F": -4, "Gb": -3, "G": -2, "Ab": -1, "A": 0, "Bb": 1, "B": 2}


def hz(note):
    return 440 * 2 ** ((A4[note[:-1]] + 12 * (int(note[-1]) - 4)) / 12)


def put(sound, at, gain=1.0, pan=0.0, room=0.3, to=None):
    i = int(at * SR)
    if sound.ndim == 1:
        sound = np.stack([sound * np.cos((pan + 1) * np.pi / 4), sound * np.sin((pan + 1) * np.pi / 4)]) * 1.2
    if i < 0:
        sound, i = sound[:, -i:], 0
    n = min(sound.shape[1], N - i)
    if n > 0:
        (dry if to is None else to)[:, i:i + n] += sound[:, :n] * gain
        wet[:, i:i + n] += sound[:, :n] * gain * room


def quick(n):
    """The next length a Fourier transform is fast at."""
    top = 2 ** int(np.ceil(np.log2(n)))
    return min(m for m in (top, top * 3 // 4, top * 5 // 8, top * 9 // 16) if m >= n)


def band(x, low, high, soft=0.35):
    """Keep `low` to `high` hertz, with soft edges."""
    size = quick(x.shape[-1])
    f = np.maximum(np.fft.rfftfreq(size, 1 / SR), 1e-3)
    keep = 1 / (1 + (low / f) ** (2 / soft)) / (1 + (f / high) ** (2 / soft))
    return np.fft.irfft(np.fft.rfft(x, size) * keep, size)[..., :x.shape[-1]]


def loudness(x, over):
    run = np.concatenate([np.zeros(over), np.cumsum((x ** 2).mean(0)), np.full(over, (x ** 2).mean(0).sum())])
    return np.sqrt(np.maximum(run[over + over // 2:-over + over // 2][:x.shape[1]] - run[over // 2:][:x.shape[1]], 0) / over)


def t(seconds):
    return np.arange(int(seconds * SR)) / SR


def shape(x, rise, fall):
    n = x.shape[-1]
    e = np.ones(n)
    a, b = min(int(rise * SR), n), min(int(fall * SR), n)
    e[:a] = np.sin(np.linspace(0, np.pi / 2, a)) ** 2
    e[n - b:] *= np.cos(np.linspace(0, np.pi / 2, b)) ** 2
    return x * e


def saws(f, seconds, voices=7, spread=0.006):
    x = np.zeros((2, int(seconds * SR)))
    for v in range(voices):
        d = f * (1 + spread * (v - (voices - 1) / 2) / voices * 2)
        drift = 0.0015 * np.sin(2 * np.pi * (0.13 + 0.05 * v) * t(seconds) + v)
        phase = np.cumsum(d * (1 + drift)) / SR + rng.random()
        s = 2 * (phase % 1) - 1
        pan = v / (voices - 1)
        x[0] += s * np.sqrt(1 - pan)
        x[1] += s * np.sqrt(pan)
    return x / voices


def strings(notes, at, seconds, gain, bright=1400, rise=0.6, fall=1.2, room=0.55):
    for note in notes:
        x = saws(hz(note), seconds + fall)
        put(shape(band(x, 60, bright), rise, fall), at, gain / len(notes) ** 0.5, room=room)


def choir(notes, at, seconds, gain, rise=1.0, fall=2.0):
    for note in notes:
        x = saws(hz(note), seconds + fall, 9, 0.011)
        x = band(x, 500, 900, 0.5) + 0.6 * band(x, 1000, 1400, 0.4) + 0.12 * band(x, 2500, 3200, 0.4)
        put(shape(x, rise, fall), at, gain / len(notes) ** 0.5, room=0.9)


def piano(note, at, gain=0.3, seconds=4.0, pan=0.0):
    f, s, x = hz(note), t(seconds), 0
    for k in range(1, 9):
        x = x + np.sin(2 * np.pi * f * k * np.sqrt(1 + 0.0004 * k * k) * s) * np.exp(-s * (0.7 + 0.55 * k)) / k ** 1.5
    knock = band(rng.standard_normal(s.size), 200, 900) * np.exp(-s * 70)
    put(shape(x + knock * 0.15, 0.004, 0.4), at, gain, pan, 0.6)


def pluck(note, at, gain, bright=900, seconds=0.35):
    x = saws(hz(note), seconds, 5, 0.004).mean(0) * np.exp(-t(seconds) * 11)
    put(shape(band(x, 45, bright), 0.003, 0.05), at, gain, rng.uniform(-0.25, 0.25), 0.2)


def boom(at, gain=1.0, low=42, high=120, decay=3.2, room=0.45):
    s = t(1.8)
    f = low + (high - low) * np.exp(-s * 22)
    x = np.sin(2 * np.pi * np.cumsum(f) / SR) * np.exp(-s * decay)
    x += band(rng.standard_normal(s.size), 80, 1800) * np.exp(-s * 32) * 0.7
    put(np.tanh(1.7 * x), at, gain * 0.62, room=room)


def tom(at, gain, f=85, pan=0.0):
    s = t(0.7)
    x = np.sin(2 * np.pi * np.cumsum(f * (1 + 0.6 * np.exp(-s * 30))) / SR) * np.exp(-s * 8)
    put(x + band(rng.standard_normal(s.size), 300, 2500) * np.exp(-s * 50) * 0.4, at, gain, pan, 0.4)


def clang(at, gain, f=310, pan=0.0, decay=5):
    s = t(1.6)
    x = sum(np.sin(2 * np.pi * f * r * s + r) * np.exp(-s * decay * (0.6 + 0.4 * r)) for r in (1, 1.51, 2.27, 2.93, 4.11, 5.43))
    put(x / 3 + band(rng.standard_normal(s.size), 1500, 7000) * np.exp(-s * 60) * 0.5, at, gain, pan, 0.55)


def switch(at, gain=0.5):
    """A breaker thrown somewhere large: a clack, a thump and the lamps' hum coming up."""
    s = t(0.4)
    put(band(rng.standard_normal(s.size), 900, 5200) * np.exp(-s * 90), at, gain * 1.3, room=0.8)
    put(band(rng.standard_normal(s.size), 60, 260) * np.exp(-s * 18), at + 0.02, gain * 3, room=0.6)
    s = t(3.0)
    hum = sum(np.sin(2 * np.pi * 100 * k * s) / k for k in (1, 2, 3, 5))
    put(shape(hum, 0.15, 2.6) * 0.05, at, gain, room=0.5)


def tick(at, gain, pan=0.0):
    s = t(0.06)
    put(band(rng.standard_normal(s.size), 5000, 12000) * np.exp(-s * 90), at, gain, pan, 0.15)


def riser(at, seconds, gain):
    s = t(seconds)
    x = rng.standard_normal((2, s.size))
    out, parts = np.zeros_like(x), 8
    for k in range(parts):
        centre = 250 * 2 ** (k * 0.65)
        out += band(x, centre * 0.7, centre * 1.5) * np.exp(-((s / seconds * parts - k - 0.5) / 1.3) ** 2)
    put(out * (s / seconds) ** 2, at, gain, room=0.4)


def noise(at, seconds, low, high, gain, rise=1.0, fall=1.0, wobble=0.0):
    x = band(rng.standard_normal((2, int(seconds * SR))), low, high)
    if wobble:
        x *= 1 + wobble * np.sin(2 * np.pi * 0.17 * t(seconds)) * np.sin(2 * np.pi * 0.07 * t(seconds) + 1)
    put(shape(x, rise, fall), at, gain, room=0.15)


def crackle(at, seconds, gain):
    x = np.zeros(int(seconds * SR))
    for _ in range(int(seconds * 13)):
        i, n = int(rng.uniform(0, seconds - 0.05) * SR), int(rng.uniform(0.002, 0.02) * SR)
        x[i:i + n] += rng.standard_normal(n) * np.exp(-np.linspace(0, 5, n)) * rng.uniform(0.2, 1) ** 2
    put(shape(band(x, 700, 6000), 0.8, 1.5), at, gain, room=0.1)


def voice(name, at, gain, worn, room):
    """The tower's own voice: through old speakers down a long hall. `worn` 1 is barely hanging on, 0 is right beside you."""
    with wave.open(f"{sys.argv[2]}/{name}.wav") as w:
        raw = np.frombuffer(w.readframes(w.getnframes()), np.int16).astype(float) / 32768
        rate = w.getframerate()
    slow = 0.93  # a shade lower and slower than it was recorded
    x = np.interp(np.arange(0, raw.size, rate * slow / SR), np.arange(raw.size), raw)
    x = np.concatenate([x, np.zeros(SR)])
    x = band(x, 330 - 180 * (1 - worn), 3300 + 4500 * (1 - worn), 0.25)
    x = np.tanh(x / np.abs(x).max() * (1.4 + 1.8 * worn)) * 0.8
    flutter = 1 - worn * 0.22 * (np.interp(np.arange(x.size), np.arange(0, x.size + 2400, 2400), rng.random(x.size // 2400 + 2)[:len(np.arange(0, x.size + 2400, 2400))]) ** 2)
    put(x * flutter, at, gain, room=room, to=said)
    for k, late in enumerate((0.23, 0.51)):
        put(band(x, 400, 2000) * 0.22 * worn / (k + 1), at + late, gain, (-0.6, 0.6)[k], room)
    if worn > 0.2:
        noise(at - 0.25, x.size / SR, 1500, 5000, 0.012 * worn, 0.1, 0.4)


def chime(at, gain, tired=0.0):
    for k, note in enumerate(("A4", "F4", "D4")):
        s = t(2.2)
        f = hz(note) * (1 - tired * 0.012 * k)
        x = (np.sin(2 * np.pi * f * s) + 0.35 * np.sin(2 * np.pi * f * 2.76 * s) * np.exp(-s * 4)) * np.exp(-s * 2)
        put(shape(x, 0.005, 0.5), at + 0.42 * k, gain, room=0.9)


T = plan["times"]
BEAT = 0.75

# ---- the empty tower ----
noise(0, T["zero"] + 0.6, 90, 420, 0.05, 3, 0.1, 0.6)
chime(0.7, 0.16, 1)
crackle(T["fire"], 9.5, 0.55)
for note, g in (("D1", 0.5), ("D2", 0.35), ("A2", 0.14)):
    put(shape(band(saws(hz(note), T["zero"] - 4), 25, 260), 5, 0.06), 4, g, room=0.4)
strings(["D3", "A3", "E4"], T["fire"] + 4.5, 5.5, 0.12, 700, 4, 3)
strings(["Bb2", "F3", "D4", "A4"], T["dark"], T["zero"] - T["dark"] - 0.05, 0.17, 1000, 3, 0.06)
for k, note in enumerate(("D5", "A4", "F4", "E4")):
    piano(note, T["dark"] + 0.75 + k * 1.5, 0.12, pan=0.2)
boom(T["dark"], 0.7, 32, 70, 2)

# ---- the walk in ----
walk, fight, quiet = T["walker"], T["rats"], T["quiet"]
noise(walk, 7, 1200, 9000, 0.012, 0.4, 1.5)  # rain
boom(walk, 0.9)
roots = ["D2", "D2", "Bb1", "F2", "D2", "C2", "Bb1", "D2", "D2"]
for i in range(int((fight - walk) / (BEAT / 2))):
    at = walk + i * BEAT / 2
    root = roots[int((at - walk) // 3) % len(roots)]
    pluck(root, at, 0.16 + 0.1 * (i % 4 == 0) + 0.004 * i, 500 + 16 * i)
    if i % 2 and at > walk + 6:
        tick(at, 0.05, 0.3 * (-1) ** (i // 2))
for i, chord in enumerate((["D3", "F3", "A3"], ["D3", "F3", "A3"], ["D3", "F3", "Bb3"], ["C3", "F3", "A3"], ["D3", "F3", "A3"],
                           ["E3", "G3", "C4"], ["D3", "F3", "Bb3"], ["D3", "F3", "A3"], ["D3", "G3", "A3"])):
    if walk + 3 * i < fight:
        strings(chord, walk + 3 * i, 3, 0.13 + 0.008 * i, 900 + 60 * i)
for k, (note, at) in enumerate((("D5", 0), ("A4", 1.5), ("F4", 3), ("E4", 4.5), ("D5", 9), ("A4", 10.5), ("Bb4", 12), ("A4", 13.5))):
    piano(note, walk + at, 0.16, pan=0.15)
for i in range(4):
    boom(walk + 6 + 3 * i, 0.45 + 0.05 * i)
boom(T["threshold"], 1.0, 34, 90, 2)
riser(fight - 2.2, 2.2, 0.12)

# ---- housekeeping ----
bars = int(round((quiet - fight) / 3)) + 1
for i in range(int((quiet - fight) / (BEAT / 4))):
    at = fight + i * BEAT / 4
    root = ("D2", "D2", "Eb2", "D2", "F2", "Eb2")[int((at - fight) // 3) % 6]
    if i % 4 != 2:
        pluck(root, at, 0.26 + 0.12 * (i % 4 == 0), 1100 + 5 * i, 0.22)
    if i % 2 == 0:
        tick(at, 0.09 if i % 4 else 0.05, 0.4 * (-1) ** (i // 2))
for bar in range(bars):
    at = fight + 3 * bar
    if at >= quiet - 0.1:
        break
    for hit, g in ((0, 1.0), (1.125, 0.6), (1.5, 0.8), (2.625, 0.55)):
        if at + hit < quiet - 0.1:
            boom(at + hit, g * 0.85, 46, 150, 6)
    for hit, f in ((0.75, 120), (2.25, 120), (2.4375, 95), (2.8125, 80)):
        if at + hit < quiet - 0.1:
            tom(at + hit, 0.35, f, rng.uniform(-0.5, 0.5))
    clang(at + 0.75, 0.10, 290 + 40 * (bar % 2), 0.4)
    strings(["D3", "Eb3", "A3"] if bar % 2 else ["D3", "F3", "Ab3"], at, 2.8, 0.17, 1500 + 200 * bar, 0.15, 0.3, 0.3)
noise(T["sweeper"], quiet - T["sweeper"], 45, 190, 0.16, 0.6, 0.05, 0.4)  # its motor
for at in plan["blows"]:
    clang(at, 0.30, 210, rng.uniform(-0.3, 0.3), 7)
    boom(at, 0.5, 50, 180, 9)
boom(quiet, 1.25, 30, 150, 1.5, 0.9)
clang(quiet, 0.35, 150, 0, 2.2)

# ---- the lamp ----
lamp = T["lamp"]
noise(quiet + 0.4, 5, 90, 500, 0.03, 1.5, 1, 0.5)
piano("D4", quiet + 2.25, 0.14)
switch(lamp, 0.8)
strings(["Bb2", "F3", "D4", "F4"], lamp, 3, 0.26, 1500, 0.9, 1.5)
strings(["C3", "G3", "E4", "G4"], lamp + 3, 1.5, 0.24, 1500, 0.5, 1.5)
for k, note in enumerate(("D5", "A5", "F5", "E5", "D5", "C5")):
    piano(note, lamp + k * 0.75, 0.24, pan=0.2)
boom(lamp, 0.5, 38, 80, 2)

# ---- work, street, band: the same four chords from here to the end, wider every time ----
work, street, tower, world, crown, beacon, title = (T[k] for k in ("work", "street", "band", "world", "crown", "beacon", "title"))
ROUND = [("Bb1", ["D3", "F3", "Bb3", "D4"]), ("F1", ["C3", "F3", "A3", "C4"]), ("C2", ["E3", "G3", "C4", "E4"]), ("D2", ["F3", "A3", "D4", "F4"])]
TUNE = ["F5", "D5", "C5", "A4", "A4", "C5", "F5", "C5", "E5", "G5", "E5", "C5", "D5", "A4", "F5", "E5"]
bar = 0
at = work
while at < crown - 0.1:
    root, chord = ROUND[bar % 4]
    size = (at - work) / (crown - work)
    big = at >= world - 0.1
    held = tower - 0.1 <= at < tower + 2.9  # it holds its breath before the first windows
    strings(chord, at, 3, 0.17 + 0.22 * size, 1100 + 2600 * size, 0.25, 0.9)
    strings([root], at, 3, 0.2 + 0.12 * size, 420, 0.1, 0.5, 0.2)
    if big:
        choir([n[:-1] + str(int(n[-1]) + 1) for n in chord[1:]], at, 3, 0.10 + 0.16 * size, 0.6, 1.2)
    if not held:
        for i in range(8):
            when = at + i * BEAT / 2
            pluck(root[:-1] + "2", when, 0.17 + 0.10 * (i % 2 == 0), 800 + 1500 * size)
            pluck(chord[(i * 2) % 4][:-1] + "5", when, 0.05 + 0.04 * size, 3500)
            tick(when + BEAT / 4, 0.03 + 0.05 * size, 0.4 * (-1) ** i)
    if at >= street - 0.1 and not held:
        for hit, g in ((0, 0.75), (1.5, 0.5), (2.625, 0.35)):
            boom(at + hit, g * (0.75 + 0.45 * size), 44, 130, 5)
        if big:
            for hit in (0.75, 1.875, 2.25, 2.8125):
                tom(at + hit, 0.22 + 0.22 * size, 110 - 12 * hit, rng.uniform(-0.6, 0.6))
    for i in range(4):
        piano(TUNE[(bar * 4 + i) % 16], at + i * BEAT, 0.15 + 0.09 * size, 3, 0.2)
        if big:
            strings([TUNE[(bar * 4 + i) % 16]], at + i * BEAT, 0.7, 0.05 + 0.06 * size, 3800, 0.08, 0.35)
    at += 3
    bar += 1
for when in plan["lights"]:
    switch(when, 0.55)
riser(world - 2.4, 2.4, 0.14)
riser(crown - 2.4, 2.4, 0.16)

# ---- the crown ----
strings(["G1", "G2", "D3", "G3", "Bb3"], crown, 3, 0.34, 2200, 0.1, 0.6)
strings(["A1", "A2", "E3", "A3", "D4", "E4"], crown + 3, beacon - crown - 3.35, 0.40, 3200, 0.2, 0.12)
choir(["G4", "Bb4", "D5"], crown, 3, 0.26)
choir(["A4", "D5", "E5"], crown + 3, beacon - crown - 3.35, 0.32, 0.4, 0.1)
for k, when in enumerate(plan["bands"]):
    switch(when, 0.8)
    boom(when, 0.8 + 0.12 * k, 44, 140, 4)
    piano(("D5", "F5", "A5", "C6")[k % 4], when, 0.3)
for k in range(12):
    tom(crown + 3.0 + k * 0.1875, 0.12 + 0.03 * k, 90 + 3 * k, rng.uniform(-0.6, 0.6))
riser(beacon - 2.0, 1.8, 0.2)
boom(beacon, 1.6, 27, 140, 0.9, 0.9)
clang(beacon, 0.16, 147, 0, 0.9)
hold = title - beacon
strings(["D1", "D2", "A2", "D3", "Gb3", "A3", "D4"], beacon, hold, 0.55, 3600, 0.05, 0.25)
choir(["D4", "Gb4", "A4", "D5", "Gb5"], beacon, hold, 0.55, 0.25, 0.3)
for k, note in enumerate(("D6", "A5", "Gb5", "E5", "D5", "A5", "D6")):
    piano(note, beacon + k * BEAT, 0.28)

# ---- the name, and the night before ----
boom(title + plan["title_in"], 1.3, 30, 130, 1.2, 0.9)
strings(["D1", "D2", "A2"], title + plan["title_in"], 2.5, 0.25, 500, 0.02, 3)
for k, note in enumerate(("D5", "A4", "Gb4", "E4")):
    piano(note, title + plan["title_in"] + 0.75 * k, 0.2, 5)
still = T["still"]
noise(still, plan["length"] - still - 0.6, 90, 420, 0.05, 1.5, 0.5, 0.6)
put(shape(band(saws(hz("D1"), plan["length"] - still - 0.5), 25, 200), 2, 1.5), still, 0.4, room=0.4)
switch(T["window"], 0.35)
piano("Eb5", T["window"], 0.13, 5)
piano("D4", T["window"] + 0.02, 0.10, 5)
s = t(plan["length"] - T["window"] - 0.4)
tap = band(rng.standard_normal(s.size), 500, 3800) * (0.6 + 0.4 * np.sin(2 * np.pi * 7.3 * s) * np.sin(2 * np.pi * 3.1 * s))
put(shape(tap, 1.6, 0.05), T["window"] + 0.4, 0.05, 0.15, 0.9)  # the bath

for name, when, gain, worn, room in plan["voices"]:
    voice(name, when, gain, worn, room)

# ---- one room round all of it, the music out of the voice's way, and a ceiling ----
s = t(3.6)
tail = rng.standard_normal((2, s.size)) * np.exp(-s * 1.9)
tail = band(tail, 120, 5200)
tail /= np.sqrt((tail ** 2).sum(1, keepdims=True))
size = quick(N + s.size)
room = np.fft.irfft(np.fft.rfft(wet, size) * np.fft.rfft(tail, size), size)[:, :N]
mix = band(dry + 0.75 * room, 24, 17000)
# How loud each part of the story is: it starts as a whisper so that there is somewhere to go.
marks = [(0, 0.34), (T["walker"], 0.38), (T["walker"] + 1, 0.6), (T["rats"], 0.75), (T["quiet"] - 0.2, 0.95), (T["quiet"] + 1.5, 0.55), (T["work"], 0.62),
         (T["world"], 0.85), (T["crown"], 1.0), (T["title"], 1.1), (T["title"] + 1, 0.8), (T["still"], 0.4), (plan["length"], 0.4)]
mix *= np.interp(np.arange(N) / SR, *zip(*marks))
level = loudness(mix, 4800)
mix = mix / np.maximum(1, (level / 0.26) ** 0.4)
talk = loudness(said, 9600)
mix = mix * (1 - 0.6 * np.clip(talk / 0.05, 0, 1)) + said * 1.15  # it is always heard
mix = np.tanh(mix * 1.45) * 0.88
mix[:, -int(0.05 * SR):] *= np.linspace(1, 0, int(0.05 * SR))
with wave.open(sys.argv[3], "wb") as w:
    w.setnchannels(2)
    w.setsampwidth(2)
    w.setframerate(SR)
    w.writeframes((np.clip(mix, -1, 1).T * 32767).astype(np.int16).tobytes())
print("peak %.2f" % np.abs(mix).max())
for a in range(0, int(plan["length"]), 10):
    print(a, "%.3f" % np.sqrt((mix[:, a * SR:(a + 10) * SR] ** 2).mean()), end="  ")
