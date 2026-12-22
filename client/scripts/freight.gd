extends Node3D
## An automated freight that runs the Line and stops for nobody: a black engine with one red eye, and wagons. Nothing here
## is the server's; it passes through whoever stands on the track, as the empty trams do.

const TileSpace := preload("res://scripts/tile_space.gd")
const TramCar := preload("res://scripts/tram_car.gd")
const ENGINE := "res://models/neon/works/freight_engine.glb"
const WAGONS := ["wagon_box", "wagon_tank", "wagon_open", "wagon_box", "wagon_open"]
const RUMBLE := "res://sounds/city/monorail.wav"

const SPEED := 8.0
const COUNT := 11
## From coupling to coupling, in metres.
const PITCH := 7.3

var _east := 1.0
var _run := 0.0
var _gone := 0.0
var _vehicles: Array[Node3D] = []
var _rumble: AudioStreamPlayer3D

## Run from tile `x` along the row `y`, `east` 1 or -1, until the last wagon has come `run` metres.
func pass_by(x: float, y: float, east: float, run: float) -> void:
	_east = east
	_run = run
	position = TileSpace.to_world(Vector2(x, y))
	position.y = 0.0
	var first := randi() % WAGONS.size()
	for i in COUNT + 1:
		var path: String = ENGINE if i == 0 else "res://models/neon/works/%s.glb" % WAGONS[(first + i) % WAGONS.size()]
		var vehicle: Node3D = (load(path) as PackedScene).instantiate()
		# The models' noses are to -x.
		vehicle.rotation.y = PI if east > 0.0 else 0.0
		add_child(vehicle)
		_vehicles.append(vehicle)
	if ResourceLoader.exists(RUMBLE):
		_rumble = AudioStreamPlayer3D.new()
		_rumble.stream = load(RUMBLE)
		_rumble.pitch_scale = 0.55
		_rumble.max_distance = 60.0
		_rumble.unit_size = 10.0
		_rumble.volume_db = -6.0
		add_child(_rumble)
	_place()

## How long until it has gone by.
func seconds() -> float:
	return (_run + COUNT * PITCH) / SPEED

func _process(delta: float) -> void:
	_gone += SPEED * delta
	if _gone >= _run + COUNT * PITCH:
		queue_free()
		return
	_place()
	if _rumble != null and not _rumble.playing:
		_rumble.play()

func _place() -> void:
	for i in _vehicles.size():
		var vehicle := _vehicles[i]
		var along := _gone - i * PITCH
		# A wagon that has not come in yet, or has gone out, is beyond the view.
		vehicle.visible = along >= 0.0 and along <= _run
		vehicle.position = Vector3(_east * along, 0.0, 0.0)
		var at := position + vehicle.position
		at.y = TileSpace.surface(maxf(at.x, TramCar.TRACK_WEST), at.z)
		vehicle.position.y = at.y + TramCar.lift_at(at)
	if _rumble != null:
		_rumble.position = Vector3(_east * clampf(_gone - COUNT * PITCH * 0.5, 0.0, _run), 1.0, 0.0)
