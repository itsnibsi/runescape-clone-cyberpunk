# 0035: One material set for every new model

2026-12-22. Status: accepted.

## Context
The older models each carried their own materials. A street of forty of them cost thousands of draw calls, looked like forty
hands had made it, and none of it got wet.

## Decision
Every model of the neon kit uses the same five materials (`nk_main`, `nk_window`, `nk_sign`, `nk_holo`, `nk_glow`). What a
part is made of, its colour and its light live in the vertices, and one shader draws bricks, corrugation, rust, streaks and
rain from the position in the model. Models come from Python scripts over shared pieces (`tools/blender/neon/nk.py`), and an
import script swaps the materials in by name. Rain, wetness and power are project-wide shader globals.

## Consequences
- A new prop costs no new material and no texture; a change to rust or rain changes the whole world.
- Vertex colours are stored as square roots, so that dark tones keep their steps, and are squared in every shader that reads
  them. A shader that forgets shows pale models (it happened to the wheat).
- One look for everything: a model that must look unlike the rest needs a new surface in the shader, not a texture.
- The shader is heavier than a plain material. At the Cross at 1600 x 900 on a GTX 1070 the GPU takes 8 to 10 ms.

## Rejected
- Third-party packs: free ones do not match each other, and few are cyberpunk without being synthwave.
- Baked textures per model: larger, slower to change, and no rain.
