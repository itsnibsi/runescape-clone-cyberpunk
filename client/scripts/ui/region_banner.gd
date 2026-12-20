extends CanvasLayer
## The region's name, shown for a few seconds as you walk into it. Borders are here until regions are data
## (`regions.toml`, `docs/world/world-plan.md`).

const UiTheme := preload("res://scripts/ui/ui_theme.gd")

## The west side of the solar field: past it is the wheat.
const GRAINLANDS_EAST := -268
## How far past a border you must be before it counts, so standing on it says nothing.
const SLACK := 6
## Where the causeway ends and the City begins.
const CITY_WEST := 872

var _label: Label
var _region := ""
var _tween: Tween

func _ready() -> void:
	_label = Label.new()
	_label.theme = UiTheme.theme()
	_label.theme_type_variation = "Title"
	_label.add_theme_font_size_override("font_size", 46)
	_label.add_theme_constant_override("outline_size", 8)
	_label.add_theme_color_override("font_outline_color", Color(0, 0, 0, 0.6))
	_label.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	_label.set_anchors_and_offsets_preset(Control.PRESET_TOP_WIDE)
	_label.offset_top = 110.0
	_label.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_label.modulate.a = 0.0
	add_child(_label)

func update(tile: Vector2i, plane: int) -> void:
	if plane != 0:
		return
	var next := _region
	if tile.x < GRAINLANDS_EAST - SLACK:
		next = "The Grainlands"
	elif tile.x > CITY_WEST + SLACK:
		next = "The City"
	elif tile.x > GRAINLANDS_EAST + SLACK and tile.x < CITY_WEST - SLACK:
		next = "Cinder Valley"
	if next == _region:
		return
	var first := _region.is_empty()
	_region = next
	if first or next.is_empty():
		return
	_label.text = next
	if _tween != null:
		_tween.kill()
	_tween = create_tween()
	_tween.tween_property(_label, "modulate:a", 1.0, 0.8)
	_tween.tween_interval(2.6)
	_tween.tween_property(_label, "modulate:a", 0.0, 1.4)
