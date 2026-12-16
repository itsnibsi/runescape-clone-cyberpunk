extends Node3D
## Rain over the market town: it comes and goes on its own clock, thickens as you walk in and thins out as you leave,
## and takes some of the light with it. Presentation only.

## The town, in tiles (x east, y north), and how far outside it the rain reaches.
const TOWN := Rect2(102, 8, 82, 38)
const FADE := 22.0
## A spell of weather, in seconds: it rains for `WET` of every `CYCLE`, a third of the time, starting wet.
const CYCLE := 720.0
const WET := 240.0
const EASE_SECONDS := 20.0
const DROPS := 2600
## How much of the sun and the sky's light full rain takes, and how much the town takes by itself: its streets are
## lit by its lamps and windows, which needs some dark between them.
const DIMS := 0.3
const TOWN_DIMS := 0.22

## 0 dry to 1 full rain, where the player stands now.
var strength := 0.0

var _rain: GPUParticles3D
var _clock := EASE_SECONDS
var _dimmed := 0.0

## How much of the town's weather reaches a spot (tile coordinates): 1 in town, 0 well away from it.
static func reach(tile: Vector2) -> float:
	var nearest := tile.clamp(TOWN.position, TOWN.end)
	return 1.0 - smoothstep(0.0, FADE, tile.distance_to(nearest))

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
	streak.size = Vector3(0.012, 0.5, 0.012)
	var material := StandardMaterial3D.new()
	material.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED
	material.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA
	material.albedo_color = Color(0.72, 0.76, 0.88, 0.22)
	streak.material = material
	_rain.draw_pass_1 = streak
	_rain.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	add_child(_rain)

## `at` is the player in the world, `tile` the same in tiles; `outside` is false below ground.
func update(at: Vector3, tile: Vector2, outside: bool, sun: DirectionalLight3D, env: Environment, delta: float) -> void:
	_clock += delta
	strength = spell(_clock) * reach(tile) if outside else 0.0
	_rain.emitting = strength > 0.01
	_rain.amount_ratio = strength
	_rain.position = at + Vector3(0, 19, 0)
	# Multiply in and out, so whatever else sets the light keeps its own value.
	var dim := DIMS * strength + (TOWN_DIMS * reach(tile) if outside else 0.0)
	if outside and sun != null and env != null and absf(dim - _dimmed) > 0.001:
		var by := (1.0 - dim) / (1.0 - _dimmed)
		sun.light_energy *= by
		env.ambient_light_energy *= by
		_dimmed = dim

## The light was set afresh (a change of level), so nothing of ours is in it.
func forget() -> void:
	_dimmed = 0.0
