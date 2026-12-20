extends SceneTree
## Writes the City district's area scene from `city_map.json` (made by `tools/world/megacity.py`):
## `godot --headless --path client -s res://tools/make_city.gd`, then export the maps.
## The scene is generated: change the layout in the Python and run both again rather than editing it by hand.

const Scatter := preload("res://addons/map_export/scatter.gd")
const DATA := "res://tools/city_map.json"
const SCENE := "res://areas/city/city.tscn"

func _initialize() -> void:
	var data: Dictionary = JSON.parse_string(FileAccess.get_file_as_string(DATA))
	var area := Scatter.new("city", 1)
	for rect: Array in data.ground:
		area.ground(rect[0], int(rect[1]), int(rect[2]), int(rect[3]), int(rect[4]))
	for placed: Array in data.objects:
		area.object(placed[0], int(placed[1]), int(placed[2]), int(placed[3]))
	for spec: Dictionary in data.npcs:
		area.npc(spec.key, int(spec.x), int(spec.y), int(spec.wander))
		if spec.route.is_empty():
			continue
		var people := area.root.find_child("People", true, false)
		var person := people.get_child(people.get_child_count() - 1) as Node3D
		for stop: Array in spec.route:
			var node: Node3D = (load("res://addons/map_export/nodes/map_waypoint.gd") as Script).new()
			node.name = "Stop"
			person.add_child(node, true)
			node.owner = area.root
			node.position = Vector3(stop[0] + 0.5, 0, -(stop[1] + 0.5)) - person.position
	quit(0 if area.save(SCENE, true) else 1)
