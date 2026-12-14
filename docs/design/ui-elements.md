# Interface element types and states

A checklist of **what kinds of interface elements the game needs and which states each can be in**, so a new panel
starts from the right parts. It says nothing about how they look: that is `ui_theme.gd` and `interface.md` (what exists)
and `docs/plans/2026-12-14-interface-rs3-blend.md` (the decided direction: an RS3-style layout, our own quiet worn-steel
look). The original concept books are gone and are not a reference for look, layout or wording.

Status: **Built** (in the game), **Planned** (in the RS3-blend or restyle plan), **Backlog** (`docs/backlog.md`, not decided).

## Windows and chrome
| Element | States | Status |
|---|---|---|
| Window frame and title bar | normal, editing (grips and handle), locked (single-window title bar hidden) | Built |
| Tab row (windows sharing a frame) | front, behind, hovered, labelled or icon-only | Built |
| Cross (put away) | normal, hovered, hidden while locked or editing | Built |
| Ribbon button | window in front, behind, put away, hovered; menu | Built |
| Padlock (end of the ability bar's vitals strip) | locked, unlocked, hovered | Built |
| Resize edges and corners, move handle | hidden, shown while editing | Built |
| Snap guide and size readout while dragging | none, snapping | Built |
| Layout slot button (edit bar) | empty, saved | Built |
| Layout presets (Default plus saved slots) | current, other | Planned |
| Window opacity, click-through chat | settings | Planned |

## Slots, items and menus
| Element | States | Status |
|---|---|---|
| Item slot | empty, filled, hovered, selected, drag source, drop target, use mode, placeholder (used up) | Built, except placeholder (Backlog, with bank placeholders) |
| Ability slot | ready, just used, queued, armed, cooldown, locked (level shown), not enough adrenaline, implant | Built |
| Right-click menu | caption, first option is the left-click default, names coloured by kind, unusable options in grey with the reason, Cancel | Built; kind colours and grey options Planned |
| Hover tip at the pointer | words in colours, optional second line, "+ N more options" | Built; the hint Planned |
| Item tooltip with comparison to worn gear | name, kind, stats, difference, requirement | Planned (needs item stats on the client) |
| Amount prompt | buttons 1, 5, 10, All, X and a typed amount | Built (make and bank panels) |
| Buttons | normal, hover, pressed, disabled, toggled | Built |
| Text field (inset) | normal, focused, with prompt | Built |
| Slider, toggle, segmented choice | normal, disabled | Planned (settings) |

## Heads-up display
| Element | States | Status |
|---|---|---|
| Minimap | compass, run orb, click to walk, scroll to zoom | Built: world map button (dim, holds its place) under the compass, local-time clock under the run orb |
| Vitals | health, adrenaline, implant charge as bars on the ability bar; run as an orb on the minimap | Built (2026-12-14); effect icons with timers above the bar |
| Ability bar | slots, adrenaline meter, wraps to fit | Built |
| Effects strip | helpful, harmful, implant, with time left | Built; icons with timers Planned |
| Enemy strip | name, level, health bar with number, effects | Built |
| Hits over heads | damage, critical, blocked, heal, bleed, miss | Built |
| Low life warning | off, red rim breathing | Built |
| XP drops | per skill, grouped by tick | Built |
| Banner | level gained, quest begun | Built |
| Notices | over the thing acted on, or stacked above the bar; fading | Built |
| Chat | input row, lines coloured by speaker kind, active or idle | Built; channel tabs and unread counts Backlog |
| Destination mark, hover highlight | shown, fading | Built |

## Panels
| Element | States | Status |
|---|---|---|
| Inventory, equipment (gear and implants), skills, character, abilities | normal, scrolling when small | Built |
| Quest journal and quest book | not started, under way, finished | Built |
| Dialogue | line, up to five options, locked options in grey | Built |
| Bank | normal; tabs, search, placeholders | Built; the rest Backlog |
| Shop | stock, price, sold out | Built; stock counts Backlog |
| Make window | recipe list, amount | Built |
| Departures board | here, visited, not visited yet | Built |
| Settings and options | pages, rows with a description, Apply and Reset page, live preview | Built (Display, Developer); the rest Planned (plan 12-13) |
| Esc screen | Resume, Edit interface, Help, Settings, Log out, Quit | Built |
| Login | name, remembered, error | Built |
| Death and recovery | what is kept, cache with time left, one clear action | Backlog (recovery works; the screen's presentation is not designed) |
| Loading and reconnect notices | progress, attempt count | Backlog |
| World map | filters, you-are-here, unexplored regions | Backlog |
| Friends, trade, crew | list, request, two-step confirm | Backlog (multiplayer, later milestones) |
| XP tracker | per skill progress | Backlog |

## Rules that apply to every element
Every clickable thing has a clear silhouette, hover feedback, a right-click menu and an examine text. Feedback appears
where the player acted and never waits on a delay. Amber is only for what is selected, hovered or being edited. Anything
that can be locked, greyed or not yet available says why. No element blocks play with a modal prompt where a small
window will do.
