## What the editor's panels share: the game's theme with the few controls it lacks, and small widgets.

const UiTheme := preload("res://scripts/ui/ui_theme.gd")
const ActionButton := preload("res://scripts/ui/widgets/action_button.gd")

static var _theme: Theme

## Where unsaved work is kept, for real or, in a test run, where `--editor-recovery=` says.
static func recovery_dir(usual: String) -> String:
	for argument in OS.get_cmdline_user_args():
		if argument.begins_with("--editor-recovery="):
			usual = argument.trim_prefix("--editor-recovery=").path_join(usual.get_file())
	usual = ProjectSettings.globalize_path(usual)
	DirAccess.make_dir_recursive_absolute(usual)
	return usual

static func theme() -> Theme:
	if _theme != null:
		return _theme
	_theme = UiTheme.theme().duplicate() as Theme
	var list := UiTheme.inset(4.0, 4.0)
	_theme.set_stylebox("panel", "ItemList", list)
	_theme.set_stylebox("focus", "ItemList", StyleBoxEmpty.new())
	for name: String in ["selected", "selected_focus", "hovered_selected", "hovered_selected_focus"]:
		var chosen := StyleBoxFlat.new()
		chosen.bg_color = Color(UiTheme.AMBER, 0.18)
		chosen.border_color = UiTheme.AMBER
		chosen.set_border_width_all(1)
		chosen.set_corner_radius_all(3)
		_theme.set_stylebox(name, "ItemList", chosen)
	var hovered := StyleBoxFlat.new()
	hovered.bg_color = Color(1.0, 1.0, 1.0, 0.07)
	hovered.set_corner_radius_all(3)
	_theme.set_stylebox("hovered", "ItemList", hovered)
	_theme.set_color("font_color", "ItemList", UiTheme.TEXT)
	_theme.set_color("font_hovered_color", "ItemList", UiTheme.TEXT)
	_theme.set_color("font_selected_color", "ItemList", UiTheme.AMBER)
	_theme.set_color("font_hovered_selected_color", "ItemList", UiTheme.AMBER)
	_theme.set_color("guide_color", "ItemList", Color.TRANSPARENT)
	_theme.set_font_size("font_size", "ItemList", UiTheme.FONT_SMALL)
	for name: String in ["selected", "selected_focus", "hovered_selected", "hovered_selected_focus"]:
		_theme.set_stylebox(name, "Tree", _theme.get_stylebox(name, "ItemList"))
	_theme.set_stylebox("hovered", "Tree", hovered)
	_theme.set_stylebox("hovered_dimmed", "Tree", hovered)
	_theme.set_stylebox("panel", "Tree", list)
	_theme.set_color("font_selected_color", "Tree", UiTheme.AMBER)
	_theme.set_color("font_hovered_selected_color", "Tree", UiTheme.AMBER)
	_theme.set_color("guide_color", "Tree", Color(1, 1, 1, 0.06))
	for icon: String in ["checked", "unchecked"]:
		_theme.set_icon(icon, "Tree", _theme.get_icon(icon, "CheckBox"))
	# Small buttons: the game's are sized for a window's footer, not for a panel 300 wide.
	_theme.set_type_variation("Chip", "Button")
	for state: Array in [["normal", "button"], ["hover", "button_hover"], ["pressed", "button_pressed"], ["disabled", "button_pressed"]]:
		var slim := UiTheme.box(state[1], 6.0, 6.0)
		slim.content_margin_top = 2.0
		slim.content_margin_bottom = 2.0
		_theme.set_stylebox(state[0], "Chip", slim)
	_theme.set_font_size("font_size", "Chip", UiTheme.FONT_SMALL)
	_theme.set_color("font_disabled_color", "Chip", UiTheme.DIM.darkened(0.3))
	_theme.set_color("font_pressed_color", "Chip", UiTheme.AMBER)
	_theme.set_color("font_hover_pressed_color", "Chip", UiTheme.AMBER)
	# A button as wide as a field, for choosing what goes in it: it looks like the fields beside it.
	_theme.set_type_variation("Field", "Button")
	for state: Array in [["normal", UiTheme.SLOT_EDGE], ["hover", UiTheme.DIM], ["pressed", UiTheme.AMBER], ["disabled", UiTheme.SLOT_EDGE]]:
		var flat := UiTheme.inset(8.0, 3.0)
		flat.border_color = state[1]
		flat.set_border_width_all(1)
		_theme.set_stylebox(state[0], "Field", flat)
	return _theme

static func chip(text: String, pressed: Callable, tip := "") -> Button:
	var button: Button = ActionButton.make(text, pressed)
	button.theme_type_variation = &"Chip"
	button.tooltip_text = tip
	return button

## A chip that stays down while it is the chosen one.
static func toggle(text: String, tip := "") -> Button:
	var button := Button.new()
	button.text = text
	button.tooltip_text = tip
	button.theme_type_variation = &"Chip"
	button.toggle_mode = true
	button.focus_mode = Control.FOCUS_NONE
	button.mouse_default_cursor_shape = Control.CURSOR_POINTING_HAND
	return button

## A panel with a title; what goes in it is added to the returned column.
static func frame(panel: PanelContainer, title: String) -> VBoxContainer:
	panel.theme = theme()
	var column := VBoxContainer.new()
	column.add_theme_constant_override(&"separation", UiTheme.GAP)
	panel.add_child(column)
	var heading := Label.new()
	heading.text = title
	heading.theme_type_variation = &"Title"
	column.add_child(heading)
	return column

static func note(text: String) -> Label:
	var label := Label.new()
	label.text = text
	label.theme_type_variation = &"Note"
	label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	return label

static func clear(node: Node) -> void:
	for child in node.get_children():
		node.remove_child(child)
		child.queue_free()
