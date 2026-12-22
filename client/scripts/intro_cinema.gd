extends CanvasLayer
## What is over the screen while a new character's ride in shows the west: black over the cuts, bars top and bottom, and
## a line saying how to skip. The interface is put away until the ride into town. Staging only: the server decides when
## each shot begins and ends.

const UiTheme := preload("res://scripts/ui/ui_theme.gd")

const FADE := 0.7
## Black for this long at the start of a shot, while the place it opens on is built.
const HOLD := 0.8
## The bars, as a share of the screen's height.
const BAR := 0.09
const BAR_SPEED := 3.0

var active := false
var _black := ColorRect.new()
var _top := ColorRect.new()
var _bottom := ColorRect.new()
var _hint := Label.new()
var _clock := 0.0
## When the fade to black before the next cut begins, in seconds into the shot.
var _out_at := INF
var _hold := 0.0
var _bars := 0.0
var _hidden: Array[CanvasLayer] = []
var _skipping := false

func _init() -> void:
	layer = 50
	for rect: ColorRect in [_black, _top, _bottom]:
		rect.color = Color.BLACK
		rect.mouse_filter = Control.MOUSE_FILTER_IGNORE
		add_child(rect)
	_black.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	_black.modulate.a = 0.0
	_hint.theme = UiTheme.theme()
	_hint.theme_type_variation = &"Note"
	_hint.text = "Tap to skip" if OS.has_feature("mobile") else "Space to skip"
	_hint.horizontal_alignment = HORIZONTAL_ALIGNMENT_RIGHT
	_hint.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
	_hint.mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_child(_hint)
	visible = false

## A shot begins and will be cut away from in `seconds`. `over` is put away until the last shot is done.
func shot(seconds: float, over: Array) -> void:
	if not active:
		for node: CanvasLayer in over:
			if node != null and node.visible:
				node.visible = false
				_hidden.append(node)
	active = true
	visible = true
	_skipping = false
	_hint.visible = true
	_clock = 0.0
	_hold = HOLD
	_out_at = seconds - FADE - 0.05
	_black.modulate.a = 1.0

## The player asked to skip: to black at once, and wait there for the ride into town.
func skip() -> void:
	_skipping = true
	_hint.visible = false
	_out_at = 0.0
	_hold = 0.0

## The shots are over: give the screen and the interface back.
func finish() -> void:
	if not active:
		return
	active = false
	_skipping = false
	_hint.visible = false
	_clock = 0.0
	_hold = HOLD
	_out_at = INF
	_black.modulate.a = 1.0
	for node in _hidden:
		if is_instance_valid(node):
			node.visible = true
	_hidden.clear()

func _process(delta: float) -> void:
	if not visible:
		return
	# A hitch while a place is built must not eat the fade.
	var step := minf(delta, 1.0 / 20.0)
	_clock += step
	var want := 0.0 if _clock >= _hold else 1.0
	if active and (_skipping or _clock >= _out_at):
		want = 1.0
	_black.modulate.a = move_toward(_black.modulate.a, want, step / (0.25 if _skipping else FADE))
	_bars = move_toward(_bars, 1.0 if active else 0.0, step * BAR_SPEED)
	var size := get_viewport().get_visible_rect().size
	var bar := size.y * BAR * _bars
	_top.position = Vector2.ZERO
	_top.size = Vector2(size.x, bar)
	_bottom.position = Vector2(0.0, size.y - bar)
	_bottom.size = Vector2(size.x, bar)
	_hint.position = Vector2(0.0, size.y - bar)
	_hint.size = Vector2(size.x - 24.0, bar)
	if not active and _bars <= 0.0 and _black.modulate.a <= 0.0:
		visible = false
