@tool
extends EditorPlugin
## Project > Tools > Copy debugger errors: every error and warning the running game has logged since it started, as text on
## the clipboard (the debugger's own Errors tab copies only the selected rows). The game's half is `game_side.gd`, an
## autoload; this half collects what it sends.

const ITEM := "Copy debugger errors"
const Collector := preload("res://addons/error_copy/collector.gd")

var _collector: Collector

func _enter_tree() -> void:
	_collector = Collector.new()
	add_debugger_plugin(_collector)
	add_tool_menu_item(ITEM, _copy)

func _exit_tree() -> void:
	remove_tool_menu_item(ITEM)
	remove_debugger_plugin(_collector)
	_collector = null

func _copy() -> void:
	var text := "\n".join(_collector.lines)
	DisplayServer.clipboard_set(text)
	var message := "Error Copy: %d errors and warnings on the clipboard." % _collector.lines.size() \
		if not _collector.lines.is_empty() else "Error Copy: nothing logged by the running game yet."
	print(message)
	EditorInterface.get_editor_toaster().push_toast(message)
