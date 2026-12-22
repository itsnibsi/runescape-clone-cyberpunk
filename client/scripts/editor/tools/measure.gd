extends "res://scripts/editor/tools/tool.gd"
## Read a length off the map; it stays until the next click.

var _from := Vector2.ZERO
var _to := Vector2.ZERO
var _shown := false
var _down := false

## Corners and tile middles, whichever is nearer.
func _snapped() -> Vector2:
	return (mode.point * 2.0).round() / 2.0

func press(_event: InputEventMouseButton) -> void:
	_from = _snapped()
	_to = _from
	_shown = true
	_down = true

func motion() -> void:
	if _down:
		_to = _snapped()

func release() -> void:
	_down = false

func text() -> String:
	var d := (_to - _from).abs()
	return "%.1f m  (%.1f east, %.1f north, in tiles)" % [_from.distance_to(_to), d.x, d.y]

func draw(g: Gizmos, _ghosts: Array) -> void:
	if mode.cursor_ok and not _down:
		g.pin(_snapped(), Gizmos.MIRROR, 0.12)
	if not _shown:
		return
	g.pin(_from, Gizmos.MIRROR, 0.2)
	g.pin(_to, Gizmos.MIRROR, 0.2)
	g.ground_line(_from, _to, Gizmos.MIRROR, 0.1)
	g.label(g.at((_from + _to) / 2.0, 1.0), text(), Gizmos.MIRROR)

func hint() -> String:
	return "Drag: measure.  It stays until the next click."

func cancel() -> bool:
	var had := _shown
	_shown = false
	_down = false
	return had
