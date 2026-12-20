extends Node3D
## One Line tram car in the world. It pulls in to a stop, opens its doors and waits, then carries whoever boards it
## (following their view) and, once they are out, pulls away and goes. Nothing here is the server's: the rider's place
## and times come from it, and this only draws them.

const Tram := preload("res://models/world/tram.tscn")
const TileSpace := preload("res://scripts/tile_space.gd")

## Where the track ends in the west, at the tunnel. Past it the ground is the hill the tunnel goes into.
const TRACK_WEST := -21.0
## Where the track is the full-size one, and how far its rails stand above the old ones the cars are built for.
const RAISED_EAST := 58.0
const RAISED := 0.42

## The embankment west of the junction, where the Line climbs to a 3.5 m crest over the road cut through it
## (`plans/2026-12-20-underpass.md`): the ramps start and end at these x, and the crest runs between the other two.
const EMBANKMENT_FROM := -114.0
const CREST_FROM := -102.0
const CREST_TO := -97.0
const EMBANKMENT_TO := -88.0
const CREST := 3.5

## How high the bed of the track stands above the flat at `x`: the ground on the ramps, the culvert's deck over the cut.
static func bed_at(at: Vector3) -> float:
	if at.x >= CREST_FROM and at.x <= CREST_TO:
		return CREST
	if at.x > EMBANKMENT_FROM and at.x < EMBANKMENT_TO:
		return TileSpace.surface(at.x, at.z)
	return 0.0

## How far above its position a car is drawn at `at`. Over a crossing the ground is already most of the way up.
static func lift_at(at: Vector3) -> float:
	var rails := RAISED * clampf((RAISED_EAST + 2.0 - at.x) / 2.0, 0.0, 1.0)
	if rails <= 0.0:
		return 0.0
	return rails + bed_at(at) - at.y

enum State { ARRIVING, WAITING, CARRYING, LEAVING, PASSING }

const PULL_IN_FROM := 16.0
const PULL_IN_SECONDS := 1.6
const DOOR_SECONDS := 0.4
const LEAVE_SECONDS := 4.0
const PASSING_SPEED := 9.0

var state := State.WAITING
## The tile centre it stops at and the way it faces, as world positions.
var stop := Vector3.ZERO
var heading := Vector3.FORWARD
var _car: Node3D
var _clock := 0.0
var _doors := 0.0
var _speed := 0.0
var _life := 0.0
## The ride-in car: a full-size car like the others, its doors held open so the rider steps out of the door bay.
var _hold_doors := false

func _init() -> void:
	_car = Tram.instantiate()
	add_child(_car)

## Pulling in to `at` heading `towards` (both tile centres in the world).
func arrive(at: Vector3, towards: Vector3) -> void:
	stop = at
	heading = _flat(towards - at)
	_face()
	position = stop - heading * PULL_IN_FROM
	state = State.ARRIVING
	_clock = 0.0

## Already carrying someone (seen from afar, or joined mid-ride).
func carry_now(at: Vector3, yaw: float) -> void:
	position = at
	rotation.y = yaw
	state = State.CARRYING

## The ride in: a normal car, already carrying someone, standing at `at` facing `towards`, doors open.
func cart_at(at: Vector3, towards: Vector3) -> void:
	_hold_doors = true
	_doors = 1.0
	heading = _flat(towards - at)
	_face()
	position = at
	state = State.CARRYING

## Running past, with nobody aboard, along `direction`.
func pass_by(from: Vector3, direction: Vector3) -> void:
	heading = _flat(direction)
	position = from
	_on_track()
	_face()
	state = State.PASSING
	_speed = PASSING_SPEED
	_life = 0.0

## Their ride is over: open up and pull away.
func release() -> void:
	if state == State.CARRYING or state == State.WAITING:
		heading = Vector3(sin(rotation.y), 0.0, cos(rotation.y))
		state = State.LEAVING
		_speed = 0.0
		_clock = 0.0

## Whether it is standing open at its stop, ready for someone to step aboard.
func is_open() -> bool:
	return state == State.WAITING

## Carry on at the rider's place. The car keeps the way it was standing, whichever way the rider turns inside it.
func follow(view: Node3D) -> void:
	if state == State.WAITING and view.position.distance_to(stop) < 0.15:
		state = State.CARRYING
	if state == State.CARRYING:
		position = view.position

## Stand at the height of the track here; in the tunnel, at the height of its mouth.
func _on_track() -> void:
	position.y = TileSpace.surface(maxf(position.x, TRACK_WEST), position.z)

func _flat(v: Vector3) -> Vector3:
	v.y = 0.0
	return v.normalized() if v.length() > 0.001 else Vector3.FORWARD

func _face() -> void:
	rotation.y = atan2(heading.x, heading.z)

func _process(delta: float) -> void:
	_car.position.y = lift_at(position)
	match state:
		State.ARRIVING:
			_clock += delta
			var along := clampf(_clock / PULL_IN_SECONDS, 0.0, 1.0)
			# Brakes hard at the end: fast to start with, slow into the stop.
			position = stop - heading * PULL_IN_FROM * pow(1.0 - along, 2.0)
			if along >= 1.0:
				state = State.WAITING
		State.WAITING:
			_doors = minf(_doors + delta / DOOR_SECONDS, 1.0)
		State.CARRYING:
			_doors = 1.0 if _hold_doors else maxf(_doors - delta / DOOR_SECONDS, 0.0)
		State.LEAVING:
			_clock += delta
			_doors = maxf(_doors - delta / DOOR_SECONDS, 0.0)
			_speed = minf(_speed + delta * 3.0, 11.0)
			position += heading * _speed * delta
			_on_track()
			if _clock >= LEAVE_SECONDS:
				queue_free()
		State.PASSING:
			_life += delta
			position += heading * _speed * delta
			_on_track()
			if _life >= 14.0:
				queue_free()
	if _car.has_method("open_doors"):
		_car.open_doors(_doors)
