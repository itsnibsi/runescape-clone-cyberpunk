# Interface

The windows over the game. They are due to become data-described windows with the UI editor
(`docs/plans/2026-12-21-editor-suite.md`), so this describes today's hand-written panels.

Code: `client/scripts/ui/` (`layout.gd` data, `window_manager.gd`, `ui_window.gd`, `window_icons.gd`,
`settings_screen.gd`, `placeholders.gd`); tests: `client/scripts/ui_smoke.gd` and the window part of `world_smoke.gd`.

## Settings window
`Esc` > Settings: a slim panel docked to the left (380 px, full height), so the game stays live beside it; pages along the
top, a long page scrolls (`ui/options_panel.gd`). What it sets belongs to the computer, not the character:
`scripts/preferences.gd` keeps it in `user://settings.cfg` (smoke tests and screenshots use none). Every setting has a
line under it saying what it does.

- **Graphics:** a preset (Low, Medium, High, Ultra; "Custom" once an effect is changed), the effects one by one with a cost
  word, and full screen, VSync, frame limit and the live fps. Effects and presets are tables in `scripts/quality.gd`; a new
  effect is a row in `EFFECTS` plus what its levels change. `F10` flips to Ultra and back without saving anything.
- **Interface:** scale (75-200 %, applied on release, checked at 1080p), window opacity, click-through for the message lines.
- **Controls:** camera turning speed, then every key under Moving, General, Camera and Abilities, two per action. Click one and
  press the new key: `Esc` keeps the old, `Backspace` or `Delete` clears it, a key held by another action moves to this
  one and the page says so. Kept on the machine (ADR 0018). Fixed and not listed: `Esc`, `Enter`, `F1`, `F2`, `F10`.
- **Accessibility:** Reduce motion and Reduce flicker (`ui/accessibility.gd`). Colour-blind palettes are not built yet.
- **Developer** (developer builds): the `F1` figures (in a release build they are under Interface), rendering modes (View as: wireframe (solid), see-through,
  unshaded, lighting only, normals, overdraw; Show: terrain, water, scenery, characters, items on the ground;
  `dev_render.gd`, never remembered), debug overlays
  (`dev_overlays.gd`, also `::show <name> | off`), holding and stepping the server's ticks, removing spawned creatures.

## Reading a fight and good news
- **Enemy strip** (`ui/combat_hud.gd`): a small plate over the fought creature's head (its own overhead name and bar step
  aside): name, level, and a bar with the number inside; a second row for effects only while it has any. It is not
  movable. Health is full with no number until the server reports it (it does so only once the creature is hurt). It goes
  at once when the creature does, and after 4 quiet seconds (the server sends no "fight over" message; a protocol
  message would make this exact).
- **Effects on you** (Bleeding, Stunned, Guarding and so on) are small icons above the ability bar, each with its
  seconds left under it and what it does in the tooltip (`ui/effect_icons.gd`). At a quarter health or less a red rim
  breathes slowly round the screen.
- **Banner** (`ui/banner.gd`): a quest begun, one at a time, high in the middle. The same words stay in Messages.
- **Level-up card** (`ui/level_card.gd`): a LEVEL UP plaque with the skill's ring and the new level under it, sparks
  thrown up behind, and what the level opens listed below; about 5 s, a click dismisses. Levels of one skill gained
  together are one card ("14 to 17"), other skills queue. Milestones (10, 25, 50, 75, 99) burn longer with more
  sparks; 99 waits for a click. Reduced motion: no sparks. The skill's XP ring swells once.
- **Quest-complete card** (`ui/quest_card.gd`): a wide billboard in a worn bezel: the quest's name as the headline,
  the ending (the quest's last log line) as tagline, rewards as tags (`[[quest.<key>.done]]` in the quest's file, text
  only: the scripts grant the real things). It flickers on, waits for Continue, Enter, Space or Esc, and several
  queue. A quest done at login shows nothing. A finished quest also comes off the tracker and cannot be pinned.
- A skill's tooltip names the first thing a higher level opens (`Defs::unlocks`, shared with the server's level-up
  message).
- Hits are shown by kind (`hit_badge.gd`), and locked dialogue options are greyed and say why.

What each kind of panel is made of (states, menus, banks, maps, settings and so on) is catalogued in `ui-elements.md`.

## Look
Quiet, worn steel, after the plain panels of RuneScape 3 with our own art: a thin rounded frame (a 3 px steel border, `BEZEL`) with a
few nicks and tiny corner screws, a soft drop shadow, a warm brown-grey face that darkens from top (#2e2a25) to bottom
(#1d1a17) with darker rounded slots set into it (sampled from the style tile), and muted amber only for what is selected, hovered or being edited. Each window has a 20 px **title
bar** (`ui_window.gd`): a window alone in its frame shows its name in small mono capitals between two screws, and a
frame of several windows shows its tabs there (the front one bright with an amber line under it). The minimap and ability
bar (`Layout.SOLO`) have no bar. Chat, text fields and the search boxes are **insets**: near black with a thin edge
(`Inset`, `LineEdit`, `ChatInput` in `ui_theme.gd`). While dragging an item the slot it left is outlined dashed in
grey and the slot it would land on dashed in amber. No stickers,
tape or scanlines. Colours and fonts are in `content/ui/base.toml` (`ui-format.md`), read by `ui_theme.gd`: warm dark bezels and off-white text; Inter for menus and body, Barlow Condensed
for panel titles, IBM Plex Mono for chat and messages (`client/assets/third_party/fonts/`, OFL).

- Colours and the theme: `content/ui/base.toml`, made into a Godot theme by `ui/ui_theme.gd`. Hand-drawn parts ask it for
  `style_box(style, state)`, `ink(style, state)` and `write(...)`. Top-level controls set `theme = UiTheme.theme()`; panels pick a variation
  (`MenuPanel`, `ScreenPanel`, or the plain `PanelContainer`).
- Textures: 9-slice PNGs in `client/ui/`, painted by `client/tools/make_ui_textures.gd`
  (`godot --headless --path client -s res://tools/make_ui_textures.gd`, then `godot --headless --import --path client`, then
  commit the PNGs). Without the import a new texture loads as nothing ("No loader found") and its frame is simply not drawn.

**Planned skin (2026-12-20, not built; specified by the storyboard review the same day):** keep the layout and the
RS3 blend, restyle the panels as an operating system recovered from the old civilization. Faces go from the warm
brown gradient to cold charcoal `#20252B` at about 92% opacity; the 3 px steel frame (`#394047`) stays. Cyan
`#00D9D0` is a 1 px inner hairline on the **active/focused panel only** — never a cyan frame on every window, and
never every progress bar cyan: XP and health keep their own colours, cyan is reserved for implant charge and tech
readouts. Amber `#FF9D43` keeps its present job only (selection, hover, armed, drag targets, warnings); red stays
health/danger.

Titles stay findable (storyboard review): the familiar name leads, a small mono micro-label carries the fiction —
`INVENTORY · STORAGE MANIFEST`, `SKILLS · OPERATING PROFILE`, `JOURNAL · CONTRACT DATABASE`,
`MAP · RECOVERED SATELLITE`, `BANK · SECURE STORAGE`, `TRADE · LOCAL NETWORK`, dialogue as a channel. Mono
(IBM Plex Mono) is for data labels, numbers and chat; Inter stays body text, Barlow Condensed titles. Signal/power
readouts (`SIGNAL 87% · POWER 12%`) live in panel footers only. Readability comes first: no scanlines, stickers,
tape or flicker unless the user asks; respect Reduce flicker. Parked until the world slice reads right
(`../backlog.md`).

The right-click menu opens with a small "CHOOSE OPTION" caption. The minimap's run orb is a ring on a dark disc in its token colour from `ui_theme.gd`, with the figure inside and its name in
the tooltip. Health, adrenaline and implant charge are bars on the ability bar.

## Playing and editing
- Windows have title bars and, while playing, no controls (yet). Tabs show whenever windows share a frame: an icon and the
  name where every tab has room, else icons alone with the name on hover.
- **Ribbon** (`ui/ribbon.gd`, owned by the window manager): a slim framed row of buttons by the bottom right corner,
  below the side group: Messages, Inventory, Equipment, Skills, Character, Abilities, Journal, Tracker, then the game menu (the
  `Esc` screen), which is always there. A button opens its window, brings it forward if it is a tab behind, or puts it
  away if it is in front (lit with an amber line when in front, dim when put away). Hovering a ribbon button or a
  title bar's cross shows what a click does ("Close inventory") at the pointer, at once. The minimap and ability bar are fixed and have no button or cross.
- **Lock:** the padlock at the right-hand end of the ability bar's vitals strip (lit when locked) or `Ctrl+L`. Locked, a window alone in its frame loses its
  title bar and every cross goes; tabbed frames keep their tab row. Nothing can be dragged, and the ribbon only opens
  windows and brings tabs forward (it will not put one away). Editing the interface unlocks. Saved in the layout
  (`locked`); Reset layout keeps it.
- **Putting a window away:** the ribbon, or the cross at the right of a title bar (not while editing, where the corner
  grip is). The layout remembers the frame it left (`closed` in `layout.gd`: where it was and a window it shared it
  with), so it comes back as a tab of that window if that is showing, else alone where it was. Reset layout brings
  everything back. Layouts saved with the older `hidden` list still show everything.
- `Esc` opens a screen with Resume, Edit interface, Settings, Help, Log out and Quit game. The game runs on behind it, out of reach. While chat
  is active `Esc` only leaves chat; otherwise it leaves editing, then opens or closes the screen.
- **Unlocked** (the default), no editing mode is needed: the title bar of a window alone in its frame moves it, any side
  or corner resizes it, and a tab dragged off its row pulls its window out. Locked, none of that works.
- **Editing** (Esc screen, Edit interface) adds a handle on each window (move, or drop on another handle to share a
  frame), shows the grips, and shows Reset layout, Layouts 1 to 3 and Done at the top of the screen. A layout slot
  holds where windows are, which share tabs and which are put away (not the ability bar or the lock): click an empty
  one to save into it, click a full one to bring it back, right click to save over it. They travel in the layout text.
- While a window is dragged, amber lines show where its sides lie on the screen's edge or another window's, and a
  readout above it gives its place and size.
- A handle sits above its window, or inside its top when the screen edge or another window is in the way. The Reset
  layout and Done bar is drawn below the windows, so it cannot bury a handle.
- Moving and resizing snap within 10 px to the screen and other windows; `Alt` places freely. The middle of the game view
  is marked while dragging (faint, brighter when the window's own middle lines up with it, and a move snaps to it).
- Clicks and scrolling on a window never reach the world.

## Logging in
- "Log in automatically" on the login screen goes straight in when the game next starts, with the remembered name. A
  failed attempt shows the screen with the error.
- **Log out** saves, stops the local server and returns to the login screen, which waits to be told. Leaving on purpose
  (this, or closing the window) is told to the server, so the character goes at once.
- **Joining a server** keeps the login screen up, saying "Connecting...", with a Cancel button. At a full server it says
  "The server is full. You are number 3 in line." and goes in by itself. A failure is a sentence on the same screen; the
  password is typed again.
- **A dropped line** (a server with accounts only): the world stays on screen, still, under a small panel
  (`scripts/ui/line_panel.gd`) saying that it is trying again, with the seconds left and Give up; nothing else answers.
  It tries at once, then after 1, 2, 4, 8 and every 10 s, for two minutes. Back in, the world is built afresh from what
  the server says, so no window, mark or person is left over. It does not try after being taken over, put out, or
  refused for something that will not change; the login screen says which.
- Debug builds print `[login]` lines to Godot's Output panel, timing each step from Play to the first frame.

## Spacing and type
Every panel uses the scale of the theme (`UiTheme.PAD`, `GAP`, `TIGHT`, `FONT`); add to it rather than writing a number in a panel.

- `PAD` (14 px) from a panel's edge to its content. Windows get it from their frame plus the `Padded` variation.
- `GAP` (8 px) between a panel's parts; `TIGHT` (4 px) between things that belong together.
- Text is `FONT` (14); panel titles use the `Title` variation (18), secondary notes `Note` (12, dim). Chat is 13.
- A panel's top row is `UiTheme.header(title, close_button)`; entries of a list that need telling apart are `Card`s.
- Small popups (right-click menu, tooltips) are tighter, and slot grids keep their own cell spacing.
- The right-click menu closes for a click elsewhere, scrolling, a camera drag, the pointer wandering off, and keys the game uses
  (Esc, Enter, R, F1, the camera keys). Ctrl, Shift, Print Screen and other keys with no job, and losing focus, leave it open so
  it can be screenshotted.

## Panels laid out in slots
Panels should share a uniform default aspect ratio, wider rather than taller (asked for by the user). The ratio is not
fixed yet.

The bank and shops use the `BoardPanel` theme variation and `flush` grids, so slot edges line up with the
text. Their close button is `ui/close_button.gd`. Words over the world (`overhead_label.gd`) keep one pixel size at any
window height.

## Gallery
The Jig **UI** tab (`client/addons/jig/ui_atlas.gd`) is the gallery's front end: a grouped, searchable list of states, Open stage /
Stop / Restart, One or All at once, Previous / Next, Pause / Step / Speed, Reduced motion, a contact-sheet PNG
(`client/.godot/jig/gallery_sheet.png`, also `studio godot gallery --sheet <png>`) and Open panel script. The stage is `client/gallery.tscn`, run in the embedded game
window, which shows the 1920 x 1080 screen centred and scrolls when the window is smaller (the panels are game scripts, not `@tool`; ADR 0024) and driven over the debugger channel (`gallery_link.gd`,
`gallery_model.gd`). F6 on the scene alone shows the first state. It shows the real panels in awkward states with no server, at
1920 x 1080 only. Code: `client/scripts/gallery/`; add a state in `states.gd`. Clicks only write what they would send to
Output. The inventory and equipment windows have no right-click menu there, as the world view builds those. Not in it:
minimap, login, `Esc` screen, options, hover tooltip, XP drops and the XP ring (drawn over the 3D view; backlog). A state's
`place` is `side` (a tabbed window), `chat`, `middle`, `bottom` or `screen` (a layer over the whole screen: cards, banner,
combat HUD, help; the sheet shows `size` of it from the top). Quest states are built from the shipped quests by position. A panel that gains a request to the server needs it in `stand_in.gd`.

## Chat
Code: `client/scripts/chat_box.gd` (the input row), `message_box.gd` (the lines); rules in `shared::chat`, delivery in
`server/src/world/chat.rs`.

- `Enter` makes chat active (bringing the window forward if need be). `Enter` or Send sends, clears the box and leaves
  chat (so the next keys are the game's again); `Enter` on an empty line leaves chat too. `Esc` leaves chat and keeps what was typed.
- While active, keys belong to the box: no camera or run keys. A left or right click outside the Messages window
  leaves chat and still does its job; scrolling and turning the camera do not.
- The prompt in the box shows only while chat is not active. The log wraps by words, but a message always starts beside
  the name: a word too long for its line breaks at the edge.
- The box is one line and scrolls sideways. A message is up to 300 characters, at least 2 ticks after
  the last; one sent sooner is refused with a game message.
- A line shows once the server sends it back, to the speaker and to everyone who can see them: in the box with the
  name, and over the head (4 to 12 s by length).
- Names: players pale blue, NPCs amber; game messages grey-green. Text is 13 px and never read as markup.

## Windows
Default places are drawn for a 1080p screen with the game window maximized: 1920 x 1000 (`WindowManager.REFERENCE`, the screen less
about 80 px for the task bar and title bar), each kept to its corner on other sizes: minimap 260 x 260 top right, messages
620 x 252 bottom left, the ability bar 588 x 82 bottom centre, the bag and its tabs 212 x 328 bottom right above the ribbon.

| id | default | smallest | notes |
|---|---|---|---|
| `minimap` | top right | 160 x 160 | up to 480 x 480; never tabbed |
| `messages` | bottom left | 240 x 96 | chat and game messages; keeps 50 lines, scrolls |
| `inventory` | bottom right, above the ribbon | 160 x 100 | 28 slots of 40 px (`docs/design/items.md`) |
| `equipment` | tabbed with inventory | 160 x 100 | gear slots laid out like a body; Gear and Implants tabs (`items.md`) |
| `skills` | tabbed with inventory | 160 x 100 | a tile per skill and the total (`skills.md`) |
| `character` | tabbed with inventory | 160 x 100 | combat level, health, max hit, accuracy, armour, time played; fighting style |
| `abilities` | tabbed with inventory | 160 x 100 | tabs by style (one per skill the abilities train, then Implants), a grid of icons, locked ones dimmed with the level that opens them in the corner, and a strip below with the detail (cost, cooldown, effect, what it needs) of the one under the pointer (`combat.md`); cells drag to the bar, click uses, right click lists options |
| `bar` | bottom, right of messages | 220 x 60 | 12 ability slots and the adrenaline meter; wraps to fit; never tabbed |
| `journal` | tabbed with inventory | 160 x 100 | every quest by name: red not started, yellow under way, green finished, with a filter (All, Not started, Active, Done), a sort (status or A-Z), a search, the next step under each quest under way and a pin toggle. Pressing one opens the quest book, a window in the middle of the screen with who asked, what has happened (`log`) and what is next. From the quest files in `content/data/quests/` and the synced vars |
| `tracker` | own frame under the minimap | 160 x 100 | as tall as its cards, up to the height it is set to; a card for each pinned quest (coloured stripe, number badge); one card open (title, next step, bar through the steps, who it is for), the rest one line. Press a card to open it, press the open one for the quest book, the cross unpins. The open card's quest is the one the minimap diamond and the world marker point at. A quest is pinned when begun; the journal list and the quest book have a pin toggle; no cap. Pins are saved in the layout text (`pins`). It is put away while nothing is pinned and comes back with the next pin (closed by hand, it stays closed until then); the ribbon's Tracker button opens and closes it any time |

Slots never change size: the window decides how many go across, and the rest scroll (`ui/placeholders.gd`).

The minimum game window is 1024 x 640. The default layout is provisional.

**Help** (`ui/help_panel.gd`): `F2`, `::help` in chat or the `Esc` screen. Developer chat commands on the left (listed in
`shared::commands`; pressing one puts it in the chat line), controls on the right.

**Dev view** (`dev_view.gd`, `dev_graph.gd`): top left, never takes the mouse. `F1` goes round compact, full and off;
debug builds start compact, release builds off.
- Compact: fps, frame time (and what the slowest 1% exceed), server tick time (average and worst), ping, and your tile,
  level and map square.
- Full adds graphs of frame time (with CPU and GPU render time), server tick and network traffic; draw calls (visible
  and shadow), triangles, video memory; the tile under the pointer and tick, the camera (turn, tilt, distance, as `--view=` takes
  them), squares drawn and the slowest build step; players, NPCs, ground items, nodes; processor and
  memory use of the game and its server. GPU load has no portable source, so the GPU is shown in milliseconds.

Names and speech over heads are 22 pt, speech wrapping at 640 px.

**Adding a window:** `windows.add_window(id, title, content, min_size, default_rect)` in `world_ui.gd`, and a picture
in `ui/window_icons.gd`. Contents are any `Control`; give it `MOUSE_FILTER_PASS` or `IGNORE` so a camera drag can cross it. In saved
layouts that predate the window it joins a window it shares tabs with by default, else takes its default place.

## Layout and saving
A layout is a list of frames (tabs, front tab, the nearest screen corner, distance from it, size), the windows put away
(`closed`), and which ability is in each slot of the bar (`bar`, which Reset layout leaves alone).
A smaller screen pushes windows inside it without changing what is saved. The client sends the layout after each change
and the server keeps it with the character without reading it (ADR 0011). Whatever comes back is repaired or replaced by
defaults, never trusted.

## Dialogue
Code: `client/scripts/ui/dialogue_panel.gd`; what drives it is in `scripting.md`.
- Fixed at the bottom centre, 98 px up, over the ability bar's default place (it does not follow the bar if it is moved), not one of the movable windows: the speaker's face (their own model, drawn live), name,
  and either a line or up to five choices.
- Click or `Space` reads on; click or `1`-`5` chooses. `Esc`, the cross or walking away ends it.
- NPC lines are also written to Messages.

## Bank search
A box over the bank's grid. What does not match fades; nothing moves or is hidden. It clears when the bank closes.

## World map
The map button on the minimap, or `M`, opens the whole world, north up: the minimap's painted squares, place names, where you are and where the
tracked quest wants you. Drag to move, scroll to zoom, `Esc` closes. Place names are a list in `ui/world_map.gd`.

## Quest marks and roles
Over an NPC's head, amber: `!` while they have a quest you have not taken up, `?` while a quest under way is waiting at them. The minimap shows the same marks, and a strongbox for a bank or an awning for a shop. The `!` is grey while every quest they offer asks for a skill level you do not have, and hovering them says what is missing. The
data says who (`npc` on the quest and on a step, `quest_guide.gd` `marks()`). Under the name of anyone with a `role` in their NPC
data, the role in small type: Bank, Clinic, Cargo. A grey mark for unmet requirements is not built: `requires` is only text so far.

The quest book's page sells the quest: difficulty, length and region, what it pays ("In it for you"), and each `requires` line
checked against your levels when it starts with a skill and a number ("Salvaging 5, ... (you are 3, 2 to go)").

## Life record
The Character window ends with "Your life so far": things gathered, things made, creatures put down, times you woke at the clinic.
The server counts them in synced vars (`var.record_*`, `tally` in `server/src/world/vars.rs`); a character from before them starts at 0.

## Notices
Code: `client/scripts/ui/notice.gd`, fed by `WorldView.notify`.
- What the game tells you that is not speech (a level you lack, "I can't reach that", a catch, the examine text of what you
  clicked) is also written to Messages. NPC and player speech stays in Messages (and over heads) only.
- **Where:** a notice about the thing you are acting on, or examining, floats over that thing (46 px above its top, projected
  every frame, so it follows a moving spot and goes when the thing does). What you are acting on is the last thing you chose
  an option on, until you walk or wear, drop or eat something. Anything else, such as a level gained or food, stacks centred
  above the action area, 190 px from the bottom. A thing with several notices stacks them upward.
- Up to three at once, newest at the bottom; the same words again refresh one notice. 3 s, plus 0.05 s per character over 60,
  then a 0.4 s fade. Small (14 px) mostly see-through plate, no frame (`Notice` in `ui_theme.gd`); only a level gained is amber
  (picked out by its text, "level is now").

## Intended
From the project brief: what the game is meant to be. The rest of this file describes what exists.

### User interface
#### Layout system
- **Movable windows:** every panel (inventory, equipment/implants, skills, quest journal, ability book, ability
  bars, minimap, chat, XP tracker, combat target info, buff bar) can be dragged, resized, snapped to edges and
  other windows, and grouped as tabs. A **lock interface** toggle prevents accidental moves.
- **Layout presets** are saved to the player profile on the server, so they follow the account. Ship a sensible
  default layout.
- **Minimap** with compass, plus an orb for running or walking. Click the
  minimap to walk.
- **World overlays:** hitsplats, health bars over heads, overhead text, the destination mark, hover highlights
  and cursor changes.
- **Tooltips everywhere**, including item stats and comparisons with equipped gear.

#### Visual style: "worn diegetic tech", kept quiet (decided with the user; extended 2026-12-20)
- Dark steel-grey frames, thin and slightly 3D, with only minor wear: nicks, fine scratches, tiny screws. Takes after
  RS3's plain panels, with our own art. **No stickers, tape or scanlines.**
- Dark, slightly see-through faces; muted amber only for what is selected, hovered or being edited.
- **Recovered-OS framing** (2026-12-20, `../world/art-direction.md`): the interface is technology from the old
  civilization, still running, not a clean modern app. Cold charcoal faces; cyan `#00D9D0` only as a 1 px hairline
  on the active/focused panel and for implant/tech readouts, never on every bar; mono data labels as micro-labels
  under the familiar title; amber stays for selection, hover and editing. Readability first (detail in > Look).
- Typography must be legible first: Inter; the condensed and monospaced faces only for titles and screen text.
- One theme (`content/ui/base.toml`) plus 9-slice textures, so every panel shares one look.

#### Implementation
- Window manager and layout serialization in GDScript or Rust. Window **contents** are Godot scenes whose
  dynamic behavior comes from **client Luau scripts** bound to synced vars (ClientScript-style).
- **Accessibility:** UI scale, font size, colorblind-safe hitsplat and highlight palettes, rebindable keys,
  and reduced-motion and reduced-flicker options.

### Social
- Chat channels: public, private, crew (clan), trade, game messages. Friends and ignore lists.
- Crews (clans) with ranks and a crew hall later.

## XP, health and overhead text
- **Skills window:** health, which skill fights train, a 4-column grid of tiles (`skill_icon.gd` picture, level, thin bar
  to the next level; tooltip has XP), then the total level (`skills.md`).
- **Character window:** `ui/character_panel.gd`; time played is `var.playtime`, a minute at a time, saved with the
  character. The style buttons are Attack, Strength, Defence and Controlled.
- **XP:** `client/scripts/ui/xp_drops.gd`: one pill per skill at the top centre of the game view (the skill's icon and "+120"); the total
  grows with each gain and the pill fades 3 s after the last. Each gain also shows as "+36 xp", gliding up 90 px from a
  quarter of the way down the view while it fades.
- **Adrenaline:** a bar in the strip along the top of the ability bar, marked at 50%.
- **Ability bar** (`ui/ability_bar.gd`, its own window, never tabbed) and **Abilities** window (`ui/ability_book.gd`,
  in the side group), both showing `ui/ability_state.gd`. A slot shows its key, the level that opens it if locked, a
  shade that sinks as a wait runs out (with seconds when long), an amber edge when hovered or next, and amber corners when armed.
- **Health:** a bar at the left of the ability bar's strip, red and brighter when low; tooltip "Health 62 / 100". Implant
  charge is a teal bar at its right end, shown only while an implant is fitted.
- **Over heads:** names 17 px white; speech 24 px amber, a colour no name has; no plates. A line starting with a colour tag
  takes that colour.
- **Markup** (all game text): `<col=ff0000>`, `<b>`, `<i>` (`shared/src/markup.rs`, `client/scripts/markup.gd`). Chat, notices and
  over-head speech understand it (the last only a leading colour). The server strips tags from what players type.
