extends VBoxContainer
## Pages that share one place, and a button for each above them. Turning one never moves anything: the place is as big as
## the biggest page.

const UiTheme := preload("res://scripts/ui/ui_theme.gd")

## The player or the code turned to this page.
signal turned(page: int)

## The page on show.
var shown := 0

var _buttons: Array[Button] = []
var _place := Place.new()

## `gap` is between the buttons and the page, `least` the narrowest a button is.
func _init(titles: PackedStringArray, align := BoxContainer.ALIGNMENT_CENTER, gap: int = UiTheme.TIGHT, least := 0) -> void:
	add_theme_constant_override(&"separation", gap)
	var bar := HBoxContainer.new()
	bar.alignment = align
	bar.add_theme_constant_override(&"separation", UiTheme.TIGHT)
	add_child(bar)
	for title: String in titles:
		var button := Button.new()
		button.text = title
		button.custom_minimum_size.x = least
		button.toggle_mode = true
		button.focus_mode = Control.FOCUS_NONE
		button.set_pressed_no_signal(_buttons.is_empty())
		button.pressed.connect(show_page.bind(_buttons.size()))
		bar.add_child(button)
		_buttons.append(button)
	_place.size_flags_vertical = Control.SIZE_EXPAND_FILL
	add_child(_place)

## The next page, in the order of the titles.
func add_page(page: Control) -> void:
	page.visible = _place.get_child_count() == shown
	_place.add_child(page)

func show_page(index: int) -> void:
	shown = index
	for i in _buttons.size():
		_buttons[i].set_pressed_no_signal(i == index)
		_place.get_child(i).visible = i == index
	turned.emit(index)

func button(index: int) -> Button:
	return _buttons[index]

## Gives every child the same rectangle, and asks for room for the biggest, shown or not.
class Place extends Container:
	func _get_minimum_size() -> Vector2:
		var most := Vector2.ZERO
		for page: Control in get_children():
			most = most.max(page.get_combined_minimum_size())
		return most

	func _notification(what: int) -> void:
		if what == NOTIFICATION_SORT_CHILDREN:
			for page: Control in get_children():
				page.position = Vector2.ZERO
				page.size = size
