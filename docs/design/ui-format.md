# The interface format: `content/ui`

Status: steps 1 to 6 of `docs/plans/2026-12-22-ui-from-data.md` are built: `shared::ui` reads and checks the files,
`content-check` runs it, the client takes its whole look from `base`, and
`built_window.gd` makes a window from its file. The bank, the inventory, the shop, the equipment, the skills, the combat, the character, the journal, the messages and the make window are made so. Decision: ADR 0033.
It holds what the **bank, inventory, shop, equipment, skills, combat, character, journal, messages and make windows** and the **whole of today's look** need. A widget, key, data name or
intent is added with the first window that needs it (grid, fixed, meter, theme inheritance, ...).

## Files
`content/ui/*.toml` holds `[window.<id>]` and `[theme.<id>]` tables. All of one window or theme is in one file, which it
remembers; a new window goes to `content/ui/<id>.toml`. No engine words: sizes are **points** (pixels at 100 % interface
scale); pictures and typefaces are asset names each client maps to its own files. Unknown keys are errors. A window is a
**flat table of named nodes**, `[window.<id>.node.<name>]`, joined by `children`; errors, tests, hot reload and the
editor point at a node by name.

| Window key | `place = "dock"` (the player moves it, `layout.gd`) | `place = "center"` (the server opens it) |
|---|---|---|
| `place`, `root` (the top node) | required | required |
| `title` (title bar, ribbon, shade), `icon`, `min`, `home` `[x, y, w, h]` | required | forbidden: heading is a node |
| `max` | optional | forbidden |
| `opens`, `on_close` (the intent sent when the player closes it) | forbidden | required |
| `suspends` (dock windows shaded and dead while this is open) | forbidden | optional |

`opens` is a closed list of data events; today `bank` (`BankOpened` opens, `BankClosed` closes) and `shop` (`ShopOpened`, `ShopClosed`). Opening also scrolls to
the top, shuts the context menu and ends Use. Several `suspends` add up.
A dock window is shut while an open window suspends it (`_shade_windows` in `world_view.gd`).

## Layout
Sizes first, then positions, top down. `width`, `height`: a number, `"fit"` (default) or `"fill"`.
- **Fit** is the natural size: text unwrapped on one line, as the client measures it. Nothing wraps (when a widget that
  wraps is added: all widths are solved first, then heights). Every node's minimum is its fit size.
- **`row`, `column`**, `panel` (a framed column): children in order, `gap` apart. Along the main axis a number is used as
  is (but no lower than a line of its text), `fit` takes fit, and `fill` children share equally what is left, none below its fit (those are set to it and the
  others share again); whole points, leftovers one each to the first. With no `fill` child the space stays at the end.
- Across the axis, in this order: a number is kept, at the start; `fill` and `fit` take the whole width or height.
  There is no `align` or `justify`. `padding` comes only from the node's style, `gap` only from the node.
- **`scroll`**: a `column` that takes the wheel and a bar when it is higher than its room. It asks for the width of what is in it and for no
  height, and what is scrolled away cannot be pointed at.
- **`tabs`**: a bar (a `button` per page, `tight` apart, at its `align`: `center` unless said; none narrower than `title_width`),
  its `gap` (`tight` unless said), then the pages. A page's own size in points is the least it is given. Fit width is the widest of
  the bar and **every** page; fit height is bar plus the tallest page, so switching moves nothing. Every page gets the
  same rectangle; one is shown. Else a node is only hidden by `hides`: it takes no room, nor a gap, while the game says there is nothing to show.
- A `button` with `icon` is a square (26, `size.close`), never stretched, centred across the axis. A label's text starts at
  the left, in the middle of its height.
- **Root**: a centred window's root takes its fit size and is centred on the screen (`fill` on it means fit). A dock
  window's root takes the frame's whole content area, whatever its own size says; the frame is at least `min` and at
  least the root's fit plus the frame.

## Widgets (closed set)
| Type | Required | Optional (besides `width`, `height`, `tip` (what pointing at it says) and, on what draws something, `style`) | Meaning |
|---|---|---|---|
| `row`, `column` | `children` | `gap` | layout |
| `panel` | `children` | `gap` | a column drawn with its style's frame and padding |
| `scroll` | `children` | `gap` | a column that scrolls, `padded` unless its style says otherwise |
| `tabs` | `pages`, `titles` (same length) | `align`, `gap`, `title_width` | the shown page is kept while the game runs |
| `label` | `text` | `bind`, `align` (`start`, `center`, `end`), `hides`, `whole` | one line, ellipsis when narrow. With `bind` the game fills it in (`text` stands there until then), it asks for no width of its own, and cut short it tells the rest on hover; `whole` makes it ask for the width of its words and never cut them |
| `list` | `bind` | `across`, `gap` | rows the game makes, one under another or `across` side by side; its style (`card`) is theirs |
| `line` | `text`, `bind` | `wraps` | words on the left and on the right what the game says of them, in `<style>_figure` |
| `choice` | `bind`, `titles` (as many as the game has, in its order) | `tips`, `across`, `gap` | buttons of which one is down |
| `dropdown`, `cycle` | as `choice` | `cycle`: `tips` | the one chosen, with the rest in a list under it, or one press after another |
| `picture` | `picture` (`health`, `total`) | | a small drawing in its style's colour, 22 points unless `width` says so |
| `separator` | | | a line across |
| `price` | `bind` | `text` before, `unit` after, `hides` | the mark for Scrip and a number, short and coloured by its size, "→" what it is about to become, the exact figure on hover |
| `quantity` | `text` (on the button for the most), `choices` | | one fewer, a number to type over, one more, the most; dead while there is nothing to choose |
| `button` | one of `text` / `icon`; one of `intent` / `do` (`close`, `trade`, `back`, `send`) | `worn_when_shown` | click only, never focused |
| `field` | | `text` (placeholder), `clear` | a line of text; a search when `slots` name it |
| `amount` | `text` (its label), `choices` | | toggles "1", "5", "10", "All"; the chosen one is kept |
| `slots` | `bind`, `cell`, one of `across` / `places` | `rows`, `flush`, `drag`, `menu`, `search`, `tooltip_extras` | |

`amount` also holds the typed box of the `X…` entry: placeholder "How many?", 10 characters, beside the toggles.

### `slots`
`bind` is an item container, `cell` the side of a slot including its 2-point margin, `search` names a `field`.
- `across = n` needs `rows`, the rows that show. Fit is `n x cell` by `rows x cell`, plus 12 wide for the scroll bar
  when the container has more than `n x rows` slots. Slot `i` sits in column `i mod n`, row `i div n`.
- `across = "auto"` (no `rows`): `n = clamp(floor((w + 4 if flush) / cell), 1, slots)` for width `w`; if the rows then
  exceed the height, once more with `w - 12`, and the list scrolls. Fit is one cell (plus the bar).
- Where the columns start: with `flush`, at `-2` (the first slot face is on the node's left edge, so it lines up with
  text above); else at `floor(max(w - n x cell, 0) / 2)`, centred.
- `places` = one string per row of slot names, `-` for a gap: a picture of where each named slot sits. Fit is its columns and rows
  times `cell`, centred across. An empty place shows the slot's name. `flush`, `rows`, `drag` and
  `search` are forbidden. Their style is `gear_slot` unless they name one.
- A style that slots name needs its `<style>_count` too, and with `places` its `<style>_name` and `<style>_filled` (the box of one
  that holds something).

Built in, so no file says it: the icon; the count (nothing for 1, `100K` style, coloured by size); a stand-in for an
unknown item; faded counts of 0; drag after 6 points, dashed outlines on source and target, the move shown at once and
then replaced by the server's answer; a drag dropped if the server changes that slot; no menu or click on an empty slot;
left click on release over the slot pressed (`places`: on press); wheel and clicks never reach the world.

### Menu entries
`menu` is an ordered list; **a left click does the first entry that applies**, and the tooltip shows its words (over a dock
window also "+ N more options"). The words are the verb, then the item's name; with an amount `Withdraw 5 <name>`,
`Withdraw All <name>`, `Withdraw X… <name>`; `cancel` is "Cancel". Keys:
| Key | Rule |
|---|---|
| `intent` or `do` | exactly one |
| `verb` | required with `intent` (`{action}` = the item's own action), forbidden with `do` |
| `amounts` | an `amount` node; only with an intent that takes an amount: chosen first, the other choices, then `X…`. Or a `quantity`: its choices in order, and `X…` picks the item and types into it |
| `when` | `wearable`: left out unless the item has a gear slot; `sellable`: unless a shop would buy it |
| `first_when_shown` | a page of a `tabs` node: while it is shown the entry moves to the top |

## Data names, intents, client actions (closed)
Data: `trade.mine`, `trade.theirs` (`Trade`; items in their owner's inventory slots), `inventory.slots` (`Inventory`), `equipment.slots` (`Equipment`), `bank.slots` (`BankOpened`, `Bank`), `shop.slots` (`ShopOpened`, `Shop`).
Words, for a `label`: `skills.health`, `skills.total`, `shop.name`, `shop.picked`, `shop.examine`, `shop.refusal`, `trade.title`, `trade.their_name`, `trade.status`, `trade.warning`. Scrip, for a `price`: `shop.each`,
`shop.total`, `shop.money`, `trade.my_value`, `trade.their_value`, `exchange.guide`, `exchange.total`, `exchange.money`.
The Exchange also has the words `exchange.picked`, `exchange.going`, `exchange.refusal`, the choice `exchange.side` (2) and
the lists `exchange.offers`, `exchange.found`.
For a `label` or a `line` also `character.level`, `.health`, `.max_hit`, `.accuracy`, `.armour`, `.playtime`, `.gathered`, `.made`, `.felled`,
`.knocked_out`; for a `label`, `combat.weapon`. For a `choice`, `dropdown` or `cycle`: `combat.style` (4), `combat.gun_style` (3), `combat.retaliate` (2), `journal.filter` (4), `journal.order` (2). Rows, for a `list`: `skills.tiles`, `skills.ladder`, `journal.quests`, `messages.lines`. The make window has the word `make.title` and the rows `make.lines`.
A file only names an intent; its arguments (`slot`, the `item` seen there, the picked `amount`, a drag's `from` and
`to`, `worn`) come from where it is used and are taken **when the menu is built**, because the bank closes up.
| Intent | Sends | Allowed as |
|---|---|---|
| `move_item`, `bank_move` | `MoveItem`, `BankMove` | `drag` of `inventory.slots`, `bank.slots` |
| `item_action` | one entry per action of the item: `Eat` → `Eat`, else `Equip` | menu of `inventory.slots` |
| `drop` | `DropItem` | menu of `inventory.slots` |
| `unequip` | `Unequip` | menu of `equipment.slots` |
| `withdraw`, `bank_equip` | `Withdraw`, `BankEquip` | menu of `bank.slots` |
| `deposit`, `deposit_worn` | `Deposit`, `DepositWorn` | menu of `inventory.slots`, `equipment.slots` |
| `deposit_all` | `DepositAll { worn }`; `worn` is whether the page `worn_when_shown` names is shown | a button |
| `bank_close`, `shop_close` | `BankClose`, `ShopClose` | `on_close` |
| `trade_offer`, `trade_withdraw` | `TradeOffer`, `TradeWithdraw` | menu of `inventory.slots`, `trade.mine` |
| `trade_decline` | `TradeDecline` | `on_close` |
| `exchange_close` | `ExchangeClose` | `on_close` |
| `make_close` | `MakeClose` | `on_close` |
| `buy`, `sell` | `Buy`, `Sell` | menu of `shop.slots`, `inventory.slots`; the button that does `trade` |

Client actions (`do`): `use` (select a carried item; only on `inventory.slots`), `examine`, `cancel`, `close`,
`trade` (a button of the shop: buy or sell what is picked; of the Exchange: make the offer), `accept` (a button of the trade window: accept the screen shown), `back` (a button of the skills: from one skill's ladder to all), `send` (a button of the messages: say what is typed), `more` (a button of the make window: show or hide what is far off).

## Themes
A theme replaces the colours and `_build` of `ui_theme.gd`; hand-written panels read its colours by name. The game uses
`base`. A theme has `color`, `space`, `type`, `frame`, `style` tables, and **must define every name below**.
- A colour is a `color` name or `#rrggbb[aa]`. Padding is a number, a `space` name or `[x, y]`.
- `type` = `{ face, size, tracking, caps, outline, outline_color }` (an outline of so many points round each letter). A `frame` is one layer or a list drawn bottom to top, each with `kind` and
  optional `inset` (points, or `[x, y]`) and `fades` (the player's window opacity multiplies its alpha):
  `fill` (`color`, `color_bottom` for a top-to-bottom gradient; `edge`, `width`, `radius`), `shadow` (`color`, `size`, `radius`),
  `image` (`image`, `corner`, sides tiled), `bar` (`color`, `side`, `size`), `dash` (`color`, `dash`, `width`).
- `style` = `{ type, color, frame, padding }` plus the states `hover`, `pressed`, `hover_pressed`, `disabled`, `focus`
  with the same keys. What a state leaves out is as in the plain form; `hover_pressed` left out is `pressed`. A `focus` frame
  is drawn over the plain one, the others take its place.
- A part of a widget that is drawn its own way is **its own style**, `<style>_<part>`: `check_box` and `check_tick`,
  `field_hint` (the placeholder), `slot_count`, `scroll_bar_grabber`. How big and where the part is, is the widget's. `plain` draws
  nothing; it is what `row`, `column` and `tabs` use. An `amount` uses `label`, `slots` use `slot`.
- A node's `style` picks one, else the style named after its type (`label`, `button`, ...).

```toml
[theme.base.color]
text = "#ede5d6"
amber = "#ffbe6a"
[theme.base.frame]
button = { kind = "image", image = "button", corner = 6 }
button_hover = { kind = "image", image = "button_hover", corner = 6 }
window = [
    { kind = "shadow", color = "#0000004d", size = 5, radius = 6 },
    { kind = "fill", color = "#2e2a25f5", color_bottom = "#1d1a17f5", inset = 2, fades = true },
    { kind = "image", image = "frame", corner = 10 },
]
[theme.base.style.button]
type = "body"
color = "text"
padding = 8
frame = "button"
hover = { color = "amber", frame = "button_hover" }
```

**Colours:** `text` ede5d6, `dim` b3a998, `label` c8b89a, `amber` ffbe6a, `better` 86c878, `worse` e0644c, `outline`
120f0d, `steel` 4a443c, `highlight` 6a6258, `bezel_top` 2e2a25, `bezel_mid` 262320f5, `bezel_bottom` 1d1a17, `face`
1d1a17f0, `slot` 181411eb, `slot_edge` 2e2a25, `title_bar` 24211d, `screen` 100e0c, `life` c83a2a,
`run` e8d060, `charge` 5af0d0, `line` c8623a, `chat_player` 9cc4e4, `chat_npc` ffe060, `chat_world` e8a878, `chat_party` 8fd6a0, `chat_whisper` d8a0e0, `chat_game` ffbe6a, `name_npc`
ffe060, `name_object` 6ad8e0, `name_item` ffa04a, `count_1` ffe573, `count_100k` edf0f2, `count_10m` 85de85, `count_1b`
80c4ff, `count_1t` cca1ff, `missing` ff00ff. **Space:** `tight` 4, `gap` 8, `pad` 14. **Faces:** `inter`,
`barlow_condensed_semibold`, `plex_mono`.

**Styles** and today's values. `content/ui/base.toml` is the full list, with the parts; the closed list is `STYLES` in
`shared/src/ui/theme.rs`:
| Style | Look |
|---|---|
| `label`; `title`; `note` | inter 14 text; barlow 18; inter 12 dim |
| `panel`, `screen`, `board` | image `panel` corner 14, padding 14 |
| `menu`, `tooltip` | image `menu` corner 14, padding 7 |
| `button` | images `button`, `button_hover`, `button_pressed` (also disabled) corner 6, padding 8; hover and pressed amber; disabled #dfdfdf80; focus nothing; held under the pointer it looks pressed |
| `field` | fill screen, edge #38332d 1, padding [8, 4]; focus adds an amber edge 1; placeholder `note` colour; no fade |
| `check` | text, hover amber, no frames, gap 8; its 16-point box: edge #898580, fill #08090b, tick amber |
| `scroll_bar` | grabber fill #605a53 radius 2; track #00000059, padding [3, 0] |
| `separator` | bar #605a53, size 1 |
| `price`, `price_mark`; `warning` | inter 14 dim, its mark ffe573; inter 12 amber |
| `line`, `line_figure` | inter 12 text, and amber |
| `quest_new`, `quest_active`, `quest_done` | e66152, edc24d, 73cc6b |
| `heading` | barlow 18 amber |
| `vital_edge`, `vital_lock`, `xp_ring*` | colours only: the health strip's edge and padlock, and the experience rings |
| `figure`; `meter`; `skill_bar_empty`, `skill_bar_full` | amber; the empty part of a bar #00000073; a skill's bar at both ends of a level, the hues between them on the way |
| `padded`; `card` | padding 9; fill #00000047 edge #ffffff0e 1, padding 8 |
| `inset` | fill screen edge #38332d 1, fades, padding 0 |
| `notice` | fill #1d1a178c radius 4, padding [10, 3] |
| `chat_line`; `chat_input`; `chat_send` | plex 13 text; as `field` with padding [6, 4], inter 13, caret amber; as `button` at 13, padding [8, 3] |
| `window` | the three layers above; padding 5 |
| `title_bar`; `window_title` | fill title_bar, bar outline below 1; plex 12 caps tracking 1.5, label |
| `tab` | 12, dim; hover text, fill #ffffff0a; pressed text, fill #ffffff12, bar amber 2 below |
| `ribbon_cell` | dim at 55 % when closed, else text; hover #ffffff0d; pressed #ffffff14, bar amber 2 |
| `edit_outline`, `handle` | edge amber 1; `button` frame plus edge #ffbe6ab3 |
| `close` | cross text, hover amber (title bar: dim, hover amber) |
| `menu_header`; `menu_row` | plex 10 caps tracking 1.5 label, bar outline; padding 3, hover fill #656059bf |
| `shade` | fill #050608e6; lock dim, keyhole outline; status `note` |
| `slot` | fill slot edge slot_edge 1 radius 3, fades; count inter 11 outlined black 4 |
| `gear_slot` | fill #00000047 edge #ffffff0e 1, no fade; count inter 12; name 9 #b3a998bf |
| `slot_selected`; `drag_source`, `drag_target` | edge amber 2; dash 4 width 1, dim and amber |
| `unavailable` | disc #120f0de6, ring and slash dim |

The shapes of glyphs (cross, padlock, slash, tick, screws, window icons) and the icon alphas (dimmed 0.3, searched-out
0.18, carried 0.8) are each client's. The `panel`, `menu`, `button*` and `frame` pictures are painted by
`client/tools/make_ui_textures.gd` from the colours of `base`; run it after changing one of those.

## The bank window
```toml
[window.bank]
place = "center"
root = "frame"
opens = "bank"
on_close = "bank_close"
suspends = ["inventory", "equipment"]

[window.bank.node]
frame = { type = "panel", style = "board", gap = "gap", children = ["head", "body"] }
head = { type = "row", gap = "tight", children = ["heading", "shut"] }
heading = { type = "label", style = "title", text = "Bank", width = "fill" }
shut = { type = "button", icon = "close", do = "close" }
body = { type = "row", gap = "pad", children = ["store", "side"] }
store = { type = "column", gap = "tight", children = ["search", "stored", "picks"] }
search = { type = "field", text = "Search the bank", clear = true }
picks = { type = "amount", text = "Amount", choices = [1, 5, 10, "all"], height = 34 }
side = { type = "column", gap = "tight", children = ["pages", "bank_all"] }
pages = { type = "tabs", pages = ["carried", "gear"], titles = ["Inventory", "Equipment"], height = "fill" }
bank_all = { type = "button", text = "Deposit all", intent = "deposit_all", worn_when_shown = "gear", height = 34 }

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
    { verb = "{action}", intent = "bank_equip", when = "wearable", first_when_shown = "gear" },
    { do = "examine" },
    { do = "cancel" },
]

[window.bank.node.carried]
type = "slots"
bind = "inventory.slots"
cell = 40
across = 4
rows = 7
flush = true
drag = "move_item"
menu = [{ verb = "Deposit", intent = "deposit", amounts = "picks" }, { do = "examine" }, { do = "cancel" }]

[window.bank.node.gear]
type = "slots"
style = "gear_slot"
bind = "equipment.slots"
cell = 48
menu = [{ verb = "Deposit", intent = "deposit_worn" }, { do = "examine" }, { do = "cancel" }]
places = ["- head pocket", "back neck ammo", "main_hand body off_hand", "- legs -", "hands feet ring"]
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
drag = "move_item"
tooltip_extras = ["restores", "gear_compare"]
menu = [
    { verb = "{action}", intent = "item_action" },
    { do = "use" },
    { verb = "Drop", intent = "drop" },
    { do = "examine" },
    { do = "cancel" },
]
```

## Today's behaviour that stays code in each client
- Escape closes a centred window, or first leaves a text box; the close cross tells the server (`on_close`).
- Search fades non-matches (trimmed, any case, part of name), scrolls to the first; Enter or a click elsewhere leaves the
  box; emptied on closing; keys stay in it. `X…`: Enter sends a positive number, Escape or anything else drops it.
- World right-click and tooltip over a window ask it for a slot's entries. Tabs, amount and search are widget state.
- Use: amber ring; another item takes it; the same or an empty slot, a drag, the item leaving, or a click elsewhere ends
  it; world targets offer "Use X → name". `tooltip_extras` sums (restored, compared with worn) are computed in the client.
- Ribbon order, which windows may share a frame, the shop's pick, sums, reasons for refusing and dim, and that its shelf writes every count.

**Not expressible:** other conditions, sums, new verbs or messages, custom drawing, animation, translation.

**What stays hand-written (2026-12-25, closing step 8):** the dialogue (a 3D portrait, a wrapping line, pinned to the
bottom and stepping aside for the messages), the departures board (its transit map is drawn), options and the login
and help and the `Esc` screen (client-local sliders, checks, dropdowns and key capture the format has no widgets
for; the login is also before the world), the ribbon and the tracker's cards (drawn chrome and made rows), the
quest book and `board.gd` under them, and the world map and minimap, hand-drawn by design. Each stays code until a
window that needs its widget arrives.
**One difference from before:** the bank offered banked food "Eat", wired to `BankEquip`, which the server refused; `wearable` drops it.

## `shared::ui` and the Godot bridge
`load_ui(root, containers) -> Result<Ui, Vec<ContentError>>`: `Ui` holds windows and themes by id, a window its nodes
in a `BTreeMap` by name, and which file each is in; **equality is by name and value**, never by file order. Each node is
read as one raw struct with every key optional, then checked per type, so the message is "`cell` is not a key of
`label`". `Widget`, `Data`, `Intent` are closed enums. `menu.rs` holds the rules every client shares: `resolve_menu` (order,
amounts, `when`) and `Intent::message`, the message each intent becomes.
- Built: `UiFiles` (`client-ext/src/ui_files.rs`), a class of its own so that the look needs no item library: `load(path) -> bool`,
  `last_error()`, `theme(id)` (names replaced; colours as `Color`, padding as `Vector2`, each state filled in from the plain form).
  `ui_theme.gd` makes the Godot theme, the style boxes (`style_box(style, state)`) and the names panels use from it.
- `windows()`; `window(id)` (`{place, root, nodes: {name: {type, width, height, style, ...}}, ...}`, defaults filled in,
  `places` as slot numbers); `load_with(path, file, text)` reads the files with one more, unsaved or only for a test.
- `client/scripts/ui/built_window.gd` makes the controls: `BuiltWindow.new(id, library)`, `parts` by node name,
  `fill(data, items)`, `is_shown(page)`, `entries_at(point)`, `close`, `dismiss`, the signals `menu_requested`, `chosen` and
  `asking` (before anything is sent), and `first_say`, by which Use comes before a click. Its
  buttons, drags and menus send through `conn`. Every widget is in the gallery ("Kit", from `gallery/kit.toml`) and
  checked by `ui_kit_smoke.gd`, which also holds the bank to its measurements and to what it sends.
- `UiFiles.menu(window, node, {item, slot, actions, wearable, sellable, amounts, shown})` → `[{verb, do, intent, args, typed_in}]`.
- `GameConnection.send_intent(name, args) -> bool`: `Intent` builds the `ClientMessage`; an unknown name or a missing or
  out-of-range argument warns and sends nothing. It replaced the functions only the two windows used.
- `UiTheme.files` holds the parsed files for the whole client.
- **`shop_panel.gd`** holds what a file cannot say: which thing is picked, the sums and why not. It needs six nodes by name and
  gives the rest their words with `tell(data, words)` and `tell_price(data, count, after, known)`.
- **`equipment_panel.gd`** shows what is worn; a left click unequips.
- **`make_panel.gd`** makes the lines (`fill_list`), says what each takes and whether it can be made, holds back what
  is far off behind `more`, and fits the window's height to the lines seen.
- **`skills_panel.gd`** makes the tiles and the ladder (`fill_list(data, rows)`, anew on `rebuilt`) and shows the overview or the ladder.
- **`chat_box.gd`** puts the lines (`message_box.gd`, kept when the window is made again) in the list and minds the keyboard.
- **`journal_panel.gd`** filters, sorts and searches the quests and makes their rows.
- **`character_panel.gd`** gives the lines their words.
- **`combat_panel.gd`** shows the styles of what is held: of its two choices, `style` or `gun_style`.
- **`bank_panel.gd` is an adapter**: it extends the built window and gives its nodes the names the rest of the client uses
  (`grid` = `stored`, `title_label` = `heading`, `close_button` = `shut`, `deposit_all` = `bank_all`, `tab`, `show_tab`, `open`).
- Export builds: the files are read like the rest of `content/`, from the folder beside the game or `--content=`, never
  `res://`; asset names map to `res://` files the client preloads. Packaging `content/` is unsolved for all content today.
- Broken files at startup: there is no older interface to keep, so the client shows the first error in the engine's plain
  look and does not enter the world. No built-in copy. `content-check` and the smokes keep this out of `main`.

**Checks** (`content-check`): the tables above (required, forbidden and exactly-one keys); ids unique, each in one file;
every node reached once from `root`; only containers have children; names (data, intent, style, colour, `do`, event)
exist in every theme and fit where used; `search`, `amounts`, `worn_when_shown`, `first_when_shown` point at the right type; `places`
names each of the container's slots exactly once; `suspends` names dock windows; every theme defines every built-in name, and there is a `base`.

## Hot reload
In developer builds the game and the gallery look at `content/ui` twice a second (`client/scripts/ui/ui_watch.gd`) and take a
change up once it has stopped changing. All files load together. The game says in the chat that it read them.
- **On any error the old ones stay**, and the chat names the file, the line and what is wrong. A window that would lose a node its
  code asks for (`BuiltWindow.needs`) stays as it was too.
- A window is made again (`rebuilt`: its `parts` are new controls) and keeps the page, amount, search and scrolling by node name. A
  drag or a number being typed is dropped, and an open menu closes.
- **Takes a restart:** a docked window's `title`, `icon`, `min`, `max` and `home`; what a hand-written panel copied from the look
  when it was made; the pictures painted from the colours (`tools/make_ui_textures.gd`).

## A second look
`client/scripts/gallery/second_theme.gd` makes one out of the text of `base.toml`: light instead of dark, no pictures, wider spaces,
another title face. It is a test, not a choice for players. See it with
`studio godot gallery --sheet <absolute.png> --theme=second`. What stays the same there is written in code and not in the theme.

## Files and the editor (from step 1 on)
How the editor is used: `ui-editor.md`.
- `studio check` already runs `taplo fmt --check` on every TOML file: 120 columns, 4 spaces, short arrays collapsed, long
  ones one element per line. So **an inline table fits in 120 columns** (taplo would split an array inside a longer one);
  a longer node is its own table. taplo also explodes an array inside an inline table of a multi-line array, so no key
  takes a list there. The examples above pass `taplo fmt` (0.10.0) unchanged.
- `content-check --write` generates `content/schemas/ui.schema.json` from the raw types; `studio check` gains a
  `taplo-ui` step (also in `--changed`, the step-list test and CI). `content/ui/` joins `client/` and `content/maps` in
  the rule for running the Godot smokes (`CLAUDE.md`, the verify skill).
- The editor changes the syntax tree (`toml_edit`; check its version first), never rewrites from the types. Operations
  (`shared::ui::edit`): set or unset a key, add, remove, move in `children`, rename (updating every reference). A new
  table goes after the last table of the same window in its file, a new inline node at the end of `[window.<id>.node]`.
  Comment lines directly above a table or key, and one after it on its line, belong to it and go where it goes; a
  comment followed by a blank line belongs to the file and stays. Output is in taplo's form.
- Tests: load and save unchanged is byte for byte the same; after each operation, save and load gives an equal `Ui`, the
  file passes `taplo fmt --check` and the schema, and every comment not removed with its node is still there.
