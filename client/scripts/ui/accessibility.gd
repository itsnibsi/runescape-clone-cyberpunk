extends RefCounted
## Settings that make the game easier on the eyes. They are read where the effect happens, so nothing has to be told when
## one changes; `world_view.gd` sets them from Settings > Accessibility and remembers them in `settings.cfg`.

## Nothing glides, slides or opens out: it simply is where it ends up.
static var reduced_motion := false
## Lamps and fires burn steadily instead of wavering.
static var reduced_flicker := false
