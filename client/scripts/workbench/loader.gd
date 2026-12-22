## What the workbench can show, and building it fresh from disk. A subject is a `.tscn` or `.glb` under
## `res://models/`, or a set: a `.json` in `res://workbench_sets/` that stands several models next to each other.

const MODELS := "res://models/"
const SETS := "res://workbench_sets/"
const Character := preload("res://scripts/character.gd")
const NeonMaterials := preload("res://scripts/neon_materials.gd")
## Models here are bodies, shown through `character.gd` as the game shows them.
const BODIES := ["characters/", "creatures/", "spots/"]

## Why the last `build` returned null.
var error := ""

static func subjects() -> Array[String]:
	var found: Array[String] = []
	_walk(MODELS, found)
	_walk(SETS, found)
	found.sort()
	return found

static func _walk(dir: String, found: Array[String]) -> void:
	for sub in DirAccess.get_directories_at(dir):
		_walk(dir.path_join(sub) + "/", found)
	var files := DirAccess.get_files_at(dir)
	for file in files:
		var kind := file.get_extension()
		if kind == "json" and dir.begins_with(SETS):
			found.append(dir + file)
		elif kind == "tscn" and dir.begins_with(MODELS):
			found.append(dir + file)
		elif kind == "glb" and dir.begins_with(MODELS) and not (file.get_basename() + ".tscn") in files:
			found.append(dir + file)

static func is_body(path: String) -> bool:
	for folder: String in BODIES:
		if path.begins_with(MODELS + folder):
			return true
	return false

## Every file the subject is made of, for noticing changes.
static func files_of(path: String) -> Array[String]:
	var files: Array[String] = [path]
	if path.get_extension() == "json":
		var data: Variant = JSON.parse_string(FileAccess.get_file_as_string(path))
		if data is Dictionary and data.get("items") is Array:
			for item: Variant in data.items:
				if item is Dictionary and item.has("model"):
					for file in files_of(MODELS + str(item.model)):
						if not file in files:
							files.append(file)
	elif path.get_extension() == "tscn":
		for line in FileAccess.get_file_as_string(path).split("\n"):
			if not line.begins_with("[ext_resource"):
				continue
			var at := line.find("path=\"res://models/")
			if at < 0:
				continue
			var from := at + 6
			var dep := line.substr(from, line.find("\"", from) - from)
			for file in files_of(dep):
				if not file in files:
					files.append(file)
	return files

## The subject as a new node, read from disk now, or null with `error` set.
func build(path: String) -> Node3D:
	error = ""
	if not FileAccess.file_exists(path):
		error = "%s is not there" % path
		return null
	match path.get_extension():
		"json": return _build_set(path)
		"glb": return _glb(path)
	if is_body(path):
		return _body(path)
	return _scene(path)

func _scene(path: String) -> Node3D:
	var packed := ResourceLoader.load(path, "PackedScene", ResourceLoader.CACHE_MODE_IGNORE) as PackedScene
	if packed == null or not packed.can_instantiate():
		error = "%s does not load (Output has the reason)" % path
		return null
	var node := packed.instantiate()
	if not node is Node3D:
		node.free()
		error = "%s is not a 3D model: its root is not a Node3D" % path
		return null
	# An instanced .glb comes from Godot's import cache, which only the editor refreshes: read it from the file instead.
	for child: Node in node.get_children():
		if child is Node3D and child.scene_file_path.get_extension() == "glb":
			var fresh := _glb(child.scene_file_path)
			if fresh == null:
				node.free()
				return null
			fresh.name = child.name
			fresh.transform = child.transform
			var index := child.get_index()
			node.remove_child(child)
			child.free()
			node.add_child(fresh)
			node.move_child(fresh, index)
	return node

func _glb(path: String) -> Node3D:
	var document := GLTFDocument.new()
	var state := GLTFState.new()
	if document.append_from_file(ProjectSettings.globalize_path(path), state) != OK:
		error = "%s is not a readable glTF file" % path
		return null
	var node := document.generate_scene(state) as Node3D
	if node == null:
		error = "%s has nothing in it to show" % path
	else:
		NeonMaterials.apply(node)
	return node

func _body(path: String) -> Node3D:
	ResourceLoader.load(path, "PackedScene", ResourceLoader.CACHE_MODE_REPLACE)
	var body: Node3D = Character.new()
	if not body.setup(path.trim_prefix(MODELS)):
		body.free()
		error = "%s does not work as a body (see character.gd)" % path
		return null
	return body

## `{"items": [{"model": "rail.tscn", "at": [east, south], "turn": degrees, "up": 1.5}]}`, in metres.
func _build_set(path: String) -> Node3D:
	var data: Variant = JSON.parse_string(FileAccess.get_file_as_string(path))
	if not data is Dictionary or not data.get("items") is Array:
		error = "%s needs {\"items\": [...]}" % path
		return null
	var root := Node3D.new()
	for item: Variant in data.items:
		if not item is Dictionary or not item.has("model"):
			root.free()
			error = "%s: every item needs a \"model\"" % path
			return null
		var piece := build(MODELS + str(item.model))
		if piece == null:
			root.free()
			return null
		var holder := Node3D.new()
		var at: Array = item.get("at", [0, 0])
		holder.position = Vector3(at[0], item.get("up", 0.0), at[1])
		holder.rotation_degrees.y = item.get("turn", 0.0)
		holder.add_child(piece)
		root.add_child(holder)
	# "lights": [[east, up, south, "#colour", energy, range], ...] for the pools of light a place is lit by.
	for lamp: Variant in data.get("lights", []):
		var light := OmniLight3D.new()
		light.position = Vector3(lamp[0], lamp[1], lamp[2])
		light.light_color = Color.html(lamp[3])
		light.light_energy = lamp[4]
		light.omni_range = lamp[5]
		light.omni_attenuation = 1.4
		root.add_child(light)
	return root
