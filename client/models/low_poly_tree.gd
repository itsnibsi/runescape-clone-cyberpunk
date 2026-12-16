@tool
extends Node3D
## A low-poly tree or bush. `style` picks the kind and `seed_value` the individual, so one script gives several
## different trees. Each is one mesh with its colour in the vertices: bark, and leaves lighter where the sky reaches.

@export_enum("pine", "broadleaf", "dead", "bush") var style := "pine"
@export var seed_value := 1

## `[style, seed]` -> its mesh. Trees of one kind share it, so that they are drawn in batches.
static var _made := {}

const BARK := Color(0.24, 0.17, 0.11)
const DEAD_BARK := Color(0.38, 0.34, 0.28)
const NEEDLES := [Color(0.10, 0.21, 0.14), Color(0.13, 0.25, 0.15), Color(0.09, 0.18, 0.13)]
const LEAVES := [Color(0.26, 0.33, 0.11), Color(0.32, 0.36, 0.12), Color(0.20, 0.28, 0.10), Color(0.39, 0.34, 0.12)]

var _rng := RandomNumberGenerator.new()
var _tool: SurfaceTool

func _ready() -> void:
	var kind := [style, seed_value]
	if not _made.has(kind):
		_made[kind] = _grow()
	var node := MeshInstance3D.new()
	node.mesh = _made[kind]
	add_child(node, false, Node.INTERNAL_MODE_BACK)

func _grow() -> ArrayMesh:
	_rng.seed = seed_value
	_tool = SurfaceTool.new()
	_tool.begin(Mesh.PRIMITIVE_TRIANGLES)
	match style:
		"pine": _pine()
		"broadleaf": _broadleaf()
		"dead": _dead()
		"bush":
			for clump in 4:
				var at := Vector3(_rng.randf_range(-0.28, 0.28), _rng.randf_range(0.16, 0.34), _rng.randf_range(-0.25, 0.25))
				_crown(at, Vector3(0.3, 0.25, 0.3) * _rng.randf_range(0.8, 1.15))
	_tool.generate_normals()
	var mesh := _tool.commit()
	var material := ShaderMaterial.new()
	material.shader = preload("res://models/tree.gdshader")
	mesh.surface_set_material(0, material)
	return mesh

func _pine() -> void:
	_limb(BARK, Vector3.ZERO, Vector3(0.03, 1.4, 0), 0.19, 0.12)
	_limb(BARK, Vector3(0.03, 1.4, 0), Vector3(0.0, 4.0, 0.02), 0.12, 0.03)
	var tiers := 7
	for tier in tiers:
		var t := float(tier) / float(tiers - 1)
		var y := lerpf(0.95, 3.75, t)
		var radius := lerpf(1.35, 0.32, t) * _rng.randf_range(0.88, 1.1)
		var colour: Color = NEEDLES[_rng.randi() % NEEDLES.size()].lightened(t * 0.10)
		_skirt(colour, y, radius, lerpf(0.95, 0.75, t), _rng.randf_range(0.0, TAU))

## One tier of boughs: a cone whose rim is ragged, long boughs drooping and short ones lifted.
func _skirt(colour: Color, y: float, radius: float, height: float, turn: float) -> void:
	var points := 14
	var rim: Array[Vector3] = []
	for i in points:
		var a := turn + TAU * float(i) / float(points)
		var reach := radius * (1.0 if i % 2 == 0 else 0.58) * _rng.randf_range(0.85, 1.12)
		var droop := -0.22 if i % 2 == 0 else 0.06
		rim.append(Vector3(cos(a) * reach, y + droop * radius, sin(a) * reach))
	var tip := Vector3(0, y + height, 0)
	var under := Vector3(0, y + height * 0.22, 0)
	for i in points:
		var a := rim[i]
		var b := rim[(i + 1) % points]
		_face(colour * _rng.randf_range(0.88, 1.12), tip, a, b)
		_face(colour.darkened(0.45), under, b, a)

func _broadleaf() -> void:
	var fork := Vector3(_rng.randf_range(-0.12, 0.12), 1.45, _rng.randf_range(-0.12, 0.12))
	_limb(BARK, Vector3.ZERO, fork, 0.23, 0.15)
	var boughs := 4
	for i in boughs:
		var a := TAU * float(i) / float(boughs) + _rng.randf_range(-0.4, 0.4)
		var end := fork + Vector3(cos(a) * _rng.randf_range(0.7, 1.05), _rng.randf_range(0.75, 1.35), sin(a) * _rng.randf_range(0.7, 1.05))
		_limb(BARK, fork, end, 0.12, 0.05)
		_crown(end + Vector3(0, 0.25, 0), Vector3(0.82, 0.62, 0.82) * _rng.randf_range(0.85, 1.15))
	var top := fork + Vector3(0, 1.75, 0)
	_limb(BARK, fork, top, 0.12, 0.05)
	_crown(top + Vector3(0, 0.3, 0), Vector3(1.0, 0.78, 1.0))

func _dead() -> void:
	var knee := Vector3(0.14, 1.5, 0.04)
	_limb(DEAD_BARK, Vector3.ZERO, knee, 0.2, 0.13)
	_limb(DEAD_BARK, knee, Vector3(-0.02, 3.3, 0.1), 0.13, 0.035)
	for i in 6:
		var a := TAU * float(i) / 6.0 + _rng.randf_range(-0.5, 0.5)
		var from := knee.lerp(Vector3(-0.02, 3.3, 0.1), _rng.randf_range(-0.2, 0.75))
		var mid := from + Vector3(cos(a) * 0.55, _rng.randf_range(0.2, 0.55), sin(a) * 0.55)
		_limb(DEAD_BARK, from, mid, 0.07, 0.04)
		for twig in 2:
			var b := a + _rng.randf_range(-0.9, 0.9)
			_limb(DEAD_BARK, mid, mid + Vector3(cos(b) * 0.4, _rng.randf_range(0.15, 0.6), sin(b) * 0.4), 0.035, 0.008)

## A clump of leaves: an icosahedron split once and knocked out of round, each face its own green, dark underneath.
func _crown(centre: Vector3, radii: Vector3) -> void:
	var p := (1.0 + sqrt(5.0)) / 2.0
	var corners: Array[Vector3] = [Vector3(-1, p, 0), Vector3(1, p, 0), Vector3(-1, -p, 0), Vector3(1, -p, 0),
		Vector3(0, -1, p), Vector3(0, 1, p), Vector3(0, -1, -p), Vector3(0, 1, -p),
		Vector3(p, 0, -1), Vector3(p, 0, 1), Vector3(-p, 0, -1), Vector3(-p, 0, 1)]
	var faces := [[0, 11, 5], [0, 5, 1], [0, 1, 7], [0, 7, 10], [0, 10, 11], [1, 5, 9], [5, 11, 4], [11, 10, 2], [10, 7, 6], [7, 1, 8],
		[3, 9, 4], [3, 4, 2], [3, 2, 6], [3, 6, 8], [3, 8, 9], [4, 9, 5], [2, 4, 11], [6, 2, 10], [8, 6, 7], [9, 8, 1]]
	var pushed := {}
	var base: Color = LEAVES[_rng.randi() % LEAVES.size()]
	var out := func(direction: Vector3) -> Vector3:
		var key := Vector3i((direction.normalized() * 100.0).round())
		if not pushed.has(key):
			pushed[key] = centre + direction.normalized() * radii * _rng.randf_range(0.78, 1.18)
		return pushed[key]
	for face: Array in faces:
		var a: Vector3 = corners[face[0]].normalized()
		var b: Vector3 = corners[face[1]].normalized()
		var c: Vector3 = corners[face[2]].normalized()
		var ab := (a + b).normalized()
		var bc := (b + c).normalized()
		var ca := (c + a).normalized()
		for tri: Array in [[a, ab, ca], [ab, b, bc], [ca, bc, c], [ab, bc, ca]]:
			var up: float = (tri[0].y + tri[1].y + tri[2].y) / 3.0
			var shade := lerpf(0.55, 1.22, up * 0.5 + 0.5) * _rng.randf_range(0.88, 1.12)
			_face(base * shade, out.call(tri[0]), out.call(tri[1]), out.call(tri[2]))

## One flat triangle, its corners given anticlockwise seen from outside (Godot draws clockwise ones).
func _face(colour: Color, a: Vector3, b: Vector3, c: Vector3) -> void:
	var linear := colour.srgb_to_linear()
	linear.a = 1.0
	for corner: Vector3 in [a, c, b]:
		_tool.set_smooth_group(-1)
		_tool.set_color(linear)
		_tool.add_vertex(corner)

func _limb(colour: Color, from: Vector3, to: Vector3, bottom: float, top: float) -> void:
	var basis := Basis(Quaternion(Vector3.UP, (to - from).normalized()))
	var sides := 6
	for i in sides:
		var a := TAU * float(i) / float(sides)
		var b := TAU * float(i + 1) / float(sides)
		var p0 := from + basis * Vector3(cos(a) * bottom, 0, sin(a) * bottom)
		var p1 := from + basis * Vector3(cos(b) * bottom, 0, sin(b) * bottom)
		var p2 := to + basis * Vector3(cos(b) * top, 0, sin(b) * top)
		var p3 := to + basis * Vector3(cos(a) * top, 0, sin(a) * top)
		var tone := colour * _rng.randf_range(0.82, 1.15)
		_face(tone, p0, p2, p1)
		_face(tone, p0, p3, p2)
