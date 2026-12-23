extends Label
## A line whose words the game fills in. Unless it is `whole` it never asks for more width than it is given, and cut short
## says the rest on hover.

func _init(whole := false) -> void:
	if not whole:
		clip_text = true
		text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS
	mouse_filter = Control.MOUSE_FILTER_PASS

func _get_tooltip(_at: Vector2) -> String:
	var font := get_theme_font(&"font")
	var wide := font.get_string_size(text, HORIZONTAL_ALIGNMENT_LEFT, -1, get_theme_font_size(&"font_size")).x
	return text if wide > size.x else ""
