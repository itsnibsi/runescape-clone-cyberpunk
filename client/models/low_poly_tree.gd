@tool
extends Node3D
## A chunky low-poly tree or bush, built from a few faceted shapes. `style` picks the kind and `seed_value` the
## individual, so one script gives several different trees.

@export_enum("pine", "broadleaf", "dead") var style := "pine"
@export var seed_value := 1

## `[style, seed]` -> its parts as `[mesh, transform]`. Trees of one kind share them, so that they are drawn in batches.
static var _made := {}

var _rng := RandomNumberGenerator.new()
var _parts := []

func _ready() -> void:
	var kind := [style, seed_value]
	if not _made.has(kind):
		_grow()
		_made[kind] = _parts
	for part: Array in _made[kind]:
		var node := MeshInstance3D.new()
		node.mesh = part[0]
		node.transform = part[1]
		add_child(node, false, Node.INTERNAL_MODE_BACK)

func _grow() -> void:
	_rng.seed = seed_value
	var bark := _material(Color(0.20, 0.14, 0.09))
	match style:
		"pine":
			_limb(bark, Vector3.ZERO, Vector3(0, 1.3, 0), 0.17, 0.12)
			var green := _material(Color(0.12, 0.22, 0.14))
			for tier in 4:
				var radius := 1.15 - tier * 0.23 + _rng.randf_range(-0.08, 0.08)
				_cone(green, Vector3(0, 1.0 + tier * 0.68, 0), radius, 1.15)
		"broadleaf":
			_limb(bark, Vector3.ZERO, Vector3(0.1, 1.9, 0), 0.2, 0.11)
			var leaves := _material(Color(0.24, 0.29, 0.11))
			for clump in 5:
				var at := Vector3(_rng.randf_range(-0.7, 0.7), _rng.randf_range(1.9, 2.9), _rng.randf_range(-0.7, 0.7))
				_blob(leaves, at, _rng.randf_range(0.55, 0.85))
		"dead":
			_limb(bark, Vector3.ZERO, Vector3(0.12, 2.4, 0.05), 0.17, 0.07)
			for branch in 4:
				var from := Vector3(0.08, _rng.randf_range(1.0, 2.2), 0.03)
				var to := from + Vector3(_rng.randf_range(-0.9, 0.9), _rng.randf_range(0.35, 0.9), _rng.randf_range(-0.9, 0.9))
				_limb(bark, from, to, 0.06, 0.02)

func _material(color: Color) -> ShaderMaterial:
	var m := ShaderMaterial.new()
	m.shader = preload("res://models/tree.gdshader")
	m.set_shader_parameter("albedo", color)
	return m

func _add(mesh: Mesh, at: Transform3D) -> void:
	_parts.append([mesh, at])

func _limb(material: Material, from: Vector3, to: Vector3, bottom: float, top: float) -> void:
	var mesh := CylinderMesh.new()
	mesh.bottom_radius = bottom
	mesh.top_radius = top
	mesh.height = from.distance_to(to)
	mesh.radial_segments = 6
	mesh.rings = 0
	mesh.material = material
	var basis := Basis(Quaternion(Vector3.UP, (to - from).normalized()))
	_add(mesh, Transform3D(basis, (from + to) / 2.0))

func _cone(material: Material, at: Vector3, radius: float, height: float) -> void:
	var mesh := CylinderMesh.new()
	mesh.bottom_radius = radius
	mesh.top_radius = 0.0
	mesh.height = height
	mesh.radial_segments = 7
	mesh.rings = 0
	mesh.material = material
	var turn := Basis(Vector3.UP, _rng.randf_range(0.0, TAU))
	_add(mesh, Transform3D(turn, at + Vector3(0, height / 2.0, 0)))

func _blob(material: Material, at: Vector3, radius: float) -> void:
	var mesh := SphereMesh.new()
	mesh.radius = radius
	mesh.height = radius * 1.5
	mesh.radial_segments = 7
	mesh.rings = 3
	mesh.material = material
	_add(mesh, Transform3D(Basis(Vector3.UP, _rng.randf_range(0.0, TAU)), at))
