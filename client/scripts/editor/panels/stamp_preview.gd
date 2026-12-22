extends Control
## A clip seen from above: its ground, its walls as lines on their edges, the rest as footprints.

const UiTheme := preload("res://scripts/ui/ui_theme.gd")
const SURFACES := {"d": Color("5a4a36"), "g": Color("66635b"), "c": Color("8a877f"), "a": Color("3b3c42"), "p": Color("74777c"), "m": Color("3c5232"), "w": Color("2c4a5c")}

var clip: Dictionary = {}
var catalogue: RefCounted

func show_clip(value: Dictionary) -> void:
	clip = value
	queue_redraw()

func _draw() -> void:
	draw_rect(Rect2(Vector2.ZERO, size), UiTheme.SCREEN)
	if clip.is_empty() or catalogue == null:
		return
	var tiles := Vector2(maxf(clip.size[0], 1), maxf(clip.size[1], 1))
	var unit := minf((size.x - 12.0) / tiles.x, (size.y - 12.0) / tiles.y)
	unit = minf(unit, 24.0)
	var origin := (size - tiles * unit) / 2.0
	# North is up: a tile's y counts from the south.
	var corner := func(x: float, y: float) -> Vector2: return origin + Vector2(x, tiles.y - y) * unit
	var rows: Array = clip.get("ground", [])
	for r in rows.size():
		for x in rows[r].length():
			if SURFACES.has(rows[r][x]):
				draw_rect(Rect2(origin + Vector2(x, r) * unit, Vector2(unit, unit)), SURFACES[rows[r][x]])
	draw_rect(Rect2(origin, tiles * unit), UiTheme.STEEL, false, 1.0)
	for o: Dictionary in clip.get("objects", []):
		var def: Dictionary = catalogue.find(o.key)
		var rot := posmod(int(o.get("rot", 0)), 4)
		if def.get("wall", false):
			var x := float(o.dx)
			var y := float(o.dy)
			var ends: Array = [[Vector2(x, y + 1), Vector2(x + 1, y + 1)], [Vector2(x, y), Vector2(x, y + 1)],
				[Vector2(x, y), Vector2(x + 1, y)], [Vector2(x + 1, y), Vector2(x + 1, y + 1)]]
			draw_line(corner.call(ends[rot][0].x, ends[rot][0].y), corner.call(ends[rot][1].x, ends[rot][1].y),
				UiTheme.TEXT if def.get("blocks_walk", true) else UiTheme.AMBER, maxf(unit * 0.15, 1.5))
			continue
		var w := int(def.get("width", 1))
		var l := int(def.get("length", 1))
		var far := Vector2i([Vector2i(w - 1, l - 1), Vector2i(-(l - 1), w - 1), Vector2i(-(w - 1), -(l - 1)), Vector2i(l - 1, -(w - 1))][rot])
		var low := Vector2i(o.dx, o.dy) + far.min(Vector2i.ZERO)
		var high := Vector2i(o.dx, o.dy) + far.max(Vector2i.ZERO) + Vector2i.ONE
		var at: Vector2 = corner.call(low.x, high.y)
		draw_rect(Rect2(at, Vector2(high - low) * unit).grow(-1.0), Color(UiTheme.LABEL, 0.5))
	for n: Dictionary in clip.get("npcs", []):
		draw_circle(corner.call(n.dx + 0.5, n.dy + 0.5), maxf(unit * 0.3, 2.0), UiTheme.NAME_NPC)
	for item: Dictionary in clip.get("items", []):
		draw_circle(corner.call(item.dx + 0.5, item.dy + 0.5), maxf(unit * 0.2, 1.5), UiTheme.NAME_ITEM)
