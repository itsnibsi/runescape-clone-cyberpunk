extends Node
## Draws less of the world on a phone, where every separate thing drawn costs a good deal: small things are left out
## once they would be a few pixels tall, and lamps fade out with distance. Buildings and the skyline stay.

## `[longest side in metres, seen from this far]`, smallest first. Anything larger is always drawn.
const SEEN: Array = [[0.6, 24.0], [1.5, 36.0], [3.5, 55.0], [7.0, 85.0]]
const LAMP_SEEN := 40.0
const LAMP_FADE := 10.0

func _enter_tree() -> void:
	get_tree().node_added.connect(_limit)

func _exit_tree() -> void:
	get_tree().node_added.disconnect(_limit)

func _limit(node: Node) -> void:
	if node is MeshInstance3D:
		if node.mesh == null or node.visibility_range_end > 0.0 or node.extra_cull_margin > 0.0:
			return
		var size: Vector3 = node.global_basis.get_scale().abs() * node.mesh.get_aabb().size
		node.visibility_range_end = seen_from(size[size.max_axis_index()])
	elif node is OmniLight3D or node is SpotLight3D:
		node.distance_fade_enabled = true
		node.distance_fade_begin = LAMP_SEEN
		node.distance_fade_length = LAMP_FADE

## How far away something this large is still drawn; 0 is any distance.
static func seen_from(longest: float) -> float:
	for step: Array in SEEN:
		if longest <= step[0]:
			return step[1]
	return 0.0
