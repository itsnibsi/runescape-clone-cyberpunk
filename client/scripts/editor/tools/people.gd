extends "res://scripts/editor/tools/select.gd"
## People and items: with one in the brush a click puts it down; otherwise people are selected and routed as with the
## select tool. "Set spawn" moves where a new character starts.

const Place := preload("res://scripts/editor/tools/place.gd")

var _placing: Place
var _spawning := false
var _spawn: Variant = null  # the last one set here: the document cannot be asked for it

func _init(editor: Node3D) -> void:
	super(editor)
	_placing = Place.new(editor)

func _held() -> bool:
	return state.brush.get("kind", "") in ["npc", "item"]

func press(event: InputEventMouseButton) -> void:
	if _spawning:
		_spawning = false
		if state.apply(doc.set_spawn(mode.cursor)):
			_spawn = mode.cursor
			state.say("New characters now start here")
	elif _held():
		_placing.press(event)
	else:
		super(event)

func motion() -> void:
	if _held():
		_placing.motion()
	else:
		super()

func release() -> void:
	if _held():
		_placing.release()
	else:
		super()

func draw(g: Gizmos, ghosts: Array) -> void:
	if _spawn != null and state.level == 0:
		g.pin(Vector2(_spawn) + Vector2(0.5, 0.5), Gizmos.GOOD, 0.4)
		g.label(g.at(Vector2(_spawn) + Vector2(0.5, 0.5), 1.6), "spawn", Gizmos.GOOD)
	if _spawning and mode.cursor_ok:
		g.pin(Vector2(mode.cursor) + Vector2(0.5, 0.5), Gizmos.GOOD, 0.4)
	elif _held():
		_placing.draw(g, ghosts)
	else:
		super(g, ghosts)

func hint() -> String:
	if _spawning:
		return "Click: new characters start here."
	if _held():
		return "Click: put them here.  Esc: drop, then click a person to edit their route."
	if _person().is_empty():
		return "Pick a person or item in the palette, or click someone to edit how they move."
	return super()

func options() -> Control:
	var row := HBoxContainer.new()
	row.add_child(Kit.button("Set spawn", "Where a new character starts", func() -> void:
		state.clear_brush()
		_spawning = true))
	row.add_child(Kit.button("Route (P)", "Click the stops the chosen person walks between", func() -> void: start_route()))
	return row

func cancel() -> bool:
	if _spawning:
		_spawning = false
		return true
	return super()
