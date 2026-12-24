extends Node
## What a place sounds like when nothing happens: beds of rain, wind, crickets, a furnace or a town's hum, each a loop in
## `sounds/air/` (made by `tools/audio/air_beds.py`), mixed by where the player stands and what the weather does. They fade
## into each other over seconds. On a bus of their own, for the slider in Settings > Sound.

const BUS := &"Air"
const BEDS := ["rain", "wind", "field", "wood", "works", "town", "tower", "below"]
## How long a bed takes to come all the way up or go, in seconds.
const FADE := 3.0
const SILENT := 0.004

var _players := {}  # bed -> AudioStreamPlayer
var _levels := {}  # bed -> 0 to 1, as heard now

func _init() -> void:
	make_bus()

func _ready() -> void:
	for bed: String in BEDS:
		_levels[bed] = 0.0
		var path := "res://sounds/air/%s.wav" % bed
		if not ResourceLoader.exists(path):
			continue
		var stream := load(path) as AudioStreamWAV
		stream.loop_mode = AudioStreamWAV.LOOP_FORWARD
		stream.loop_end = roundi(stream.get_length() * stream.mix_rate)
		var player := AudioStreamPlayer.new()
		player.stream = stream
		player.bus = BUS
		add_child(player)
		_players[bed] = player

static func make_bus() -> void:
	if AudioServer.get_bus_index(BUS) < 0:
		AudioServer.add_bus()
		AudioServer.set_bus_name(AudioServer.bus_count - 1, BUS)

## 0 to 100 as a slider has it. Squared, so half way sounds about half as loud.
static func set_loudness(bus: StringName, percent: float) -> void:
	make_bus()
	var index := AudioServer.get_bus_index(bus)
	AudioServer.set_bus_mute(index, percent <= 0.0)
	AudioServer.set_bus_volume_db(index, linear_to_db(maxf(pow(percent / 100.0, 2.0), 0.0001)))

## How loud each bed should be. `air` is empty in the City and below ground, which are not in `region_air.gd`.
static func wanted(air: Dictionary, built_up: float, rain: float, below: bool) -> Dictionary:
	if below:
		return {"below": 1.0}
	if air.is_empty():
		return {"town": 1.0, "wind": 0.15}
	var out := {"rain": rain, "town": built_up * 0.8}
	for bed: String in ["wind", "field", "wood", "works", "tower"]:
		# Houses keep the wind off, and nothing sings in the rain.
		var kept: float = 1.0 - 0.6 * built_up if bed == "wind" else (1.0 - 0.7 * rain if bed == "field" else 1.0)
		out[bed] = air["hear_" + bed] * kept
	return out

func mix(air: Dictionary, built_up: float, rain: float, below: bool, delta: float) -> void:
	var want := wanted(air, built_up, rain, below)
	for bed: String in _players:
		var level := move_toward(_levels[bed], want.get(bed, 0.0), delta / FADE)
		var player: AudioStreamPlayer = _players[bed]
		if level != _levels[bed]:
			_levels[bed] = level
			player.volume_db = linear_to_db(maxf(level, 0.0001))
		if level > SILENT and not player.playing:
			# Not always from the top: a border crossed twice should not sound the same twice.
			player.play(randf() * player.stream.get_length())
		elif level <= SILENT and player.playing:
			player.stop()

## What is heard now, bed -> 0 to 1; for tests.
func heard() -> Dictionary:
	return _levels
