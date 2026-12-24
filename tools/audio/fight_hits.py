"""The sounds of a fight and of feet, synthesised, no samples: short, dry and close, like things hit in a yard.

    blender --background --python tools/audio/fight_hits.py      (it has numpy) writes client/sounds/fight/*.wav and steps/*.wav

`client/scripts/fight_sound.gd` plays them where the blow lands, `step_sound.gd` under whoever walks.
"""

import sys
import wave
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
from air_beds import RATE, noise  # noqa: E402

OUT = Path(__file__).resolve().parents[2] / "client/sounds"


def clock(seconds):
    return np.arange(int(RATE * seconds)) / RATE


def burst(rng, seconds, shape, fall, attack=0.002):
    t = clock(seconds)
    return noise(rng, seconds, shape)[: len(t)] * np.exp(-fall * t) * np.minimum(1, t / attack)


def thump(seconds, high, low, fall):
    """A body blow: a tone that drops from `high` to `low` Hz."""
    t = clock(seconds)
    hz = low + (high - low) * np.exp(-t * 30)
    return np.sin(2 * np.pi * np.cumsum(hz) / RATE) * np.exp(-fall * t) * np.minimum(1, t * 800)


def bar(seconds, root, fall):
    """Struck metal: the uneven partials of a free bar, the high ones dying first."""
    t = clock(seconds)
    out = np.zeros(len(t))
    for ratio, level in ((1, 1), (2.76, 0.7), (5.4, 0.45), (8.93, 0.25)):
        out += level * np.sin(2 * np.pi * root * ratio * t) * np.exp(-fall * ratio ** 0.7 * t)
    return out * np.minimum(1, t * 2000)


LOW = [(60, 1), (300, 0.8), (1200, 0.15), (8000, 0.01)]
MID = [(200, 0.3), (900, 1), (3000, 0.4), (9000, 0.05)]
HIGH = [(900, 0.1), (3000, 1), (9000, 0.5)]


def hit(rng):
    return thump(0.22, 190, 75, 22) + 0.35 * burst(rng, 0.22, MID, 45)


def heavy(rng):
    return 1.3 * thump(0.5, 150, 42, 9) + 0.5 * burst(rng, 0.5, LOW, 12) + 0.3 * burst(rng, 0.5, MID, 40)


def miss(rng):
    t = clock(0.26)
    return burst(rng, 0.26, MID, 4, 0.09) * np.sin(np.pi * np.minimum(1, t / 0.26)) ** 2


def parry(rng):
    return bar(0.7, 620, 6) + 0.5 * burst(rng, 0.7, HIGH, 60) + 0.6 * thump(0.7, 210, 90, 25)


def tell(rng):
    """A scrape of breath and grit that rises: something is coming."""
    t = clock(0.5)
    return burst(rng, 0.5, MID, 0.5, 0.35) * (t / 0.5) ** 1.5 * (1 - np.maximum(0, t - 0.44) / 0.06)


def opened(rng):
    return bar(0.6, 330, 7) * 0.6 + 0.8 * thump(0.6, 120, 50, 8) + 0.3 * burst(rng, 0.6, LOW, 8)


def fall(rng):
    out = thump(0.7, 110, 38, 7) + 0.6 * burst(rng, 0.7, LOW, 9)
    late = int(RATE * 0.16)
    out[late:] += 0.5 * (thump(0.7, 90, 40, 12) + 0.5 * burst(rng, 0.7, LOW, 14))[:-late]
    return out


def hard(rng):
    """A boot on concrete: the heel, then the sole."""
    out = 0.5 * thump(0.16, 160, 85, 45) + 0.6 * burst(rng, 0.16, MID, 60)
    late = int(RATE * 0.045)
    out[late:] += 0.35 * burst(rng, 0.16, HIGH, 80)[:-late]
    return out


def soft(rng):
    """Grass and dirt give, and rustle."""
    return 0.5 * thump(0.2, 110, 60, 35) + 0.5 * burst(rng, 0.2, [(150, 0.5), (700, 1), (4000, 0.35), (9000, 0.1)], 24, 0.02)


def loose(rng):
    """Gravel: a crunch of small stones."""
    t = clock(0.22)
    grit = np.zeros(len(t))
    for at in rng.uniform(0, 0.11, 14):
        i = int(at * RATE)
        stone = burst(rng, 0.03, HIGH, 160) * rng.uniform(0.3, 1)
        grit[i:i + len(stone)] += stone[: len(grit) - i]
    return grit + 0.4 * thump(0.22, 120, 70, 40)


# name -> (maker, peak level, takes): several takes, so a fight is not one sample over and over
SOUNDS = {"hit": (hit, 0.55, 3), "heavy": (heavy, 0.85, 2), "miss": (miss, 0.22, 2), "parry": (parry, 0.7, 2),
          "tell": (tell, 0.3, 2), "open": (opened, 0.6, 1), "fall": (fall, 0.6, 1)}
STEPS = {"hard": (hard, 0.3, 4), "soft": (soft, 0.26, 4), "loose": (loose, 0.3, 4)}


def write(folder, sounds):
    folder.mkdir(parents=True, exist_ok=True)
    for name, (make, peak, takes) in sounds.items():
        for take in range(takes):
            rng = np.random.default_rng(1000 * len(name) + take)
            samples = make(rng)
            # Each take a little higher or lower than the last.
            pitch = 1 + 0.07 * (take - (takes - 1) / 2)
            at = np.arange(0, len(samples) - 1, pitch)
            samples = np.interp(at, np.arange(len(samples)), samples)
            tail = min(len(samples), int(RATE * 0.02))
            samples[-tail:] *= np.linspace(1, 0, tail)
            samples *= peak / np.abs(samples).max()
            with wave.open(str(folder / f"{name}_{take + 1}.wav"), "wb") as f:
                f.setnchannels(1)
                f.setsampwidth(2)
                f.setframerate(RATE)
                f.writeframes((samples * 32767).astype("<i2").tobytes())
            print(f"SOUND {name}_{take + 1} {len(samples) / RATE:.2f} s")


def main():
    write(OUT / "fight", SOUNDS)
    write(OUT / "steps", STEPS)


if __name__ == "__main__":
    main()
