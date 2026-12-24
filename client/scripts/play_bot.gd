extends Node
## Plays a stretch of the real game with real mouse clicks, films it and says how it went: `studio godot play-bot <name>` runs
## `client/plays/<name>.txt` and leaves a video, stills and a report in `target/bot/<name>/`. It is for judging the game
## away from the computer, not a check: CI does not run it.
##
## One step a line, `#` starts a comment.
##   title words            ask words              the report's title, and a question for whoever watches
##   cmd ::item pry_bar     arrive 43,143,-1       developer commands that set the scene; listed in the report
##   look yaw,pitch,metres  caption words          the camera, and the line at the top of the film
##   walk 44,139            do Pry Wire shutter    a click on the ground; an option of the nearest thing of that name
##   talk Reeve 1,4         press Hand in          through a conversation, taking those choices; a button by its words, or `shop.trade_button`
##   bag Eat Ration bar     wait 2                 an option of something carried
##   slot bank.grid Copper wire                    a click on something in an open window's slots
##   close bank             the window's cross
##   goal words | condition | seconds              waits for it, and fails if it does not come
##   keep Pry Wire shutter | condition | seconds   does it again whenever idle, as a goal
##   hold W,D 1.5           steer 300,20 1         keys held down for so long; the right button dragged so far, over so long
##   orbit 300,20 1         as `steer`, with the left button: the camera goes round
##   key V                                         a key pressed once
##   speed 4                shot name              film that much faster from here; a still for the report
##   reflex dodge off       (also `eat`, `fight`; `parry on` turns an aimed blow in place of stepping off it)
## A condition: `heard words`, `has 3 Copper wire`, `without Scrap steel`, `felled 1 Tower rat`, `dodged 1`, `parried 1`, `struck 1` (by a heavy blow),
## `near 44,139`, `level 5 Salvaging`, `eaten 1`, `shows words` (a button or label on screen).
##
## By itself it fights back, eats when low and steps off a marked tile, after a human pause (`REACTION`). It clicks only
## what is on screen and not covered, turning the camera first if it must.

const TileSpace := preload("res://scripts/tile_space.gd")
const SIZE := Vector2i(1280, 720)
const FRAME_MS := 80
const REACTION := [0.3, 0.6]
## Below this share of health it eats, and below the second it is a moment worth looking at.
const HUNGRY := 0.45
const CLOSE_CALL := 0.2
## Nothing new for this long, while waiting for something, is being stuck.
const STUCK_MS := 20000
const EMPTY_MS := 45000

var world: Node3D
var conn: Node
var out := ""
var title := ""
var asks: Array[String] = []
var setup: Array[String] = []
var goals: Array[Dictionary] = []  # {name, ok, seconds, why}
var moments: Array[Dictionary] = []  # {at, what, still}
var reflexes := {"fight": true, "eat": true, "dodge": true, "parry": false}
var counts := {"dodged": 0, "parried": 0, "struck": 0, "lucky": 0, "eaten": 0, "deaths": 0, "clicks": 0, "helped": 0, "hurt": 0, "dealt": 0}
var felled := {}  # name -> how many
var xp := {}  # skill -> how much
var reactions: Array[float] = []

var _rng := RandomNumberGenerator.new()
var _began := 0
var _caption := Label.new()
var _cursor := Panel.new()
var _heard: Array[String] = []
var _from := 0  # the first line that counts for `heard`
var _film: Array[String] = []  # lines of ffmpeg's list
var _frames := 0
var _shot_at := 0
var _speed := 1.0
var _fps := 0.0
var _slowest := 0.0
var _busy := false  # a click is under way
var _reacting := false
var _dodging := {}  # {id, tile} while a heavy blow is coming
var _heavy := {}  # who -> the tile they marked under us, until it has landed or missed: the mark can go a moment before
var _fought := -1
var _biter := -1
var _last_blow := 0  # when we last struck at something
var _new_at := 0  # when anything last happened to us
var _waiting := false
var _low := false
var _starting := {}
var _tried := ""  # the thing last worked at, and when each was found empty: a person goes to the next
var _empty := {}

func run(args: PackedStringArray) -> void:
	var file := ""
	for arg in args:
		if arg.begins_with("--play-bot="):
			file = arg.trim_prefix("--play-bot=")
		elif arg.begins_with("--play-out="):
			out = arg.trim_prefix("--play-out=")
	var text := FileAccess.get_file_as_string(file)
	if text.is_empty() or out.is_empty():
		await _end("nothing to play at %s" % file)
		return
	_rng.seed = 7
	get_tree().root.size = SIZE
	world = load("res://scripts/world_view.gd").new()
	world.db_path = ":memory:"
	world.player_name = "Bot"
	add_child(world)
	conn = world.conn
	if not await _until(func() -> bool: return conn.own_id() >= 0 and world.views.has(conn.own_id()), 20.0):
		await _end("could not enter the world: %s" % conn.last_error())
		return
	world.news.heard.connect(_on_news)
	await _until(func() -> bool: return not world.riding and not world.rig.locked and not world.cinema.active \
			and world.rig._move == null, 20.0)
	world.dev_view.visible = false
	world.click_to_walk = true  # `walk` clicks the ground
	_draw_over()
	await _wait(1.0)
	_began = Time.get_ticks_msec()
	_new_at = _began
	var number := 0
	for line in text.split("\n"):
		number += 1
		line = line.strip_edges()
		if line.is_empty() or line.begins_with("#"):
			continue
		print("BOT %.1f %s" % [_now(), line])
		var why: String = await _step(line)
		if why.is_empty():
			continue
		_moment("line %d, `%s`: %s" % [number, line, why])
		await _end("line %d: %s" % [number, why])
		return
	await _end("")

func _step(line: String) -> String:
	var word := line.get_slice(" ", 0)
	var rest := line.substr(word.length()).strip_edges()
	match word:
		"title": title = rest
		"ask": asks.append(rest)
		"cmd":
			setup.append(rest)
			conn.say(rest)
			await _wait(0.4)
		"arrive":
			setup.append("::tele " + rest.replace(",", " "))
			var heard := _heard.size()
			conn.say(setup[-1])
			await _wait(1.5)
			if _heard.slice(heard).any(func(l: String) -> bool: return l.contains("cannot stand")):
				return "cannot stand at %s" % rest
		"look":
			var v := rest.split_floats(",")
			world.rig.distance = v[2]
			world.rig.set_angles(deg_to_rad(v[0]), deg_to_rad(v[1]))
		"caption": _caption.text = rest
		"wait": await _wait(float(rest))
		"speed": _speed = maxf(float(rest), 1.0)
		"shot": _still(rest)
		"reflex": reflexes[rest.get_slice(" ", 0)] = not rest.ends_with("off")
		"walk": return await _walk(_tile(rest))
		"do": return await _do(rest)
		"bag": return await _bag(rest.get_slice(" ", 0), rest.substr(rest.find(" ") + 1))
		"slot": return await _slot(rest.get_slice(" ", 0), rest.substr(rest.find(" ") + 1))
		"close":
			await _click(world.get(rest).close_button.get_global_rect().get_center())
			await _wait(0.5)
		"press": return await _press(rest)
		"hold":
			await _hold(rest.get_slice(" ", 0), float(rest.get_slice(" ", 1)))
		"key": await _hold(rest, 0.06)
		"steer", "orbit":
			var drag := rest.get_slice(" ", 0).split_floats(",")
			var button := MOUSE_BUTTON_RIGHT if word == "steer" else MOUSE_BUTTON_LEFT
			await _drag(button, Vector2(drag[0], drag[1]), float(rest.get_slice(" ", 1)))
		"talk": return await _talk(rest)
		"goal", "keep":
			var parts := rest.split("|")
			if parts.size() != 3:
				return "wants `what | condition | seconds`"
			return await _goal(parts[0].strip_edges(), parts[1].strip_edges(), float(parts[2]), word == "keep")
		_: return "no such step"
	return ""

func _hold(names: String, seconds: float) -> void:
	for down: bool in [true, false]:
		for name in names.split(","):
			_send_key(OS.find_keycode_from_string(name), down)
		if down:
			await _wait(seconds)

func _send_key(code: Key, down: bool) -> void:
	var event := InputEventKey.new()
	event.keycode = code
	event.physical_keycode = code
	event.pressed = down
	Input.parse_input_event(event)

func _drag(button: MouseButton, by: Vector2, seconds: float) -> void:
	var middle := Vector2(SIZE) * Vector2(0.5, 0.4)
	_send_button(button, middle, true)
	var began := Time.get_ticks_msec()
	var done := 0.0
	while done < 1.0:
		await get_tree().process_frame
		var now := clampf((Time.get_ticks_msec() - began) / 1000.0 / seconds, 0.0, 1.0)
		var move := InputEventMouseMotion.new()
		move.position = middle
		move.global_position = middle
		move.relative = by * (now - done)
		get_viewport().push_input(move, true)
		done = now
	_send_button(button, middle, false)

func _send_button(button: MouseButton, at: Vector2, down: bool) -> void:
	var event := InputEventMouseButton.new()
	event.button_index = button
	event.position = at
	event.global_position = at
	event.pressed = down
	get_viewport().push_input(event, true)

# ---- goals ----

func _goal(what: String, condition: String, seconds: float, keep: bool) -> String:
	if not _known(condition):
		return "no such condition: %s" % condition
	var began := Time.get_ticks_msec()
	_starting = {"felled": felled.duplicate(), "counts": counts.duplicate()}
	_waiting = true
	_new_at = began
	var tried := 0
	var why := ""
	while Time.get_ticks_msec() - began < seconds * 1000.0 and not _holds(condition):
		if keep and _idle() and Time.get_ticks_msec() - tried > 1500:
			tried = Time.get_ticks_msec()
			why = await _do(what)
		await get_tree().process_frame
	_waiting = false
	var ok := _holds(condition)
	var took := (Time.get_ticks_msec() - began) / 1000.0
	goals.append({"name": what, "condition": condition, "ok": ok, "seconds": took})
	print("BOT_GOAL %s %s %.1f" % ["reached" if ok else "MISSED", what, took])
	if ok:
		_from = _heard.size()
		return ""
	return "`%s` did not come in %d s%s" % [condition, int(seconds), "" if why.is_empty() else "; last: " + why]

func _known(condition: String) -> bool:
	return condition.get_slice(" ", 0) in ["heard", "has", "without", "felled", "dodged", "parried", "struck", "near", "level", "eaten", "shows"]

func _holds(condition: String) -> bool:
	var word := condition.get_slice(" ", 0)
	var rest := condition.substr(word.length()).strip_edges()
	var number := int(rest.get_slice(" ", 0))
	var name := rest.substr(rest.find(" ") + 1)
	match word:
		"heard": return _heard.slice(_from).any(func(l: String) -> bool: return l.contains(rest))
		"has": return _carried(name) >= number
		"without": return _carried(rest) == 0
		"felled": return felled.get(name, 0) - _starting.felled.get(name, 0) >= number
		"dodged", "parried", "struck", "eaten": return counts[word] - _starting.counts[word] >= number
		"near": return Vector2(_here() - _tile(rest)).length() < 1.6
		"level": return world.slot_panels.skills.level_of(name) >= number
		"shows": return _button(rest) != null or _label(rest)
	return false

func _carried(name: String) -> int:
	var bag: Control = world.slot_panels.inventory
	var total := 0
	for slot: int in bag.items:
		if bag.info(slot).name == name:
			total += bag.items[slot].count
	return total

## Standing about: not walking, working or in a fight.
func _idle() -> bool:
	return not _busy and not _reacting and _dodging.is_empty() and not _fighting() \
			and not world.views[conn.own_id()].working() and conn.entity_motion(conn.own_id()) == 0

func _fighting() -> bool:
	return _alive(_fought) and Time.get_ticks_msec() - _last_blow < 6000

func _alive(id: int) -> bool:
	return id >= 0 and world.views.has(id) and world.views[id].health().x != 0

# ---- hands ----

## `Pry Wire shutter`: choose that option of the nearest thing of that name, the left click if it comes first, else from the right-click menu.
func _do(words: String) -> String:
	for attempt in 4:
		var option := ""
		var found := []
		for cut in range(1, words.get_slice_count(" ")):  # "Talk to Reeve": an option may be more than one word
			option = " ".join(words.split(" ").slice(0, cut))
			var name := words.trim_prefix(option + " ")
			found = _things(name).filter(func(t: Dictionary) -> bool: return option in t.options)
			if not found.is_empty():
				break
		if found.is_empty():
			return "nothing here for `%s`" % words
		var why: String = await _choose(option, found[0])
		if why.is_empty():
			return ""
		if attempt == 3:
			return why
		await _wait(0.5)
	return ""

func _things(name: String) -> Array:
	var all: Array = world.map.targets()
	all.append_array(world.ground.targets())
	for id: int in world.npcs:
		if world.views.has(id):
			var def: Dictionary = world.npcs[id]
			all.append({"kind": "npc", "name": def.name, "options": def.options, "id": id, "bounds": world.views[id].bounds()})
	all = all.filter(func(t: Dictionary) -> bool: return t.name == name)
	var full := all.filter(func(t: Dictionary) -> bool: return Time.get_ticks_msec() - _empty.get(_which(t), -EMPTY_MS) >= EMPTY_MS)
	if not full.is_empty():
		all = full
	var me: Vector3 = world.views[conn.own_id()].position
	all.sort_custom(func(a: Dictionary, b: Dictionary) -> bool:
		return a.bounds.get_center().distance_squared_to(me) < b.bounds.get_center().distance_squared_to(me))
	return all

func _which(thing: Dictionary) -> String:
	return "%s %d %d %d" % [thing.kind, thing.id, thing.get("x", 0), thing.get("y", 0)]

func _choose(option: String, thing: Dictionary) -> String:
	_tried = _which(thing)
	var at: Variant = await _aim(thing)
	if at == null:
		return "%s cannot be seen from here" % thing.name
	var first: Dictionary = world._entries_at(at)[0]
	if first.kind == "option" and _same(first.target, thing) and first.target.options[first.option] == option:
		await _click(at)
		return ""
	await _click(at, MOUSE_BUTTON_RIGHT)
	return await _pick("%s %s" % [option, thing.name])

func _same(a: Dictionary, b: Dictionary) -> bool:
	return a.kind == b.kind and a.id == b.id and a.get("x", 0) == b.get("x", 0) and a.get("y", 0) == b.get("y", 0)

func _pick(words: String) -> String:
	await _wait(0.35)
	if not world.menu.visible:
		return "no menu opened"
	var texts: Array = world.menu.entry_texts()
	for i in texts.size():
		if str(texts[i]).begins_with(words):
			await _click(world.menu.row(i).get_global_rect().get_center())
			return ""
	world.menu.close()
	return "the menu offers %s, not %s" % [texts, words]

## Where on the screen `thing` can be clicked, turning the camera if it is out of sight. Null if nowhere.
func _aim(thing: Dictionary) -> Variant:
	for turn in 5:
		var box: AABB = thing.bounds
		if thing.kind == "npc" and world.views.has(thing.id):
			box = world.views[thing.id].bounds()
		for share: Vector3 in [Vector3(0.5, 0.5, 0.5), Vector3(0.5, 0.85, 0.5), Vector3(0.5, 0.2, 0.5), Vector3(0.15, 0.5, 0.5),
				Vector3(0.85, 0.5, 0.5), Vector3(0.5, 0.5, 0.15), Vector3(0.5, 0.5, 0.85)]:
			var point := box.position + box.size * share
			if world.rig.camera.is_position_behind(point):
				continue
			var at: Vector2 = world.rig.camera.unproject_position(point)
			if _open(at) and world.targets_at(at).any(func(t: Dictionary) -> bool: return _same(t, thing)):
				return at
		# Look the way it lies.
		var away: Vector3 = box.get_center() - world.views[conn.own_id()].position
		var wanted := atan2(-away.x, -away.z) + turn * 0.7
		await _turn(wanted)
	return null

func _turn(yaw: float) -> void:
	var from: float = world.rig.yaw
	var by := wrapf(yaw - from, -PI, PI)
	for i in 12:
		world.rig.set_angles(from + by * (i + 1) / 12.0, world.rig.pitch)
		await get_tree().process_frame

func _open(at: Vector2) -> bool:
	return Rect2(Vector2(8, 8), Vector2(SIZE) - Vector2(16, 16)).has_point(at) and world.pointer_in_world(at)

## Walk there by clicking the ground, a stretch at a time; where no click will do, the way a minimap click goes.
func _walk(to: Vector2i) -> String:
	var began := Time.get_ticks_msec()
	while Vector2(_here() - to).length() > 0.5:
		if Time.get_ticks_msec() - began > 60000:
			return "did not get to %s, stands at %s" % [to, _here()]
		if not await _step_to(to):
			counts.helped += 1
			conn.walk_to(to.x, to.y, true)
		var from := _here()
		await _wait(0.5)
		await _until(func() -> bool: return conn.entity_motion(conn.own_id()) == 0 or _here() == to, 25.0)
		if _here() == from and Time.get_ticks_msec() - began > 8000:
			return "" if Vector2(from - to).length() < 1.6 else "cannot get from %s to %s" % [from, to]
	return ""

## One click on that tile, if it can be clicked. Whether it was.
func _step_to(tile: Vector2i) -> bool:
	var point: Vector3 = TileSpace.to_world(Vector2(tile))
	if world.rig.camera.is_position_behind(point):
		return false
	var at: Vector2 = world.rig.camera.unproject_position(point)
	if not _open(at) or world.tile_at_screen(at) != tile:
		return false
	if world._entries_at(at)[0].kind == "walk":
		await _click(at)
		return true
	await _click(at, MOUSE_BUTTON_RIGHT)
	return (await _pick("Walk here")).is_empty()

func _bag(option: String, name: String) -> String:
	var bag: Control = world.slot_panels.inventory
	for slot: int in bag.items:
		if bag.info(slot).name == name:
			if not bag.is_visible_in_tree():
				return "the inventory is not open"
			await _click(bag.slot_rect(slot).get_center(), MOUSE_BUTTON_RIGHT)
			return await _pick(option)
	return "no %s in the pack" % name

## A click on `name` in a window's slots, named as `world_view.gd` and the window name them: `shop.shelf`, `bank.carried`.
func _slot(where: String, name: String) -> String:
	var window: Control = world.get(where.get_slice(".", 0))
	var slots: Control = window.get(where.get_slice(".", 1)) if window != null else null
	if slots == null or not slots.is_visible_in_tree():
		return "%s is not open" % where
	for slot: int in slots.items:
		if slots.info(slot).name == name:
			await _click(slots.slot_rect(slot).get_center())
			return ""
	return "no %s in %s" % [name, where]

func _press(words: String) -> String:
	var button := _button(words)
	if button == null:
		return "no button says %s" % words
	if button.disabled:
		return "%s is greyed out" % words
	var above := button.get_parent()
	while above != null and not above is ScrollContainer:
		above = above.get_parent()
	if above != null:
		(above as ScrollContainer).ensure_control_visible(button)
		await get_tree().process_frame
	await _click(button.get_global_rect().get_center())
	return ""

func _button(words: String) -> BaseButton:
	var window: Variant = world.get(words.get_slice(".", 0)) if words.contains(".") else null
	if window is Control:  # `shop.trade_button`, where two say the same
		return window.get(words.get_slice(".", 1))
	for node: Node in world.find_children("*", "BaseButton", true, false):
		var button: BaseButton = node
		if not button.is_visible_in_tree():
			continue
		var said: Array = [button.get(&"text"), button.tooltip_text.get_slice("\n", 0)]
		said.append_array(button.find_children("*", "Label", true, false).map(func(l: Label) -> String: return l.text))
		if said.any(func(s: Variant) -> bool: return s is String and s == words):
			return button
	return null

func _label(words: String) -> bool:
	return world.find_children("*", "Label", true, false).any(func(l: Label) -> bool:
		return l.is_visible_in_tree() and l.text.contains(words))

## `Reeve 1,4`: talk to them, read on, and take the first choice, then the fourth.
func _talk(rest: String) -> String:
	var last := rest.get_slice(" ", rest.get_slice_count(" ") - 1)
	var picks: PackedInt32Array = []
	var name := rest
	if last.is_valid_int() or last.contains(","):
		name = rest.trim_suffix(last).strip_edges()
		for part in last.split(","):
			picks.append(int(part))
	var why: String = await _do("Talk to " + name)
	if not why.is_empty():
		return why
	var panel: Control = world.dialogue
	if not await _until(func() -> bool: return panel.visible, 15.0):
		return "%s said nothing" % name
	var began := Time.get_ticks_msec()
	while panel.visible and Time.get_ticks_msec() - began < 90000:
		var choices: PackedStringArray = panel.choices()
		if choices.is_empty():
			# As long as it takes to read.
			await _wait(clampf(panel.line().length() * 0.03, 0.8, 3.0))
			if panel.visible and panel.choices().is_empty():
				await _click(panel.get_global_rect().get_center())
		elif picks.is_empty():
			world.dialogue.dismiss()
		else:
			await _wait(1.0)
			var pick := picks[0]
			picks.remove_at(0)
			if pick < 1 or pick > choices.size():
				return "there is no choice %d in %s" % [pick, choices]
			await _click(panel.choice_button(pick - 1).get_global_rect().get_center())
		await _wait(0.35)
	return "" if picks.is_empty() else "the talk ended before choice %d" % picks[0]

func _click(at: Vector2, button := MOUSE_BUTTON_LEFT) -> void:
	_busy = true
	counts.clicks += 1
	_cursor.visible = true
	var from: Vector2 = _cursor.position + _cursor.size / 2.0
	for i in 5:
		_cursor.position = from.lerp(at, (i + 1) / 5.0) - _cursor.size / 2.0
		await get_tree().process_frame
	var motion := InputEventMouseMotion.new()
	motion.position = at
	motion.global_position = at
	world.get_viewport().push_input(motion, true)
	await get_tree().process_frame
	for pressed: bool in [true, false]:
		var event := InputEventMouseButton.new()
		event.button_index = button
		event.pressed = pressed
		event.position = at
		event.global_position = at
		world.get_viewport().push_input(event, true)
		(_cursor.get_theme_stylebox("panel") as StyleBoxFlat).bg_color.a = 1.0 if pressed else 0.6
		await get_tree().process_frame
	_busy = false

# ---- reflexes ----

func _process(delta: float) -> void:
	if _began == 0:
		return
	_fps += 1.0
	_slowest = maxf(_slowest, delta)
	_film_frame()
	_watch_marks()
	if not world.views.has(conn.own_id()):
		return
	var health: Vector2i = world._health
	var share := float(health.x) / maxf(health.y, 1.0)
	if share < CLOSE_CALL and health.y > 0 and not _low:
		_moment("health down to %d of %d" % [health.x, health.y])
	_low = share < CLOSE_CALL or _low and share < 0.5
	if _waiting and Time.get_ticks_msec() - _new_at > STUCK_MS:
		_new_at = Time.get_ticks_msec()
		_moment("nothing happened for %d s" % (STUCK_MS / 1000))
	if _busy or _reacting or world.menu.visible or world.dialogue.visible:
		return
	if reflexes.eat and health.y > 0 and share < HUNGRY and _food() >= 0:
		_react(_eat)
	elif reflexes.fight and _dodging.is_empty() and _alive(_biter) and not _fighting():
		_react(_fight_back)

func _react(what: Callable) -> void:
	_reacting = true
	await _wait(_rng.randf_range(REACTION[0], REACTION[1]))
	if not _busy:
		await what.call()
	await _wait(0.6)
	_reacting = false

func _food() -> int:
	var bag: Control = world.slot_panels.inventory
	for slot: int in bag.items:
		if "Eat" in bag.info(slot).actions:
			return slot
	return -1

func _eat() -> void:
	var slot := _food()
	if slot >= 0:
		var before := _carried(world.slot_panels.inventory.info(slot).name)
		var name: String = world.slot_panels.inventory.info(slot).name
		await _click(world.slot_panels.inventory.slot_rect(slot).get_center())
		if await _until(func() -> bool: return _carried(name) < before, 2.0):
			counts.eaten += 1

func _fight_back() -> void:
	if _alive(_biter):
		var id := _biter
		var found := _things(world.npcs[id].name).filter(func(t: Dictionary) -> bool: return t.kind == "npc" and t.id == id)
		if not found.is_empty() and (await _choose("Attack", found[0])).is_empty():
			_fought = id
			_last_blow = Time.get_ticks_msec()

func _watch_marks() -> void:
	if not _dodging.is_empty() and (not world.views.has(_dodging.id) or not world.views[_dodging.id].winding_up()):
		_dodging = {}

## An aimed blow is coming: turn it as its tile flashes, not to the frame.
func _parry(foe: int) -> void:
	var early := _rng.randf_range(0.12, 0.38)
	if await _until(func() -> bool: return not world.views.has(foe) or world.views[foe].lands_in() < early, 4.0):
		await _hold("C", 0.06)

## A heavy blow is coming at our tile: step off it, after a human pause.
func _dodge(from: Vector2i, reach := 0) -> void:
	var pause := _rng.randf_range(REACTION[0], REACTION[1])
	await _wait(pause)
	await _until(func() -> bool: return not _busy, 1.0)
	for step: Vector2i in [Vector2i(0, -1), Vector2i(0, 1), Vector2i(1, 0), Vector2i(-1, 0), Vector2i(1, 1), Vector2i(-1, -1),
			Vector2i(1, -1), Vector2i(-1, 1)]:
		var to := from + step * (reach + 1)
		if world.npcs.keys().any(func(id: int) -> bool: return world.views.has(id) and TileSpace.to_tile(world.views[id].position) == to):
			continue
		if await _step_to(to):
			reactions.append(pause)
			return
	_moment("a heavy blow, and no tile to step to that can be clicked")

func _on_news(event: Dictionary) -> void:
	var own: int = conn.own_id()
	match event.type:
		"message":
			_heard.append(event.text)
			if event.text.contains("nothing left"):
				_empty[_tried] = Time.get_ticks_msec()
			_new_at = Time.get_ticks_msec()
		"xp_gained":
			xp[event.name] = xp.get(event.name, 0) + event.amount
			_new_at = Time.get_ticks_msec()
		"moved", "inventory":
			if event.get("id", own) == own:
				_new_at = Time.get_ticks_msec()
		"health":
			if event.id == own and event.current == 0:
				counts.deaths += 1
				_moment("knocked out")
			elif event.id != own and event.current == 0 and event.id == _fought:
				var name: String = world.npcs[event.id].name if world.npcs.has(event.id) else "?"
				felled[name] = felled.get(name, 0) + 1
		"wind_up":
			print("BOT_MARK %.1f by %d at %d,%d, we stand at %s" % [_now(), event.id, event.x, event.y, _here()])
			if event.seconds > 0.0 and Vector2i(event.x, event.y) == _here():
				_dodging = {"id": event.id, "tile": _here()}
				_heavy[event.id] = _here()
				if reflexes.parry and event.reach == 0:
					_parry(event.id)
				elif reflexes.dodge:
					_dodge(_here(), event.reach)
		"hit":
			_new_at = Time.get_ticks_msec()
			if event.target == own:
				counts.hurt += event.damage
				if _heavy.has(event.attacker):
					print("BOT_HEAVY %.1f by %d: %d" % [_now(), event.attacker, event.damage])
					if event.damage > 0:
						counts.struck += 1
					elif event.kind == "parried":
						counts.parried += 1
					elif _here() != _heavy[event.attacker]:
						counts.dodged += 1
						_last_blow = 0  # back to it at once
					else:
						counts.lucky += 1
					_heavy.erase(event.attacker)
				if world.npcs.has(event.attacker):
					_biter = event.attacker
			elif event.attacker == own:
				counts.dealt += event.damage
				_fought = event.target
				_last_blow = _new_at

# ---- the film and the report ----

func _draw_over() -> void:
	var layer := CanvasLayer.new()
	layer.layer = 100
	add_child(layer)
	_caption.position = Vector2(20, 14)
	_caption.add_theme_font_size_override("font_size", 26)
	_caption.add_theme_color_override("font_outline_color", Color.BLACK)
	_caption.add_theme_constant_override("outline_size", 10)
	layer.add_child(_caption)
	var round := StyleBoxFlat.new()
	round.bg_color = Color(1.0, 0.9, 0.1, 0.6)
	round.set_corner_radius_all(9)
	_cursor.add_theme_stylebox_override("panel", round)
	_cursor.size = Vector2(18, 18)
	_cursor.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_cursor.visible = false
	layer.add_child(_cursor)

## A picture of our own window's contents, never of the desktop.
func _film_frame() -> void:
	var now := Time.get_ticks_msec()
	if now - _shot_at < FRAME_MS * _speed:
		return
	if _frames > 0:
		_film.append("duration %.3f" % ((now - _shot_at) / 1000.0 / _speed))
	_shot_at = now
	_film.append("file 'frames/f%05d.jpg'" % _frames)
	var picture := get_viewport().get_texture().get_image()
	var path := "%s/frames/f%05d.jpg" % [out, _frames]
	WorkerThreadPool.add_task(func() -> void: picture.save_jpg(path, 0.88))
	_frames += 1

func _still(name: String) -> String:
	var file := "%02d_%s.jpg" % [moments.size() + goals.size(), name.validate_filename().replace(" ", "_")]
	get_viewport().get_texture().get_image().save_jpg("%s/stills/%s" % [out, file], 0.9)
	return file

func _moment(what: String) -> void:
	print("BOT_MOMENT %.1f %s" % [_now(), what])
	moments.append({"at": _now(), "what": what, "still": _still("moment")})

func _end(why: String) -> void:
	if not why.is_empty() and goals.is_empty() and world == null:
		print("BOT_FAIL:%s" % why)
		get_tree().quit(1)
		return
	var seconds := maxf(_now(), 1.0)
	var lines := PackedStringArray(["# %s" % title, "",
		"**%s** %d of %d goals reached in %d s." % ["Finished." if why.is_empty() else "Stopped at " + why + ".",
			goals.filter(func(g: Dictionary) -> bool: return g.ok).size(), goals.size(), int(seconds)], "",
		"| Goal | Reached | Seconds |", "|---|---|---|"])
	for goal in goals:
		lines.append("| %s (%s) | %s | %.0f |" % [goal.name, goal.condition, "yes" if goal.ok else "**no**", goal.seconds])
	lines.append_array(["", "| Number | Value |", "|---|---|",
		"| Damage taken, dealt | %d, %d |" % [counts.hurt, counts.dealt], "| Knocked out | %d |" % counts.deaths,
		"| Heavy blows dodged, parried, taken, missed anyway | %d, %d, %d, %d |" % [counts.dodged, counts.parried, counts.struck, counts.lucky], "| Meals | %d |" % counts.eaten,
		"| Felled | %s |" % ", ".join(felled.keys().map(func(n: String) -> String: return "%d %s" % [felled[n], n]))])
	for skill: String in xp:
		lines.append("| %s XP, and a minute | %d, %d |" % [skill, xp[skill], int(xp[skill] * 60.0 / seconds)])
	lines.append_array(["| Clicks, moves without one | %d, %d |" % [counts.clicks, counts.helped],
		"| Frames a second, slowest (filming too) | %d, %d ms |" % [int(_fps / seconds), int(_slowest * 1000.0)], ""])
	if not reactions.is_empty():
		lines.append("It stepped aside %.2f to %.2f s after the mark showed." % [reactions.min(), reactions.max()])
		lines.append("")
	lines.append("## Moments worth a look")
	for moment in moments:
		lines.append("- %d s: %s (`stills/%s`)" % [int(moment.at), moment.what, moment.still])
	if moments.is_empty():
		lines.append("None.")
	if not asks.is_empty():
		lines.append_array(["", "## Questions"])
		for i in asks.size():
			lines.append("%d. %s" % [i + 1, asks[i]])
	lines.append_array(["", "## Set up with developer commands", "`%s`" % "`, `".join(setup), "", "## What the game said"])
	var times := 0
	for i in _heard.size():
		times += 1
		if i + 1 == _heard.size() or _heard[i + 1] != _heard[i]:
			lines.append("- %s%s" % [_heard[i], " (x%d)" % times if times > 1 else ""])
			times = 0
	_write("report.md", "\n".join(lines) + "\n")
	_write("film.txt", "\n".join(_film) + "\n")
	_began = 0
	await _wait(1.0)  # the last frames are still being written
	conn.shutdown()
	print("BOT_FAIL:%s" % why if not why.is_empty() else "BOT_OK goals=%d seconds=%d" % [goals.size(), int(seconds)])
	get_tree().quit(0 if why.is_empty() else 1)

func _write(name: String, text: String) -> void:
	var file := FileAccess.open("%s/%s" % [out, name], FileAccess.WRITE)
	file.store_string(text)
	file.close()

# ---- small things ----

func _now() -> float:
	return (Time.get_ticks_msec() - _began) / 1000.0 if _began > 0 else 0.0

func _here() -> Vector2i:
	var at: Vector2 = conn.entity_position(conn.own_id())
	return Vector2i(roundi(at.x), roundi(at.y))

func _tile(text: String) -> Vector2i:
	return Vector2i(int(text.get_slice(",", 0)), int(text.get_slice(",", 1)))

func _wait(seconds: float) -> void:
	await get_tree().create_timer(seconds).timeout

func _until(condition: Callable, seconds: float) -> bool:
	var end := Time.get_ticks_msec() + int(seconds * 1000.0)
	while Time.get_ticks_msec() < end:
		if condition.call():
			return true
		await get_tree().process_frame
	return false
