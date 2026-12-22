## Checks that no map square asks more of the renderer than the game holds 60 fps with: how many lights stand in it and how
## many triangles. The limits sit above the heaviest square that has been measured in play (`studio godot route`), so a
## failure means a square has grown past anything known to run well. Raise one only with a new measurement.

const Models := preload("res://scripts/models.gd")
const Catalogue := preload("res://addons/map_export/catalogue.gd")

## Heaviest on 2026-12-22 (`studio look`, 1600x900): 54 lights and 436 000 triangles at Brakeman's Cross (0, 0), 10.8 ms a
## frame once settled and 15 in its yard; 53 lights at the cokeworks (4, 0), 11.0 ms; 49 in the market (2, 0), 11.9 ms.
const MAX_LIGHTS := 55
const MAX_TRIANGLES := 500_000
const MAX_OBJECTS := 1500

static func check_all() -> PackedStringArray:
	var errors := PackedStringArray()
	var maps := ProjectSettings.globalize_path("res://").path_join("../content/maps").simplify_path()
	var library := Catalogue.library()
	var weights := {}  # object key -> {lights, triangles}
	var report := "--report" in OS.get_cmdline_user_args()
	for file in DirAccess.get_files_at(maps):
		if not file.ends_with(".toml"):
			continue
		var load := weigh(FileAccess.get_file_as_string(maps.path_join(file)), library, weights)
		if report:
			print("SQUARE %-14s %5d objects %4d lights %8d triangles" % [file, load.objects, load.lights, load.triangles])
		errors.append_array(problems(file, load))
	return errors

## `{objects, lights, triangles}` for the text of one square's file. `weights` remembers what each kind of object costs.
static func weigh(text: String, library: RefCounted, weights: Dictionary) -> Dictionary:
	var out := {"objects": 0, "lights": 0, "triangles": 0}
	var keys := RegEx.create_from_string('key = "object\\.([a-z0-9_]+)"')
	for found: RegExMatch in keys.search_all(text):
		var key := found.get_string(1)
		if not weights.has(key):
			weights[key] = cost_of(library.object("object." + key).get("model", ""))
		out.objects += 1
		out.lights += weights[key].lights
		out.triangles += weights[key].triangles
	return out

## `{lights, triangles}` of one model; nothing for one that is not there.
static func cost_of(model: String) -> Dictionary:
	var cost := {"lights": 0, "triangles": 0}
	if not model.is_empty() and ResourceLoader.exists(Models.DIR + model):
		var root := Models.instance(model)
		_count(root, cost)
		root.free()
	return cost

## One line for each limit `load` is over.
static func problems(file: String, load: Dictionary) -> PackedStringArray:
	var errors := PackedStringArray()
	for limit: Array in [["objects", MAX_OBJECTS], ["lights", MAX_LIGHTS], ["triangles", MAX_TRIANGLES]]:
		if load[limit[0]] > limit[1]:
			errors.append("content/maps/%s has %d %s; a square may have %d (square_check.gd)" % [file, load[limit[0]], limit[0], limit[1]])
	return errors

static func _count(node: Node, cost: Dictionary) -> void:
	if node is Light3D:
		cost.lights += 1
	elif node is MeshInstance3D and (node as MeshInstance3D).mesh != null:
		cost.triangles += (node as MeshInstance3D).mesh.get_faces().size() / 3
	for child in node.get_children():
		_count(child, cost)
