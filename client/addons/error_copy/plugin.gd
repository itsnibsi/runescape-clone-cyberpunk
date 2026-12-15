@tool
extends EditorPlugin
## Project > Tools > Copy debugger errors: every row of the debugger's Errors tab (errors and warnings, with their stack
## lines) on the clipboard as text. The tab's own copy only takes the selected rows.

const ITEM := "Copy debugger errors"

func _enter_tree() -> void:
	add_tool_menu_item(ITEM, _copy)

func _exit_tree() -> void:
	remove_tool_menu_item(ITEM)

func _copy() -> void:
	var tree := _errors_tree(EditorInterface.get_base_control())
	if tree == null:
		push_warning("Error Copy: found no Errors tab (start the game once so the debugger has one).")
		return
	var lines := PackedStringArray()
	var root := tree.get_root()
	if root != null:
		_collect(root, 0, lines)
	DisplayServer.clipboard_set("\n".join(lines))
	print("Error Copy: %d lines on the clipboard." % lines.size())

## The Tree inside the tab named "Errors" (a tab of the debugger panel, under any session's tab).
func _errors_tree(node: Node) -> Tree:
	if node.name == "Errors" and node is Control:
		var tree := _first_tree(node)
		if tree != null:
			return tree
	for child in node.get_children():
		var found := _errors_tree(child)
		if found != null:
			return found
	return null

func _first_tree(node: Node) -> Tree:
	if node is Tree:
		return node
	for child in node.get_children():
		var found := _first_tree(child)
		if found != null:
			return found
	return null

func _collect(item: TreeItem, depth: int, lines: PackedStringArray) -> void:
	if depth > 0:
		var cells := PackedStringArray()
		for column in item.get_tree().columns:
			var text := item.get_text(column)
			if not text.is_empty():
				cells.append(text)
		var tip := item.get_tooltip_text(0)
		lines.append("  ".repeat(depth - 1) + " ".join(cells) + ("" if tip.is_empty() or tip in cells else "\n" + tip))
	for child in item.get_children():
		_collect(child, depth + 1, lines)
