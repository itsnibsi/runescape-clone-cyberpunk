# 0007 Content loading and numeric ids

Status: accepted (2026-12-07)

## Decisions
- **TOML is read directly at startup** through `shared::content`, by the server and `content-check` now and the client later.
  No build step and one validator. A compiled pack can be added at packaging time without changing the loaded types.
- **Ids are assigned only by `content-check`** and committed. The server only reads the lock, so a running game can never
  invent an id that differs between machines.
- **The lock is self-checking:** a version, a `next` counter per kind, and live plus retired ids forming exactly `1..next`.
  An empty, truncated or badly merged file is an error rather than something to regenerate.
- **Renaming and retiring are explicit commands**, and assigning ids refuses while any locked key is missing.
- **Integers only** in definitions (weight in grams), so game logic built on them stays deterministic.
- The client checks that the content folder exists before starting its child server, so a wrong path is reported by name.
