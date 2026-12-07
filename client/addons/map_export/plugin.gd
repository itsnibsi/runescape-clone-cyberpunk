@tool
extends EditorPlugin
## Adds Project > Tools > Export maps and the map palette dock.

const Exporter := preload("res://addons/map_export/exporter.gd")
const Dock := preload("res://addons/map_export/palette/dock.gd")
const PaletteTool := preload("res://addons/map_export/palette/tool.gd")
const ITEM := "Export maps"

var _dock: Dock
var _tool: PaletteTool

func _enter_tree() -> void:
	add_tool_menu_item(ITEM, _export)
	_dock = Dock.new()
	add_control_to_dock(EditorPlugin.DOCK_SLOT_RIGHT_BL, _dock)
	_tool = PaletteTool.new()
	_tool.dock = _dock
	_tool.undo = get_undo_redo()
	_dock.changed.connect(_tool.clear_preview)
	scene_changed.connect(func(_root: Node) -> void: _tool.clear_preview())
	set_input_event_forwarding_always_enabled()

func _exit_tree() -> void:
	remove_tool_menu_item(ITEM)
	_tool.clear_preview()
	remove_control_from_docks(_dock)
	_dock.free()

func _forward_3d_gui_input(camera: Camera3D, event: InputEvent) -> int:
	return EditorPlugin.AFTER_GUI_INPUT_STOP if _tool.input(camera, event) else EditorPlugin.AFTER_GUI_INPUT_PASS

func _apply_changes() -> void:
	_tool.clear_preview()

func _export() -> void:
	EditorInterface.save_all_scenes()
	var errors := Exporter.export_all(false)
	for error in errors:
		push_error(error)
	if errors.is_empty():
		print("Maps exported. Restart the game to see the new collision.")
