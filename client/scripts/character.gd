extends Node3D
## An animated person: one of the models in `client/models/`, repainted, playing `Idle`, `Walk` or `Run`.
## The art is Quaternius' modular characters, which all share one skeleton and clip names.

const HEIGHT := 1.86
const CLIPS := ["Idle", "Walk", "Run"]  # in the order of `GameConnection.entity_motion`
const BLEND_SECONDS := 0.15
const SKIN := Color(0.82, 0.60, 0.44)  # warmer than the pack's, which turns grey in the evening light

## How fast the ground must pass, in m/s, for each model's feet not to skate: measured from its clips.
const STRIDE := {
	"characters/worker.tscn": {"Walk": 1.06, "Run": 2.34},
	"characters/traveller.tscn": {"Walk": 1.32, "Run": 2.99},
}
## How fast the server moves people: a tile per 600 ms walking, two running.
const GROUND_SPEED := {"Walk": 1.0 / 0.6, "Run": 2.0 / 0.6}

var _player: AnimationPlayer
var _stride := {}
var _clip := ""

## `coat` repaints the jacket (the traveller's two greens on the body, not the backpack); null leaves it alone.
func setup(model: String, coat: Variant = null) -> bool:
	var scene: PackedScene = load("res://models/" + model)
	if scene == null:
		return false
	var body: Node3D = scene.instantiate()
	add_child(body)
	# A painted variant says which build it is, and which of the pack's materials to recolour.
	_stride = STRIDE.get(body.get_meta("build", model), {})
	_repaint(body, coat, body.get_meta("paint", {}))
	var players := body.find_children("*", "AnimationPlayer", true, false)
	if players.is_empty():
		return false
	_player = players[0]
	for clip: String in CLIPS:
		if _player.has_animation(clip):
			_player.get_animation(clip).loop_mode = Animation.LOOP_LINEAR
	play(0)
	return true

## 0 standing, 1 walking, 2 running.
func play(motion: int) -> void:
	var wanted: String = CLIPS[motion]
	if wanted == _clip or _player == null or not _player.has_animation(wanted):
		return
	_clip = wanted
	var speed: float = GROUND_SPEED[wanted] / _stride[wanted] if _stride.has(wanted) else 1.0
	_player.play(wanted, BLEND_SECONDS, speed)

func clip() -> String:
	return _clip

func _repaint(body: Node3D, coat: Variant, paint: Dictionary) -> void:
	for mesh: MeshInstance3D in body.find_children("*", "MeshInstance3D", true, false):
		for i in mesh.mesh.get_surface_count():
			var material := mesh.mesh.surface_get_material(i) as BaseMaterial3D
			if material == null:
				continue
			var color: Variant = null
			if paint.has(material.resource_name):
				color = paint[material.resource_name]
			elif material.resource_name == "Skin":
				color = SKIN
			elif coat != null and mesh.name.ends_with("Body"):
				if material.resource_name == "LightGreen":
					color = coat
				elif material.resource_name == "Green":
					color = (coat as Color).darkened(0.3)
			if color != null:
				var painted: BaseMaterial3D = material.duplicate()
				painted.albedo_color = color
				mesh.set_surface_override_material(i, painted)
