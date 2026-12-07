## An editor-only post with a label, so spawn points can be seen and picked.

static func add(node: Node3D, text: String, color: Color) -> void:
	if not Engine.is_editor_hint():
		return
	var post := MeshInstance3D.new()
	var capsule := CapsuleMesh.new()
	capsule.radius = 0.25
	capsule.height = 1.6
	post.mesh = capsule
	post.position.y = 0.8
	var material := StandardMaterial3D.new()
	material.albedo_color = color
	post.material_override = material
	node.add_child(post, false, Node.INTERNAL_MODE_BACK)
	var label := Label3D.new()
	label.text = text
	label.billboard = BaseMaterial3D.BILLBOARD_ENABLED
	label.position.y = 2.0
	node.add_child(label, false, Node.INTERNAL_MODE_BACK)
