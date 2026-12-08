extends ScrollContainer
## The Skills window: each skill with its picture and level, and the total. Hovering a skill gives its XP.

const UiTheme := preload("res://scripts/ui/ui_theme.gd")
const ICON := 22.0

var _list := VBoxContainer.new()
var _rows := {}  # skill name -> {row, level label}
var _total := Label.new()

func _init() -> void:
	theme = UiTheme.theme()
	horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	mouse_filter = Control.MOUSE_FILTER_PASS
	_list.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_list.add_theme_constant_override("separation", 4)
	add_child(_list)
	_total.add_theme_color_override("font_color", UiTheme.DIM)

## `skills` as `GameConnection` lists them: `name`, `level`, `xp`, `floor`, `next`.
func show_skills(skills: Array) -> void:
	for child: Node in _list.get_children():
		_list.remove_child(child)
		if child != _total:
			child.queue_free()
	_rows.clear()
	var total := 0
	for skill: Dictionary in skills:
		var row := HBoxContainer.new()
		row.mouse_filter = Control.MOUSE_FILTER_STOP
		row.tooltip_text = _tip(skill)
		var icon := Control.new()
		icon.custom_minimum_size = Vector2(ICON, ICON)
		icon.mouse_filter = Control.MOUSE_FILTER_IGNORE
		icon.draw.connect(_paint.bind(icon, skill.name))
		var name_label := Label.new()
		name_label.text = skill.name
		name_label.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		name_label.clip_text = true
		var level := Label.new()
		level.text = str(skill.level)
		level.add_theme_color_override("font_color", UiTheme.AMBER)
		for part: Control in [icon, name_label, level]:
			row.add_child(part)
		_list.add_child(row)
		_rows[skill.name] = {"row": row, "level": skill.level}
		total += skill.level
	_total.text = "Total level: %d" % total
	_total.set_meta("total", total)
	_list.add_child(_total)

func level_of(skill: String) -> int:
	return _rows[skill].level if _rows.has(skill) else 0

func total() -> int:
	return _total.get_meta("total", 0)

func tip_of(skill: String) -> String:
	return _rows[skill].row.tooltip_text if _rows.has(skill) else ""

func _tip(skill: Dictionary) -> String:
	var text: String = "%s\nXP: %s" % [skill.name, _grouped(skill.xp)]
	if skill.next > 0:
		text += "\nNext level at: %s\nTo go: %s" % [_grouped(skill.next), _grouped(skill.next - skill.xp)]
	return text

## 14000000 as 14,000,000.
func _grouped(number: int) -> String:
	var digits := str(number)
	for at in range(digits.length() - 3, 0, -3):
		digits = digits.insert(at, ",")
	return digits

## A small drawn picture on a 24 x 24 grid, until the art pass.
func _paint(on: Control, skill: String) -> void:
	var color := UiTheme.TEXT
	on.draw_set_transform(Vector2.ZERO, 0.0, Vector2.ONE * ICON / 24.0)
	match skill:
		"Salvaging":  # a pry bar
			on.draw_polyline([Vector2(5, 20), Vector2(17, 8), Vector2(17, 4), Vector2(21, 4)], color, 2.5, true)
		"Fabrication":  # a hammer
			on.draw_line(Vector2(6, 20), Vector2(15, 10), color, 2.5, true)
			on.draw_line(Vector2(11, 5), Vector2(20, 13), color, 5.0, true)
		"Fishing":  # a hook
			on.draw_line(Vector2(14, 3), Vector2(14, 15), color, 2.0, true)
			on.draw_arc(Vector2(10, 15), 4.0, 0.0, PI, 12, color, 2.0, true)
			on.draw_line(Vector2(6, 15), Vector2(8, 12), color, 2.0, true)
		"Cooking":  # a pot
			on.draw_rect(Rect2(5, 11, 14, 9), color, false, 2.0)
			on.draw_line(Vector2(3, 9), Vector2(21, 9), color, 2.0, true)
			on.draw_line(Vector2(12, 4), Vector2(12, 7), color, 2.0, true)
	on.draw_set_transform(Vector2.ZERO)
