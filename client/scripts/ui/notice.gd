extends Control
## What the game tells you that is not speech, as short notices: a level you lack, a thing out of reach, a level gained,
## the examine text of what you clicked. One about a thing in the world floats over that thing; the rest (a level
## gained, eating) stack above the action area. The same lines stay in Messages to be read back.

const UiTheme := preload("res://scripts/ui/ui_theme.gd")
const Markup := preload("res://scripts/markup.gd")

const FONT_SIZE := 14

## Notices kept on screen at once; a newer one pushes the oldest off.
const MAX := 3
## From the bottom edge, which leaves the ability bar's place free below.
const BOTTOM := 190.0
const WIDTH := 560.0
const SECONDS := 3.0
## Longer than `LONG` characters earns this much more time for each.
const LONG := 60
const SECONDS_PER_CHAR := 0.05
const FADE := 0.4

## Looks through this camera at where a notice over a thing should go.
var camera: Camera3D
## How far above the thing's top the lowest notice sits, in pixels, and the gap between stacked ones.
const OVER := 46.0
const OVER_GAP := 4.0
## Above a clicked point on the screen, clear of the cursor.
const PINNED_GAP := 22.0

var _stack := VBoxContainer.new()
var _over := []  # [{panel, where: Callable -> Variant (a world point, or null when it is gone)}]

func _init() -> void:
	theme = UiTheme.theme()
	set_anchors_preset(Control.PRESET_FULL_RECT)
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	_stack.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_stack.set_anchors_preset(Control.PRESET_CENTER_BOTTOM)
	_stack.grow_horizontal = Control.GROW_DIRECTION_BOTH
	_stack.grow_vertical = Control.GROW_DIRECTION_BEGIN
	_stack.offset_bottom = -BOTTOM
	_stack.add_theme_constant_override("separation", UiTheme.TIGHT)
	add_child(_stack)

## Show `text`; the same words shown again stay one notice with a fresh timer. `lasting` marks the rare good news
## (a level gained) in amber.
func show_text(text: String, lasting := false, where := Callable()) -> void:
	for old: Control in _stack.get_children():
		if old.get_meta(&"text") == text:
			_stack.remove_child(old)
			old.queue_free()
	_drop_ended()
	for held: Dictionary in _over.duplicate():
		if held.panel.get_meta(&"text") == text:
			_over.erase(held)
			held.panel.queue_free()
	var panel := PanelContainer.new()
	panel.theme_type_variation = &"Notice"
	panel.mouse_filter = Control.MOUSE_FILTER_IGNORE
	panel.size_flags_horizontal = Control.SIZE_SHRINK_CENTER
	panel.set_meta(&"text", text)
	var label := Label.new()
	label.text = Markup.strip(text)
	label.add_theme_font_size_override("font_size", FONT_SIZE)
	label.mouse_filter = Control.MOUSE_FILTER_IGNORE
	label.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	if lasting:
		label.add_theme_color_override("font_color", UiTheme.AMBER)
	if label.get_minimum_size().x > WIDTH:
		label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
		label.custom_minimum_size.x = WIDTH
	panel.add_child(label)
	if where.is_valid() and camera != null:
		# Held back until placed, so it is never seen in the corner for a frame.
		panel.modulate.a = 0.0
		add_child(panel)
		_over.append({"panel": panel, "where": where})
		while _over.size() > MAX:
			var gone: Dictionary = _over.pop_front()
			gone.panel.queue_free()
		_place()
		panel.modulate.a = 1.0
	else:
		_stack.add_child(panel)
		while _stack.get_child_count() > MAX:
			var oldest := _stack.get_child(0)
			_stack.remove_child(oldest)
			oldest.queue_free()
	var tween := panel.create_tween()
	tween.tween_interval(seconds_for(text))
	tween.tween_property(panel, "modulate:a", 0.0, FADE)
	tween.tween_callback(panel.queue_free)

func _process(_delta: float) -> void:
	_place()

## A notice frees itself when its time is up, which may be since the last frame.
func _drop_ended() -> void:
	_over = _over.filter(func(held: Dictionary) -> bool: return is_instance_valid(held.panel) and not held.panel.is_queued_for_deletion())

## Put each notice over its thing, the older ones of one thing above the newer, and keep them on the screen.
func _place() -> void:
	_drop_ended()
	var taken: Array[Rect2] = []  # where words already are: no notice is drawn over another
	var screen := get_viewport().get_visible_rect().size
	for shown: Control in _stack.get_children():
		if not shown.is_queued_for_deletion():
			taken.append(shown.get_global_rect())
	# Newest first: it sits nearest its thing, and older words about the same one are read above it.
	for i in range(_over.size() - 1, -1, -1):
		var held: Dictionary = _over[i]
		var panel: Control = held.panel
		var world: Variant = held.where.call()
		var pinned := world is Vector2  # a point on the screen, such as where an examine was clicked
		if world == null or (not pinned and camera.is_position_behind(world)):
			panel.visible = false
			continue
		panel.visible = true
		var from: Vector2 = world if pinned else camera.unproject_position(world)
		var size := panel.get_combined_minimum_size()
		panel.size = size
		var at := Vector2(from.x - size.x / 2.0, from.y - (PINNED_GAP if pinned else OVER) - size.y)
		at = at.clamp(Vector2(4.0, 4.0), (screen - size - Vector2(4.0, 4.0)).max(Vector2(4.0, 4.0)))
		panel.position = clear_of(Rect2(at, size), taken).position
		taken.append(Rect2(panel.position, size))

## `rect` moved up until it covers none of `taken`, or down from where it was if the top of the screen is in the way.
static func clear_of(rect: Rect2, taken: Array[Rect2]) -> Rect2:
	for up: bool in [true, false]:
		var tried := rect
		for i in taken.size() + 1:
			var hit := taken.filter(func(other: Rect2) -> bool: return other.intersects(tried))
			if hit.is_empty():
				return tried
			tried.position.y = hit[0].position.y - tried.size.y - OVER_GAP if up else hit[0].end.y + OVER_GAP
			if tried.position.y < 0.0:
				break
	return rect

## How long a notice with this text stays.
static func seconds_for(text: String) -> float:
	return SECONDS + maxi(text.length() - LONG, 0) * SECONDS_PER_CHAR

## What is showing, oldest first.
func texts() -> Array:
	_drop_ended()
	var shown: Array = _stack.get_children() + _over.map(func(held: Dictionary) -> Node: return held.panel)
	return shown.filter(func(n: Node) -> bool: return not n.is_queued_for_deletion()) 		.map(func(n: Node) -> String: return n.get_meta(&"text"))

## The notices floating over things, by their text and where they sit on the screen.
func floating() -> Array:
	_drop_ended()
	return _over.filter(func(held: Dictionary) -> bool: return held.panel.visible) 		.map(func(held: Dictionary) -> Array: return [held.panel.get_meta(&"text"), held.panel.position + held.panel.size / 2.0])
