extends SceneTree
## Builds the simple item models in `res://models/items/`, and what shows on a character in `res://models/worn/`, from a
## few solid shapes each:
## `godot --headless --path client -s res://tools/make_item_models.gd`, then commit them.

const DIR := "res://models/items/"
const WORN_DIR := "res://models/worn/"
## The hard hat's brim, in metres up the character; hair above it is trimmed away.
const BRIM := 1.765

const STEEL := Color(0.42, 0.40, 0.38)
const RUST := Color(0.52, 0.28, 0.15)
const COPPER := Color(0.78, 0.45, 0.22)
const WOOD := Color(0.48, 0.34, 0.20)
const CLOTH := Color(0.45, 0.47, 0.38)
const TIN := Color(0.66, 0.67, 0.66)
const FISH := Color(0.48, 0.58, 0.56)
const PAPER := Color(0.62, 0.66, 0.46)
const WRAP := Color(0.66, 0.50, 0.26)
const DARK := Color(0.14, 0.14, 0.13)
const RED := Color(0.60, 0.17, 0.12)
const HAT := Color(0.80, 0.58, 0.12)
const CANVAS := Color(0.42, 0.38, 0.24)
const LEATHER := Color(0.36, 0.25, 0.16)

func _initialize() -> void:
	DirAccess.make_dir_recursive_absolute(DIR)
	# Each part: [shape, size, position, turn in degrees, colour].
	var models := {
		"scrap_steel": [["box", Vector3(0.42, 0.05, 0.26), Vector3(0.0, 0.05, 0.0), Vector3(0, 15, 6), STEEL],
			["box", Vector3(0.30, 0.05, 0.12), Vector3(0.05, 0.11, 0.03), Vector3(0, -35, -10), RUST],
			["cylinder", Vector3(0.07, 0.34, 0.07), Vector3(-0.06, 0.10, -0.07), Vector3(0, 40, 90), STEEL]],
		"raw_canal_fish": [["sphere", Vector3(0.40, 0.11, 0.16), Vector3(0.0, 0.07, 0.0), Vector3(0, 0, 0), FISH],
			["prism", Vector3(0.14, 0.13, 0.04), Vector3(-0.24, 0.07, 0.0), Vector3(90, 0, -90), FISH],
			["sphere", Vector3(0.035, 0.035, 0.035), Vector3(0.12, 0.11, 0.055), Vector3(0, 0, 0), DARK]],
		"scrip": [["box", Vector3(0.30, 0.015, 0.17), Vector3(0.0, 0.01, 0.0), Vector3(0, 8, 0), PAPER],
			["box", Vector3(0.30, 0.015, 0.17), Vector3(0.02, 0.03, 0.01), Vector3(0, -14, 0), PAPER.lightened(0.15)],
			["box", Vector3(0.05, 0.02, 0.19), Vector3(0.02, 0.045, 0.01), Vector3(0, -14, 0), RUST]],
		"copper_wire": [["torus", Vector3(0.36, 0.07, 0.36), Vector3(0.0, 0.04, 0.0), Vector3(0, 0, 0), COPPER],
			["torus", Vector3(0.30, 0.07, 0.30), Vector3(0.02, 0.09, 0.01), Vector3(6, 0, 0), COPPER.darkened(0.15)]],
		"spent_cell": [["cylinder", Vector3(0.14, 0.32, 0.14), Vector3(0.0, 0.07, 0.0), Vector3(0, 30, 90), DARK],
			["cylinder", Vector3(0.145, 0.10, 0.145), Vector3(0.0, 0.07, 0.0), Vector3(0, 30, 90), RED],
			["cylinder", Vector3(0.06, 0.37, 0.06), Vector3(0.0, 0.07, 0.0), Vector3(0, 30, 90), TIN]],
		"rag": [["box", Vector3(0.36, 0.03, 0.30), Vector3(0.0, 0.02, 0.0), Vector3(0, 10, 0), CLOTH],
			["box", Vector3(0.24, 0.04, 0.18), Vector3(0.04, 0.055, -0.03), Vector3(4, -30, 8), CLOTH.darkened(0.2)],
			["box", Vector3(0.12, 0.05, 0.14), Vector3(-0.09, 0.06, 0.06), Vector3(-10, 45, -6), CLOTH.lightened(0.15)]],
		"empty_tin": [["cylinder", Vector3(0.20, 0.24, 0.20), Vector3(0.0, 0.12, 0.0), Vector3(0, 0, 0), TIN],
			["cylinder", Vector3(0.205, 0.12, 0.205), Vector3(0.0, 0.11, 0.0), Vector3(0, 0, 0), RED],
			["cylinder", Vector3(0.17, 0.01, 0.17), Vector3(0.0, 0.245, 0.0), Vector3(0, 0, 0), DARK]],
		"pipe_wrench": [["box", Vector3(0.46, 0.05, 0.07), Vector3(-0.05, 0.05, 0.0), Vector3(0, 0, 0), RED],
			["box", Vector3(0.10, 0.06, 0.18), Vector3(0.20, 0.05, 0.03), Vector3(0, 0, 0), STEEL],
			["box", Vector3(0.14, 0.06, 0.05), Vector3(0.27, 0.05, 0.10), Vector3(0, 0, 0), STEEL],
			["box", Vector3(0.12, 0.06, 0.05), Vector3(0.26, 0.05, -0.04), Vector3(0, 0, 0), STEEL]],
		"plank": [["box", Vector3(0.80, 0.07, 0.17), Vector3(0.0, 0.04, 0.0), Vector3(0, 12, 0), WOOD],
			["cylinder", Vector3(0.025, 0.07, 0.025), Vector3(0.30, 0.09, -0.06), Vector3(8, 0, 12), STEEL],
			["cylinder", Vector3(0.025, 0.07, 0.025), Vector3(-0.28, 0.09, 0.07), Vector3(-10, 0, -6), STEEL]],
		"ration_bar": [["box", Vector3(0.28, 0.07, 0.13), Vector3(0.0, 0.04, 0.0), Vector3(0, 20, 0), WRAP],
			["box", Vector3(0.10, 0.075, 0.135), Vector3(0.0, 0.04, 0.0), Vector3(0, 20, 0), DARK],
			["box", Vector3(0.035, 0.03, 0.12), Vector3(0.15, 0.04, -0.055), Vector3(0, 20, 0), TIN]],
		"bin_lid": [["cylinder", Vector3(0.46, 0.035, 0.46), Vector3(0.0, 0.025, 0.0), Vector3(0, 0, 0), TIN],
			["cylinder", Vector3(0.30, 0.03, 0.30), Vector3(0.0, 0.055, 0.0), Vector3(0, 0, 0), STEEL],
			["torus", Vector3(0.14, 0.05, 0.14), Vector3(0.0, 0.08, 0.0), Vector3(0, 0, 0), DARK]],
		"hard_hat": [["dome", Vector3(0.28, 0.13, 0.30), Vector3(0.0, 0.015, 0.0), Vector3(0, 20, 0), HAT],
			["cylinder", Vector3(0.34, 0.016, 0.34), Vector3(0.0, 0.012, 0.0), Vector3(0, 0, 0), HAT.darkened(0.15)],
			["box", Vector3(0.05, 0.02, 0.26), Vector3(0.0, 0.138, 0.0), Vector3(0, 20, 0), HAT.darkened(0.15)]],
		"canvas_pack": [["box", Vector3(0.28, 0.14, 0.34), Vector3(0.0, 0.07, 0.0), Vector3(0, 15, 0), CANVAS],
			["box", Vector3(0.20, 0.05, 0.14), Vector3(0.01, 0.16, 0.05), Vector3(0, 15, 0), CANVAS.darkened(0.2)],
			["box", Vector3(0.04, 0.02, 0.36), Vector3(-0.08, 0.145, 0.0), Vector3(0, 15, 0), LEATHER],
			["box", Vector3(0.04, 0.02, 0.36), Vector3(0.08, 0.145, -0.04), Vector3(0, 15, 0), LEATHER]],
		"work_gloves": [["box", Vector3(0.14, 0.05, 0.20), Vector3(-0.09, 0.03, 0.0), Vector3(0, 12, 0), LEATHER],
			["box", Vector3(0.05, 0.04, 0.11), Vector3(-0.005, 0.03, 0.03), Vector3(0, 45, 0), LEATHER],
			["box", Vector3(0.14, 0.05, 0.20), Vector3(0.10, 0.03, -0.03), Vector3(0, -20, 0), LEATHER.darkened(0.15)],
			["box", Vector3(0.14, 0.055, 0.05), Vector3(-0.112, 0.03, -0.10), Vector3(0, 12, 0), CANVAS]],
	}
	for name: String in models:
		_save(DIR + name + ".tscn", name, models[name])

	# What shows on a character. The hat is fitted: placed as around the body the model was skinned with (it faces +z).
	# Things in a hand are placed from the wrist: +y runs down the hand, +z away from the body, and forwards is -x for
	# the right hand and +x for the left. The metadata says which bone carries a piece, or which part of the model it
	# brings out.
	var head := Vector3(0.0, BRIM, 0.045)
	_save(WORN_DIR + "hard_hat.tscn", "hard_hat", [
		["dome", Vector3(0.27, 0.125, 0.30), head, Vector3(0, 0, 0), HAT],
		["cylinder", Vector3(0.31, 0.014, 0.31), head + Vector3(0.0, 0.0, 0.012), Vector3(0, 0, 0), HAT.darkened(0.15)],
		["box", Vector3(0.045, 0.02, 0.13), head + Vector3(0.0, 0.118, 0.0), Vector3(0, 0, 0), HAT.darkened(0.15)]],
		{"bone": "Head", "fitted": true, "hair": "trim", "brim": BRIM})
	# Held by the end of the handle, the jaws forwards and down.
	var turn := Basis(Vector3.BACK, deg_to_rad(140.0)) * Basis(Vector3.RIGHT, deg_to_rad(90.0))
	var grip := Transform3D(turn.scaled_local(Vector3.ONE * 0.8), Vector3(0.0, 0.07, -0.01)) 		* Transform3D(Basis.IDENTITY, Vector3(0.17, -0.05, 0.0))
	_save(WORN_DIR + "pipe_wrench.tscn", "pipe_wrench", models.pipe_wrench, {"bone": "Wrist.R"}, grip)
	# Flat against the outside of the left hand.
	var palm := Vector3(0.0, 0.07, 0.05)
	_save(WORN_DIR + "bin_lid.tscn", "bin_lid", [
		["cylinder", Vector3(0.46, 0.03, 0.46), palm, Vector3(90, 0, 0), TIN],
		["cylinder", Vector3(0.30, 0.03, 0.30), palm + Vector3(0.0, 0.0, 0.025), Vector3(90, 0, 0), STEEL],
		["torus", Vector3(0.14, 0.05, 0.14), palm + Vector3(0.0, 0.0, 0.05), Vector3(90, 0, 0), DARK]],
		{"bone": "Wrist.L"})
	_save(WORN_DIR + "canvas_pack.tscn", "canvas_pack", [], {"body_part": "Backpack"})
	quit()

func _save(path: String, name: String, parts: Array, meta := {}, place := Transform3D.IDENTITY) -> void:
	DirAccess.make_dir_recursive_absolute(path.get_base_dir())
	var root := Node3D.new()
	root.name = name.to_pascal_case()
	for key: String in meta:
		root.set_meta(key, meta[key])
	for part: Array in parts:
		var node := MeshInstance3D.new()
		node.mesh = _mesh(part[0], part[1], part[4])
		node.position = part[2]
		node.rotation_degrees = part[3]
		node.transform = place * node.transform
		root.add_child(node)
		node.owner = root
	var scene := PackedScene.new()
	scene.pack(root)
	var error := ResourceSaver.save(scene, path)
	print(path, " ", error_string(error))
	root.free()

func _mesh(shape: String, size: Vector3, color: Color) -> Mesh:
	var material := StandardMaterial3D.new()
	material.albedo_color = color
	material.roughness = 0.75
	var mesh: PrimitiveMesh
	match shape:
		"box":
			mesh = BoxMesh.new()
			mesh.size = size
		"prism":
			mesh = PrismMesh.new()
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
		"dome":
			# The top half of a ball, `size.y` high above its position.
			var half := SphereMesh.new()
			half.radius = 0.5
			half.height = 0.5
			half.is_hemisphere = true
			half.radial_segments = 16
			half.rings = 6
			var builder := SurfaceTool.new()
			builder.append_from(half, 0, Transform3D(Basis.from_scale(Vector3(size.x, size.y * 2.0, size.z)), Vector3.ZERO))
			builder.set_material(material)
			return builder.commit()
		"torus":
			mesh = TorusMesh.new()
			mesh.outer_radius = size.x / 2.0
			mesh.inner_radius = size.x / 2.0 - size.y / 2.0
			mesh.rings = 24
			mesh.ring_segments = 8
	mesh.material = material
	return mesh
