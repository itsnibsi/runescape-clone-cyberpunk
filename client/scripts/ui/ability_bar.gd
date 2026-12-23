extends Control
## The ability bar: twelve slots, keys 1 to 0, - and =, with health, adrenaline and implant charge in a strip along the top. Slots fill by dragging from the
## ability book or from one another; which ability is where is saved with the interface layout.

const UiTheme := preload("res://scripts/ui/ui_theme.gd")
const AbilityIcon := preload("res://scripts/ui/ability_icon.gd")
const AbilityState := preload("res://scripts/ui/ability_state.gd")
const WindowIcons := preload("res://scripts/ui/window_icons.gd")
const Keybinds := preload("res://scripts/ui/keybinds.gd")

const SLOTS := 12
const MAX_CELL := 48.0
## Height of the strip of vitals above the slots.
const VITALS := 16.0
## The space round everything, inside the window's own padding: the same above the bars, below the slots and at both
## sides, measured to what is drawn (a slot's cell reaches 2 px beyond its box).
const INSET := 4.0
const BOX_MARGIN := 2.0
## The column at the right-hand end that holds the padlock.
const LOCK_COLUMN := 20.0
## Health at or under this share is drawn brighter, so it is noticed without flashing.
const HURT := 0.3
## How long a slot stays lit after a press.
const FLASH := 0.15

## A right click on a filled slot.
signal menu_requested(slot: int, at: Vector2)
## Which ability is where has been changed by the player's hand.
signal arranged(keys: Array)
## The padlock at the end of the vitals strip was clicked.
signal lock_pressed

var state: AbilityState
var slots: Array = []  # ability key or "" for each slot
## The keys of the abilities set to be used automatically, which show an A.
var auto: Array = []

var _cells: Array = []
var _flash := {}  # slot -> seconds left
var _hover := -1
var _busy := false  # something was moving on the last frame
var _health := Vector2i(100, 100)
var _fitted := false  # an implant is fitted, so its charge shows
var _locked := false  # the interface is locked: the padlock shows shut
var _lock_hot := false
var _top := INSET  # where the vitals strip starts

func _init(shared: AbilityState) -> void:
	state = shared
	theme = UiTheme.theme()
	mouse_filter = Control.MOUSE_FILTER_PASS
	slots.resize(SLOTS)
	slots.fill("")
	for i in SLOTS:
		var cell := Control.new()
		cell.mouse_filter = Control.MOUSE_FILTER_PASS
		cell.draw.connect(_draw_cell.bind(i, cell))
		cell.gui_input.connect(_on_cell_input.bind(i, cell))
		cell.mouse_entered.connect(func() -> void:
			_hover = i
			cell.queue_redraw())
		cell.mouse_exited.connect(func() -> void:
			_hover = -1
			cell.queue_redraw())
		cell.set_drag_forwarding(_drag_from.bind(i), _can_drop, _drop.bind(i))
		add_child(cell)
		_cells.append(cell)
	state.changed.connect(refresh)
	resized.connect(_arrange)

## The saved slots, or where nothing was saved every ability in book order, but for those an implant gives.
func set_slots(keys: Array) -> void:
	var fresh := []
	for i in SLOTS:
		var key: Variant = keys[i] if i < keys.size() else ""
		if keys.is_empty() and i < state.list.size() and not AbilityState.of_implant(state.list[i]):
			key = state.list[i].key
		fresh.append(key if key is String and not state.by_key(key).is_empty() else "")
	slots = fresh
	refresh()

func set_auto(keys: Array) -> void:
	auto = keys.duplicate()
	refresh()

## The content ids to send as automatic: what is marked and on the bar, in the bar's order.
func auto_ids() -> PackedInt64Array:
	var ids := PackedInt64Array()
	for key: String in slots:
		if auto.has(key):
			ids.append(state.by_key(key).id)
	return ids

## Put `key` in `slot`. It is on the bar once: whatever was there takes its old place.
func place(key: String, slot: int) -> void:
	if _locked:
		return
	var from := slots.find(key)
	if from == slot:
		return
	if from >= 0:
		slots[from] = slots[slot]
	slots[slot] = key
	refresh()
	arranged.emit(slots.duplicate())

func remove(slot: int) -> void:
	if _locked:
		return
	slots[slot] = ""
	refresh()
	arranged.emit(slots.duplicate())

## Put `key` in the first empty slot, if it is not on the bar and there is one.
func add(key: String) -> void:
	var free := slots.find("")
	if free >= 0 and not slots.has(key):
		place(key, free)

func press_slot(slot: int) -> void:
	var def := state.by_key(slots[slot])
	if def.is_empty():
		return
	_flash[slot] = FLASH
	state.press(def.id)
	refresh()

## Whether the interface is locked: the padlock shows shut and abilities stay where they are.
func is_locked() -> bool:
	return _locked

## Lock or unlock, as the padlock shows it.
func set_locked(on: bool) -> void:
	if on != _locked:
		_locked = on
		queue_redraw()

## The padlock: a square in its own column at the very end of the bar, centred up and down, in this control's own space.
func lock_rect() -> Rect2:
	return Rect2(size.x - LOCK_COLUMN, floorf((size.y - LOCK_COLUMN) / 2.0), LOCK_COLUMN, LOCK_COLUMN)

## The padlock on screen.
func lock_global_rect() -> Rect2:
	return Rect2(get_global_rect().position + lock_rect().position, lock_rect().size)

## What a click on the padlock at a screen point does, as `[text, colour]` parts for the pointer's tip, or none.
func tip_at(point: Vector2) -> Array:
	if not visible or not lock_global_rect().has_point(point):
		return []
	return [["Unlock " if _locked else "Lock ", UiTheme.TEXT], ["interface and bar (Ctrl+L)", UiTheme.LABEL]]

## Health, as the server last said it.
func set_health(current: int, maximum: int) -> void:
	if Vector2i(current, maximum) != _health:
		_health = Vector2i(current, maximum)
		queue_redraw()

## Whether an implant is fitted; the charge bar shows only then.
func set_fitted(fitted: bool) -> void:
	if fitted != _fitted:
		_fitted = fitted
		queue_redraw()

## The vitals strip: `[name, rect, text, tooltip, share, color]` for each bar, health then adrenaline then charge.
func vitals() -> Array:
	var health_share := clampf(float(_health.x) / float(maxi(_health.y, 1)), 0.0, 1.0)
	var bars := [
		["health", str(_health.x), "Health %d / %d" % [_health.x, _health.y], health_share,
			UiTheme.LIFE.lightened(0.25) if health_share < HURT else UiTheme.LIFE],
		["adrenaline", "%d%%" % state.adrenaline, "Adrenaline %d%%" % state.adrenaline, state.adrenaline / 100.0,
			UiTheme.ADRENALINE],
	]
	if _fitted:
		bars.append(["charge", "%d%%" % state.charge, "Implant charge %d%%" % state.charge, state.charge / 100.0,
			UiTheme.CHARGE])
	# Equal widths, spanning the slots; with one row of slots two bars take six each and three take four each, so their
	# edges fall on the slots' edges.
	var first: Control = _cells[0]
	var last: Control = _cells[SLOTS - 1]
	var left := first.position.x + BOX_MARGIN
	var width := last.position.x + last.size.x - first.position.x - BOX_MARGIN * 2.0
	if first.position.y != last.position.y:
		left = INSET
		width = size.x - LOCK_COLUMN - UiTheme.TIGHT - INSET * 2.0
	var step := (width + UiTheme.TIGHT) / bars.size()
	var shown := []
	for i in bars.size():
		var bar: Array = bars[i]
		shown.append([bar[0], Rect2(left + step * i, _top, step - UiTheme.TIGHT, VITALS), bar[1], bar[2], bar[3], bar[4]])
	return shown

## What the vitals read, as "health adrenaline charge", for tests.
func vitals_text() -> String:
	return " ".join(vitals().map(func(bar: Array) -> String: return bar[2]))

func _gui_input(event: InputEvent) -> void:
	if event is InputEventMouseMotion:
		var over := lock_rect().has_point(event.position)
		if over != _lock_hot:
			_lock_hot = over
			queue_redraw()
	elif event is InputEventMouseButton and event.button_index == MOUSE_BUTTON_LEFT and lock_rect().has_point(event.position):
		accept_event()
		if event.pressed:
			lock_pressed.emit()

func _get_tooltip(at_position: Vector2) -> String:
	for bar: Array in vitals():
		if bar[1].has_point(at_position):
			return bar[3]
	return ""

func cell_rect(slot: int) -> Rect2:
	return _cells[slot].get_global_rect()

func refresh() -> void:
	for i in SLOTS:
		var def := state.by_key(slots[i])
		_cells[i].tooltip_text = "" if def.is_empty() else tooltip_of(state, def)
		_cells[i].queue_redraw()
	queue_redraw()

## An ability in words, for the bar and the book.
static func tooltip_of(shared: AbilityState, def: Dictionary) -> String:
	var kind: String = def.kind
	if def.cost > 0:
		kind += ", %d%% adrenaline" % def.cost
	if AbilityState.of_implant(def):
		kind += ", %d%% charge" % def.charge
	if def.cooldown > 0.0:
		kind += ", ready again after %s s" % String.num(def.cooldown, 1)
	var lines := [def.name, kind, def.description]
	if shared.locked(def):
		lines.append("Needs %s %d." % [def.skill, def.level])
	elif AbilityState.of_implant(def) and not def.id in shared.given:
		lines.append("Needs an implant fitted.")
	return "\n".join(lines)

## As many columns as make the slots largest.
func _arrange() -> void:
	var room := Vector2(size.x - (INSET - BOX_MARGIN) * 2.0 - LOCK_COLUMN - UiTheme.TIGHT,
		size.y - INSET * 2.0 - VITALS - UiTheme.TIGHT + BOX_MARGIN * 2.0).max(Vector2.ONE)
	var best := 0.0
	var across := SLOTS
	for columns: int in [12, 6, 4, 3, 2]:
		var side := minf(minf(room.x / columns, room.y / ceilf(float(SLOTS) / columns)), MAX_CELL)
		if side > best:
			best = side
			across = columns
	best = floorf(best)
	var rows := ceili(float(SLOTS) / across)
	var left := INSET - BOX_MARGIN + floorf((room.x - best * across) / 2.0)
	# Room to spare up and down is shared, so the gap above the bars matches the gap below the slots.
	_top = INSET + floorf(maxf(room.y - best * rows, 0.0) / 2.0)
	for i in SLOTS:
		@warning_ignore("integer_division")
		var at := Vector2(left + (i % across) * best, _top + VITALS + UiTheme.TIGHT - BOX_MARGIN + (i / across) * best)
		_cells[i].position = at
		_cells[i].size = Vector2(best, best)
	refresh()

func _process(delta: float) -> void:
	var moving := not _flash.is_empty()
	for slot: int in _flash.keys():
		_flash[slot] -= delta
		if _flash[slot] <= 0.0:
			_flash.erase(slot)
	for i in SLOTS:
		var def := state.by_key(slots[i])
		if not def.is_empty() and state.wait(def.id).x > 0.0:
			moving = true
	# One more frame after the last wait ends, to wipe its shade.
	if moving or _busy:
		for cell: Control in _cells:
			cell.queue_redraw()
	_busy = moving

func _draw() -> void:
	var font := get_theme_default_font()
	var pad := lock_rect()
	if _locked or _lock_hot:
		draw_rect(pad, UiTheme.ink("ability_lock", "plain" if _locked else "hover"))
	WindowIcons.draw(self, "lock" if _locked else "unlock", pad.position + (pad.size - Vector2(12.0, 12.0)) / 2.0, 12.0,
		UiTheme.TEXT if _locked or _lock_hot else Color(UiTheme.DIM, 0.8))
	for bar: Array in vitals():
		var track: Rect2 = bar[1]
		draw_rect(track, UiTheme.ink("meter"))
		draw_rect(Rect2(track.position, Vector2(track.size.x * bar[4], track.size.y)), Color(bar[5], 0.9))
		draw_rect(track, UiTheme.ink("ability_edge"), false, 1.0)
		if bar[0] == "adrenaline":  # where a threshold ability becomes possible
			draw_rect(Rect2(track.position.x + track.size.x / 2.0, track.position.y, 1.0, VITALS), UiTheme.ink("vital_mark"))
		var extent := font.get_string_size(bar[2], HORIZONTAL_ALIGNMENT_LEFT, -1, UiTheme.FONT_SMALL)
		var at := Vector2(track.get_center().x - extent.x / 2.0, track.get_center().y - extent.y / 2.0 + font.get_ascent(UiTheme.FONT_SMALL))
		draw_string_outline(font, at, bar[2], HORIZONTAL_ALIGNMENT_LEFT, -1, UiTheme.FONT_SMALL, 3, Color.BLACK)
		draw_string(font, at, bar[2], HORIZONTAL_ALIGNMENT_LEFT, -1, UiTheme.FONT_SMALL, UiTheme.TEXT)

func _draw_cell(slot: int, cell: Control) -> void:
	var box := Rect2(Vector2.ZERO, cell.size).grow(-2.0)
	var font := get_theme_default_font()
	cell.draw_rect(box, UiTheme.ink("ability_cell"))
	var def := state.by_key(slots[slot])
	var edge := UiTheme.ink("ability_edge")
	if not def.is_empty():
		var tint := UiTheme.TEXT if state.affordable(def) else Color(UiTheme.DIM, 0.35)
		AbilityIcon.plate(cell, def, box, 1.0 if state.affordable(def) else 0.4)
		AbilityIcon.draw(cell, def.key, box.position + box.size * 0.14, box.size.x * 0.72, tint)
		var wait := state.wait(def.id)
		if wait.x > 0.0:
			var high := box.size.y * clampf(wait.x / maxf(wait.y, 0.01), 0.0, 1.0)
			cell.draw_rect(Rect2(box.position.x, box.end.y - high, box.size.x, high), UiTheme.ink("ability_wait"))
		if state.locked(def):
			cell.draw_string(font, Vector2(box.position.x, box.end.y - 3.0), str(def.level),
				HORIZONTAL_ALIGNMENT_RIGHT, box.size.x - 3.0, UiTheme.FONT_SMALL, UiTheme.DIM)
		elif wait.x > 2.0:
			cell.draw_string(font, Vector2(box.position.x, box.get_center().y + 5.0), str(ceili(wait.x)),
				HORIZONTAL_ALIGNMENT_CENTER, box.size.x, UiTheme.FONT, UiTheme.TEXT)
		if AbilityState.of_implant(def):
			edge = Color(UiTheme.CHARGE, 0.8)
		if auto.has(def.key):
			cell.draw_string_outline(font, Vector2(box.position.x, box.position.y + 11.0), "A", HORIZONTAL_ALIGNMENT_RIGHT,
				box.size.x - 3.0, 11, 3, Color.BLACK)
			cell.draw_string(font, Vector2(box.position.x, box.position.y + 11.0), "A", HORIZONTAL_ALIGNMENT_RIGHT,
				box.size.x - 3.0, 11, UiTheme.AMBER)
		if state.queued == def.id:
			edge = UiTheme.AMBER
	if _flash.has(slot):
		cell.draw_rect(box, UiTheme.ink("ability_flash"))
	if _hover == slot and not def.is_empty():
		edge = UiTheme.AMBER
	cell.draw_rect(box, edge, false, 1.0)
	# Armed: only the corners, since it is not next yet.
	if not def.is_empty() and state.armed == def.id:
		for x: float in [box.position.x, box.end.x - 7.0]:
			for y: float in [box.position.y, box.end.y - 2.0]:
				cell.draw_rect(Rect2(x, y, 7.0, 2.0), UiTheme.AMBER)
		for x: float in [box.position.x, box.end.x - 2.0]:
			for y: float in [box.position.y, box.end.y - 7.0]:
				cell.draw_rect(Rect2(x, y, 2.0, 7.0), UiTheme.AMBER)
	cell.draw_string(font, box.position + Vector2(3.0, 11.0), Keybinds.current.slot_label(slot), HORIZONTAL_ALIGNMENT_LEFT, -1, 10,
		UiTheme.DIM)

## A click uses it when the button comes up where it went down, so that a drag does not.
func _on_cell_input(event: InputEvent, slot: int, cell: Control) -> void:
	if not event is InputEventMouseButton:
		return
	if event.button_index == MOUSE_BUTTON_LEFT:
		cell.accept_event()
		if event.pressed:
			_flash[slot] = FLASH
			cell.queue_redraw()
		elif Rect2(Vector2.ZERO, cell.size).has_point(event.position) and not get_viewport().gui_is_dragging():
			press_slot(slot)
	elif event.button_index == MOUSE_BUTTON_RIGHT and event.pressed and slots[slot] != "":
		cell.accept_event()
		menu_requested.emit(slot, event.global_position)

func _drag_from(_at: Vector2, slot: int) -> Variant:
	if slots[slot] == "" or _locked:
		return null
	_cells[slot].set_drag_preview(preview_of(slots[slot]))
	return {"ability": slots[slot]}

func _can_drop(_at: Vector2, data: Variant) -> bool:
	return not _locked and data is Dictionary and data.has("ability")

func _drop(_at: Vector2, data: Variant, slot: int) -> void:
	place(data.ability, slot)

static func preview_of(key: String) -> Control:
	var preview := Control.new()
	preview.draw.connect(func() -> void:
		AbilityIcon.draw(preview, key, Vector2(-16.0, -16.0), 32.0, UiTheme.AMBER))
	return preview
