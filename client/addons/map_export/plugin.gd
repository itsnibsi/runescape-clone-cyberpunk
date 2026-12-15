@tool
extends EditorPlugin
## Adds Project > Tools > Export maps, the map palette dock, and an export whenever an area scene is saved
## (Editor Settings > `map_export/auto_export`, on by default).

const Exporter := preload("res://addons/map_export/exporter.gd")
const Dock := preload("res://addons/map_export/palette/dock.gd")
const HierarchyDock := preload("res://addons/map_export/palette/hierarchy_dock.gd")
const PaletteTool := preload("res://addons/map_export/palette/tool.gd")
const ITEM := "Export maps"
const AUTO_SETTING := "map_export/auto_export"

var _dock: Dock
var _tool: PaletteTool
var _hierarchy: HierarchyDock
var _export_queued := false

func _enter_tree() -> void:
	var settings := EditorInterface.get_editor_settings()
	if not settings.has_setting(AUTO_SETTING):
		settings.set_setting(AUTO_SETTING, true)
	scene_saved.connect(_on_scene_saved)
	add_tool_menu_item(ITEM, _export)
	_dock = Dock.new()
	add_control_to_dock(EditorPlugin.DOCK_SLOT_RIGHT_BL, _dock)
	_tool = PaletteTool.new()
	_tool.dock = _dock
	_tool.undo = get_undo_redo()
	_dock.changed.connect(_tool.clear_preview)
	scene_changed.connect(func(_root: Node) -> void: _tool.clear_preview())
	_hierarchy = HierarchyDock.new()
	_hierarchy.undo = get_undo_redo()
	_hierarchy.template_saved.connect(_dock.reload_templates)
	add_control_to_dock(EditorPlugin.DOCK_SLOT_RIGHT_BL, _hierarchy)
	scene_changed.connect(func(_root: Node) -> void: _hierarchy.refresh())
	scene_saved.connect(func(_path: String) -> void: _hierarchy.refresh())
	set_input_event_forwarding_always_enabled()

func _exit_tree() -> void:
	remove_tool_menu_item(ITEM)
	_tool.clear_preview()
	remove_control_from_docks(_dock)
	_dock.free()
	remove_control_from_docks(_hierarchy)
	_hierarchy.free()

func _forward_3d_gui_input(camera: Camera3D, event: InputEvent) -> int:
	return EditorPlugin.AFTER_GUI_INPUT_STOP if _tool.input(camera, event) else EditorPlugin.AFTER_GUI_INPUT_PASS

func _apply_changes() -> void:
	_tool.clear_preview()

## An area scene was saved: export once, after the save finishes (saving several scenes at once exports once).
func _on_scene_saved(path: String) -> void:
	if not path.begins_with(Exporter.AREAS_DIR) or _export_queued:
		return
	if not EditorInterface.get_editor_settings().get_setting(AUTO_SETTING):
		return
	_export_queued = true
	_export_after_save.call_deferred()

func _export_after_save() -> void:
	_export_queued = false
	var errors := Exporter.export_all(false)
	if not errors.is_empty():
		# A scene half-way through an edit is normal: say so once, and leave the last good maps alone.
		push_warning("Maps not re-exported: %s%s" % [errors[0], "" if errors.size() == 1 else " (and %d more)" % (errors.size() - 1)])

func _export() -> void:
	EditorInterface.save_all_scenes()
	var errors := Exporter.export_all(false)
	for error in errors:
		push_error(error)
	if errors.is_empty():
		print("Maps exported. Restart the game to see the new collision.")
