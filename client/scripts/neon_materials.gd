@tool
extends RefCounted
## The neon kit's shared materials: `nk_main` and the few beside it, by name. A model says which it wants by naming its own
## materials so (`tools/blender/neon/nk.py`); this swaps the shared ones in, at import and on the workbench.

const DIR := "res://models/neon/materials/"

static func apply(root: Node) -> void:
	for node: Node in root.find_children("*", "MeshInstance3D", true, false) + [root]:
		if not node is MeshInstance3D or (node as MeshInstance3D).mesh == null:
			continue
		var mesh := (node as MeshInstance3D).mesh
		for i in mesh.get_surface_count():
			var material := mesh.surface_get_material(i)
			if material == null or not material.resource_name.begins_with("nk_"):
				continue
			var path := DIR + material.resource_name + ".tres"
			if ResourceLoader.exists(path):
				mesh.surface_set_material(i, load(path))
			else:
				push_error("no shared material %s" % material.resource_name)
