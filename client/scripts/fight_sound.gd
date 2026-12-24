extends Node3D
## What a fight sounds like: each blow heard where it lands. The sounds are made by `tools/audio/fight_hits.py`, in several
## takes each. On a bus of their own, for the slider in Settings > Sound.

const BUS := &"Fight"
const TAKES := {"hit": 3, "heavy": 2, "miss": 2, "parry": 2, "tell": 2, "open": 1, "fall": 1}
## More than this at once is noise: the oldest gives way.
const VOICES := 10
const EARSHOT := 28.0

var _streams := {}  # name -> its takes
var _voices: Array[AudioStreamPlayer3D] = []
var _next := 0
var played := {}  # name -> times, for tests

func _ready() -> void:
	make_bus()
	for sound: String in TAKES:
		_streams[sound] = []
		for take in TAKES[sound]:
			_streams[sound].append(load("res://sounds/fight/%s_%d.wav" % [sound, take + 1]))
	for i in VOICES:
		var voice := AudioStreamPlayer3D.new()
		voice.bus = BUS
		voice.max_distance = EARSHOT
		voice.unit_size = 7.0
		add_child(voice)
		_voices.append(voice)

static func make_bus() -> void:
	if AudioServer.get_bus_index(BUS) < 0:
		AudioServer.add_bus()
		AudioServer.set_bus_name(AudioServer.bus_count - 1, BUS)

func play(sound: String, at: Vector3) -> void:
	played[sound] = played.get(sound, 0) + 1
	var voice := _voices[_next]
	_next = (_next + 1) % VOICES
	voice.stream = _streams[sound].pick_random()
	voice.pitch_scale = randf_range(0.94, 1.06)
	voice.global_position = at + Vector3.UP
	voice.play()
