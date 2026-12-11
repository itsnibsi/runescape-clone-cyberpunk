extends RefCounted
## What the client knows about abilities: their definitions, and what the server last said about levels, adrenaline,
## waits and what is waiting. The bar and the book only show it. A press shows at once; whatever the server answers
## replaces that.

## As long as the global wait: one with longer to go than this is armed, not next.
const SHORT_WAIT := 1.8

signal changed
## An ability was pressed, to be sent.
signal pressed(id: int)

var list: Array = []  # definitions, in book order, as `ContentLibrary.abilities` gives them
var adrenaline := 0
## The id shown as next, or 0.
var queued := 0
## The id shown as armed, waiting for adrenaline or its cooldown, or 0.
var armed := 0
## Implant charge, 0 to 100.
var charge := 100
## The ids of the abilities that fitted implants give.
var given: Array = []
## Whether a gun is held: Ranged blows need one, and the rest need there not to be.
var gun := false

var _confirmed := [0, 0]
var _levels := {}  # skill name -> level
var _global := [0.0, 0.0]  # [until, length] in seconds on `_now`
var _own := {}  # id -> the same

func load_from(library: RefCounted) -> void:
	list = [] if library == null else library.abilities()
	changed.emit()

func by_key(key: String) -> Dictionary:
	for def: Dictionary in list:
		if def.key == key:
			return def
	return {}

func by_id(id: int) -> Dictionary:
	for def: Dictionary in list:
		if def.id == id:
			return def
	return {}

func set_levels(levels: Dictionary) -> void:
	_levels = levels.duplicate()
	changed.emit()

func locked(def: Dictionary) -> bool:
	return int(_levels.get(def.skill, 1)) < def.level

static func of_implant(def: Dictionary) -> bool:
	return def.get("kind", "") == "Implant"

## Whether what is held can do it.
func suits(def: Dictionary) -> bool:
	return not def.get("targeted", false) or (def.skill == "Ranged") == gun

## Whether it could be used but for a wait.
func affordable(def: Dictionary) -> bool:
	if of_implant(def):
		return def.id in given and charge >= def.charge
	return not locked(def) and suits(def) and adrenaline >= def.cost

func set_gun(held: bool) -> void:
	gun = held
	changed.emit()

func set_charge(percent: int) -> void:
	charge = percent
	changed.emit()

func set_given(ids: Array) -> void:
	given = ids
	changed.emit()

func press(id: int) -> void:
	var def := by_id(id)
	if def.is_empty():
		return
	if id == queued:
		queued = 0
	elif id == armed:
		armed = 0
	# An implant's never waits for what it lacks: the server says what is wrong.
	elif not locked(def) and suits(def) and (affordable(def) or not of_implant(def)):
		if affordable(def) and wait(id).x <= SHORT_WAIT:
			queued = id
		else:
			armed = id
	changed.emit()
	pressed.emit(id)

func set_adrenaline(percent: int) -> void:
	adrenaline = percent
	changed.emit()

## Seconds left on the global wait and on each ability's own, as the server says when one starts.
func set_waits(global: float, own: Dictionary) -> void:
	var now := _now()
	_global = [now + global, global]
	var fresh := {}
	for id: int in own:
		# One already running keeps its full length, so that its shade goes on from where it was.
		var left: float = own[id]
		var length: float = maxf(by_id(id).get("cooldown", left), left)
		fresh[id] = [now + left, length]
	_own = fresh
	changed.emit()

func set_queued(next: int, waiting: int) -> void:
	_confirmed = [next, waiting]
	queued = next
	armed = waiting
	changed.emit()

func refused() -> void:
	queued = _confirmed[0]
	armed = _confirmed[1]
	changed.emit()

## The longer of an ability's two waits, as `(seconds left, length)`.
func wait(id: int) -> Vector2:
	var now := _now()
	var out := Vector2.ZERO
	for entry: Array in [_global, _own.get(id, [0.0, 0.0])]:
		var left: float = entry[0] - now
		if left > out.x:
			out = Vector2(left, entry[1])
	return out

func _now() -> float:
	return Time.get_ticks_msec() / 1000.0
