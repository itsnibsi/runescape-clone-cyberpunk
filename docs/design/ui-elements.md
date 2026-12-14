# Interface element catalogue

What a panel is made of, taken from the 15 pages of the UI concept book (`docs/concept/ui-look-and-feel.pdf`) so the
book is no longer needed to build a new kind of interface. It is a **reference, not a specification**: where the game
differs, "Ours" says so (`docs/design/interface.md` is what exists; `docs/plans/2026-12-14-interface-rs3-blend.md` is
where it is going). The book's place names, people and numbers are examples and are not canon. Colour and font tokens
live in `client/scripts/ui/ui_theme.gd`.

## Tokens
- **Surfaces:** bezel top `#2E2A25` to bottom `#1D1A17`, border `#4A443C`, highlight `#6A6258`, shadow `#120F0D`, title
  bar `#24211D`, screen (insets) `#100E0C`, empty slot `#171512`.
- **Text:** strong `#F4EAD8`, body `#EDE5D6`, muted `#B3A998`, label `#C8B89A`.
- **Accent:** phosphor amber `#FFBE6A` (selected, hovered, edited, game messages), deep amber `#C87A2A`.
- **Vitals:** life `#C83A2A`, adrenaline `#FFB040`, implant charge `#5AF0D0` (teal, used only for implants and charge),
  run `#E8D060`.
- **Names:** NPC `#FFE060`, object `#6AD8E0`, item `#FFA04A`. **Foe level colours:** easier `#7AE060`, even yellow,
  harder `#FF7A3A`, deadly `#E83A2A`.
- **Type:** Plex Mono 11 caps for labels, Plex Mono 13 for screen text, Inter 14 for menus and body, Inter 600 16 for
  names, Barlow Condensed 28 for headers and 52 for banners.

## Window anatomy
1. **Title bar:** mono caps label, a count on the right (`13/28`), a screw at each end.
2. **Body:** two-tone bezel gradient, thin border, rounded corners.
3. **Edge wear:** light top edge, heavy bottom edge, soft drop shadow.
4. **Screen inset:** near black, 1 px edge, amber text (chat, search, amount fields).
Ours: 20 px title bar that is the tab row when windows share a frame; no scanlines (banned).

## Component states
- **Slot:** default, hover, selected (amber edge), drop target (dashed amber), use mode (white edge), placeholder
  (faded icon with count 0), empty (darker than the window).
- **Ability slot:** ready, just used (amber glow), queued (white edge), cooldown (dark overlay with the ticks left),
  low adrenaline (faded), implant (teal edge). Key number bottom right of the slot.
- **Button:** default, hover (amber text), pressed (inverted). **Tab:** on (amber edge and text), off (grey).
- **Hit markers:** red jagged star for damage, larger amber star for a critical, blue square for blocked, green cross
  for healing, dark red drop for bleed.
- **Cursors:** default, interact (hand), attack (crossed blades), talk (speech bubble).

## Heads-up display
- **Target box** (top left): name in level colour, level, health bar, style and weakness lines.
- **Minimap and orbs** (top right): compass; ring orbs for life, adrenaline, charge, run, each with a label.
- **Ability bar** (bottom centre): ten to twelve slots, a labelled adrenaline meter above (marked at 50%), keys `1` to
  `0`, a buff and debuff strip above that with ticks remaining (teal implant, amber boost, red harm).
- **Chat** (bottom left): five tabs All, Game, Public, Private, Crew; unread counts as amber pills; game messages amber
  phosphor, public off-white, private soft blue, crew green, broadcast yellow; one-line input with a prompt.
- **Mouse-over text** (top left in the book): the left-click action and the target's name in its colour, plus
  "/ N more options". Ours: at the pointer.
- **XP drops** (by the minimap): amber text, drops in one tick group into one line. **Health bars over heads:** only in
  combat, green on red, 90 px wide. **Low life:** below 25% the life orb glows red and the screen edges darken red; no
  flashing. **Overhead text:** in the speaker's name colour, a few seconds, never a bubble.
- **World cues:** teal corner brackets on hover (not a glow), an amber destination flag with a ring that fades on
  arrival, stacked orange labels over ground items, teal outline on valid use-on targets.

## Windows and layout
- **Drag** by the title bar; snap within 12 px of a screen edge or window with an amber guide labelled with the edge.
- **Resize** from any edge or corner: amber corner grips and a size readout; each window has a minimum.
- **Tabs:** drop a window on another's title bar; the target lights and shows the tab it will gain.
- **Lock:** a padlock locks every window at once, hides grips, ignores drags, confirms with a short notice
  ("Interface locked. Windows can't be moved or resized. Ctrl+L to unlock"). Ours: padlock at the ribbon's right edge.
- **Layouts menu:** Default plus three saved layouts per account (checkmark on the current), "+ Save current layout".
- **Feedback:** every system change gets a short confirmation in a plain window, never a blocking modal.

## Inventory, items and menus
- **Inventory:** 28 slots in 4 columns, stack counts top left of the slot, `13/28` in the title bar.
- **Item tooltip:** name, tier line in mono caps, stats with the difference from what is worn (green better, orange
  worse), requirements, an italic flavour line. Book delay 300 ms; ours has none.
- **Drag:** source slot dashed, icon follows the cursor at 70%, target slot lights up.
- **Right-click menu:** a `CHOOSE OPTION` caption, first option is the left-click default, names in their colour,
  options you cannot use yet stay listed in grey with the requirement, Cancel last.
- **Use X on Y:** the mouse-over text reads `Use X -> Y` with valid world targets outlined teal; a selected item has an
  amber border until used or cancelled.
- **Amount prompt:** "How many?" window with an inset field and buttons 1, 5, 10, All, X; Enter repeats the last
  choice.

## Combat and equipment
- **Level-up banner:** top centre, stamps in over 400 ms, holds 3 s, names what the new level unlocks; the same line goes
  to Game chat. **Quest-started banner:** smaller and quieter, with the quest's name.
- **Skill tooltip:** exact XP, XP to the next level, a progress bar and the next unlock. **XP tracker** (optional
  window): per skill progress, XP per hour, actions left.
- **Gear tab:** paper-doll slots (head, back, neck, ammo, weapon, body, off-hand, legs, hands, feet, ring, pocket) and a
  stats readout. **Implants tab:** body outline with teal points, slots around it (solid teal installed, dashed
  empty), a segmented capacity meter, a charge bar, a detail card, "add to bar" and "remove" buttons.

## Dialogue and quests
- **Dialogue box** (bottom centre, over the chat): framed portrait, speaker name in their colour, two or three short
  sentences at 17 px, numbered options. Click, Space or a number continues.
- **Options:** passable skill checks show the skill and level in green brackets; failed ones stay grey with a lock.
- **Quest journal:** a row per quest with the status in words and colour (amber in progress, white done, grey not
  started), finished steps struck through, requirements with ticks.

## Panels
- **Bank:** up to nine tabs shown by their first item plus a `+` tab, a search field (filters every tab), placeholders,
  withdraw buttons 1, 5, 10, X, All and an "as note" toggle (active toggle amber), Deposit inventory and Deposit gear.
- **Shop:** stock count top left of each slot, price under it, sold-out faded, a one-line hint ("Left-click buys 1.
  Right-click for 5, 10 or X"); right-click offers Buy 1, 5, X, Value, Examine.
- **World map** (terminal style): a left column of filters (regions, rail lines, stations, banks, clinics, shops, quest
  starts, resource nodes) and a legend; a white square in an amber ring marks you; unexplored regions are grey but
  named, so the map doubles as a list of goals; hovering a region tooltips its levels, type, how to get there and its
  services; scroll or `+`/`-` zoom, drag pans.
- **Social:** friends list (status dot, place, time since last seen, Add and Message), trade in two steps (both accept
  the offer, both accept a read-only summary; any change resets both accepts), requests as small windows at the top with
  Accept and Ignore, low-priority notices slide in at the right and fade after 6 s.
- **Death screen:** a human headline, the few items you keep, the recovery cache with a countdown in minutes and
  ticks, one clear amber action and a secondary one, then a waypoint to the cache that disappears on arrival.
- **Sign-in:** the game's own window chrome, name field focused, a world status readout, a type-only title.
- **Loading:** a region painting, its name and how you arrive, a segmented amber bar with a percentage and a short
  in-voice tip; connection trouble is a small window at the top right with the attempt count, never a full-screen error.
- **Settings:** sections down the left (Display, Interface, Accessibility, Controls, Audio, Account), rows with a
  one-line description, sliders, toggles and segmented choices, changes preview live and save on Apply, Reset page
  restores the section's defaults. Interface scale 75 to 200% in 25% steps, separate text size, colour-blind mode (swaps
  level and hit colours, shapes and numbers stay), reduced motion (no XP floats, slides or shake), NPC chatter as
  subtitles, keys drawn as worn keycaps with Rebind.
