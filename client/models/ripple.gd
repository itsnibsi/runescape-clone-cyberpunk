extends Node3D
## A fishing spot's rings, widening and starting over.

const SECONDS := 2.4

var _age := 0.0

func _process(delta: float) -> void:
	_age = fmod(_age + delta, SECONDS)
	var rings := get_children().filter(func(n: Node) -> bool: return n.name.begins_with("Ring"))
	for i in rings.size():
		var phase := fmod(_age / SECONDS + float(i) / rings.size(), 1.0)
		var ring: Node3D = rings[i]
		var spread := lerpf(0.25, 1.0, phase)
		ring.scale = Vector3(spread, 1.0 - phase * 0.8, spread)
