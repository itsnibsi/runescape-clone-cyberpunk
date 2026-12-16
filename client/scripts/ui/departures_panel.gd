extends PanelContainer
## A Line departures board, over the middle of the screen, drawn as a transit map: one coloured route with a ring at each
## stop, running level and bending at 45 degrees, this board's stop marked and the rest named along it. A stop you have
## walked to is bright and can be clicked to ride there; one you have not is dimmed with its stretch of line, and cannot
## be chosen. The server decides which; this only asks.

const UiTheme := preload("res://scripts/ui/ui_theme.gd")
const CloseButton := preload("res://scripts/ui/close_button.gd")

const WIDTH := 540.0
const MAP_HEIGHT := 270.0
## Room kept round the drawn line for markers and labels.
const MARGIN_LEFT := 50.0
## More on the right, where names tilted up and to the right end.
const MARGIN_RIGHT := 110.0
const MARGIN_Y := 52.0
const DOT := 8.0
## How steeply names rise from their stops, in radians.
const TILT := PI / 3.0
## How far the route steps up or down, in pixels, where the line bends (one level or none either side of the middle).
const STEP := 34.0
## A line whose stops differ by fewer tiles than this in y is drawn level.
const LEVEL_TILES := 6.0
const ROUTE := 6.0
## The least room between two stops, in pixels: less and their tilted names print over each other.
const MIN_GAP := 46.0

## Ride to the stop whose board has this content id.
signal ride(stop: int)

var close_button := CloseButton.new()
var title_label := Label.new()

var _map := Control.new()
var _stops := {}  # name -> its click area
var _points: Array = []  # [{name, pos, known, here, note}] left to right
var _hover := -1

func _init() -> void:
	theme = UiTheme.theme()
	theme_type_variation = &"BoardPanel"
	visible = false
	var all := VBoxContainer.new()
	all.custom_minimum_size.x = WIDTH
	all.add_theme_constant_override(&"separation", UiTheme.GAP)
	add_child(all)
	title_label.text = "Line departures"
	all.add_child(UiTheme.header(title_label, close_button))
	_map.custom_minimum_size = Vector2(WIDTH, MAP_HEIGHT)
	_map.draw.connect(_draw_map)
	_map.resized.connect(_place)
	all.add_child(_map)
	var note := Label.new()
	note.theme_type_variation = &"Note"
	note.text = "Free. Trams go to the stops you have walked to."
	all.add_child(note)
	close_button.pressed.connect(close)

## No click or scroll on the panel reaches the world behind it.
func _gui_input(event: InputEvent) -> void:
	if event is InputEventMouseButton:
		accept_event()

## The server has said where the line goes from the board at tile `here`: `stops` is
## `[{object, name, distance, x, y, known}]`, every other stop the line reaches.
func open(stops: Array, here: Vector2i = Vector2i.ZERO, here_name: String = "You are here") -> void:
	for child: Node in _map.get_children():
		_map.remove_child(child)
		child.queue_free()
	_stops.clear()
	_points.clear()
	_hover = -1
	for stop: Dictionary in stops:
		_points.append({"name": stop.name, "pos": Vector2(stop.get("x", 0), stop.get("y", 0)), "known": stop.get("known", true),
			"here": false, "object": stop.object, "note": "%d tiles" % stop.distance if stop.get("known", true) else "not visited"})
	if not stops.is_empty():
		_points.append({"name": here_name, "pos": Vector2(here), "known": true, "here": true, "object": -1, "note": ""})
	_points.sort_custom(func(a: Dictionary, b: Dictionary) -> bool: return a.pos.x < b.pos.x)
	for i in _points.size():
		var p: Dictionary = _points[i]
		var area := Button.new()
		area.flat = true
		area.focus_mode = Control.FOCUS_NONE
		area.mouse_default_cursor_shape = Control.CURSOR_POINTING_HAND if p.known and not p.here else Control.CURSOR_ARROW
		area.disabled = p.here or not p.known
		if p.here:
			area.tooltip_text = "You are here."
		elif not p.known:
			area.tooltip_text = "Not visited. Walk there first."
		else:
			area.tooltip_text = "Ride to %s" % p.name
			var object: int = p.object
			area.pressed.connect(func() -> void:
				close()
				ride.emit(object))
		area.mouse_entered.connect(func() -> void:
			_hover = i
			_map.queue_redraw())
		area.mouse_exited.connect(func() -> void:
			_hover = -1
			_map.queue_redraw())
		_map.add_child(area)
		if not p.here:
			_stops[p.name] = area
	if stops.is_empty():
		var none := Label.new()
		none.text = "The line is cut. Nothing is running from here."
		_map.add_child(none)
	visible = true
	reset_size()
	_place()

func close() -> void:
	visible = false

func names() -> Array:
	return _stops.keys()

func button(name: String) -> Button:
	return _stops[name]

## The stop's place on the map: along the width in proportion to where it is on the line, and level with its neighbours
## unless the line really bends, when it steps one `STEP` up or down.
func _screen(i: int) -> Vector2:
	if _points.size() < 2:
		return Vector2(WIDTH / 2.0, MAP_HEIGHT / 2.0)
	var low := Vector2(INF, INF)
	var high := Vector2(-INF, -INF)
	for p: Dictionary in _points:
		low = low.min(p.pos)
		high = high.max(p.pos)
	var span := high - low
	var width := _map.size.x if _map.size.x > 0.0 else WIDTH
	var xs := PackedFloat32Array()
	for p: Dictionary in _points:
		xs.append(MARGIN_LEFT + (width - MARGIN_LEFT - MARGIN_RIGHT) * ((p.pos.x - low.x) / maxf(span.x, 1.0)))
	var x: float = spread(xs, MIN_GAP, MARGIN_LEFT, width - MARGIN_RIGHT)[i]
	var level := 0.0
	if span.y >= LEVEL_TILES:
		level = roundf(((_points[i].pos.y - low.y) / span.y - 0.5) * 2.0)
	return Vector2(x, MAP_HEIGHT * 0.66 + level * STEP)

## `xs` (rising, within `low` to `high`) moved apart until neighbours are `gap` from each other, still within the two ends.
## With more stops than fit, they are spaced evenly.
static func spread(xs: PackedFloat32Array, gap: float, low: float, high: float) -> PackedFloat32Array:
	var out := xs.duplicate()
	var room := minf(gap, (high - low) / maxf(out.size() - 1, 1.0))
	for k in range(1, out.size()):
		out[k] = maxf(out[k], out[k - 1] + room)
	if not out.is_empty():
		out[-1] = minf(out[-1], high)
	for k in range(out.size() - 2, -1, -1):
		out[k] = minf(out[k], out[k + 1] - room)
	return out

## The route between two stops in the way of a transit map: level, one 45 degree step, level again.
static func route(a: Vector2, b: Vector2) -> PackedVector2Array:
	var rise := absf(b.y - a.y)
	var run := absf(b.x - a.x)
	if rise < 0.5 or run <= rise:
		return PackedVector2Array([a, b])
	var flat := (run - rise) / 2.0
	var along := signf(b.x - a.x)
	return PackedVector2Array([a, Vector2(a.x + along * flat, a.y), Vector2(b.x - along * flat, b.y), b])

func _place() -> void:
	var areas := _map.get_children()
	for i in mini(areas.size(), _points.size()):
		var area := areas[i] as Control
		area.size = Vector2(30, 30)
		area.position = _screen(i) - area.size / 2.0
	_map.queue_redraw()

func _draw_map() -> void:
	_map.draw_style_box(UiTheme.inset(0.0, 0.0), Rect2(Vector2.ZERO, _map.size))
	if _points.size() < 2:
		return
	# The route first: bright where both ends have been walked to, dim and dark where it runs on to somewhere unvisited.
	for i in _points.size() - 1:
		var lit: bool = _points[i].known and _points[i + 1].known
		var path := route(_screen(i), _screen(i + 1))
		_map.draw_polyline(path, UiTheme.OUTLINE, ROUTE + 4.0, true)
		_map.draw_polyline(path, UiTheme.LINE if lit else UiTheme.LINE.darkened(0.7), ROUTE, true)
	var font := UiTheme.FONT_HEADER
	var small := UiTheme.FONT_BODY
	for i in _points.size():
		var p: Dictionary = _points[i]
		var at := _screen(i)
		var lit: bool = i == _hover and p.known and not p.here
		var strong: Color = UiTheme.TEXT if p.known else Color(UiTheme.DIM, 0.4)
		if p.here:
			_map.draw_circle(at, DOT + 3.0, UiTheme.OUTLINE)
			_map.draw_circle(at, DOT + 1.0, UiTheme.TEXT)
			_map.draw_circle(at, DOT - 3.0, UiTheme.LINE)
		elif p.known:
			_map.draw_circle(at, DOT + 1.0 + (2.0 if lit else 0.0), UiTheme.OUTLINE)
			_map.draw_circle(at, DOT - 1.0 + (2.0 if lit else 0.0), UiTheme.AMBER if lit else UiTheme.TEXT)
			_map.draw_arc(at, DOT - 3.0, 0.0, TAU, 20, UiTheme.LINE, 2.0, true)
		else:
			_map.draw_circle(at, DOT + 1.0, UiTheme.OUTLINE)
			_map.draw_circle(at, DOT - 1.0, UiTheme.SLOT)
			_map.draw_arc(at, DOT - 2.0, 0.0, TAU, 20, Color(UiTheme.DIM, 0.35), 2.0, true)
		# Every name is tilted (steeper than the route's 45 degree steps, so it never lies along the line), rising up and to the right from its stop as on a transit map, so neighbours
		# cannot run into each other however long a name is. Its note runs along under it.
		var note: String = "not visited yet" if not p.known else p.note
		_map.draw_set_transform(at + Vector2(DOT * 0.5, -DOT - 4.0), -TILT)
		_map.draw_string(font, Vector2.ZERO, p.name, HORIZONTAL_ALIGNMENT_LEFT, -1, UiTheme.FONT_TITLE, strong)
		if p.here:
			UiTheme.draw_tracked(_map, UiTheme.FONT_SCREEN, Vector2(0.0, 15.0), "YOU ARE HERE", 10, UiTheme.LINE.lightened(0.25))
		else:
			_map.draw_string(small, Vector2(0.0, 15.0), note, HORIZONTAL_ALIGNMENT_LEFT, -1,
				UiTheme.FONT_SMALL, UiTheme.DIM if p.known else Color(UiTheme.DIM, 0.4))
		_map.draw_set_transform(Vector2.ZERO)
	_draw_key()

## A small key in the corner: what a lit ring and a dim one mean.
func _draw_key() -> void:
	var y := MAP_HEIGHT - 12.0
	var x := 12.0
	_map.draw_circle(Vector2(x + 4.0, y - 4.0), 4.5, UiTheme.TEXT)
	_map.draw_string(UiTheme.FONT_BODY, Vector2(x + 14.0, y), "visited", HORIZONTAL_ALIGNMENT_LEFT, -1, UiTheme.FONT_SMALL, UiTheme.DIM)
	x += 74.0
	_map.draw_arc(Vector2(x + 4.0, y - 4.0), 3.5, 0.0, TAU, 16, Color(UiTheme.DIM, 0.45), 2.0, true)
	_map.draw_string(UiTheme.FONT_BODY, Vector2(x + 14.0, y), "not yet", HORIZONTAL_ALIGNMENT_LEFT, -1, UiTheme.FONT_SMALL, Color(UiTheme.DIM, 0.6))
