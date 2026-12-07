extends Node3D
## A thin amber mark on the ground showing what was clicked: corner brackets around a tile or an object, or a ring
## under a person. It never appears from hovering alone. After `restart` the corners slide out from the middle.

const COLOR := Color(1.0, 0.72, 0.30, 0.85)
const LINE := 0.045
const LIFT := 0.03
const OPEN_SECONDS := 0.18

var _material := StandardMaterial3D.new()
var _shape := ""
var _corners := {}  # corner node -> where it ends up
var _age := OPEN_SECONDS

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
				var corner := Node3D.new()
				add_child(corner)
				_corners[corner] = Vector3(x * width / 2.0, 0.0, z * length / 2.0)
				_bar(corner, Vector3(-x * arm / 2.0, 0.0, 0.0), Vector3(arm, 0.01, LINE))
				_bar(corner, Vector3(0.0, 0.0, -z * arm / 2.0), Vector3(LINE, 0.01, arm))
		_place()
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
		_add(self, torus, Vector3.ZERO).scale.y = 0.2
	position = Vector3(at.x, LIFT, at.z)
	visible = true

## Close the corners up, to open again: called when something new is clicked.
func restart() -> void:
	_age = 0.0
	_place()

## How far the corners are from the middle of the mark.
func spread() -> float:
	return 0.0 if _corners.is_empty() else (_corners.keys()[0] as Node3D).position.length()

func _process(delta: float) -> void:
	if _age < OPEN_SECONDS:
		_age += delta
		_place()

func _place() -> void:
	var open := ease(clampf(_age / OPEN_SECONDS, 0.0, 1.0), 0.4)  # quick, then settling
	for corner: Node3D in _corners:
		corner.position = _corners[corner] * open

func _rebuild(shape: String) -> void:
	_shape = shape
	_corners.clear()
	for child in get_children():
		child.queue_free()

func _bar(on: Node3D, at: Vector3, size: Vector3) -> void:
	var box := BoxMesh.new()
	box.size = size
	_add(on, box, at)

func _add(on: Node3D, mesh: Mesh, at: Vector3) -> MeshInstance3D:
	var part := MeshInstance3D.new()
	part.mesh = mesh
	part.material_override = _material
	part.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	part.position = at
	on.add_child(part)
	return part
