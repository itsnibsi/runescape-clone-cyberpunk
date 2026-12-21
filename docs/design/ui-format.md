# The interface format: `content/ui`

Status: design for step 1 of `docs/plans/2026-12-22-ui-from-data.md`; nothing here is built yet. Decision: ADR 0033.

## Files
`content/ui/*.toml`, any names, holding two kinds of table: `[window.<id>]` and `[theme.<id>]`. An id is defined once.
No engine words: sizes are **points** (pixels at 100 % interface scale), colours `#rrggbb[aa]`, pictures and typefaces
are asset names that each client maps to its own files. Unknown keys are errors. Defaults are not written.

A window is a **flat table of named nodes**, not nested tables: `[window.bank.node.<name>]`, joined by `children`.
A name is unique in its window; it is how other nodes, errors, tests, hot reload and the editor point at a node.

| Window key | Meaning |
|---|---|
| `title`, `root` | text of the title bar; the name of the top node |
| `place` | `dock`: the player moves, tabs and closes it (`layout.gd`). `center`: opened by the server, over the middle |
| `min`, `max`, `home`, `icon` | `dock` only: sizes, default `[x, y, w, h]` on 1920 x 1000 (same `home` = tabbed), picture |
| `opens`, `on_close` | `center` only: the data event that opens and closes it (`bank`), and the intent sent when the player closes it |
| `suspends` | `center` only: dock windows shaded and dead to input while this is open |

## Layout rules
Every node has `width` and `height`: a number, `"fit"` (default) or `"fill"`. **Fit** is the node's smallest size for its
content, measured by the client. A window is never smaller than the fit size of its root.

- **`row`, `column`** (the plan's "stack"): children in order along the main axis, `gap` between them, inside `padding`.
  A number is used as it is; `fit` takes the fit size; `fill` children share what the others and the gaps leave, equally,
  but none goes below its fit size (those that would are set to it and the rest share again). Whole points; leftovers go
  one each to the first. With no `fill` child, `justify` = `start` (default), `center` or `end` places the group.
- Across the axis: a number keeps it; `fill` takes all; `fit` takes all if `align = "stretch"` (default), else its fit
  size placed `start`, `center` or `end`.
- **`grid`**: `across` = n. Children fill left to right, then down. A column is as wide as its widest fit child, a row as
  tall as its tallest; `fill` means the whole cell. Spare space is left at the right and bottom.
- **`fixed`**: each child has `at = [x, y]` from the top left corner and a number or `fit` size. No flow. May overlap;
  later on top. Fit is the bounding box.
- A hidden node takes no space and no gap. What does not fit is clipped; only `scroll` and `slots` scroll.

## Widgets (closed set)
| Type | Keys beyond size and `style` | Meaning |
|---|---|---|
| `row`, `column`, `grid`, `fixed` | as above, `children` | layout only |
| `panel` | `children`, `gap` | a `column` drawn with its style's frame and padding |
| `scroll` | `children` (one) | vertical scrolling; fit height 0 unless given |
| `tabs` | `pages`, `titles` | a centred tab bar over the page nodes; one shown; the choice is kept while the game runs |
| `list` | `bind` (a list), `item` (a node), `gap` | the `item` subtree once per entry; inside it `bind = "entry.<field>"` |
| `label` | `text` or `bind`, `wrap` | one line, ellipsis when narrow, unless `wrap` |
| `button` | `text` or `icon`, `intent` or `do` | pressed by click only, never focused |
| `icon` | `name` or `bind` | a named picture |
| `meter` | `bind` (a fraction), `color` | a track filled to the fraction |
| `field` | `text` (placeholder), `clear` | one line of text; a search when a `slots` node names it |
| `amount` | `text`, `choices` | pick 1, 5, 10 or All; hides a "How many?" box for the `X…` menu entry |
| `slots` | see below | item slots |

The plan's "item slot" is `slots`: a single slot is `slots` with `only = "<slot name or number>"`.

### `slots`
`bind` (an item container), `cell` (side of a slot with its 2-point margin), `drag` (intent), `menu`, `search` (a `field`
node), `flush` (outer margin lies outside the node, so slot faces line up with text above), `tooltip_extras`
(`restores`, `gear_compare`), and one arrangement:
- `across` = n or `"auto"` (as many as the width holds, at least 1; then centred unless `flush`), with `rows` = the rows
  that show. Fit is `across x cell` by `rows x cell`, plus 12 for the scroll bar when the container holds more.
- `places = { <slot name> = [column, row] }`, for containers with named slots. Centred across; an empty place shows the
  slot's name.

Built into the widget, so no file says it: the icon; the count (nothing for 1, `100K` style, coloured by size); a
stand-in for an unknown item; faded counts of 0; drag after 6 points, dashed outlines on source and target, the move
shown at once and then replaced by the server's answer; a drag dropped if the server changes that slot; no menu or click
on an empty slot; click on release over the slot pressed; wheel and clicks never reach the world.

### Menu entries
`menu` is an ordered list; **a left click does the first entry that applies**, and the tooltip shows its words (over a dock
window also "+ N more options"). Each entry has `intent` (sent to the server) or `do` (handled by the client), and:
| Key | Meaning |
|---|---|
| `verb` | the words before the item's name; `{action}` is the item's own action (`do` has fixed verbs) |
| `amounts` | an `amount` node: expands to the chosen amount first, the other choices, then `X…` |
| `when` | `has_action` or `wearable`; the entry is left out otherwise. No other conditions exist |
| `first_when_shown` | a tab page node: while it is shown the entry moves to the top |

## Data names (closed)
| Name | Kind | Source | Step |
|---|---|---|---|
| `inventory.slots`, `equipment.slots`, `implants.slots` | items | `Inventory`, `Equipment`, `Implants` | 4, 5 |
| `bank.slots` | items | `BankOpened`, `Bank` | 4 |
| `shop.slots`, `shop.name` | items, text | `ShopOpened`, `Shop` | 8 |
| `health`, `run.energy`, `adrenaline`, `charge` | fraction | their messages | 8 |

Kinds are items, text, number, fraction and list; lists (quests, skills) arrive with the window that needs them.

## Intents and client actions (closed)
A file only names one; its arguments come from where it was used (`slot`, the `item` seen there, the picked `amount`, a
drag's `from` and `to`), taken **when the menu is built**, because the bank closes up.
| Name | Sends | Allowed on |
|---|---|---|
| `move_item`, `bank_move` | `MoveItem`, `BankMove` | `drag` of `inventory.slots`, `bank.slots` |
| `item_action` | one entry per action of the item: `Eat` → `Eat`, `Charge` → `UseCell`, else `Equip` | `inventory.slots` |
| `drop` | `DropItem` | `inventory.slots` |
| `unequip` | `Unequip` | `equipment.slots` |
| `withdraw`, `bank_equip` | `Withdraw`, `BankEquip` | `bank.slots` |
| `deposit`, `deposit_worn` | `Deposit`, `DepositWorn` | `inventory.slots`, `equipment.slots` |
| `deposit_all_carried`, `deposit_all_worn` | `DepositAll { worn }` | a button |
| `bank_close` | `BankClose` | `on_close` |

Client actions (`do`): `use` (select a carried item for use; only on `inventory.slots`), `examine`, `cancel`, `close`.
Shop, make and later intents are added with their windows. No name carries a free argument.

## Themes
A theme is tokens and styles. `extends` names another theme; only what differs is written. The `base` theme defines all.
- `color.<token>`, `space.<token>`, `type.<token>` = `{ face, size }`, `frame.<token>`: either flat (`fill`, one colour
  or two for top to bottom, `edge`, `width`, `radius`, `shadow`) or a picture (`image`, `corner`, tiled sides). `fades`
  means the player's window opacity applies to its fill.
- `style.<name>` = `{ type, color, frame, padding, hover, pressed, disabled }`, each optional; the states hold the same
  keys. A node's `style` picks one, else the style named after its widget type. That is all there is of "variants".
- Wherever a file takes a colour or spacing it takes a token name, never a literal; literals live in the theme's tokens.

```toml
[theme.base]
color.text = "#ede5d6"
color.dim = "#b3a998"
color.amber = "#ffbe6a"       # only what is selected, hovered or being edited
color.slot = "#181411eb"
color.slot_edge = "#2e2a25"
space = { tight = 4, gap = 8, pad = 14 }
type.body = { face = "inter", size = 14 }
type.title = { face = "barlow_condensed_semibold", size = 18 }
type.note = { face = "inter", size = 12 }
[theme.base.frame]
board = { image = "panel", corner = 14, fades = true }
key = { image = "button", corner = 6 }
key_down = { image = "button_pressed", corner = 6 }
slot = { fill = "slot", edge = "slot_edge", width = 1, radius = 3, fades = true }
[theme.base.style]
label = { type = "body", color = "text" }
title = { type = "title", color = "text" }
board = { frame = "board", padding = "pad" }
button = { frame = "key", color = "text", padding = "gap", hover = { color = "amber" }, pressed = { frame = "key_down", color = "amber" } }
slots = { frame = "slot", type = "note" }
[theme.contrast]
extends = "base"
color = { text = "#ffffff", slot = "#000000", slot_edge = "#8a8278" }
```
## The bank window
```toml
[window.bank]
title = "Bank"
place = "center"
root = "frame"
opens = "bank"
on_close = "bank_close"
suspends = ["inventory", "equipment"]

[window.bank.node]
frame = { type = "panel", style = "board", gap = "gap", children = ["head", "body"] }
head = { type = "row", children = ["title", "shut"] }
title = { type = "label", style = "title", text = "Bank", width = "fill" }
shut = { type = "button", icon = "close", do = "close" }
body = { type = "row", gap = "pad", children = ["store", "side"] }
store = { type = "column", gap = "tight", children = ["search", "stored", "picks"] }
search = { type = "field", text = "Search the bank", clear = true }
picks = { type = "amount", text = "Amount", choices = [1, 5, 10, "all"], height = 34 }
side = { type = "tabs", pages = ["pack", "worn"], titles = ["Inventory", "Equipment"] }
pack = { type = "column", gap = "tight", children = ["carried", "bank_pack"] }
bank_pack = { type = "button", text = "Deposit all", intent = "deposit_all_carried", height = 34 }
worn = { type = "column", gap = "tight", children = ["gear", "bank_worn"] }
bank_worn = { type = "button", text = "Deposit all", intent = "deposit_all_worn", height = 34 }
[window.bank.node.stored]
type = "slots"
bind = "bank.slots"
cell = 40
across = 12
rows = 8
height = "fill"
flush = true
search = "search"
drag = "bank_move"
menu = [
  { verb = "Withdraw", intent = "withdraw", amounts = "picks" },
  { verb = "{action}", intent = "bank_equip", when = "wearable", first_when_shown = "worn" },
  { do = "examine" },
  { do = "cancel" },
]
[window.bank.node.carried]
type = "slots"
bind = "inventory.slots"
cell = 40
across = 4
rows = 7
height = "fill"
flush = true
drag = "move_item"
menu = [{ verb = "Deposit", intent = "deposit", amounts = "picks" }, { do = "examine" }, { do = "cancel" }]
[window.bank.node.gear]
type = "slots"
bind = "equipment.slots"
cell = 48
height = "fill"
menu = [{ verb = "Deposit", intent = "deposit_worn" }, { do = "examine" }, { do = "cancel" }]
places = { head = [1, 0], neck = [1, 1], body = [1, 2], legs = [1, 3], feet = [1, 4], back = [0, 1], main_hand = [0, 2], hands = [0, 4], ammo = [2, 1], off_hand = [2, 2], ring = [2, 4], pocket = [2, 0] }
```
## The inventory window
```toml
[window.inventory]
title = "Inventory"
place = "dock"
icon = "inventory"
min = [160, 100]
home = [1700, 624, 212, 328]
root = "bag"
[window.inventory.node.bag]
type = "slots"
bind = "inventory.slots"
cell = 40
across = "auto"
width = "fill"
height = "fill"
drag = "move_item"
tooltip_extras = ["restores", "gear_compare"]
menu = [{ verb = "{action}", intent = "item_action" }, { do = "use" }, { verb = "Drop", intent = "drop" },
  { do = "examine" }, { do = "cancel" }]
```
## Today's behaviour, and what covers it
"Widget" = built into the widget as described above. "Client" = stays code in each client; the format cannot say it.

**Bank panel** (`bank_panel.gd`, `amount_row.gd`)
| Behaviour | Covered by |
|---|---|
| Centred panel, title, close cross; closing tells the server; the server can close it | `place`, `on_close`, `opens` |
| Inventory and gear windows shaded and dead meanwhile | `suspends` (the padlock shade is the client's) |
| Escape closes it, or first ends typing | Client |
| Clicks and wheel do not reach the world | Widget |
| 240 slots, 12 across, 8 rows showing, scrolls; scrolled to the top on opening | `slots`; on `opens` the client also scrolls to the top, shuts the menu, ends Use |
| Carried 4 x 7; gear laid out like a body; both footers end level | `across`, `places`, `fill` |
| Inventory / Equipment tabs, remembered between openings | `tabs` |
| Deposit all takes what the shown tab shows | one button on each page |
| Amount 1, 5, 10, All, starting at 1, remembered; left click moves it | `amount`, `amounts` |
| `X…` shows a box; Enter sends a positive number; Escape or nonsense drops it; closing hides it | `amount` |
| Menu order: chosen amount, others, `X…`, Examine, Cancel | `menu` |
| Gear: Wear first on the Equipment tab, else just above Examine | `when`, `first_when_shown` |
| Item noted when the menu is built, not when chosen | intent rule above |
| Search fades non-matches (trimmed, any case, part of name), scrolls to the first, nothing moves | `search` |
| Search: clear cross; Enter or a click elsewhere leaves it; emptied on closing; keys stay in it | `field`, `clear` |
| Drag to move or swap in bank and pack; shown at once; gear cannot be dragged | `drag`, Widget |
| World right-click and tooltip over the panel give the same entries | Client asks the renderer for a slot's entries |

**Inventory** (`inventory_panel.gd` and its handling in `world_view.gd`)
| Behaviour | Covered by |
|---|---|
| 28 slots flow to the window's width and scroll | `across = "auto"` |
| Item's own action first, else Use; then Drop, Examine, Cancel | `menu` order |
| Eat, Charge and Wear/Equip go to different messages | `item_action` |
| Use: amber ring; click another item to use it on it; same or empty slot, or a click elsewhere, ends it | `do = "use"`, Client |
| Use ends if the item leaves its slot; world targets offer "Use X → name" | Client |
| A drag ends Use | Client |
| Tooltip: heal or charge restored; gear compared with what is worn | `tooltip_extras` (sums stay in the client) |
| Highlight ring, dimmed, faded and counts-always slots (used by the shop) | Widget states, set by the client |
| Ribbon button and its order; which windows may share a frame | Client (`ribbon.gd`, `layout.gd`) |

**Not expressible, by design:** conditions beyond `when` and tabs; sums; a new verb or message; custom drawing (maps,
minimap: later a `custom` widget from a closed list); animation; world text; translation (strings are inline English);
the right-click menu, tooltip and shade (themed, not laid out).
**Differences from today, to accept or reverse:** (1) banked food shows "Eat" today, wired to `BankEquip`; `wearable`
drops it (`has_action` keeps it). (2) Gear acts on press today; here on release. (3) Two Deposit all buttons replace
one that reads the tab.

## `shared::ui`
```rust
pub struct Ui { pub windows: BTreeMap<String, Window>, pub themes: BTreeMap<String, Theme> }
pub struct Window { pub title: String, pub place: Place, pub root: NodeId, pub nodes: Vec<Node>, /* keys above */ }
pub struct Node { pub name: String, pub width: Size, pub height: Size, pub style: String, pub widget: Widget }
pub enum Widget { Row(Flow), Column(Flow), Grid(Grid), Fixed(Vec<Placed>), Panel(Flow), Scroll(NodeId),
    Tabs(Tabs), List(List), Label(Label), Button(Button), Icon(Source), Meter(Meter), Field(Field),
    Amount(Amount), Slots(Slots) }
pub enum Data { InventorySlots, BankSlots, /* … */ }   // name() and kind()
pub enum Intent { MoveItem, Withdraw, /* … */ }        // name(), where allowed, to ClientMessage
pub fn load_ui(root: &Path, containers: &Layout) -> Result<Ui, Vec<ContentError>>;
pub fn resolve_menu(slots: &Slots, ctx: &SlotContext) -> Vec<Entry>;   // order, when, amounts: once for all clients
```
TOML is read into one raw node struct with every key optional, then turned into `Node`: serde's tagged enums cannot
refuse unknown keys well, and this gives "`cell` is not a key of `label`". Errors are `ContentError` (file, key such as
`window.bank.node.stored`, line). `content-check` runs `load_ui` and checks:
- TOML parses; no unknown or misplaced keys; ids unique across files.
- `root` exists; every node is reached exactly once from it (no cycle, no orphan); only containers have children.
- Data names exist and their kind fits the widget; intents exist and are allowed where used; `search`, `amounts`,
  `first_when_shown` point at a node of the right type; `suspends` names dock windows.
- `places` covers exactly the container's slot names, no two in one place; `fixed` children have `at`.
- Every style and token named exists in every theme; `extends` has no cycle; `base` exists.

## Hot reload
The client watches `content/ui` (developer builds) and reloads between frames. All files are loaded and checked together;
on any error the old interface stays and the first error is shown. A changed window is rebuilt, keeping by node name the
tab, amount, search text and scroll position; a drag, Use or open `X…` box is dropped. The client therefore keeps the last
value of every data name, so a rebuilt window fills without asking the server. A theme change only restyles. Window
positions are untouched. The server never reads these files.

## Editor round trip (step 7)
The editor changes the file's syntax tree (`toml_edit`; check the version before adding), never rewrites it from the
types, so comments, key order and layout survive. Operations live in `shared::ui::edit`: set or unset a key, add, remove,
move, reparent, rename (which updates every reference to the name). A new node is written after the window's last one; a
removed node takes its comments. A node written inline stays inline. The editor saves only what passes the checks.
Tests: load and save with no change is byte for byte the same; after any operation, save and load gives the same `Ui`.
