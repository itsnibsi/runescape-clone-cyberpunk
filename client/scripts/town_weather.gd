extends Node3D
## The air where the player stands: the light and haze of that stretch of country (`region_air.gd`), rain, which comes and
## goes on its own clock wherever it falls, what drifts by, and how built up the place is: towns hold their water, stay a
## little darker and live by their own lamps. Presentation only.

const Atmosphere := preload("res://scripts/atmosphere.gd")
const AirSound := preload("res://scripts/air_sound.gd")
const RegionAir := preload("res://scripts/region_air.gd")

## The towns, in tiles (x east, y north), and how far outside them their air reaches.
const TOWNS: Array[Rect2] = [Rect2(0, 0, 64, 64), Rect2(102, 8, 82, 38)]
const FADE := 22.0
## A spell of weather, in seconds: it rains for `WET` of every `CYCLE`, starting wet.
const CYCLE := 720.0
const WET := 330.0
const EASE_SECONDS := 20.0
const DROPS := 2600
const MOTES := 420
## The air is set afresh once a place's share of it has moved this much: too little to see, and the sky's reflections cost.
const STEP := 0.025
## How much of the moon and the sky's light full rain takes, and how much the town takes by itself: its streets are
## lit by its lamps and windows, which needs some dark between them.
const DIMS := 0.12
const TOWN_DIMS := 0.18
## How wet a town's ground is in dry spells (open country: `damp` in `region_air.gd`), and how many seconds a soaking takes to dry off.
const TOWN_DAMP := 0.62
const DRIES := 150.0

## 0 dry to 1 full rain, where the player stands now.
var strength := 0.0

var _rain: GPUParticles3D
var _clock := EASE_SECONDS
var _dimmed := -1.0
var _shares := PackedFloat32Array()  # what the air shown was made from
var _air := {}
var _motes: GPUParticles3D
var _sound := AirSound.new()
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
	_make_motes()
	add_child(_sound)

## `at` is the player in the world, `tile` the same in tiles; `outside` is false `below` ground and where a place has a sky of
## its own.
func update(at: Vector3, tile: Vector2, outside: bool, below: bool, sun: DirectionalLight3D, env: Environment, horizon: Node3D, delta: float) -> void:
	_clock += delta
	if outside:
		_breathe(tile, sun, env, horizon)
	var built_up := reach(tile) if outside else 0.0
	var falls: float = _air.rain if outside else 0.0
	strength = spell(_clock) * falls
	_soaked = maxf(strength, _soaked - delta / DRIES)
	Atmosphere.show_weather(lerpf(lerpf(_air.damp, TOWN_DAMP, built_up), 1.0, minf(_soaked, falls)) if outside else 0.25, strength)
	_rain.emitting = strength > 0.01
	_rain.amount_ratio = strength
	_rain.position = at + Vector3(0, 19, 0)
	_sound.mix(_air if outside else {}, built_up, strength, below, delta)
	_motes.emitting = outside and _air.motes > 0.02
	_motes.position = at + Vector3(0, 5, 0)
	var dim := DIMS * strength + TOWN_DIMS * built_up
	if outside and absf(dim - _dimmed) > 0.001:
		sun.light_energy = _air.moon_energy * (1.0 - dim)
		env.ambient_light_energy = _air.ambient_energy * (1.0 - dim)
		_dimmed = dim

## The light was set afresh (a change of level), so nothing of ours is in it.
func forget() -> void:
	_dimmed = -1.0
	_shares.clear()

## Show the air of a place, if it is any different from what is shown.
func _breathe(tile: Vector2, sun: DirectionalLight3D, env: Environment, horizon: Node3D) -> void:
	var share := RegionAir.shares(tile)
	var moved := _shares.is_empty()
	for i in _shares.size():
		# The last step to a place's own air, or out of it, is always taken.
		moved = moved or absf(share[i] - _shares[i]) > STEP or (share[i] != _shares[i] and (share[i] == 0.0 or share[i] == 1.0))
	if not moved:
		return
	_shares = share
	_air = RegionAir.blend(share)
	Atmosphere.apply(env, sun, _air)
	Atmosphere.show_sky(env, _air)
	horizon.breathe(_air)
	_dimmed = -1.0
	var process := _motes.process_material as ParticleProcessMaterial
	process.color = _air.mote
	process.gravity = _air.drift
	_motes.amount_ratio = clampf(_air.motes, 0.0, 1.0)

## What drifts by in some places: chaff over the wheat, soot under the chimneys.
func _make_motes() -> void:
	_motes = GPUParticles3D.new()
	_motes.amount = MOTES
	_motes.lifetime = 7.0
	_motes.preprocess = 7.0
	_motes.emitting = false
	_motes.visibility_aabb = AABB(Vector3(-32, -14, -32), Vector3(64, 30, 64))
	var process := ParticleProcessMaterial.new()
	process.emission_shape = ParticleProcessMaterial.EMISSION_SHAPE_BOX
	process.emission_box_extents = Vector3(22, 6, 22)
	process.direction = Vector3(1, 0, 0)
	process.spread = 60.0
	process.initial_velocity_min = 0.1
	process.initial_velocity_max = 0.7
	process.angle_max = 360.0
	process.angular_velocity_min = -70.0
	process.angular_velocity_max = 70.0
	process.scale_min = 0.5
	process.scale_max = 1.5
	process.damping_min = 0.4
	process.damping_max = 0.6
	_motes.process_material = process
	var flake := QuadMesh.new()
	flake.size = Vector2(0.05, 0.035)
	var material := StandardMaterial3D.new()
	material.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED
	material.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA
	material.billboard_mode = BaseMaterial3D.BILLBOARD_PARTICLES
	material.vertex_color_use_as_albedo = true
	material.vertex_color_is_srgb = true
	material.albedo_color = Color(1, 1, 1, 0.7)
	# None right in front of the lens, as with the rain.
	material.distance_fade_mode = BaseMaterial3D.DISTANCE_FADE_PIXEL_ALPHA
	material.distance_fade_min_distance = 2.5
	material.distance_fade_max_distance = 6.0
	flake.material = material
	_motes.draw_pass_1 = flake
	_motes.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	add_child(_motes)
