extends RefCounted
## The open rail cart a new character arrives on, built from plain shapes. Its front is +Z. Stands in until it gets a
## model of its own along with the rest of the town's art.

const WOOD := Color(0.36, 0.29, 0.22)
const IRON := Color(0.17, 0.17, 0.18)
const TARP := Color(0.31, 0.34, 0.28)
const LAMP := Color(1.0, 0.72, 0.38)

static func build() -> Node3D:
	var cart := Node3D.new()
	_box(cart, Vector3(1.5, 0.1, 2.8), Vector3(0, 0.15, 0), WOOD)
	_box(cart, Vector3(1.6, 0.08, 2.9), Vector3(0, 0.07, 0), IRON)
	for side: float in [-1.0, 1.0]:
		_box(cart, Vector3(0.06, 0.28, 2.8), Vector3(0.75 * side, 0.34, 0), WOOD)
		for end: float in [-1.0, 1.0]:
			var wheel := CylinderMesh.new()
			wheel.top_radius = 0.2
			wheel.bottom_radius = 0.2
			wheel.height = 0.1
			var node := _add(cart, wheel, Vector3(0.82 * side, 0.12, 0.95 * end), IRON)
			node.rotation.z = PI / 2.0
	_box(cart, Vector3(0.6, 0.55, 0.6), Vector3(-0.38, 0.47, -1.0), WOOD)
	_box(cart, Vector3(0.55, 0.4, 0.7), Vector3(0.36, 0.4, -0.95), TARP)
	_box(cart, Vector3(0.07, 1.7, 0.07), Vector3(0.62, 1.0, 1.3), IRON)
	var glow := _box(cart, Vector3(0.18, 0.24, 0.18), Vector3(0.62, 1.95, 1.3), LAMP)
	var lit: StandardMaterial3D = glow.material_override
	lit.emission_enabled = true
	lit.emission = LAMP
	lit.emission_energy_multiplier = 2.0
	var light := OmniLight3D.new()
	light.light_color = LAMP
	light.omni_range = 7.0
	light.light_energy = 1.4
	light.position = Vector3(0.62, 1.95, 1.5)
	cart.add_child(light)
	return cart

static func _box(to: Node3D, size: Vector3, at: Vector3, colour: Color) -> MeshInstance3D:
	var mesh := BoxMesh.new()
	mesh.size = size
	return _add(to, mesh, at, colour)

static func _add(to: Node3D, mesh: Mesh, at: Vector3, colour: Color) -> MeshInstance3D:
	var node := MeshInstance3D.new()
	node.mesh = mesh
	node.position = at
	var material := StandardMaterial3D.new()
	material.albedo_color = colour
	material.roughness = 0.9
	node.material_override = material
	to.add_child(node)
	return node
