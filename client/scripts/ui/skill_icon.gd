extends Control
## A skill's small drawn picture on a 24 x 24 grid, until the art pass. Used by the Skills window and the XP pills.

const UiTheme := preload("res://scripts/ui/ui_theme.gd")
const SkillBook := preload("res://scripts/ui/skill_book.gd")
## The pictures there are. A skill's `data.icon` names one; "total" is the Skills window's own.
const DRAWN := ["pry_bar", "hammer", "hook", "pot", "blade", "fist", "shield", "cross", "sight", "brush", "tag", "total"]
const PLAIN := "plain"

var kind := ""
var color := UiTheme.TEXT

func _init(skill := "", px := 22.0, tint := UiTheme.TEXT) -> void:
	kind = skill
	color = tint
	custom_minimum_size = Vector2(px, px)
	size_flags_vertical = Control.SIZE_SHRINK_CENTER
	mouse_filter = Control.MOUSE_FILTER_IGNORE

## Which picture this is: the one content names for the skill, or the plain one.
func art() -> String:
	var named := "total" if kind == "Total" else SkillBook.icon(kind)
	return named if named in DRAWN else PLAIN

func _draw() -> void:
	var on := self
	on.draw_set_transform(Vector2.ZERO, 0.0, Vector2.ONE * custom_minimum_size.x / 24.0)
	match art():
		"pry_bar":  # a pry bar
			on.draw_polyline([Vector2(5, 20), Vector2(17, 8), Vector2(17, 4), Vector2(21, 4)], color, 2.5, true)
		"hammer":  # a hammer
			on.draw_line(Vector2(6, 20), Vector2(15, 10), color, 2.5, true)
			on.draw_line(Vector2(11, 5), Vector2(20, 13), color, 5.0, true)
		"hook":  # a hook
			on.draw_line(Vector2(14, 3), Vector2(14, 15), color, 2.0, true)
			on.draw_arc(Vector2(10, 15), 4.0, 0.0, PI, 12, color, 2.0, true)
			on.draw_line(Vector2(6, 15), Vector2(8, 12), color, 2.0, true)
		"blade":  # a blade
			on.draw_line(Vector2(5, 19), Vector2(19, 5), color, 2.5, true)
			on.draw_line(Vector2(6, 11), Vector2(13, 18), color, 2.0, true)
		"fist":  # a fist
			on.draw_rect(Rect2(6, 8, 12, 10), color, false, 2.5)
			on.draw_line(Vector2(10, 8), Vector2(10, 12), color, 2.0, true)
			on.draw_line(Vector2(14, 8), Vector2(14, 12), color, 2.0, true)
		"shield":  # a shield
			on.draw_polyline([Vector2(5, 5), Vector2(19, 5), Vector2(19, 13), Vector2(12, 20), Vector2(5, 13), Vector2(5, 5)], color, 2.0, true)
		"cross":  # a cross
			on.draw_line(Vector2(12, 4), Vector2(12, 20), color, 3.5, true)
			on.draw_line(Vector2(4, 12), Vector2(20, 12), color, 3.5, true)
		"sight":  # a sight
			on.draw_arc(Vector2(12, 12), 7.0, 0.0, TAU, 24, color, 2.0, true)
			for way: Vector2 in [Vector2.UP, Vector2.DOWN, Vector2.LEFT, Vector2.RIGHT]:
				on.draw_line(Vector2(12, 12) + way * 4.0, Vector2(12, 12) + way * 10.0, color, 2.0, true)
		"brush":  # a brush
			on.draw_line(Vector2(19, 4), Vector2(12, 12), color, 2.5, true)
			on.draw_line(Vector2(8, 10), Vector2(14, 16), color, 2.5, true)
			for bristle in 3:
				on.draw_line(Vector2(8 + bristle * 2.5, 11 + bristle * 2.5), Vector2(4 + bristle * 2.5, 15 + bristle * 2.5), color, 1.5, true)
		"tag":  # a marker tag
			on.draw_polyline([Vector2(5, 9), Vector2(12, 4), Vector2(19, 9), Vector2(19, 20), Vector2(5, 20), Vector2(5, 9)], color, 2.0, true)
			on.draw_circle(Vector2(12, 10), 2.0, color)
			on.draw_line(Vector2(9, 15), Vector2(15, 15), color, 2.0, true)
		"total":  # rising bars
			for step in 3:
				on.draw_rect(Rect2(4 + step * 6, 14 - step * 5, 4, 6 + step * 5), color)
		"pot":  # a pot
			on.draw_rect(Rect2(5, 11, 14, 9), color, false, 2.0)
			on.draw_line(Vector2(3, 9), Vector2(21, 9), color, 2.0, true)
			on.draw_line(Vector2(12, 4), Vector2(12, 7), color, 2.0, true)
		PLAIN:  # a diamond
			on.draw_polyline([Vector2(12, 4), Vector2(20, 12), Vector2(12, 20), Vector2(4, 12), Vector2(12, 4)], color, 2.0, true)
			on.draw_circle(Vector2(12, 12), 2.0, color)
	on.draw_set_transform(Vector2.ZERO)
