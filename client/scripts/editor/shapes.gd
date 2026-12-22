extends RefCounted
## What the pointer's ray meets of one drawn thing: its box first, then the triangles of its meshes. Kept by
## `edit_view.gd` for as long as the thing stands where it did.

## Glows drawn by adding light: there is nothing there to click.
const GLOW := "blend_add"

static var _triangles := {}  # Mesh -> TriangleMesh, or null for one without any

var box := AABB()
var _made_from := 0  # the instance id of its node; 0 for one of a batch
var _place := Transform3D()
var _parts: Array = []  # [{mesh, place}]: `place` takes the mesh to the world
var _loose: Array[AABB] = []  # skinned things, whose triangles are not where they are drawn: their box will do

static func of_holder(node: Node3D) -> RefCounted:
	var made := new()
	made._made_from = node.get_instance_id()
	made._place = node.global_transform
	var solid := false
	var boxes: Array[AABB] = []
	for part: Node in node.find_children("*", "GeometryInstance3D", true, false) \
			+ ([node] if node is GeometryInstance3D else []):
		var drawn := part as GeometryInstance3D
		if not drawn.is_visible_in_tree():
			continue
		var round_it := drawn.global_transform * drawn.get_aabb()
		boxes.append(round_it)
		if drawn is MeshInstance3D and drawn.mesh != null:
			solid = true
			if drawn.skin != null:
				made._loose.append(round_it)
			elif not _glows(drawn):
				made._parts.append({"mesh": drawn.mesh, "place": drawn.global_transform})
		elif drawn is MultiMeshInstance3D and drawn.multimesh != null and drawn.multimesh.mesh != null:
			solid = true
			for i in drawn.multimesh.instance_count:
				made._parts.append({"mesh": drawn.multimesh.mesh,
					"place": drawn.global_transform * drawn.multimesh.get_instance_transform(i)})
	if not solid:
		made._loose = boxes  # a label, particles: all there is to go by
	made._enclose(boxes)
	return made

## One of a batch: the `parts` of its kind, standing at `place`.
static func of_parts(parts: Array, place: Transform3D) -> RefCounted:
	var made := new()
	var boxes: Array[AABB] = []
	for part: Dictionary in parts:
		var at: Transform3D = place * part.transform
		made._parts.append({"mesh": part.mesh, "place": at})
		boxes.append(at * part.mesh.get_aabb())
	made._enclose(boxes)
	return made

static func _glows(drawn: MeshInstance3D) -> bool:
	var material := drawn.get_active_material(0) if drawn.mesh.get_surface_count() > 0 else null
	if material is ShaderMaterial and material.shader != null:
		return material.shader.code.contains(GLOW)
	return material is BaseMaterial3D and material.blend_mode == BaseMaterial3D.BLEND_MODE_ADD

func _enclose(boxes: Array[AABB]) -> void:
	for i in boxes.size():
		box = boxes[i] if i == 0 else box.merge(boxes[i])

## Whether this is still how the thing stands, drawn by `node` (null in a batch).
func holds_for(node: Node3D) -> bool:
	if node == null:
		return _made_from == 0
	return _made_from == node.get_instance_id() and node.global_transform == _place

## The thing was moved to `node`'s place without turning: go along, which is cheaper than looking at all its parts again.
## False if it turned.
func follow(node: Node3D) -> bool:
	if not holds_for(node) and _made_from == node.get_instance_id() and node.global_transform.basis == _place.basis:
		var by := node.global_transform.origin - _place.origin
		_place = node.global_transform
		box.position += by
		for i in _loose.size():
			_loose[i].position += by
		for part: Dictionary in _parts:
			part.place.origin += by
	return holds_for(node)

## How far along the ray its surface is, or INF.
func distance(from: Vector3, along: Vector3) -> float:
	var nearest := INF
	for loose: AABB in _loose:
		var hit: Variant = loose.intersects_ray(from, along)
		if hit != null:
			nearest = minf(nearest, from.distance_to(hit))
	for part: Dictionary in _parts:
		var place: Transform3D = part.place
		if is_zero_approx(place.basis.determinant()):
			continue
		var back := place.affine_inverse()
		var start := back * from
		var way := (back.basis * along).normalized()
		if part.mesh.get_aabb().grow(0.01).intersects_ray(start, way) == null:
			continue
		if not _triangles.has(part.mesh):
			_triangles[part.mesh] = part.mesh.generate_triangle_mesh()
		if _triangles[part.mesh] == null:
			continue
		var met: Dictionary = _triangles[part.mesh].intersect_ray(start, way)
		if not met.is_empty():
			nearest = minf(nearest, from.distance_to(place * met.position))
	return nearest

static func forget_meshes() -> void:
	_triangles.clear()
