extends RefCounted
## Boxes and lamps for models that are built in code, so a handful of lines makes a station or a tram.

## A box of `size` centred at `at`, in this colour; `glow` makes it a lit panel and `see_through` a roof you can see
## someone under.
static func box(parent: Node3D, at: Vector3, size: Vector3, color: Color, glow := false, see_through := false) -> MeshInstance3D:
	var mesh := BoxMesh.new()
	mesh.size = size
	var material := StandardMaterial3D.new()
	material.albedo_color = color
	material.roughness = 0.85
	if glow:
		material.emission_enabled = true
		material.emission = color
		material.emission_energy_multiplier = 1.4
	if see_through:
		material.albedo_color.a = 0.4
		material.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA
	mesh.material = material
	var node := MeshInstance3D.new()
	node.mesh = mesh
	node.position = at
	parent.add_child(node)
	return node

## A cylinder, standing, for wheels (laid on its side by `turn`) and posts.
static func tube(parent: Node3D, at: Vector3, radius: float, height: float, color: Color, turn := false) -> MeshInstance3D:
	var mesh := CylinderMesh.new()
	mesh.top_radius = radius
	mesh.bottom_radius = radius
	mesh.height = height
	var material := StandardMaterial3D.new()
	material.albedo_color = color
	material.roughness = 0.8
	material.metallic = 0.3
	mesh.material = material
	var node := MeshInstance3D.new()
	node.mesh = mesh
	node.position = at
	if turn:
		node.rotation.z = PI / 2.0
	parent.add_child(node)
	return node

## Words on a surface, readable from the front.
static func words(parent: Node3D, at: Vector3, text: String, size: float, color: Color) -> Label3D:
	var label := Label3D.new()
	label.text = text
	label.position = at
	label.pixel_size = size
	label.modulate = color
	label.outline_size = 0
	label.double_sided = false
	parent.add_child(label)
	return label
