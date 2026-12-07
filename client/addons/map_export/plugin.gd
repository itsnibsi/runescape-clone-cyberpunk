@tool
extends EditorPlugin
## Adds Project > Tools > Export maps.

const Exporter := preload("res://addons/map_export/exporter.gd")
const ITEM := "Export maps"

func _enter_tree() -> void:
	add_tool_menu_item(ITEM, _export)

func _exit_tree() -> void:
	remove_tool_menu_item(ITEM)

func _export() -> void:
	EditorInterface.save_all_scenes()
	var errors := Exporter.export_all(false)
	for error in errors:
		push_error(error)
	if errors.is_empty():
		print("Maps exported. Restart the game to see the new collision.")
