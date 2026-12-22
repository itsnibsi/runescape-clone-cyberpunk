extends SceneTree
## Builds a few things that stand in the world (the water spots, a cable spool) from a few solid shapes each:
## `godot --headless --path client -s res://tools/make_item_models.gd`, then commit them.
## Items and worn things are Blender models: `tools/blender/neon/items.py`.

const WOOD := Color(0.48, 0.34, 0.20)
const COPPER := Color(0.78, 0.45, 0.22)
const DARK := Color(0.14, 0.14, 0.13)

func _initialize() -> void:
	_props()
	quit()

## Things that stand in the world. An object's origin is the middle of its anchor tile, and a bigger footprint runs
## east (+x) and north (-z).
func _props() -> void:
	var spool := [
		["cylinder", Vector3(0.86, 0.09, 0.86), Vector3(0.0, 0.05, 0.0), Vector3(0, 0, 0), WOOD.darkened(0.2)],
		["cylinder", Vector3(0.50, 0.46, 0.50), Vector3(0.0, 0.32, 0.0), Vector3(0, 0, 0), COPPER.darkened(0.2)],
		["torus", Vector3(0.62, 0.12, 0.62), Vector3(0.0, 0.24, 0.0), Vector3(3, 0, 0), COPPER],
		["torus", Vector3(0.58, 0.12, 0.58), Vector3(0.0, 0.42, 0.0), Vector3(-4, 0, 2), COPPER.lightened(0.1)],
		["cylinder", Vector3(0.86, 0.09, 0.86), Vector3(0.0, 0.59, 0.0), Vector3(0, 0, 0), WOOD],
		["cylinder", Vector3(0.16, 0.02, 0.16), Vector3(0.0, 0.64, 0.0), Vector3(0, 0, 0), DARK]]
	_save("res://models/cable_spool.tscn", "cable_spool", spool)

	var foam := Color(0.72, 0.80, 0.78)
	_spot("fishing_spot", foam, 3)
	_spot("eel_run", Color(0.64, 0.74, 0.52), 4)
	_spot("deep_water", Color(0.46, 0.62, 0.76), 2)

## Rings on the water with a few bubbles. `still` tells the character code there is nobody here to animate.
func _spot(name: String, color: Color, count: int) -> void:
	var root := Node3D.new()
	root.name = name.to_pascal_case()
	root.set_meta("still", true)
	root.set_script(load("res://models/ripple.gd"))
	for i in count:
		_add(root, "Ring%d" % i, "torus", Vector3(0.84, 0.05, 0.84), Vector3(0.0, 0.03, 0.0), color)
	for at: Vector3 in [Vector3(0.10, 0.04, -0.06), Vector3(-0.12, 0.03, 0.08), Vector3(0.02, 0.03, 0.14)]:
		_add(root, "Bubble", "sphere", Vector3(0.09, 0.07, 0.09), at, color.lightened(0.2))
	_write("res://models/spots/%s.tscn" % name, root)

func _add(root: Node3D, name: String, shape: String, size: Vector3, at: Vector3, color: Color) -> void:
	var node := MeshInstance3D.new()
	node.name = name
	node.mesh = _mesh(shape, size, color)
	node.position = at
	root.add_child(node, true)
	node.owner = root

func _write(path: String, root: Node3D) -> void:
	DirAccess.make_dir_recursive_absolute(path.get_base_dir())
	var scene := PackedScene.new()
	scene.pack(root)
	var error := ResourceSaver.save(scene, path)
	print(path, " ", error_string(error))
	root.free()

func _save(path: String, name: String, parts: Array) -> void:
	var root := Node3D.new()
	root.name = name.to_pascal_case()
	for part: Array in parts:
		var node := MeshInstance3D.new()
		node.mesh = _mesh(part[0], part[1], part[4])
		node.position = part[2]
		node.rotation_degrees = part[3]
		root.add_child(node)
		node.owner = root
	_write(path, root)

func _mesh(shape: String, size: Vector3, color: Color) -> Mesh:
	var material := StandardMaterial3D.new()
	material.albedo_color = color
	material.roughness = 0.75
	var mesh: PrimitiveMesh
	match shape:
		"box":
			mesh = BoxMesh.new()
			mesh.size = size
		"cylinder":
			mesh = CylinderMesh.new()
			mesh.top_radius = size.x / 2.0
			mesh.bottom_radius = size.x / 2.0
			mesh.height = size.y
			mesh.radial_segments = 12
		"sphere":
			# A unit-wide ball squashed to size would need a scaled node, so build the squashed one.
			var ball := SphereMesh.new()
			ball.radius = 0.5
			ball.height = 1.0
			ball.radial_segments = 12
			ball.rings = 6
			var tool := SurfaceTool.new()
			tool.append_from(ball, 0, Transform3D(Basis.from_scale(size), Vector3.ZERO))
			tool.set_material(material)
			return tool.commit()
		"torus":
			mesh = TorusMesh.new()
			mesh.outer_radius = size.x / 2.0
			mesh.inner_radius = size.x / 2.0 - size.y / 2.0
			mesh.rings = 24
			mesh.ring_segments = 8
	mesh.material = material
	return mesh
