extends PanelContainer
## The developer's overlay, top left. `F1` goes round: compact (a few numbers), full (graphs and counts), off. It never
## takes the mouse. A "?" is a figure not known yet.

const DevGraph := preload("res://scripts/dev_graph.gd")
const TileSpace := preload("res://scripts/tile_space.gd")

enum Mode {OFF, COMPACT, FULL}

## How often the words are rewritten, and how often the server is pinged and the processes read, in seconds.
const WORDS_EVERY := 0.25
const READ_EVERY := 1.0
const WIDTH := 250.0
const FRAMES := 240
const SECONDS := 60

var mode := Mode.OFF

## The world view being watched.
var _world: Node3D
var _numbers := Label.new()
var _details := Label.new()
var _graphs := VBoxContainer.new()
var _frame_graph := DevGraph.new("Frame", ["all", "CPU draw", "GPU"], FRAMES, 16.7, "ms")
var _tick_graph := DevGraph.new("Server tick", ["average", "worst"], SECONDS, 1.0, "ms")
var _net_graph := DevGraph.new("Network", ["in", "out"], SECONDS, 1.0, "KB/s")
var _frames := PackedFloat32Array()
var _since_words := WORDS_EVERY
var _since_read := READ_EVERY
var _bytes := Vector2.ZERO  # received and sent at the last read
var _processes := {}

func _init(world: Node3D) -> void:
	_world = world
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	position = Vector2(8.0, 8.0)
	var backing := StyleBoxFlat.new()
	backing.bg_color = Color(0.03, 0.035, 0.045, 0.78)
	backing.set_content_margin_all(6.0)
	backing.set_corner_radius_all(3)
	add_theme_stylebox_override(&"panel", backing)
	var rows := VBoxContainer.new()
	rows.mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_child(rows)
	for label: Label in [_numbers, _details]:
		label.add_theme_font_size_override(&"font_size", 11)
		label.add_theme_constant_override(&"line_spacing", 0)
		label.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_graphs.custom_minimum_size.x = WIDTH
	_graphs.mouse_filter = Control.MOUSE_FILTER_IGNORE
	for graph: Control in [_frame_graph, _tick_graph, _net_graph]:
		_graphs.add_child(graph)
	rows.add_child(_numbers)
	rows.add_child(_graphs)
	rows.add_child(_details)

func _ready() -> void:
	set_mode(Mode.COMPACT if OS.is_debug_build() else Mode.OFF)

func _exit_tree() -> void:
	_measure(false)

func cycle() -> void:
	set_mode({Mode.OFF: Mode.COMPACT, Mode.COMPACT: Mode.FULL, Mode.FULL: Mode.OFF}[mode])

func set_mode(to: Mode) -> void:
	mode = to
	visible = mode != Mode.OFF
	_graphs.visible = mode == Mode.FULL
	_details.visible = mode == Mode.FULL
	_measure(mode == Mode.FULL)
	_since_words = WORDS_EVERY
	_since_read = READ_EVERY
	reset_size()

func graphs_shown() -> bool:
	return visible and _graphs.visible

## Everything written, apart from the graphs.
func text() -> String:
	return _numbers.text + ("\n" + _details.text if _details.visible else "")

## Timing the renderer costs a little, so it is only on while someone is looking.
func _measure(on: bool) -> void:
	if is_inside_tree():
		RenderingServer.viewport_set_measure_render_time(get_viewport().get_viewport_rid(), on)

func _process(delta: float) -> void:
	_frames.append(delta * 1000.0)
	if _frames.size() > FRAMES:
		_frames.remove_at(0)
	if mode == Mode.OFF:
		return
	if mode == Mode.FULL:
		var vp := get_viewport().get_viewport_rid()
		_frame_graph.push([delta * 1000.0,
			RenderingServer.viewport_get_measured_render_time_cpu(vp) + RenderingServer.get_frame_setup_time_cpu(),
			RenderingServer.viewport_get_measured_render_time_gpu(vp)])
	_since_read += delta
	if _since_read >= READ_EVERY:
		_read(_since_read)
		_since_read = 0.0
	_since_words += delta
	if _since_words >= WORDS_EVERY:
		_since_words = 0.0
		_write()

## Once a second: ping, the server's tick times, the traffic and the processes.
func _read(seconds: float) -> void:
	var conn: Node = _world.conn
	if conn.is_connected_to_server():
		conn.ping()
	var stats: Dictionary = conn.dev_stats()
	var bytes := Vector2(stats.bytes_received, stats.bytes_sent)
	var rate := (bytes - _bytes).max(Vector2.ZERO) / maxf(seconds, READ_EVERY) / 1024.0
	_bytes = bytes
	if stats.tick_avg_ms >= 0.0:
		_tick_graph.push([stats.tick_avg_ms, stats.tick_max_ms])
	_net_graph.push([rate.x, rate.y])
	if mode == Mode.FULL:
		_processes = conn.process_stats()

func _write() -> void:
	var stats: Dictionary = _world.conn.dev_stats()
	var sorted := _frames.duplicate()
	sorted.sort()
	var total := 0.0
	for took in _frames:
		total += took
	var average := total / maxi(_frames.size(), 1)
	var slow: float = sorted[int((sorted.size() - 1) * 0.99)] if not sorted.is_empty() else 0.0
	var conn: Node = _world.conn
	var place := "tile ?"
	var at := Vector2i.ZERO
	if conn.own_id() >= 0:
		at = Vector2i(conn.entity_position(conn.own_id()).floor())
		place = "tile %d, %d   level %d   square %d, %d" % [at.x, at.y, conn.entity_plane(conn.own_id()),
			floori(at.x / 64.0), floori(at.y / 64.0)]
	_numbers.text = "%d fps   frame %.1f ms (1%% over %.1f)\nserver tick %s / %s ms   ping %s ms\n%s" % [
		Engine.get_frames_per_second(), average, slow,
		_known(stats.tick_avg_ms, "%.2f"), _known(stats.tick_max_ms, "%.2f"), _known(stats.ping_ms, "%.1f"), place]
	if mode != Mode.FULL:
		return
	for graph: Control in [_frame_graph, _tick_graph, _net_graph]:
		graph.refresh()
	var vp := get_viewport().get_viewport_rid()
	var info := func(type: int, what: int) -> int: return RenderingServer.viewport_get_render_info(vp, type, what)
	var mouse := get_viewport().get_mouse_position()
	var under: Variant = _world.tile_at_screen(mouse) if _world.pointer_in_world(mouse) else null
	var rig: Node3D = _world.rig
	_details.text = "\n".join(PackedStringArray([
		"draw calls %d, shadows %d" % [
			info.call(RenderingServer.VIEWPORT_RENDER_INFO_TYPE_VISIBLE, RenderingServer.VIEWPORT_RENDER_INFO_DRAW_CALLS_IN_FRAME),
			info.call(RenderingServer.VIEWPORT_RENDER_INFO_TYPE_SHADOW, RenderingServer.VIEWPORT_RENDER_INFO_DRAW_CALLS_IN_FRAME)],
		"triangles %d   video memory %d MB" % [
			info.call(RenderingServer.VIEWPORT_RENDER_INFO_TYPE_VISIBLE, RenderingServer.VIEWPORT_RENDER_INFO_PRIMITIVES_IN_FRAME),
			RenderingServer.get_rendering_info(RenderingServer.RENDERING_INFO_VIDEO_MEM_USED) / 1048576],
		"pointer %s   tick %d" % ["-" if under == null else "%d, %d" % [under.x, under.y], conn.tick()],
		"camera %.0f, %.0f, %.0f (turn, tilt, distance)" % [rad_to_deg(rig.yaw), rad_to_deg(rig.pitch), rig.distance],
		"squares drawn %d   slowest build step %.1f ms" % [_world.map.loaded_squares().size(),
			_world.map.worst_step_usec / 1000.0],
		"players %d   NPCs %d   items %d   nodes %d" % [
			maxi(_world.views.size() - _world.npcs.size(), 0), _world.npcs.size(), _world.ground.count(),
			Performance.get_monitor(Performance.OBJECT_NODE_COUNT)],
		"game cpu %s%%   %s MB" % [_figure("client_cpu", "%.1f"), _figure("client_mb", "%.0f")],
		"server cpu %s%%   %s MB" % [_figure("server_cpu", "%.1f"), _figure("server_mb", "%.0f")],
	]))

func _figure(key: String, format: String) -> String:
	return _known(_processes.get(key, -1.0), format)

static func _known(value: float, format: String) -> String:
	return "?" if value < 0.0 else format % value
