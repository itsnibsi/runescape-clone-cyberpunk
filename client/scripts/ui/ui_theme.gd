## The interface's look, read from the theme `base` in `content/ui` (`docs/design/ui-format.md`): its colours, spaces and
## type by name, its frames as style boxes, and the Godot theme made of them. `reload` takes the files up again. Top-level controls set
## `theme = UiTheme.theme()` on themselves. To change the look, change `content/ui/base.toml`, not this file.
## The textures in `res://ui/` are painted from the same colours by `tools/make_ui_textures.gd`.

const ContentFolder := preload("res://scripts/content_folder.gd")
const LayeredBox := preload("res://scripts/ui/layered_box.gd")

## The typefaces and pictures a theme can name.
const FACES := {
	"inter": preload("res://assets/third_party/fonts/inter/Inter.ttf"),
	"barlow_condensed_semibold": preload("res://assets/third_party/fonts/barlow_condensed/BarlowCondensed-SemiBold.ttf"),
	"plex_mono": preload("res://assets/third_party/fonts/ibm_plex_mono/IBMPlexMono-Regular.ttf"),
}
const PICTURES := "res://ui/%s.png"

## What is wrong with the interface files, or "". `main.gd` shows it and starts nothing.
static var error := ""
## The interface files as read (`UiFiles`), for the windows in them. Null without the extension.
static var files: RefCounted
static var _data := _read()
static var _named := "base"

# The colours, by the names in the file; what each is for is said there.
static var STEEL := color("steel")
static var HIGHLIGHT := color("highlight")
static var BEZEL_TOP := color("bezel_top")
static var BEZEL_BOTTOM := color("bezel_bottom")
static var BEZEL_MID := color("bezel_mid")
static var SLOT := color("slot")
static var SLOT_EDGE := color("slot_edge")
static var TITLE_BAR := color("title_bar")
static var SCREEN := color("screen")
static var LABEL := color("label")
static var FACE := color("face")
static var TEXT := color("text")
static var DIM := color("dim")
static var AMBER := color("amber")
static var BETTER := color("better")
static var WORSE := color("worse")
static var OUTLINE := color("outline")
static var LIFE := color("life")
static var ADRENALINE := color("adrenaline")
static var RUN := color("run")
static var CHARGE := color("charge")
static var LINE := color("line")
static var CHAT_PLAYER := color("chat_player")
static var CHAT_NPC := color("chat_npc")
static var CHAT_WORLD := color("chat_world")
static var CHAT_PARTY := color("chat_party")
static var CHAT_WHISPER := color("chat_whisper")
static var CHAT_GAME := color("chat_game")
static var NAME_NPC := color("name_npc")
static var NAME_OBJECT := color("name_object")
static var NAME_ITEM := color("name_item")
static var MISSING := color("missing")

## Width of a window's frame, as it is painted.
const BEZEL := 3
## From a window's edge to its content area (`ui_window.gd`).
static var FRAME: float = look("window").get("padding", Vector2.ZERO).x

## The spacing scale every panel uses (`docs/design/interface.md`): from a panel's edge to what is in it, between its
## parts, and between things that belong together.
static var PAD := space("pad")
static var GAP := space("gap")
static var TIGHT := space("tight")
## The type scale: panel titles, everything else, and secondary notes. Chat is a size down, to fit more lines.
static var FONT_TITLE: int = type_of("title").size
static var FONT: int = type_of("label").size
static var FONT_SMALL: int = type_of("note").size
static var CHAT_FONT_SIZE: int = type_of("chat_line").size
## Menus and body text, titles, and what a screen says (chat).
static var FONT_BODY: Font = type_of("label").font
static var FONT_HEADER: Font = type_of("title").font
static var FONT_SCREEN: Font = type_of("chat_line").font

static var _theme: Theme
static var _boxes := {}  # "style/state" -> StyleBox

static func _read() -> Dictionary:
	files = ClassDB.instantiate("UiFiles") if ClassDB.class_exists("UiFiles") else null
	if files == null:
		error = "The game's extension is missing or out of date: build client-ext."
	elif not files.load(ContentFolder.path()):
		error = files.last_error()
	else:
		var made: Dictionary = files.theme("base")
		if not made.is_empty():
			return made
		error = "There is no theme `base` in %s." % ContentFolder.path().path_join("ui")
	push_error("interface: " + error)
	return {}

## Read the files again. Returns what is wrong with them, and then everything stays as it was.
static func reload() -> String:
	var fresh: RefCounted = ClassDB.instantiate("UiFiles")
	return use(fresh, _named) if fresh.load(ContentFolder.path()) else fresh.last_error()

## Take the look `id` from `from`. What asks for a colour or a style as it draws, and all that follows the Godot theme,
## changes at once; a panel that copied a colour or a space when it was made keeps the old one until it is made again.
static func use(from: RefCounted, id := "base") -> String:
	var made: Dictionary = from.theme(id)
	if made.is_empty():
		return "There is no theme `%s`." % id
	files = from
	_data = made
	_named = id
	_boxes.clear()
	var here: GDScript = load("res://scripts/ui/ui_theme.gd")
	for table: String in ["color", "space"]:
		for name: String in made[table]:
			here.set(name.to_upper(), made[table][name])
	FRAME = look("window").get("padding", Vector2.ZERO).x
	FONT_TITLE = type_of("title").size
	FONT = type_of("label").size
	FONT_SMALL = type_of("note").size
	CHAT_FONT_SIZE = type_of("chat_line").size
	FONT_BODY = type_of("label").font
	FONT_HEADER = type_of("title").font
	FONT_SCREEN = type_of("chat_line").font
	var fresh := _build()
	theme().clear()
	_theme.default_font = FONT_BODY
	_theme.default_font_size = FONT
	_theme.merge_with(fresh)
	return ""

static func _part(table: String, name: String, otherwise: Variant) -> Variant:
	var entries: Dictionary = _data.get(table, {})
	if not entries.has(name) and error.is_empty():
		push_error("interface: the theme has no %s `%s`" % [table, name])
	return entries.get(name, otherwise)

## A colour of the theme.
static func color(name: String) -> Color:
	return _part("color", name, Color.MAGENTA)

## A space of the theme, in points.
static func space(name: String) -> int:
	return _part("space", name, 0)

## How a style looks: `{type, color, frame, padding}`, without what it does not say. `state` is `plain`, `hover`, `pressed`,
## `hover_pressed`, `disabled` or `focus`.
static func look(style: String, state := "plain") -> Dictionary:
	return _part("style", style, {}).get(state, {})

## The colour a style writes or draws in.
static func ink(style: String, state := "plain") -> Color:
	return look(style, state).get("color", TEXT)

## The type a style writes in: `{font, size, tracking, caps, outline, outline_color}`.
static func type_of(style: String) -> Dictionary:
	var named: Dictionary = _data.get("type", {}).get(look(style).get("type", ""), {})
	var made := {"size": 14, "tracking": 0.0, "caps": false, "outline": 0, "outline_color": Color.BLACK}
	made.merge(named, true)
	made.font = FACES.get(named.get("face", "inter"), FACES.inter)
	return made

## A style's frame with its padding; one box for all who ask.
static func style_box(style: String, state := "plain") -> StyleBox:
	var key := style + "/" + state
	if not _boxes.has(key):
		_boxes[key] = _box_of(look(style, state))
	return _boxes[key]

static func _box_of(how: Dictionary) -> StyleBox:
	var box := _frame(how.frame) if how.has("frame") else StyleBoxEmpty.new()
	if how.has("padding"):
		_pad(box, how.padding)
	return box

static func _pad(box: StyleBox, padding: Vector2) -> void:
	for side: int in [SIDE_LEFT, SIDE_RIGHT]:
		box.set_content_margin(side, padding.x)
	for side: int in [SIDE_TOP, SIDE_BOTTOM]:
		box.set_content_margin(side, padding.y)

## A new box for a frame of the theme: the engine's own where one will do.
static func _frame(name: String) -> StyleBox:
	var parts: Array[Dictionary] = []
	for layer: Dictionary in _part("frame", name, []):
		parts.append_array(_layer(layer))
	if parts.size() == 1 and parts[0].has("box") and parts[0].side == "" and parts[0].inset == Vector2.ZERO:
		return parts[0].box
	var box := LayeredBox.new()
	box.parts = parts
	return box

static func _layer(layer: Dictionary) -> Array[Dictionary]:
	var boxes: Array[StyleBox] = []
	match layer.kind:
		"fill":
			boxes = _fill(layer)
		"shadow":
			var shadow := StyleBoxFlat.new()
			shadow.draw_center = false
			shadow.shadow_color = layer.color
			shadow.shadow_size = layer.size
			shadow.shadow_offset = Vector2.ZERO  # a shifted hole would leave a bare row under the window
			shadow.set_corner_radius_all(layer.radius)
			boxes = [shadow]
		"image":
			boxes = [box(layer.image, layer.corner)]
		"bar":
			var bar := StyleBoxFlat.new()
			bar.bg_color = layer.color
			return [{"box": bar, "inset": layer.inset, "side": layer.side, "size": float(layer.size)}]
		"dash":
			return [layer]
	var parts: Array[Dictionary] = []
	for one in boxes:
		parts.append({"box": one, "inset": layer.inset, "side": "", "size": 0.0})
	return parts

## A plain face with its edge, or a gradient under its edge.
static func _fill(layer: Dictionary) -> Array[StyleBox]:
	var made: Array[StyleBox] = []
	var flat := StyleBoxFlat.new()
	flat.set_corner_radius_all(layer.radius)
	flat.draw_center = layer.has("color") and not layer.has("color_bottom")
	if flat.draw_center:
		flat.bg_color = layer.color
		if layer.fades:
			_fade(flat, [flat.bg_color])
	elif layer.has("color_bottom"):
		var gradient := Gradient.new()
		gradient.colors = PackedColorArray([layer.color, layer.color_bottom])
		if layer.fades:
			_fade(gradient, [layer.color, layer.color_bottom])
		var picture := GradientTexture2D.new()
		picture.gradient = gradient
		picture.fill_from = Vector2(0.0, 0.0)
		picture.fill_to = Vector2(0.0, 1.0)
		picture.width = 4
		picture.height = 128
		var face := StyleBoxTexture.new()
		face.texture = picture
		made.append(face)
	if layer.has("edge"):
		flat.border_color = layer.edge
		flat.set_border_width_all(layer.width)
	if flat.draw_center or layer.has("edge"):
		made.append(flat)
	return made

## How solid window faces are, from `MIN_OPACITY` to 1 (Settings > Display).
static var window_opacity := 1.0
const MIN_OPACITY := 0.25

## The faces that follow the opacity (`fades` in the file): a flat box or a gradient -> its colours at full opacity.
static var _faded := {}

static func _fade(face: Resource, full: Array) -> void:
	_faded[face] = full
	_set_solid(face)

static func _set_solid(face: Resource) -> void:
	var colors := PackedColorArray()
	for full: Color in _faded[face]:
		colors.append(Color(full, full.a * window_opacity))
	if face is Gradient:
		face.colors = colors
	else:
		face.bg_color = colors[0]

## Faces only: frames, text and icons stay as they are.
static func set_window_opacity(value: float) -> void:
	window_opacity = clampf(value, MIN_OPACITY, 1.0)
	for face: Resource in _faded:
		_set_solid(face)

## Give a control a style other than the one its kind has. What a file's `style` does.
static func dress(control: Control, style: String) -> void:
	var made := Theme.new()
	if not control is PanelContainer:  # its children would take the type from here instead of from their own kind
		made.default_font = FONT_BODY
		made.default_font_size = FONT
	if control is Label:
		var how := type_of(style)
		_set_type(made, "Label", style)
		made.set_color("font_color", "Label", ink(style))
		made.set_stylebox("normal", "Label", style_box(style))
		made.set_constant("outline_size", "Label", how.outline)
		made.set_color("font_outline_color", "Label", how.outline_color)
		control.uppercase = how.caps
		if how.tracking > 0.0:
			var spread := FontVariation.new()
			spread.base_font = how.font
			spread.spacing_glyph = roundi(how.tracking)
			made.set_font("font", "Label", spread)
	elif control is Button:
		_set_button(made, "Button", style)
	elif control is LineEdit:
		_set_field(made, "LineEdit", style)
		if _data.get("style", {}).has(style + "_caret"):
			made.set_color("caret_color", "LineEdit", ink(style + "_caret"))
	elif control is PanelContainer:
		made.set_stylebox("panel", "PanelContainer", style_box(style))
	elif control is HSeparator and style != "separator":  # which it has already
		_set_rule(made, style)
	else:
		return
	control.theme = made

static func theme() -> Theme:
	if _theme == null:
		_theme = _build() if error.is_empty() else Theme.new()
	return _theme

## A separator is as thick as its box, which only the engine's line says by itself.
static func _set_rule(made: Theme, style: String) -> void:
	var rule := StyleBoxLine.new()
	for layer: Dictionary in _part("frame", look(style).get("frame", ""), []):
		if layer.kind == "bar":
			rule.color = layer.color
			rule.thickness = layer.size
	made.set_stylebox("separator", "HSeparator", rule)
	made.set_constant("separation", "HSeparator", rule.thickness)

## A panel's top row: its title and the button that closes it.
static func header(title: Label, close: Control) -> HBoxContainer:
	var row := HBoxContainer.new()
	title.theme_type_variation = &"Title"
	title.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	row.add_child(title)
	row.add_child(close)
	return row

## A 9-slice from `res://ui/<name>.png`: corners as painted, sides tiled.
static func box(name: String, texture_margin: float, content_margin := -1.0) -> StyleBoxTexture:
	var style := StyleBoxTexture.new()
	style.texture = load(PICTURES % name)
	style.set_texture_margin_all(texture_margin)
	style.set_content_margin_all(content_margin)
	style.axis_stretch_horizontal = StyleBoxTexture.AXIS_STRETCH_MODE_TILE
	style.axis_stretch_vertical = StyleBoxTexture.AXIS_STRETCH_MODE_TILE
	return style

## A screen set into the hardware: near black with a thin edge, for search and amounts.
static func inset(margin_x: float, margin_y: float) -> StyleBoxFlat:
	var well := _frame(look("field").get("frame", "")) as StyleBoxFlat
	if well == null:  # a theme whose fields are not one plain fill
		well = StyleBoxFlat.new()
		well.bg_color = SCREEN
	_pad(well, Vector2(margin_x, margin_y))
	return well

## One line in a style's type and colour, or in `tint`. `width` over 0 centres it in that much room.
static func write(canvas: CanvasItem, style: String, at: Vector2, text: String, tint: Variant = null, width := -1.0) -> void:
	var how := type_of(style)
	var with: Color = ink(style) if tint == null else tint
	var align := HORIZONTAL_ALIGNMENT_LEFT if width < 0.0 else HORIZONTAL_ALIGNMENT_CENTER
	if how.caps:
		text = text.to_upper()
	if how.tracking > 0.0:
		draw_tracked(canvas, how.font, at, text, how.size, with, how.tracking)
		return
	if how.outline > 0:
		canvas.draw_string_outline(how.font, at, text, align, width, how.size, how.outline, how.outline_color)
	canvas.draw_string(how.font, at, text, align, width, how.size, with)

## How wide `write` makes this text, so a container can be given room for it.
static func written_width(style: String, text: String) -> float:
	var how := type_of(style)
	var width := 0.0
	for letter in text.to_upper() if how.caps else text:
		width += how.font.get_char_size(letter.unicode_at(0), how.size).x + how.tracking
	return width

## Capitals with room between the letters, as window titles are set.
static func draw_tracked(canvas: CanvasItem, font: Font, at: Vector2, text: String, size: int, tint: Color, tracking := 1.5) -> void:
	for letter in text:
		canvas.draw_string(font, at, letter, HORIZONTAL_ALIGNMENT_LEFT, -1, size, tint)
		at.x += font.get_char_size(letter.unicode_at(0), size).x + tracking

## A small square in the frame `check_box`, ticked in the ink of `check_tick`.
static func _check_box(ticked: bool) -> ImageTexture:
	var frame := style_box("check_box") as StyleBoxFlat
	var image := Image.create_empty(16, 16, false, Image.FORMAT_RGBA8)
	image.fill(frame.border_color if frame != null else DIM)
	image.fill_rect(Rect2i(1, 1, 14, 14), frame.bg_color if frame != null else SCREEN)
	if ticked:
		var tick := ink("check_tick")
		# Two strokes, two pixels thick.
		for step in 4:
			image.fill_rect(Rect2i(3 + step, 7 + step, 2, 2), tick)
		for step in 6:
			image.fill_rect(Rect2i(7 + step, 9 - step, 2, 2), tick)
	return ImageTexture.create_from_image(image)

## A style's type on a kind of control, where it is not the type everything has.
static func _set_type(made: Theme, on: String, style: String, font := "font") -> void:
	var how := type_of(style)
	if how.font != made.default_font:
		made.set_font(font, on, how.font)
	if how.size != made.default_font_size:
		made.set_font_size(font + "_size", on, how.size)

static func _set_button(made: Theme, on: String, style: String) -> void:
	_set_type(made, on, style)
	for state: Array in [["plain", "normal", "font_color"], ["hover", "hover", "font_hover_color"], ["pressed", "pressed", "font_pressed_color"],
			["hover_pressed", "hover_pressed", "font_hover_pressed_color"], ["disabled", "disabled", "font_disabled_color"]]:
		made.set_stylebox(state[1], on, style_box(style, state[0]))
		made.set_color(state[2], on, ink(style, state[0]))
	made.set_stylebox("focus", on, _over(style))

static func _set_field(made: Theme, on: String, style: String) -> void:
	_set_type(made, on, style)
	made.set_stylebox("normal", on, style_box(style))
	made.set_stylebox("focus", on, _over(style))
	made.set_color("font_color", on, ink(style))
	made.set_color("font_placeholder_color", on, ink("field_hint"))

## What is drawn over a control that has the keys: a frame without padding, or nothing.
static func _over(style: String) -> StyleBox:
	var how := look(style, "focus")
	return _frame(how.frame) if how.has("frame") else StyleBoxEmpty.new()

static func _build() -> Theme:
	var made := Theme.new()
	made.default_font = FONT_BODY
	made.default_font_size = FONT
	made.set_color("font_color", "Label", ink("label"))
	for variation: Array in [["Title", "title"], ["Note", "note"]]:
		made.set_type_variation(variation[0], "Label")
		_set_type(made, variation[0], variation[1])
		made.set_color("font_color", variation[0], ink(variation[1]))

	# "BoardPanel" is a panel over the middle of the screen, "ScreenPanel" a menu, "MenuPanel" a small popup, "Card" one entry
	# in a list, sunk like an item slot, "Inset" an area that holds lines of text or a list, "Notice" a short-lived plate.
	made.set_stylebox("panel", "PanelContainer", style_box("panel"))
	for variation: Array in [["MenuPanel", "menu"], ["ScreenPanel", "screen"], ["BoardPanel", "board"], ["Card", "card"],
			["Inset", "inset"], ["Notice", "notice"]]:
		made.set_type_variation(variation[0], "PanelContainer")
		made.set_stylebox("panel", variation[0], style_box(variation[1]))
	made.set_stylebox("panel", "TooltipPanel", style_box("tooltip"))
	made.set_color("font_color", "TooltipLabel", ink("tooltip"))
	# What a window holds that is not a grid of slots; with the window's frame this makes `PAD`.
	made.set_type_variation("Padded", "ScrollContainer")
	made.set_stylebox("panel", "Padded", style_box("padded"))

	_set_rule(made, "separator")

	_set_button(made, "Button", "button")

	_set_field(made, "LineEdit", "field")

	for state: String in ["grabber", "grabber_highlight", "grabber_pressed"]:
		made.set_stylebox(state, "VScrollBar", style_box("scroll_bar_grabber"))
	made.set_stylebox("scroll", "VScrollBar", style_box("scroll_bar"))

	_set_button(made, "CheckBox", "check")
	made.clear_stylebox("disabled", "CheckBox")  # the margins of the engine's own give a tick box its height
	# The engine's own boxes are too dark to see on our faces.
	made.set_icon("unchecked", "CheckBox", _check_box(false))
	made.set_icon("checked", "CheckBox", _check_box(true))
	made.set_constant("h_separation", "CheckBox", GAP)

	made.set_type_variation("ChatLine", "RichTextLabel")
	made.set_color("default_color", "ChatLine", ink("chat_line"))
	_set_type(made, "ChatLine", "chat_line", "normal_font")
	return made
