extends SceneTree
## Builds `models/grain/wheat.tscn`: one tuft of standing wheat covering about two tiles, a plain mesh so a square draws
## all of them in one batch. `godot --headless --path client -s res://tools/make_wheat.gd`.

func _initialize() -> void:
	var rng := RandomNumberGenerator.new()
	rng.seed = 7
	var tool := SurfaceTool.new()
	tool.begin(Mesh.PRIMITIVE_TRIANGLES)
	for i in 46:
		var at := Vector3(rng.randf_range(-1.0, 1.0), 0.0, rng.randf_range(-1.0, 1.0))
		var turn := rng.randf() * TAU
		var side := Vector3(cos(turn), 0.0, sin(turn)) * 0.035
		var top := at + Vector3(rng.randf_range(-0.15, 0.15), rng.randf_range(0.75, 1.05), rng.randf_range(-0.15, 0.15))
		var stem := Color(0.50, 0.42, 0.14).lerp(Color(0.66, 0.53, 0.2), rng.randf())
		var ear := Color(0.82, 0.64, 0.24).lerp(Color(0.72, 0.52, 0.17), rng.randf())
		var head := top + Vector3(0, 0.24, 0)
		var fat := side * 2.2
		tool.set_normal(Vector3.UP)
		for point: Array in [[at - side, stem], [at + side, stem], [top, stem],
				[top - fat * 0.3, ear], [top + Vector3(0, 0.1, 0) + fat, ear], [head, ear],
				[top - fat * 0.3, ear], [head, ear], [top + Vector3(0, 0.1, 0) - fat, ear]]:
			tool.set_color(point[1])
			tool.add_vertex(point[0])
	var material := StandardMaterial3D.new()
	material.vertex_color_use_as_albedo = true
	material.vertex_color_is_srgb = true
	material.cull_mode = BaseMaterial3D.CULL_DISABLED
	material.roughness = 1.0
	var mesh := tool.commit()
	mesh.surface_set_material(0, material)
	var node := MeshInstance3D.new()
	node.name = "Wheat"
	node.mesh = mesh
	node.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	var scene := PackedScene.new()
	scene.pack(node)
	ResourceSaver.save(scene, "res://models/grain/wheat.tscn")
	node.free()
	print("WHEAT_OK")
	quit()
