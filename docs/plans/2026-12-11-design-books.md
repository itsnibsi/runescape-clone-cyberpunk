# Using the two design books

Status: **approved 2026-12-11; the books themselves were removed from the repo on 2026-12-14 (kept only as a list of interface element types, `docs/design/ui-elements.md`)**, with every recommendation below. Item 1 (theme) is built. Sources: `docs/concept/ui-look-and-feel.pdf` (14 screens) and
`docs/concept/concept-art-book.pdf` (13 plates). They are direction, not specification.

## Recommended: look now, systems when their step comes
1. **Theme** (small): the style tile's colour tokens and window anatomy into `ui_theme.gd`; fonts Barlow Condensed,
   Inter and IBM Plex Mono, after checking licences and recording them in `assets/THIRD_PARTY.md`.
2. **Combat reading** (after abilities are tried): target box, hitsplats by kind, ability button states, buff strip,
   low-life warning (screen 05).
3. **Implants** (M1 step 14): screen 06 is the starting spec: body-map tab, capacity by Constitution, charge orb, and
   one arm implant (accuracy passive, a damage-reducing active).
4. **Small feedback:** level-up banner naming the unlock, skill tooltip with next unlock, quest-started banner,
   mouse-over action text, locked dialogue options shown in grey.
5. **Death screen** (screen 14): its presentation only; the rules stay as built.
6. **Art** (with the area and character work): the junction at dusk with the signal tower seen from everywhere, one
   signature prop per named person, per-region palettes, the eight-step material ladder.

## Interface rules (decided 2026-12-11)
`.claude/rules/ui.md` says no scanlines and Godot's built-in font; the book wants scanlines and three fonts.
Colours and fonts are taken, scanlines are not, and the rule is updated.

## Backlog, not Milestone 1
World map, friends, trading, chat tabs, settings and accessibility, bank tabs and search, saved layouts, XP tracker,
loading screens, sign-in with accounts.

## Where the books disagree with the game (decided 2026-12-11: as recommended)
| Topic | Books | Game now | Recommended |
|---|---|---|---|
| Death | keep 3 best items, 120 scrip fee, about 14 min | keep worn gear, cache 10 min | keep ours |
| Town and region | Brakeman's Cross, Cinder Valley, Pell's Yard | "the junction", Rust Belt | adopt theirs |
| Cast | Tam Rourke, Agnes Vell, Dr. Lask, Hettie Pell, Corwin Hale | Mara, Ostrik, Bel, Odile, medic | keep ours; add Lask as the medic and implant fitter |
| Other regions | Furrows, Verge, Saltreach, Halcyon, Scour, Graymark, Underline, Exclusion | working names | note as candidates, decide per region |
| History | 61 years after "the Brick" | "decades after collapses" | decide with the quest writing |
| "Brace" | the implant's active ability | already a Defence ability | rename the implant's |

The geography needs no change: their regions line up with ours (Furrows = Grainlands, Verge = Greenway,
Saltreach = Shallows, Halcyon = City, Scour = Flats, Graymark = Stack, Underline = Deep Line, Exclusion = Cordon).

## Order and checks
Theme first, so the implant window is built in the new look. Each item is a feature or small change under "How to
work": UI smoke test and a screenshot beside the book's screen.
