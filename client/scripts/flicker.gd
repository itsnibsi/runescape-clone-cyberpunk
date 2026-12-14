extends Node
## Makes the parent light waver: a fire all the time, a tired lamp only now and then. Gentle on purpose, never a strobe.

const Accessibility := preload("res://scripts/ui/accessibility.gd")

@export var depth := 0.25  ## Share of the light's energy that can drop away.
@export var speed := 9.0
@export var now_and_then := false  ## Steady most of the time, with an occasional spell of wavering.

var _light: Light3D
var _base := 0.0
var _noise := FastNoiseLite.new()
var _time := 0.0

func _ready() -> void:
	_light = get_parent() as Light3D
	if _light == null:
		set_process(false)
		return
	_base = _light.light_energy
	_noise.frequency = 1.0
	# By position, so no two waver together and each looks the same every visit.
	_noise.seed = hash(_light.global_position)

func _process(delta: float) -> void:
	if Accessibility.reduced_flicker:
		_light.light_energy = _base
		return
	_time += delta
	var strength := 1.0
	if now_and_then:
		strength = clampf((_noise.get_noise_1d(_time * 0.13) - 0.25) * 6.0, 0.0, 1.0)
	var dip := clampf(0.5 + _noise.get_noise_1d(100.0 + _time * speed), 0.0, 1.0)
	_light.light_energy = _base * (1.0 - depth * strength * dip)
