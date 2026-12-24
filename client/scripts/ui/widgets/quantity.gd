extends HBoxContainer
## How many: one fewer, a number to type over, one more, and the most there can be. Out of use while `most` is 0.

## The player chose this many.
signal changed(amount: int)

## What the last button chooses; 0 is the most there can be.
var preset := 0

## From 1 to `most`.
var amount := 1
var most := 0
var box := LineEdit.new()
var fewer := _button("−")
var more := _button("+")
var all: Button

func _init(text: String) -> void:
	all = _button(text)
	add_theme_constant_override(&"separation", 4)
	fewer.custom_minimum_size.x = 30.0
	more.custom_minimum_size.x = 30.0
	box.custom_minimum_size.x = 64.0
	box.alignment = HORIZONTAL_ALIGNMENT_CENTER
	box.max_length = 10
	box.select_all_on_focus = true
	for part: Control in [fewer, box, more, all]:
		add_child(part)
	fewer.pressed.connect(func() -> void: _choose(amount - 1))
	more.pressed.connect(func() -> void: _choose(amount + 1))
	all.pressed.connect(func() -> void: _choose(preset if preset > 0 else most))
	box.text_changed.connect(_on_typed)
	box.text_submitted.connect(func(_text: String) -> void: stop_typing())
	box.focus_exited.connect(func() -> void: box.text = str(amount))
	box.gui_input.connect(_on_input)
	offer(0)

## There are this many to choose from now.
func offer(count: int) -> void:
	most = count
	amount = _within(amount)
	if not box.has_focus():
		box.text = str(amount)
	box.editable = most > 0
	for button: Button in [fewer, more, all]:
		button.disabled = most <= 0

## Let the player type a number.
func ask() -> void:
	box.grab_focus()
	box.edit()

func typing() -> bool:
	return box.has_focus()

func stop_typing() -> void:
	if box.is_inside_tree():
		box.release_focus()

func _within(wanted: int) -> int:
	return clampi(wanted, 1, maxi(most, 1))

func _choose(wanted: int) -> void:
	amount = _within(wanted)
	stop_typing()
	box.text = str(amount)
	changed.emit(amount)

func _on_typed(text: String) -> void:
	var wanted := text.to_int() if text.is_valid_int() else 0
	amount = _within(wanted)
	if wanted > amount:
		box.text = str(amount)
		box.caret_column = box.text.length()
	changed.emit(amount)

func _on_input(event: InputEvent) -> void:
	if event is InputEventKey and event.pressed and event.keycode == KEY_ESCAPE:
		box.accept_event()
		stop_typing()

static func _button(text: String) -> Button:
	var button := Button.new()
	button.text = text
	button.focus_mode = Control.FOCUS_NONE
	return button
