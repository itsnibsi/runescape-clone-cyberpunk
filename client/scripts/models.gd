## Catalogue models (`res://models/`), with a loud placeholder for a missing one.

const DIR := "res://models/"

## The model's scene, or null if there is none.
static func scene(model: String) -> PackedScene:
	if model.is_empty() or not ResourceLoader.exists(DIR + model):
		return null
	return load(DIR + model) as PackedScene

static func instance(model: String) -> Node3D:
	return from_scene(scene(model), model)

## `instance` with the scene already loaded, for a worker thread, which should not load anything itself.
static func from_scene(packed: PackedScene, model: String) -> Node3D:
	if packed != null:
		var node := packed.instantiate()
		if node is Node3D:
			return node
		node.free()
	push_warning("missing model '%s'" % model)
	var box := MeshInstance3D.new()
	var mesh := BoxMesh.new()
	mesh.size = Vector3(0.6, 0.6, 0.6)
	box.mesh = mesh
	box.position.y = 0.3
	var material := StandardMaterial3D.new()
	material.albedo_color = Color.MAGENTA
	box.material_override = material
	var root := Node3D.new()
	root.add_child(box)
	return root
