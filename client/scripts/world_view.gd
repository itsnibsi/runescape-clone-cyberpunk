extends Node3D
## Dev world view: the world built from map data, an orbit camera, click-to-walk and one capsule per entity the server
## tells us about.
##
## The client draws what `content/maps/` says and the server walks on the same files. All gameplay state comes from the
## `GameConnection` node; this script renders it and turns clicks into walk intents.
##
## `tile_space.gd` maps server tiles to world positions.

const EntityView := preload("res://scripts/entity_view.gd")
const CameraRig := preload("res://scripts/camera_rig.gd")
const TileSpace := preload("res://scripts/tile_space.gd")
const MapView := preload("res://scripts/map_view.gd")

## Rays hitting the ground further away than this are ignored (near-horizon clicks give absurd tiles).
const MAX_CLICK_DISTANCE := 150.0
const ARRIVE_EPSILON := 0.05
const STATUS_INTERVAL := 0.1

const RUST := Color(0.78, 0.42, 0.16)

## Emitted from `_ready` when the local server could not be started or the login was refused.
signal start_failed(message: String)

## Who to log in as, and which database file the local server uses. Set before adding the node to the tree; the
## defaults come from `--name=` / `--db=` and then from the user data directory.
var player_name := ""
var db_path := ""

var conn: Node
var rig: Node3D
var run_enabled := false
var views: Dictionary = {}  # entity id -> EntityView
var map: Node3D
var _backdrop: MeshInstance3D
var destination := Vector2i.ZERO
var has_destination := false

var _hover: MeshInstance3D
var _flag: Node3D
var _status: Label
var _banner: PanelContainer
var _banner_label: Label
var _status_timer := 0.0

func _ready() -> void:
	_build_environment()
	_build_map()
	_build_backdrop()
	_build_markers()
	_build_ui()
	rig = CameraRig.new()
	add_child(rig)
	conn = ClassDB.instantiate("GameConnection")
	add_child(conn)
	if not conn.start_local(_server_path(), content_path(), _db_path(), _player_name()):
		_show_banner(conn.last_error())
		start_failed.emit.call_deferred(conn.last_error())

# ---- input ----

func _unhandled_input(event: InputEvent) -> void:
	if event is InputEventMouseButton and event.pressed and event.button_index == MOUSE_BUTTON_LEFT:
		click_at(event.position)
	elif event is InputEventKey and event.pressed and not event.echo and event.keycode == KEY_R:
		run_enabled = not run_enabled

## The tile under a screen position, or null if the ray misses the ground (sky, or too far away).
func tile_at_screen(pos: Vector2) -> Variant:
	var cam: Camera3D = rig.camera
	var hit: Variant = Plane(Vector3.UP, 0.0).intersects_ray(cam.project_ray_origin(pos), cam.project_ray_normal(pos))
	if hit == null or (hit as Vector3).distance_to(cam.global_position) > MAX_CLICK_DISTANCE:
		return null
	return TileSpace.to_tile(hit)

## Turn a click into a walk intent. Returns whether one was sent. The flag appears immediately (cosmetic); the
## entity only moves when the server says so.
func click_at(pos: Vector2) -> bool:
	var tile: Variant = tile_at_screen(pos)
	if tile == null or conn == null or not conn.is_connected_to_server() or conn.own_id() < 0:
		return false
	conn.walk_to(tile.x, tile.y, run_enabled)
	destination = tile
	has_destination = true
	return true

# ---- per frame ----

func _process(delta: float) -> void:
	for event: Dictionary in conn.poll_events():
		_handle_event(event)
	for id: int in views:
		views[id].place(conn.entity_position(id), delta)
	var own: int = conn.own_id()
	if views.has(own):
		rig.follow(views[own].position, delta)
		map.show_around(TileSpace.to_tile(views[own].position))
		_backdrop.position = Vector3(views[own].position.x, -0.05, views[own].position.z)
	_update_hover()
	_update_flag(own)
	_status_timer += delta
	if _status_timer >= STATUS_INTERVAL:
		_status_timer = 0.0
		_update_status(own)

func _handle_event(event: Dictionary) -> void:
	match event.type:
		"welcomed":
			_add_view(event.player_id, true)
			rig.snap_to(views[event.player_id].position)
		"entered":
			_add_view(event.id, false, event.name)
		"left":
			_remove_view(event.id)
		"disconnected":
			_show_banner("Disconnected: %s" % event.reason)

func _add_view(id: int, mine: bool, display_name: String = "") -> void:
	if views.has(id):
		return
	var view: Node3D = EntityView.new()
	view.setup(id, mine, display_name)
	add_child(view)
	view.snap(conn.entity_position(id))
	views[id] = view

func _remove_view(id: int) -> void:
	if views.has(id):
		views[id].queue_free()
		views.erase(id)

func _update_hover() -> void:
	var mouse := get_viewport().get_mouse_position()
	var tile: Variant = null
	if get_viewport().get_visible_rect().has_point(mouse):
		tile = tile_at_screen(mouse)
	_hover.visible = tile != null
	if tile != null:
		_hover.position = TileSpace.to_world(Vector2(tile), 0.02)

func _update_flag(own: int) -> void:
	if has_destination and views.has(own):
		var here := Vector2(views[own].position.x, views[own].position.z)
		var goal := TileSpace.to_world(Vector2(destination))
		if here.distance_to(Vector2(goal.x, goal.z)) < ARRIVE_EPSILON:
			has_destination = false
	_flag.visible = has_destination
	if has_destination:
		_flag.position = TileSpace.to_world(Vector2(destination))

func _update_status(own: int) -> void:
	var state := "connected" if conn.is_connected_to_server() else "offline"
	var where := "-"
	if own >= 0:
		var p: Vector2 = conn.entity_position(own)
		where = "%d, %d" % [floori(p.x), floori(p.y)]
	_status.text = "Dev view | %s | tick %d | tile %s | players in view %d | %s (R)" % [
		state, conn.tick(), where, maxi(views.size() - 1, 0), "run" if run_enabled else "walk"]

# ---- scene construction ----

func _cmdline_value(prefix: String) -> String:
	for arg in OS.get_cmdline_user_args():
		if arg.begins_with(prefix):
			return arg.substr(prefix.length())
	return ""

func _player_name() -> String:
	if not player_name.is_empty():
		return player_name
	var from_cmdline := _cmdline_value("--name=")
	return from_cmdline if not from_cmdline.is_empty() else "Player"

func _db_path() -> String:
	if not db_path.is_empty():
		return db_path
	var from_cmdline := _cmdline_value("--db=")
	if not from_cmdline.is_empty():
		return from_cmdline
	return OS.get_user_data_dir().path_join("rustbloom.db")

## The folder with the game data: `--content=`, else `content/` next to the Godot project.
static func content_path() -> String:
	for arg in OS.get_cmdline_user_args():
		if arg.begins_with("--content="):
			return arg.substr("--content=".length())
	return ProjectSettings.globalize_path("res://").path_join("../content").simplify_path()

func _server_path() -> String:
	for arg in OS.get_cmdline_user_args():
		if arg.begins_with("--server="):
			return arg.substr("--server=".length())
	var binary := "server.exe" if OS.get_name() == "Windows" else "server"
	return ProjectSettings.globalize_path("res://").path_join("../target/debug").path_join(binary).simplify_path()

## Late evening: the sun nearly down and orange, cool blue shadows, lamps doing real work, haze to the horizon.
func _build_environment() -> void:
	var sky_material := ProceduralSkyMaterial.new()
	sky_material.sky_top_color = Color(0.07, 0.09, 0.17)
	sky_material.sky_horizon_color = Color(0.50, 0.33, 0.28)
	sky_material.sky_curve = 0.09
	sky_material.ground_horizon_color = Color(0.20, 0.14, 0.14)
	sky_material.ground_bottom_color = Color(0.04, 0.04, 0.05)
	var sky := Sky.new()
	sky.sky_material = sky_material
	var env := Environment.new()
	env.background_mode = Environment.BG_SKY
	env.sky = sky
	env.ambient_light_source = Environment.AMBIENT_SOURCE_COLOR
	env.ambient_light_color = Color(0.40, 0.50, 0.70)
	env.ambient_light_energy = 0.8
	env.tonemap_mode = Environment.TONE_MAPPER_FILMIC
	env.ssao_enabled = true
	env.ssao_radius = 0.8
	env.ssao_intensity = 2.2
	env.glow_enabled = true
	env.glow_intensity = 0.7
	env.glow_hdr_threshold = 1.0
	env.fog_enabled = true
	env.fog_light_color = Color(0.22, 0.17, 0.19)
	env.fog_density = 0.014
	env.fog_sky_affect = 0.25
	var world_env := WorldEnvironment.new()
	world_env.environment = env
	add_child(world_env)
	var sun := DirectionalLight3D.new()
	sun.rotation_degrees = Vector3(-17.0, -58.0, 0.0)
	sun.light_color = Color(1.0, 0.72, 0.52)
	sun.light_energy = 0.8
	sun.shadow_enabled = true
	sun.shadow_blur = 1.2
	sun.directional_shadow_max_distance = 60.0
	add_child(sun)

## Dim land under and beyond the map, so its edge never floats in the sky. Cosmetic: it cannot be walked on.
func _build_backdrop() -> void:
	_backdrop = MeshInstance3D.new()
	var plane := PlaneMesh.new()
	plane.size = Vector2(600.0, 600.0)
	_backdrop.mesh = plane
	var material := StandardMaterial3D.new()
	material.albedo_color = Color(0.10, 0.10, 0.07)
	material.roughness = 1.0
	_backdrop.material_override = material
	_backdrop.position.y = -0.05
	add_child(_backdrop)

func _build_map() -> void:
	map = MapView.new()
	add_child(map)
	var library: RefCounted = ClassDB.instantiate("ContentLibrary")
	var path := content_path()
	if library.load(path) and library.load_squares(path):
		map.library = library
	else:
		push_error("maps: %s" % library.last_error())

func _build_markers() -> void:
	# Hover highlight: a flat translucent amber quad on the tile under the cursor.
	_hover = MeshInstance3D.new()
	var quad := QuadMesh.new()
	quad.size = Vector2(1.0, 1.0)
	_hover.mesh = quad
	_hover.rotation_degrees.x = -90.0
	_hover.material_override = _unshaded(Color(RUST.r, RUST.g, RUST.b, 0.35))
	_hover.visible = false
	add_child(_hover)
	# Destination flag: a thin pole with a small pennant.
	_flag = Node3D.new()
	var pole := MeshInstance3D.new()
	var pole_mesh := CylinderMesh.new()
	pole_mesh.top_radius = 0.025
	pole_mesh.bottom_radius = 0.025
	pole_mesh.height = 1.1
	pole.mesh = pole_mesh
	pole.position.y = 0.55
	pole.material_override = _unshaded(Color(0.15, 0.15, 0.14))
	_flag.add_child(pole)
	var pennant := MeshInstance3D.new()
	var prism := PrismMesh.new()
	prism.size = Vector3(0.45, 0.3, 0.02)
	pennant.mesh = prism
	pennant.rotation_degrees.z = -90.0
	pennant.position = Vector3(0.22, 0.95, 0.0)
	pennant.material_override = _unshaded(RUST)
	_flag.add_child(pennant)
	_flag.visible = false
	add_child(_flag)

func _unshaded(color: Color) -> StandardMaterial3D:
	var m := StandardMaterial3D.new()
	m.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED
	m.albedo_color = color
	if color.a < 1.0:
		m.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA
	return m

func _build_ui() -> void:
	var layer := CanvasLayer.new()
	add_child(layer)
	_status = Label.new()
	_status.position = Vector2(12.0, 8.0)
	_status.add_theme_color_override(&"font_outline_color", Color.BLACK)
	_status.add_theme_constant_override(&"outline_size", 5)
	_status.text = "Dev view | starting..."
	layer.add_child(_status)

	_banner = PanelContainer.new()
	_banner.set_anchors_preset(Control.PRESET_CENTER_TOP)
	_banner.grow_horizontal = Control.GROW_DIRECTION_BOTH
	_banner.position.y = 48.0
	var style := StyleBoxFlat.new()
	style.bg_color = Color(0.12, 0.10, 0.09, 0.94)
	style.border_color = RUST
	style.set_border_width_all(2)
	style.set_content_margin_all(12.0)
	_banner.add_theme_stylebox_override(&"panel", style)
	_banner_label = Label.new()
	_banner.add_child(_banner_label)
	_banner.visible = false
	layer.add_child(_banner)

func _show_banner(text: String) -> void:
	_banner_label.text = text
	_banner.visible = true
