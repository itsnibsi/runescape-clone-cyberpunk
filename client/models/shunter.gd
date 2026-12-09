extends Node3D
## A rail yard maintenance unit that never stopped working: a squat tracked body, two arms and one lamp for an eye. It
## stands where `character.gd` expects an animated body: `set_motion` takes 0 standing, 1 walking, 2 running.

const HULL := Color(0.55, 0.42, 0.1)
const STEEL := Color(0.3, 0.29, 0.28)
const DARK := Color(0.09, 0.09, 0.09)
const EYE := Color(1.0, 0.25, 0.1)

var _motion := 0
var _time := 0.0
var _hull: Node3D
var _arms: Array[Node3D] = []

func _ready() -> void:
	for side: float in [-1.0, 1.0]:
		_box(self, Vector3(side * 0.34, 0.17, 0.0), Vector3(0.2, 0.34, 0.9), DARK)
	_hull = Node3D.new()
	add_child(_hull)
	_box(_hull, Vector3(0.0, 0.62, -0.05), Vector3(0.58, 0.52, 0.68), HULL)
	_box(_hull, Vector3(0.0, 0.95, -0.15), Vector3(0.42, 0.16, 0.36), STEEL)
	_box(_hull, Vector3(0.0, 1.16, 0.08), Vector3(0.28, 0.24, 0.26), STEEL)
	_box(_hull, Vector3(0.0, 1.17, 0.22), Vector3(0.12, 0.1, 0.04), EYE, 2.5)
	_box(_hull, Vector3(0.0, 0.62, 0.3), Vector3(0.5, 0.1, 0.04), DARK)
	for side: float in [-1.0, 1.0]:
		var arm := Node3D.new()
		arm.position = Vector3(side * 0.4, 0.82, 0.0)
		_hull.add_child(arm)
		_box(arm, Vector3(0.0, -0.2, 0.06), Vector3(0.12, 0.46, 0.12), STEEL)
		_box(arm, Vector3(0.0, -0.44, 0.24), Vector3(0.12, 0.12, 0.34), HULL)
		_box(arm, Vector3(0.0, -0.44, 0.46), Vector3(0.2, 0.06, 0.12), DARK)
		_arms.append(arm)

func set_motion(motion: int) -> void:
	_motion = motion

func _process(delta: float) -> void:
	_time += delta * ([2.0, 7.0, 11.0][_motion] as float)
	_hull.position.y = sin(_time) * (0.02 if _motion > 0 else 0.008)
	for i in _arms.size():
		_arms[i].rotation.x = sin(_time * 0.5 + i * PI) * (0.25 if _motion > 0 else 0.07)

func _box(parent: Node3D, at: Vector3, size: Vector3, colour: Color, glow := 0.0) -> void:
	var mesh := BoxMesh.new()
	mesh.size = size
	var material := StandardMaterial3D.new()
	material.albedo_color = colour
	material.roughness = 0.7
	if glow > 0.0:
		material.emission_enabled = true
		material.emission = colour
		material.emission_energy_multiplier = glow
	mesh.material = material
	var node := MeshInstance3D.new()
	node.mesh = mesh
	node.position = at
	parent.add_child(node)
