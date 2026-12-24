"""The trailer's sound, made from nothing: `<python with numpy> score.py plan.json voices_dir out.wav`.

`plan.json` comes from cut.py and says when things happen; the music is written to it at 80 beats a minute, three seconds a bar.
"""
from instruments import *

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

# It starts as a whisper so that there is somewhere to go.
marks = [(0, 0.34), (T["walker"], 0.38), (T["walker"] + 1, 0.6), (T["rats"], 0.75), (T["quiet"] - 0.2, 0.95), (T["quiet"] + 1.5, 0.55), (T["work"], 0.62),
         (T["world"], 0.85), (T["crown"], 1.0), (T["title"], 1.1), (T["title"] + 1, 0.8), (T["still"], 0.4), (plan["length"], 0.4)]
finish(marks)
