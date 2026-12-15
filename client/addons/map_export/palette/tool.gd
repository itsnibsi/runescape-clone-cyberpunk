@tool
extends RefCounted
## Turns mouse input in the 3D view into undoable map nodes, with a preview under the cursor.

const Dock := preload("res://addons/map_export/palette/dock.gd")
const Ops := preload("res://addons/map_export/palette/ops.gd")
const Templates := preload("res://addons/map_export/palette/templates.gd")
const Catalogue := preload("res://addons/map_export/catalogue.gd")
const Models := preload("res://scripts/models.gd")
const TileSpace := preload("res://scripts/tile_space.gd")
const MapArea := preload("res://addons/map_export/nodes/map_area.gd")

var dock: Dock
var undo: EditorUndoRedoManager

var _rot := 0
var _point := Vector3.ZERO
var _drag_from: Variant = null
var _preview: Node3D

## Returns whether the event was used (and the editor should not also act on it).
func input(camera: Camera3D, event: InputEvent) -> bool:
	var area := _area()
	if area == null:
		clear_preview()
		return false
	if dock.mode() == Dock.Mode.SELECT:
		clear_preview()
		return false
	if event is InputEventKey and event.pressed and not event.echo:
		if event.keycode == KEY_ESCAPE:
			dock.turn_off()
			clear_preview()
			return true
		if event.keycode == KEY_R and (dock.mode() == Dock.Mode.PLACE or dock.mode() == Dock.Mode.STAMP):
			_rot = (_rot + 1) % 4
			_show_preview(area)
			return true
		return false
	if not event is InputEventMouse:
		return false
	var hit: Variant = Plane(Vector3.UP, 0.0).intersects_ray(
		camera.project_ray_origin(event.position), camera.project_ray_normal(event.position))
	if hit == null:
		return false
	_point = hit
	if event is InputEventMouseMotion:
		_show_preview(area)
		return false  # the camera still orbits and pans
	if event is InputEventMouseButton and event.button_index == MOUSE_BUTTON_LEFT:
		if event.pressed:
			_drag_from = _point
		elif _drag_from != null:
			_commit(area, _drag_from, _point)
			_drag_from = null
		_show_preview(area)
		return true
	return false

func clear_preview() -> void:
	if is_instance_valid(_preview):
		_preview.free()
	_preview = null

func _area() -> Node3D:
	var root := EditorInterface.get_edited_scene_root()
	return root as Node3D if root != null and root.get_script() == MapArea else null

## `{tile, rot}` for everything a drag (or a click) would place.
func _placements(from: Vector3, to: Vector3) -> Array:
	if dock.mode() == Dock.Mode.WALL:
		return Ops.wall_run(from, to)
	return [{"tile": TileSpace.to_tile(to), "rot": _rot}]

## A ghost of what would be placed. It has no owner, so it is never saved or exported.
func _show_preview(area: Node3D) -> void:
	clear_preview()
	var from: Vector3 = _drag_from if _drag_from != null else _point
	_preview = Node3D.new()
	if dock.mode() == Dock.Mode.ERASE:
		if _drag_from == null:
			return
		var box := Ops.new_ground("grass", Ops.rect(from, _point))
		box.position.y = 0.05
		_preview.add_child(box)
		area.add_child(_preview, false, Node.INTERNAL_MODE_BACK)
		return
	if dock.mode() == Dock.Mode.CAPTURE:
		var frame := Ops.new_ground("grass", Ops.rect(from, _point))
		frame.position.y = 0.05
		_preview.add_child(frame)
	elif dock.mode() == Dock.Mode.STAMP:
		var template := dock.selected_template()
		if template.is_empty():
			return
		for placement: Dictionary in Templates.placements(template, TileSpace.to_tile(_point), _rot):
			var holder := Node3D.new()
			holder.position = TileSpace.to_world(Vector2(placement.tile), 0.02)
			holder.rotation.y = placement.rot * PI / 2.0
			holder.add_child(Models.instance(Catalogue.model_of(placement.key)))
			_preview.add_child(holder)
	elif dock.mode() == Dock.Mode.GROUND:
		var ground := Ops.new_ground(dock.selected_surface(), Ops.rect(from, _point))
		ground.position.y = 0.05
		_preview.add_child(ground)
	else:
		var key := dock.selected_key()
		if key.is_empty():
			return
		for placement: Dictionary in _placements(from, _point):
			var model := Models.instance(Catalogue.model_of(key))
			var holder := Node3D.new()
			holder.position = TileSpace.to_world(Vector2(placement.tile), 0.02)
			holder.rotation.y = placement.rot * PI / 2.0
			holder.add_child(model)
			_preview.add_child(holder)
	area.add_child(_preview, false, Node.INTERNAL_MODE_BACK)

func _commit(area: Node3D, from: Vector3, to: Vector3) -> void:
	clear_preview()
	if dock.mode() == Dock.Mode.ERASE:
		_erase(area, from, to)
		return
	if dock.mode() == Dock.Mode.CAPTURE:
		_capture(area, from, to)
		return
	var folder_name := "Ground"
	var nodes: Array = []
	if dock.mode() == Dock.Mode.STAMP:
		var template := dock.selected_template()
		if template.is_empty():
			return
		folder_name = "Templates"
		nodes = Ops.new_placed(area, Templates.placements(template, TileSpace.to_tile(to), _rot))
	elif dock.mode() == Dock.Mode.GROUND:
		nodes = [Ops.new_ground(dock.selected_surface(), Ops.rect(from, to))]
	else:
		var key := dock.selected_key()
		if key.is_empty():
			return
		folder_name = str(Catalogue.library().object(key).category).to_pascal_case()
		nodes = Ops.new_objects(area, key, _placements(from, to))
	if nodes.is_empty():
		return
	undo.create_action("Map palette: place", UndoRedo.MERGE_DISABLE, area)
	var folder := area.get_node_or_null(folder_name)
	if folder == null:
		folder = Node3D.new()
		folder.name = folder_name
		_add(area, folder, area)
	for node: Node in nodes:
		_add(folder, node, area)
	undo.commit_action()

## Remove the piece under a click, or every piece inside a dragged rectangle, as one undo step.
func _erase(area: Node3D, from: Vector3, to: Vector3) -> void:
	var shape := func(key: String) -> Dictionary:
		var def: Dictionary = Catalogue.library().object(key)
		return {"size": Vector2i(def.width, def.length), "wall": def.wall}
	var doomed: Array
	if TileSpace.to_tile(from) == TileSpace.to_tile(to):
		var hit := Ops.erasable_at(area, to, shape)
		doomed = [] if hit == null else [hit]
	else:
		doomed = Ops.erasable_in(area, Ops.rect(from, to), shape)
	if doomed.is_empty():
		return
	undo.create_action("Map palette: erase", UndoRedo.MERGE_DISABLE, area)
	for node: Node in doomed:
		var parent := node.get_parent()
		undo.add_do_method(parent, &"remove_child", node)
		undo.add_undo_method(parent, &"add_child", node, true)
		undo.add_undo_method(parent, &"move_child", node, node.get_index())
		undo.add_undo_method(node, &"set_owner", area)
		undo.add_undo_reference(node)
	undo.commit_action()

## Keep what is placed inside the dragged rectangle as a template.
func _capture(area: Node3D, from: Vector3, to: Vector3) -> void:
	var template := Templates.capture(Ops.objects_in(area), Ops.rect(from, to), dock.capture_name())
	if Templates.save(template):
		dock.reload_templates()
		print("Template saved: %s (%d objects)" % [template.name, template.objects.size()])
	else:
		push_warning("Nothing saved: give it a name and drag round at least one object.")

func _add(parent: Node, child: Node, area: Node) -> void:
	undo.add_do_method(parent, &"add_child", child, true)
	undo.add_do_method(child, &"set_owner", area)
	undo.add_do_reference(child)
	undo.add_undo_method(parent, &"remove_child", child)
