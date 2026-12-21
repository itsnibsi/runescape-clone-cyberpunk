"""The City's jingles and signals, synthesised: original tunes, no samples.

    blender --background --python tools/audio/city_jingles.py      (it has numpy) write client/sounds/city/*.wav
"""

import json
import random
import wave
from pathlib import Path

import numpy as np

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "client/sounds/city"
RATE = 22050
PENTATONIC = [0, 2, 4, 7, 9, 12, 14, 16]


def freq(semitones_from_a4):
    return 440.0 * 2 ** (semitones_from_a4 / 12)


def tone(hz, seconds, voice="bell"):
    t = np.arange(int(RATE * seconds)) / RATE
    phase = 2 * np.pi * hz * t
    if voice == "bell":
        out = np.sin(phase) + 0.4 * np.sin(2.76 * phase) * np.exp(-6 * t) + 0.2 * np.sin(2 * phase)
        env = np.exp(-4 * t / seconds)
    elif voice == "chip":  # a cheap speaker
        out = np.sign(np.sin(phase)) * 0.5 + 0.2 * np.sign(np.sin(2 * phase))
        env = np.minimum(1, (seconds - t) * 30)
    elif voice == "pipe":
        out = np.sin(phase + 0.03 * np.sin(2 * np.pi * 5.5 * t) * hz / 60) + 0.25 * np.sin(3 * phase)
        env = np.minimum(1, (seconds - t) * 8)
    else:  # horn
        out = sum(np.sin(k * phase) / k for k in range(1, 6))
        env = np.minimum(1, (seconds - t) * 5)
    return out * env * np.minimum(1, t * 200)


def tune(notes, voice, root, step):
    """`notes` are (semitones over the root or None for a rest, length in steps)."""
    total = sum(n for _, n in notes) * step + 0.8
    out = np.zeros(int(RATE * total))
    at = 0.0
    for pitch, length in notes:
        if pitch is not None:
            sound = tone(freq(root + pitch), length * step + 0.35, voice)
            start = int(at * RATE)
            out[start:start + len(sound)] += sound[:len(out) - start]
        at += length * step
    return out


def save(name, samples, loud=0.5):
    samples = samples / max(1e-9, np.abs(samples).max()) * loud
    with wave.open(str(OUT / f"{name}.wav"), "wb") as f:
        f.setnchannels(1)
        f.setsampwidth(2)
        f.setframerate(RATE)
        f.writeframes((samples * 32767).astype("<i2").tobytes())


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    # The Line arriving: three falling bells and one that does not resolve.
    save("station", tune([(7, 2), (4, 2), (0, 2), (2, 4)], "bell", 3, 0.16))
    # The Authority: two horns, a fifth apart, then the same again, flat.
    save("authority", tune([(0, 3), (7, 3), (None, 1), (0, 2), (6, 5)], "horn", -21, 0.14), 0.4)
    # The Spire: one very low bell, long.
    save("spire", tune([(0, 1), (-5, 1), (1, 10)], "bell", -26, 0.35), 0.45)
    save("monorail", tune([(4, 1), (9, 3)], "bell", 3, 0.18), 0.35)
    save("crossing", tune([(0, 1), (None, 1), (0, 1), (None, 1), (0, 1)], "chip", 7, 0.07), 0.18)
    voices = ["bell", "chip", "pipe"]
    spots = json.loads((ROOT / "client/models/city/district.json").read_text(encoding="utf8"))["sounds"]
    shops = sorted({s["file"][5:] for s in spots if s["file"].startswith("shop_")})
    for i, kind in enumerate(shops):
        r = random.Random(sum(map(ord, kind)))
        at = r.randrange(5)
        notes = []
        for k in range(r.randint(5, 8)):
            at = max(0, min(len(PENTATONIC) - 1, at + r.choice([-2, -1, 1, 1, 2, 3])))
            notes.append((PENTATONIC[at], r.choice([1, 1, 1, 2])))
        notes.append((PENTATONIC[r.choice([0, 3, 5])], 3))  # come home
        save(f"shop_{kind}", tune(notes, voices[i % 3], r.randint(-7, 5), r.uniform(0.11, 0.17)), 0.3)
    print(len(list(OUT.glob("*.wav"))), "sounds")


if __name__ == "__main__":
    main()
