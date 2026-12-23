"""What each kind of place sounds like when nothing happens: seamless loops, synthesised, no samples.

    blender --background --python tools/audio/air_beds.py      (it has numpy) writes client/sounds/air/*.wav

Each is quiet noise shaped by hand and a few small events in it. `client/scripts/air_sound.gd` mixes them by place and weather.
"""

import wave
from pathlib import Path

import numpy as np

OUT = Path(__file__).resolve().parents[2] / "client/sounds/air"
RATE = 22050
BLEND = 1.5  # seconds of the end laid over the beginning, so the loop has no seam


def noise(rng, seconds, shape):
    """Noise with a spectrum: `shape` is (Hz, level) points, joined by straight lines on log scales."""
    n = int(RATE * seconds)
    hz = np.fft.rfftfreq(n, 1 / RATE)
    # Nothing under the first point: a speaker cannot play it, and it would take all the room.
    points = np.array([(1, 1e-6), (shape[0][0] * .6, shape[0][1] * .02), *shape], float)
    level = np.interp(np.log(np.maximum(hz, 1)), np.log(points[:, 0]), np.log(points[:, 1]))
    out = np.fft.irfft(np.fft.rfft(rng.standard_normal(n)) * np.exp(level), n)
    return out / np.sqrt(np.mean(out ** 2))


def swell(rng, seconds, every, low):
    """A slow wander between `low` and 1, a turn about every `every` seconds."""
    n = int(RATE * seconds)
    knots = max(4, int(seconds / every) + 3)
    curve = np.interp(np.linspace(0, knots - 1, n), np.arange(knots), rng.uniform(0, 1, knots))
    width = int(RATE * every / 2)
    window = np.hanning(width) / np.hanning(width).sum()
    size = n + 3 * width
    curve = np.fft.irfft(np.fft.rfft(np.pad(curve, width, mode="edge"), size) * np.fft.rfft(window, size), size)
    curve = np.clip(curve[width + width // 2:][:n], 0, 1)
    return low + (1 - low) * curve


def drop(out, sound, at):
    """Lay a small sound into the loop at a time, round its end if need be."""
    i = (int(at * RATE) + np.arange(len(sound))) % len(out)
    out[i] += sound


def loop(samples):
    n = int(RATE * BLEND)
    ramp = np.linspace(0, np.pi / 2, n)
    out = samples[:-n].copy()
    out[:n] = out[:n] * np.sin(ramp) + samples[-n:] * np.cos(ramp)
    return out


def ping(hz, seconds, fall, bend=0.0):
    t = np.arange(int(RATE * seconds)) / RATE
    return np.sin(2 * np.pi * (hz * t + bend * t * t / 2)) * np.exp(-fall * t) * np.minimum(1, t * 400)


def rain(rng):
    bed = loop(noise(rng, 13.5, [(60, .05), (400, .3), (1800, .8), (5000, 1), (11000, .5)]) * swell(rng, 13.5, 3, .8)) * .55
    for _ in range(420):  # drops near you: on tin, in puddles
        high = rng.random() < .3
        hz = rng.uniform(2200, 4200) if high else rng.uniform(500, 1300)
        drop(bed, ping(hz, .05, 90 if high else 60, -4000) * rng.uniform(.1, .7), rng.uniform(0, 12))
    return bed, .30


def wind(rng):
    low = noise(rng, 21.5, [(70, .6), (180, 1), (500, .4), (2000, .05), (9000, .01)]) * swell(rng, 21.5, 4, .25)
    whistle = noise(rng, 21.5, [(300, .01), (560, .5), (680, 1), (820, .5), (1500, .01)]) * swell(rng, 21.5, 3, 0) ** 3
    return loop(low + whistle * .28), .34


def field(rng):
    """Crickets, each with its own pitch and pace, and wheat moving."""
    bed = loop(noise(rng, 17.5, [(200, .02), (1500, .3), (4000, 1), (9000, .5)]) * swell(rng, 17.5, 3, .1) ** 2) * .20
    for _ in range(7):
        hz, pace, loud = rng.uniform(3300, 4700), rng.uniform(.55, 1.3), rng.uniform(.10, .42)
        at = rng.uniform(0, 1)
        t = np.arange(int(RATE * .016)) / RATE
        tick = np.sin(2 * np.pi * hz * t) * np.sin(np.pi * t / t[-1]) ** 2
        while at < 16:
            if rng.random() < .85:
                for k in range(int(rng.integers(3, 6))):
                    drop(bed, tick * loud, at + k * .034)
            at += pace * rng.uniform(.94, 1.06)
    return bed, .20


def wood(rng):
    """Leaves, water dripping off them, a frog or two far off."""
    bed = loop(noise(rng, 19.5, [(100, .2), (600, .5), (2500, 1), (7000, .35)]) * swell(rng, 19.5, 3.5, .15) ** 1.5) * .30
    for _ in range(26):
        drop(bed, ping(rng.uniform(900, 2100), .09, 45, 3000) * rng.uniform(.05, .3), rng.uniform(0, 18))
    for start in rng.uniform(0, 17, 5):
        hz = rng.uniform(260, 420)
        for k in range(int(rng.integers(2, 5))):
            t = np.arange(int(RATE * .13)) / RATE
            croak = np.sin(2 * np.pi * hz * t) * (.5 + .5 * np.sin(2 * np.pi * 42 * t)) * np.sin(np.pi * t / t[-1])
            drop(bed, croak * .22, start + k * .24)
    return bed, .24


def works(rng):
    """The Cokeworks: a furnace that never stops, a press every three seconds, steam let go."""
    bed = loop(noise(rng, 19.5, [(60, 1), (140, .9), (400, .35), (1400, .09), (8000, .015)]) * swell(rng, 19.5, 5, .7)) * .5
    t = np.arange(len(bed)) / RATE
    for hz, loud in [(50, .3), (100, .3), (150, .12), (200, .08)]:
        bed += np.sin(2 * np.pi * hz * t) * loud
    for k in range(6):  # 18 s, so the press comes round evenly
        drop(bed, ping(88, .7, 7, -60) * 1.5, k * 3 + .4)
        drop(bed, noise(rng, .12, [(500, .3), (2500, 1), (8000, .3)]) * np.linspace(1, 0, int(RATE * .12)) ** 2 * .3, k * 3 + .42)
    for at in (4.6, 12.9):
        n = int(RATE * 1.6)
        drop(bed, noise(rng, 1.6, [(1000, .1), (4000, 1), (10000, .6)])[:n] * np.sin(np.pi * np.linspace(0, 1, n)) ** 2 * .25, at)
    return bed, .36


def town(rng):
    """Transformers, a street or two away, somebody's fan."""
    bed = loop(noise(rng, 15.5, [(50, .6), (180, 1), (500, .5), (1500, .12), (8000, .02)]) * swell(rng, 15.5, 4, .6)) * .8
    t = np.arange(len(bed)) / RATE
    for hz, loud in [(100, .20), (200, .11), (300, .05), (700, .012)]:
        bed += np.sin(2 * np.pi * hz * t) * loud * (1 + .15 * np.sin(2 * np.pi * t * 4 / 14))
    return bed, .22


def tower(rng):
    """Wind across forty floors of broken windows: very low pipes, and once in a while the frame settles."""
    bed = loop(noise(rng, 25.5, [(60, .8), (160, 1), (420, .2), (2000, .02)]) * swell(rng, 25.5, 5, .3)) * .32
    t = np.arange(len(bed)) / RATE
    for turns, hz, loud in [(2, 55, .5), (3, 82.5, .45), (5, 110, .30), (4, 165, .16), (1, 220, .06)]:  # whole turns in 24 s
        bed += np.sin(2 * np.pi * hz * t) * loud * (.5 + .5 * np.sin(2 * np.pi * turns * t / 24 + hz)) ** 2
    for at in (7.2, 18.8):
        groan = ping(116, 2.6, 1.6, -11) + .5 * ping(175, 2.6, 2.2, -16)
        drop(bed, groan * .30, at)
    return bed, .38


def below(rng):
    """Under the ground: a room tone, and water finding its way down."""
    bed = loop(noise(rng, 21.5, [(70, .8), (150, 1), (360, .25), (1500, .03)])) * .3
    for _ in range(11):
        at, hz = rng.uniform(0, 20), rng.uniform(1100, 1900)
        for k in range(5):  # and its echoes
            drop(bed, ping(hz, .16, 26, 2500) * .55 * .45 ** k, at + k * .21)
    return bed, .30


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    for i, make in enumerate([rain, wind, field, wood, works, town, tower, below]):
        samples, loud = make(np.random.default_rng(4100 + i))
        samples = samples - samples.mean()
        samples = samples / np.percentile(np.abs(samples), 99.7) * loud
        samples = np.tanh(samples * 1.2) / 1.2
        with wave.open(str(OUT / f"{make.__name__}.wav"), "wb") as f:
            f.setnchannels(1)
            f.setsampwidth(2)
            f.setframerate(RATE)
            f.writeframes((samples * 32767).astype("<i2").tobytes())
        jump = abs(samples[0] - samples[-1]) / np.abs(np.diff(samples)).max()
        rms = 20 * np.log10(np.sqrt(np.mean(samples ** 2)))
        print(f"AIR {make.__name__:6} {len(samples) / RATE:5.1f} s  rms {rms:6.1f} dB  peak {np.abs(samples).max():.2f}  seam {jump:.2f}")


if __name__ == "__main__":
    main()
