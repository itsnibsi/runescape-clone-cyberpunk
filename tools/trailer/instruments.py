"""What the trailers' scores are played on, made from nothing. A score does `from instruments import *`, plays, and calls `finish`.

Run as `<python with numpy> <score>.py plan.json voices_dir out.wav`; `plan.json` comes from the film's cut and says how long it is.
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


def finish(marks):
    """One room round all of it, the music out of the voice's way, and a ceiling. `marks` are (second, loudness)."""
    s = t(3.6)
    tail = rng.standard_normal((2, s.size)) * np.exp(-s * 1.9)
    tail = band(tail, 120, 5200)
    tail /= np.sqrt((tail ** 2).sum(1, keepdims=True))
    size = quick(N + s.size)
    room = np.fft.irfft(np.fft.rfft(wet, size) * np.fft.rfft(tail, size), size)[:, :N]
    mix = band(dry + 0.75 * room, 24, 17000)
    # How loud each part of the story is.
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
