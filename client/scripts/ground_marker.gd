extends Node3D
## A thin amber mark on the ground showing what was clicked: corner brackets around a tile or an object, or a ring
## under a person. It never appears from hovering alone.

const COLOR := Color(1.0, 0.72, 0.30, 0.85)
const LINE := 0.045
const LIFT := 0.03

var _material := StandardMaterial3D.new()
var _shape := ""

func _init() -> void:
	_material.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED
	_material.albedo_color = COLOR
	_material.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA
	visible = false

## Brackets at the corners of a `width` x `length` rectangle centred on `at`.
func show_brackets(at: Vector3, width: float, length: float) -> void:
	var wanted := "brackets %s %s" % [width, length]
	if wanted != _shape:
		_rebuild(wanted)
		var arm := minf(minf(width, length) * 0.28, 0.45)
		for x: float in [-1.0, 1.0]:
			for z: float in [-1.0, 1.0]:
				var corner := Vector3(x * width / 2.0, 0.0, z * length / 2.0)
				_bar(corner + Vector3(-x * arm / 2.0, 0.0, 0.0), Vector3(arm, 0.01, LINE))
				_bar(corner + Vector3(0.0, 0.0, -z * arm / 2.0), Vector3(LINE, 0.01, arm))
	position = Vector3(at.x, LIFT, at.z)
	visible = true

func show_ring(at: Vector3) -> void:
	if _shape != "ring":
		_rebuild("ring")
		var torus := TorusMesh.new()
		torus.inner_radius = 0.42
		torus.outer_radius = 0.42 + LINE
		torus.rings = 40
		torus.ring_segments = 4
		_add(torus, Vector3.ZERO).scale.y = 0.2
	position = Vector3(at.x, LIFT, at.z)
	visible = true

func _rebuild(shape: String) -> void:
	_shape = shape
	for child in get_children():
		child.queue_free()

func _bar(at: Vector3, size: Vector3) -> void:
	var box := BoxMesh.new()
	box.size = size
	_add(box, at)

func _add(mesh: Mesh, at: Vector3) -> MeshInstance3D:
	var part := MeshInstance3D.new()
	part.mesh = mesh
	part.material_override = _material
	part.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	part.position = at
	add_child(part)
	return part
