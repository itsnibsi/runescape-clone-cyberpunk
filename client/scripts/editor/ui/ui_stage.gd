extends Control
## The window being edited, as the game makes it (`BuiltWindow`), with sample things in it. A click chooses a part and a drag
## moves it to between two others; with `trying` the window itself takes the mouse. With no `screen` it stands at its own
## size; with one, where the game would put it on a screen of that size.

const UiTheme := preload("res://scripts/ui/ui_theme.gd")
const BuiltWindow := preload("res://scripts/ui/built_window.gd")
const UiWindow := preload("res://scripts/ui/ui_window.gd")
const Layout := preload("res://scripts/ui/layout.gd")
const ContextMenu := preload("res://scripts/context_menu.gd")
const Card := preload("res://scripts/ui/widgets/card.gd")
const Text := preload("res://scripts/ui/widgets/text.gd")
const JournalPanel := preload("res://scripts/ui/journal_panel.gd")
const SkillTile := preload("res://scripts/ui/widgets/skill_tile.gd")
const PartsTree := preload("res://scripts/editor/ui/ui_tree.gd")
## The screen the windows' `home` is written for.
const HOME_SCREEN := Vector2(1920, 1080)
## A part with nothing in it has no size, and could not be found again.
const EMPTY := Vector2(48, 26)
## This near its edge, something is dropped beside a part that holds others, not into it.
const EDGE := 5.0

signal picked(name: String)
signal dropped(carried: Dictionary, parent: String, at: int)
signal asked(name: String, at: Vector2)
signal said(text: String)

## Gets what the window would send.
class Listener extends Node:
	signal heard(what: String, args: Dictionary)

	func send_intent(what: String, args: Dictionary) -> bool:
		heard.emit(what, args)
		return true

var built: BuiltWindow
var chosen := ""
var trying := false:
	set(on):
		trying = on
		_over.mouse_filter = Control.MOUSE_FILTER_IGNORE if on else Control.MOUSE_FILTER_STOP
		_ease_empty()
var screen := Vector2.ZERO
## How the parts hang together, for finding places.
var parts_tree: PartsTree
var _canvas := Control.new()
var _ground := ColorRect.new()
var _frame: UiWindow
var _over := Control.new()
var _note := Label.new()
var _menu: PanelContainer = ContextMenu.new()
var _listener := Listener.new()
var _library: RefCounted
var _hover := ""
var _spot := {}  # where what is dragged would go: {parent, at, line}

func _init(library: RefCounted, tree: PartsTree) -> void:
	_library = library
	parts_tree = tree
	clip_contents = true
	size_flags_vertical = Control.SIZE_EXPAND_FILL
	add_child(_listener)
	_listener.heard.connect(func(what: String, args: Dictionary) -> void: said.emit("Would send %s %s" % [what, args]))
	add_child(_canvas)
	_ground.color = UiTheme.SCREEN
	_ground.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_canvas.add_child(_ground)
	_note.theme_type_variation = &"Note"
	_note.add_theme_color_override(&"font_color", UiTheme.WORSE)
	_note.position = Vector2(UiTheme.GAP, UiTheme.GAP)
	add_child(_over)
	add_child(_note)
	_over.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	_over.draw.connect(_draw_over)
	_over.gui_input.connect(_on_input)
	_over.mouse_exited.connect(func() -> void: _hover = "")
	_over.set_drag_forwarding(_drag, _can_drop, func(at: Vector2, carried: Variant) -> void:
		var spot := spot_at(at)
		_spot = {}
		dropped.emit(carried, spot.parent, spot.at))
	add_child(_menu)
	_menu.chosen.connect(_perform)

## Show the window as `files` have it. Without files (something is wrong) or without the window, what was there stays.
func show_window(id: String, files: RefCounted, wrong: int) -> void:
	_note.text = "" if files != null else "Shown as it last was: %d thing%s to put right" % [wrong, "" if wrong == 1 else "s"]
	if built != null and built.id() != id:
		_clear()
	if files == null or files.window(id).is_empty():
		if built == null:
			_note.text = "Nothing to show until what is wrong is put right"
		return
	if built != null and _frame != null != (files.window(id).place == "dock"):
		_clear()
	if built != null:
		var was := built.reload(files)
		if not was.is_empty():
			_note.text = was
	else:
		built = BuiltWindow.new(id, _library, files)
		built.remove_from_group(BuiltWindow.GROUP)  # it follows the editor, not the files on disk
		built.conn = _listener
		built.chosen.connect(_perform)
		built.menu_requested.connect(func(entries: Array, at: Vector2) -> void: _menu.open(at, entries))
		built.visibility_changed.connect(func() -> void:
			if not built.visible:  # tried its cross
				built.show.call_deferred())
		if built.window.place == "dock":
			_frame = UiWindow.new()
			_canvas.add_child(_frame)
			_frame.body.add_child(built)
		else:
			_canvas.add_child(built)
		_fill()
	_ease_empty()
	_arrange()
	if _frame != null:
		var short := built.get_combined_minimum_size() - _frame.body.size
		if short.x > 0.0 or short.y > 0.0:
			var needs: Vector2 = _frame.size + short.max(Vector2.ZERO)
			_note.text = "It opens smaller than what is in it: %d by %d would do" % [ceili(needs.x), ceili(needs.y)]

func _clear() -> void:
	built.queue_free()
	if _frame != null:
		_frame.queue_free()
	built = null
	_frame = null

func _fill() -> void:
	var all: Array = _library.item_ids()
	var worn := {}
	for id: int in all:
		var slot: int = _library.item(id).wear_slot
		if slot >= 0:
			worn[slot] = {"slot": slot, "item": id, "count": 1}
	var some := func(many: int) -> Array:
		return range(many).map(func(slot: int) -> Dictionary: return {"slot": slot, "item": all[slot % all.size()], "count": [1, 1, 25, 1, 130000][slot % 5]})
	built.fill("inventory.slots", some.call(20))
	built.fill("equipment.slots", worn.values())
	var implants := all.filter(func(id: int) -> bool: return _library.item(id).get("load", 0) > 0)
	built.fill("implants.slots", range(implants.size()).map(func(slot: int) -> Dictionary: return {"slot": slot, "item": implants[slot], "count": 1}))
	built.tell("implants.load", "Load 2 / 8")
	built.tell("implants.charge", "Charge 45%")
	for line: Array in [["level", "34"], ["health", "72/100"], ["max_hit", "21"], ["accuracy", "+6"], ["armour", "+12"],
			["playtime", "3 h 20 min"], ["gathered", "412"], ["made", "87"], ["felled", "33"], ["knocked_out", "2"]]:
		built.tell("character." + line[0], line[1])
	built.tell("combat.weapon", "Pry bar")
	built.tell("skills.health", "72/100")
	built.tell("skills.total", "145")
	built.fill_list("skills.tiles", _library.skills().map(func(skill: Dictionary) -> Control: return SkillTile.make(skill.name, 50, 0.4)))
	built.fill_list("skills.ladder", ["A level and what it opens", "Another"].map(_card))
	built.fill_list("journal.quests", [["new", "Not begun yet"], ["active", "Under way"], ["done", "Finished"]].map(func(quest: Array) -> Control:
		return JournalPanel.quest_button_for(quest[1], quest[0])))
	built.fill_list("abilities.book", ["A style of fighting", "Its abilities", "Another style", "Its abilities"].map(_card))
	built.fill_list("messages.lines", ["What the game says", "What a player says"].map(_card))
	built.fill("bank.slots", some.call(60))
	built.fill("shop.slots", some.call(30))
	built.fill_list("exchange.offers", ["An offer and how far it is", "Another", "An empty slot"].map(_card))
	built.fill_list("exchange.found", ["Something found", "Another thing"].map(_card))
	built.tell("exchange.picked", "What is picked")
	built.tell("exchange.going", "Last 13, 120 traded lately.")
	built.tell("exchange.refusal", "Not enough Scrip.")
	for price: Array in [["shop.each", 14, 14], ["shop.total", 42, 42], ["shop.money", 500, 458], ["exchange.guide", 14, 14],
			["exchange.total", 42, 42], ["exchange.money", 500, 458]]:
		built.tell_price(price[0], price[1], price[2])

static func _card(words: String) -> Control:
	return Card.make(Text.label(words, UiTheme.TEXT))

func _ease_empty() -> void:
	if built == null:
		return
	for name: String in built.parts:
		if _is_empty(name) and not trying:
			built.parts[name].custom_minimum_size = built.parts[name].custom_minimum_size.max(EMPTY)

func _is_empty(name: String) -> bool:
	return parts_tree.is_open(name) and parts_tree.inside(name).is_empty()

func _process(_delta: float) -> void:
	if is_visible_in_tree():
		_arrange()
		_over.queue_redraw()

func _arrange() -> void:
	var whole := screen if screen != Vector2.ZERO else size
	var fit := minf(minf(size.x / whole.x, size.y / whole.y), 1.0)
	if built == null:
		_ground.size = Vector2.ZERO
		return
	var wants := built.get_combined_minimum_size()
	if _frame != null:
		var home: Rect2 = built.window.home
		var least: Vector2 = built.window.min
		var at := Rect2(((whole - home.size) / 2.0).floor(), home.size)
		if screen != Vector2.ZERO:
			at = Layout.place(Layout.anchor(home, HOME_SCREEN), screen, least)
		_frame.show_frame(at, [built.id()], [built.window.title], built.id(), false, false, true)
		built.position = Vector2.ZERO
		built.size = _frame.body.size
	else:
		if screen == Vector2.ZERO:  # a window bigger than the room there is is shown smaller
			fit = minf(fit, minf((size.x - UiTheme.PAD * 2) / wants.x, (size.y - UiTheme.PAD * 2) / wants.y))
			whole = size / fit
		built.size = wants
		built.position = ((whole - wants) / 2.0).floor()
	_canvas.scale = Vector2(fit, fit)
	_canvas.position = ((size - whole * fit) / 2.0).floor()
	_ground.size = whole

func _perform(entry: Dictionary) -> void:
	if entry.has("run"):
		entry.run.call()
	elif entry.kind != "cancel":
		said.emit("Would %s %s" % [entry.kind, entry.get("target", {}).get("name", "")])

# ---- finding parts ----

## Where a part is on the overlay; empty if it is not to be seen.
func rect_of(name: String) -> Rect2:
	var part: Control = built.parts.get(name) if built != null else null
	if part == null or not part.is_visible_in_tree():
		return Rect2()
	return _over.get_global_transform().affine_inverse() * part.get_global_transform() * Rect2(Vector2.ZERO, part.size)

## The innermost part at a point, or "".
func part_at(point: Vector2) -> String:
	var root: String = built.window.root if built != null else ""
	return _deepest(root, point) if rect_of(root).has_point(point) else ""

func _deepest(name: String, point: Vector2) -> String:
	for child: String in parts_tree.inside(name):
		if rect_of(child).has_point(point):
			return _deepest(child, point)
	return name

## Where something dropped at a point goes: `{parent, at, line}`, or empty. `line` is drawn there.
func spot_at(point: Vector2) -> Dictionary:
	var name := part_at(point)
	if name.is_empty():
		return {}
	var root: String = built.window.root
	while name != root and (not parts_tree.is_open(name) or _at_its_edge(name, point)):
		name = parts_tree.parent_of(name)
	if not parts_tree.is_open(name):
		return {}
	var type: String = parts_tree.nodes[name].type
	var there := rect_of(name)
	var inside := parts_tree.inside(name)
	if type == "tabs":
		return {"parent": name, "at": inside.size(), "line": there}
	var axis := 0 if type == "row" else 1
	var at := 0
	for child: String in inside:
		if rect_of(child).get_center()[axis] < point[axis]:
			at += 1
	var place: float = there.position[axis] + 2.0
	if at > 0:
		place = rect_of(inside[at - 1]).end[axis] + 1.0
		if at < inside.size():
			place = (place + rect_of(inside[at]).position[axis]) / 2.0
	elif not inside.is_empty():
		place = rect_of(inside[0]).position[axis] - 1.0
	var line := there
	line.position[axis] = place - 1.0
	line.size[axis] = 3.0
	return {"parent": name, "at": at, "line": line}

## Whether a point is so near the side of a part that faces the one beside it that beside is meant, not inside.
func _at_its_edge(name: String, point: Vector2) -> bool:
	var axis := 0 if parts_tree.nodes[parts_tree.parent_of(name)].type == "row" else 1
	var there := rect_of(name)
	var edge := minf(EDGE, there.size[axis] / 4.0)
	return point[axis] < there.position[axis] + edge or point[axis] > there.end[axis] - edge

func _on_input(event: InputEvent) -> void:
	if event is InputEventMouseMotion:
		_hover = part_at(event.position)
	elif event is InputEventMouseButton and event.pressed and event.button_index in [MOUSE_BUTTON_LEFT, MOUSE_BUTTON_RIGHT]:
		var name := part_at(event.position)
		picked.emit(name)
		if event.button_index == MOUSE_BUTTON_RIGHT:
			asked.emit(name, _over.get_global_transform() * event.position)
		_over.accept_event()
	elif event is InputEventMouseButton and event.pressed and event.button_index in [MOUSE_BUTTON_WHEEL_UP, MOUSE_BUTTON_WHEEL_DOWN]:
		var under: Control = built.parts.get(part_at(event.position)) if built != null else null
		if under is ScrollContainer:
			under.scroll_vertical += 40 if event.button_index == MOUSE_BUTTON_WHEEL_DOWN else -40

func _drag(at: Vector2) -> Variant:
	var name := part_at(at)
	if name.is_empty() or name == built.window.root:
		return null
	return PartsTree.carry(_over, {"part": name}, name)

func _can_drop(at: Vector2, carried: Variant) -> bool:
	_spot = {}
	if not carried is Dictionary or not (carried.has("part") or carried.has("kind")):
		return false
	var spot := spot_at(at)
	if spot.is_empty() or carried.has("part") and spot.parent in parts_tree.under(carried.part):
		return false
	_spot = spot
	return true

func _notification(what: int) -> void:
	if what == NOTIFICATION_DRAG_END:
		_spot = {}

# ---- what is drawn over it ----

func _draw_over() -> void:
	if trying or built == null:
		return
	for name: String in built.parts:
		if _is_empty(name):
			_dashes(rect_of(name))
	if not _hover.is_empty() and _hover != chosen and _spot.is_empty():
		_over.draw_rect(rect_of(_hover), UiTheme.TEXT, false, 1.0)
		_tag(_hover, UiTheme.TEXT)
	var there := rect_of(chosen)
	if there.has_area():
		_over.draw_rect(there, UiTheme.AMBER, false, 2.0)
	if not _spot.is_empty():
		_over.draw_rect(_spot.line, UiTheme.AMBER, parts_tree.nodes[_spot.parent].type != "tabs", 2.0 if parts_tree.nodes[_spot.parent].type == "tabs" else -1.0)

func _dashes(there: Rect2) -> void:
	var corners := [there.position, Vector2(there.end.x, there.position.y), there.end, Vector2(there.position.x, there.end.y)]
	for i in 4:
		_over.draw_dashed_line(corners[i], corners[(i + 1) % 4], UiTheme.DIM, 1.0, 4.0)

## The name over the outline's corner.
func _tag(name: String, ink: Color) -> void:
	var there := rect_of(name)
	var font := UiTheme.FONT_BODY
	var wide := font.get_string_size(name, HORIZONTAL_ALIGNMENT_LEFT, -1, UiTheme.FONT_SMALL).x
	var at := Vector2(there.position.x, maxf(there.position.y - 16.0, 0.0))
	_over.draw_rect(Rect2(at, Vector2(wide + 8.0, 16.0)), UiTheme.BEZEL_BOTTOM)
	_over.draw_string(font, at + Vector2(4.0, 12.0), name, HORIZONTAL_ALIGNMENT_LEFT, -1, UiTheme.FONT_SMALL, ink)
