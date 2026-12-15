@tool
extends VBoxContainer
## The World tab: `studio world-doctor` run from the editor. Each finding is a row; selecting one opens the area scene
## that holds the thing and selects its node (press `F` in the 3D view to frame it). It reads: the map stays whatever the
## area scenes say, and fixing is done there.

const Model := preload("res://addons/jig/world_model.gd")
const Opener := preload("res://addons/jig/opener.gd")
const Exporter := preload("res://addons/map_export/exporter.gd")
const AREAS := "res://areas"

var bridge: Node
## Draws the findings in the 3D view (`world_gizmo.gd`).
var gizmo: EditorNode3DGizmoPlugin
var _rows: Array = []
var _status: Label
var _run: Button
var _list: ItemList
var _detail: Label
var _note := ""
## {scene path: [{"path", "key", "origin"}]}: every keyed node of each area scene, read once per editor session.
var _scene_index := {}

func _ready() -> void:
	size_flags_vertical = Control.SIZE_EXPAND_FILL
	var bar := HBoxContainer.new()
	add_child(bar)
	_run = Button.new()
	_run.text = "Run World Doctor"
	_run.tooltip_text = "studio world-doctor: reachability across levels, broken ladders and stairs, anchors"
	_run.focus_mode = Control.FOCUS_NONE
	_run.pressed.connect(_start)
	bar.add_child(_run)
	var clear := Button.new()
	clear.text = "Clear markers"
	clear.tooltip_text = "Remove the red markers from the 3D view"
	clear.focus_mode = Control.FOCUS_NONE
	clear.pressed.connect(func() -> void: gizmo.show_markers([]))
	bar.add_child(clear)
	_status = Label.new()
	_status.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_status.text = "Not run yet."
	bar.add_child(_status)
	_list = ItemList.new()
	_list.size_flags_vertical = Control.SIZE_EXPAND_FILL
	_list.item_selected.connect(_selected)
	add_child(_list)
	_detail = Label.new()
	_detail.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	add_child(_detail)
	bridge.finished.connect(_on_finished)

func _start() -> void:
	gizmo.show_markers([])
	# The doctor reads the exported maps, not the scenes: save, and export if they differ, so it never judges stale ones.
	EditorInterface.save_all_scenes()
	var stale := Exporter.export_all(true)
	var note := ""
	if not stale.is_empty():
		var errors := Exporter.export_all(false)
		if not errors.is_empty():
			_status.text = "Cannot export the maps, so the doctor would read old ones: " + errors[0]
			return
		note = "Maps were out of date and are exported. "
	_note = note
	if bridge.run("world-doctor", PackedStringArray(["world-doctor", "--json"])):
		_run.disabled = true
		_status.text = "Running..."

func _on_finished(id: String, result: Dictionary) -> void:
	if id != "world-doctor":
		return
	_run.disabled = false
	var parsed := Model.parse(result.stdout)
	if parsed.error != "":
		_status.text = "%s %s" % [parsed.error, result.stderr.left(200)]
		return
	_rows = parsed.rows
	_list.clear()
	for row: Dictionary in _rows:
		_list.add_item(Model.label(row))
	gizmo.show_markers(Model.markers(_rows))
	_status.text = _note + (parsed.summary if parsed.ok else "%d problem(s). Select one to go to it; red markers show them in the 3D view." % _rows.size())
	_detail.text = ""

func _selected(i: int) -> void:
	var row: Dictionary = _rows[i]
	_detail.text = "%s\n%s" % [row.message, row.action]
	if row.tile == null:
		if row.file != "":
			var problem := Opener.open_external(bridge.repo_root().path_join("content").path_join(row.file), 1)
			if problem != "":
				_status.text = problem
		return
	_go_to(row)

## Open the area scene that holds `row.key` on its tile, and select it.
func _go_to(row: Dictionary) -> void:
	var tile := Vector2i(row.tile.x, row.tile.y)
	for scene: String in _scenes():
		var found := Model.match_nodes(_index(scene), row.key, tile)
		if found.is_empty():
			continue
		EditorInterface.open_scene_from_path(scene)
		await get_tree().process_frame
		await get_tree().process_frame
		var root := EditorInterface.get_edited_scene_root()
		var node := root.get_node_or_null(NodePath(found[0])) if root != null else null
		if node == null:
			_status.text = "Opened %s, but could not find the node." % scene.get_file()
			return
		EditorInterface.get_selection().clear()
		EditorInterface.get_selection().add_node(node)
		EditorInterface.set_main_screen_editor("3D")
		_status.text = "%s in %s: press F in the 3D view to frame it." % [row.key, scene.get_file()]
		return
	_status.text = "No area scene has %s at %d, %d (a tile with nothing placed on it)." % [row.key, tile.x, tile.y]

func _scenes() -> Array[String]:
	var out: Array[String] = []
	_collect(AREAS, out)
	return out

func _collect(dir: String, out: Array[String]) -> void:
	for sub in DirAccess.get_directories_at(dir):
		_collect(dir.path_join(sub), out)
	for file in DirAccess.get_files_at(dir):
		if file.ends_with(".tscn"):
			out.append(dir.path_join(file))

func _index(scene: String) -> Array:
	if _scene_index.has(scene):
		return _scene_index[scene]
	var placed := []
	var packed: PackedScene = load(scene)
	var root := packed.instantiate()
	_walk(root, root, Transform3D.IDENTITY, placed)
	root.free()
	_scene_index[scene] = placed
	return placed

func _walk(node: Node, root: Node, parent: Transform3D, out: Array) -> void:
	var here := parent
	if node is Node3D:
		here = parent * (node as Node3D).transform
		if "key" in node and str(node.key) != "":
			out.append({"path": str(root.get_path_to(node)), "key": str(node.key), "origin": here.origin})
	for child in node.get_children():
		_walk(child, root, here, out)
