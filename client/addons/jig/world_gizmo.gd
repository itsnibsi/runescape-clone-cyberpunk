@tool
extends EditorNode3DGizmoPlugin
## Red markers in the open area scene's 3D view for what the World Doctor found. A gizmo of the area root: nothing is
## added to the scene, so nothing is saved or exported.

const MapArea := preload("res://addons/map_export/nodes/map_area.gd")
const HEIGHT := 2.5

var _markers: Array = []

func _init() -> void:
	create_material("marker", Color(1.0, 0.15, 0.15), false, true)

func _get_gizmo_name() -> String:
	return "World Doctor findings"

func _has_gizmo(node: Node3D) -> bool:
	return node.get_script() == MapArea

## Show these markers (`WorldModel.markers`), or none, in the scene being edited.
func show_markers(markers: Array) -> void:
	_markers = markers
	var root := EditorInterface.get_edited_scene_root()
	if root is Node3D:
		(root as Node3D).update_gizmos()

func _redraw(gizmo: EditorNode3DGizmo) -> void:
	gizmo.clear()
	var lines := PackedVector3Array()
	for marker: Dictionary in _markers:
		var at: Vector3 = marker.centre
		var corners := [Vector3(-0.5, 0, -0.5), Vector3(0.5, 0, -0.5), Vector3(0.5, 0, 0.5), Vector3(-0.5, 0, 0.5)]
		for i in 4:
			var a: Vector3 = at + corners[i]
			var b: Vector3 = at + corners[(i + 1) % 4]
			lines.append_array([a, b, a, a + Vector3.UP * HEIGHT, a + Vector3.UP * HEIGHT, b + Vector3.UP * HEIGHT])
			lines.append_array([a + Vector3.UP * HEIGHT, at + Vector3.UP * HEIGHT])  # the cap's diagonals meet in the middle
	if not lines.is_empty():
		gizmo.add_lines(lines, get_material("marker", gizmo))
