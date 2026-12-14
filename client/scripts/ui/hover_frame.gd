extends Control
## Corner brackets round the thing under the pointer, in screen space: the projected corners of its bounding box. Thin and
## quiet; the click marks on the ground (`ground_marker.gd`) stay the brighter answer to a click. It only draws what it is
## given and never takes the mouse.

const UiTheme := preload("res://scripts/ui/ui_theme.gd")
const COLOR := Color(UiTheme.AMBER, 0.75)
const ARM := 12.0
const GROW := 4.0

var _box := Rect2()

func _init() -> void:
	set_anchors_preset(Control.PRESET_FULL_RECT)
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	visible = false

## Bracket `bounds` (world space) as `camera` sees it; hides when any corner is behind the camera.
func show_bounds(bounds: AABB, camera: Camera3D) -> void:
	var low := Vector2(INF, INF)
	var high := Vector2(-INF, -INF)
	for i in 8:
		var corner := bounds.get_endpoint(i)
		if camera.is_position_behind(corner):
			clear()
			return
		var at := camera.unproject_position(corner)
		low = low.min(at)
		high = high.max(at)
	var box := Rect2(low, high - low).grow(GROW)
	if box != _box or not visible:
		_box = box
		visible = true
		queue_redraw()

func clear() -> void:
	visible = false

## The screen box being bracketed, or an empty rect.
func box() -> Rect2:
	return _box if visible else Rect2()

func _draw() -> void:
	var arm := minf(ARM, minf(_box.size.x, _box.size.y) * 0.4)
	for x: float in [_box.position.x, _box.end.x]:
		var run := arm if x == _box.position.x else -arm
		for y: float in [_box.position.y, _box.end.y]:
			var rise := arm if y == _box.position.y else -arm
			draw_line(Vector2(x, y), Vector2(x + run, y), COLOR, 1.5)
			draw_line(Vector2(x, y), Vector2(x, y + rise), COLOR, 1.5)
