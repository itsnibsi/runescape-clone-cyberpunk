extends VBoxContainer
## A small line graph for the dev view: a title with the top of its scale, a legend giving each line's latest value,
## and up to three lines of one unit against one scale.

const UiTheme := preload("res://scripts/ui/ui_theme.gd")
## Told apart by people with and without colour blindness, on the dark backing.
const COLORS := [Color("338ced"), Color("e76624"), Color("00a888")]
const HEIGHT := 40.0
const FONT_SIZE := 10

var _names: PackedStringArray
var _keep: int
var _least: float  # the scale is never smaller than this
var _unit: String
var _lines: Array = []  # one PackedFloat32Array per name
var _title := Label.new()
var _values: Array[Label] = []
var _plot := Control.new()
var _heading: String

func _init(heading: String, names: PackedStringArray, keep: int, least: float, unit: String) -> void:
	_heading = heading
	_names = names
	_keep = keep
	_least = least
	_unit = unit
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_theme_constant_override(&"separation", 0)
	add_child(_small(_title, UiTheme.DIM))
	var legend := HBoxContainer.new()
	legend.mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_child(legend)
	for i in names.size():
		_lines.append(PackedFloat32Array())
		var swatch := ColorRect.new()
		swatch.color = COLORS[i]
		swatch.custom_minimum_size = Vector2(8.0, 3.0)
		swatch.size_flags_vertical = Control.SIZE_SHRINK_CENTER
		swatch.mouse_filter = Control.MOUSE_FILTER_IGNORE
		legend.add_child(swatch)
		var value := Label.new()
		legend.add_child(_small(value, UiTheme.TEXT))
		_values.append(value)
	_plot.custom_minimum_size.y = HEIGHT
	_plot.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_plot.clip_contents = true
	_plot.draw.connect(_paint)
	add_child(_plot)

## One reading for each line.
func push(readings: Array) -> void:
	for i in _lines.size():
		var line: PackedFloat32Array = _lines[i]
		line.append(readings[i])
		if line.size() > _keep:
			line.remove_at(0)
		_lines[i] = line

## Write the latest values and draw.
func refresh() -> void:
	var top := _scale()
	_title.text = "%s, 0 to %s %s" % [_heading, _number(top), _unit]
	for i in _lines.size():
		var latest: float = _lines[i][-1] if not _lines[i].is_empty() else 0.0
		_values[i].text = "%s %s" % [_names[i], _number(latest)]
	_plot.queue_redraw()

func _scale() -> float:
	var top := _least
	for line: PackedFloat32Array in _lines:
		for value in line:
			top = maxf(top, value)
	return top

func _paint() -> void:
	var size := _plot.size
	_plot.draw_rect(Rect2(Vector2.ZERO, size), Color(0.0, 0.0, 0.0, 0.35))
	_plot.draw_line(Vector2(0.0, size.y / 2.0), Vector2(size.x, size.y / 2.0), Color(1.0, 1.0, 1.0, 0.08), 1.0)
	var top := _scale()
	for i in _lines.size():
		var line: PackedFloat32Array = _lines[i]
		if line.size() < 2:
			continue
		var points := PackedVector2Array()
		for n in line.size():
			var x := size.x * float(_keep - line.size() + n) / float(_keep - 1)
			points.append(Vector2(x, size.y - 1.0 - (size.y - 2.0) * line[n] / top))
		_plot.draw_polyline(points, COLORS[i], 1.5, true)

func _small(label: Label, color: Color) -> Label:
	label.add_theme_font_size_override(&"font_size", FONT_SIZE)
	label.add_theme_color_override(&"font_color", color)
	label.mouse_filter = Control.MOUSE_FILTER_IGNORE
	return label

static func _number(value: float) -> String:
	if value >= 100.0:
		return "%d" % roundi(value)
	return "%.1f" % value if value >= 10.0 else "%.2f" % value
