extends StyleBox
## A frame of several layers (`docs/design/ui-format.md`), drawn from the bottom up, or one that no box of the engine draws:
## a bar along one side, a dashed outline, or anything set in from the edge.

## `{box, inset, side, size}` for a layer that is a box, with `side` empty for one that fills the frame, or
## `{dash, width, color, inset}`.
var parts: Array[Dictionary] = []

func _draw(item: RID, whole: Rect2) -> void:
	for part in parts:
		var inset: Vector2 = part.inset
		var rect := whole.grow_individual(-inset.x, -inset.y, -inset.x, -inset.y)
		if part.has("dash"):
			_dashes(item, rect, part)
		else:
			part.box.draw(item, _strip(rect, part.side, part.size))

func _strip(rect: Rect2, side: String, thick: float) -> Rect2:
	match side:
		"top":
			return Rect2(rect.position, Vector2(rect.size.x, thick))
		"bottom":
			return Rect2(rect.position.x, rect.end.y - thick, rect.size.x, thick)
		"left":
			return Rect2(rect.position, Vector2(thick, rect.size.y))
		"right":
			return Rect2(rect.end.x - thick, rect.position.y, thick, rect.size.y)
	return rect

func _dashes(item: RID, rect: Rect2, part: Dictionary) -> void:
	var dash := maxf(part.dash, 1.0)
	for side: Array in [[rect.position, Vector2.RIGHT, rect.size.x], [rect.position + Vector2(0.0, rect.size.y), Vector2.RIGHT, rect.size.x],
			[rect.position, Vector2.DOWN, rect.size.y], [rect.position + Vector2(rect.size.x, 0.0), Vector2.DOWN, rect.size.y]]:
		var along := 0.0
		while along < side[2]:
			var from: Vector2 = side[0] + side[1] * along
			RenderingServer.canvas_item_add_line(item, from, from + side[1] * minf(dash, side[2] - along), part.color, part.width)
			along += dash * 2.0
