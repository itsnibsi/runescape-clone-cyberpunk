## Catalogue models (`res://models/`), with a loud placeholder for a missing one.

const DIR := "res://models/"

static func instance(model: String) -> Node3D:
	if not model.is_empty() and ResourceLoader.exists(DIR + model):
		var scene := load(DIR + model) as PackedScene
		if scene != null:
			var node := scene.instantiate()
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
