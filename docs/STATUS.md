# Status

Keep this under 60 lines. Overwrite "Last session" each session (`/handoff`); history lives in git.

## Now
- **Combat is Old School RuneScape's** (`design/combat.md`, ADR 0041/0042): weapon, armour, style and food. Abilities, adrenaline, parry, dodge and implant charge are deleted, on your word; implants themselves are deleted too — the Grip Brace is hands gear and netrunning is a weapon leg (the signal jack), with the triangle live between legged fighters.
- **You finished the whole playtest on 2026-12-25** with nothing sent back, so everything built until then is signed off and its plans are in git.
- **Decisions 2026-12-25** (`decision-log.md`): all merged to `main`; sequence is close the editor/UI plans, then implant replacement (design), then the Tower Clinic; online stage 5 after. Trailers and placeholder names wait.
- **The engine is small and the game is data and scripts** (ADR 0032): combat, gathering, making, bank, shops, equipment, death and departures are TOML and Luau. Parked: a generic
  container message (`backlog.md`).
- **Editors in the running game:** the map (`F4`), data (`F6`), windows (`F7`): `design/map-editor.md`, `data-editor.md`, `ui-editor.md`. Plan still open: `2026-12-21-editor-suite.md` (piece 5 polish);
  `2026-12-15-client-performance.md` (parked). The UI editor and UI-from-data plans are closed (git history): the make window is from data, and dialogue, departures, options, help, login, the `Esc` screen, ribbon and tracker stay hand-written by decision (`design/ui-format.md`).
- **The Dead Tower** (`world/tower/pitch.md`): the town, floor 1 and the boss for five in the lift shaft stand; things "appear when" (`design/maps.md`).
- **Click to walk** is the one set of controls (ADR 0040), running is free.
- **Towards a large MMO** (`plans/2026-12-24-online.md`, ADR 0036): stages 1 to 4 of 6 are built: joining over TLS, whispers, parties, trade, the Exchange, running a realm (ADR 0038), group
  play (ADR 0039). Stage 5 in progress (`plans/2026-12-25-online-stage-5.md`): steps 1-6 done (skeleton) - regions config, gate+region channel, save routing through gate, border handover/retarget, cross-region whisper relay + social command broadcast, realm runner + `bench_realm` + `--realm` CLI. Gate now owns realm-global party (invite/accept/decline/leave/kick/list/chat) with region party-sync for local loot credit; handover resyncs party mirrors. `--realm` accepts online/TLS/access/db-lock wiring, and takeover/linger/queue parity is on the gate path (a reconnect resumes the lingering character in place; a full realm queues). The 3000-bot release bar is met at real town centres per region (p99 36-45 ms, spread load model); regions run as `region` child processes (loopback + per-start token, ADR 0043) and a dead region is respawned (gate redials). Gate routes login by saved position; a socketed 3000-bot spread run through the gate into separate processes welcomed all 3000 (1000/region, 0 dropped over 20s, release) though per-region ticks were over budget on that real-IO path.
- **Skills:** the gathering and making skills, Excavation with its collectors, and Bounty Hunting (`design/skills.md`).
- **Neon rework, 2026-12-22**: new models for the whole world, every town rebuilt and
  peopled, new light, rain and traffic. Unfinished: `design/art-wishlist.md`.
- **Quality passes, 2026-12-23 and 24**: each region's own light and weather, sound,
  the countryside, Footing and floor 1, people with things to do, wildlife. The City's gate
  square, service streets, welded east door and impound yard are in. The countryside's people work, and the login and arrival stutter is mended. All four sides of the ring stand, peopled, with crossings. Tools show in the hand and every water spot has its own look. The Cokeworks has its battery,
  canteen and coal heap (Back Row's washing too).

## Open branches
- **`main` = `feat/new-skills` = 42ce0544** (merged and pushed 2026-12-25). Of 59 local branches, 56 are merged into `main`; merged-branch worktrees removed. Only unmerged: `art/tower-grey`, `art/cutting-torch`, `art/server-stack` (grey drafts, kept apart on purpose, each in its own worktree).
- Dependabot PR #6 is open but CONFLICTING against the new `main` (CI was green on its old base); regenerate it before merging. PR #5 is merged.

## Last session
2026-12-26: stage 5 continued - socketed gate load spread. Gate now routes login to the region owning the saved position (returning players come back where they were). `bench_realm --socketed --processes` pre-seeds bot saves spread across regions. Release run (3000 bots, 20s, separate `region` processes): 3000 connected, 3000 welcomed, 0 failed, 0 disconnected, 1000/region. Per-region ticks were over the 50 ms budget on that real-IO path (separate processes + gate forwarding), unlike the in-process load-model measurement which meets the bar. Never tried: real people, a slow line, a week untended.

## Content volume (`cargo run -q -p content-check` prints it)
113 items, 258 NPCs, 969 objects, 52 recipes, 4 quests, 9 shops, 160 map squares.

## Waiting for you
- **Stage 5 continues** (`plans/2026-12-25-online-stage-5.md`, in progress): steps 1-6 landed, `--realm` runs gate + `region` child processes (online/TLS/access/db-lock, restart supervision). Per-region 3000-bot p99 bar is **met** (spread load model, see `performance.md`). Socketed 3000 through the gate into separate processes now spreads across regions (login routed by saved position) and all 3000 stayed connected; per-region ticks exceeded 50 ms on that real-IO path (gate+IPC overhead). Remaining: bring the real-IO socketed path under budget, and a real-network/untended run.
**Watch the trailers** (`world/trailer.md`): deferred by you on 2026-12-25 ("decide later"). Note *One night's work* and the collage show the deleted parry/ability combat; a reshoot is needed either way.
**Read the choices** made for you (`decision-log.md`, 2026-12-24 and 25), including the 2026-12-25 housekeeping entries.
Open questions deferred: region and faction names stay placeholders (Concord, the Constant Clerk, the Superintendent, …); the Dead Tower draft is approved as drafted, Clinic next after implants.
