extends CanvasLayer
## Developer tool (`::show ui`): outlines the smallest visible Control under the pointer and writes what it is, where
## it sits and what looks wrong with it. It never takes the mouse, and is only built in debug builds.

const UiTheme := preload("res://scripts/ui/ui_theme.gd")

var _canvas := Control.new()
var _target: Control
var _lines: PackedStringArray = []

func _init() -> void:
	layer = 120
	_canvas.set_anchors_preset(Control.PRESET_FULL_RECT)
	_canvas.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_canvas.draw.connect(_draw_report)
	add_child(_canvas)
	visible = false

## Here and not in `_init`: a node with a `_process` is switched on when it is ready, and this one walks every node there is.
func _ready() -> void:
	set_process(visible)

func set_active(on: bool) -> void:
	visible = on
	set_process(on)
	_target = null
	_lines = []
	_canvas.queue_redraw()

func _process(_delta: float) -> void:
	var found := control_at(get_viewport(), get_viewport().get_mouse_position(), _canvas)
	_target = found
	_lines = [] if found == null else describe(found)
	_canvas.queue_redraw()

## The smallest visible Control under `point` in the tree below `root`, ignoring `skip` and what is in it, or null.
static func control_at(root: Node, point: Vector2, skip: Node = null) -> Control:
	var best: Control = null
	var best_area := INF
	var stack: Array[Node] = [root]
	while not stack.is_empty():
		var node: Node = stack.pop_back()
		if node == skip:
			continue
		if node is Control and node.is_visible_in_tree() and node.get_global_rect().has_point(point):
			var area: float = node.size.x * node.size.y
			if area <= best_area:
				best = node
				best_area = area
		stack.append_array(node.get_children())
	return best

## The facts about a Control as lines of text: where it is, how it is themed, how it takes the mouse, and what is
## wrong with it.
static func describe(control: Control) -> PackedStringArray:
	var out: PackedStringArray = []
	out.append(str(control.get_path()))
	out.append("%s  variation: %s" % [control.get_class(), control.theme_type_variation if control.theme_type_variation != &"" else "-"])
	out.append("rect %s  min %s" % [control.get_global_rect(), control.get_combined_minimum_size()])
	out.append("mouse %s  focus %s  clip %s" % [
		["stop", "pass", "ignore"][control.mouse_filter], control.focus_mode, control.clip_contents])
	out.append_array(problems(control))
	return out

## What looks wrong: smaller than it asks to be, sticking out of its parent, or off the screen.
static func problems(control: Control) -> PackedStringArray:
	var out: PackedStringArray = []
	var need := control.get_combined_minimum_size()
	if control.size.x + 0.5 < need.x or control.size.y + 0.5 < need.y:
		out.append("! smaller than its minimum size %s" % need)
	var parent := control.get_parent()
	if parent is Control and not parent is Container and not (parent as Control).get_global_rect().encloses(control.get_global_rect()):
		out.append("! sticks out of its parent")
	var screen := control.get_viewport_rect()
	if not screen.encloses(control.get_global_rect()):
		out.append("! leaves the screen")
	return out

func _draw_report() -> void:
	if _target == null or not is_instance_valid(_target):
		return
	var rect := _target.get_global_rect()
	var bad := not problems(_target).is_empty()
	_canvas.draw_rect(rect, Color(1.0, 0.3, 0.3, 0.9) if bad else UiTheme.AMBER, false, 1.0)
	var font := ThemeDB.fallback_font
	var size := UiTheme.FONT_SMALL
	var width := 0.0
	for line in _lines:
		width = maxf(width, font.get_string_size(line, HORIZONTAL_ALIGNMENT_LEFT, -1, size).x)
	var height := _lines.size() * (size + 3.0) + 8.0
	var at := rect.position + Vector2(0.0, rect.size.y + 4.0)
	var screen := _canvas.get_viewport_rect().size
	at.x = clampf(at.x, 0.0, maxf(screen.x - width - 12.0, 0.0))
	if at.y + height > screen.y:
		at.y = maxf(rect.position.y - height - 4.0, 0.0)
	_canvas.draw_rect(Rect2(at, Vector2(width + 12.0, height)), Color(0.07, 0.06, 0.05, 0.92))
	for i in _lines.size():
		var color := Color(1.0, 0.45, 0.4) if _lines[i].begins_with("!") else UiTheme.TEXT
		_canvas.draw_string(font, at + Vector2(6.0, 4.0 + (i + 1) * (size + 3.0) - 3.0), _lines[i],
			HORIZONTAL_ALIGNMENT_LEFT, -1, size, color)
