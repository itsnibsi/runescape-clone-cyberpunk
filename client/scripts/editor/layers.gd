extends RefCounted
## Which things are shown and can be touched: walls, people, items, and each category of object is a layer. A hidden one
## is neither drawn nor clicked; a locked one is drawn and left alone. Only for this session: nothing is saved.

signal changed

const WALLS := "walls"
const PEOPLE := "people"
const ITEMS := "items"

## `func(key) -> Dictionary`: the catalogue's entry.
var define := Callable()
var hidden := {}
var locked := {}
var _of := {}  # key -> layer

func of(key: String) -> String:
	if not _of.has(key):
		var layer := PEOPLE if key.begins_with("npc.") else ITEMS
		if key.begins_with("object."):
			var def: Dictionary = define.call(key)
			layer = WALLS if def.get("wall", false) else String(def.get("category", "misc"))
		_of[key] = layer
	return _of[key]

func shows(key: String) -> bool:
	return hidden.is_empty() or not hidden.has(of(key))

## Whether a click may find it.
func touchable(key: String) -> bool:
	return (hidden.is_empty() and locked.is_empty()) or not (hidden.has(of(key)) or locked.has(of(key)))

func set_hidden(layer: String, on: bool) -> void:
	_mark(hidden, layer, on)

func set_locked(layer: String, on: bool) -> void:
	_mark(locked, layer, on)

func _mark(table: Dictionary, layer: String, on: bool) -> void:
	if on:
		table[layer] = true
	else:
		table.erase(layer)
	changed.emit()

## Show and unlock everything.
func reset() -> void:
	hidden.clear()
	locked.clear()
	changed.emit()

## Show only `layer`, or everything again if it is the only one shown.
func solo(layer: String, all: PackedStringArray) -> void:
	var alone := not hidden.has(layer) and Array(all).all(func(l: String) -> bool: return l == layer or hidden.has(l))
	hidden.clear()
	if not alone:
		for other in all:
			if other != layer:
				hidden[other] = true
	changed.emit()
