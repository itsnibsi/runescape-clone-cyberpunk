# Ground item labels, minimap dots and the hover tooltip

Approved by the user. Client only: no protocol, server or content changes.

## Goal
Make it obvious what lies on the ground and what a click will do.

## Approach
- **Hover tooltip** (`ui/hover_tip.gd`) beside the pointer, replacing the top-left line. Shown for a world option, "use
  on", and a carried item (replacing Godot's delayed name tooltip); hidden over plain ground except while using an item,
  and under the menu, the `Esc` screen, interface editing, a camera drag or a pointer outside the game.
- **Colours** come from one place (`Interaction.parts`), shared with the right-click menu: verbs plain, people amber,
  objects teal, items orange, the arrow and levels dim.
- **Ground labels** (`ground_items.gd`): one column per tile, newest on top. Unstackables of a kind merge into `×N`;
  stacks show `(N)`, shortened as in the inventory. At most 6 lines, the last then saying how many more.
- **Minimap:** a red dot per tile with items, under the people.

## Tests
`world_smoke.gd`: tooltip text, colours, placement and hiding; label lines including merging and the cap; red dots.
A windowed screenshot for the look.

## Later
Other client-side predictions (backlog).
