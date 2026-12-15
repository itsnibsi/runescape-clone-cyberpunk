## Words in a colour, and the amber heading over a group of settings.

const UiTheme := preload("res://scripts/ui/ui_theme.gd")

## A label in `color`; `size` 0 leaves the theme's size.
static func label(text: String, color: Color, size := 0) -> Label:
	var label := Label.new()
	label.text = text
	label.add_theme_color_override(&"font_color", color)
	if size > 0:
		label.add_theme_font_size_override(&"font_size", size)
	return label

static func heading(text: String) -> Label:
	return label(text, UiTheme.AMBER)
