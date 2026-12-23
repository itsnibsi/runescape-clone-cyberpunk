extends RefCounted
## A heap being salvaged gives under the hands working it: a short squash, over and over, until they stop.
## Which object someone works is read from the server's "working" event, so other players' heaps jolt too.

const TileSpace := preload("res://scripts/tile_space.gd")
const OPTIONS := ["Salvage", "Pry", "Rip"]
const EVERY := 1.2
const LASTS := 0.25
const DEPTH := 0.09
## How far outside an object's box the tile worked at may lie, in metres.
const REACH := 0.6

var _workers := {}  # entity id -> the object's node
var _rest := {}  # node -> its scale when nobody is at it
var _time := 0.0

func set_working(id: int, at: Variant, targets: Array) -> void:
	var was: Variant = _workers.get(id)
	_workers.erase(id)
	if was != null and not _workers.values().has(was):
		if is_instance_valid(was):
			was.scale = _rest.get(was, Vector3.ONE)
		_rest.erase(was)
	if at == null:
		return
	var point := TileSpace.to_world(at)
	for target: Dictionary in targets:
		if target.kind != "object" or not OPTIONS.any(func(o: String) -> bool: return o in target.options) or not is_instance_valid(target.node):
			continue
		var box: AABB = (target.bounds as AABB).grow(REACH)
		if point.x < box.position.x or point.x > box.end.x or point.z < box.position.z or point.z > box.end.z:
			continue
		var node: Node3D = target.node
		if not _rest.has(node):
			_rest[node] = node.scale
			_time = 0.0
		_workers[id] = node
		return

## How many are at something that jolts, for the smoke test.
func count() -> int:
	return _workers.size()

func update(delta: float) -> void:
	if _workers.is_empty():
		return
	_time += delta
	var phase := fmod(_time, EVERY)
	var give := DEPTH * sin(phase / LASTS * PI) if phase < LASTS else 0.0
	for id: int in _workers.keys():
		var held: Variant = _workers[id]
		if not is_instance_valid(held):  # its square was unloaded
			_workers.erase(id)
			continue
		held.scale = _rest[held] * Vector3(1.0 + give * 0.5, 1.0 - give, 1.0 + give * 0.5)
