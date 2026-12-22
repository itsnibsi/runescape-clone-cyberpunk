## People as the game draws them: painted and dressed by `character.gd`, standing still. A model file by itself is only
## the bare build, the same for nearly everyone.

const Character := preload("res://scripts/character.gd")
const Models := preload("res://scripts/models.gd")
## Into the standing clip, past the first frame's stiffness.
const POSE_AT := 0.4

static func is_person(model: String) -> bool:
	return model.begins_with("characters/")

## A node for an NPC's or item's `model`.
static func make(model: String) -> Node3D:
	if not is_person(model) or not ResourceLoader.exists(Models.DIR + model):
		return Models.instance(model)
	var person := Character.new()
	person.setup(model)
	person.pace = 2  # posed by hand, once: a square full of people that move would cost every frame
	person.ready.connect(func() -> void:
		person.tend(POSE_AT, 0)
		person.pace = 0)
	return person
