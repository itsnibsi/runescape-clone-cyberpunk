## The small drawn picture of each ability, until the art pass, on a 24 x 24 grid like the skill pictures.

const UiTheme := preload("res://scripts/ui/ui_theme.gd")
## The styles that colour an ability by its skill, so a bar can be read at a glance. Any other is an implant's.
const PLATES := {"Attack": "ability_attack", "Strength": "ability_strength", "Defence": "ability_defence",
	"Constitution": "ability_constitution", "Ranged": "ability_ranged"}

## What lies behind the picture of `def` in `box`: its skill's colour, and a pip for a threshold or two for an ultimate.
static func plate(on: CanvasItem, def: Dictionary, box: Rect2, strength: float) -> void:
	var color := UiTheme.ink(PLATES.get(def.get("skill", ""), "ability_implant"))
	on.draw_rect(box, Color(color, 0.3 * strength))
	on.draw_rect(Rect2(box.position.x, box.end.y - 3.0, box.size.x, 3.0), Color(color, 0.85 * strength))
	var cost: int = def.get("cost", 0)
	var pips := 2 if cost >= 100 else (1 if cost >= 50 else 0)
	for i in pips:
		on.draw_circle(Vector2(box.get_center().x + (i - (pips - 1) / 2.0) * 8.0, box.end.y - 7.0), 2.5,
			Color(UiTheme.ink("ability_pip"), strength))

## Draw the ability `key` in a square of `side` pixels at `at`.
static func draw(on: CanvasItem, key: String, at: Vector2, side: float, color: Color) -> void:
	on.draw_set_transform(at, 0.0, Vector2.ONE * side / 24.0)
	match key:
		"ability.haymaker":  # a fist swung wide
			on.draw_arc(Vector2(12, 14), 9.0, PI * 0.95, PI * 1.75, 16, color, 2.0, true)
			on.draw_rect(Rect2(13, 6, 8, 8), color)
		"ability.jab":  # a straight point
			on.draw_line(Vector2(3, 12), Vector2(19, 12), color, 2.5, true)
			on.draw_colored_polygon([Vector2(22, 12), Vector2(15, 7), Vector2(15, 17)], color)
		"ability.one_two":  # two blows
			on.draw_rect(Rect2(4, 5, 7, 7), color)
			on.draw_rect(Rect2(13, 12, 7, 7), color)
		"ability.gash":  # a cut and a drop
			on.draw_line(Vector2(4, 4), Vector2(17, 15), color, 2.5, true)
			on.draw_circle(Vector2(17, 19), 3.0, color)
		"ability.brace":  # a shield
			on.draw_polyline([Vector2(5, 5), Vector2(19, 5), Vector2(19, 13), Vector2(12, 20), Vector2(5, 13),
				Vector2(5, 5)], color, 2.5, true)
		"ability.hobble":  # a leg and a strike across it
			on.draw_polyline([Vector2(9, 3), Vector2(9, 18), Vector2(16, 18)], color, 3.0, true)
			on.draw_line(Vector2(3, 15), Vector2(18, 8), color, 2.0, true)
		"ability.sledge":  # a hammer head coming down
			on.draw_line(Vector2(6, 21), Vector2(14, 10), color, 2.5, true)
			on.draw_line(Vector2(9, 4), Vector2(21, 13), color, 6.0, true)
		"ability.second_wind":  # a cross in a turning arrow
			on.draw_arc(Vector2(12, 12), 9.0, -PI * 0.3, PI * 1.4, 20, color, 2.0, true)
			on.draw_line(Vector2(12, 8), Vector2(12, 16), color, 3.0, true)
			on.draw_line(Vector2(8, 12), Vector2(16, 12), color, 3.0, true)
		"ability.clamp":  # two jaws closed on a bar
			on.draw_polyline([Vector2(18, 4), Vector2(6, 4), Vector2(6, 10), Vector2(11, 10)], color, 2.5, true)
			on.draw_polyline([Vector2(18, 20), Vector2(6, 20), Vector2(6, 14), Vector2(11, 14)], color, 2.5, true)
			on.draw_line(Vector2(9, 12), Vector2(22, 12), color, 3.0, true)
		"ability.double_tap":  # two nails in flight
			for y: float in [8.0, 16.0]:
				on.draw_line(Vector2(4, y), Vector2(19, y), color, 2.0, true)
				on.draw_line(Vector2(4, y - 3.0), Vector2(4, y + 3.0), color, 2.0, true)
		"ability.pin":  # a nail through a boot
			on.draw_line(Vector2(12, 2), Vector2(12, 21), color, 2.5, true)
			on.draw_line(Vector2(8, 3), Vector2(16, 3), color, 2.5, true)
			on.draw_polyline([Vector2(5, 12), Vector2(5, 19), Vector2(20, 19)], color, 2.0, true)
		"ability.shove":  # an open hand and what it pushes back
			on.draw_rect(Rect2(4, 6, 5, 12), color)
			on.draw_line(Vector2(11, 12), Vector2(17, 12), color, 2.5, true)
			on.draw_line(Vector2(20, 4), Vector2(20, 20), color, 3.0, true)
		"ability.sweep":  # a swing all the way round
			on.draw_arc(Vector2(12, 12), 8.5, PI * 0.1, PI * 1.75, 24, color, 3.0, true)
			on.draw_circle(Vector2(12, 12), 2.5, color)
			on.draw_colored_polygon([Vector2(22, 10), Vector2(15, 7), Vector2(20, 2)], color)
		_:
			on.draw_circle(Vector2(12, 12), 6.0, color, false, 2.0, true)
	on.draw_set_transform(Vector2.ZERO)
