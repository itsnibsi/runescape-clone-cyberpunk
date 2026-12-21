# 0033: The interface is data: windows and themes in `content/ui`

Status: accepted 2026-12-22 (the approved plan `docs/plans/2026-12-22-ui-from-data.md`, choices (a) and (a)). Fills in
ADR 0032 §8. The format's details are in `docs/design/ui-format.md` and may still move until the bank window (step 4)
proves them.

## Decision
**A window is a file any client could draw.** The files say how it is arranged and looks, which data it shows and which
intent it sends. They never compute or decide.

### 1. Four things, nothing else
Layout, looks, data names, intents. Widgets, data names, intents, client actions, data events, menu conditions and the
built-in style and colour names are closed lists in `shared::ui`; a file naming anything else fails `content-check`.
No expressions, no variables, no handlers, no client scripting. The lists hold only what the windows ported so far need
(and, for looks, everything today's interface draws); each grows with the window that needs it.

### 2. Each client applies the layout rules
The format has `row`, `column`, `panel`, `tabs` and `fit`/`fill` sizes with written meanings. Each client lays out with
its own tools and measures its own text. `shared` computes no rectangles.

### 3. State belongs to widgets
The shown tab, the picked amount, the typed search and the scroll position live in the widget that shows them. Other
nodes refer to that widget by name. There is no window state a file can set or test.

### 4. One place for behaviour that every client must agree on
`shared::ui` reads and checks the files, resolves a slot's menu (order, condition, amounts) and maps an intent to its
`ClientMessage`. Drawing, dragging, the Use mode and input focus are each client's, described in the format doc. The
Godot client reaches it through the extension: resolved dictionaries for windows, themes and menus, and one
`send_intent(name, args)`. A ported window keeps its script as a thin adapter over the built tree.

### 5. The server is not involved
No protocol change. The server does not read `content/ui`, and still validates every intent; a wrong or edited file can
only send what a hand-written client could. A later `window.open(id, data)` (ADR 0032) is a separate decision.

### 6. Flat, named nodes
A window is a table of named nodes joined by `children`, not nested arrays, and equality is by name.
Names give errors a line, hot reload a way to keep state, the editor a stable handle and a diff one place.

## Why not
- **`shared` computes every rectangle** (plan choice b): identical everywhere, but it needs text measuring from each
  client and re-implements what every toolkit does.
- **The engine's own scene files** (`.tscn`, `Theme` resources): no other client could read them, `content-check` could
  not check their names, and it would tie content to Godot.
- **Client Luau for windows:** ruled out by ADR 0032; it would be a second place for rules.
- **Markup (XML, HTML/CSS):** a second file language, and CSS cascade is far more than we need. TOML is what content is
  already written in, and `toml_edit` keeps comments.

## Costs
- Two clients may differ by a few points, since each measures text.
- A behaviour outside the closed lists needs Rust and client code. That is the intent: watch for windows that keep
  needing new conditions.
- The set of names is engine code, so ADR 0032's "no Rust change" holds for a new window only over existing names.
- `content/ui` must satisfy `taplo fmt`, a generated schema and `content-check`, and the editor must write what they accept.
- A broken file stops a starting client; only a running one can keep the old interface.

## Acceptance
Today's look survives the move to a theme file (screenshots, step 2); the bank and inventory windows come from files
with the smokes unchanged (steps 4 and 5); a second theme changes the look with no code (step 6); the editor saves a
file without losing a comment (step 7).
