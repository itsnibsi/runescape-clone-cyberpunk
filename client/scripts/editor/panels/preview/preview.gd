extends Control
## The panels side by side over the stand-in document, to look at them without the editor:
## `godot --path client res://scripts/editor/panels/preview/preview.tscn -- --shot=<png> [--scene=<name>]`.
## With `--shot` it waits for the thumbnails, saves the screen and quits.

const StandInState := preload("res://scripts/editor/panels/preview/stand_in_state.gd")
const Palette := preload("res://scripts/editor/panels/palette_panel.gd")
const Stamps := preload("res://scripts/editor/panels/stamps_panel.gd")
const Inspector := preload("res://scripts/editor/panels/inspector_panel.gd")
const Dialogs := preload("res://scripts/editor/panels/dialogs.gd")
const Problems := preload("res://scripts/editor/panels/problems_panel.gd")
const Maps := preload("res://scripts/editor/panels/maps_panel.gd")
const StageList := preload("res://scripts/editor/panels/stage_list.gd")
const UiTheme := preload("res://scripts/ui/ui_theme.gd")

var state: RefCounted
var palette: Control
var stamps: Control
var inspector: Control
var problems: Control
var maps: Control
var stage: Control

func _ready() -> void:
	theme = UiTheme.theme()
	set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	var back := ColorRect.new()
	back.color = Color(0.22, 0.24, 0.2)
	add_child(back)
	back.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	state = StandInState.new()
	get_window().content_scale_size = Vector2i.ZERO
	palette = Palette.new()
	_dock(palette, 0.0, 264.0)
	palette.setup(state, "user://editor_preview_palette.json")
	stamps = Stamps.new()
	add_child(stamps)
	stamps.setup(state)
	stamps.position = Vector2(268, 0)
	stamps.size = Vector2(264, 340)
	stamps.choose("Clinic")
	inspector = Inspector.new()
	add_child(inspector)
	inspector.setup(state)
	inspector.position = Vector2(size.x - 252, 0)
	inspector.size = Vector2(252, size.y)
	problems = Problems.new()
	add_child(problems)
	problems.setup(state)
	problems.position = Vector2(size.x - 508, size.y - 260)
	problems.size = Vector2(252, 260)
	maps = Maps.new()
	add_child(maps)
	maps.setup(state)
	maps.position = Vector2(size.x - 508, 40)
	maps.size = Vector2(252, 300)
	stage = StageList.new()
	add_child(stage)
	stage.setup(state)
	stage.position = Vector2(540, 6)
	var args := {}
	for arg in OS.get_cmdline_user_args():
		args[arg.get_slice("=", 0)] = arg.get_slice("=", 1)
	_scene(args.get("--scene", "one"))
	if args.has("--shot"):
		_shoot(args["--shot"])

## Put the panels in one of the states worth looking at.
func _scene(name: String) -> void:
	var dialogs := Dialogs.for_state(state, self)
	var crates := PackedInt64Array()
	for uid: int in state.doc.entries:
		if state.doc.entries[uid].key == "object.crate":
			crates.append(uid)
	match name:
		"one":
			state.doc.set_fields(crates[0], {"var": "var.crossing", "from": 1})
			state.set_selection(PackedInt64Array([crates[0]]))
		"many":
			state.set_selection(crates.slice(0, 5))
		"npc":
			palette.set_kind("npc")
			for uid: int in state.doc.entries:
				if state.doc.entries[uid].kind == "npc":
					state.set_selection(PackedInt64Array([uid]))
					break
		"conflict":
			state.doc.save_result = "conflicts"
			state.doc.set_fields(crates[0], {"yaw": 5})
			dialogs.save()
		"errors":
			state.doc.save_result = "errors"
			state.doc.set_fields(crates[0], {"yaw": 5})
			dialogs.save()
		"guard":
			state.doc.set_fields(crates[0], {"yaw": 5})
			dialogs.guard(get_tree().quit)
		"replace":
			dialogs.replace_all("object.crate", crates)
		"stage":
			state.doc.set_fields(crates[0], {"var": "var.crossing", "from": 3, "until": 2})
			stage.choose("var.crossing", 2)
			maps.overview.current = Vector2i(0, 0)
			maps.go_level(0)
			problems.refresh()
			state.set_selection(PackedInt64Array([crates[0]]))
		"grey":
			palette.set_category("walls")
			palette.search.text = "grey"
			palette.refresh()
		"region":
			dialogs.new_region(Rect2i(2, 2, 3, 2))
		"recover":
			state.doc.recovery_offer = {"when": "today 01:12", "squares": [Vector3i(0, 0, 0)], "stale": true}
			dialogs.offer_recovery()

func _dock(panel: Control, x: float, width: float) -> void:
	add_child(panel)
	panel.position = Vector2(x, 0)
	panel.size = Vector2(width, size.y)

func _shoot(path: String) -> void:
	for i in 600:
		await get_tree().process_frame
		if i > 30 and palette.thumbs.pending() == 0:
			break
	await RenderingServer.frame_post_draw
	get_viewport().get_texture().get_image().save_png(path)
	print("PREVIEW_OK:", path)
	get_tree().quit()
