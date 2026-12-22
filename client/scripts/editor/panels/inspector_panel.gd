extends PanelContainer
## What is selected, and every field of it that can be changed. With nothing selected it shows what is in hand.
## Follows `../README.md`: `setup(state)`. Every change goes through `state.edit`, so it is one undo step.

const UiTheme := preload("res://scripts/ui/ui_theme.gd")
const LoadMeter := preload("res://scripts/editor/load_meter.gd")
const Kit := preload("res://scripts/editor/panels/panel_kit.gd")
const Catalogue := preload("res://scripts/editor/panels/catalogue.gd")
const Stepper := preload("res://scripts/editor/panels/stepper.gd")
const Dialogs := preload("res://scripts/editor/panels/dialogs.gd")

const ALWAYS := "always"

var state: Object
var catalogue := Catalogue.new()
var body := VBoxContainer.new()
var _later := false

func setup(editor_state: Object) -> void:
	state = editor_state
	read_catalogue()
	state.selection_changed.connect(func(_uids: PackedInt64Array) -> void: refresh_soon())
	state.document_changed.connect(func(_delta: Dictionary) -> void: refresh_soon())
	state.brush_changed.connect(func(_brush: Dictionary) -> void: refresh_soon())
	refresh()

## The definitions as they are on disk now.
func read_catalogue() -> void:
	catalogue.load_content(state.get("content_dir") if state.get("content_dir") else Catalogue.content_dir())

func _init() -> void:
	var column := Kit.frame(self, "Inspector")
	var scroll := ScrollContainer.new()
	scroll.size_flags_vertical = Control.SIZE_EXPAND_FILL
	scroll.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	column.add_child(scroll)
	body.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	body.add_theme_constant_override(&"separation", UiTheme.TIGHT)
	scroll.add_child(body)

## Rebuild once the frame is over: what asked for it may be one of the controls about to go.
func refresh_soon() -> void:
	if not _later:
		_later = true
		refresh.call_deferred()

## The entries of the selection that still exist.
func selected() -> Array:
	var out: Array = []
	for uid: int in state.selection:
		var entry: Dictionary = state.doc.entry(uid)
		if not entry.is_empty():
			out.append(entry)
	return out

func refresh() -> void:
	_later = false
	Kit.clear(body)
	var entries := selected()
	if entries.is_empty():
		_show_hand()
	elif entries.size() == 1:
		_show_one(entries[0])
	else:
		_show_many(entries)

# --- What is shown ---------------------------------------------------------

func _show_hand() -> void:
	var brush: Dictionary = state.brush
	if brush.get("type") == "entry":
		body.add_child(Kit.note("In hand"))
		_about(brush.key)
	elif brush.get("type") == "clip":
		body.add_child(Kit.note("In hand: the stamp %s" % brush.clip.get("name", "(copied)")))
	else:
		body.add_child(Kit.note("Nothing selected."))

## Name, key, footprint and the texts of its definition.
func _about(key: String) -> void:
	var def := catalogue.find(key)
	var title := Label.new()
	title.text = def.get("name", Catalogue.pretty(key))
	title.add_theme_color_override(&"font_color", UiTheme.AMBER)
	title.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	body.add_child(title)
	var key_line := Kit.note(key)
	key_line.autowrap_mode = TextServer.AUTOWRAP_ARBITRARY
	body.add_child(key_line)
	if def.is_empty():
		body.add_child(Kit.note("No definition has this key."))
		return
	if def.kind == "object":
		body.add_child(Kit.note("%d x %d %s%s" % [def.width, def.length, "wall" if def.wall else def.category,
			", blocks walking" if def.blocks_walk else ""]))
		var cost := LoadMeter.weight(key, def.model)
		body.add_child(Kit.note("%s triangles%s" % [LoadMeter.grouped(cost.triangles),
			", %d light%s" % [cost.lights, "" if cost.lights == 1 else "s"] if cost.lights > 0 else ""]))
	if not def.examine.is_empty():
		body.add_child(Kit.note("\"%s\"" % def.examine))
	if not def.options.is_empty():
		body.add_child(Kit.note("Options: " + ", ".join(PackedStringArray(def.options))))

func _show_one(e: Dictionary) -> void:
	_about(e.key)
	body.add_child(HSeparator.new())
	var uid: int = e.uid
	body.add_child(Stepper.make("Tile east", e.tile.x, func(to: int) -> void: _move([uid], Vector2i(to - e.tile.x, 0), 0)))
	body.add_child(Stepper.make("Tile north", e.tile.y, func(to: int) -> void: _move([uid], Vector2i(0, to - e.tile.y), 0)))
	body.add_child(Stepper.make("Level", e.level, func(to: int) -> void: _move([uid], Vector2i.ZERO, to - e.level)))
	if e.kind == "object":
		_looks(e)
	elif e.kind == "npc":
		body.add_child(Stepper.make("Wander", e.get("wander", 0), func(to: int) -> void: _change(uid, {"wander": to}), 1, 0, 64))
		var route: Array = e.get("route", [])
		var row := HBoxContainer.new()
		var stops := Kit.note("Patrol: %d stops  (P adds)" % route.size() if not route.is_empty() else "No patrol  (P draws one)")
		stops.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		row.add_child(stops)
		if not route.is_empty():
			row.add_child(Kit.chip("Clear", func() -> void: _change(uid, {"route": []})))
		body.add_child(row)
	if e.kind != "item":
		_appears([e])
	_actions([e])

## Turn, nudge, yaw and scale, held to what the object may do without leaving the tiles it blocks.
func _looks(e: Dictionary) -> void:
	var uid: int = e.uid
	var limits: Dictionary = state.doc.loose_limits(e.key) if state.doc.has_method("loose_limits") else {}
	var nudge_most: int = limits.get("nudge", 50)
	var yaw_most: int = limits.get("yaw", 45)
	var least: int = limits.get("scale_min", 50)
	var most: int = limits.get("scale_max", 200)
	var nudge: Vector2i = e.get("nudge", Vector2i.ZERO)
	body.add_child(Stepper.make("Turn", e.get("rot", 0), func(to: int) -> void: _change(uid, {"rot": posmod(to, 4)})))
	body.add_child(Stepper.make("Nudge E", nudge.x, func(to: int) -> void: _change(uid, {"nudge": Vector2i(to, nudge.y)}),
		5, -nudge_most, nudge_most, nudge_most > 0))
	body.add_child(Stepper.make("Nudge N", nudge.y, func(to: int) -> void: _change(uid, {"nudge": Vector2i(nudge.x, to)}),
		5, -nudge_most, nudge_most, nudge_most > 0))
	body.add_child(Stepper.make("Yaw", e.get("yaw", 0), func(to: int) -> void: _change(uid, {"yaw": to}),
		5, -yaw_most, yaw_most, yaw_most > 0))
	body.add_child(Stepper.make("Scale %", e.get("scale", 100), func(to: int) -> void: _change(uid, {"scale": to}),
		5, least, most, most > least))
	if nudge_most == 0:
		body.add_child(Kit.note("A wall stays on its edge."))

func _show_many(entries: Array) -> void:
	var title := Label.new()
	title.text = "%d selected" % entries.size()
	title.add_theme_color_override(&"font_color", UiTheme.AMBER)
	body.add_child(title)
	var counts := {}
	for e: Dictionary in entries:
		counts[e.key] = counts.get(e.key, 0) + 1
	var keys: Array = counts.keys()
	keys.sort_custom(func(a: String, b: String) -> bool: return counts[a] > counts[b])
	for key: String in keys.slice(0, 6):
		body.add_child(Kit.note("%d x %s" % [counts[key], catalogue.find(key).get("name", key)]))
	if keys.size() > 6:
		body.add_child(Kit.note("and %d more kinds" % (keys.size() - 6)))
	body.add_child(HSeparator.new())
	var uids := _uids(entries)
	var move := _row()
	for way: Array in [["West", Vector2i.LEFT], ["East", Vector2i.RIGHT], ["North", Vector2i(0, 1)], ["South", Vector2i(0, -1)]]:
		_add_wide(move, Kit.chip(way[0], func() -> void: _move(uids, way[1], 0), "Move them one tile"))
	var turn := _row()
	_add_wide(turn, Kit.chip("Turn each", func() -> void: _each("Turn each", entries, func(e: Dictionary) -> Dictionary:
		return {"rot": posmod(e.rot + 1, 4)} if e.has("rot") else {}), "Each about its own tile"))
	_add_wide(turn, Kit.chip("Turn group", func() -> void: _turn_group(entries), "All about their middle"))
	body.add_child(Kit.chip("Reset nudge, yaw and scale", func() -> void:
		_each("Reset looks", entries, func(e: Dictionary) -> Dictionary:
			return {"nudge": Vector2i.ZERO, "yaw": 0, "scale": 100} if e.kind == "object" else {})))
	var staged := entries.filter(func(e: Dictionary) -> bool: return e.kind != "item")
	if not staged.is_empty():
		_appears(staged)
	_actions(entries)

## The condition the entries are there under: `var >= from` and `var < until`.
func _appears(entries: Array) -> void:
	body.add_child(HSeparator.new())
	var head := Label.new()
	head.text = "Appears when"
	body.add_child(head)
	var shared_var: Variant = _shared(entries, "var")
	var mixed: bool = shared_var == null and entries.any(func(e: Dictionary) -> bool: return e.has("var"))
	var pick := OptionButton.new()
	pick.theme_type_variation = &"Chip"
	pick.focus_mode = Control.FOCUS_NONE
	pick.fit_to_longest_item = false
	pick.add_item("(mixed)" if mixed else ALWAYS)
	pick.set_item_metadata(0, "")
	var vars: PackedStringArray = state.doc.vars() if state.doc.has_method("vars") else PackedStringArray()
	if shared_var != null and not vars.has(shared_var):
		vars.append(shared_var)  # an unknown one still shows, so it can be seen and fixed
	for name: String in vars:
		pick.add_item(name)
		pick.set_item_metadata(pick.item_count - 1, name)
		if name == shared_var:
			pick.select(pick.item_count - 1)
	pick.item_selected.connect(func(i: int) -> void:
		var name: String = pick.get_item_metadata(i)
		if name.is_empty():
			_each("Appears always", entries, func(_e: Dictionary) -> Dictionary:
				return {"var": null, "from": null, "until": null})
		else:
			_each("Appears when " + name, entries, func(e: Dictionary) -> Dictionary:
				return {"var": name} if e.has("from") or e.has("until") else {"var": name, "from": 1}))
	body.add_child(pick)
	if shared_var == null:
		pick.tooltip_text = "Only vars the player's own game is told of: tick \"sync\" on one in the data editor (F6, Vars) to have it here"
		return
	for bound: String in ["from", "until"]:
		body.add_child(Stepper.make(bound.capitalize(), _shared(entries, bound), func(to: Variant) -> void:
			_each("Appears " + bound, entries, func(_e: Dictionary) -> Dictionary: return {bound: to}),
			1, 0, 1000000, true, true))
	body.add_child(Kit.note("there while %s is at least From and below Until" % shared_var))

func _actions(entries: Array) -> void:
	body.add_child(HSeparator.new())
	var uids := _uids(entries)
	var first: Dictionary = entries[0]
	var one_key: bool = entries.all(func(e: Dictionary) -> bool: return e.key == first.key)
	var top := _row()
	if one_key:
		_add_wide(top, Kit.chip("Pick up", func() -> void: state.set_brush(_brush_of(first)), "Make it the brush (I)"))
	_add_wide(top, Kit.chip("Go to", func() -> void: state.fly_to(first.tile, first.level), "Home"))
	var swap := Kit.chip("Swap for the brush", func() -> void: swap_for_brush(uids),
		"Replace what is selected with what is in hand")
	swap.disabled = state.brush.get("type") != "entry"
	body.add_child(swap)
	if one_key:
		body.add_child(Kit.chip("Replace all...", func() -> void:
			Dialogs.for_state(state, self).replace_all(first.key, uids), "Every %s in the maps" % first.key))
	var delete := Kit.chip("Delete", func() -> void:
		if state.edit("Delete %d" % uids.size(), func() -> Dictionary: return state.doc.erase(uids)):
			state.set_selection(PackedInt64Array()), "Del")
	body.add_child(delete)

# --- Edits -----------------------------------------------------------------

## Put the brush's key where these stand. The new entries are selected.
func swap_for_brush(uids: PackedInt64Array) -> void:
	var brush: Dictionary = state.brush
	var made: Array = []
	for uid: int in uids:
		var e: Dictionary = state.doc.entry(uid)
		var next := {"kind": brush.kind, "key": brush.key, "level": e.level, "tile": e.tile}
		for field: String in ["rot", "var", "from", "until"]:
			if e.has(field):
				next[field] = e[field]
		made.append(next)
	var chosen := PackedInt64Array()
	var work := func() -> Dictionary:
		var gone: Dictionary = state.doc.erase(uids)
		if not gone.ok:
			return gone
		var put: Dictionary = state.doc.place(made)
		if not put.ok:
			return put
		for part: Dictionary in put.squares:
			for e: Dictionary in part.added:
				chosen.append(e.uid)
		return _merged([gone, put])
	if state.edit("Swap for %s" % brush.key, work):
		state.set_selection(chosen)
	elif state.doc.entry(uids[0]).is_empty():
		# The old ones were erased before the new failed: take that back.
		state.apply(state.doc.undo())

func _change(uid: int, fields: Dictionary) -> void:
	state.edit("Change " + ", ".join(PackedStringArray(fields.keys())), func() -> Dictionary:
		return state.doc.set_fields(uid, fields))

func _move(uids: PackedInt64Array, by: Vector2i, level_by: int) -> void:
	if by == Vector2i.ZERO and level_by == 0:
		return
	if not state.edit("Move", func() -> Dictionary: return state.doc.move_by(uids, by, level_by)):
		refresh_soon()

## Set on each what `fields_of` says (nothing for `{}`), as one step. One refusal does not stop the others.
func _each(label: String, entries: Array, fields_of: Callable) -> void:
	state.edit(label, func() -> Dictionary:
		var done: Array = []
		var error := ""
		for e: Dictionary in entries:
			var fields: Dictionary = fields_of.call(e)
			if fields.is_empty():
				continue
			var delta: Dictionary = state.doc.set_fields(e.uid, fields)
			if delta.ok:
				done.append(delta)
			else:
				error = delta.error
		if not error.is_empty() and not done.is_empty():
			state.say("Some were left as they were: " + error, true)
		var merged := _merged(done)
		if done.is_empty():
			merged.ok = false
			merged.error = error if not error.is_empty() else "nothing to change"
		return merged)

func _turn_group(entries: Array) -> void:
	var box := Rect2i(entries[0].tile, Vector2i.ZERO)
	for e: Dictionary in entries:
		box = box.expand(e.tile)
	# Doubled, as the document takes it; kept on a corner or a middle so tiles stay tiles.
	var pivot := box.position * 2 + box.size + Vector2i.ONE
	if (pivot.x + pivot.y) % 2 != 0:
		pivot.x += 1
	state.edit("Turn group", func() -> Dictionary: return state.doc.rotate(_uids(entries), 1, pivot))

## Several Deltas as one, in order.
static func _merged(deltas: Array) -> Dictionary:
	var out := {"ok": true, "error": "", "squares": [], "zones": false, "backup": ""}
	for delta: Dictionary in deltas:
		out.squares.append_array(delta.squares)
	return out

static func _brush_of(e: Dictionary) -> Dictionary:
	var brush := {"type": "entry", "kind": e.kind, "key": e.key, "rot": e.get("rot", 0)}
	for field: String in ["nudge", "yaw", "scale", "wander", "var", "from", "until"]:
		if e.has(field):
			brush[field] = e[field]
	return brush

## The value every entry has for `field`, or null if they differ or none has it.
static func _shared(entries: Array, field: String) -> Variant:
	var value: Variant = entries[0].get(field)
	for e: Dictionary in entries:
		var other: Variant = e.get(field)
		if typeof(other) != typeof(value) or other != value:
			return null
	return value

static func _uids(entries: Array) -> PackedInt64Array:
	var out := PackedInt64Array()
	for e: Dictionary in entries:
		out.append(e.uid)
	return out

func _row() -> HBoxContainer:
	var row := HBoxContainer.new()
	row.add_theme_constant_override(&"separation", UiTheme.TIGHT)
	body.add_child(row)
	return row

static func _add_wide(row: HBoxContainer, control: Control) -> void:
	control.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	row.add_child(control)
