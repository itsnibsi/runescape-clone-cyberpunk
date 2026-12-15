## The interface's look in one place: its colours and the theme built from the textures in `res://ui/`
## (painted by `tools/make_ui_textures.gd`). Top-level controls set `theme = UiTheme.theme()` on themselves.

# The colour tokens (from the style tile of the original concept book, since removed; these constants are the truth).
const STEEL := Color("4a443c")
const HIGHLIGHT := Color("6a6258")
## The window frame's gradient (top to bottom), the bar across a window's top, and the near-black well of a text field.
const BEZEL_TOP := Color("2e2a25")
const BEZEL_BOTTOM := Color("1d1a17")
## The middle of that gradient, for panels that are not windows.
const BEZEL_MID := Color("262320", 0.96)
## A slot with nothing in it: darker than the window it is set in.
const SLOT := Color("181411", 0.92)
const SLOT_EDGE := Color("2e2a25")
const TITLE_BAR := Color("24211d")
const SCREEN := Color("100e0c")
## The small caps of a window's title.
const LABEL := Color("c8b89a")
const FACE := Color("1d1a17", 0.94)
const TEXT := Color("ede5d6")
const DIM := Color("b3a998")
## Only for what is selected, hovered or being edited.
const AMBER := Color("ffbe6a")
## A stat that fitting gear would raise, and one it would lower.
const BETTER := Color("86c878")
const WORSE := Color("e0644c")
const OUTLINE := Color("120f0d")
## The vital figures.
const LIFE := Color("c83a2a")
const ADRENALINE := Color("ffb040")
const RUN := Color("e8d060")
## Implant charge, and what spends it.
const CHARGE := Color("5af0d0")
## The Line's colour on its maps: a rusted orange, so amber stays for what is hovered or chosen.
const LINE := Color("c8623a")
## Names in the chat, and lines the game says itself.
const CHAT_PLAYER := Color("9cc4e4")
const CHAT_NPC := Color("ffe060")
## Amber phosphor, as on a terminal.
const CHAT_GAME := Color("ffbe6a")
## Names of things, in the right-click menu, the tooltip and over the ground.
const NAME_NPC := Color("ffe060")
const NAME_OBJECT := Color("6ad8e0")
const NAME_ITEM := Color("ffa04a")
## Width of a window's frame.
const BEZEL := 3
## From a window's edge to its content area (`ui_window.gd`).
const FRAME := BEZEL + 2.0

## The spacing scale every panel uses (`docs/design/interface.md`): from a panel's edge to what is in it, between its
## parts, and between things that belong together.
const PAD := 14
const GAP := 8
const TIGHT := 4
## The type scale: panel titles, everything else, and secondary notes.
const FONT_TITLE := 18
const FONT := 14
const FONT_SMALL := 12
## Chat is a size down, to fit more lines.
const CHAT_FONT_SIZE := 13

## Inter for menus and body text, Barlow Condensed for titles, IBM Plex Mono for what a screen says (chat).
const FONT_BODY := preload("res://assets/third_party/fonts/inter/Inter.ttf")
const FONT_HEADER := preload("res://assets/third_party/fonts/barlow_condensed/BarlowCondensed-SemiBold.ttf")
const FONT_SCREEN := preload("res://assets/third_party/fonts/ibm_plex_mono/IBMPlexMono-Regular.ttf")

static var _theme: Theme

static func theme() -> Theme:
	if _theme == null:
		_theme = _build()
	return _theme

## A panel's top row: its title and the button that closes it.
static func header(title: Label, close: Control) -> HBoxContainer:
	var row := HBoxContainer.new()
	title.theme_type_variation = &"Title"
	title.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	row.add_child(title)
	row.add_child(close)
	return row

## A 9-slice from `res://ui/<name>.png`: corners as painted, sides tiled.
static func box(name: String, texture_margin: float, content_margin: float) -> StyleBoxTexture:
	var style := StyleBoxTexture.new()
	style.texture = load("res://ui/%s.png" % name)
	style.set_texture_margin_all(texture_margin)
	style.set_content_margin_all(content_margin)
	style.axis_stretch_horizontal = StyleBoxTexture.AXIS_STRETCH_MODE_TILE
	style.axis_stretch_vertical = StyleBoxTexture.AXIS_STRETCH_MODE_TILE
	return style

## What a window is drawn from, bottom to top: a soft shadow, the body (a gradient, so it cannot be a 9-slice) and the
## frame (`frame.png`, with a clear middle).
static var _shadow: StyleBoxFlat
static var _frame: StyleBoxTexture
static var _slot: StyleBoxFlat

static func window_shadow() -> StyleBoxFlat:
	if _shadow == null:
		_shadow = StyleBoxFlat.new()
		_shadow.draw_center = false
		_shadow.shadow_color = Color(0.0, 0.0, 0.0, 0.3)
		_shadow.shadow_size = 5
		_shadow.shadow_offset = Vector2.ZERO  # a shifted hole would leave a bare row under the window
		_shadow.set_corner_radius_all(6)
	return _shadow

static var _body: GradientTexture2D
## How solid window faces are, from `MIN_OPACITY` to 1 (Settings > Display).
static var window_opacity := 1.0
const MIN_OPACITY := 0.25

## Faces only: frames, text and icons stay as they are.
static func set_window_opacity(value: float) -> void:
	window_opacity = clampf(value, MIN_OPACITY, 1.0)
	if _body != null:
		_body.gradient.colors = _body_colors()
	for face: StyleBoxFlat in _faded:
		face.bg_color.a = _faded[face] * window_opacity

## Dark faces that follow the opacity: the item slots and the chat well. Box -> its alpha at full opacity.
static var _faded := {}

static func _fading(face: StyleBoxFlat) -> StyleBoxFlat:
	_faded[face] = face.bg_color.a
	face.bg_color.a *= window_opacity
	return face

static func _body_colors() -> PackedColorArray:
	return PackedColorArray([Color(BEZEL_TOP, 0.96 * window_opacity), Color(BEZEL_BOTTOM, 0.96 * window_opacity)])

static func window_body() -> GradientTexture2D:
	if _body == null:
		var gradient := Gradient.new()
		gradient.colors = _body_colors()
		_body = GradientTexture2D.new()
		_body.gradient = gradient
		_body.fill_from = Vector2(0.0, 0.0)
		_body.fill_to = Vector2(0.0, 1.0)
		_body.width = 4
		_body.height = 128
	return _body

static func window_frame() -> StyleBoxTexture:
	if _frame == null:
		_frame = box("frame", 10.0, 0.0)
	return _frame

## A slot of an item grid with nothing in it.
static func slot_box() -> StyleBoxFlat:
	if _slot == null:
		_slot = StyleBoxFlat.new()
		_slot.bg_color = SLOT
		_slot.border_color = SLOT_EDGE
		_slot.set_border_width_all(1)
		_slot.set_corner_radius_all(3)
		_fading(_slot)
	return _slot

## Capitals with room between the letters, as the style tile sets window titles.
static func draw_tracked(canvas: CanvasItem, font: Font, at: Vector2, text: String, size: int, color: Color, tracking := 1.5) -> void:
	for letter in text:
		canvas.draw_string(font, at, letter, HORIZONTAL_ALIGNMENT_LEFT, -1, size, color)
		at.x += font.get_char_size(letter.unicode_at(0), size).x + tracking

## How wide `draw_tracked` makes this text, so a container can be given room for it.
static func tracked_width(font: Font, text: String, size: int, tracking := 1.5) -> float:
	var width := 0.0
	for letter in text:
		width += font.get_char_size(letter.unicode_at(0), size).x + tracking
	return width

## A screen set into the hardware: near black with a thin edge, for chat, search and amounts.
static func inset(margin_x: float, margin_y: float) -> StyleBoxFlat:
	var well := StyleBoxFlat.new()
	well.bg_color = SCREEN
	well.border_color = STEEL.darkened(0.25)
	well.set_border_width_all(1)
	well.content_margin_left = margin_x
	well.content_margin_right = margin_x
	well.content_margin_top = margin_y
	well.content_margin_bottom = margin_y
	return well

## A dashed outline, for the slot something is dragged from and the one it would land on.
static func draw_dashed(canvas: CanvasItem, rect: Rect2, color: Color, dash := 4.0) -> void:
	for side: Array in [[rect.position, Vector2.RIGHT, rect.size.x], [rect.position + Vector2(0.0, rect.size.y), Vector2.RIGHT, rect.size.x],
			[rect.position, Vector2.DOWN, rect.size.y], [rect.position + Vector2(rect.size.x, 0.0), Vector2.DOWN, rect.size.y]]:
		var along := 0.0
		while along < side[2]:
			var from: Vector2 = side[0] + side[1] * along
			canvas.draw_line(from, from + side[1] * minf(dash, side[2] - along), color, 1.0)
			along += dash * 2.0

## A small sunk square with a steel edge, ticked in amber.
static func _check_box(ticked: bool) -> ImageTexture:
	var image := Image.create_empty(16, 16, false, Image.FORMAT_RGBA8)
	image.fill(STEEL.lightened(0.35))
	image.fill_rect(Rect2i(1, 1, 14, 14), Color(0.03, 0.035, 0.045))
	if ticked:
		# Two strokes, two pixels thick.
		for step in 4:
			image.fill_rect(Rect2i(3 + step, 7 + step, 2, 2), AMBER)
		for step in 6:
			image.fill_rect(Rect2i(7 + step, 9 - step, 2, 2), AMBER)
	return ImageTexture.create_from_image(image)

static func _build() -> Theme:
	var made := Theme.new()
	made.default_font = FONT_BODY
	made.default_font_size = FONT
	made.set_color("font_color", "Label", TEXT)
	made.set_type_variation("Title", "Label")
	made.set_font("font", "Title", FONT_HEADER)
	made.set_font_size("font_size", "Title", FONT_TITLE)
	made.set_type_variation("Note", "Label")
	made.set_font_size("font_size", "Note", FONT_SMALL)
	made.set_color("font_color", "Note", DIM)

	var rule := StyleBoxLine.new()
	rule.color = STEEL.lightened(0.12)
	made.set_stylebox("separator", "HSeparator", rule)
	made.set_constant("separation", "HSeparator", 1)

	made.set_stylebox("panel", "PanelContainer", box("panel", 14.0, PAD))
	# "BoardPanel" is a panel over the middle of the screen, "ScreenPanel" a menu, "MenuPanel" a small popup.
	for variation: Array in [["MenuPanel", box("menu", 14.0, 7.0)], ["ScreenPanel", box("panel", 14.0, PAD)],
			["BoardPanel", box("panel", 14.0, PAD)]]:
		made.set_type_variation(variation[0], "PanelContainer")
		made.set_stylebox("panel", variation[0], variation[1])

	for state: Array in [["normal", "button"], ["hover", "button_hover"], ["pressed", "button_pressed"], ["disabled", "button_pressed"]]:
		made.set_stylebox(state[0], "Button", box(state[1], 6.0, 8.0))
	made.set_stylebox("focus", "Button", StyleBoxEmpty.new())
	made.set_color("font_color", "Button", TEXT)
	made.set_color("font_hover_color", "Button", AMBER)
	made.set_color("font_pressed_color", "Button", AMBER)

	made.set_stylebox("normal", "LineEdit", inset(8.0, 4.0))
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
	# The engine's own boxes are too dark to see on our faces.
	made.set_icon("unchecked", "CheckBox", _check_box(false))
	made.set_icon("checked", "CheckBox", _check_box(true))
	made.set_constant("h_separation", "CheckBox", GAP)

	made.set_stylebox("panel", "TooltipPanel", box("menu", 14.0, 7.0))
	made.set_color("font_color", "TooltipLabel", TEXT)

	# What a window holds that is not a grid of slots; with the window's frame this makes `PAD`.
	made.set_type_variation("Padded", "ScrollContainer")
	var inset := StyleBoxEmpty.new()
	inset.set_content_margin_all(PAD - FRAME)
	made.set_stylebox("panel", "Padded", inset)

	# One entry in a list, sunk like an item slot, so that what belongs to it is plain.
	made.set_type_variation("Card", "PanelContainer")
	var card := StyleBoxFlat.new()
	card.bg_color = Color(0.0, 0.0, 0.0, 0.28)
	card.border_color = Color(1.0, 1.0, 1.0, 0.055)
	card.set_border_width_all(1)
	card.set_content_margin_all(GAP)
	made.set_stylebox("panel", "Card", card)

	# The area that holds lines of text or a list, sunk like a screen.
	made.set_type_variation("Inset", "PanelContainer")
	made.set_stylebox("panel", "Inset", _fading(inset(0.0, 0.0)))

	# A short-lived notice: a small, mostly see-through plate with no frame, so it does not hide the view.
	made.set_type_variation("Notice", "PanelContainer")
	var notice := StyleBoxFlat.new()
	notice.bg_color = Color(FACE.r, FACE.g, FACE.b, 0.55)
	notice.set_corner_radius_all(4)
	notice.set_content_margin(SIDE_LEFT, GAP + 2)
	notice.set_content_margin(SIDE_RIGHT, GAP + 2)
	notice.set_content_margin(SIDE_TOP, 3)
	notice.set_content_margin(SIDE_BOTTOM, 3)
	made.set_stylebox("panel", "Notice", notice)

	made.set_type_variation("ChatLine", "RichTextLabel")
	made.set_color("default_color", "ChatLine", TEXT)
	made.set_font("normal_font", "ChatLine", FONT_SCREEN)
	made.set_font_size("normal_font_size", "ChatLine", CHAT_FONT_SIZE)

	made.set_type_variation("ChatInput", "LineEdit")
	made.set_stylebox("normal", "ChatInput", inset(6.0, 4.0))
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
