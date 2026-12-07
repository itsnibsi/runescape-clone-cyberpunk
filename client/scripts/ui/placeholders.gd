extends Control
## An empty panel of slots that scales to its window: stands in for the inventory and the skills until step 10.

const SLOT := Color(0.0, 0.0, 0.0, 0.28)
const EDGE := Color(1.0, 1.0, 1.0, 0.055)
const GAP := 2.0

var _columns := 1
var _rows := 1

func _init(columns: int, rows: int) -> void:
	_columns = columns
	_rows = rows
	mouse_filter = Control.MOUSE_FILTER_PASS
	resized.connect(queue_redraw)

func _draw() -> void:
	var cell := floorf(minf(size.x / _columns, size.y / _rows))
	var from := ((size - Vector2(_columns, _rows) * cell) / 2.0).floor()
	for column in _columns:
		for row in _rows:
			var slot := Rect2(from + Vector2(column, row) * cell, Vector2(cell, cell)).grow(-GAP)
			draw_rect(slot, SLOT)
			draw_rect(slot, EDGE, false, 1.0)
