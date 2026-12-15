extends RefCounted
## Tells the tree shader (`models/tree.gdshader`) where to open up: over the player, and over the creature they are
## fighting. Each hole eases open and shut, so a fight starting or ending does not pop.

const CHEST := Vector3(0, 0.9, 0)
const PER_SECOND := 6.0

var _points := {"see_through_self": Vector4.ZERO, "see_through_target": Vector4.ZERO}

## `own` and `target` are the two views, or null.
func update(own: Node3D, target: Node3D, delta: float) -> void:
	_move("see_through_self", own, delta)
	_move("see_through_target", target, delta)

func _move(which: String, view: Node3D, delta: float) -> void:
	var was: Vector4 = _points[which]
	var open := move_toward(was.w, 0.0 if view == null else 1.0, PER_SECOND * delta)
	var at := Vector3(was.x, was.y, was.z) if view == null else view.global_position + CHEST
	var now := Vector4(at.x, at.y, at.z, open)
	if now != was:
		_points[which] = now
		RenderingServer.global_shader_parameter_set(which, now)
