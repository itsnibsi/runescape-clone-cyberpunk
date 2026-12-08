# Content pipeline Implementation Plan (M1 step 6)

Status: **done 2026-12-07** (starter text accepted; var values wait for their first writer)

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or
> superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax.

**Goal:** Items, NPCs, objects and vars are defined in TOML, checked by one tool, and given numeric IDs that never change.
Everything after this step (maps, menus, inventory, scripts) refers to content by stable string keys.

**Architecture:** `shared::content` parses and validates; the server, `content-check` and later the client all call the same
loader, so they cannot disagree. A committed lock file maps keys to numeric IDs. The server loads content at startup and
refuses to start if anything is wrong.

**Tech Stack:** `toml` 1.2.3 (new; checked on crates.io 2026-12-07), existing `serde` and `thiserror`.

**Spec:** CLAUDE.md §3 (data vs. script, vars, stable keys), §5.5 (item fields), §9 (layout); `m1-roadmap.md` step 6.

## Approaches
1. **Server and client read the TOML directly through `shared` (chosen).** No build step, easy hot reload, one validator.
2. `content-check` compiles a binary pack that both load. Faster to load and tidier to ship, but every edit needs a build
   step. Worth revisiting at packaging (step 16); the loader's output type would not change.
3. The server sends definitions to the client at login. The client could never be stale, but it costs protocol work now for
   a problem single-player does not have.

## Global Constraints
- Unknown fields, duplicate keys and broken references are errors, never ignored.
- All errors are reported in one run, each with its file and key.
- Loading is deterministic: ordered maps, files read in sorted path order.
- Numbers are integers (weight in grams, value in Scrip); no floats in definitions.
- An ID is never reused and never changes. Only an explicit command renames or retires a key.
- Only `content-check` writes the lock file. The server only reads it.
- Tests first; Conventional Commits; push after each green task and confirm CI on all three OSes.

## Review Focus
1. **A key renamed or deleted by hand:** the check fails and names the key. It must not hand out a new ID and orphan saves. (T2)
2. **Two branches each adding content,** then a merge giving two keys one ID: detected as an error. (T2)
3. **Lock file missing, truncated or unparsable:** an error, never silently regenerated. (T2)
4. **Typos** (`stakable = true`, `item.Scrap Steel`, a varbit naming a missing var): rejected with file and key. (T1)
5. **The same key in two files:** error naming both. (T1)
6. **Client-spawned server runs from `client/`:** it still finds `content/`; a wrong path gives a clear message. (T4)

## Design

**Files.** `content/data/**/*.toml`, in any folder arrangement (by region later). The table header carries the kind:
```toml
[item.scrap_steel]
name = "Scrap steel"
examine = "..."
value = 4
weight_g = 900
tradeable = true
actions = ["Drop"]
```
Keys are `kind.name` with `name` matching `[a-z][a-z0-9_]*`.

**Fields,** only what steps 7-10 will read. Later steps add optional fields.

| Kind | Fields (defaults in brackets) |
|---|---|
| `item` | name, examine, value [0], weight_g [0], stackable [false], tradeable [false], actions [] |
| `npc` | name, examine, combat_level [none], size [1], options [] |
| `object` | name, examine, width [1], length [1], blocks_walk [true], blocks_projectiles [false], options [] |
| `var` | type (`int` or `bool`), default [0/false], sync [false] |
| `varbit` | var (an `int` var), lsb, msb: no overlap within one var, bits 0-31 |

`Examine`, `Walk here` and `Cancel` are always added by the client and are not listed in data.

**IDs.** `content/ids.lock` (TOML), one table per kind, `key = id`, starting at 1, plus a `retired` list per kind.
`content-check` fails on a key with no ID, or an ID entry with no definition. `--write` only adds new keys.
`--rename <old> <new>` keeps the ID; `--retire <key>` parks it for good.

**Server.** `--content <dir>` (default `content`). It loads and validates before listening and logs the counts. Nothing in
the world uses the definitions until step 7. The client passes the path to its child server.

## Tasks

### Task 1: Definitions and validation
**Files:** `Cargo.toml`, `shared/Cargo.toml`, `shared/src/content/{mod,defs,load}.rs`, `shared/src/lib.rs`.
**Produces:** `Content::load(dir) -> Result<Content, Vec<ContentError>>`; `varbit` get and set helpers.
- [ ] Failing tests: each kind parses with its defaults; Review Focus 4 and 5; several errors reported together; empty and
  missing directory; varbit get/set at bits 0 and 31 and full width, without touching neighbours; out-of-range set refused.
- [ ] Implement, then `cargo test --workspace`, fmt, clippy. Commit `feat(shared): content definitions and validation`.

### Task 2: ID lock file
**Files:** `shared/src/content/ids.rs`.
- [ ] Failing tests: new keys get the next ID; adding a key leaves existing IDs alone; retired IDs are never handed out;
  rename keeps the ID; Review Focus 1-3; writing is byte-for-byte stable.
- [ ] Implement. Commit `feat(shared): stable content ids`.

### Task 3: `content-check`, starter content and CI
**Files:** `tools/content-check/src/main.rs`, `content/data/*.toml`, `content/ids.lock`, `.github/workflows/ci.yml`,
`.gitattributes` (lock file line endings).
- [ ] Failing tests: exit 0 on good content, 1 with readable errors, 2 on bad arguments; `--write`, `--rename`, `--retire`;
  the committed content passes.
- [ ] Implement, add the starter set below, add `cargo run -p content-check` to CI. Commit `feat(tools): content-check`.

### Task 4: Server loads content
**Files:** `server/src/{cli,main,net}.rs`, `client-ext/src/session/launcher.rs`, `client-ext/src/game_connection.rs`,
`client/scripts/world_view.gd` and the smoke scripts.
- [ ] Failing tests: `--content` parsing; bad or missing content stops startup with the errors on stderr; the client-spawned
  server starts with the passed path (e2e and the Godot smoke tests).
- [ ] Implement. Commit `feat(server): load content at startup`.

### Task 5: Docs
`docs/design/content.md` (format, adding content, renaming and retiring), ADR 0007 (loader and lock file),
`docs/tech/versions.md`, CLAUDE.md §12/§13, roadmap. Commit `docs: content pipeline`.

## Starter content (draft text, yours to change)
| Key | Name | Examine |
|---|---|---|
| `item.scrap_steel` | Scrap steel | Bent, pitted, and still worth more than most things round here. |
| `item.raw_canal_fish` | Raw canal fish | The right number of eyes. Round here that's worth mentioning. |
| `item.scrip` | Scrip | Soft from other people's pockets. |
| `npc.dockhand_mara` | Mara | Counting something, and not pleased with the total. |
| `object.slag_heap` | Slag heap | Everything the junction gave up on, in one pile. |
| `object.chain_fence` | Chain-link fence | Keeps out anyone who can't find the hole. |

## Out of scope
Drop tables, shops, recipes, abilities, equipment stats, implants, regions and music zones (each arrives with its system);
item icons; storing or syncing var values; `.d.luau` generation (step 11); hot reload; the client reading content (step 8);
a client/server content version check (step 8, when the client first reads it).

## Open questions
1. **Starter text and names:** is this the tone you want?
2. **Var values:** this step only declares vars. Saving and syncing them waits for the first thing that writes one
   (`::var` or scripting). OK?

## Outcome
- Done, with these differences: `load_defs` reads definitions alone and `Content::load` adds the verified lock; the lock also
  records a version and a `next` counter per kind; `--write` refuses while a locked key is missing; `--init` was added to
  create the lock; the client checks the content folder before starting its server; `.gitattributes` needed no change.
- Reviewed by the author only (no separate reviewer).
- Left for later: key lookup in `Defs::contains` is a linear scan (fine at this size); a `.TOML` file (capitals) is ignored
  silently; reusing a renamed key's old name for a new thing in the same edit cannot be told apart from editing it, so rename
  first, then add.
