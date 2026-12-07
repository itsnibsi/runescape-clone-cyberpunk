## Keeps map nodes on the tile grid while they are dragged in the editor. Does nothing in the game.

static func watch(node: Node3D) -> void:
	# The root of a piece being edited on its own must stay at the origin.
	if Engine.is_editor_hint() and node.get_tree().edited_scene_root != node:
		node.set_notify_transform(true)

## For things that stand on a tile: the middle of it.
static func to_centre(node: Node3D) -> void:
	_move(node, Vector3(floorf(node.position.x) + 0.5, 0.0, floorf(node.position.z) + 0.5))

## For ground: a tile corner.
static func to_corner(node: Node3D) -> void:
	_move(node, Vector3(roundf(node.position.x), 0.0, roundf(node.position.z)))

static func _move(node: Node3D, to: Vector3) -> void:
	if not node.position.is_equal_approx(to):
		node.position = to
