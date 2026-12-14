extends Node3D
## A thin amber mark on the ground showing what was clicked: corner brackets around a tile, a person or an object. It never appears from hovering alone. After `restart` the corners slide out from the middle.

const TileSpace := preload("res://scripts/tile_space.gd")
const Accessibility := preload("res://scripts/ui/accessibility.gd")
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

## Brackets at the corners of a `width` x `length` rectangle centred on `at`, lying on the ground (`at.y` is ignored).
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
				_bar(corner, Vector3(-x * arm, 0.0, 0.0))
				_bar(corner, Vector3(0.0, 0.0, -z * arm))
	position = Vector3(at.x, 0.0, at.z)
	_place()
	visible = true

## Close the corners up, to open again: called when something new is clicked.
func restart() -> void:
	_age = OPEN_SECONDS if Accessibility.reduced_motion else 0.0
	_place()

## How far the corners are from the middle of the mark.
func spread() -> float:
	if _corners.is_empty():
		return 0.0
	var corner: Vector3 = (_corners.keys()[0] as Node3D).position
	return Vector2(corner.x, corner.z).length()

func _process(delta: float) -> void:
	if _age < OPEN_SECONDS:
		_age += delta
		_place()

func _place() -> void:
	var open := ease(clampf(_age / OPEN_SECONDS, 0.0, 1.0), 0.4)  # quick, then settling
	for corner: Node3D in _corners:
		var offset: Vector3 = _corners[corner] * open
		corner.position = _on_ground(offset)
		# Each arm runs from the corner to a point on the ground, so it tips with the slope.
		for bar: Node3D in corner.get_children():
			var arm: Vector3 = bar.get_meta("arm")
			var run: Vector3 = _on_ground(offset + arm) - corner.position
			var along := run.normalized()
			var side := along.cross(Vector3.UP).normalized()
			bar.transform = Transform3D(Basis(along * (run.length() / arm.length()), side.cross(along), side), run / 2.0)

## The point `offset` from the middle of the mark, just over the ground there.
func _on_ground(offset: Vector3) -> Vector3:
	return Vector3(offset.x, TileSpace.surface(position.x + offset.x, position.z + offset.z) + LIFT, offset.z)

func _rebuild(shape: String) -> void:
	_shape = shape
	_corners.clear()
	for child in get_children():
		child.queue_free()

## A line from a corner along `arm`; `_place` lays it down.
func _bar(on: Node3D, arm: Vector3) -> void:
	var box := BoxMesh.new()
	box.size = Vector3(arm.length(), 0.01, LINE)
	_add(on, box, Vector3.ZERO).set_meta("arm", arm)

func _add(on: Node3D, mesh: Mesh, at: Vector3) -> MeshInstance3D:
	var part := MeshInstance3D.new()
	part.mesh = mesh
	part.material_override = _material
	part.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	part.position = at
	on.add_child(part)
	return part
