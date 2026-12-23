## A thin bar for a share of something: a dark track and a fill the width of `progress` (0 to 1).

const UiTheme := preload("res://scripts/ui/ui_theme.gd")

## Draw the track and fill over all of `on`; call it from `on`'s draw signal.
static func paint(on: Control, progress: float, color: Color) -> void:
	on.draw_rect(Rect2(Vector2.ZERO, on.size), UiTheme.ink("meter"))
	on.draw_rect(Rect2(Vector2.ZERO, Vector2(on.size.x * progress, on.size.y)), color)

## A bar `height` tall that fills the width it is given and ignores the mouse.
static func make(progress: float, color: Color, height: float) -> Control:
	var bar := Control.new()
	bar.custom_minimum_size = Vector2(0, height)
	bar.mouse_filter = Control.MOUSE_FILTER_IGNORE
	bar.draw.connect(func() -> void: paint(bar, progress, color))
	return bar
