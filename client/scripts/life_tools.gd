extends RefCounted
## The working things people hold that are more than `life.gd`'s few: how each is built and where it sits.

const NAMES := ["sack", "rod", "sickle", "shears", "mower", "board"]

static func make(thing: Node3D, name: String, part: Callable) -> void:
	var wood := Color(0.36, 0.25, 0.15)
	var steel := Color(0.55, 0.57, 0.6)
	var cloth := Color(0.66, 0.55, 0.36)
	match name:
		"board":  # a number held to the chest, big enough to read across a pen
			part.call(thing, _box(0.5, 0.34, 0.03), Vector3.ZERO, Color(0.86, 0.84, 0.76))
			for x: float in [-0.12, 0.02, 0.14]:
				part.call(thing, _box(0.06, 0.2, 0.036), Vector3(x, 0.0, 0.0), Color(0.07, 0.07, 0.08))
		"sack":  # full, tied at the neck
			part.call(thing, _box(0.44, 0.3, 0.28), Vector3.ZERO, cloth)
			part.call(thing, _box(0.36, 0.38, 0.22), Vector3.ZERO, cloth.darkened(0.08))
			part.call(thing, _box(0.1, 0.1, 0.1), Vector3(0.26, 0.02, 0.0), cloth.darkened(0.25))
		"rod":  # along +y from the grip, the line dropping from its tip once tilted
			part.call(thing, _stick(0.014, 1.9), Vector3(0.0, 0.75, 0.0), wood)
			part.call(thing, _stick(0.035, 0.07), Vector3(0.0, 0.08, 0.04), steel)
		"sickle":
			part.call(thing, _stick(0.02, 0.2), Vector3(0.0, 0.02, 0.0), wood)
			part.call(thing, _box(0.045, 0.22, 0.012), Vector3(0.04, 0.22, 0.0), steel)
			part.call(thing, _box(0.2, 0.045, 0.012), Vector3(0.13, 0.33, 0.0), steel)
		"shears":
			for side: float in [-1.0, 1.0]:
				part.call(thing, _box(0.03, 0.3, 0.012), Vector3(side * 0.035, 0.2, 0.0), steel)
				part.call(thing, _stick(0.018, 0.16), Vector3(side * 0.07, 0.0, 0.0), Color(0.6, 0.16, 0.1))
		"mower":  # stands on the ground ahead, its handle up to the hands
			part.call(thing, _box(0.52, 0.2, 0.46), Vector3(0.0, 0.17, 0.78), Color(0.62, 0.18, 0.1))
			part.call(thing, _box(0.24, 0.14, 0.24), Vector3(0.0, 0.34, 0.8), Color(0.16, 0.17, 0.18))
			for x: float in [-0.29, 0.29]:
				for z: float in [0.6, 0.96]:
					part.call(thing, _box(0.07, 0.16, 0.16), Vector3(x, 0.08, z), Color(0.08, 0.08, 0.08))
				part.call(thing, _box(0.025, 0.95, 0.025), Vector3(x * 0.8, 0.6, 0.47), steel)
			for bar: Node3D in [thing.get_child(thing.get_child_count() - 1), thing.get_child(thing.get_child_count() - 4)]:
				bar.rotation.x = -0.62
			part.call(thing, _box(0.5, 0.035, 0.035), Vector3(0.0, 0.98, 0.2), Color(0.1, 0.1, 0.1))

## Put `thing` where it belongs this frame. `hand` and `other` are the right and left hands, in the skeleton's space;
## `posed` is false for a load carried while walking, which rides the shoulder.
static func hold(thing: Node3D, name: String, hand: Vector3, other: Vector3, skeleton: Skeleton3D, posed: bool) -> void:
	var along := Vector3.UP
	match name:
		"mower":
			thing.position = Vector3.ZERO
		"sack":
			if posed:
				thing.position = (hand + other) * 0.5 + Vector3(0.0, -0.02, 0.1)
			else:
				var shoulder := skeleton.get_bone_global_pose(skeleton.find_bone("UpperArm.R")).origin
				thing.position = shoulder + Vector3(0.08, 0.2, -0.04)
		"board":
			thing.position = (hand + other) * 0.5 + Vector3(0.0, 0.1, 0.07)
		"rod":
			along = Vector3(0.0, 0.55, 0.85)
			thing.position = hand
		"sickle":
			along = Vector3(0.25, 0.35, 0.9)
			thing.position = hand
		"shears":
			along = Vector3(0.0, 0.25, 1.0)
			thing.position = (hand + other) * 0.5
	thing.quaternion = Quaternion(Vector3.UP, along.normalized())
	thing.visible = true

static func _box(x: float, y: float, z: float) -> BoxMesh:
	var mesh := BoxMesh.new()
	mesh.size = Vector3(x, y, z)
	return mesh

static func _stick(radius: float, length: float) -> CylinderMesh:
	var mesh := CylinderMesh.new()
	mesh.bottom_radius = radius
	mesh.top_radius = radius
	mesh.height = length
	mesh.radial_segments = 6
	mesh.rings = 1
	return mesh
