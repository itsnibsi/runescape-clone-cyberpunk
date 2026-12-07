## A standing person from simple shapes: boots, a long coat, head and cap. The cap's peak points along +z, so facing
## reads at a glance. Rigged, animated characters replace this in step 8b.

const HEIGHT := 1.7
const SKIN := Color(0.62, 0.45, 0.35)
const DARK := Color(0.13, 0.12, 0.11)

static func build(coat: Color) -> Node3D:
	var root := Node3D.new()
	for side: float in [-0.11, 0.11]:
		_part(root, _box(0.14, 0.45, 0.18), Vector3(side, 0.225, 0.0), DARK)
	var body := CylinderMesh.new()
	body.top_radius = 0.2
	body.bottom_radius = 0.3
	body.height = 0.85
	body.radial_segments = 10
	_part(root, body, Vector3(0.0, 0.83, 0.0), coat)
	_part(root, _box(0.52, 0.18, 0.26), Vector3(0.0, 1.18, 0.0), coat)
	for side: float in [-0.31, 0.31]:
		_part(root, _box(0.11, 0.55, 0.13), Vector3(side, 0.98, 0.0), coat.darkened(0.2))
	var head := SphereMesh.new()
	head.radius = 0.16
	head.height = 0.32
	head.radial_segments = 10
	head.rings = 6
	_part(root, head, Vector3(0.0, 1.45, 0.0), SKIN)
	_part(root, _box(0.3, 0.1, 0.3), Vector3(0.0, 1.59, 0.0), DARK)
	_part(root, _box(0.22, 0.04, 0.14), Vector3(0.0, 1.55, 0.19), DARK)
	return root

static func _box(x: float, y: float, z: float) -> BoxMesh:
	var mesh := BoxMesh.new()
	mesh.size = Vector3(x, y, z)
	return mesh

static func _part(root: Node3D, mesh: Mesh, at: Vector3, color: Color) -> void:
	var part := MeshInstance3D.new()
	part.mesh = mesh
	part.position = at
	var material := StandardMaterial3D.new()
	material.albedo_color = color
	material.roughness = 0.85
	part.material_override = material
	root.add_child(part)
