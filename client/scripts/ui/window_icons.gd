## The small drawn picture for each window, shown on tabs until the art pass.

## Draw `id`'s picture in a square of `side` pixels at `at`. Shapes are laid out on a 24 x 24 grid.
static func draw(on: CanvasItem, id: String, at: Vector2, side: float, color: Color) -> void:
	on.draw_set_transform(at, 0.0, Vector2.ONE * side / 24.0)
	match id:
		"minimap":
			on.draw_arc(Vector2(12, 12), 8.0, 0.0, TAU, 24, color, 2.0, true)
			on.draw_colored_polygon([Vector2(12, 5), Vector2(16, 14), Vector2(8, 14)], color)
		"messages":
			on.draw_rect(Rect2(4, 5, 16, 11), color, false, 2.0)
			on.draw_colored_polygon([Vector2(7, 16), Vector2(12, 16), Vector2(7, 21)], color)
		"inventory":
			on.draw_rect(Rect2(4, 9, 16, 12), color, false, 2.0)
			on.draw_arc(Vector2(12, 9), 5.0, PI, TAU, 16, color, 2.0, true)
		"equipment":
			on.draw_circle(Vector2(12, 6), 4.0, color)
			on.draw_polyline([Vector2(4, 21), Vector2(6, 13), Vector2(12, 11), Vector2(18, 13), Vector2(20, 21)],
				color, 2.0, true)
		"character":
			on.draw_circle(Vector2(12, 8), 5.0, color, false, 2.0, true)
			on.draw_arc(Vector2(12, 24), 9.0, PI * 1.15, PI * 1.85, 16, color, 2.0, true)
		"combat":
			# Two blades crossed, each with its guard.
			for way: float in [1.0, -1.0]:
				var at_way := func(x: float, y: float) -> Vector2: return Vector2(12.0 + (x - 12.0) * way, y)
				on.draw_line(at_way.call(4, 3), at_way.call(18, 19), color, 2.0, true)
				on.draw_line(at_way.call(18, 13), at_way.call(12, 19), color, 2.0, true)
		"abilities":
			on.draw_colored_polygon([Vector2(13, 2), Vector2(6, 13), Vector2(11, 13), Vector2(9, 22),
				Vector2(18, 9), Vector2(13, 9)], color)
		"journal":
			on.draw_rect(Rect2(5, 3, 14, 18), color, false, 2.0)
			for line in 3:
				on.draw_rect(Rect2(8, 7 + line * 4, 8, 2), color)
		"tracker":
			# A pin: a head on a point.
			on.draw_circle(Vector2(12, 9), 5.0, color, false, 2.0, true)
			on.draw_line(Vector2(12, 14), Vector2(12, 21), color, 2.0)
		"lock":
			on.draw_rect(Rect2(6, 11, 12, 9), color)
			on.draw_arc(Vector2(12, 11), 4.5, PI, TAU, 16, color, 2.0, true)
		"unlock":
			on.draw_rect(Rect2(6, 11, 12, 9), color)
			on.draw_arc(Vector2(12, 6), 4.5, PI, TAU, 16, color, 2.0, true)
			on.draw_line(Vector2(7.5, 6), Vector2(7.5, 11), color, 2.0)
		"options":
			# A cog: a ring with four teeth.
			on.draw_arc(Vector2(12, 12), 6.0, 0.0, TAU, 24, color, 2.5, true)
			for tooth in 4:
				var along := Vector2.from_angle(tooth * PI / 2.0)
				on.draw_line(Vector2(12, 12) + along * 7.0, Vector2(12, 12) + along * 11.0, color, 3.0)
		"skills":
			for bar: Rect2 in [Rect2(4, 13, 4, 8), Rect2(10, 8, 4, 13), Rect2(16, 3, 4, 18)]:
				on.draw_rect(bar, color)
	on.draw_set_transform(Vector2.ZERO)
