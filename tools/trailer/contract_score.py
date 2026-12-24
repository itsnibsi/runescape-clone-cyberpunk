"""The sound of "One night's work": `<python with numpy> contract_score.py contract_plan.json <repo>/client/sounds out.wav`.

100 beats a minute, four to the bar, in D minor. The blows are the game's own sounds (`client/sounds/fight`), put where contract_cut.py says
they land; everything else is played on `instruments.py`.
"""
from instruments import *

T, BEAT, BAR = plan["times"], 0.6, 2.4
FILES = {"tell": ["tell_1", "tell_2"], "parry": ["parry_1", "parry_2"], "hit": ["hit_1", "hit_2", "hit_3"], "hurt": ["heavy_2"],
         "heavy": ["heavy_1", "heavy_2"], "fall": ["fall_1"]}
LOUD = {"tell": 0.35, "parry": 1.0, "hit": 0.6, "hurt": 0.6, "heavy": 0.9, "fall": 1.0}


def game(name):
    with wave.open(f"{sys.argv[2]}/{name}.wav") as w:
        raw = np.frombuffer(w.readframes(w.getnframes()), np.int16).astype(float).reshape(-1, w.getnchannels()).mean(1) / 32768
        rate = w.getframerate()
    return np.interp(np.arange(0, raw.size, rate / SR), np.arange(raw.size), raw)


def groove(start, end, roots, weight, bright, busy=True):
    """Bass in eighths with drums under it, `weight` 0 to 1."""
    for i in range(int(round((end - start) / (BEAT / 2)))):
        at = start + i * BEAT / 2
        root = roots[int((at - start + 1e-6) // BAR) % len(roots)]
        pluck(root, at, 0.18 + 0.12 * weight + 0.08 * (i % 4 == 0), bright + 6 * i, 0.26)
        if i % 8 in (3, 6) and busy:
            pluck(root[:-1] + str(int(root[-1]) + 1), at + BEAT / 4, 0.14 * (0.5 + weight), bright * 1.3, 0.2)
        tick(at, 0.05 + 0.05 * weight * (i % 2), 0.4 * (-1) ** i)
        if i % 8 in (0, 5) or (weight > 0.6 and i % 8 == 3):
            boom(at, 0.45 + 0.45 * weight, 46, 150, 6, 0.25)
        if i % 8 in (2, 6):
            tom(at, 0.16 + 0.22 * weight, 150, 0.1)
            put(band(rng.standard_normal(int(0.16 * SR)), 900, 7000) * np.exp(-t(0.16) * 26), at, 0.16 + 0.2 * weight, room=0.3)


def pads(start, end, chords, gain, bright, rise=0.3, fall=0.7):
    at, k = start, 0
    while at < end - 0.1:
        strings(chords[k % len(chords)], at, min(BAR, end - at), gain, bright, rise, fall)
        at, k = at + BAR, k + 1


def steps(start, count, kind, gap=0.47, gain=0.5):
    for k in range(count):
        put(game(f"steps/{kind}_{k % 4 + 1}"), start + k * gap, gain, 0.15 * (-1) ** k, 0.7)


MOTOR = lambda start, seconds, gain, rise=1.5, fall=0.1: noise(start, seconds, 40, 210, gain, rise, fall, 0.5)
DARK = [["D3", "F3", "A3"], ["D3", "F3", "Bb3"], ["C3", "E3", "G3"], ["D3", "G3", "A3"]]
WIDE = [["Bb2", "F3", "D4", "F4"], ["F2", "C3", "A3", "F4"], ["C3", "G3", "E4", "G4"], ["D3", "A3", "D4", "F4"]]

# ---- the first time ----
MOTOR(0.2, T["earlier"] - 0.2, 0.34, 3.5, 0.02)
for k in range(int(T["earlier"] / 1.2)):  # it is heard before it is seen: iron on iron
    clang(0.6 + 1.2 * k, 0.05 + 0.03 * k, 120, 0.3 * (-1) ** k, 3)
put(shape(band(saws(hz("D1"), T["earlier"]), 25, 240), 4, 0.03), 0, 0.45, room=0.3)
riser(T["eyes"] + 1.4, 3.4, 0.2)
boom(T["earlier"], 1.2, 28, 130, 1.4, 0.9)

# ---- the job ----
cross, halka, work, road = T["cross"], T["halka"], T["work"], T["road"]
noise(cross, halka - cross + 9, 1300, 9000, 0.012, 1, 2)  # rain
pads(cross, work, [["D3", "A3", "E4"], ["Bb2", "F3", "D4"], ["F2", "C3", "A3"], ["C3", "G3", "D4"]], 0.2, 1200, 0.8, 1.2)
for k, note in enumerate(("D5", "A4", "F4", "E4", "D5", "C5", "A4", "G4", "F4", "A4", "D5", "E5", "D5", "A4", "F4", "D4", "E4", "A4")):
    if cross + k * 2 * BEAT < work - 0.2:
        piano(note, cross + k * 2 * BEAT, 0.17, 4, 0.2)
for k in range(int((work - halka) / BEAT)):
    pluck("D2", halka + k * BEAT, 0.13, 420)
    tick(halka + (k + 0.5) * BEAT, 0.04, 0.3)
riser(work - 1.8, 1.8, 0.1)

# ---- what you carry: the work itself keeps time ----
groove(work, road, ["D2", "D2", "Bb1", "C2"], 0.35, 700)
pads(work, road, DARK, 0.16, 1400)
for k in range(int((road - work) / BAR)):  # a hammer on the off beat
    clang(work + k * BAR + 1.5 * BEAT, 0.13, 520, 0.4, 9)
    clang(work + k * BAR + 3.5 * BEAT, 0.09, 640, -0.4, 11)
riser(road - 2.0, 2.0, 0.16)

# ---- the road ----
dogs, night = T["dogs"], T["night"]
boom(road, 1.0, 34, 130, 2.2, 0.7)
groove(road, dogs, ["Bb1", "F2", "C2", "D2"], 0.55, 900)
pads(road, dogs, WIDE, 0.32, 2600, 0.15, 0.9)
pads(road, dogs, [[n[:-1] + str(int(n[-1]) + 1) for n in c[2:]] for c in WIDE], 0.12, 3600, 0.4, 1)
for k, note in enumerate(("F5", "D5", "C5", "D5", "F5", "A5", "C5", "F5", "G5", "E5", "D5", "C5", "D5", "F5", "A5", "D6")):
    if road + k * 2 * BEAT < dogs - 0.1:
        piano(note, road + k * 2 * BEAT, 0.22, 3, 0.2)
        strings([note], road + k * 2 * BEAT, 2 * BEAT, 0.07, 3600, 0.1, 0.5)

# ---- the lesson ----
groove(dogs, night, ["D2", "D2", "Eb2", "D2", "F2"], 0.8, 1100)
pads(dogs, night, [["D3", "F3", "A3"], ["D3", "F3", "A3"], ["Eb3", "G3", "Bb3"], ["D3", "F3", "A3"], ["F3", "A3", "C4"]], 0.2, 1700, 0.1, 0.4)
boom(night, 1.0, 32, 120, 1.8, 0.9)

# ---- down: nothing but where you are ----
down, boss = T["down"], T["boss"]
noise(night, down - night, 200, 2600, 0.03, 0.4, 1.5, 0.5)
steps(night + 2.9, 3, "hard", 0.5, 0.4)
clang(down - 0.25, 0.4, 190, 0, 1.8)  # the manhole's lid
noise(down, boss - down, 60, 340, 0.05, 1, 0.1, 0.6)
steps(down + 0.7, 9, "loose")
piano("D4", down + 2.4, 0.13, 5)
piano("Eb4", down + 4.8, 0.13, 5)
MOTOR(down + 3.6, boss - down - 3.6, 0.3, 3.5, 0.02)
for k in range(4):
    clang(down + 4.8 + k * 0.9, 0.05 + 0.05 * k, 120, 0.4 * (-1) ** k, 3)
riser(boss - 2.4, 2.35, 0.24)

# ---- the Shunter ----
gameon, half, last = T["game"], T["half"], T["last"]
MOTOR(boss, last + 1.4 - boss, 0.13, 0.1, 0.05)
boom(boss, 1.3, 30, 150, 1.8, 0.8)
groove(boss, half, ["D2", "D2", "Eb2", "D2", "Bb1", "C2"], 0.85, 1200)
groove(half, last, ["D2", "Eb2", "F2", "Eb2"], 1.0, 1700)
pads(boss, half, [["D3", "F3", "Ab3"], ["D3", "F3", "A3"], ["Eb3", "G3", "Bb3"], ["D3", "Ab3", "D4"]], 0.2, 1900, 0.08, 0.3)
pads(half, last, [["D3", "Ab3", "D4", "F4"], ["Eb3", "Bb3", "Eb4", "G4"], ["F3", "B3", "D4", "Ab4"]], 0.3, 3200, 0.05, 0.25)
for k in range(int((last - half) / BEAT)):
    clang(half + k * BEAT, 0.08, 300 if k % 2 else 230, 0.5 * (-1) ** k, 8)
choir(["D4", "F4", "Ab4"], half, last - half, 0.22, 1.5, 0.1)
boom(half, 1.1, 32, 150, 2, 0.7)
# The last one: everything stops for the mark, and there is only the breath before it.
put(shape(band(saws(hz("D1"), 1.35), 25, 500), 0.02, 0.02), last, 0.5, room=0.2)
kill = [at for at, what in plan["blows"] if what == "fall"][-1]
boom(kill, 1.7, 24, 170, 0.9, 1.0)
clang(kill, 0.45, 95, 0, 1.2)
noise(kill + 0.4, 4.2, 300, 5000, 0.025, 0.3, 3.5)  # steam
for k, note in enumerate(("D4", "A4", "F4")):
    piano(note, kill + 1.6 + k * 2 * BEAT, 0.13, 5)

# ---- home ----
paid, tower, title, two = T["paid"], T["tower"], T["title"], T["two"]
pads(paid, tower, [["D3", "A3", "E4"], ["Bb2", "F3", "D4"]], 0.2, 1200, 0.6, 1)
for k, note in enumerate(("D5", "A4", "F4", "A4")):
    piano(note, paid + k * 2 * BEAT, 0.18, 4, 0.2)
size = 0
at = tower
while at < title - 0.1:
    strings(WIDE[size % 4], at, min(BAR, title - at), 0.24 + 0.06 * size, 1500 + 600 * size, 0.3, 0.6)
    if size:
        choir([n[:-1] + str(int(n[-1]) + 1) for n in WIDE[size % 4][1:]], at, min(BAR, title - at), 0.12 + 0.07 * size, 0.4, 0.6)
    for k in range(8):
        if at + k * BEAT / 2 < title - 0.1:
            pluck(WIDE[size % 4][(k * 3) % 4][:-1] + "5", at + k * BEAT / 2, 0.05 + 0.02 * size, 3500)
    at, size = at + BAR, size + 1
for k, when in enumerate(plan["bands"]):
    switch(when, 0.7)
    boom(when, 0.6 + 0.12 * k, 42, 140, 3)
    piano(("D5", "F5", "A5", "C6", "D6")[k], when, 0.26)
riser(title - 2.2, 2.15, 0.22)
boom(title, 1.6, 27, 140, 1.0, 0.9)
switch(title, 0.9)
strings(["D1", "D2", "A2", "D3", "A3", "E4"], title, 5.0, 0.42, 2600, 0.03, 2.0)
for k, note in enumerate(("D5", "A5", "E5")):
    piano(note, title + 1.8 + 1.2 * k, 0.24, 5)

# ---- and one more ----
end = T["end"]
MOTOR(two, end - two, 0.3, 1.2, 0.02)
for k in range(6):
    clang(two + 0.5 + k * 1.1, 0.12, 120, -0.5, 3)
    clang(two + 0.95 + k * 1.1, 0.03 + 0.03 * k, 104, 0.6, 3)  # the other one is not in step
put(shape(band(saws(hz("D1"), end - two), 25, 240), 3, 0.02), two, 0.45, room=0.3)
riser(end - 2.4, 2.38, 0.26)

for k, (at, what) in enumerate(plan["blows"]):
    names = FILES[what]
    put(game("fight/" + names[k % len(names)]), at, LOUD[what], rng.uniform(-0.2, 0.2), 0.25)
    if what == "parry":
        put(game("fight/open_1"), at + 0.05, 0.5, room=0.3)
        clang(at, 0.16, 880, 0, 6)
    if what == "heavy":
        boom(at, 0.7, 36, 160, 5, 0.4)

finish([(0, 0.7), (T["earlier"], 0.8), (cross, 0.45), (work, 0.6), (road, 0.78), (dogs, 0.85), (night, 0.7), (down, 0.55), (boss - 0.05, 0.75), (boss, 0.92),
        (half, 1.0), (kill, 1.1), (kill + 2, 0.5), (paid, 0.5), (tower, 0.62), (title, 1.1), (title + 2, 0.8), (two, 0.65), (end, 0.9), (plan["length"], 0.6)])
