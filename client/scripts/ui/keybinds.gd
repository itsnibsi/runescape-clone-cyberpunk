extends RefCounted
## Which keys do what, apart from the few that are fixed (`Esc`, `Enter`, `F1`, `F2`, the digits in a conversation). Each
## action has up to two keys, kept as the key codes the layout gives them, so a label is what is printed on the key. Choices are
## kept in `settings.cfg` (section `keys`, one list per action) and survive a missing or garbled file.

const Preferences := preload("res://scripts/preferences.gd")

const SECTION := "keys"
## How many keys one action can have.
const PER_ACTION := 2
## `id`, `title`, default keys. `ctrl` means the action is Ctrl plus its key.
const ACTIONS := [
	{"id": "forward", "title": "Run ahead", "keys": [KEY_W, KEY_UP]},
	{"id": "back", "title": "Back away", "keys": [KEY_S, KEY_DOWN]},
	{"id": "turn_left", "title": "Turn left (step, with right mouse held)", "keys": [KEY_A, KEY_LEFT]},
	{"id": "turn_right", "title": "Turn right (step, with right mouse held)", "keys": [KEY_D, KEY_RIGHT]},
	{"id": "strafe_left", "title": "Step left", "keys": [KEY_Q]},
	{"id": "strafe_right", "title": "Step right", "keys": [KEY_E]},
	{"id": "jump", "title": "Jump", "keys": [KEY_SPACE]},
	{"id": "dodge", "title": "Dodge", "keys": [KEY_V]},
	{"id": "parry", "title": "Parry", "keys": [KEY_C]},
	{"id": "autorun", "title": "Keep running", "keys": [KEY_NUMLOCK, KEY_HOME]},
	{"id": "run", "title": "Run or walk", "keys": [KEY_R]},
	{"id": "interact", "title": "Use what is in front of you", "keys": [KEY_F]},
	{"id": "target", "title": "Next enemy", "keys": [KEY_TAB]},
	{"id": "map", "title": "World map", "keys": [KEY_M]},
	{"id": "lock", "title": "Lock or unlock the interface (with Ctrl)", "keys": [KEY_L], "ctrl": true},
	{"id": "tilt_up", "title": "Tilt the camera up", "keys": [KEY_PAGEUP]},
	{"id": "tilt_down", "title": "Tilt the camera down", "keys": [KEY_PAGEDOWN]},
	{"id": "slot_1", "title": "Ability slot 1", "keys": [KEY_1]},
	{"id": "slot_2", "title": "Ability slot 2", "keys": [KEY_2]},
	{"id": "slot_3", "title": "Ability slot 3", "keys": [KEY_3]},
	{"id": "slot_4", "title": "Ability slot 4", "keys": [KEY_4]},
	{"id": "slot_5", "title": "Ability slot 5", "keys": [KEY_5]},
	{"id": "slot_6", "title": "Ability slot 6", "keys": [KEY_6]},
	{"id": "slot_7", "title": "Ability slot 7", "keys": [KEY_7]},
	{"id": "slot_8", "title": "Ability slot 8", "keys": [KEY_8]},
	{"id": "slot_9", "title": "Ability slot 9", "keys": [KEY_9]},
	{"id": "slot_10", "title": "Ability slot 10", "keys": [KEY_0]},
	{"id": "slot_11", "title": "Ability slot 11", "keys": [KEY_MINUS]},
	{"id": "slot_12", "title": "Ability slot 12", "keys": [KEY_EQUAL]},
]
## Names for keys whose own are spelled out.
const SYMBOLS := {KEY_MINUS: "-", KEY_EQUAL: "=", KEY_PLUS: "+", KEY_COMMA: ",", KEY_PERIOD: ".", KEY_SLASH: "/",
	KEY_BACKSLASH: "\\", KEY_SEMICOLON: ";", KEY_APOSTROPHE: "'", KEY_BRACKETLEFT: "[", KEY_BRACKETRIGHT: "]", KEY_QUOTELEFT: "`"}
## Keys that cannot be given to an action: they have a fixed job.
const FIXED := [KEY_ESCAPE, KEY_ENTER, KEY_KP_ENTER, KEY_F1, KEY_F2, KEY_F10]

## The keys in use by whatever is running; the camera, the menu and the ability bar read it.
static var current = load("res://scripts/ui/keybinds.gd").new()  # not typed: a script cannot name itself

signal changed

var _keys := {}  # action id -> Array of key codes, `PER_ACTION` long, 0 for none
var _prefs: Preferences

func _init(prefs: Preferences = null) -> void:
	use(prefs)

## Keep choices in `prefs` from now on, and take up what it holds (nothing, for null).
func use(prefs: Preferences) -> void:
	_prefs = prefs
	reset(false)
	if prefs != null:
		for action: Dictionary in ACTIONS:
			var saved: Variant = prefs.read(SECTION, action.id, [])
			if saved is Array and saved.size() == PER_ACTION and saved.all(func(k: Variant) -> bool: return k is int and (k == 0 or not FIXED.has(k))):
				_keys[action.id] = saved.duplicate()
		_repair()
	changed.emit()

static func title_of(action: String) -> String:
	for entry: Dictionary in ACTIONS:
		if entry.id == action:
			return entry.title
	return action

## The key codes of `action`, 0 where there is none.
func keys(action: String) -> Array:
	return _keys.get(action, [0, 0])

## Whether a key press is `action`.
func matches(action: String, event: InputEventKey) -> bool:
	if _needs_ctrl(action) != event.ctrl_pressed:
		return false
	for key: int in keys(action):
		if key != 0 and (event.physical_keycode == key or event.keycode == key):
			return true
	return false

## The first action a key press is, or "".
func action_of(event: InputEventKey) -> String:
	for action: Dictionary in ACTIONS:
		if matches(action.id, event):
			return action.id
	return ""

## The ability slot (from 0) a key press is, or -1.
func slot_of(event: InputEventKey) -> int:
	var action := action_of(event)
	return int(action.substr(5)) - 1 if action.begins_with("slot_") else -1

## Whether `action` is being held down now.
func held(action: String) -> bool:
	for key: int in keys(action):
		if key != 0 and (Input.is_physical_key_pressed(key) or Input.is_key_pressed(key)):
			return true
	return false

## Whether this key press is one the game uses, for menus that close at such a key.
func is_game_key(event: InputEventKey) -> bool:
	return action_of(event) != "" or event.keycode in FIXED or event.physical_keycode in FIXED

## The key as the player reads it: "R", "Left", "-", or "None".
static func key_name(key: int) -> String:
	if key == 0:
		return "None"
	return SYMBOLS.get(key, OS.get_keycode_string(key as Key))

## What an ability slot's own corner label says: its first key.
func slot_label(slot: int) -> String:
	var key: int = keys("slot_%d" % (slot + 1))[0]
	return "" if key == 0 else key_name(key)

## Give `action` key `key` as its `index`th key (0 clears). A key can do one thing: if another action had it, it loses it
## and its title is returned, else "". Fixed keys are refused with "fixed".
func set_key(action: String, index: int, key: int) -> String:
	if key != 0 and FIXED.has(key):
		return "fixed"
	var lost := ""
	if key != 0:
		for other: Dictionary in ACTIONS:
			if other.id == action:
				continue
			var theirs: Array = _keys[other.id]
			for i in PER_ACTION:
				# Ctrl actions do not compete with plain keys.
				if theirs[i] == key and _needs_ctrl(other.id) == _needs_ctrl(action):
					theirs[i] = 0
					lost = other.title
	var mine: Array = _keys[action]
	if key != 0 and mine.has(key) and mine[index] != key:
		mine[1 - index] = 0  # the same key twice on one action is once
	mine[index] = key
	_save()
	changed.emit()
	return lost

## Every action back to its keys.
func reset(announce := true) -> void:
	for action: Dictionary in ACTIONS:
		var keys: Array = action.keys.duplicate()
		keys.resize(PER_ACTION)
		for i in PER_ACTION:
			keys[i] = keys[i] if keys[i] != null else 0
		_keys[action.id] = keys
	if announce:
		_save()
		changed.emit()

func _needs_ctrl(action: String) -> bool:
	for entry: Dictionary in ACTIONS:
		if entry.id == action:
			return entry.get("ctrl", false)
	return false

## A saved file that gives one key to two actions keeps the first.
func _repair() -> void:
	var seen := {}
	for action: Dictionary in ACTIONS:
		var key_list: Array = _keys[action.id]
		for i in PER_ACTION:
			var tag := "%s %d" % [_needs_ctrl(action.id), key_list[i]]
			if key_list[i] != 0 and seen.has(tag):
				key_list[i] = 0
			seen[tag] = true

func _save() -> void:
	if _prefs == null:
		return
	for action: Dictionary in ACTIONS:
		_prefs.write(SECTION, action.id, _keys[action.id])
