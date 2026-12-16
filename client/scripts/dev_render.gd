extends Node
## Developer rendering modes: the running game as wireframe, clay, normals and so on, and whole kinds of thing hidden.
## Only the picture changes, and nothing is remembered between launches. A kind is a render layer the camera can leave
## out, so what streams in later obeys and nothing is rebuilt.

signal changed

const EntityView := preload("res://scripts/entity_view.gd")
const WireMaterial := preload("res://scripts/wire_material.gd")

## `name -> [what the settings screen calls it, its render layer (1 to 20)]`, in the order shown.
const KINDS := {
	"terrain": ["Terrain", 11],
	"water": ["Water", 12],
	"scenery": ["Scenery and buildings", 13],
	"characters": ["Characters", 14],
	"items": ["Items on the ground", 15],
}

## `name -> [what the settings screen calls it, the viewport's debug draw]`, in the order shown.
const MODES := {
	"game": ["Game", Viewport.DEBUG_DRAW_DISABLED],
	"wireframe": ["Wireframe", Viewport.DEBUG_DRAW_DISABLED],  # materials, not a debug draw: see `_paint`
	"xray": ["See-through", Viewport.DEBUG_DRAW_WIREFRAME],
	"unshaded": ["Unshaded", Viewport.DEBUG_DRAW_UNSHADED],
	"clay": ["Lighting only", Viewport.DEBUG_DRAW_LIGHTING],
	"normals": ["Normals", Viewport.DEBUG_DRAW_NORMAL_BUFFER],
	"overdraw": ["Overdraw", Viewport.DEBUG_DRAW_OVERDRAW],
}

var mode := "game"
var _world: Node3D
var _hidden := {}  # kind -> true
var _wire: ShaderMaterial
var _painted := {}  # instance id -> the material override it had before the wireframe

func _init(world: Node3D) -> void:
	_world = world

	# A mesh only gets its wireframe if this is on when the mesh is made, so it comes before the map is built.
	if OS.is_debug_build():
		RenderingServer.set_debug_generate_wireframes(true)

func _ready() -> void:
	get_tree().node_added.connect(_on_node_added)

func _on_node_added(node: Node) -> void:
	if not node is GeometryInstance3D or not _world.is_ancestor_of(node):
		return
	var kind := kind_of(node)
	if not kind.is_empty():
		(node as GeometryInstance3D).layers = 1 << (KINDS[kind][1] - 1)
		if mode == "wireframe":
			_paint(node)

## Godot's own wireframe has no faces, so the solid one is a material over everything that has a kind. Health bars and
## the like face the camera and are left alone.
func _paint(node: Node) -> void:
	if not (node is MeshInstance3D or node is MultiMeshInstance3D) or kind_of(node).is_empty():
		return
	var part := node as GeometryInstance3D
	var had := part.material_override
	if had == _wire or (had is BaseMaterial3D and had.billboard_mode != BaseMaterial3D.BILLBOARD_DISABLED):
		return
	_painted[part.get_instance_id()] = had
	part.material_override = _wire

func _unpaint() -> void:
	for id: int in _painted:
		if is_instance_id_valid(id):
			var part := instance_from_id(id) as GeometryInstance3D
			if part.material_override == _wire:
				part.material_override = _painted[id]
	_painted.clear()

## What `node` is drawn as part of, or "" for what is always drawn (markers, overlays, weather).
func kind_of(node: Node) -> String:
	var at := node
	while at != null and at != _world:
		if at.has_meta("render_kind"):
			return at.get_meta("render_kind")
		if at.get_script() == EntityView:
			return "characters"
		if at == _world.map:
			return "scenery"
		if at == _world._horizon:
			return "terrain"
		if at == _world.ground or at == _world.cache:
			return "items"
		at = at.get_parent()
	return ""

func is_shown(kind: String) -> bool:
	return not _hidden.has(kind)

func set_shown(kind: String, shown: bool) -> void:
	if not KINDS.has(kind):
		return
	if shown:
		_hidden.erase(kind)
	else:
		_hidden[kind] = true
	var camera: Camera3D = _world.rig.camera
	camera.set_cull_mask_value(KINDS[kind][1], shown)
	changed.emit()

## The viewport outlives the world (logging out), so it is handed back as it was.
func _exit_tree() -> void:
	get_viewport().debug_draw = Viewport.DEBUG_DRAW_DISABLED

## False if there is no such mode.
func set_mode(name: String) -> bool:
	if not MODES.has(name):
		return false
	mode = name
	_unpaint()
	if mode == "wireframe":
		if _wire == null:
			_wire = WireMaterial.make()
		for node: Node in _world.find_children("*", "GeometryInstance3D", true, false):
			_paint(node)
	get_viewport().debug_draw = MODES[name][1]
	changed.emit()
	return true

func reset() -> void:
	for kind: String in _hidden.keys():
		set_shown(kind, true)
	set_mode("game")

## `name -> title`, for the settings screen.
static func kind_titles() -> Dictionary:
	var titles := {}
	for name: String in KINDS:
		titles[name] = KINDS[name][0]
	return titles

## `name -> title`, for the settings screen.
static func mode_titles() -> Dictionary:
	var titles := {}
	for name: String in MODES:
		titles[name] = MODES[name][0]
	return titles
