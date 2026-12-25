## Stands between the interface document and the data editor's form (`data_form.gd`): the part that is chosen looks like a
## definition with only the keys it can have, each with the choices there are in this window. The form's key is
## `<type>.<name>` for a part, `window.<id>` for the window itself.

const Schema := preload("res://scripts/editor/data/data_schema.gd")
const TITLE_OF := "title of "
## What a button can do, and a menu cannot.
const BUTTONS_DO := ["close", "trade", "back", "send", "accept", "more"]
## What the tree and the preview edit.
const NOT_HERE := ["children", "pages", "titles"]
## The types whose `titles` are a list in the form; those of the tabs are written on the pages.
const WITH_TITLES := ["choice", "dropdown", "cycle"]

var doc: Object
var window := ""
## The chosen part, or "" for the window itself.
var part := ""
## What of the look is chosen, if it is edited and not a window: "space", or "type." and a name.
var look := ""
var _looks: Dictionary
var _node: Dictionary
var _window: Dictionary

func _init(document: Object, content_dir: String) -> void:
	doc = document
	var schema := Schema.new()
	if not schema.load_from(content_dir, "ui.schema.json"):
		push_error(schema.error)
	_window = schema.kind("window")
	_looks = schema.kind("theme")
	_node = _window.fields.node.items

func key() -> String:
	if not look.is_empty():
		return "look." + look
	return "window." + window if part.is_empty() else "%s.%s" % [type_of(part), part]

func nodes() -> Dictionary:
	var held: Variant = doc.value("window." + window).get("node")
	return held if held is Dictionary else {}

func type_of(name: String) -> String:
	return nodes().get(name, {}).get("type", "")

## Every node of one of these types.
func named(types: Array) -> Array:
	var all := nodes()
	return all.keys().filter(func(name: String) -> bool: return all[name] is Dictionary and all[name].get("type") in types)

func pages() -> Array:
	var out: Array = []
	for name: String in named(["tabs"]):
		out.append_array(nodes()[name].get("pages", []))
	return out

func theme() -> Dictionary:
	return doc.value("theme.base")

# ---- what the form asks of a document ----

func has(which: String) -> bool:
	if not look.is_empty():
		return which == key()
	return which == key() and (nodes().has(part) if not part.is_empty() else not doc.value("window." + window).is_empty())

func value(_which: String) -> Dictionary:
	if not look.is_empty():
		var found: Dictionary = theme()
		for step: String in look.split("."):
			found = found.get(step, {})
		return found
	if part.is_empty():
		var all: Dictionary = doc.value("window." + window)
		for key_of: String in ["place", "root", "node"]:
			all.erase(key_of)
		return all
	var held: Dictionary = nodes()[part].duplicate()
	var titles: Array = held.get("titles", [])
	var turned: Array = held.get("pages", [])
	var titled: bool = held.get("type") in WITH_TITLES
	for key_of: String in NOT_HERE + ["type"]:
		if not (titled and key_of == "titles"):
			held.erase(key_of)
	for i: int in mini(titles.size(), turned.size()):
		held[TITLE_OF + turned[i]] = titles[i]
	return held

func set_value(_which: String, path: Array, to: Variant, typing: bool) -> String:
	return doc.set_value(_owner(), _at(path), to, typing)

func clear(_which: String, path: Array) -> String:
	return doc.clear(_owner(), _at(path))

func insert(_which: String, path: Array, at: int, to: Variant, _headed: bool) -> String:
	return doc.insert(_owner(), _at(path), at, to)

func shift(_which: String, path: Array, from: int, to: int) -> String:
	return doc.shift(_owner(), _at(path), from, to)

func _owner() -> String:
	return "window." + window if look.is_empty() else "theme.base"

func _at(path: Array) -> Array:
	if not look.is_empty():
		return Array(look.split(".")) + path
	if part.is_empty():
		return path
	if path[0].begins_with(TITLE_OF):
		return ["node", part, "titles", nodes()[part].pages.find(path[0].trim_prefix(TITLE_OF))]
	return ["node", part] + path

## Problems about what is chosen, as the form shows them: `{path, message}`.
func problems_here(all: Array) -> Array:
	var out: Array = []
	if not look.is_empty():
		var start := "theme.base.%s." % look
		for problem: Dictionary in all:
			if problem.key.begins_with(start):
				out.append({"path": Array(problem.key.trim_prefix(start).split(".")), "message": problem.message})
		return out
	for problem: Dictionary in all:
		if not is_about(problem, part):
			continue
		var steps := Array(problem.key.split(".")).slice(2 if part.is_empty() else 4)
		var said: String = problem.message
		if said.begins_with("`") and said.ends_with("` is missing"):
			steps.append(said.get_slice("`", 1))
		if steps.size() > 1 and steps[0] == "titles" and str(steps[1]).is_valid_int():
			steps = [TITLE_OF + str(nodes()[part].get("pages", []).get(int(steps[1])))]
		out.append({"path": steps.map(func(s: String) -> Variant: return int(s) if s.is_valid_int() else s), "message": said})
	return out

## Whether it is of this part; of the window itself, if `name` is "".
func is_about(problem: Dictionary, name: String) -> bool:
	return part_of(problem) == [window, name]

## `[window, part]` of a problem's key, each "" if it is of none.
static func part_of(problem: Dictionary) -> Array:
	var steps: PackedStringArray = problem.key.split(".")
	if steps.size() < 2 or steps[0] != "window":
		return ["", ""]
	return [steps[1], steps[3] if steps.size() > 3 and steps[2] == "node" else ""]

# ---- what the form asks of a schema ----

func kind(_type: String) -> Dictionary:
	if look == "space":
		var spaces := {"fields": {}, "required": theme().get("space", {}).keys()}
		for name: String in spaces.required:
			spaces.fields[name] = {"type": "int", "low": 0, "high": 100, "about": "Points", "optional": false}
		return spaces
	if not look.is_empty():
		return _of_type()
	return _of_window() if part.is_empty() else _of_node()

func _of_type() -> Dictionary:
	var out: Dictionary = _looks.fields.type.items.duplicate(true)
	for name: String in out.fields:
		out.fields[name].optional = false
	out.required = ["face", "size"]
	out.fields.size.low = 1
	out.fields.tracking.merge({"type": "number", "default": 0.0}, true)
	out.fields.caps.default = false
	out.fields.outline.default = 0
	out.fields.outline_color.merge({"type": "text", "default": ""}, true)
	return out

func _of_window() -> Dictionary:
	var out := {"fields": {}, "required": []}
	var place: String = doc.value("window." + window).get("place", "dock")
	for name: String in doc.window_keys(place):
		var of: Dictionary = _window.fields[name].duplicate(true)
		if name not in ["max", "suspends"]:
			out.required.append(name)
			of.optional = false
			if of.get("default") == null:  # taken out by hand: something to put it back with
				of.default = range(of.least).map(func(_i: int) -> int: return 0) if of.type == "list" else ""
		if name == "suspends":
			of.items.merge({"type": "enum", "choices": Array(doc.window_names()).filter(func(id: String) -> bool: return id != window)}, true)
		if name == "on_close":
			of.choices = Array(doc.intents_for("on_close", ""))
		out.fields[name] = of
	return out

func _of_node() -> Dictionary:
	var type := type_of(part)
	var node: Dictionary = nodes()[part]
	var out := {"fields": {}, "required": []}
	for title: String in node.get("pages", []) if type == "tabs" else []:
		out.fields[TITLE_OF + title] = {"type": "text", "about": "The words on the button that turns to this page", "optional": false}
		out.required.append(TITLE_OF + title)
	var keys: Dictionary = doc.node_keys(type)
	# Its own keys first: what it is before how big it is.
	var order: Array = keys.keys().filter(func(k: String) -> bool: return k not in ["width", "height", "style"]) + ["width", "height", "style"]
	order = order.filter(func(k: String) -> bool: return _node.fields[k].type != "list") + order.filter(func(k: String) -> bool:
		return _node.fields[k].type == "list")
	for name: String in order:
		if name in NOT_HERE and not (type in WITH_TITLES and name == "titles") or not keys.has(name):
			continue
		var of := _refined(_node.fields[name].duplicate(true), name, node, type)
		if of.is_empty():
			continue
		out.fields[name] = of
		if keys[name]:
			out.required.append(name)
	return out

## A key of a node with the choices it has here; empty if there is nothing to choose.
func _refined(of: Dictionary, name: String, node: Dictionary, type: String) -> Dictionary:
	if of.type not in ["list", "table", "map"]:
		of.optional = false  # shown with what it then is
		if of.get("default") == null:
			of.default = ""
	elif of.type == "list" and of.get("default") == null:  # taken out by hand
		of.default = []
	of.nothing = "none"
	match name:
		"width", "height":
			of.merge({"default": "fit", "start": 120, "low": 1}, true)
			of.about = "Points; fit, its natural size; or fill, a share of the room that is left"
		"gap":
			of.merge({"default": "tight" if type == "tabs" else 0, "choices": theme().get("space", {}).keys(), "start": 0}, true)
			of.about = "Between what is in it: a space of the look, or points"
		"style":
			var styles: Array = theme().get("style", {}).keys()
			if type == "slots":
				styles = styles.filter(func(s: String) -> bool: return s + "_count" in styles)
			of.merge({"type": "enum", "choices": styles, "default": doc.usual_style(type)}, true)
		"intent":
			of.choices = Array(doc.intents_for("button", ""))
		"do":
			of.choices = BUTTONS_DO
		"bind":
			of.choices = Array(doc.data_for(type))
		"align":
			of.default = "center" if type == "tabs" else "start"
		"drag":
			of.choices = Array(doc.intents_for("drag", node.get("bind", "")))
		"worn_when_shown":
			of = _choose(of, pages())
		"search":
			of = _choose(of, named(["field"]))
		"across":
			of.merge({"start": 4, "low": 1}, true)
			of.default = "" if type == "slots" else 1
			if type != "slots":
				of.merge({"type": "number", "about": "Rows side by side"}, true)
		"rows", "title_width":
			of.default = 0
		"clear", "flush", "hides", "whole", "wraps":
			of.default = false
		"text", "unit", "tip":
			of.default = ""
		"places":
			of.about = "A line for each row of slots, their names with spaces between, - for a gap"
			of.items.about = of.about
		"choices":
			of.items.about = "An amount, or all"
			of.items.start = 1
		"menu":
			of.items = _menu_line(of.items, node.get("bind", ""))
	if of.has("choices") and of.choices.is_empty() and of.type == "enum":
		return {}
	return of

func _menu_line(of: Dictionary, bind: String) -> Dictionary:
	of = of.duplicate(true)
	of.default = {"do": "examine"}
	of.fields.intent.choices = Array(doc.intents_for("menu", bind))
	of.fields["do"].choices = of.fields["do"].choices.filter(func(a: String) -> bool:
		return a not in BUTTONS_DO and (a != "use" or bind == "inventory.slots"))
	of.fields.amounts = _choose(of.fields.amounts, named(["amount", "quantity"]))
	of.fields.first_when_shown = _choose(of.fields.first_when_shown, pages())
	for name: String in of.fields.keys():
		if of.fields[name].has("choices") and of.fields[name].choices.is_empty():
			of.fields.erase(name)
		else:
			of.fields[name].optional = true
			of.fields[name].nothing = "none"
	return of

static func _choose(of: Dictionary, from: Array) -> Dictionary:
	return of.merged({"type": "enum", "choices": from}, true)
