extends Node3D
## The Line's trams as drawn in the world: one for each rider (called, pulling in, carrying, pulling away), and now and
## then one passing with nobody aboard, so the track is seen in use. Decoration and staging only; the server moves riders.

const TileSpace := preload("res://scripts/tile_space.gd")
const TramCar := preload("res://scripts/tram_car.gd")
const Freight := preload("res://scripts/freight.gd")

## The row of tiles the Line runs along, and how near it a passing tram is worth drawing.
const LINE_Y := 46
const NEAR := 30.0
const SPAN := 70.0
## Where the Line ends, in the City: no passing tram runs on beyond the buffers.
const LINE_END := 918.0
const GAP_MIN := 35.0
const GAP_MAX := 80.0
## One pass in this many is a freight instead, and it is never the first.
const FREIGHT_EVERY := 4

var _cars := {}  # entity id -> its TramCar
var _until_pass := 20.0
var _passed := 0

## `entity` has called a tram to tile `at`, to leave towards tile `ahead`.
func called(entity: int, at: Vector2, ahead: Vector2) -> void:
	_drop(entity)
	var car := TramCar.new()
	add_child(car)
	car.arrive(TileSpace.to_world(at), TileSpace.to_world(ahead))
	_cars[entity] = car

## `entity` is aboard a cart standing on tile `at`, about to leave towards tile `ahead`.
func cart(entity: int, at: Vector2, ahead: Vector2) -> void:
	_drop(entity)
	var car := TramCar.new()
	add_child(car)
	car.cart_at(TileSpace.to_world(at), TileSpace.to_world(ahead))
	_cars[entity] = car

## `entity` is riding, or has arrived: a rider we saw come in gets a tram round them, one that arrives lets theirs go.
func riding(entity: int, on: bool, view: Node3D) -> void:
	if on and not _cars.has(entity) and view != null:
		var car := TramCar.new()
		add_child(car)
		car.carry_now(view.position, view.rotation.y)
		_cars[entity] = car
	elif not on and _cars.has(entity):
		if view != null:
			view.set_lift(0.0)
		_cars[entity].release()
		_cars.erase(entity)

## The entity has gone from view: so has its tram.
func gone(entity: int) -> void:
	_drop(entity)

func _drop(entity: int) -> void:
	if _cars.has(entity):
		_cars[entity].queue_free()
		_cars.erase(entity)

## Each frame: carry those aboard; and now and then run a tram past, if the player is near the line and on foot.
func update(views: Dictionary, own: Vector2, near_line: bool, delta: float) -> void:
	for entity: int in _cars.keys():
		if not is_instance_valid(_cars[entity]):
			_cars.erase(entity)
		elif views.has(entity):
			_cars[entity].follow(views[entity])
			if _cars[entity].state == TramCar.State.CARRYING:
				views[entity].set_lift(TramCar.lift_at(views[entity].position))
	_until_pass -= delta
	if _until_pass > 0.0:
		return
	_until_pass = randf_range(GAP_MIN, GAP_MAX)
	if not near_line or absf(own.y - LINE_Y) > NEAR:
		return
	var east := randf() < 0.5
	var start := Vector2(own.x - SPAN if east else own.x + SPAN, LINE_Y)
	if own.x + SPAN > LINE_END:
		return
	_passed += 1
	# A freight is long and slow: not while anyone's tram is on the track.
	if _passed % FREIGHT_EVERY == 0 and _cars.is_empty():
		var train := Freight.new()
		add_child(train)
		train.pass_by(start.x, LINE_Y, 1.0 if east else -1.0, SPAN * 2.0)
		_until_pass += train.seconds()
		return
	var car := TramCar.new()
	add_child(car)
	car.pass_by(TileSpace.to_world(start), Vector3.RIGHT if east else Vector3.LEFT)

func riders() -> int:
	return _cars.size()
