extends Control
## A window's content with a shade that can be drawn over it, saying why it is out of use for now. The content looks
## after refusing the clicks.

const UiTheme := preload("res://scripts/ui/ui_theme.gd")

var _shade := ColorRect.new()
var _words := Label.new()

func _init(content: Control) -> void:
	mouse_filter = Control.MOUSE_FILTER_PASS
	add_child(content)
	content.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	_shade.color = Color(0.02, 0.025, 0.03, 0.72)
	_shade.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_shade.visible = false
	add_child(_shade)
	_shade.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	_words.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	_words.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
	_words.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_words.add_theme_color_override(&"font_color", UiTheme.TEXT)
	_words.add_theme_color_override(&"font_outline_color", Color.BLACK)
	_words.add_theme_constant_override(&"outline_size", 4)
	_shade.add_child(_words)
	_words.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)

## Shade it with these words over it; "" clears.
func set_notice(text: String) -> void:
	_words.text = text
	_shade.visible = not text.is_empty()

func notice() -> String:
	return _words.text if _shade.visible else ""
