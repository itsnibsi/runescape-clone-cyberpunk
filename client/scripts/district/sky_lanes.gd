extends Node3D
## Traffic overhead, in lanes at every height: one MultiMesh for each part of each craft, shared by every lane that craft
## flies. A lane is `{path, kind, gap, speed}`, a path of `[x, height, z]` points, closed (it runs on from its end to its
## start, so lanes should begin and end far outside what anyone can see).

const Paths := preload("res://scripts/district/paths.gd")

## Craft longer than this metres cast shadows, the dark that passes over the street; the rest cost more than they show.
const SHADOWS := 12.0
## Where craft may be, for culling: instances move every frame, so no single box of the first will do.
const REACH := AABB(Vector3(-400, 0, -700), Vector3(1200, 400, 1400))

var life
var _fleets: Array[Dictionary] = []

func start(data: Dictionary) -> void:
	var by_kind := {}  # kind -> the lanes that fly it
	for spec: Dictionary in data.get("sky", []):
		var path := Paths.measure(spec.path)
		var count := maxi(1, int(path.length / float(spec.gap)))
		var craft: Array[Dictionary] = []
		for i in count:
			craft.append({"s": path.length * (i + life.rng.randf() * 0.6) / count, "bob": life.rng.randf() * TAU,
					"off": Vector3(life.rng.randf_range(-1.5, 1.5), life.rng.randf_range(-1.2, 1.2), life.rng.randf_range(-1.5, 1.5))})
		if not by_kind.has(spec.kind):
			by_kind[spec.kind] = []
		by_kind[spec.kind].append({"path": path, "speed": float(spec.speed), "craft": craft})
	for kind: String in by_kind:
		var model: Node3D = life.original(kind)
		var total := 0
		for lane: Dictionary in by_kind[kind]:
			total += lane.craft.size()
		var parts: Array[Dictionary] = []
		for mesh: MeshInstance3D in model.find_children("*", "MeshInstance3D", true, false):
			var many := MultiMesh.new()
			many.transform_format = MultiMesh.TRANSFORM_3D
			many.mesh = mesh.mesh
			many.instance_count = total
			var node := MultiMeshInstance3D.new()
			node.multimesh = many
			if life.length_of(kind) < SHADOWS:
				node.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
			node.custom_aabb = REACH
			add_child(node)
			parts.append({"many": many, "local": mesh.transform})
		_fleets.append({"lanes": by_kind[kind], "parts": parts})

func _process(delta: float) -> void:
	delta = minf(delta, 0.1)
	for fleet: Dictionary in _fleets:
		var index := 0
		for lane: Dictionary in fleet.lanes:
			for craft: Dictionary in lane.craft:
				craft.s = fposmod(craft.s + lane.speed * delta, lane.path.length)
				var spot := Paths.on(lane.path, craft.s)
				var heading: Vector3 = spot[1]
				var at: Vector3 = spot[0] + craft.off + Vector3.UP * sin(life.clock * 0.8 + craft.bob) * 0.4
				var placed := Transform3D(Basis(Vector3.UP, atan2(heading.x, heading.z)), at)
				for part: Dictionary in fleet.parts:
					(part.many as MultiMesh).set_instance_transform(index, placed * (part.local as Transform3D))
				index += 1
