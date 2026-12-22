extends Node3D
## Rain, which comes and goes on its own clock everywhere under the sky, and how built up the place you stand in is:
## towns hold their water, stay a little darker and live by their own lamps. Presentation only.

const Atmosphere := preload("res://scripts/atmosphere.gd")

## The towns, in tiles (x east, y north), and how far outside them their air reaches.
const TOWNS: Array[Rect2] = [Rect2(0, 0, 64, 64), Rect2(102, 8, 82, 38)]
const FADE := 22.0
## A spell of weather, in seconds: it rains for `WET` of every `CYCLE`, starting wet.
const CYCLE := 720.0
const WET := 330.0
const EASE_SECONDS := 20.0
const DROPS := 2600
## How much of the moon and the sky's light full rain takes, and how much the town takes by itself: its streets are
## lit by its lamps and windows, which needs some dark between them.
const DIMS := 0.12
const TOWN_DIMS := 0.18
## How wet the ground is in dry spells, in the open and in a town, and how many seconds a soaking takes to dry off.
const DAMP := 0.30
const TOWN_DAMP := 0.62
const DRIES := 150.0

## 0 dry to 1 full rain, where the player stands now.
var strength := 0.0

var _rain: GPUParticles3D
var _clock := EASE_SECONDS
var _dimmed := 0.0
var _soaked := 1.0

## How much of the town's weather reaches a spot (tile coordinates): 1 in town, 0 well away from it.
static func reach(tile: Vector2) -> float:
	var best := 0.0
	for town: Rect2 in TOWNS:
		best = maxf(best, 1.0 - smoothstep(0.0, FADE, tile.distance_to(tile.clamp(town.position, town.end))))
	return best

## How hard it is raining `seconds` into the session.
static func spell(seconds: float) -> float:
	var at := fmod(seconds, CYCLE)
	return smoothstep(0.0, EASE_SECONDS, at) * (1.0 - smoothstep(WET, WET + EASE_SECONDS, at))

func _ready() -> void:
	_rain = GPUParticles3D.new()
	_rain.amount = DROPS
	_rain.lifetime = 0.9
	_rain.emitting = false
	_rain.visibility_aabb = AABB(Vector3(-30, -30, -30), Vector3(60, 40, 60))
	var process := ParticleProcessMaterial.new()
	process.emission_shape = ParticleProcessMaterial.EMISSION_SHAPE_BOX
	process.emission_box_extents = Vector3(26, 1, 26)
	process.direction = Vector3(0.08, -1, 0.03)
	process.spread = 2.0
	process.initial_velocity_min = 21.0
	process.initial_velocity_max = 27.0
	process.gravity = Vector3(0, -6, 0)
	process.particle_flag_align_y = true
	_rain.process_material = process
	var streak := BoxMesh.new()
	streak.size = Vector3(0.008, 0.62, 0.008)
	var material := StandardMaterial3D.new()
	material.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED
	material.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA
	material.albedo_color = Color(0.66, 0.76, 0.88, 0.20)
	# None right in front of the lens, where a drop is a white bar.
	material.distance_fade_mode = BaseMaterial3D.DISTANCE_FADE_PIXEL_ALPHA
	material.distance_fade_min_distance = 3.5
	material.distance_fade_max_distance = 9.0
	streak.material = material
	_rain.draw_pass_1 = streak
	_rain.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	add_child(_rain)

## `at` is the player in the world, `tile` the same in tiles; `outside` is false below ground.
func update(at: Vector3, tile: Vector2, outside: bool, sun: DirectionalLight3D, env: Environment, delta: float) -> void:
	_clock += delta
	var built_up := reach(tile) if outside else 0.0
	strength = spell(_clock) if outside else 0.0
	_soaked = maxf(strength, _soaked - delta / DRIES)
	Atmosphere.show_weather(lerpf(lerpf(DAMP, TOWN_DAMP, built_up), 1.0, _soaked) if outside else 0.25, strength)
	_rain.emitting = strength > 0.01
	_rain.amount_ratio = strength
	_rain.position = at + Vector3(0, 19, 0)
	# Multiply in and out, so whatever else sets the light keeps its own value.
	var dim := DIMS * strength + TOWN_DIMS * built_up
	if outside and sun != null and env != null and absf(dim - _dimmed) > 0.001:
		var by := (1.0 - dim) / (1.0 - _dimmed)
		sun.light_energy *= by
		env.ambient_light_energy *= by
		_dimmed = dim

## The light was set afresh (a change of level), so nothing of ours is in it.
func forget() -> void:
	_dimmed = 0.0
