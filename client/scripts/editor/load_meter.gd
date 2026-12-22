extends HBoxContainer
## What the square being looked at asks of the renderer, against what `studio godot maps` allows one
## (`square_check.gd`). Each kind of thing is weighed once, a few a frame.

const UiTheme := preload("res://scripts/ui/ui_theme.gd")
const SquareCheck := preload("res://addons/map_export/square_check.gd")
const PARTS := [["objects", "Things", SquareCheck.MAX_OBJECTS], ["lights", "Lights", SquareCheck.MAX_LIGHTS],
	["triangles", "Triangles", SquareCheck.MAX_TRIANGLES]]
## Amber from here on.
const NEARLY := 0.85
const WEIGH_USEC := 3000

## Object key -> {lights, triangles}, for every square and the inspector.
static var _weights := {}

## `func(key) -> Dictionary`: the catalogue's entry.
var define := Callable()
var load_now := {"objects": 0, "lights": 0, "triangles": 0}
var _counts := {}  # object key -> how many
var _due: Array = []
var _square := ""
var _shown := {}  # part -> Label

func _init() -> void:
	add_theme_constant_override(&"separation", UiTheme.GAP)
	mouse_filter = Control.MOUSE_FILTER_STOP
	for part: Array in PARTS:
		var shown := Label.new()
		shown.theme_type_variation = &"Note"
		add_child(shown)
		_shown[part[0]] = shown
	set_process(false)

## What one `key` costs: `{lights, triangles}`.
static func weight(key: String, model: String) -> Dictionary:
	if not _weights.has(key):
		_weights[key] = SquareCheck.cost_of(model)
	return _weights[key]

## Show the square called `square`, holding `objects` (entries with a `key`).
func show_square(square: String, objects: Array) -> void:
	_square = square
	_counts.clear()
	for placed: Dictionary in objects:
		_counts[placed.key] = _counts.get(placed.key, 0) + 1
	_due = _counts.keys().filter(func(key: String) -> bool: return not _weights.has(key))
	_sum()
	set_process(not _due.is_empty())

func weighing() -> bool:
	return not _due.is_empty()

func _process(_delta: float) -> void:
	var until := Time.get_ticks_usec() + WEIGH_USEC
	while not _due.is_empty() and Time.get_ticks_usec() < until:
		var key: String = _due.pop_back()
		weight(key, define.call(key).get("model", ""))
	if _due.is_empty():
		set_process(false)
		_sum()

func _sum() -> void:
	load_now = {"objects": 0, "lights": 0, "triangles": 0}
	for key: String in _counts:
		var each: Dictionary = _weights.get(key, {"lights": 0, "triangles": 0})
		load_now.objects += _counts[key]
		load_now.lights += each.lights * _counts[key]
		load_now.triangles += each.triangles * _counts[key]
	var lines := PackedStringArray(["Square %s" % _square])
	for part: Array in PARTS:
		var share: float = float(load_now[part[0]]) / part[2]
		_shown[part[0]].text = "%s %s" % [part[1], "%d%%" % roundi(share * 100.0) if part[0] == "triangles" else "%d/%d" % [load_now[part[0]], part[2]]]
		_shown[part[0]].add_theme_color_override(&"font_color", UiTheme.WORSE if share > 1.0 else (UiTheme.AMBER if share > NEARLY else UiTheme.DIM))
		lines.append("%s: %s of %s" % [part[1], grouped(load_now[part[0]]), grouped(part[2])])
	if weighing():
		lines.append("(still weighing %d kinds)" % _due.size())
	lines.append("A square over its limit fails `studio godot maps`.")
	tooltip_text = "\n".join(lines)

## 436000 as "436 000".
static func grouped(number: int) -> String:
	var text := str(number)
	var at := text.length() - 3
	while at > 0:
		text = text.insert(at, " ")
		at -= 3
	return text
