# The first trailer: "Residents at home"

2 min 40 s, all filmed in the game (`client/films/trailer.txt`), with a score and sound made from nothing (`tools/trailer/score.py`).

The film: https://github.com/itsnibsi/runescape-clone-cyberpunk/releases/tag/trailer-1 (a release, because GitHub takes no file over 100 MB in the repo itself).

## The idea
**The tower tells the story.** Concord's recorded voice has said good evening to an empty building every night for forty years: "This is
announcement fourteen thousand, six hundred and two" (forty years of nights). It counts its residents and says the number aloud: *zero*. The whole trailer is the
wait for that number to change. Reeve and Sutter only speak in writing, because they are alive and in a hurry.

Second idea: **the board is the plot.** Each line of chalk is a real line from the game's board, and when it is struck through a light
comes on. The lights get further away each time: a lamp, a street, a band of windows, then the same tower seen from every town on the map.

Third: **the same picture three times.** The tower from one spot, dark (0:13), with its first windows (1:34) and crowned (2:01).

## The beats
| Time | Seen | Said |
|---|---|---|
| 0:00 | black, then one cooking fire, and the camera leaves it until the tower fills the sky | Good evening. Welcome home to Concord. |
| 0:13 | the dead tower under the moon | announcement 14,602; residents at home tonight: **zero** |
| 0:24 | someone walks in through the Tower Gate; Sutter; Reeve; the threshold | "Take this bar. I want it back. I won't get it back." |
| 0:42 | the atrium, the arcade, rats | Please have your resident smile ready. Shops close early today. |
| 0:54 | the floor sweeper, its mark and its blow | Housekeeping is in progress. Kindly, do not be in the way. |
| 1:07 | silence; the gate lamp | "A lamp. I'd forgotten what my handwriting looks like after dark." |
| 1:16 | the loop, with the interface showing: strip it, mend it, catch it, cook it, carry it home | |
| 1:28 | Lamp Street, then the tower's first windows | Good evening, residents. |
| 1:40 | the windows coming on, seen from seven places | Residents at home tonight: counting. Please hold. |
| 2:01 | every floor, then the beacon | **Welcome home.** |
| 2:15 | LAST NEON | Everything you carry home lights something. |
| 2:22 | the tower, dark: the night before. One window is lit | Correction. Residents at home, last night: *one*. Floor sixty-one. Someone is still running a bath. |

The last line grows out of the pump hall's log ("Someone upstairs is still running a bath", `tower/content.md`): the tower was never empty.

## What is not in the game yet
Everything filmed is the running game, but the tower's upper bands and the beacon were switched on with a developer command: the
projects that earn them are not built. The one lit window and all the words are drawn in the cut. The few windows
the game always lights in the empty tower are put out there too (`EMPTY` in `cut.py`): should the game do the same? The voice does not play in the game yet.

## Making it again
`client/scripts/film_crew.gd` says how a shot is written. From `client/`, with the server built (one run at a time: two together fall
behind the clock and people hurry):
```
godot --audio-driver Dummy --fixed-fps 30 --disable-vsync -- --film=<repo>/client/films/trailer.txt --film-out=<repo>/target/film/trailer --server=../target/debug/server.exe --shots=fire,dark
```
`--stills` takes three pictures a shot instead. Then `python tools/trailer/cut.py picture` (Pillow, ffmpeg) and
`<python with numpy> tools/trailer/score.py target/film/plan.json <voices> target/film/score.wav`; Blender's own Python has numpy. The voices are Windows' own
"Zira", made by `tools/trailer/voices.ps1 <folder>`. Join picture and score with ffmpeg. Before the trailer is published, check that voice's licence or record a person.

## The gameplay collage
38 seconds of running, being chased, fighting and working through the game's own camera, cut to a 120 beat. Film `client/films/collage.txt` as above into
`target/film/collage`, with `--plain` (the colours the game starts with), then `python tools/trailer/collage.py picture`,
`<python with numpy> tools/trailer/collage.py sound` and `python tools/trailer/collage.py join`: `target/film/last-neon-collage.mp4`.
The film: https://github.com/itsnibsi/runescape-clone-cyberpunk/releases/tag/collage-1

# The second trailer: "One night's work"

The film: https://github.com/itsnibsi/runescape-clone-cyberpunk/releases/tag/one-nights-work (published 2026-12-25)

2 min 47 s (2026-12-24): one contract, from the fixer's bench to the tower's window, by someone who has done it before. Nothing in it explains the
controls; it says what a player with a few hundred hours would say. Shots: `client/films/contract.txt`. Cut: `tools/trailer/contract_cut.py`.

| Time | Seen | Said |
|---|---|---|
| 0:00 | iron on iron in the dark, then the Shunter's grate | THE YARD UNDER THE COKEWORKS, 02:14 |
| 0:07 | "Six hours earlier": down over Brakeman's Cross, through the crowd, to Halka | "Down the manhole at the Cokeworks. You will hear it first." |
| 0:31 | stripping, digging, making, fishing, cooking; the bag is on | Somebody made everything I carry. Mostly me. |
| 0:53 | the west road, the market, Pleasant Acres, Grainhold, the City | |
| 1:14 | dogs, then a scavenger, both answered | Orange: turn it. |
| 1:26 | the works, the manhole, the walk in: no music, only the place | |
| 1:40 | the Shunter, from three sides and once through the player's own screen | Red: don't be there. At half, it stops being polite. |
| 2:11 | everything stops for one mark. The turned blow is what kills it | |
| 2:17 | paid; the tower comes on | "Counted. The board's got room for your name again." What you bring home lights the tower. |
| 2:32 | LAST NEON | Skills that feed each other. Fights you can read. Nothing for sale. |
| 2:40 | back in the yard, and there are two of them | HALKA SAID ONE. |

**True and not true.** Every picture is the running game. The fights are real ones, against the real creature: the film crew
answered each mark as a person would, and no blow, dodge or kill is staged. The fighting is how it was until 2026-12-25, with parries and
abilities (ADR 0041): film it again and it looks different, and the lines about the orange mark no longer hold. But the character's levels and gear were given by developer
command, the levels lowered so that the fight lasts; the tower's upper bands were switched on (nothing in the game earns them yet); the
second Shunter was spawned (there is one); and Halka's lines are the game's, in another order. The market and the City are shown and have little to do in them yet.

To make it again, film as above with `contract.txt` into `target/film/contract` (each `boss_` shot in a run of its own, with `dress`), then
`python tools/trailer/contract_cut.py picture`, `<python with numpy> tools/trailer/contract_score.py target/film/contract_plan.json client/sounds
target/film/contract.wav`, and join them with ffmpeg. The blows' times in `contract_cut.py` come from the film crew's log (`FILM_EVENT`): film a fight
again and they must be read off again. No voices, so there is no licence to check.
