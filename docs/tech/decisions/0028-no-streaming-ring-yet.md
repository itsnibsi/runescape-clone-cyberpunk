# 0028: No streaming ring yet; sliced building on the main thread stays

**Decided 2026-12-15**, on the numbers of `studio godot route` after `docs/plans/2026-12-15-client-performance.md`.

Building squares in slices on the main thread (ADR 0017), with props batched and merged, now keeps idle and walking frames
inside 16.67 ms at Junction, Cokeworks, the Highway and Pleasant Acres on a GTX 1070 at 1080p (idle p99 7 to 13 ms, walking
max 17 to 32 ms, worst build step 3.5 ms for ground, 5 ms for water, 0.3 ms for a prop). A 3x3 ring of prebuilt scenes loaded with
`load_threaded_request` is not needed for the city yet, and it still has the headless-corruption risk of ADR 0017.

**What would change this.** A city square built on a real map that, walking, goes over 16.67 ms at p99 or has a build step over
8 ms after batching, or squares so large that the 5x5 preload does not finish before the player crosses one. Then, in order: smaller
steps and more batching (cheap), baking a square's ground and water to a resource in `map_export`, then threaded loading of baked
scenes tested on a real renderer.

**Left open:** arrival by teleport or login is still one 60 to 120 ms frame (the square you land on is built at once, about 70 to 100 ms of building; models are warmed in idle frames, so first-use loads no longer land there); walking into a new square can still spike on `attach` (up to 18 ms the first time).
