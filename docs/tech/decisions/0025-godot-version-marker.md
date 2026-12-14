# 0025: `project.godot` records the editor version, 4.8

Status: accepted 2026-12-15.

## Context
`config/features` in `client/project.godot` kept flipping between "4.7" and "4.8" in the working tree. Godot rewrites it
to the version of whichever editor last saved the project. The machine had a 4.8 editor for F5 and `GODOT` pointing at
a 4.7.2 console build, which `studio godot` runs headless, so the two kept undoing each other. `versions.md` said to keep
"4.7" until gdext has `api-4-8`, but no editor enforces that.

## Decision
The marker is "4.8", the CI pin and the editor everyone uses. The extension's API level is a separate thing: gdext's
`api-4-7` feature and `compatibility_minimum = 4.7` in the `.gdextension` file, which 4.8 loads. `GODOT` must name a
4.8 console exe; `studio doctor` warns when it doesn't.

## Consequences
- A diff that only flips `config/features` means a wrong-version Godot ran: fix `GODOT`, don't commit the hunk.
- When gdext ships `api-4-8`, raise the feature and `compatibility_minimum` together (`versions.md`).
