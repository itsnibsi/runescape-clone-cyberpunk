# Interface: restyle, then the window system and settings

Status: **approved 2026-12-13; key rebinding (Controls page, ADR 0018) built 2026-12-14; window system built 2026-12-14 (title-bar drag and edge resize while unlocked, snap guides and readout, three layout slots; the Interface scale slider is a disabled placeholder); hover brackets (screen-space, amber, thin) and 48 px ability slots built 2026-12-14; the concept book it compares to was removed 2026-12-14, so "the book" below is history. Step 1 (restyle A) built and the frame judged right by the user; step 2 part built (menu caption, orb rings); ability bar, larger slots and hover brackets remain.** Compared by eye: the 15 pages of
`docs/concept/ui-look-and-feel.pdf` against 1600 x 900 screenshots of the current client (HUD, right-click menu, Edit
interface, Settings, bank, skills; `target/concept/now-*.png`, see `docs/tech/commands.md`). The book is direction, not
specification: where it is worse for play, we do better (marked **Better than the book**).

## Settled
- Windows get a title bar. Lock hides the buttons. **Better than the book:** the bar is 20 px, not 28, and in a tabbed
  frame it *is* the tab row (a tab's label is the window's title), so the inventory group does not grow a second row.
- Hover brackets on interactables: yes. Drawn as screen-space corners round the hovered thing's projected bounds, not a
  3D outline, so it costs nothing per frame beyond one projection.
- Interface scale goes first among the settings.

## Restyle: what the screenshots show
1. **Frame weight.** Ours is a heavy 6 px bezel whose nicks read tan-gold; the book's is a thin dark 2 px border with a
   light top edge. Ours looks louder than the "quiet" the rules ask for. Thin it, cool the nick colour, keep the screws.
2. **Title bar and counts** (`INVENTORY 13/28`, region name on the minimap frame, `TOTAL 214` on Skills). Missing.
3. **Screen insets.** Chat, search and amount fields are flat black boxes; the book's inset has a 1 px edge and amber text.
4. **Right-click menu.** Ours is plain white text with no header. Add the "CHOOSE OPTION" header, item and NPC names in
   their name colours (yellow NPC, teal object, orange item), unusable options kept in grey with the requirement.
   Not yet confirmed: whether `context_menu.gd` can list unusable options at all (dialogue can). Check first.
5. **Orbs.** Ours are three unlabelled discs ("100", "100", "0"): you cannot tell run from adrenaline without hovering.
   The book gives each a ring and a label. **Better than the book:** keep our compact column on the minimap's edge, add a
   ring in the stat's colour and a one-letter label; do not widen the minimap panel to fit four labelled rows.
6. **Ability bar.** Our slots are small, icons are tiny and costs sit at 9 px. The book's 48 px slots and a labelled
   adrenaline meter above read far better. Enlarge the slots (the bar is already resizable and wraps).
7. **Component states.** Add Selected (amber edge), Drop target (dashed) and Use mode (white edge, teal target outline).
8. **Skills.** The book's rows with names are wider and taller than our icon tiles. **Better than the book:** keep our
   tiles (28-slot-sized, fits the side group), add total and combat level to the title bar, keep the tooltip.
9. **Item tooltip with the difference from worn gear.** Needs item stat data on the client: its own small step, after the
   restyle. The book's 300 ms delay is dropped (your no-delay rule).
10. **Mouse-over text top-left (book).** Not adopted: ours appears at the pointer, where you are looking. Add only the
    "/ N more options" and the teal "Use X -> Y" wording to it.
11. **Scanlines.** Not adopted (ban stands). Drop the scanline slider from the settings page.
12. **Not now (backlog):** bank tabs and search, bank placeholders, shop stock counts, world map, trade, friends, chat
    channels and unread pills, XP tracker, death screen, loading screens, sign-in with accounts.

## Window system
Today: handles above windows, a Reset/Done bar, snapping within 10 px. Book: drag by the title bar, amber snap guide with a
label, resize readout and amber corner grips, drop-target glow when merging, Lock, three saved layouts.
- Drag moves by the title bar, in play as well as in edit mode only if not locked. **Open question:** the book has no
  separate edit mode. Recommendation: drop it; Esc screen keeps "Edit interface" only as a shortcut that shows grips.
- Hide and restore: a close button on the title bar (hidden when locked) and a window list in the Esc screen. Layout
  stores the hidden flag (today a saved layout with hidden windows shows them all).
- Lock (`Ctrl+L`, padlock in the minimap title bar, one-line notice). Layouts: Default plus three named slots, inside the
  same opaque layout text, so no server change (ADR 0011).

## Settings
Shape from the book: sections down the left, rows with a one-line description, Apply and Reset page, live preview.
Pages: Display (scale, text size, window mode, vsync, frame cap), Accessibility (colour-blind, reduced motion, reduced
flicker), Controls (rebind), Developer (kept as is), later Audio. Interface scale: 75 to 200%, applied to the UI canvas,
with names and speech over heads following it. Needs a short technical check of how the 3D viewport and `Label3D` text
behave under Godot's content scale; the result goes in an ADR. Rebinding first needs one input map, as keys are
hard-coded in `world_view.gd`.

## Order (each: UI smoke test, gallery state, a screenshot; the book is a catalogue of elements, not a page to match)
1. Restyle A: frame, title bar and tab row, insets, states (items 1, 2, 3, 7).
2. Restyle B: right-click menu, orbs, ability bar, hover brackets and wording (4, 5, 6, 10).
3. Window system: title-bar drag, hide and restore, lock, snap guides and readouts, layouts.
4. Settings: page frame with Apply and Reset, interface scale and text size, reduced motion and flicker, colour-blind,
   key rebinding.
5. Item tooltip comparison (9), when item stats reach the client.

## Risks
Scale touches every fixed pixel size (found by the gallery at 1280 x 720 and 1024 x 640). A thinner frame changes every
panel's inner size, so run step 1 against the gallery before anything else. Textures are regenerated by
`make_ui_textures.gd` and committed.
