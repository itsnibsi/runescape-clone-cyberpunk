extends PanelContainer
## A Line departures board, over the middle of the screen: a map of the line with this board's stop and every other one on
## it. A stop you have walked to can be clicked to ride there; one you have not is drawn hollow and cannot. The server
## decides which; this only asks.

const UiTheme := preload("res://scripts/ui/ui_theme.gd")
const CloseButton := preload("res://scripts/ui/close_button.gd")

const WIDTH := 540.0
const MAP_HEIGHT := 190.0
## Room kept round the drawn line for markers and labels.
const MARGIN_X := 70.0
const MARGIN_Y := 52.0
const DOT := 8.0
## The tallest the line may bend on the map, in pixels each way from the middle.
const BEND := 36.0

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

## Where each stop is drawn: the line's length fits the width, and its bends are shown but never more than `BEND`.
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
	var x: float = MARGIN_X + (width - MARGIN_X * 2.0) * ((_points[i].pos.x - low.x) / maxf(span.x, 1.0))
	var bend := 0.0
	if span.y > 0.0:
		bend = ((_points[i].pos.y - low.y) / span.y - 0.5) * 2.0 * minf(BEND, span.y)
	return Vector2(x, MAP_HEIGHT / 2.0 + bend)

func _place() -> void:
	var areas := _map.get_children()
	for i in mini(areas.size(), _points.size()):
		var area := areas[i] as Control
		area.size = Vector2(30, 30)
		area.position = _screen(i) - area.size / 2.0
	_map.queue_redraw()

func _draw_map() -> void:
	if _points.size() < 2:
		return
	var path := PackedVector2Array()
	for i in _points.size():
		path.append(_screen(i))
	_map.draw_polyline(path, UiTheme.STEEL, 6.0)
	_map.draw_polyline(path, UiTheme.HIGHLIGHT, 2.0)
	var font := UiTheme.FONT_HEADER
	var small := UiTheme.FONT_BODY
	for i in _points.size():
		var p: Dictionary = _points[i]
		var at := _screen(i)
		var lit: bool = i == _hover and p.known and not p.here
		var colour: Color = UiTheme.TEXT if p.here else (UiTheme.AMBER if p.known else UiTheme.DIM)
		if p.known:
			_map.draw_circle(at, DOT + (2.0 if lit else 0.0), UiTheme.OUTLINE)
			_map.draw_circle(at, DOT - 2.0 + (2.0 if lit else 0.0), colour)
		else:
			_map.draw_circle(at, DOT, UiTheme.OUTLINE)
			_map.draw_arc(at, DOT - 2.0, 0.0, TAU, 20, colour, 2.0)
		if p.here:
			_map.draw_arc(at, DOT + 4.0, 0.0, TAU, 28, UiTheme.TEXT, 1.5)
		# Labels alternate above and below the line so neighbours do not run into each other.
		var above := i % 2 == 0
		var name_size := font.get_string_size(p.name, HORIZONTAL_ALIGNMENT_LEFT, -1, UiTheme.FONT_TITLE)
		var note: String = "you are here" if p.here else p.note
		var note_size := small.get_string_size(note, HORIZONTAL_ALIGNMENT_LEFT, -1, UiTheme.FONT_SMALL)
		var y := at.y - DOT - 24.0 if above else at.y + DOT + 18.0
		_map.draw_string(font, Vector2(at.x - name_size.x / 2.0, y), p.name, HORIZONTAL_ALIGNMENT_LEFT, -1, UiTheme.FONT_TITLE, colour)
		_map.draw_string(small, Vector2(at.x - note_size.x / 2.0, y + 15.0), note, HORIZONTAL_ALIGNMENT_LEFT, -1, UiTheme.FONT_SMALL, UiTheme.DIM)
