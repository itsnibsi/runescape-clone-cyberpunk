# 0030. Districts are data, and systems are named for what they do

2026-12-21. Concerns the client's district code and its generators.

## Context
The City was first built with `city_district.gd`, `city_life.gd` and `axis_life.gd`: traffic, signals, monorail, sky
lanes, rain, steam and ambient sound under one place's name, with its model names, folders and vehicle sizes written
into the code. The market, the Line or a later region could not have used any of it. The same habit had put a test
in `server/tests/city.rs`. Systems should be named for what they do, and a place should be data.

## Decision
- `client/scripts/district/` holds one script per function: `district.gd` (draws any district from a data file,
  loading and freeing it by distance), `life.gd` (starts the parts the data asks for, one a frame), `traffic.gd`,
  `rail.gd`, `sky_lanes.gd`, `particles.gd`, `ambient_sound.gd`, `paths.gd`. None names a place, model or folder;
  vehicle lengths come from the model, the folders and the preload list from the data.
- A district's data format is in `docs/design/maps.md` > District data. A place is a data file plus its models.
- Content data (`content/data/objects/<region>.toml`) stays one file a region: it is data, not code.
- Tests are named for what they check (`roads.rs`, `placement.rs`, `tick_budget.rs`), never for a place.
- The old grid district's lanes, walkers and trains were removed with `city_life.gd`; its workbench set
  (`megacity.json`) keeps its steam and rain and loses the rest. Git has the rest.

## Found on the way
- Asking the loader for every model in the first frames after a teleport hung the game for good under load (two
  clients at once, each time). Loads now wait 90 frames and run four at a time.
- Signal posts were visual only: all 66 could be walked through. `placement.rs` found it; posts now block a tile.

## Revisit if
A second district exists and wants something this does not offer (it would add a part, not a place-named file).
