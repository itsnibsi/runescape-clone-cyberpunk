extends PanelContainer
## The right-click menu. It closes when something is chosen and at anything else that does something: a key the game
## uses, a click elsewhere, scrolling, a camera drag or the pointer wandering off. Keys with no job (Ctrl, Shift, Print
## Screen) and the game losing focus leave it open, so it can be photographed. Only a left click elsewhere is used up by
## closing; everything else still does its own job.

const Interaction := preload("res://scripts/interaction.gd")
const UiTheme := preload("res://scripts/ui/ui_theme.gd")
const Keybinds := preload("res://scripts/ui/keybinds.gd")
const LEAVE_MARGIN := 40.0
## The keys that do something in the game: the screen, chat, run, the dev view and the camera. Pressing one moves or
## opens something, so a menu pinned to the old picture goes.
const GAME_KEYS := [KEY_ESCAPE, KEY_ENTER, KEY_KP_ENTER, KEY_F1]


signal chosen(entry: Dictionary)

## Where the last menu was opened (the click that asked for it) and when an entry was last chosen.
var opened_at := Vector2.ZERO
var chosen_msec := -10000
var _entries: Array = []
var _rows := VBoxContainer.new()

func _init() -> void:
	theme = UiTheme.theme()
	theme_type_variation = &"MenuPanel"
	_rows.add_theme_constant_override(&"separation", 0)
	var stack := VBoxContainer.new()
	stack.add_theme_constant_override(&"separation", 0)
	stack.add_child(_header())
	stack.add_child(_rows)
	add_child(stack)
	visible = false

func open(at: Vector2, entries: Array) -> void:
	_entries = entries
	opened_at = at
	for row in _rows.get_children():
		_rows.remove_child(row)
		row.queue_free()
	for i in entries.size():
		_rows.add_child(_row(i, entries[i]))
	visible = true
	size = get_combined_minimum_size()
	var screen := get_viewport_rect().size
	position = (at - Vector2(size.x / 2.0, 8.0)).clamp(Vector2.ZERO, (screen - size).max(Vector2.ZERO))

func close() -> void:
	visible = false

func entry_texts() -> Array:
	return _entries.map(func(e: Dictionary) -> String: return Interaction.text(e))

func row(index: int) -> Control:
	return _rows.get_child(index)

func choose(index: int) -> void:
	if not visible or index < 0 or index >= _entries.size():
		return
	close()
	chosen_msec = Time.get_ticks_msec()
	chosen.emit(_entries[index])

## Whether this key press does something in the game.
static func is_game_key(event: InputEventKey) -> bool:
	return event.keycode in GAME_KEYS or event.physical_keycode in GAME_KEYS or Keybinds.current.is_game_key(event)

func _input(event: InputEvent) -> void:
	if not visible:
		return
	if event is InputEventKey:
		if event.pressed and not event.echo and is_game_key(event):
			close()
	elif event is InputEventMouseButton and event.pressed:
		var wheel: bool = event.button_index in [MOUSE_BUTTON_WHEEL_UP, MOUSE_BUTTON_WHEEL_DOWN]
		if wheel or not get_global_rect().has_point(event.position):
			close()
			if event.button_index == MOUSE_BUTTON_LEFT:
				get_viewport().set_input_as_handled()
	elif event is InputEventMouseMotion and not get_global_rect().grow(LEAVE_MARGIN).has_point(event.position):
		close()

## The small caption over the options, as on the style tile.
func _header() -> Control:
	var caption := Control.new()
	# Wide enough for its own text, so a menu of short options still holds the caption.
	var caption_width := UiTheme.tracked_width(UiTheme.FONT_SCREEN, "CHOOSE OPTION", 10) + 6.0
	caption.custom_minimum_size = Vector2(caption_width, 18.0)
	caption.mouse_filter = Control.MOUSE_FILTER_IGNORE
	caption.draw.connect(func() -> void:
		UiTheme.draw_tracked(caption, UiTheme.FONT_SCREEN, Vector2(3.0, 12.0), "CHOOSE OPTION", 10, UiTheme.LABEL)
		caption.draw_rect(Rect2(0.0, 16.0, caption.size.x, 1.0), UiTheme.OUTLINE))
	return caption

func _row(index: int, entry: Dictionary) -> Control:
	var row := PanelContainer.new()
	var plain := StyleBoxEmpty.new()
	plain.set_content_margin_all(3.0)
	var lit := StyleBoxFlat.new()
	lit.bg_color = Color(UiTheme.STEEL.lightened(0.15), 0.75)
	lit.set_content_margin_all(3.0)
	row.add_theme_stylebox_override(&"panel", plain)
	row.mouse_entered.connect(func() -> void: row.add_theme_stylebox_override(&"panel", lit))
	row.mouse_exited.connect(func() -> void: row.add_theme_stylebox_override(&"panel", plain))
	row.gui_input.connect(func(event: InputEvent) -> void:
		if event is InputEventMouseButton and event.pressed and event.button_index == MOUSE_BUTTON_LEFT:
			row.accept_event()
			choose(index))
	var words := HBoxContainer.new()
	words.mouse_filter = Control.MOUSE_FILTER_IGNORE
	for word: Array in Interaction.parts(entry):
		words.add_child(_word(word[0], word[1]))
	row.add_child(words)
	return row

func _word(text: String, color: Color) -> Label:
	var label := Label.new()
	label.text = text
	label.add_theme_color_override(&"font_color", color)
	return label
