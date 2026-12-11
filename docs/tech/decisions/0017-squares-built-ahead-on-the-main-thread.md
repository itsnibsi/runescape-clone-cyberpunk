# 0017: Map squares are built ahead on the main thread

**Decided 2026-12-09.** The client prepares the squares two out from the player's before they are needed, a few
milliseconds' work each frame (`map_view.gd`: ground, water, then objects eight at a time), and puts a square in the
tree when the player is one away.

**Not worker threads.** Building squares in `WorkerThreadPool` tasks created meshes, materials and node instances off
the main thread. In the headless (dummy) renderer, which CI and the smoke tests use, this corrupted resources, leaked
about a thousand objects and eventually hung the game. A real renderer may cope, but a path that cannot be tested
headless is not worth it.

**Cost.** Headless, running east across square edges: worst frame 26 ms in the map view. A single step can still be
long (the ground mesh and shore mask are one step each); if frames drop on real hardware, merge ground tiles into
larger quads or move the pure number work (vertex arrays, shore mask) to Rust.

**2026-12-11.** Walking from the junction to Pleasant Acres still hitched: a hilly square's ground was one 60 ms step.
Sharing one vertex a corner brought the worst headless frame in the map view from 65 ms to 16 ms.
