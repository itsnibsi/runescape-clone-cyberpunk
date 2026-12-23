extends Button
## A button that says which of a few is in force; a press goes on to the next.

## The player went on to this one.
signal chosen(index: int)

var picked := 0

var _titles: PackedStringArray
var _tips: PackedStringArray

func _init(titles: PackedStringArray, tips: PackedStringArray) -> void:
	_titles = titles
	_tips = tips
	focus_mode = Control.FOCUS_NONE
	mouse_default_cursor_shape = Control.CURSOR_POINTING_HAND
	pressed.connect(func() -> void:
		show_pick((picked + 1) % _titles.size())
		chosen.emit(picked))
	show_pick(0)

func show_pick(index: int) -> void:
	if index < 0 or index >= _titles.size():
		return
	picked = index
	text = _titles[index]
	if index < _tips.size():
		tooltip_text = _tips[index]
