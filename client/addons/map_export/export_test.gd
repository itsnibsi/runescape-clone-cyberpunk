extends SceneTree
## Exporter tests: `godot --headless --path client -s res://addons/map_export/export_test.gd`.
## Builds small scenes in code and prints `EXPORT_OK` or `EXPORT_FAIL:<reason>`.

const DIR := "res://addons/map_export/"

var _failures := PackedStringArray()

func _initialize() -> void:
	var exporter: Script = load(DIR + "exporter.gd")
	if exporter == null:
		print("EXPORT_FAIL:no exporter")
		quit(1)
		return
	_exact_output(exporter)
	_bad_scenes(exporter)
	for failure in _failures:
		print("EXPORT_FAIL:", failure)
	if _failures.is_empty():
		print("EXPORT_OK")
	quit(0 if _failures.is_empty() else 1)

## A 3x2 patch with one water tile painted over it, a turned fence inside a folder node, an NPC and the spawn.
func _exact_output(exporter: Script) -> void:
	var root := _area()
	_ground(root, "Dirt", "dirt", Vector2i(3, 2), Vector3(4, 0, -7))
	_ground(root, "Pond", "water", Vector2i(1, 1), Vector3(6, 0, -8))
	var folder := Node3D.new()
	folder.position = Vector3(4, 0, -7)
	root.add_child(folder)
	var fence := _add(folder, "map_object", "Fence", Vector3(1.5, 0, -1.5))
	fence.key = "object.chain_fence"
	fence.rotation_degrees.y = 90.0
	var npc := _add(root, "map_npc_spawn", "Mara", Vector3(4.5, 0, -7.5))
	npc.key = "npc.dockhand_mara"
	_add(root, "map_player_spawn", "Spawn", Vector3(4.5, 0, -8.5))

	var expected := "\n".join([
		"# Generated from the Godot scene of the same name. Do not edit.",
		"version = 1",
		"area = \"yard\"",
		"spawn = { x = 4, y = 8 }",
		"",
		"[ground]",
		"x = 4",
		"y = 7",
		"rows = [",
		"  \"ddw\",",
		"  \"ddd\",",
		"]",
		"",
		"[[object]]",
		"key = \"object.chain_fence\"",
		"x = 5",
		"y = 8",
		"rot = 1",
		"",
		"[[npc]]",
		"key = \"npc.dockhand_mara\"",
		"x = 4",
		"y = 7",
		""])
	var result: Dictionary = exporter.export_area(root)
	if not result.errors.is_empty():
		_failures.append("unexpected errors: %s" % [result.errors])
	elif result.text != expected:
		_failures.append("output differs:\n%s" % result.text)
	root.free()

func _bad_scenes(exporter: Script) -> void:
	_expect_error(exporter, "Nudged", "off the tile grid", func(root: Node3D) -> void:
		var o := _add(root, "map_object", "Nudged", Vector3(1.3, 0, -1.5))
		o.key = "object.slag_heap")
	_expect_error(exporter, "Raised", "off the tile grid", func(root: Node3D) -> void:
		var o := _add(root, "map_object", "Raised", Vector3(1.5, 1.0, -1.5))
		o.key = "object.slag_heap")
	_expect_error(exporter, "Skewed", "quarter turns", func(root: Node3D) -> void:
		var o := _add(root, "map_object", "Skewed", Vector3(1.5, 0, -1.5))
		o.key = "object.slag_heap"
		o.rotation_degrees.y = 45.0)
	_expect_error(exporter, "Tilted", "quarter turns", func(root: Node3D) -> void:
		var o := _add(root, "map_object", "Tilted", Vector3(1.5, 0, -1.5))
		o.key = "object.slag_heap"
		o.rotation_degrees.x = 90.0)
	_expect_error(exporter, "Stretched", "scaled", func(root: Node3D) -> void:
		var o := _add(root, "map_object", "Stretched", Vector3(1.5, 0, -1.5))
		o.key = "object.slag_heap"
		o.scale = Vector3(2, 1, 1))
	_expect_error(exporter, "Nameless", "no content key", func(root: Node3D) -> void:
		_add(root, "map_object", "Nameless", Vector3(1.5, 0, -1.5)))
	_expect_error(exporter, "Turned", "cannot be rotated", func(root: Node3D) -> void:
		var g := _ground(root, "Turned", "dirt", Vector2i(1, 1), Vector3(0, 0, 0))
		g.rotation_degrees.y = 90.0)
	_expect_error(exporter, "Second", "second player spawn", func(root: Node3D) -> void:
		_add(root, "map_player_spawn", "First", Vector3(0.5, 0, -0.5))
		_add(root, "map_player_spawn", "Second", Vector3(1.5, 0, -0.5)))

func _expect_error(exporter: Script, node_name: String, message: String, build: Callable) -> void:
	var root := _area()
	_ground(root, "Floor", "dirt", Vector2i(4, 4), Vector3(0, 0, 0))
	build.call(root)
	var errors: PackedStringArray = exporter.export_area(root).errors
	if errors.size() != 1 or not errors[0].contains(node_name) or not errors[0].contains(message):
		_failures.append("%s: expected one '%s' error, got %s" % [node_name, message, errors])
	root.free()

func _area() -> Node3D:
	var root: Node3D = load(DIR + "nodes/map_area.gd").new()
	root.area = "yard"
	return root

func _add(parent: Node, script: String, node_name: String, at: Vector3) -> Node3D:
	var node: Node3D = load(DIR + "nodes/%s.gd" % script).new()
	node.name = node_name
	node.position = at
	parent.add_child(node)
	return node

func _ground(parent: Node, node_name: String, surface: String, size: Vector2i, at: Vector3) -> Node3D:
	var node := _add(parent, "map_ground", node_name, at)
	node.surface = surface
	node.size = size
	return node
