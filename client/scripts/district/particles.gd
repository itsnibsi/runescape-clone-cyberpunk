extends Node3D
## Steam rising from vents (`steam`: `[x, y, z]` spots) and rain falling round the camera (`rain: true`).

var life
var _rain: GPUParticles3D

func start(data: Dictionary) -> void:
	for spot: Array in data.get("steam", []):
		_add_steam(Vector3(spot[0], spot[1], spot[2]))
	if data.get("rain", false):
		_add_rain()

func _process(_delta: float) -> void:
	if _rain != null:
		var ahead: Vector3 = -life.camera.global_basis.z
		var over: Vector3 = life.camera.global_position + Vector3(ahead.x, 0.0, ahead.z) * 18.0
		_rain.global_position = Vector3(over.x, life.camera.global_position.y + 14.0, over.z)

func _add_steam(at: Vector3) -> void:
	var puffs := GPUParticles3D.new()
	var how := ParticleProcessMaterial.new()
	how.emission_shape = ParticleProcessMaterial.EMISSION_SHAPE_SPHERE
	how.emission_sphere_radius = 0.25
	how.direction = Vector3.UP
	how.spread = 14.0
	how.initial_velocity_min = 0.5
	how.initial_velocity_max = 1.1
	how.gravity = Vector3(0.15, 0.12, 0.0)
	how.scale_min = 0.6
	how.scale_max = 1.3
	var grow := Curve.new()
	grow.add_point(Vector2(0.0, 0.25))
	grow.add_point(Vector2(1.0, 1.0))
	var grow_map := CurveTexture.new()
	grow_map.curve = grow
	how.scale_curve = grow_map
	var fade := Gradient.new()
	fade.offsets = PackedFloat32Array([0.0, 0.2, 1.0])
	fade.colors = PackedColorArray([Color(1, 1, 1, 0.0), Color(1, 1, 1, 0.3), Color(1, 1, 1, 0.0)])
	var fade_map := GradientTexture1D.new()
	fade_map.gradient = fade
	how.color_ramp = fade_map
	var soft := GradientTexture2D.new()
	soft.fill = GradientTexture2D.FILL_RADIAL
	soft.fill_from = Vector2(0.5, 0.5)
	soft.fill_to = Vector2(1.0, 0.5)
	var dot := Gradient.new()
	dot.colors = PackedColorArray([Color(1, 1, 1, 0.8), Color(1, 1, 1, 0.0)])
	soft.gradient = dot
	var skin := StandardMaterial3D.new()
	skin.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA
	# Lit at the corners, not at every pixel: a puff is soft enough that it looks the same (worst pixel 4 levels of
	# 255), and forty vents of them overlapping cost about 0.8 ms of GPU the other way.
	skin.shading_mode = BaseMaterial3D.SHADING_MODE_PER_VERTEX
	skin.billboard_mode = BaseMaterial3D.BILLBOARD_PARTICLES
	skin.billboard_keep_scale = true
	skin.vertex_color_use_as_albedo = true
	skin.albedo_color = Color(0.62, 0.66, 0.72)
	skin.albedo_texture = soft
	var quad := QuadMesh.new()
	quad.size = Vector2(1.8, 1.8)
	quad.material = skin
	puffs.process_material = how
	puffs.draw_pass_1 = quad
	puffs.amount = 24
	puffs.lifetime = 4.0
	puffs.preprocess = 4.0
	puffs.position = at
	add_child(puffs)

func _add_rain() -> void:
	_rain = GPUParticles3D.new()
	var how := ParticleProcessMaterial.new()
	how.emission_shape = ParticleProcessMaterial.EMISSION_SHAPE_BOX
	how.emission_box_extents = Vector3(35.0, 1.0, 35.0)
	how.direction = Vector3(0.08, -1.0, 0.03)
	how.spread = 2.0
	how.initial_velocity_min = 22.0
	how.initial_velocity_max = 27.0
	how.gravity = Vector3.ZERO
	var streak := StandardMaterial3D.new()
	streak.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED
	streak.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA
	streak.billboard_mode = BaseMaterial3D.BILLBOARD_FIXED_Y
	streak.albedo_color = Color(0.65, 0.75, 0.9, 0.12)
	var quad := QuadMesh.new()
	quad.size = Vector2(0.013, 0.6)
	quad.material = streak
	_rain.process_material = how
	_rain.draw_pass_1 = quad
	_rain.amount = 5000
	_rain.lifetime = 1.3
	_rain.preprocess = 1.3
	_rain.local_coords = false
	_rain.visibility_aabb = AABB(Vector3(-50, -40, -50), Vector3(100, 60, 100))
	add_child(_rain)
