extends HBoxContainer
## The row that picks how many a left click moves in the bank, or makes at a station: 1, 5, 10 or All, and a field for a typed
## number that appears when a menu entry asks for one. `entries` builds the menu for something that moves in amounts.

## "All", as the server reads it.
const ALL := 4294967295
const AMOUNTS := [1, 5, 10, ALL]

## What a left click moves.
var amount := 1

## What the row is called, at its start.
var label := Label.new()

var _amounts := {}  # amount -> Button
var _typed := LineEdit.new()
var _typed_for := Callable()

## `choices` are the amounts to pick from; the first is picked.
func _init(title := "Amount", choices: Array = AMOUNTS) -> void:
	label.text = title
	add_child(label)
	for n: int in choices:
		var toggle := Button.new()
		toggle.text = _word(n)
		toggle.focus_mode = Control.FOCUS_NONE
		toggle.toggle_mode = true
		toggle.custom_minimum_size.x = 38.0
		toggle.pressed.connect(pick.bind(n))
		add_child(toggle)
		_amounts[n] = toggle
	_typed.placeholder_text = "How many?"
	_typed.max_length = 10
	_typed.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_typed.visible = false
	_typed.text_submitted.connect(_on_typed)
	_typed.gui_input.connect(_on_typed_input)
	add_child(_typed)
	pick(choices[0])

func button(n: int) -> Button:
	return _amounts[n]

func typing() -> bool:
	return _typed.visible

func stop_typing() -> void:
	_typed.release_focus()
	_typed.visible = false

## The menu for `target`: the chosen amount first, then the rest, a typed one, Examine and Cancel. `move` takes a number.
func entries(verb: String, target: Dictionary, move: Callable) -> Array:
	var list := []
	for n: int in [amount] + _amounts.keys().filter(func(other: int) -> bool: return other != amount):
		list.append({"kind": "panel", "verb": "%s %s" % [verb, _word(n)], "target": target, "run": move.bind(n)})
	list.append({"kind": "panel", "verb": verb + " X…", "target": target, "run": ask.bind(move)})
	list.append({"kind": "examine", "target": target})
	list.append({"kind": "cancel"})
	return list

## Let the player type a number, then call `move` with it.
func ask(move: Callable) -> void:
	_typed_for = move
	_typed.text = ""
	_typed.visible = true
	_typed.grab_focus()

func _on_typed(text: String) -> void:
	var wanted := text.strip_edges()
	stop_typing()
	if wanted.is_valid_int() and wanted.to_int() > 0:
		_typed_for.call(mini(wanted.to_int(), ALL))

func _on_typed_input(event: InputEvent) -> void:
	if event is InputEventKey and event.pressed and event.keycode == KEY_ESCAPE:
		_typed.accept_event()
		stop_typing()

func pick(n: int) -> void:
	amount = n
	for other: int in _amounts:
		_amounts[other].set_pressed_no_signal(other == n)

static func _word(n: int) -> String:
	return "All" if n == ALL else str(n)
