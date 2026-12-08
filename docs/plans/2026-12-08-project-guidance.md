# Project guidance: smaller brief, rules that load when needed

Status: **built**; waiting for the new-session check under "Done when". `shared/src/protocol*` was left out of `protocol.md`'s
paths: it matches no file.

## Goal
`CLAUDE.md` is about 41,000 characters (roughly 10,000 tokens) and is carried in every request. Cut it to under 10,000
characters without losing a rule, and make the detail arrive when the work needs it. Superpowers is turned off; this
replaces its process with a lighter one.

## How guidance loads (checked against code.claude.com/docs/en/memory, 2026-12-08)
- `CLAUDE.md`: every session. `@` imports load with it, so they save nothing; use plain paths.
- `.claude/rules/<topic>.md` with a `paths:` list of globs in its frontmatter: loads when a matching file is read,
  written or edited. Without `paths` it loads every session, so every rule here has them.

## 1. Move the detail out (move the text, don't rewrite it)
| From `CLAUDE.md` | To |
|---|---|
| §2 world representation, networking; §3, §4 detail | `docs/design/maps.md`, `scripting.md`, `persistence.md`, `docs/tech/protocol.md` |
| §5 gameplay spec | `docs/design/`: `combat.md` (new), `skills.md`, `items.md`, `economy.md`, `interaction.md` |
| §6 world and tone | `docs/world/world.md` (new) |
| §7 interface, §8 art and audio | `docs/design/interface.md`, `docs/design/assets.md` (new) |
| §10 milestone notes | `docs/plans/m1-roadmap.md` |
| §12 system map, §13 commands | `docs/tech/system-map.md`, `docs/tech/commands.md` (new) |
| §9 layout, "First session" | delete (the tree shows it; the session is past) |

Where a doc already says it, merge; where they disagree, the doc and the code describe what exists and the spec what is
intended. Keep both, labelled, and list real contradictions for the user. Update the `CLAUDE.md §N` references
(`grep -rn "CLAUDE.md"`).

## 2. What stays in `CLAUDE.md`
Title and naming rule; what we are building; pillars; hard rules; the architecture rules that must never be broken
(authoritative server, ticks, seeded RNG, content keys, verify versions); the unchecked M1 items, one line each; how to
work (below); the four commands used most; open questions; and this index:

| Working on | Read first |
|---|---|
| Quest, dialogue, examine text, a new area | `docs/world/world.md` |
| A new system or skill | its `docs/design/` file and `docs/tech/system-map.md` |
| Running, testing, screenshots | `docs/tech/commands.md` |
| Why something is the way it is | `docs/tech/decisions/` |

## 3. Path rules (each under 25 lines: the must-knows and which doc to read)
| File | Paths | Carries |
|---|---|---|
| `ui.md` | `client/scripts/**`, `client/ui/**` | spacing and type scale, steel look, thin GDScript, UI checks |
| `server.md` | `server/**`, `shared/**` | tests first, determinism, tick order, validate every intent |
| `saves.md` | `server/src/persist/**`, `server/migrations/**` | old saves migrate, item moves transactional, audit log |
| `protocol.md` | `shared/src/protocol*`, `shared/src/protocol/**` | bump the version, update `protocol.md` |
| `content.md` | `content/**`, `tools/content-check/**` | stable keys, id lock, `content-check`, writing voice |
| `assets.md` | `client/assets/**`, `client/models/**`, `client/areas/**` | licence log, no neon overload, area doc first |

## 4. How to work (replaces §11's process)
| Change | Process | Checking |
|---|---|---|
| Small (tweak, clear fix) | just do it | it builds and the nearest test passes |
| Feature | plan of about 40 lines, no code in it; user approves | tests first for game logic |
| Risky (saves, items, economy, protocol) | same | tests, plus one review of the diff |

Keep: small commits, docs updated with the change, ask on lore and feel, verify before claiming.
No subagents unless the user asks. Don't read `docs/plans/done/` unless asked.

## 5. Support
- `tools/check.ps1`: fmt, clippy, tests, `content-check`; prints one line per step, and output only for a failure.
- Move finished plans to `docs/plans/done/`; `m1-roadmap.md` and open plans stay.

## Done when
- `CLAUDE.md` is under 10,000 characters, and each removed section can be found in its new place.
- Every path in the index and the rules exists, and every rule's globs match at least one file.
- `tools/check.ps1` passes. One commit for the docs and rules, one for the script.
- The user starts a new session: `/context all` shows the smaller brief and no path rules until files are touched.

## After this, its own short plan: UI gallery
One runnable scene (F6) listing panels and awkward states (full bank, level 99, long names, sold out, long choices),
using the real panel scripts and real content, with an "all at once" view and a headless check that it loads.
