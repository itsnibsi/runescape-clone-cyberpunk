extends PanelContainer
## While a tram carries you: where it is going and how far along it is. Nothing here can be clicked.

const UiTheme := preload("res://scripts/ui/ui_theme.gd")

const WIDTH := 300.0
const BAR := 6.0

var _title := Label.new()
var _bar := Control.new()
var _fill := 0.0

func _init() -> void:
	theme = UiTheme.theme()
	theme_type_variation = &"Notice"
	set_anchors_preset(Control.PRESET_CENTER_TOP)
	grow_horizontal = Control.GROW_DIRECTION_BOTH
	offset_top = 10.0
	custom_minimum_size.x = WIDTH
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	visible = false
	var rows := VBoxContainer.new()
	rows.add_theme_constant_override(&"separation", UiTheme.TIGHT)
	rows.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_title.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	_title.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_bar.custom_minimum_size = Vector2(0.0, BAR)
	_bar.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_bar.draw.connect(_paint)
	rows.add_child(_title)
	rows.add_child(_bar)
	add_child(rows)

## Riding to the stop called `to`.
func begin(to: String) -> void:
	_title.text = "Line tram. Next stop: %s" % to
	_fill = 0.0
	visible = true
	_bar.queue_redraw()

## Coming in on the cart to the stop called `to`.
func begin_cart(to: String) -> void:
	begin(to)
	_title.text = "Coming in to %s" % to

## `share` of the way, 0 to 1.
func progress(share: float) -> void:
	_fill = clampf(share, 0.0, 1.0)
	_bar.queue_redraw()

func end() -> void:
	visible = false

func text() -> String:
	return _title.text if visible else ""

func _paint() -> void:
	_bar.draw_rect(Rect2(Vector2.ZERO, _bar.size), Color(0.0, 0.0, 0.0, 0.55))
	_bar.draw_rect(Rect2(Vector2.ZERO, Vector2(_bar.size.x * _fill, _bar.size.y)), UiTheme.AMBER)
