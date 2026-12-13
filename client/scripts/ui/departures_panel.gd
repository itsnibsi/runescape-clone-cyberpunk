extends PanelContainer
## A Line departures board, over the middle of the screen: each stop the tram goes to from here, how far, and a button
## to ride there. The server decides; this only asks.

const UiTheme := preload("res://scripts/ui/ui_theme.gd")
const CloseButton := preload("res://scripts/ui/close_button.gd")

const WIDTH := 380.0

## Ride to the stop whose board has this content id.
signal ride(stop: int)

var close_button := CloseButton.new()
var title_label := Label.new()

var _list := VBoxContainer.new()
var _stops := {}  # name -> its button

func _init() -> void:
	theme = UiTheme.theme()
	theme_type_variation = &"BoardPanel"
	visible = false
	var all := VBoxContainer.new()
	all.custom_minimum_size.x = WIDTH
	all.add_theme_constant_override(&"separation", UiTheme.GAP)
	add_child(all)
	title_label.text = "Line departures"
	all.add_child(UiTheme.header(title_label, close_button))
	_list.add_theme_constant_override(&"separation", UiTheme.TIGHT)
	all.add_child(_list)
	var note := Label.new()
	note.theme_type_variation = &"Note"
	note.text = "Free. The tram comes when called."
	all.add_child(note)
	close_button.pressed.connect(close)

## No click or scroll on the panel reaches the world behind it.
func _gui_input(event: InputEvent) -> void:
	if event is InputEventMouseButton:
		accept_event()

## The server has said where the line goes from here: `stops` is `[{object, name, distance}]`.
func open(stops: Array) -> void:
	for child: Node in _list.get_children():
		_list.remove_child(child)
		child.queue_free()
	_stops.clear()
	if stops.is_empty():
		var none := Label.new()
		none.text = "The line is cut. Nothing is running from here."
		_list.add_child(none)
	for stop: Dictionary in stops:
		var button := Button.new()
		button.text = "%s   %d tiles" % [stop.name, stop.distance]
		button.alignment = HORIZONTAL_ALIGNMENT_LEFT
		button.focus_mode = Control.FOCUS_NONE
		button.pressed.connect(func() -> void:
			close()
			ride.emit(stop.object))
		_list.add_child(button)
		_stops[stop.name] = button
	visible = true
	reset_size()

func close() -> void:
	visible = false

func names() -> Array:
	return _stops.keys()

func button(name: String) -> Button:
	return _stops[name]
