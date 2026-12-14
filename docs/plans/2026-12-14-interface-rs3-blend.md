# Interface: blending the concept book with the RS3 layout conventions

Status: **decisions made 2026-12-14; approved to build. Steps 1 to 5 built, and step 6 in part (the "+ N more options" hint; names were already coloured) (ribbon, put away and bring back, crosses, tips; padlock, `Ctrl+L`, title bars gone while locked; vitals bars and effect icons; minimap world map button and clock; window opacity and click-through chat); to be judged in play.** Adds to `2026-12-13-interface-restyle-and-windows.md`
(still the plan for the restyle, window system and settings). Sources: `docs/design/interface.md`, the concept book, and
the RS3 interface page (https://runescape.wiki/w/Interface; read second-hand in part, so check details when building).
Layout conventions are genre standard: we take them and none of the art, icons, wording or exact proportions.

## Decided
- **Ribbon:** a slim row of window icons at the bottom right edge, by the side group (inventory, skills and so on). Click
  an icon to open, bring forward or close that window; hover gives its name. Open windows show lit, hidden ones dim. The
  hidden flag is saved in the layout (opaque text, ADR 0011, no server change). Replaces the Esc-screen window list.
- **Vitals as bars on the ability bar:** health, adrenaline and implant charge. The orbs for those three go. **Run energy
  stays an orb on the minimap**, with the compass, the world map button and a clock.
- **Padlock** at the right-hand end of the ability bar's vitals strip (moved there from the ribbon 2026-12-14; built).
- **Slim headers**, hidden while the layout is locked (the window's name then shows only on hover). Lock is the padlock on the ability bar,
  also `Ctrl+L`.
- **Window opacity** slider and **click-through chat** (clicks pass through the Messages window to the world) in
  Settings > Display. Built: opacity fades the window faces, the ribbon, item slots and the chat well (not frames, text,
  icons or text fields), 25% to 100%; click-through is off by default and frees only the message lines (not the title bar, frame,
  box to type in or Send), only while the Messages window is alone in its frame; the lines are solid while chatting or editing the layout. Both are saved in `user://settings.cfg`.
- **Tooltips:** "+ N more options" hint on items and things with several right-click options, plus the teal "Use X -> Y".
- **Context menu:** names coloured by kind (NPC yellow, object teal, item orange). Unusable options stay as they are and the server explains the refusal in chat (no greying).
- **Minimap is square** (decided). **Clock** shows the real time. The ribbon always has an Options icon.
- **Not now:** the staged new-player UI (to `docs/backlog.md`; it needs a saved "unlocked windows" var and a diff review).

## Changes to the existing design
- "Windows cannot be hidden" in `interface.md` is replaced by the ribbon. Plan 12-13 had a title-bar close button plus an
  Esc list; the close button stays (hidden when locked), the list goes.
- Orbs section of `interface.md` and the orb rings built on 12-12/13 are replaced, except run.
- The bar's own window grows: a strip above the slots with health, adrenaline (across the 50% mark) and, while an
  implant is fitted, charge, left to right. Built so, rather than health and charge together on the left.

## Checked against RS3: also worth having
| RS3 has | Verdict |
|---|---|
| Logout / Options reachable at once | Ribbon's Options icon opens the Esc screen; Log out stays inside it. |
| Buff and debuff bar with hover text | Effects row becomes icons with timers and descriptions (step 3). |
| Clock on the minimap | Yes: real time (decided). |
| World map button | Button reserved now, greyed until the map exists (backlog). |
| Home teleport button | Not needed: no home teleport in our design. |
| Several action bars, bar switching keys | Backlog until we have more than 12 abilities. |
| Keybinds rebindable | Already in plan 12-13 step 4. |
| Help buttons on windows | Backlog (fits the staged UI later). |
| Layout sharing by username, 4 presets | Presets planned; sharing backlog. |
| Square or round minimap | Square (decided); no setting. |
| Prayer / summoning bars | Not ours; implant charge takes the slot. |

## Steps (each: UI smoke test, gallery state, a screenshot)
1. Ribbon, hide and restore, saved hidden flag.
2. Padlock, lock behaviour, slim headers hidden when locked.
3. Vitals bars on the ability bar, orbs removed (run stays), effect icons with timers.
4. Minimap: compass, world map button (greyed), clock.
5. Opacity slider, click-through chat.
6. Context-menu name colours, "+ N more options" tooltips. Greying unusable options dropped: the server refuses with a message instead.
7. Resume plan 12-13: ability bar slot size, hover brackets, window system, settings.

## Risks
The ribbon and bars take room at 1024 x 640 (wrap or scroll; check in the gallery). Opacity touches every panel face.
Click-through chat must still allow scrolling and selecting when chat is active.
