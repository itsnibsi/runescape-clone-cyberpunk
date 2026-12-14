extends PanelContainer
## What a left click would do, in coloured words beside the pointer, with an optional second line such as a price. It
## only shows what it is told, and never takes the mouse from what is under it.

const UiTheme := preload("res://scripts/ui/ui_theme.gd")
const ScripMark := preload("res://scripts/ui/scrip_mark.gd")
## Clear of the cursor's own picture.
const OFFSET := Vector2(18.0, 20.0)

var _row := HBoxContainer.new()
var _words: Array = []  # [text, color]
var _under := HBoxContainer.new()
var _mark := ScripMark.new()
var _note := Label.new()
var _more := Label.new()

func _init() -> void:
	theme = UiTheme.theme()
	theme_type_variation = &"MenuPanel"
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	_row.mouse_filter = Control.MOUSE_FILTER_IGNORE
	var lines := VBoxContainer.new()
	lines.mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_child(lines)
	lines.add_child(_row)
	_under.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_note.add_theme_color_override(&"font_color", UiTheme.DIM)
	_more.theme_type_variation = &"Note"
	_more.mouse_filter = Control.MOUSE_FILTER_IGNORE
	lines.add_child(_more)
	_under.add_child(_mark)
	_under.add_child(_note)
	lines.add_child(_under)
	visible = false

## Show `words` by `at`, flipped to the other side where they would leave the screen. No words hides it.
func show_words(words: Array, at: Vector2, note := "", scrip := false, more := "") -> void:
	_more.text = more
	_more.visible = not more.is_empty()
	_note.text = note
	_mark.visible = scrip
	_under.visible = not note.is_empty()
	visible = not words.is_empty()
	if not visible:
		return
	if words != _words:
		_write(words)
	size = get_combined_minimum_size()
	var screen := get_viewport_rect().size
	var place := at + OFFSET
	if place.x + size.x > screen.x:
		place.x = at.x - size.x - 4.0
	if place.y + size.y > screen.y:
		place.y = at.y - size.y - 4.0
	position = place.max(Vector2.ZERO).floor()

## What is shown, as `[text, color]`.
func words() -> Array:
	return _words if visible else []

## The "+ N more options" hint, or "".
func more_text() -> String:
	return _more.text if visible and _more.visible else ""

## The second line, or "".
func note_text() -> String:
	return _note.text if visible and _under.visible else ""

func text() -> String:
	return " ".join(words().map(func(w: Array) -> String: return w[0]))

func _write(words: Array) -> void:
	_words = words.duplicate(true)
	for label in _row.get_children():
		_row.remove_child(label)
		label.queue_free()
	for word: Array in words:
		var label := Label.new()
		label.text = word[0]
		label.add_theme_color_override(&"font_color", word[1])
		_row.add_child(label)
