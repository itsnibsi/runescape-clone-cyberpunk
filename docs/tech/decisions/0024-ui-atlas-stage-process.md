# 0024: The UI Atlas gallery stage is a game process, driven from a Jig tab

Status: accepted 2026-12-15.

## Context
The gallery is to be a tab of the Jig editor panel. Editor tabs run in the editor, but the UI panels are ordinary (not
`@tool`) scripts: instantiated in the editor they are inert placeholders and nothing in them runs.

## Decision
`client/gallery.tscn` stays the stage and runs as a game in Godot's embedded game window. The tab (`ui_atlas.gd`) lists
states and sends commands over the editor debugger channel `jig_gallery:*` (`EditorDebuggerPlugin` in `gallery_link.gd`;
`EngineDebugger.register_message_capture` in `gallery.gd`). The stage reports its state list and any state that failed to
build. Message names and list logic live in `gallery_model.gd`, tested headless.

## Alternatives
- Mark about 40 UI scripts `@tool`: runs game code in the editor, and a panel bug could take the editor down.
- A `SubViewport` of the panels inside the tab: same problem, as the scripts still do not run.
- Poll a command file: works, but laggy and needs cleanup; the debugger channel is the supported route.

## Consequences
Needs `client-ext` built and a running game session. Only 1920 x 1080 is shown (project rule until 1.0).
