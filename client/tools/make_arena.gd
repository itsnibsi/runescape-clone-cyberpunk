extends SceneTree
## The test arena: one flat, empty map square far from the world, for looking at a thing on its own (`docs/plans/done/2026-12-14-dev-tools-overhaul.md`):
## `godot --headless --path client -s res://tools/make_arena.gd [-- --force]`, then export the maps.
## Square (0, 8): x 0..63, y 512..575. Plain concrete, no objects, no NPCs, no spawn; the middle is `::tele arena`.

const Scatter := preload("res://addons/map_export/scatter.gd")

func _init() -> void:
	var force := "--force" in OS.get_cmdline_user_args()
	var arena := Scatter.new("arena", 1)
	arena.ground("concrete", 0, 512, 64, 64)
	arena.save("res://areas/dev/arena.tscn", force)
	arena.root.free()
	quit(0)
