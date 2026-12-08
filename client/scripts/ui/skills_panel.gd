extends ScrollContainer
## The Skills window: each skill with its picture, level, XP left and a bar towards the next level, then the
## total. Hovering a skill gives its XP.

const UiTheme := preload("res://scripts/ui/ui_theme.gd")
const ICON := 22.0
const BAR := 3.0

var _list := VBoxContainer.new()
var _rows := {}  # skill name -> {row, level, level label, left label, progress}
var _total := 0
var _total_label: Label

func _init() -> void:
	theme = UiTheme.theme()
	theme_type_variation = &"Padded"
	horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	mouse_filter = Control.MOUSE_FILTER_PASS
	_list.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_list.add_theme_constant_override("separation", UiTheme.TIGHT)
	add_child(_list)

## `skills` as `GameConnection` lists them: `name`, `level`, `max`, `xp`, `floor`, `next` (0 at the top).
func show_skills(skills: Array) -> void:
	for child: Node in _list.get_children():
		_list.remove_child(child)
		child.queue_free()
	_rows.clear()
	_total = 0
	var highest := 0
	for skill: Dictionary in skills:
		_add_skill(skill)
		_total += skill.level
		highest += skill.max
	_add_total(highest)

func level_of(skill: String) -> int:
	return _rows[skill].level if _rows.has(skill) else 0

func level_text(skill: String) -> String:
	return _rows[skill].level_label.text if _rows.has(skill) else ""

func left_text(skill: String) -> String:
	return _rows[skill].left_label.text if _rows.has(skill) else ""

## How far through the current level, 0 to 1.
func progress_of(skill: String) -> float:
	return _rows[skill].progress if _rows.has(skill) else 0.0

func total() -> int:
	return _total

func total_text() -> String:
	return _total_label.text if _total_label else ""

func tip_of(skill: String) -> String:
	return _rows[skill].row.tooltip_text if _rows.has(skill) else ""

## Red at the start of a level, through amber, to green just before the next.
func bar_color(progress: float) -> Color:
	return Color.from_hsv(lerpf(0.0, 0.33, progress), 0.68, 0.78)

func _add_skill(skill: Dictionary) -> void:
	var progress := 1.0
	var left := "Max level"
	if skill.next > 0:
		progress = clampf(float(skill.xp - skill.floor) / float(skill.next - skill.floor), 0.0, 1.0)
		left = "To next level: %s XP" % _grouped(skill.next - skill.xp)

	var level := _label("%d/%d" % [skill.level, skill.max], UiTheme.AMBER)
	var left_label := _label(left, UiTheme.DIM)
	left_label.theme_type_variation = &"Note"
	left_label.clip_text = true
	var top := HBoxContainer.new()
	top.mouse_filter = Control.MOUSE_FILTER_IGNORE
	top.add_theme_constant_override("separation", UiTheme.GAP)
	top.add_child(_icon(skill.name))
	top.add_child(_line(skill.name, level))

	var row := VBoxContainer.new()
	row.mouse_filter = Control.MOUSE_FILTER_IGNORE
	row.add_theme_constant_override("separation", UiTheme.TIGHT)
	row.add_child(top)
	row.add_child(left_label)

	var bar := Control.new()
	bar.custom_minimum_size = Vector2(0, BAR)
	bar.mouse_filter = Control.MOUSE_FILTER_IGNORE
	bar.draw.connect(_paint_bar.bind(bar, progress))
	row.add_child(bar)

	var card := _card(row)
	card.tooltip_text = _tip(skill)
	_rows[skill.name] = {"row": card, "level": skill.level, "level_label": level, "left_label": left_label,
		"progress": progress}

func _add_total(highest: int) -> void:
	_total_label = _label("%d/%d" % [_total, highest], UiTheme.AMBER)
	var row := HBoxContainer.new()
	row.mouse_filter = Control.MOUSE_FILTER_IGNORE
	row.add_theme_constant_override("separation", UiTheme.GAP)
	row.add_child(_icon("Total"))
	row.add_child(_line("Total level", _total_label))
	_card(row)

## Sets `content` apart as one entry of the list.
func _card(content: Control) -> PanelContainer:
	var card := PanelContainer.new()
	card.theme_type_variation = &"Card"
	card.mouse_filter = Control.MOUSE_FILTER_PASS
	card.add_child(content)
	_list.add_child(card)
	return card

## A name on the left and a figure on the right.
func _line(text: String, figure: Label) -> HBoxContainer:
	var line := HBoxContainer.new()
	line.mouse_filter = Control.MOUSE_FILTER_IGNORE
	line.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	var name_label := _label(text, UiTheme.TEXT)
	name_label.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	name_label.clip_text = true
	line.add_child(name_label)
	line.add_child(figure)
	return line

func _label(text: String, color: Color) -> Label:
	var label := Label.new()
	label.text = text
	label.add_theme_color_override("font_color", color)
	return label

func _icon(kind: String) -> Control:
	var icon := Control.new()
	icon.custom_minimum_size = Vector2(ICON, ICON)
	icon.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	icon.mouse_filter = Control.MOUSE_FILTER_IGNORE
	icon.draw.connect(_paint.bind(icon, kind))
	return icon

func _paint_bar(on: Control, progress: float) -> void:
	on.draw_rect(Rect2(Vector2.ZERO, on.size), Color(0.0, 0.0, 0.0, 0.45))
	on.draw_rect(Rect2(Vector2.ZERO, Vector2(on.size.x * progress, on.size.y)), bar_color(progress))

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
		"Total":  # rising bars
			for step in 3:
				on.draw_rect(Rect2(4 + step * 6, 14 - step * 5, 4, 6 + step * 5), color)
		"Cooking":  # a pot
			on.draw_rect(Rect2(5, 11, 14, 9), color, false, 2.0)
			on.draw_line(Vector2(3, 9), Vector2(21, 9), color, 2.0, true)
			on.draw_line(Vector2(12, 4), Vector2(12, 7), color, 2.0, true)
	on.draw_set_transform(Vector2.ZERO)
