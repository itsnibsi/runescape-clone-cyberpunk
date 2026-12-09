extends Node3D
## A lean, ragged dog built from boxes: four legs that swing when it moves, a tail that wags and a body that breathes.
## It stands where `character.gd` expects an animated body: `set_motion` takes 0 standing, 1 walking, 2 running.

@export var fur := Color(0.33, 0.27, 0.21)
@export var dark := Color(0.16, 0.13, 0.11)
@export var belly := Color(0.5, 0.42, 0.33)
## The whole animal, smaller for vermin.
@export var size := 1.0

var _motion := 0
var _time := 0.0
var _legs: Array[Node3D] = []  # front left, front right, back left, back right
var _body: Node3D
var _tail: Node3D
var _head: Node3D

func _ready() -> void:
	var animal := Node3D.new()
	animal.scale = Vector3.ONE * size
	add_child(animal)
	_body = Node3D.new()
	_body.position.y = 0.52
	animal.add_child(_body)
	_box(_body, Vector3(0.0, 0.0, 0.0), Vector3(0.3, 0.3, 0.7), fur)
	_box(_body, Vector3(0.0, -0.1, 0.02), Vector3(0.24, 0.12, 0.5), belly)
	_head = Node3D.new()
	_head.position = Vector3(0.0, 0.14, 0.42)
	_body.add_child(_head)
	_box(_head, Vector3.ZERO, Vector3(0.2, 0.2, 0.22), fur)
	_box(_head, Vector3(0.0, -0.04, 0.17), Vector3(0.11, 0.1, 0.16), dark)
	_box(_head, Vector3(-0.08, 0.13, -0.02), Vector3(0.05, 0.1, 0.06), dark)
	_box(_head, Vector3(0.08, 0.13, -0.02), Vector3(0.05, 0.1, 0.06), dark)
	_tail = Node3D.new()
	_tail.position = Vector3(0.0, 0.1, -0.35)
	_body.add_child(_tail)
	_box(_tail, Vector3(0.0, 0.08, -0.1), Vector3(0.06, 0.06, 0.28), dark).rotation.x = 0.7
	for corner: Vector2 in [Vector2(-1, 1), Vector2(1, 1), Vector2(-1, -1), Vector2(1, -1)]:
		var leg := Node3D.new()
		leg.position = Vector3(corner.x * 0.1, -0.12, corner.y * 0.27)
		_body.add_child(leg)
		_box(leg, Vector3(0.0, -0.18, 0.0), Vector3(0.08, 0.36, 0.08), dark)
		_legs.append(leg)

func set_motion(motion: int) -> void:
	_motion = motion

func _process(delta: float) -> void:
	var pace: float = [0.0, 9.0, 15.0][_motion]
	_time += delta * (pace if pace > 0.0 else 2.0)
	var swing := sin(_time) * (0.0 if _motion == 0 else 0.7 if _motion == 2 else 0.5)
	# Diagonal pairs move together.
	_legs[0].rotation.x = swing
	_legs[3].rotation.x = swing
	_legs[1].rotation.x = -swing
	_legs[2].rotation.x = -swing
	_body.position.y = 0.52 + (absf(sin(_time)) * 0.03 if _motion > 0 else sin(_time) * 0.008)
	_tail.rotation.y = sin(_time * (1.5 if _motion == 0 else 0.6)) * 0.4
	_head.rotation.x = sin(_time * 0.5) * 0.04

func _box(parent: Node3D, at: Vector3, size: Vector3, colour: Color) -> MeshInstance3D:
	var mesh := BoxMesh.new()
	mesh.size = size
	var material := StandardMaterial3D.new()
	material.albedo_color = colour
	material.roughness = 0.95
	mesh.material = material
	var node := MeshInstance3D.new()
	node.mesh = mesh
	node.position = at
	parent.add_child(node)
	return node
