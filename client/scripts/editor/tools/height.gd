extends "res://scripts/editor/tools/tool.gd"
## Raise, lower, flatten and smooth the ground's corners, a quarter metre a step. Only the ground level has hills.

const REPEAT := 0.18
## Steps between neighbouring corners above which the slope is a cliff.
const CLIFF := 4

var action := "raise"
var _down := false
var _last := Vector2i.ZERO
var _target := 0
var _wait := 0.0

func _centre() -> Vector2i:
	return Vector2i(mode.point.round())

func _corners() -> Array[Vector2i]:
	var centre := _centre()
	var reach: int = mode.size / 2
	var out: Array[Vector2i] = []
	for dy in range(-reach, reach + 1):
		for dx in range(-reach, reach + 1):
			if Vector2(dx, dy).length() <= reach + 0.25:
				out.append(centre + Vector2i(dx, dy))
	return out

func press(_event: InputEventMouseButton) -> void:
	if state.level != 0:
		state.say("Only the ground level has heights", true)
		return
	_down = true
	_target = doc.corner_height(_centre())
	doc.begin("%s ground" % action.capitalize())
	_stroke()

func motion() -> void:
	if _down and _centre() != _last:
		_stroke()

func hold(delta: float) -> void:
	_wait -= delta
	if _down and _wait <= 0.0 and action != "flatten":
		_stroke()

func _stroke() -> void:
	_last = _centre()
	_wait = REPEAT
	var lower: bool = action == "lower" or (action == "raise" and mode.erasing())
	match action:
		"flatten":
			state.apply(doc.paint_height(_corners(), "set", _target))
		"smooth":
			state.apply(doc.paint_height(_corners(), "smooth", 0))
		_:
			state.apply(doc.paint_height(_corners(), "add", -1 if lower else 1))

func release() -> void:
	if _down:
		_down = false
		doc.commit()
		mode.view.flush()
		mode.heights_changed()

func draw(g: Gizmos, _ghosts: Array) -> void:
	if not mode.cursor_ok or state.level != 0:
		return
	var reach: int = mode.size / 2
	g.circle(Vector2(_centre()), reach + 0.5, Gizmos.CURSOR)
	for corner: Vector2i in _corners():
		var height: int = doc.corner_height(corner)
		var steep := false
		for step: Vector2i in Grid.EDGE_STEP:
			if absi(doc.corner_height(corner + step) - height) > CLIFF:
				steep = true
				g.ground_line(Vector2(corner), Vector2(corner + step), Gizmos.BAD)
		g.pin(Vector2(corner), Gizmos.BAD if steep else Gizmos.CURSOR, 0.08)
	g.label(g.at(Vector2(_centre()), 1.4), "%.2f m" % (doc.corner_height(_centre()) * 0.25))

func hint() -> String:
	if state.level != 0:
		return "Heights exist on the ground level only (PageUp / PageDown)."
	return "Hold: %s (size %d, [ ]).  X: lower instead of raise." % [action, mode.size]

func options() -> Control:
	var row := HBoxContainer.new()
	row.add_child(Kit.segment([["raise", "Raise", "A quarter metre a step"], ["lower", "Lower", "A quarter metre a step"],
		["flatten", "Flatten", "To the height first pressed on"], ["smooth", "Smooth", "Average with the neighbours"]],
		action, func(v: String) -> void: action = v))
	return row

func cancel() -> bool:
	if not _down:
		return false
	_down = false
	state.apply(doc.cancel())
	return true
