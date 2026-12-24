extends Node3D
## Feet: ours and those of the people close by, by what they walk on. The sounds are made by `tools/audio/fight_hits.py`.
## A step is heard every so many metres gone, so it keeps up with the legs at any speed.

const AirSound := preload("res://scripts/air_sound.gd")
const Surfaces := preload("res://scripts/surfaces.gd")
const TAKES := 4
const KINDS := ["hard", "soft", "loose"]
## Metres between two steps, walking and running, and the speed at which walking ends.
const WALK_STEP := 0.75
const RUN_STEP := 1.3
const RUNS := 3.0
## Others are heard this near, and never more of them than voices.
const EARSHOT := 9.0
const VOICES := 6
## Further than this in one frame is no step: they were stood somewhere else.
const LEAP := 1.5
const OURS_DB := -4.0
const THEIRS_DB := -10.0

var _streams := {}
var _voices: Array[AudioStreamPlayer3D] = []
var _next := 0
var _were := {}  # id -> [where they were, metres since the last step]
var steps := 0  # of ours, for tests

func _ready() -> void:
	AirSound.make_bus()
	for kind: String in KINDS:
		_streams[kind] = []
		for take in TAKES:
			_streams[kind].append(load("res://sounds/steps/%s_%d.wav" % [kind, take + 1]))
	for i in VOICES:
		var voice := AudioStreamPlayer3D.new()
		voice.bus = AirSound.BUS
		voice.max_distance = EARSHOT * 2.5
		voice.unit_size = 6.0
		add_child(voice)
		_voices.append(voice)

## What a tile sounds like, by the letter of its ground ("" for floors laid by a building).
static func kind_of(letter: String) -> String:
	if letter in [Surfaces.ALL.grass.letter, Surfaces.ALL.dirt.letter]:
		return "soft"
	return "loose" if letter == Surfaces.ALL.gravel.letter else "hard"

## `at` is where someone is now, off the ground by `height`; `ground` says what letter a tile has.
func walk(id: int, at: Vector3, height: float, ours: bool, ground: Callable, delta: float) -> void:
	var was: Array = _were.get(id, [])
	if was.is_empty():
		_were[id] = [at, 0.0, height]
		return
	var gone := Vector2(at.x - was[0].x, at.z - was[0].z).length()
	var landed: bool = was[2] > 0.0 and height <= 0.0
	was[0] = at
	was[2] = height
	if gone > LEAP:
		return
	if height > 0.0:
		return
	was[1] += gone
	var far := RUN_STEP if gone / maxf(delta, 0.001) > RUNS else WALK_STEP
	if gone < 0.0005:
		was[1] = far * 0.5  # the first step comes soon after setting off
	if was[1] < far and not landed:
		return
	was[1] = 0.0
	if ours:
		steps += 1
	_play(kind_of(ground.call(at)), at, (OURS_DB if ours else THEIRS_DB) + (5.0 if landed else 0.0))

func forget(id: int) -> void:
	_were.erase(id)

func _play(kind: String, at: Vector3, loud: float) -> void:
	var voice := _voices[_next]
	_next = (_next + 1) % VOICES
	voice.stream = _streams[kind].pick_random()
	voice.volume_db = loud
	voice.pitch_scale = randf_range(0.92, 1.08)
	voice.global_position = at
	voice.play()
