extends Control
## The panels side by side over the stand-in document, to look at them without the editor:
## `godot --path client res://scripts/editor/panels/preview/preview.tscn -- --shot=<png> [--scene=<name>]`.
## With `--shot` it waits for the thumbnails, saves the screen and quits.

const StandInState := preload("res://scripts/editor/panels/preview/stand_in_state.gd")
const Palette := preload("res://scripts/editor/panels/palette_panel.gd")
const Stamps := preload("res://scripts/editor/panels/stamps_panel.gd")
const UiTheme := preload("res://scripts/ui/ui_theme.gd")

var state: RefCounted
var palette: Control
var stamps: Control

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
	var args := {}
	for arg in OS.get_cmdline_user_args():
		args[arg.get_slice("=", 0)] = arg.get_slice("=", 1)
	if args.has("--shot"):
		_shoot(args["--shot"])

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
