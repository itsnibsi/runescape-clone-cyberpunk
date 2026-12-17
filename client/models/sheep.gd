extends Node3D
## A sheep built from boxes, in the same way as `feral_dog.gd`: a fleece on four dark legs, and a head that goes down to
## graze when it stands. `set_motion` takes 0 standing, 1 walking, 2 running.

const FLEECE := Color(0.66, 0.62, 0.53)
const FACE := Color(0.13, 0.11, 0.10)

var _motion := 0
var _time := 0.0
var _legs: Array[Node3D] = []
var _body: Node3D
var _head: Node3D

func _ready() -> void:
	_time = randf() * 20.0
	_body = Node3D.new()
	_body.position.y = 0.58
	add_child(_body)
	_box(_body, Vector3.ZERO, Vector3(0.48, 0.42, 0.78), FLEECE)
	_box(_body, Vector3(0.0, 0.14, -0.08), Vector3(0.4, 0.22, 0.56), FLEECE.lightened(0.08))
	_head = Node3D.new()
	_head.position = Vector3(0.0, 0.14, 0.4)
	_body.add_child(_head)
	_box(_head, Vector3(0.0, 0.0, 0.14), Vector3(0.2, 0.22, 0.32), FACE)
	_box(_head, Vector3(0.0, 0.13, 0.06), Vector3(0.24, 0.12, 0.2), FLEECE)
	_box(_head, Vector3(-0.16, 0.06, 0.08), Vector3(0.14, 0.05, 0.08), FACE)
	_box(_head, Vector3(0.16, 0.06, 0.08), Vector3(0.14, 0.05, 0.08), FACE)
	_box(_body, Vector3(0.0, 0.08, -0.43), Vector3(0.1, 0.16, 0.1), FLEECE)
	for corner: Vector2 in [Vector2(-1, 1), Vector2(1, 1), Vector2(-1, -1), Vector2(1, -1)]:
		var leg := Node3D.new()
		leg.position = Vector3(corner.x * 0.16, -0.16, corner.y * 0.28)
		_body.add_child(leg)
		_box(leg, Vector3(0.0, -0.21, 0.0), Vector3(0.09, 0.42, 0.09), FACE)
		_legs.append(leg)

func set_motion(motion: int) -> void:
	_motion = motion

func _process(delta: float) -> void:
	_time += delta
	var swing := 0.0 if _motion == 0 else sin(_time * (8.0 if _motion == 1 else 14.0)) * 0.5
	_legs[0].rotation.x = swing
	_legs[3].rotation.x = swing
	_legs[1].rotation.x = -swing
	_legs[2].rotation.x = -swing
	# Grazing comes in spells: head down for a while, then up to see who is being counted.
	var grazing := _motion == 0 and sin(_time * 0.31) > -0.2
	var want := 1.15 + sin(_time * 3.0) * 0.08 if grazing else 0.0
	_head.rotation.x = lerpf(_head.rotation.x, want, 1.0 - exp(-4.0 * delta))

func _box(parent: Node3D, at: Vector3, size: Vector3, colour: Color) -> void:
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
