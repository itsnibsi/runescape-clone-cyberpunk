extends Node
## Developer rendering modes: the running game as wireframe, clay, normals and so on. Only the picture changes, and
## nothing is remembered between launches.

signal changed

## `name -> [what the settings screen calls it, the viewport's debug draw]`, in the order shown.
const MODES := {
	"game": ["Game", Viewport.DEBUG_DRAW_DISABLED],
	"wireframe": ["Wireframe", Viewport.DEBUG_DRAW_WIREFRAME],
	"unshaded": ["Unshaded", Viewport.DEBUG_DRAW_UNSHADED],
	"clay": ["Lighting only", Viewport.DEBUG_DRAW_LIGHTING],
	"normals": ["Normals", Viewport.DEBUG_DRAW_NORMAL_BUFFER],
	"overdraw": ["Overdraw", Viewport.DEBUG_DRAW_OVERDRAW],
}

var mode := "game"

func _init() -> void:
	# A mesh only gets its wireframe if this is on when the mesh is made, so it comes before the map is built.
	if OS.is_debug_build():
		RenderingServer.set_debug_generate_wireframes(true)

## The viewport outlives the world (logging out), so it is handed back as it was.
func _exit_tree() -> void:
	get_viewport().debug_draw = Viewport.DEBUG_DRAW_DISABLED

## False if there is no such mode.
func set_mode(name: String) -> bool:
	if not MODES.has(name):
		return false
	mode = name
	get_viewport().debug_draw = MODES[name][1]
	changed.emit()
	return true

func reset() -> void:
	set_mode("game")

## `name -> title`, for the settings screen.
static func mode_titles() -> Dictionary:
	var titles := {}
	for name: String in MODES:
		titles[name] = MODES[name][0]
	return titles
