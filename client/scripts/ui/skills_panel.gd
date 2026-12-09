extends ScrollContainer
## The Skills window: health, which skill fights train, then a grid of the skills, each a picture with its level and a bar towards the next, then
## the total. Hovering a skill gives its level and XP.

const UiTheme := preload("res://scripts/ui/ui_theme.gd")
const ItemCounts := preload("res://scripts/item_counts.gd")
const SkillIcon := preload("res://scripts/ui/skill_icon.gd")
const ICON := 22.0
const TILE_ICON := 24.0
const COLUMNS := 4
const BAR := 3.0
## The skills a fight can train, in the server's order of combat styles.
const STYLES := ["Attack", "Strength", "Defence"]
## What each skill is for, said on hovering it.
const ABOUT := {
	"Salvaging": "Pull useful metal and parts out of what was thrown away.",
	"Fabrication": "Turn salvage into things at a workbench.",
	"Fishing": "Take food out of the water.",
	"Cooking": "Make a catch safe to eat. Higher levels burn less.",
	"Attack": "How often your hits land.",
	"Strength": "How hard your hits can be.",
	"Defence": "How often others miss you.",
	"Constitution": "Your health: 10 for each level. Trained by dealing damage.",
}

## A combat style was picked: an index into `STYLES`.
signal style_chosen(style: int)

var _list := VBoxContainer.new()
var _grid := GridContainer.new()
var _rows := {}  # skill name -> {row, level, level label, left label, progress}
var _total := 0
var _total_label: Label
var _health_label: Label
var _health := Vector2i(-1, -1)
var _styles: PanelContainer
var _style_buttons: Array[Button] = []
var _style_name: Label

func _init() -> void:
	theme = UiTheme.theme()
	theme_type_variation = &"Padded"
	horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	mouse_filter = Control.MOUSE_FILTER_PASS
	_list.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_list.add_theme_constant_override("separation", UiTheme.TIGHT)
	add_child(_list)
	_add_styles()

## `skills` as `GameConnection` lists them: `name`, `level`, `max`, `xp`, `floor`, `next` (0 at the top).
func show_skills(skills: Array) -> void:
	for child: Node in _list.get_children():
		if child == _styles:
			continue
		_list.remove_child(child)
		child.queue_free()
	_rows.clear()
	_total = 0
	_add_health()
	_list.move_child(_styles, -1)
	_grid = GridContainer.new()
	_grid.columns = COLUMNS
	_grid.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_grid.add_theme_constant_override("h_separation", UiTheme.TIGHT)
	_grid.add_theme_constant_override("v_separation", UiTheme.TIGHT)
	_list.add_child(_grid)
	for skill: Dictionary in skills:
		_add_skill(skill)
		_total += skill.level
	_add_total()

## Our health as `current` out of `max`, at the top of the window.
func show_health(current: int, max_health: int) -> void:
	_health = Vector2i(current, max_health)
	if _health_label != null:
		_health_label.text = health_text()

func health_text() -> String:
	return "%d/%d" % [_health.x, _health.y] if _health.y > 0 else "-"

func _add_health() -> void:
	_health_label = _label(health_text(), UiTheme.AMBER)
	var row := HBoxContainer.new()
	row.mouse_filter = Control.MOUSE_FILTER_IGNORE
	row.add_theme_constant_override("separation", UiTheme.GAP)
	row.add_child(_icon("Constitution"))
	row.add_child(_line("Health", _health_label))
	_card(row).tooltip_text = "Health
Eat food to get it back."

## Which style is in force; the server's word, or ours the moment a button is pressed.
func show_style(style: int) -> void:
	if style < 0 or style >= _style_buttons.size():
		return
	# Without signals the group does not let the others go by itself.
	for i in _style_buttons.size():
		_style_buttons[i].set_pressed_no_signal(i == style)
	_style_name.text = STYLES[style]

func chosen_style() -> int:
	for i in _style_buttons.size():
		if _style_buttons[i].button_pressed:
			return i
	return -1

func style_button(style: int) -> Button:
	return _style_buttons[style]

## Made once and kept, so a click is never lost to the window being redrawn after XP.
func _add_styles() -> void:
	var box := VBoxContainer.new()
	box.mouse_filter = Control.MOUSE_FILTER_IGNORE
	box.add_theme_constant_override("separation", UiTheme.TIGHT)
	# The name of the chosen one is written out: the buttons are too narrow for words.
	_style_name = _label(STYLES[0], UiTheme.AMBER)
	box.add_child(_line("Fights train", _style_name))
	var row := HBoxContainer.new()
	row.mouse_filter = Control.MOUSE_FILTER_IGNORE
	row.add_theme_constant_override("separation", UiTheme.TIGHT)
	box.add_child(row)
	var group := ButtonGroup.new()
	for i in STYLES.size():
		var button := Button.new()
		button.toggle_mode = true
		button.button_group = group
		button.custom_minimum_size = Vector2(0, TILE_ICON + 2 * UiTheme.TIGHT)
		var icon := _icon(STYLES[i])
		icon.mouse_filter = Control.MOUSE_FILTER_IGNORE
		var middle := CenterContainer.new()
		middle.mouse_filter = Control.MOUSE_FILTER_IGNORE
		middle.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
		middle.add_child(icon)
		button.add_child(middle)
		button.draw.connect(func() -> void: icon.modulate = UiTheme.AMBER if button.button_pressed else Color.WHITE)
		button.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		button.focus_mode = Control.FOCUS_NONE
		button.mouse_default_cursor_shape = Control.CURSOR_POINTING_HAND
		button.tooltip_text = "%s\n%s\nConstitution gains with it." % [STYLES[i], ABOUT[STYLES[i]]]
		button.pressed.connect(func() -> void:
			_style_name.text = STYLES[i]
			style_chosen.emit(i))
		row.add_child(button)
		_style_buttons.append(button)
	_style_buttons[0].set_pressed_no_signal(true)
	_styles = _card(box)

func level_of(skill: String) -> int:
	return _rows[skill].level if _rows.has(skill) else 0

func level_text(skill: String) -> String:
	return _rows[skill].level_label.text if _rows.has(skill) else ""

func left_text(skill: String) -> String:
	return _rows[skill].left if _rows.has(skill) else ""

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
		left = "To next level: %s XP" % ItemCounts.grouped(skill.next - skill.xp)

	# A tile: the picture, the level, and a thin bar towards the next one. The rest is in the tooltip.
	var level := _label(str(skill.level), UiTheme.AMBER)
	level.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	var icon := _icon(skill.name, TILE_ICON)
	icon.size_flags_horizontal = Control.SIZE_SHRINK_CENTER
	var tile := VBoxContainer.new()
	tile.mouse_filter = Control.MOUSE_FILTER_IGNORE
	tile.add_theme_constant_override("separation", UiTheme.TIGHT)
	tile.add_child(icon)
	tile.add_child(level)
	var bar := Control.new()
	bar.custom_minimum_size = Vector2(0, BAR)
	bar.mouse_filter = Control.MOUSE_FILTER_IGNORE
	bar.draw.connect(_paint_bar.bind(bar, progress))
	tile.add_child(bar)

	var card := PanelContainer.new()
	card.theme_type_variation = &"Card"
	card.mouse_filter = Control.MOUSE_FILTER_PASS
	card.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	card.mouse_default_cursor_shape = Control.CURSOR_ARROW
	card.add_child(tile)
	_grid.add_child(card)
	card.tooltip_text = _tip(skill)
	_rows[skill.name] = {"row": card, "level": skill.level, "level_label": level, "left": left,
		"progress": progress, "max": skill.max}

func _add_total() -> void:
	_total_label = _label(str(_total), UiTheme.AMBER)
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

func _icon(kind: String, px := ICON) -> Control:
	return SkillIcon.new(kind, px)

func _paint_bar(on: Control, progress: float) -> void:
	on.draw_rect(Rect2(Vector2.ZERO, on.size), Color(0.0, 0.0, 0.0, 0.45))
	on.draw_rect(Rect2(Vector2.ZERO, Vector2(on.size.x * progress, on.size.y)), bar_color(progress))

func _tip(skill: Dictionary) -> String:
	var text: String = "%s\n%s\nXP: %s" % [skill.name, ABOUT.get(skill.name, ""), ItemCounts.grouped(skill.xp)]
	if skill.next > 0:
		text += "\nNext level at: %s\nTo go: %s" % [ItemCounts.grouped(skill.next), ItemCounts.grouped(skill.next - skill.xp)]
	return text
