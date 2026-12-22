extends Node3D
## A plan image laid flat under the grid for tracing. `data` is `{path, x, y, per_pixel, opacity, locked}`: the file
## (from the repository's root), its south-west corner in tiles and the tiles one pixel covers.

const UiTheme := preload("res://scripts/ui/ui_theme.gd")
const TileSpace := preload("res://scripts/tile_space.gd")
const Kit := preload("res://scripts/editor/ui_kit.gd")

signal changed

var data := {}
var level := 0
var _root := ""  # the repository
var _mesh := MeshInstance3D.new()
var _material := StandardMaterial3D.new()
var _size := Vector2i.ZERO
var _window: Window
var _boxes := {}

func _init(repository: String) -> void:
	_root = repository

func _ready() -> void:
	_material.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED
	_material.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA
	_material.cull_mode = BaseMaterial3D.CULL_DISABLED
	_material.no_depth_test = true
	_material.render_priority = 0
	_mesh.material_override = _material
	_mesh.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	add_child(_mesh)

func movable() -> bool:
	return not data.is_empty() and not data.get("locked", true)

func show_data(to: Dictionary) -> void:
	var path_before: String = data.get("path", "")
	data = to.duplicate()
	if data.is_empty():
		_mesh.visible = false
		return
	if data.path != path_before or _size == Vector2i.ZERO:
		var file: String = data.path if String(data.path).is_absolute_path() else _root.path_join(data.path)
		var image := Image.load_from_file(file)
		if image == null:
			push_warning("reference image not found: %s" % file)
			data = {}
			_mesh.visible = false
			return
		_size = image.get_size()
		_material.albedo_texture = ImageTexture.create_from_image(image)
	_place()

func _place() -> void:
	var extent := Vector2(_size) * float(data.per_pixel)
	var plane := PlaneMesh.new()
	plane.size = extent
	_mesh.mesh = plane
	_mesh.position = Vector3(data.x + extent.x / 2.0, TileSpace.plane_y(level) + 0.03, -(data.y + extent.y / 2.0))
	_material.albedo_color = Color(1, 1, 1, data.opacity)
	_mesh.visible = true

func move(by: Vector2) -> void:
	_set_value("x", data.x + by.x)
	_set_value("y", data.y + by.y)

func _set_value(field: String, value: Variant) -> void:
	data[field] = value
	if _boxes.has(field):
		if _boxes[field] is SpinBox:
			_boxes[field].set_value_no_signal(value)
	_place()
	changed.emit()

## The reference image's settings: pick a file, drag it to fit, lock it.
func open_window(parent: Node) -> void:
	if _window != null:
		_window.popup_centered()
		return
	_window = Window.new()
	_window.title = "Reference image"
	_window.theme = UiTheme.theme()
	_window.size = Vector2i(330, 260)
	_window.close_requested.connect(_window.hide)
	var panel := PanelContainer.new()
	panel.set_anchors_preset(Control.PRESET_FULL_RECT)
	_window.add_child(panel)
	var column := VBoxContainer.new()
	panel.add_child(column)
	column.add_child(Kit.button("Choose image...", "A PNG or JPEG to trace over", _choose.bind(parent)))
	for row: Array in [["x", "West edge, tile", -4096, 4096, 0.5], ["y", "South edge, tile", -4096, 4096, 0.5],
			["per_pixel", "Tiles per pixel", 0.005, 4.0, 0.005], ["opacity", "Opacity", 0.05, 1.0, 0.05]]:
		var line := HBoxContainer.new()
		var name := Kit.label(row[1])
		name.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		line.add_child(name)
		var box := Kit.spin(row[2], row[3], row[4], data.get(row[0], row[2]), func(v: float) -> void:
			if not data.is_empty():
				_set_value(row[0], v))
		_boxes[row[0]] = box
		line.add_child(box)
		column.add_child(line)
	var locked := Kit.check("Locked (unticked: drag it on the map)", "", data.get("locked", false), func(on: bool) -> void:
		if not data.is_empty():
			_set_value("locked", on))
	column.add_child(locked)
	column.add_child(Kit.button("Remove", "Take the image away", func() -> void:
		show_data({})
		changed.emit()))
	parent.add_child(_window)
	_window.popup_centered()

func _choose(parent: Node) -> void:
	var dialog := FileDialog.new()
	dialog.access = FileDialog.ACCESS_FILESYSTEM
	dialog.file_mode = FileDialog.FILE_MODE_OPEN_FILE
	dialog.filters = PackedStringArray(["*.png, *.jpg, *.jpeg ; Images"])
	dialog.current_dir = _root
	dialog.theme = UiTheme.theme()
	dialog.size = Vector2i(720, 500)
	dialog.file_selected.connect(func(file: String) -> void:
		use(file)
		dialog.queue_free())
	dialog.canceled.connect(dialog.queue_free)
	parent.add_child(dialog)
	dialog.popup_centered()

## Lay `file` down with its south-west corner at tile (0, 0), or where the last one was.
func use(file: String) -> void:
	var path := file.trim_prefix(_root + "/")
	_size = Vector2i.ZERO
	show_data({"path": path, "x": data.get("x", 0.0), "y": data.get("y", 0.0), "per_pixel": data.get("per_pixel", 0.1),
		"opacity": data.get("opacity", 0.5), "locked": data.get("locked", false)})
	for field: String in _boxes:
		if data.has(field):
			_boxes[field].set_value_no_signal(data[field])
	changed.emit()
