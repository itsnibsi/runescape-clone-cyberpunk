extends CanvasLayer
## Over the still world while a dropped line is being got back (`GameConnection.line_progress`): what is happening, how
## long is left, and a button to give up. Nothing under it can be clicked or typed at.

const UiTheme := preload("res://scripts/ui/ui_theme.gd")
const ActionButton := preload("res://scripts/ui/widgets/action_button.gd")
const TextLabel := preload("res://scripts/ui/widgets/text.gd")

## The session is back, waiting in `link` to be built on.
signal back
## Over, with the sentence for the login screen.
signal ended(why: String)

const GIVEN_UP := "You stopped trying to get back in."

## The connection that is doing the trying; null in tests, which call `show_state` themselves.
var link: Node
## The server said that it was shutting down, perhaps to restart.
var restart := false

var heading := Label.new()
var note := Label.new()
var give_up: Button

func _init() -> void:
	layer = 128  # over the world's own cover

func _ready() -> void:
	var root := Control.new()
	root.theme = UiTheme.theme()
	root.mouse_filter = Control.MOUSE_FILTER_STOP
	add_child(root)
	root.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	var centre := CenterContainer.new()
	centre.mouse_filter = Control.MOUSE_FILTER_IGNORE
	root.add_child(centre)
	centre.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	var panel := PanelContainer.new()
	panel.theme_type_variation = &"ScreenPanel"
	centre.add_child(panel)
	var rows := VBoxContainer.new()
	rows.custom_minimum_size = Vector2(380.0, 0.0)
	rows.add_theme_constant_override(&"separation", UiTheme.PAD)
	panel.add_child(rows)
	heading.theme_type_variation = &"Title"
	note.theme_type_variation = &"Note"
	for label: Label in [heading, note]:
		label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
		label.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
		rows.add_child(label)
	give_up = ActionButton.make("Give up", func() -> void:
		if link != null:
			link.shutdown()
		ended.emit(GIVEN_UP))
	give_up.size_flags_horizontal = Control.SIZE_SHRINK_CENTER
	rows.add_child(give_up)
	show_state({"state": "trying", "seconds_left": 120})

func _process(_delta: float) -> void:
	if link == null:
		return
	var state: Dictionary = link.line_progress()
	match state.state:
		"back":
			link = null
			heading.text = "Back in."
			back.emit()
		"over":
			link = null
			ended.emit(state.error)
		"trying", "queued":
			show_state(state)

## `{state: "trying", seconds_left}` or `{state: "queued", place}`.
func show_state(state: Dictionary) -> void:
	if state.state == "queued":
		heading.text = "The server is full. You are number %d in line." % state.place
		note.text = "You will be back in by yourself."
		return
	heading.text = "The server has shut down, perhaps to restart. Trying again..." if restart \
			else "The line has dropped. Trying again..."
	var left: int = state.seconds_left
	note.text = "1 second left" if left == 1 else "%d seconds left" % left

## Keys do nothing while the world waits.
func _input(event: InputEvent) -> void:
	if event is InputEventKey:
		get_viewport().set_input_as_handled()
