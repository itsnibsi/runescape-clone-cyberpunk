# 0010 100 ms ticks, 600 ms beats

## Decision
The server ticks every 100 ms. Game pacing is counted in **beats** of 6 ticks (600 ms). Each character keeps its own
step timer: what it is asked to do starts on the next tick and then takes its full time. Content data states durations
in beats; code converts them to ticks. There is no shared beat on which everyone acts.

## Why
On a 600 ms tick, input waited up to a whole tick (295 ms on average, 625 ms worst, click to movement from standstill).
A throwaway build let Nico play both timings; the faster one felt better. Measured on the real change: 68 ms average,
110 ms worst. The world stays a deterministic tick state machine, so tests and replays are unaffected.

## Costs
- Characters and, later, enemies no longer move in unison. Combat has to design on purpose what the long tick gave for
  free, such as combining several inputs into one moment.
- Six times as many ticks. A debug build with one player takes 44 us per tick (median); a worst-case path search about
  1 ms in release. Interest management is O(players squared) per tick.
- Mid-step changes are no faster: a character finishes its tile first.

Supersedes the 600 ms tick of the original brief and the display-delay note in ADR 0005.
