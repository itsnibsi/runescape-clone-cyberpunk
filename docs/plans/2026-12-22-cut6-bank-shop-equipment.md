---
status: playtest
milestone: m4
depends: [2026-12-21-cut5-work-to-luau.md]
updated: 2026-12-22
---
# Cut 6: bank, shops and equipment on containers and scripts

Status: all steps done 2026-12-22, waiting for your play check (`docs/playtest.md`). Approved with the recommended choices. Items and economy, so risky: tests first, one review of the diff. Cut 6
of `2026-12-21-rework.md`, ADR 0032 sections 4 to 6. No save compatibility needed.

## Goal
The engine knows **containers**, the audited move between them, and a window showing one. It no longer knows the words
bank or shop: which option opens what, what a shop charges and what it refuses are Luau. Test: a new shop, bank booth
and wearable are TOML only. Nothing changes in play, and the client and protocol stay as they are until cut 8.

## Where the line goes
- **Engine:** moving, equipping into a named slot, "as many as fit", all or nothing, audit and save. Deposit, withdraw
  and unequip are these moves, so they stay Rust, made generic. A script per click would add nothing.
- **Container config** (`containers.toml`): closes up gaps (bank), which slot piles up (ammo).
- **Script:** `Bank` and `Trade` (today option names written into `interaction.rs`), prices, the currency, what a shop
  will not buy, buy-back prices.
- **Data** (`shops.toml`): stock, and how fast a shelf restocks and clears (today constants in `shared::shop`).

## Steps (one commit each, `studio check --changed` per commit)
1. **Goldens first.** Seeded bank, shop, buy-back and equip stories recorded as containers, money, messages, audit
   lines and ticks, restock and clearing included. Pass before and after every later step.
2. **The container move.** One engine operation; bank and equipment messages run on it. Tests: each move, too little
   room, and a random-moves test that no item appears or vanishes. `items.md`.
3. **Shelves as containers.** A shop's shelf (shared) and a buy-back counter (per player) are containers; restock and
   clear read the shop's data. Tests: shop goldens.
4. **Verbs and events.** `open_bank`, `open_shop`, `buy:<shop|*>` and `sell:<shop|*>` events, and `exchange` able to
   take from and give to a shelf in one piece. Tests: each verb, a refusal changes nothing, a script error changes
   nothing. `scripting.md`.
5. **Shops and banks to Luau.** `shops/trade.luau`, `objects/bank.luau`; delete `world/bank.rs`, `world/shop.rs`, the
   option names in `interaction.rs`. Goldens unchanged.
6. **Acceptance.** A shop, a bank booth and a wearable from TOML alone (a test, as in cuts 4 and 5); `studio check`,
   scenarios, Godot smokes; your play check.

## Decisions for you (recommendation first)
- **Prices shown by the client.** (a) Keep its own copy of the price rule, with a test that it agrees with the script,
  as cut 4 did for max hit. (b) Send prices with the shelf now: a protocol and panel change, redone at cut 8.
  Under (a), changing the rule in the script alone shows wrong prices until the copy follows.
- **Restock and clearing.** (a) Numbers in `shops.toml`, the engine does the ticking. (b) Scripts on a new world timer:
  more freedom (stock that varies by time or event), but a new primitive that nothing needs yet.
- **Gear bonuses** (accuracy, damage, armour sums). (a) Leave to cut 7, which moves abilities and implants; they feed
  the same numbers. (b) Do them here: one more step, and the combat goldens are in play.

## Risks
- Item or money duplication: step 1 goldens, the random-moves test, `conservation_tests.rs`, one review of the diff.
- Combat and gathering are still not play-checked. A feel problem found there is fixed first.

## Out of scope (to `backlog.md`)
New shops or items as content, bank tabs or search, generic container messages and data windows (cut 8), ground items
and the recovery cache's own rules (cut 7).

## Log
- 2026-12-22: approved (client keeps its own price copy; restock numbers in shops.toml; gear bonuses wait for cut 7). Step 1 done: `world/trade_golden_tests.rs`, five stories fingerprinted from the Rust rules.
- 2026-12-22: step 2 done: `shared::inventory::transfer` is the one move behind deposit and withdraw; `containers.toml` says the bank closes its gaps and which worn slot piles.
- 2026-12-22: steps 3 to 6 built on `feat/cut6`, trade goldens unchanged. Differences from the text above: shelves are
  `world/shelf.rs`, buy-back still reads what is held for the player; instead of `exchange` reaching a shelf there is one
  verb, `trade(price, currency)`, in `buy:`/`sell:` handlers; `bank.rs` became `stored.rs`. Left: your play check.

