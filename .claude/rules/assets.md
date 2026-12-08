---
paths:
  - "client/assets/**"
  - "client/models/**"
  - "client/areas/**"
---
# Art and areas

Read `docs/design/assets.md` first (areas and pieces: `docs/design/maps.md`).

- Every third-party file is logged in `client/assets/third_party/THIRD_PARTY.md` (source, author, licence, changes).
  CC0 or permissive only; no RuneScape assets.
- No neon overload: concrete, rust, moss, faded paint, sodium-orange light. Saturated neon is an accent.
- Placeholders must look like what they are, not grey cubes. Interactable things stand out from scenery.
- A new area gets a short design doc in `docs/world/` (purpose, level range, skills, landmarks, NPCs, tone) before it is
  built, by hand. No procedural world generation.
