extends HBoxContainer
## Words on the left, and what the game says of them on the right.

const ToldLabel := preload("res://scripts/ui/widgets/told_label.gd")
## The least room for words that wrap.
const LEAST := 80.0

var words := Label.new()
var figure := ToldLabel.new(true)

func _init(text: String, wraps: bool) -> void:
	mouse_filter = Control.MOUSE_FILTER_PASS
	words.text = text
	words.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	if wraps:
		words.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
		words.custom_minimum_size.x = LEAST
	add_child(words)
	figure.text = "-"
	add_child(figure)
