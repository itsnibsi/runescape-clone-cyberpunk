# 0031. Keep the server as a child process; make launching it cheap instead

2026-12-21.

## Context
Single-player runs the same server binary as a child process (ADR 0004, 0005). The backlog recorded a "login takes
about 7 s from F5" with the cause unknown, and the foundation review (`docs/strategy.md`) proposed embedding the server
in the client process to avoid the TCP hop and the spawn. Before changing anything it was measured, Linux, 4 vCPU:

| Server build | Time from spawn to `LISTENING` (3 runs) |
|---|---|
| release | 158, 160, 165 ms |
| debug | 1384, 1410, 1423 ms |
| debug, dependencies at `opt-level = 2` | 1123, 1195, 1212 ms (and a 4 minute extra first build), so rejected |

The client's own timings in a debug world smoke run on a busy machine: scene and interface built 1.8 s, server started
and connected 2.8 s, map built 87 ms, first frame 17 ms. The server's spawn and TCP connect are not the cost: parsing
and validating all content in an unoptimised build is.

## Decision
- **Keep the child process.** An in-process server would remove a spawn the release build does in well under 200 ms,
  at the price of a second code path (no separate offline path is a project rule), shared memory between a renderer
  and a deterministic simulation, and a crash taking down the window. Not worth it.
- **Make the fast path one flag:** `studio play --fast` builds and uses the release server. Day-to-day debug runs keep
  the debug server and its 1.4 s.
- Dev-profile dependency optimisation was tried and **not** adopted (gain 0.2 s, large build cost).

## Revisit if
A release start exceeds 1 s on the content the game ships with, or the content grows enough that parsing it is the
long pole (then cache the parsed content, not move the process).

## Not measured
The 5.5 to 7 s from F5 the user saw on Windows was not reproduced here (Linux, and Godot's own editor start-up is a
share of it). If `studio play --fast` still feels slow on Windows, profile with the `[login]` timings the client prints.
