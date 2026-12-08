extends Control
## XP gains: each rises and fades beside the minimap.

const UiTheme := preload("res://scripts/ui/ui_theme.gd")
const FONT_SIZE := 15
const SECONDS := 1.8
const RISE := 46.0
const LINE := 18.0

func _init() -> void:
	set_anchors_preset(Control.PRESET_FULL_RECT)
	mouse_filter = Control.MOUSE_FILTER_IGNORE

## `corner` is where the line's right end starts.
func add(skill: String, amount: int, corner: Vector2) -> void:
	var label := Label.new()
	label.text = "+%d %s" % [amount, skill]
	label.mouse_filter = Control.MOUSE_FILTER_IGNORE
	label.add_theme_font_size_override("font_size", FONT_SIZE)
	label.add_theme_color_override("font_color", UiTheme.AMBER)
	label.add_theme_color_override("font_outline_color", UiTheme.OUTLINE)
	label.add_theme_constant_override("outline_size", 5)
	add_child(label)
	# Below any still rising, so two at once do not overlap.
	var at := corner + Vector2(-label.get_minimum_size().x, RISE + LINE * (get_child_count() - 1))
	label.position = at
	var tween := label.create_tween()
	tween.tween_property(label, "position:y", at.y - RISE, SECONDS)
	tween.parallel().tween_property(label, "modulate:a", 0.0, SECONDS * 0.4).set_delay(SECONDS * 0.6)
	tween.tween_callback(label.queue_free)

## What is rising now, oldest first.
func texts() -> Array:
	return get_children().map(func(l: Label) -> String: return l.text)
