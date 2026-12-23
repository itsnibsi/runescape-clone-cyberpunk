extends OptionButton
## A choice of which only the one in force shows, with the rest in a list under it.

## The player chose this one.
signal chosen(index: int)

var picked: int:
	get:
		return selected

func _init(titles: PackedStringArray) -> void:
	focus_mode = Control.FOCUS_NONE
	for title: String in titles:
		add_item(title)
	item_selected.connect(chosen.emit)

func show_pick(index: int) -> void:
	if index >= 0 and index < item_count:
		select(index)
