extends ScrollContainer
## The Character window: how you fare in a fight, what your fights train, and the time you have put in.

const UiTheme := preload("res://scripts/ui/ui_theme.gd")
const Card := preload("res://scripts/ui/widgets/card.gd")
const Text := preload("res://scripts/ui/widgets/text.gd")

## In the server's order of combat styles.
const STYLES := ["Attack", "Strength", "Defence", "Controlled"]
const ABOUT := [
	"Fights train Attack: how often your hits land.",
	"Fights train Strength: how hard your hits can be.",
	"Fights train Defence: how often others miss you.",
	"Fights train Attack, Strength and Defence, a third each.",
]
## The life record: the var each line is counted in, and what it is called. In the order shown.
const RECORD := [
	["var.record_gathered", "Things gathered"],
	["var.record_made", "Things made"],
	["var.record_felled", "Creatures put down"],
	["var.record_knocked_out", "Times you woke at the clinic"],
]
const FIGURES := ["Combat level", "Health", "Max hit", "Accuracy", "Armour", "Time played"]

## A combat style was picked: an index into `STYLES`.
signal style_chosen(style: int)

var _list := VBoxContainer.new()
var _values := {}  # figure -> Label
var _style_buttons: Array[Button] = []
var _record := {}  # var key -> Label

func _init() -> void:
	theme = UiTheme.theme()
	theme_type_variation = &"Padded"
	horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	mouse_filter = Control.MOUSE_FILTER_PASS
	_list.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_list.add_theme_constant_override("separation", UiTheme.TIGHT)
	add_child(_list)
	var figures := VBoxContainer.new()
	figures.mouse_filter = Control.MOUSE_FILTER_IGNORE
	for figure: String in FIGURES:
		var row := HBoxContainer.new()
		row.mouse_filter = Control.MOUSE_FILTER_IGNORE
		var name_label := _label(figure, UiTheme.TEXT)
		name_label.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		row.add_child(name_label)
		_values[figure] = _label("-", UiTheme.AMBER)
		row.add_child(_values[figure])
		figures.add_child(row)
	_card(figures)
	_add_styles()
	_add_record()

func _add_record() -> void:
	var box := VBoxContainer.new()
	box.mouse_filter = Control.MOUSE_FILTER_IGNORE
	box.add_child(_label("Your life so far", UiTheme.TEXT))
	for line: Array in RECORD:
		var row := HBoxContainer.new()
		row.mouse_filter = Control.MOUSE_FILTER_IGNORE
		var name_label := _label(line[1], UiTheme.TEXT)
		name_label.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		name_label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
		name_label.custom_minimum_size.x = 80
		row.add_child(name_label)
		_record[line[0]] = _label("0", UiTheme.AMBER)
		row.add_child(_record[line[0]])
		box.add_child(row)
	_card(box)

## Takes what it wants from vars as the server sends them: `values` by id, `id_of` giving a key's id.
func show_record(values: Dictionary, id_of: Callable) -> void:
	for key: String in _record:
		var id: int = id_of.call(key)
		if values.has(id):
			_record[key].text = str(values[id])

func recorded(key: String) -> String:
	return _record[key].text

## `figures` as `ContentLibrary.combat_figures` gives them.
func show_figures(figures: Dictionary) -> void:
	_values["Combat level"].text = str(figures.level)
	_values["Max hit"].text = str(figures.max_hit)
	_values["Accuracy"].text = "+%d" % figures.accuracy
	_values["Armour"].text = "+%d" % figures.armour

func show_health(current: int, max_health: int) -> void:
	_values["Health"].text = "%d/%d" % [current, max_health]

func show_playtime(minutes: int) -> void:
	@warning_ignore("integer_division")
	_values["Time played"].text = "%d h %d min" % [minutes / 60, minutes % 60] if minutes >= 60 else "%d min" % minutes

func figure(name_of: String) -> String:
	return _values[name_of].text

## Which style is in force; the server's word, or ours the moment a button is pressed.
func show_style(style: int) -> void:
	if style < 0 or style >= _style_buttons.size():
		return
	# Without signals the group does not let the others go by itself.
	for i in _style_buttons.size():
		_style_buttons[i].set_pressed_no_signal(i == style)

func chosen_style() -> int:
	for i in _style_buttons.size():
		if _style_buttons[i].button_pressed:
			return i
	return -1

func style_button(style: int) -> Button:
	return _style_buttons[style]

func _add_styles() -> void:
	var box := VBoxContainer.new()
	box.mouse_filter = Control.MOUSE_FILTER_IGNORE
	box.add_theme_constant_override("separation", UiTheme.TIGHT)
	box.add_child(_label("Fighting style", UiTheme.TEXT))
	var grid := GridContainer.new()
	grid.columns = 2
	grid.mouse_filter = Control.MOUSE_FILTER_IGNORE
	grid.add_theme_constant_override("h_separation", UiTheme.TIGHT)
	grid.add_theme_constant_override("v_separation", UiTheme.TIGHT)
	box.add_child(grid)
	var group := ButtonGroup.new()
	for i in STYLES.size():
		var button := Button.new()
		button.text = STYLES[i]
		button.toggle_mode = true
		button.button_group = group
		button.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		button.focus_mode = Control.FOCUS_NONE
		button.mouse_default_cursor_shape = Control.CURSOR_POINTING_HAND
		button.tooltip_text = ABOUT[i] + "\nConstitution gains with it."
		button.pressed.connect(func() -> void: style_chosen.emit(i))
		grid.add_child(button)
		_style_buttons.append(button)
	_style_buttons[0].set_pressed_no_signal(true)
	_card(box)

func _card(content: Control) -> void:
	_list.add_child(Card.make(content))

func _label(text: String, color: Color) -> Label:
	return Text.label(text, color, UiTheme.FONT_SMALL)
