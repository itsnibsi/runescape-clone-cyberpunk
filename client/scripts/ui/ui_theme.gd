## The interface's look in one place: its colours and the theme built from the textures in `res://ui/`
## (painted by `tools/make_ui_textures.gd`). Top-level controls set `theme = UiTheme.theme()` on themselves.

const STEEL := Color(0.235, 0.250, 0.265)
const FACE := Color(0.095, 0.102, 0.110, 0.94)
const TEXT := Color(0.90, 0.91, 0.90)
const DIM := Color(0.60, 0.64, 0.66)
## Only for what is selected, hovered or being edited.
const AMBER := Color(0.93, 0.74, 0.40)
const OUTLINE := Color(0.035, 0.040, 0.045)
## Names in the chat, and lines the game says itself.
const CHAT_PLAYER := Color(0.62, 0.78, 0.93)
const CHAT_NPC := Color(1.0, 0.78, 0.30)
const CHAT_GAME := Color(0.72, 0.76, 0.70)
const CHAT_FONT_SIZE := 13
## Names of things, in the right-click menu, the tooltip and over the ground.
const NAME_NPC := Color(1.0, 0.82, 0.30)
const NAME_OBJECT := Color(0.55, 0.87, 0.84)
const NAME_ITEM := Color(1.0, 0.60, 0.36)
## Width of a window's frame.
const BEZEL := 6

static var _theme: Theme

static func theme() -> Theme:
	if _theme == null:
		_theme = _build()
	return _theme

## A 9-slice from `res://ui/<name>.png`: corners as painted, sides tiled.
static func box(name: String, texture_margin: float, content_margin: float) -> StyleBoxTexture:
	var style := StyleBoxTexture.new()
	style.texture = load("res://ui/%s.png" % name)
	style.set_texture_margin_all(texture_margin)
	style.set_content_margin_all(content_margin)
	style.axis_stretch_horizontal = StyleBoxTexture.AXIS_STRETCH_MODE_TILE
	style.axis_stretch_vertical = StyleBoxTexture.AXIS_STRETCH_MODE_TILE
	return style

static func _build() -> Theme:
	var made := Theme.new()
	made.default_font_size = 14
	made.set_color("font_color", "Label", TEXT)

	made.set_stylebox("panel", "PanelContainer", box("panel", 14.0, 10.0))
	# "BoardPanel" is a panel laid out in slots, like the bank, with more room around them.
	for variation: Array in [["MenuPanel", box("menu", 14.0, 7.0)], ["ScreenPanel", box("panel", 14.0, 22.0)],
			["BoardPanel", box("panel", 14.0, 14.0)]]:
		made.set_type_variation(variation[0], "PanelContainer")
		made.set_stylebox("panel", variation[0], variation[1])

	for state: Array in [["normal", "button"], ["hover", "button_hover"], ["pressed", "button_pressed"], ["disabled", "button_pressed"]]:
		made.set_stylebox(state[0], "Button", box(state[1], 6.0, 8.0))
	made.set_stylebox("focus", "Button", StyleBoxEmpty.new())
	made.set_color("font_color", "Button", TEXT)
	made.set_color("font_hover_color", "Button", AMBER)
	made.set_color("font_pressed_color", "Button", AMBER)

	made.set_stylebox("normal", "LineEdit", box("button_pressed", 6.0, 8.0))
	var focus := StyleBoxFlat.new()
	focus.draw_center = false
	focus.border_color = AMBER
	focus.set_border_width_all(1)
	made.set_stylebox("focus", "LineEdit", focus)
	made.set_color("font_color", "LineEdit", TEXT)
	made.set_color("font_placeholder_color", "LineEdit", DIM)

	var grabber := StyleBoxFlat.new()
	grabber.bg_color = STEEL.lightened(0.12)
	grabber.set_corner_radius_all(2)
	for state: String in ["grabber", "grabber_highlight", "grabber_pressed"]:
		made.set_stylebox(state, "VScrollBar", grabber)
	var track := StyleBoxFlat.new()
	track.bg_color = Color(0.0, 0.0, 0.0, 0.35)
	track.content_margin_left = 3.0
	track.content_margin_right = 3.0
	made.set_stylebox("scroll", "VScrollBar", track)

	for state: String in ["font_color", "font_pressed_color"]:
		made.set_color(state, "CheckBox", TEXT)
	for state: String in ["font_hover_color", "font_hover_pressed_color"]:
		made.set_color(state, "CheckBox", AMBER)
	for state: String in ["normal", "hover", "pressed", "hover_pressed", "focus"]:
		made.set_stylebox(state, "CheckBox", StyleBoxEmpty.new())

	made.set_stylebox("panel", "TooltipPanel", box("menu", 14.0, 7.0))
	made.set_color("font_color", "TooltipLabel", TEXT)

	made.set_type_variation("Messages", "ScrollContainer")
	var padding := StyleBoxEmpty.new()
	padding.set_content_margin_all(8.0)
	made.set_stylebox("panel", "Messages", padding)

	made.set_type_variation("ChatLine", "RichTextLabel")
	made.set_color("default_color", "ChatLine", TEXT)
	made.set_font_size("normal_font_size", "ChatLine", CHAT_FONT_SIZE)

	made.set_type_variation("ChatInput", "LineEdit")
	var well := box("button_pressed", 6.0, 6.0)
	well.content_margin_top = 4.0
	well.content_margin_bottom = 4.0
	made.set_stylebox("normal", "ChatInput", well)
	made.set_stylebox("focus", "ChatInput", focus)
	made.set_color("font_color", "ChatInput", TEXT)
	made.set_color("font_placeholder_color", "ChatInput", DIM)
	made.set_color("caret_color", "ChatInput", AMBER)
	made.set_font_size("font_size", "ChatInput", CHAT_FONT_SIZE)

	made.set_type_variation("ChatSend", "Button")
	made.set_font_size("font_size", "ChatSend", CHAT_FONT_SIZE)
	for state: Array in [["normal", "button"], ["hover", "button_hover"], ["pressed", "button_pressed"]]:
		var slim := box(state[1], 6.0, 8.0)
		slim.content_margin_top = 3.0
		slim.content_margin_bottom = 3.0
		made.set_stylebox(state[0], "ChatSend", slim)
	return made
