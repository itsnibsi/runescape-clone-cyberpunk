extends Node
## Headless check of the window layout and the window manager, run with `-- --quit-after-ui-smoke`. No server.
## Prints `UI_OK` or `UI_FAIL:<reason>`.

const SCREEN := Vector2(1280, 720)

func run(_args: PackedStringArray) -> void:
	# Compared this way so that a script error inside a check (which returns null) cannot pass.
	var problem: Variant = _model()
	if not (problem is String and problem.is_empty()):
		return _fail(str(problem))
	get_tree().root.size = Vector2i(SCREEN)  # headless starts at 64x64
	var wrong: Variant = await _manager()
	if not (wrong is String and wrong.is_empty()):
		return _fail(str(wrong))
	var unframed: Variant = _frames()
	if not (unframed is String and unframed.is_empty()):
		return _fail(str(unframed))
	var bare: Variant = _theme()
	if not (bare is String and bare.is_empty()):
		return _fail(str(bare))
	var kitless: Variant = await load("res://scripts/ui_kit_smoke.gd").new().check(self)
	if not (kitless is String and kitless.is_empty()):
		return _fail(str(kitless))
	var unloaded: Variant = _load_skills()
	if not (unloaded is String and unloaded.is_empty()):
		return _fail(str(unloaded))
	var blank: Variant = _icons()
	if not (blank is String and blank.is_empty()):
		return _fail(str(blank))
	var crooked: Variant = await _parts()
	if not (crooked is String and crooked.is_empty()):
		return _fail(str(crooked))
	var mute: Variant = await _dialogue()
	if not (mute is String and mute.is_empty()):
		return _fail(str(mute))
	var unmarked: Variant = _quest_marks()
	if not (unmarked is String and unmarked.is_empty()):
		return _fail(str(unmarked))
	var unlived: Variant = _life()
	if not (unlived is String and unlived.is_empty()):
		return _fail(str(unlived))
	var handy: Variant = _auto_bar()
	if not (handy is String and handy.is_empty()):
		return _fail(str(handy))
	var ringless: Variant = _target_ring()
	if not (ringless is String and ringless.is_empty()):
		return _fail(str(ringless))
	var unbadged: Variant = _map_badges()
	if not (unbadged is String and unbadged.is_empty()):
		return _fail(str(unbadged))
	var covering: Variant = _dialogue_spots()
	if not (covering is String and covering.is_empty()):
		return _fail(str(covering))
	var paceless: Variant = _session_pace()
	if not (paceless is String and paceless.is_empty()):
		return _fail(str(paceless))
	var ungraphic: Variant = _graphics_page()
	if not (ungraphic is String and ungraphic.is_empty()):
		return _fail(str(ungraphic))
	var unfaithful: Variant = _quality()
	if not (unfaithful is String and unfaithful.is_empty()):
		return _fail(str(unfaithful))
	var lost: Variant = _map_points()
	if not (lost is String and lost.is_empty()):
		return _fail(str(lost))
	var unfound: Variant = _bank_search()
	if not (unfound is String and unfound.is_empty()):
		return _fail(str(unfound))
	var crowded: Variant = _stop_spacing()
	if not (crowded is String and crowded.is_empty()):
		return _fail(str(crowded))
	var pointless: Variant = _cursor_kinds()
	if not (pointless is String and pointless.is_empty()):
		return _fail(str(pointless))
	var aimless: Variant = _goals()
	if not (aimless is String and aimless.is_empty()):
		return _fail(str(aimless))
	var unsold: Variant = await _quest_pitch()
	if not (unsold is String and unsold.is_empty()):
		return _fail(str(unsold))
	var untaught: Variant = await _skills()
	if not (untaught is String and untaught.is_empty()):
		return _fail(str(untaught))
	var unwritten: Variant = await _journal()
	if unwritten == "":
		unwritten = await _character()
	if unwritten == "":
		unwritten = _ground()
	if not (unwritten is String and unwritten.is_empty()):
		return _fail(str(unwritten))
	var walled: Variant = _cutaway()
	if not (walled is String and walled.is_empty()):
		return _fail(str(walled))
	var unhurt: Variant = await _fighting()
	if not (unhurt is String and unhurt.is_empty()):
		return _fail(str(unhurt))
	var unmade: Variant = await _making()
	if not (unmade is String and unmade.is_empty()):
		return _fail(str(unmade))
	var hidden: Variant = _tree_steps_aside()
	if not (hidden is String and hidden.is_empty()):
		return _fail(str(hidden))
	var twice: Variant = _ability_presses()
	if not (twice is String and twice.is_empty()):
		return _fail(str(twice))
	var garbled: Variant = _counts()
	if not (garbled is String and garbled.is_empty()):
		return _fail(str(garbled))
	var silent: Variant = await _refusals()
	if not (silent is String and silent.is_empty()):
		return _fail(str(silent))
	var unfair: Variant = await _trading()
	if not (unfair is String and unfair.is_empty()):
		return _fail(str(unfair))
	var unsettled: Variant = await _exchanging()
	if not (unsettled is String and unsettled.is_empty()):
		return _fail(str(unsettled))
	var spammed: Variant = _repeated_messages()
	if not (spammed is String and spammed.is_empty()):
		return _fail(str(spammed))
	var cramped: Variant = await _smallest_chat()
	if not (cramped is String and cramped.is_empty()):
		return _fail(str(cramped))
	var forgetful: Variant = await _settings()
	if not (forgetful is String and forgetful.is_empty()):
		return _fail(str(forgetful))
	var adrift := _landmarks()
	if not adrift.is_empty():
		return _fail(adrift)
	var unread: Variant = await _readouts()
	if not (unread is String and unread.is_empty()):
		return _fail(str(unread))
	print("UI_OK")
	get_tree().quit(0)

## The Settings window says what was picked and shows what it is told; what it sets is remembered.
func _settings() -> Variant:
	var path := "user://ui_smoke_settings.cfg"
	DirAccess.remove_absolute(path)
	var preferences: Script = load("res://scripts/preferences.gd")
	preferences.new(path).write("overlays", "grid", true)
	var kept: RefCounted = preferences.new(path)
	DirAccess.remove_absolute(path)
	if not kept.read("overlays", "grid", false) or kept.read("overlays", "path", false):
		return "a setting is not remembered"
	if kept.read("overlays", "grid", 3) != 3:
		return "a setting of the wrong kind is not ignored"
	# Keys: each does one thing, a choice is remembered, and the Controls page takes the next press.
	var Keybinds: Script = load("res://scripts/ui/keybinds.gd")
	var keys_path := "user://ui_smoke_keys.cfg"
	DirAccess.remove_absolute(keys_path)
	var binds: RefCounted = Keybinds.new(preferences.new(keys_path))
	var press := func(code: Key, ctrl := false) -> InputEventKey:
		var event := InputEventKey.new()
		event.keycode = code
		event.physical_keycode = code
		event.pressed = true
		event.ctrl_pressed = ctrl
		return event
	if not binds.matches("run", press.call(KEY_R)) or binds.matches("lock", press.call(KEY_L)) \
			or not binds.matches("lock", press.call(KEY_L, true)) or binds.slot_of(press.call(KEY_MINUS)) != 10:
		return "the default keys are wrong"
	if binds.set_key("run", 0, KEY_ESCAPE) != "fixed" or binds.keys("run")[0] != KEY_R:
		return "a fixed key was given away"
	var taken: String = binds.set_key("slot_1", 0, KEY_R)
	if taken != "Run or walk" or binds.keys("run") != [0, 0] or binds.matches("run", press.call(KEY_R)) or binds.slot_of(press.call(KEY_R)) != 0:
		return "taking a key did not move it: '%s', run %s" % [taken, binds.keys("run")]
	binds.set_key("run", 1, KEY_T)
	var again: RefCounted = Keybinds.new(preferences.new(keys_path))
	DirAccess.remove_absolute(keys_path)
	if again.keys("slot_1") != [KEY_R, 0] or again.keys("run") != [0, KEY_T]:
		return "the keys were not remembered: %s, %s" % [again.keys("slot_1"), again.keys("run")]
	binds.reset()
	if binds.keys("run") != [KEY_R, 0] or binds.keys("slot_1") != [KEY_1, 0]:
		return "reset did not bring the keys back"
	var controls: Control = load("res://scripts/ui/options_panel.gd").new({}, false, binds)
	add_child(controls)
	controls.show_page("Controls")
	controls.key_button("run", 0).pressed.emit()
	if controls.key_button("run", 0).text != "Press a key…":
		return "a key button did not wait: '%s'" % controls.key_button("run", 0).text
	get_viewport().push_input(press.call(KEY_G), true)
	if binds.keys("run")[0] != KEY_G or controls.key_button("run", 0).text != "G":
		return "the next key was not taken: %s, '%s'" % [binds.keys("run"), controls.key_button("run", 0).text]
	controls.key_button("run", 0).pressed.emit()
	get_viewport().push_input(press.call(KEY_1), true)
	if binds.keys("run")[0] != KEY_1 or binds.keys("slot_1")[0] != 0 or not "Ability slot 1" in controls.notice_text():
		return "a key taken from another was not said: '%s'" % controls.notice_text()
	controls.key_button("run", 1).pressed.emit()
	get_viewport().push_input(press.call(KEY_ESCAPE), true)
	if binds.keys("run")[1] != 0 or controls.key_button("run", 1).text != "—":
		return "Esc did not leave a key alone"
	var heard := []
	controls.accessibility_toggled.connect(func(name: String, on: bool) -> void: heard.append([name, on]))
	controls.access_box("reduced_flicker").button_pressed = true
	controls.show_accessibility(false, false)
	if heard != [["reduced_flicker", true]] or controls.access_box("reduced_flicker").button_pressed:
		return "the accessibility boxes said %s" % [heard]
	var Access: Script = load("res://scripts/ui/accessibility.gd")
	var mark: Node3D = load("res://scripts/ground_marker.gd").new()
	add_child(mark)
	mark.show_brackets(Vector3.ZERO, 1.0, 1.0)
	mark.restart()
	var closed: float = mark.spread()
	Access.reduced_motion = true
	mark.restart()
	var open: float = mark.spread()
	Access.reduced_motion = false
	mark.queue_free()
	if closed != 0.0 or open <= 0.0:
		return "reduced motion: marks start %s wide, or %s" % [closed, open]
	# The panel keeps its size whichever page shows, leaves most of the width to the game and fits the screen's height.
	controls.open()
	var sizes := []
	for page: String in controls.pages():
		controls.show_page(page)
		await get_tree().process_frame
		sizes.append(controls._panel.size)
	if sizes.any(func(one: Vector2) -> bool: return one != sizes[0]) or sizes[0].x > 420.0 or sizes[0].y > controls.get_viewport_rect().size.y:
		return "the Settings window changes with the page or is too big: %s" % [sizes]
	binds.reset()
	controls.queue_free()
	var panel: Control = load("res://scripts/ui/options_panel.gd").new({"grid": "Tile grid"}, true)
	var said := []
	panel.overlay_toggled.connect(func(name: String, on: bool) -> void: said.append([name, on]))
	panel.command_pressed.connect(func(text: String) -> void: said.append(text))
	add_child(panel)
	panel.refresh(2, ["grid"])
	if not said.is_empty() or not panel.overlay_box("grid").button_pressed or not panel.dev_view_button(2).button_pressed:
		return "showing what is set: said %s" % [said]
	panel.overlay_box("grid").button_pressed = false
	panel.command_button("::tick pause").pressed.emit()
	if said != [["grid", false], "::tick pause"]:
		return "the Settings window said %s" % [said]
	var render: Control = load("res://scripts/ui/options_panel.gd").new({}, true, null, {"game": "Game", "clay": "Lighting only"})
	var asked := []
	render.render_mode_picked.connect(func(name: String) -> void: asked.append(name))
	render.render_reset.connect(func() -> void: asked.append("reset"))
	add_child(render)
	render.show_render("clay")
	if not asked.is_empty() or not render.render_mode_button("clay").button_pressed:
		return "showing the rendering mode: said %s" % [asked]
	render.render_mode_button("game").pressed.emit()
	if asked != ["game"]:
		return "picking a rendering mode said %s" % [asked]
	render.queue_free()
	var plain: Control = load("res://scripts/ui/options_panel.gd").new({"grid": "Tile grid"}, false)
	if plain.pages() != ["Graphics", "Interface", "Sound", "Controls", "Accessibility"]:
		return "a release build has the pages %s" % [plain.pages()]
	plain.free()
	panel.queue_free()
	await get_tree().process_frame
	return ""

## A far landmark stands on its true bearing and grows as you near it.
func _landmarks() -> String:
	var horizon: Script = load("res://scripts/horizon.gd")
	var home: Dictionary = horizon.placement(horizon.CITY_AT, horizon.SEEN_FROM)
	var nearer: Dictionary = horizon.placement(horizon.CITY_AT, Vector2(473, 22))
	if absf(home.bearing) > 0.1 or not is_equal_approx(home.scale, 1.0) or nearer.scale < 1.5:
		return "the City from the junction %s, from the Acres %s" % [home, nearer]
	var south: Dictionary = horizon.placement(horizon.MOUNTAIN_AT, Vector2(473, 22))
	if south.bearing > -0.7 or south.scale > horizon.LARGEST:
		return "the Mountain from the Acres %s" % [south]
	return ""

## The banner, the target box, the low health warning and what a level opens next.
func _readouts() -> Variant:
	var Banner: Script = load("res://scripts/ui/banner.gd")
	var told: Array = Banner.level_up("Your Fishing level is now 15. You can now catch eel.")
	if told != ["Fishing level 15", "You can now catch eel."] or not Banner.level_up("You can't reach that.").is_empty():
		return "a level up reads %s" % [told]
	var banner: Control = Banner.new()
	add_child(banner)
	banner.announce("One", "")
	banner.announce("Two", "more")
	if banner.text() != "One|":
		return "the banner shows %s" % banner.text()
	banner._process(Banner.SECONDS + 0.1)
	if banner.text() != "Two|more":
		return "the next banner is %s" % banner.text()
	var board: PanelContainer = load("res://scripts/ui/departures_panel.gd").new()
	add_child(board)
	var asked := []
	board.ride.connect(func(stop: int) -> void: asked.append(stop))
	board.open([{"object": 7, "name": "The cokeworks", "distance": 240, "x": 300, "y": 40, "known": true},
		{"object": 8, "name": "Pleasant Acres", "distance": 433, "x": 520, "y": 60, "known": false}], Vector2i(40, 45), "The junction")
	if not board.visible or board.names().size() != 2:
		return "the departures board lists %s" % [board.names()]
	if not board.button("Pleasant Acres").disabled or board.button("The cokeworks").disabled:
		return "an unvisited stop must be unclickable and a found one clickable"
	# The route is level or bends at 45 degrees, never at another angle.
	var Board: Script = load("res://scripts/ui/departures_panel.gd")
	if Board.route(Vector2(0, 50), Vector2(200, 50)).size() != 2:
		return "a level route has a bend"
	var stepped: PackedVector2Array = Board.route(Vector2(0, 50), Vector2(200, 100))
	if stepped.size() != 4 or stepped[3] != Vector2(200, 100) or stepped[1].y != 50.0 or stepped[2].y != 100.0 \
			or absf(stepped[2].x - stepped[1].x) != 50.0 or stepped[1].x != 75.0:
		return "a stepped route is %s" % [stepped]
	if Board.route(Vector2(0, 0), Vector2(20, 100)).size() != 2 or Board.route(Vector2(200, 100), Vector2(0, 50))[1].x != 125.0:
		return "a steep or backward route is wrong"
	board.button("The cokeworks").pressed.emit()
	if asked != [7] or board.visible:
		return "riding from the board asked %s and left it %s" % [asked, board.visible]
	var overlay: PanelContainer = load("res://scripts/ui/ride_overlay.gd").new()
	add_child(overlay)
	overlay.begin("Pleasant Acres")
	if overlay.text() != "Line tram. Next stop: Pleasant Acres":
		return "the ride overlay says '%s'" % overlay.text()
	overlay.end()
	if overlay.text() != "":
		return "the ride overlay stayed up"
	var fleet: Node3D = load("res://scripts/tram_fleet.gd").new()
	add_child(fleet)
	fleet.called(5, Vector2(40, 45), Vector2(41, 45))
	if fleet.riders() != 1:
		return "a called tram is not in the fleet"
	# The fleet lowers a rider with `set_lift`, which entity views have; a bare Node3D does not.
	var rider_script := GDScript.new()
	rider_script.source_code = "extends Node3D\nfunc set_lift(_height: float) -> void:\n\tpass\n"
	rider_script.reload()
	var rider := Node3D.new()
	rider.set_script(rider_script)
	fleet.riding(5, false, rider)
	fleet.riding(6, true, rider)
	if fleet.riders() != 1:
		return "the fleet has %d trams after one left and one was seen" % fleet.riders()
	fleet.gone(6)
	if fleet.riders() != 0:
		return "a tram stayed after its rider left view"
	var hud: Control = load("res://scripts/ui/combat_hud.gd").new()
	add_child(hud)
	var dog := {"name": "Feral dog", "level": 3, "current": 12, "max": 40, "effects": "Bleeding"}
	hud.engage(7)
	hud.show_target(dog, Vector2(640, 300), 0.1)
	if hud._name.get_parent() == null or hud._name.text != "Feral dog":
		return "the strip has no name in it"
	if hud.target_text() != "Feral dog (level-3) 12/40 Bleeding":
		return "the enemy strip says '%s'" % hud.target_text()
	if hud.strip_rect().size.y > 80.0 or hud.strip_rect().size.x > 260.0:
		return "the enemy strip is too big: %s" % hud.strip_rect().size
	if hud.strip_rect().end.y > 300.0 or absf(hud.strip_rect().get_center().x - 640.0) > 1.0:
		return "the enemy strip is not over the target's head: %s" % hud.strip_rect()
	var unhurt := {"name": "Feral dog", "level": 3, "current": -1, "max": -1, "effects": ""}
	hud.show_target(unhurt, Vector2(640, 300), 0.1)
	if hud.target_text() != "Feral dog (level-3)" or hud._fill != 1.0:
		return "an unhurt target shows '%s' at %s" % [hud.target_text(), hud._fill]
	hud.show_target({}, Vector2.ZERO, 0.0)
	if hud.target_text() != "" or hud.target != -1:
		return "the strip stayed after its target was gone"
	hud.engage(7)
	hud.show_target(dog, Vector2(640, 300), hud.QUIET_SECONDS + 0.1)
	if hud.target_text() != "" or hud.target != -1:
		return "a quiet target stayed"
	hud.show_self({"Guarding": 4.2, "Bleeding": 1.0}, 25, 100, Vector2(600, 600), 0.1)
	if not hud.warning():
		return "no warning at a quarter health"
	if not hud.own.visible or hud.own.texts() != ["Bleeding 1", "Guarding 5"]:
		return "the effect icons read %s" % [hud.own.texts()]
	if "Bleeding" not in hud.own._get_tooltip(Vector2(4.0, 4.0)):
		return "the first effect icon says '%s'" % hud.own._get_tooltip(Vector2(4.0, 4.0))
	hud.show_self({}, 26, 100, Vector2(600, 600), 0.1)
	if hud.warning() or hud.is_low(0, 100):
		return "a warning when not badly hurt"
	if hud.own.visible:
		return "effect icons stayed with nothing in effect"
	var skills: Control = load("res://scripts/ui/skills_panel.gd").new()
	skills.unlocks = [{"skill": "Fishing", "level": 5, "name": "carp"}, {"skill": "Fishing", "level": 15, "name": "eel"},
		{"skill": "Cooking", "level": 6, "name": "stew"}]
	var ahead: String = skills.next_unlock("Fishing", 5)
	if ahead != "At level 15: eel" or skills.next_unlock("Fishing", 15) != "":
		return "next unlock reads '%s'" % ahead
	skills.free()
	banner.queue_free()
	hud.queue_free()
	await get_tree().process_frame
	return ""

## A press shows at once: next if it can be used, armed if not, and pressing it again takes it back.
func _ability_presses() -> Variant:
	var state: RefCounted = load("res://scripts/ui/ability_state.gd").new()
	state.list = [{"id": 1, "key": "a", "skill": "Strength", "level": 1, "cost": 0},
		{"id": 2, "key": "b", "skill": "Strength", "level": 1, "cost": 50}]
	state.press(2)
	state.press(1)
	if state.queued != 1 or state.armed != 2:
		return "a press shows next %d, armed %d" % [state.queued, state.armed]
	state.press(1)
	state.press(2)
	if state.queued != 0 or state.armed != 0:
		return "pressing again leaves next %d, armed %d" % [state.queued, state.armed]
	state.set_queued(1, 2)
	state.press(1)
	state.refused()
	if state.queued != 1 or state.armed != 2:
		return "a refusal does not put back what the server said"
	var note := _gear_note_check()
	if note.is_empty():
		note = _completion_check()
	if note.is_empty():
		note = _inspector_check()
	return note if not note.is_empty() else _implant_presses()

## Tab on a `::` command in the chat line: one fit completes, several go as far as they agree, none leave it be.
func _completion_check() -> String:
	var inspect_line: Callable = load("res://scripts/world_view.gd").inspect_line
	var creature := {"kind": "npc", "id": 7, "name": "Dog"}
	var crate := {"kind": "object", "name": "Crate", "x": 9, "y": 8}
	var bone := {"kind": "item", "id": 3, "name": "Bone"}
	var ground := Vector2i(3, 4)
	var cases := [
		[[creature, crate], "::inspect npc 7"], [[bone, crate], "::inspect item 3"],
		[[crate, creature], "::inspect 9 8"], [[], "::inspect 3 4"],
		[[{"kind": "cache", "tile": Vector2i(5, 6)}], "::inspect 5 6"],
	]
	for each: Array in cases:
		if inspect_line.call(each[0], ground) != each[1]:
			return "Alt+click gave %s, wanted %s" % [inspect_line.call(each[0], ground), each[1]]
	if inspect_line.call([], null) != "":
		return "Alt+click on the sky asked something"
	var complete: Callable = load("res://scripts/chat_box.gd").complete
	var names := PackedStringArray(["::tele", "::tick", "::trace", "::inspect"])
	if complete.call("::ins", names) != "::inspect ":
		return "one fit does not complete: %s" % complete.call("::ins", names)
	if complete.call("::t", names) != "::t":
		return "several fits that share nothing more changed: %s" % complete.call("::t", names)
	if complete.call("::tr", names) != "::trace ":
		return "::tr did not finish ::trace"
	if complete.call("::te", PackedStringArray(["::tele", "::telegraph"])) != "::tele":
		return "shared part not kept"
	if complete.call("::nothing", names) != "::nothing" or complete.call("hello", names) != "hello" \
			or complete.call("::tele 3", names) != "::tele 3":
		return "text that does not fit was changed"
	# Tab again where completing gets no further: each Tab takes the next command that fits.
	var chat: Control = load("res://scripts/chat_box.gd").new(load("res://scripts/message_box.gd").new())
	chat.completions = names
	chat.input.text = "::"
	var seen: PackedStringArray = []
	for i in 5:
		chat._tab()
		seen.append(chat.input.text)
	chat.free()
	if seen != PackedStringArray(["::tele", "::tick", "::trace", "::inspect", "::tele"]):
		return "Tab on :: does not cycle the commands: %s" % [seen]
	return ""

## The developer UI inspector finds the smallest Control under a point and flags a child that sticks out of its parent.
func _inspector_check() -> String:
	var Inspector: GDScript = load("res://scripts/ui_inspector.gd")
	var root := Control.new()
	root.size = Vector2(400, 300)
	var parent := Control.new()
	parent.position = Vector2(50, 50)
	parent.size = Vector2(100, 100)
	root.add_child(parent)
	var child := Button.new()
	child.text = "wide"
	child.position = Vector2(60, 10)
	child.size = Vector2(100, 20)
	parent.add_child(child)
	add_child(root)
	var found: Control = Inspector.control_at(root, Vector2(120, 70))
	var sticking: PackedStringArray = Inspector.problems(child)
	var beside: Control = Inspector.control_at(root, Vector2(70, 130))
	root.free()
	if found != child:
		return "the inspector did not pick the smallest control under the point"
	if beside != parent:
		return "the inspector did not fall back to the parent"
	if not "\n".join(sticking).contains("sticks out"):
		return "a child beyond its parent is not flagged: %s" % [sticking]
	return ""

## The stat comparison against what is worn: gains and losses signed, an empty slot compared with nothing.
func _gear_note_check() -> String:
	var gear_note: Callable = load("res://scripts/world_view.gd").gear_note
	var theme: Script = load("res://scripts/ui/ui_theme.gd")
	var vest := {"armour": 6}
	if not gear_note.call({}, {}).is_empty():
		return "an item with no stats has a gear note"
	if gear_note.call(vest, {}) != [["+6 Armour", theme.BETTER]]:
		return "a vest in an empty slot is not all gain: %s" % [gear_note.call(vest, {})]
	if gear_note.call(vest, {"armour": 8}) != [["-2 Armour", theme.WORSE]]:
		return "a worse vest is not marked"
	# A lower beat count is faster, so less speed is better.
	if gear_note.call({"damage": 3, "speed": 3}, {"damage": 3, "speed": 4}) \
			!= [["-1 Speed", theme.BETTER]]:
		return "a weapon is not compared stat by stat"
	return ""

## An implant's ability needs its implant and charge: without them a press waits for nothing.
func _implant_presses() -> String:
	var state: RefCounted = load("res://scripts/ui/ability_state.gd").new()
	var def := {"id": 3, "key": "c", "kind": "Implant", "skill": "", "level": 1, "cost": 0, "charge": 15}
	state.list = [def]
	state.press(3)
	if state.affordable(def) or state.queued != 0 or state.armed != 0:
		return "an ability nothing gives can be used"
	state.set_given([3])
	state.set_charge(10)
	if state.affordable(def):
		return "an implant ability needs no charge"
	state.set_charge(15)
	state.press(3)
	if state.queued != 3:
		return "a charged implant ability is not next"
	return ""

## How many items, and how much money, are written. Shortening never rounds up.
func _counts() -> Variant:
	var counts: Script = load("res://scripts/item_counts.gd")
	for case: Array in [[1000, "1000"], [99999, "99999"], [100000, "100K"], [9999999, "9999K"], [10000000, "10M"],
			[999999999, "999M"], [1000000000, "1B"], [2147483647, "2.1B"], [999999999999, "999.9B"],
			[1000000000000, "1T"]]:
		if counts.short(case[0]) != case[1]:
			return "%d reads %s, not %s" % [case[0], counts.short(case[0]), case[1]]
	# A colour for each letter, so the size of a sum shows at a glance.
	var colors := [99999, 100000, 10000000, 1000000000, 1000000000000].map(counts.color)
	for i in colors.size():
		if colors.count(colors[i]) != 1:
			return "two sizes of number share a colour: %s" % [colors]
	if counts.color(9999999) != colors[1] or counts.color(999999999) != colors[2]:
		return "the colour changes within a letter"
	return ""

## The shop says why it will not sell, where the total would be, without growing.
func _refusals() -> Variant:
	var library: RefCounted = ClassDB.instantiate("ContentLibrary")
	if not library.load(ProjectSettings.globalize_path("res://").path_join("../content")):
		return "content: %s" % library.last_error()
	var ids := {}
	for id: int in library.item_ids():
		ids[library.item(id).key] = id
	var panel: Control = load("res://scripts/ui/shop_panel.gd").new(library)
	add_child(panel)
	var purse := [{"slot": 0, "item": ids["item.scrip"], "count": 100000}]
	var packed := purse.duplicate()
	for slot in range(1, 28):
		packed.append({"slot": slot, "item": ids["item.rag"], "count": 1})
	var width := 0.0
	for case: Array in [[3, purse, ""], [0, purse, "Sold out"], [3, [], "Not enough Scrip"],
			[3, packed, "No room in inventory"]]:
		panel.open(0, [{"slot": 0, "item": ids["item.hard_hat"], "count": case[0]}])
		panel.show_carried(case[1])
		panel.select(0)
		for i in 3:
			await get_tree().process_frame
		if panel.refusal_text() != case[2]:
			return "the shop says '%s', not '%s'" % [panel.refusal_text(), case[2]]
		if panel.total_text().is_empty() == case[2].is_empty():
			return "with '%s' the total reads '%s'" % [case[2], panel.total_text()]
		if width == 0.0:
			width = panel.size.x
		elif panel.size.x != width:
			return "'%s' widens the shop from %s to %s" % [case[2], width, panel.size.x]
	# Wider than it is tall, and what is carried flows across the same width as the shelf.
	var across: int = panel.shelf.columns()
	panel.show_tab(panel.SELL)
	for i in 3:
		await get_tree().process_frame
	if panel.size.x <= panel.size.y or panel.carried.columns() != across or panel.size.x != width:
		return "the shop is %s, with %d slots across to buy and %d to sell" % [panel.size, across, panel.carried.columns()]
	panel.queue_free()
	return ""

## The trade window says what each side is worth, marks what was taken back and asks twice.
func _trading() -> Variant:
	var library: RefCounted = ClassDB.instantiate("ContentLibrary")
	if not library.load(ProjectSettings.globalize_path("res://").path_join("../content")):
		return "content: %s" % library.last_error()
	var ids := {}
	for id: int in library.item_ids():
		ids[library.item(id).key] = id
	var panel: Control = load("res://scripts/ui/trade_panel.gd").new(library)
	add_child(panel)
	var mine := [{"slot": 0, "item": ids["item.scrip"], "count": 40}]
	panel.show_carried([{"slot": 0, "item": ids["item.scrip"], "count": 100}])
	var view := {"with": "Bo", "revision": 1, "confirm": false, "mine": mine,
		"theirs": [{"slot": 2, "item": ids["item.hard_hat"], "count": 1}], "marked": [], "accepted": false,
		"they_accepted": false}
	panel.show_trade(view)
	for i in 3:
		await get_tree().process_frame
	var size: Vector2 = panel.size
	if not panel.visible or panel.title() != "Trading with Bo" or panel.accept_button.text != "Accept":
		return "the trade opens as '%s' with '%s'" % [panel.title(), panel.accept_button.text]
	if not panel.warning_text().is_empty() or panel.accept_button.disabled:
		return "a new trade already warns, or cannot be accepted"
	view.merge({"theirs": [], "marked": [2], "revision": 2}, true)
	panel.show_trade(view)
	for i in 3:
		await get_tree().process_frame
	if not panel.theirs.flagged.has(2) or not panel.warning_text().contains("changed"):
		return "what was taken back is not marked: '%s'" % panel.warning_text()
	if panel.size != size:
		return "the warning grows the trade from %s to %s" % [size, panel.size]
	view.merge({"confirm": true, "marked": [], "accepted": true, "revision": 3}, true)
	panel.show_trade(view)
	for i in 3:
		await get_tree().process_frame
	if panel.accept_button.text != "Confirm" or not panel.accept_button.disabled or not panel.carried.locked:
		return "the last look reads '%s', or still takes offers" % panel.accept_button.text
	if not panel.status_text().contains("Waiting"):
		return "having confirmed, it reads '%s'" % panel.status_text()
	var screen: Vector2 = panel.get_viewport_rect().size
	if panel.size.x > screen.x or panel.size.y > screen.y:
		return "the trade is %s on a screen of %s" % [panel.size, screen]
	panel.queue_free()
	return ""

## The Exchange shows what is waiting on each offer, and will not offer what is not there to give.
func _exchanging() -> Variant:
	var library: RefCounted = ClassDB.instantiate("ContentLibrary")
	if not library.load(ProjectSettings.globalize_path("res://").path_join("../content")):
		return "content: %s" % library.last_error()
	var ids := {}
	for id: int in library.item_ids():
		ids[library.item(id).key] = id
	var panel: Control = load("res://scripts/ui/exchange_panel.gd").new(library)
	add_child(panel)
	panel.open(3, [{"slot": 1, "buying": false, "item": ids["item.scrap_steel"], "price": 4, "quantity": 8,
		"traded": 2, "items": 0, "scrip": 8, "off": false}])
	panel.show_carried([{"slot": 0, "item": ids["item.scrip"], "count": 100},
		{"slot": 1, "item": ids["item.scrap_steel"], "count": 1}])
	for i in 3:
		await get_tree().process_frame
	if not panel.visible or not panel.card_text(1).contains("Selling Scrap steel | Waiting: 8 Scrip"):
		return "an offer reads '%s'" % panel.card_text(1)
	if panel.collect_button(1).disabled or panel.cancel_button(1).disabled or not panel.card_text(0).begins_with("Empty"):
		return "the buttons of an offer with something waiting are dead, or an empty slot reads '%s'" % panel.card_text(0)
	var size: Vector2 = panel.size
	panel.show_tab(1)
	panel.select(1)
	panel.show_prices({"item": ids["item.scrap_steel"], "guide": 3, "last": -1, "volume": 0, "limit": 1000,
		"bought": 0})
	if panel.price != 3 or panel.amount != 1 or panel.place_button.disabled:
		return "selling starts at %d for %d" % [panel.amount, panel.price]
	panel.want(ids["item.hard_hat"])
	panel.set_amount(2)
	panel.set_price(60)
	if panel.refusal_text() != "Not enough Scrip." or not panel.place_button.disabled:
		return "a purchase beyond the purse reads '%s'" % panel.refusal_text()
	for i in 3:
		await get_tree().process_frame
	if panel.size != size:
		return "the Exchange changes size between its pages: %s to %s" % [size, panel.size]
	var screen: Vector2 = panel.get_viewport_rect().size
	if panel.size.x > screen.x or panel.size.y > screen.y:
		return "the Exchange is %s on a screen of %s" % [panel.size, screen]
	panel.queue_free()
	return ""

## A game message that repeats is counted on one line; speech is never folded.
func _repeated_messages() -> Variant:
	var messages: Control = load("res://scripts/message_box.gd").new()
	add_child(messages)
	for i in 3:
		messages.add_line("You salvage some scrap steel.")
	messages.add_line("Again.", "Mara")
	messages.add_line("Again.", "Mara")
	messages.add_line("You salvage some scrap steel.")
	var got: PackedStringArray = messages.shown()
	messages.queue_free()
	var want := PackedStringArray(["You salvage some scrap steel. (x3)", "Mara: Again.", "Mara: Again.",
		"You salvage some scrap steel."])
	return "" if got == want else "repeated messages read %s" % [got]

## At its smallest the Messages window still shows a whole message that has wrapped onto a second line.
func _smallest_chat() -> Variant:
	var messages: Control = load("res://scripts/message_box.gd").new()
	var chat: Control = load("res://scripts/chat_box.gd").new(messages)
	var window: Control = load("res://scripts/ui/ui_window.gd").new()
	window.theme = load("res://scripts/ui/ui_theme.gd").theme()
	add_child(window)
	window.body.add_child(chat)
	var smallest: Vector2 = chat.window.min
	window.show_frame(Rect2(Vector2.ZERO, smallest), ["messages"], ["Messages"], "messages", false, false)
	chat.size = window.body.size
	messages.add_line("An earlier line.")
	messages.add_line("and a few words", "Wwwwwwwwwwwwwwww")
	for i in 5:
		await get_tree().process_frame
	var newest: Control = messages.get_child(0).get_child(1)
	var view: Rect2 = messages.get_global_rect()
	var whole := view.encloses(newest.get_global_rect())
	var seen := "%s in %s" % [newest.get_global_rect(), view]
	window.queue_free()
	return "" if whole else "the newest message is cut off: %s" % seen

## A tree between the camera and the player, or who they fight, fades to a ghost and comes back; one beside them stays.
func _tree_steps_aside() -> Variant:
	var map: Node3D = load("res://scripts/map_view.gd").new()
	var trees := []
	for x: float in [0.0, 20.0]:
		var tree := MeshInstance3D.new()
		var box := BoxMesh.new()
		box.size = Vector3(4.0, 8.0, 4.0)
		tree.mesh = box
		var holder := Node3D.new()
		holder.add_child(tree)
		holder.position = Vector3(x, 4.0, 5.0)
		holder.set_meta("tall", AABB(Vector3(-2.0, -4.0, -2.0), box.size))
		add_child(holder)
		map._tall.append(holder)
		trees.append(tree)
	map._tall_wait = 100.0
	var eye := Vector3(0.0, 8.0, 12.0)
	var me := Vector3(0.0, 1.2, 0.0)
	var foe := Vector3(30.0, 0.6, 0.0)
	map.step_aside(1.0, eye, [me], true, 0.85)
	var alone := [trees[0].transparency, trees[1].transparency, trees[0].get_parent().visible]
	map.step_aside(1.0, eye + Vector3(20.0, 0.0, 0.0), [me + Vector3(-60.0, 0.0, 0.0), foe - Vector3(10.0, 0.0, 0.0)], true, 0.85)
	var fight := [trees[0].transparency, trees[1].transparency]
	map.step_aside(1.0, eye, [me], false)
	var off := [trees[0].transparency, trees[1].transparency]
	for tree: Node in trees:
		tree.get_parent().queue_free()
	map.free()
	if not is_equal_approx(alone[0], 0.85) or alone[1] != 0.0 or not alone[2]:
		return "a tree in the way: %s" % [alone]
	if fight[0] != 0.0 or not is_equal_approx(fight[1], 0.85):
		return "a tree hiding the enemy: %s" % [fight]
	return "" if off == [0.0, 0.0] else "turned off, trees stay faded: %s" % [off]

## The make window over the shipped recipes: what each line says, which are dimmed and what a click asks for.
func _making() -> Variant:
	var library: RefCounted = ClassDB.instantiate("ContentLibrary")
	var content := ProjectSettings.globalize_path("res://").path_join("../content")
	if not library.load(content):
		return "content: %s" % library.last_error()
	var items := {}
	var ids := {}
	for id: int in library.item_ids():
		ids[library.item(id).key] = id
	var station := 0
	for id: int in range(1, 200):
		var found: Array = library.recipes(id)
		if not found.is_empty() and found[0].station_name == "Workbench":
			station = id
	var panel: Control = load("res://scripts/ui/make_panel.gd").new(library)
	var asked := []
	panel.chosen.connect(func(entry: Dictionary) -> void: asked.append(entry))
	add_child(panel)
	panel.show_carried([{"slot": 0, "item": ids["item.scrap_steel"], "count": 1}])
	panel.show_levels({"Fabrication": 5})
	panel.open(station)
	await get_tree().process_frame
	var screen: float = panel.get_viewport_rect().size.y
	if panel.size.y > screen:
		return "the make window is %s tall on a screen of %s" % [panel.size.y, screen]
	if panel._list.size.y > panel._scroll.size.y and not panel._scroll.get_v_scroll_bar().visible:
		return "the long list of the make window does not scroll"
	# The list grows with the content (new rungs of the ladder), so check the starter recipes are there, not the whole list.
	var starters := ["Nails", "Shiv", "Charge cell", "Nail gun", "Eel trap", "Pipe length", "Welding mask"]
	var listed: Array = panel.names()
	if panel.title() != "Workbench" or starters.any(func(n: String) -> bool: return not listed.has(n)):
		return "the %s lists %s" % [panel.title(), panel.names()]
	var notes := [panel.note_of("Shiv"), panel.note_of("Eel trap"), panel.note_of("Welding mask")]
	if notes != ["1 scrap steel", "2 copper wire, 1 scrap steel", "Fabrication 15"]:
		return "the lines read %s" % [notes]
	var dimmed := [panel.is_dimmed("Shiv"), panel.is_dimmed("Eel trap"), panel.is_dimmed("Welding mask")]
	if dimmed != [false, true, true]:
		return "dimmed: %s" % [dimmed]
	panel.picks.button(5).pressed.emit()
	panel.line("Shiv").pressed.emit()
	if asked.size() != 1:
		return "a click asked %d times" % asked.size()
	var entries: Array = panel.entries("Shiv")
	if entries[0].verb != "Make 5" or entries.back().kind != "cancel":
		return "the menu is %s" % [entries.map(func(e: Dictionary) -> String: return e.get("verb", e.kind))]
	# What is far off waits behind a button, and the window stays small with all of it shown.
	if not panel.is_listed("Shiv") or panel.is_listed("Field coil") or not panel.more_button().visible:
		return "at 5 the make window should hold back the field coil"
	var small: float = panel.size.y
	panel.more_button().pressed.emit()
	await get_tree().process_frame
	if not panel.is_listed("Field coil") or panel.size.y > maxf(small, 380.0):
		return "with all shown the make window is %s tall, was %s" % [panel.size.y, small]
	panel.show_levels({"Fabrication": 15})
	if panel.note_of("Welding mask") != "1 copper wire, 1 spring steel":
		return "at 15 the mask reads %s" % panel.note_of("Welding mask")
	panel.close()
	if panel.visible:
		return "the make window stayed"
	panel.queue_free()
	return ""

## The character window: its figures, and the choice of what fights train.
func _character() -> Variant:
	var panel: Control = load("res://scripts/ui/character_panel.gd").new()
	add_child(panel)
	panel.show_figures({"level": 3, "max_hit": 9, "accuracy": 2, "armour": 0})
	panel.show_playtime(61)
	var shown := [panel.figure("Combat level"), panel.figure("Accuracy"), panel.figure("Time played")]
	if shown != ["3", "+2", "1 h 1 min"]:
		return "the character window reads %s" % [shown]
	var picked := []
	panel.style_chosen.connect(func(style: int) -> void: picked.append(style))
	if panel.chosen_style() != 0:
		return "the style starts at %d" % panel.chosen_style()
	var controlled: Button = panel.style_button(3)
	controlled.button_pressed = true
	controlled.pressed.emit()
	if picked != [3] or panel.chosen_style() != 3:
		return "picking Controlled said %s and holds %d" % [picked, panel.chosen_style()]
	panel.show_style(2)
	if panel.chosen_style() != 2 or picked != [3]:
		return "being told Defence gave %d and said %s" % [panel.chosen_style(), picked]
	panel.queue_free()
	return ""

## The ground's height between its corners, and that it is the same either side of a map square's edge.
func _ground() -> Variant:
	var space: GDScript = load("res://scripts/tile_space.gd")
	var corners := PackedFloat32Array()
	corners.resize(64 * 64)
	corners[1 * 64 + 1] = 2.0  # the corner shared by tiles (0, 0), (1, 0), (0, 1) and (1, 1)
	corners[63] = 1.0
	space.set_hills([{"square": Vector2i.ZERO, "heights": corners}])
	var found := [space.corner(1, 1), space.ground(Vector2(1, 1)), space.ground(Vector2(0.5, 1)),
		space.ground(Vector2(0.75, 0.75)), space.ground(Vector2(0.25, 0.25)), space.ground(Vector2(63, 0)),
		space.ground(Vector2(64, 0))]
	var adrift := _marker_on(space)
	space.set_hills([])
	if adrift.is_empty():
		space.floor_y = 3.0  # an upper floor
		adrift = _marker_on(space)
		space.floor_y = 0.0
	if not adrift.is_empty():
		return adrift
	if found != [2.0, 2.0, 1.0, 1.0, 0.0, 1.0, 0.0]:
		return "the ground reads %s" % [found]
	if space.hilly or space.ground(Vector2(1, 1)) != 0.0:
		return "flat ground is not flat again"
	return ""

## Every corner of the click mark and the middle of every arm lie just over the ground, up a slope or upstairs.
func _marker_on(space: GDScript) -> String:
	var marker: Node3D = load("res://scripts/ground_marker.gd").new()
	marker.show_brackets(Vector3(0.6, 0.0, -0.6), 0.5, 0.5)
	var found := ""
	var parts := []
	for corner: Node3D in marker.get_children():
		parts.append(marker.position + corner.position)
		for bar: Node3D in corner.get_children():
			parts.append(marker.position + corner.position + bar.position)
	for at: Vector3 in parts:
		var over: float = at.y - space.floor_y - space.ground(Vector2(at.x, -at.z))
		if over < 0.0 or over > 0.1:
			found = "the click mark is %.2f over the ground at %s" % [over, at]
	if parts.size() != 12:
		found = "the click mark has %d parts" % parts.size()
	marker.free()
	return found

## The quest journal reads each quest's state from the vars and what is carried.
func _journal() -> Variant:
	var guide: Node3D = load("res://scripts/quest_guide.gd").new()
	guide.quests = [{"name": "Errand", "var": 7, "start": "Ask Mara.", "steps": [
		{"at": PackedInt32Array([1]), "having": 3, "text": "Give it over", "places": [Vector3i.ZERO]},
		{"at": PackedInt32Array([1]), "having": 0, "text": "Find it", "places": [Vector3i.ZERO]}]}]
	var panel: Control = load("res://scripts/ui/journal_panel.gd").new()
	add_child(panel)
	var wanted := [[0, [], "Errand: Ask Mara."], [1, [], "Errand: Find it"], [1, [{"item": 3}], "Errand: Give it over"],
		[3, [], "Errand: Complete"]]
	for case: Array in wanted:
		guide.set_vars({7: case[0]})
		guide.set_carried(case[1])
		panel.show_quests(guide.journal())
		if panel.lines() != PackedStringArray([case[2]]):
			return "the journal reads %s, not %s" % [panel.lines(), case[2]]
	guide.quests[0].merge({"giver": "Mara", "log": [{"at": PackedInt32Array([1]), "text": "She asked."}]})
	guide.set_vars({7: 1})
	panel.show_quests(guide.journal())
	var book: Control = load("res://scripts/ui/quest_book.gd").new()
	add_child(book)
	book.show_quests(guide.journal())
	panel.picked.connect(book.show_quest)
	if book.visible:
		return "the quest book opened by itself"
	panel.quest_button("Errand").pressed.emit()
	var wanted_page := PackedStringArray(["Errand", "Under way. For Mara.", "She asked.", "Next: Find it"])
	if not book.visible or book.page() != wanted_page:
		return "the quest book shows %s: %s" % [book.visible, book.page()]
	var colour: Color = panel.quest_button("Errand").get_theme_color("font_color")
	if colour != panel.COLORS["active"]:
		return "a quest under way is %s" % colour
	# Filters, search, sort and pins.
	guide.quests.append({"name": "Alpha", "var": 8, "start": "Ask Ben.", "steps": []})
	panel.show_quests(guide.journal())
	if panel.shown() != ["Errand", "Alpha"]:
		return "the journal lists %s" % [panel.shown()]
	panel.set_filter("new")
	if panel.shown() != ["Alpha"]:
		return "the not-started filter shows %s" % [panel.shown()]
	panel.set_filter("all")
	panel.set_by_name(true)
	if panel.shown() != ["Alpha", "Errand"]:
		return "sorted by name: %s" % [panel.shown()]
	panel.set_search("err")
	if panel.shown() != ["Errand"]:
		return "searching 'err' shows %s" % [panel.shown()]
	panel.set_search("zzz")
	if not panel.shown().is_empty():
		return "searching 'zzz' shows %s" % [panel.shown()]
	panel.set_search("")
	var pressed: Array = []
	panel.pin_toggled.connect(func(q: String) -> void: pressed.append(q))
	panel.pin_button("Errand").pressed.emit()
	if pressed != ["Errand"]:
		return "the pin button said %s" % [pressed]
	var tracker: Control = load("res://scripts/ui/tracker_panel.gd").new()
	add_child(tracker)
	tracker.size = Vector2(260, 330)
	tracker.show_quests(guide.journal(), [])
	if not tracker.lines().is_empty():
		return "an empty tracker lists %s" % [tracker.lines()]
	tracker.show_quests(guide.journal(), ["Alpha", "Errand"])
	if tracker.lines() != PackedStringArray(["1 Alpha: Ask Ben. (open)", "2 Errand: Find it"]):
		return "the tracker reads %s" % [tracker.lines()]
	tracker.open_card("Errand")
	if tracker.open_quest() != "Errand" or tracker.lines()[0].ends_with("(open)"):
		return "opening a card left %s" % [tracker.lines()]
	tracker.show_quests(guide.journal(), ["Errand"])
	if tracker.open_quest() != "Errand" or tracker.lines().size() != 1:
		return "unpinning another left %s" % [tracker.lines()]
	tracker.show_quests(guide.journal(), [])
	tracker.show_quests(guide.journal(), ["Alpha"])
	if tracker.open_quest() != "Alpha":
		return "the first pinned card should open, not %s" % tracker.open_quest()
	if not is_equal_approx(tracker.progress_of({"state": "active", "step": 2, "steps": 4}), 0.25):
		return "the tracker bar is wrong"
	var unpinned: Array = []
	tracker.unpinned.connect(func(q: String) -> void: unpinned.append(q))
	tracker.card("Alpha").find_children("*", "Button", true, false)[0].pressed.emit()
	if unpinned != ["Alpha"]:
		return "the tracker cross said %s" % [unpinned]
	# The quest in hand first: the guide puts the open card's quest ahead of the rest.
	guide.quests.append({"name": "Beta", "var": 9, "start": "", "steps": [
		{"at": PackedInt32Array([1]), "having": 0, "text": "Do beta", "places": [Vector3i(5, 5, 0)]}]})
	guide.set_vars({7: 1, 9: 1})
	if guide.objective(0, "Beta").text != "Do beta" or guide.objective(0).text != "Find it":
		return "the guide's preferred quest: %s / %s" % [guide.objective(0, "Beta"), guide.objective(0)]
	tracker.queue_free()
	# A finished quest: the ending and rewards come from the data; a step missing its item is still a step.
	guide.quests[0].merge({"done": [{"at": PackedInt32Array([3]), "rewards": PackedStringArray(["10 Scrip"])}]})
	guide.quests[0].log.append({"at": PackedInt32Array([3]), "text": "It is done."})
	guide.set_vars({7: 3})
	var finished: Dictionary = guide.journal().filter(func(e: Dictionary) -> bool: return e.name == "Errand")[0]
	if finished.state != "done" or finished.ending != "It is done." or finished.rewards != PackedStringArray(["10 Scrip"]):
		return "a finished quest reads %s" % [finished]
	guide.quests.append({"name": "Fetch", "var": 10, "start": "", "steps": [
		{"at": PackedInt32Array([1]), "having": 4, "text": "Bring it", "places": [Vector3i.ZERO]}]})
	guide.set_vars({10: 1})
	guide.set_carried([])
	var fetch: Dictionary = guide.journal().filter(func(e: Dictionary) -> bool: return e.name == "Fetch")[0]
	if fetch.state != "active" or fetch.text != "Bring it":
		return "dropping the item finished the quest: %s" % [fetch]
	var billboard: Control = load("res://scripts/ui/quest_card.gd").new()
	add_child(billboard)
	billboard.size = Vector2(1920, 1080)
	billboard.show_quest(finished)
	billboard.show_quest(fetch.merged({"name": "Second", "ending": "", "rewards": PackedStringArray()}, true))
	if billboard.text() != "Errand|It is done.|10 Scrip" or billboard.waiting() != 1:
		return "the quest card reads '%s', %d waiting" % [billboard.text(), billboard.waiting()]
	billboard.close()
	if billboard.quest() != "Second" or billboard.waiting() != 0:
		return "the next card is %s" % billboard.quest()
	billboard.close()
	if billboard.visible or billboard.text() != "":
		return "the quest card stayed up"
	billboard.queue_free()
	# A finished quest has no card on the tracker, even if still pinned.
	var done_tracker: Control = load("res://scripts/ui/tracker_panel.gd").new()
	add_child(done_tracker)
	done_tracker.show_quests(guide.journal(), ["Errand", "Fetch"])
	if done_tracker.lines() != PackedStringArray(["1 Fetch: Bring it (open)"]):
		return "the tracker lists %s" % [done_tracker.lines()]
	done_tracker.queue_free()
	# The level-up card: levels of one skill together are one card, others wait, and what opens is listed.
	var lift: Control = load("res://scripts/ui/level_card.gd").new()
	lift.unlocks = [{"skill": "Fishing", "level": 5, "name": "eel"}, {"skill": "Fishing", "level": 6, "name": "carp"},
		{"skill": "Salvaging", "level": 5, "name": "wire"}]
	add_child(lift)
	lift.size = Vector2(1920, 1080)
	lift.announce("Fishing", 5)
	lift.announce("Salvaging", 5)
	if lift.text() != "Fishing|5|4" or lift.waiting() != 1 or lift.opens() != PackedStringArray(["Level 5: eel"]):
		return "the level card reads '%s', %d waiting, opens %s" % [lift.text(), lift.waiting(), lift.opens()]
	lift.announce("Fishing", 6)
	if lift.text() != "Fishing|6|4" or lift.opens() != PackedStringArray(["Level 5: eel", "Level 6: carp"]) or lift.waiting() != 1:
		return "two levels together read '%s', opens %s" % [lift.text(), lift.opens()]
	if lift.waits_for_click():
		return "a plain level waits for a click"
	lift.dismiss()
	if lift.text() != "Salvaging|5|4" or lift.waiting() != 0:
		return "the next level card is '%s'" % lift.text()
	lift.dismiss()
	lift.announce("Attack", 99)
	if not lift.waits_for_click():
		return "level 99 does not wait for a click"
	lift.dismiss()
	if lift.visible:
		return "the level card stayed up"
	lift.queue_free()
	# Pins travel with the layout and survive a hostile one.
	var Layout: Script = load("res://scripts/ui/layout.gd")
	var kept: Dictionary = Layout.parse(JSON.stringify({"v": 1, "frames": [], "pins": ["A", 3, "B"]}), {"v": 1, "frames": []})
	if kept.get("pins") != ["A", "B"]:
		return "saved pins read %s" % [kept.get("pins")]
	if Layout.parse(JSON.stringify({"v": 1, "frames": [], "pins": "x"}), {"v": 1, "frames": []}).has("pins"):
		return "a bad pins entry was kept"
	book.queue_free()
	panel.queue_free()
	guide.free()
	return ""

## Indoors the walls towards the camera come down; out of doors none do.
func _cutaway() -> Variant:
	var cutaway: GDScript = load("res://scripts/cutaway.gd")
	# A room over tiles 0..5 by 0..3 with a door in the north side.
	var walls := {}
	for x in 6:
		walls[cutaway.edge(x, 0, 2)] = true
		if x != 2:
			walls[cutaway.edge(x, 3, 0)] = true
	for y in 4:
		walls[cutaway.edge(0, y, 1)] = true
		walls[cutaway.edge(5, y, 3)] = true
	var from_south: Dictionary = cutaway.lowered(walls, Vector2i(2, 1), Vector2(0, -1))
	if from_south.size() != 6 or not from_south.has(cutaway.edge(0, 0, 2)) or from_south.has(cutaway.edge(0, 3, 0)):
		return "from the south %s come down" % [from_south.keys()]
	var from_east: Dictionary = cutaway.lowered(walls, Vector2i(2, 1), Vector2(1, 0))
	if from_east.size() != 4 or not from_east.has(cutaway.edge(5, 2, 3)):
		return "from the east %s come down" % [from_east.keys()]
	if not cutaway.lowered(walls, Vector2i(2, 8), Vector2(0, -1)).is_empty():
		return "walls come down for someone outside"
	return ""

## The quest book says what a quest pays and what is still missing for it.
func _quest_pitch() -> Variant:
	var book: Control = load("res://scripts/ui/quest_book.gd").new()
	add_child(book)
	book.set_skills([{"name": "Salvaging", "level": 3}])
	book.show_quests([{"name": "Deed", "giver": "", "state": "new", "log": PackedStringArray(), "text": "Go east",
		"facts": ["Novice", "Short"], "offers": PackedStringArray(["120 Scrip"]),
		"requires": PackedStringArray(["Salvaging 5, to open a drawer", "A strong stomach"])}])
	book.show_quest("Deed")
	var page: PackedStringArray = book.page()
	for wanted: String in ["Novice, Short", "Salvaging 5, to open a drawer (you are 3, 2 to go)", "A strong stomach", "120 Scrip"]:
		if not page.has(wanted):
			return "the page lacks '%s': %s" % [wanted, page]
	book.set_skills([{"name": "Salvaging", "level": 5}])
	if not book.page().has("Salvaging 5, to open a drawer (you have it)"):
		return "after levelling the page reads %s" % [book.page()]
	book.queue_free()
	await get_tree().process_frame
	return ""

## A level set as a goal: what the tracker is told, and when it is over.
func _goals() -> Variant:
	var goals: GDScript = load("res://scripts/ui/goals.gd")
	var skills := [{"name": "Fishing", "level": 6, "xp": 550, "floor": 500, "next": 600}]
	var pins := ["Mara's count", goals.name_of("Fishing", 15), goals.name_of("Fishing", 5), "Whistling 3"]
	var found: Array = goals.entries(pins, skills)
	if found.size() != 1 or found[0].name != "Fishing 15" or found[0].text != "You are 6. 9 levels to go.":
		return "the goals read %s" % [found]
	if not is_equal_approx(found[0].progress, 5.5 / 14.0):
		return "the goal's bar is at %s" % found[0].progress
	if goals.reached(pins, skills) != ["Fishing 5"]:
		return "reached reads %s" % [goals.reached(pins, skills)]
	return ""

## The life record takes its numbers from the vars and keeps the ones not mentioned.
func _life() -> Variant:
	var panel: Control = load("res://scripts/ui/character_panel.gd").new()
	var ids := {"var.record_gathered": 3, "var.record_felled": 4}
	var id_of := func(key: String) -> int: return ids.get(key, 0)
	panel.show_record({3: 41, 4: 2}, id_of)
	panel.show_record({4: 3}, id_of)
	var read := [panel.recorded("var.record_gathered"), panel.recorded("var.record_felled"), panel.recorded("var.record_made")]
	panel.free()
	if read != ["41", "3", "0"]:
		return "the life record reads %s" % [read]
	return ""

## What is sent as automatic is what is marked and on the bar, in the bar's order.
func _auto_bar() -> Variant:
	var state: RefCounted = load("res://scripts/ui/ability_state.gd").new()
	state.list = [{"id": 7, "key": "a", "skill": "Strength", "level": 1, "cost": 0},
		{"id": 8, "key": "b", "skill": "Strength", "level": 1, "cost": 0},
		{"id": 9, "key": "c", "skill": "Strength", "level": 1, "cost": 0}]
	var bar: Control = load("res://scripts/ui/ability_bar.gd").new(state)
	bar.slots = ["c", "", "a", "b"]
	bar.auto = ["a", "c", "gone"]
	var ids: PackedInt64Array = bar.auto_ids()
	bar.free()
	if ids != PackedInt64Array([9, 7]):
		return "the bar would send %s as automatic" % [ids]
	return ""

## Whoever we are fighting has a ring under them, and only while we are.
func _target_ring() -> Variant:
	var view: Node3D = load("res://scripts/entity_view.gd").new()
	var before: bool = view.ringed()
	view._tag = Label3D.new()
	view.add_child(view._tag)
	view.set_targeted(true)
	var during: bool = view.ringed()
	view.set_targeted(false)
	var after: bool = view.ringed()
	view.free()
	if before or not during or after:
		return "the target ring was %s before, %s during and %s after a fight" % [before, during, after]
	return ""

## On the minimap a quest mark wins over a bank, a bank over a shop, and most people are a dot.
func _map_badges() -> Variant:
	var minimap: GDScript = load("res://scripts/minimap.gd")
	var got := [minimap.badge_of("!", ["Bank"]), minimap.badge_of("", ["Bank", "Trade"]),
		minimap.badge_of("", ["Trade", "Talk to"]), minimap.badge_of("", ["Talk to"])]
	if got != ["!", "bank", "shop", ""]:
		return "the minimap badges are %s" % [got]
	return ""

## The dialogue box sits bottom centre, and steps aside for the message log: right of it, or above where that is too narrow.
func _dialogue_spots() -> Variant:
	var box: GDScript = load("res://scripts/ui/dialogue_panel.gd")
	var size := Vector2(520, 160)
	var log := Rect2(0, 460, 620, 260)
	var got := [box.spot(size, Vector2(1920, 1080), 80.0, Rect2(0, 700, 460, 380)),
		box.spot(size, Vector2(1280, 720), 80.0, log),
		box.spot(size, Vector2(1000, 720), 80.0, log),
		box.spot(size, Vector2(1280, 720), 80.0, Rect2())]
	var gap: float = load("res://scripts/ui/ui_theme.gd").GAP
	if got != [Vector2(700, 840), Vector2(620 + gap, 480), Vector2(240, 300 - gap), Vector2(380, 480)]:
		return "the dialogue box went to %s" % [got]
	return ""

## A ladder says nothing about the session until XP has come in, then the pace and the wait.
func _session_pace() -> Variant:
	var panel: Control = load("res://scripts/ui/skills_panel.gd").new()
	var row := func(xp: int) -> Dictionary:
		return {"name": "Fishing", "level": 5, "max": 99, "xp": xp, "floor": 388, "next": 512}
	panel.note_gains([row.call(400)], 1000)
	var said := [panel.session_text(row.call(400), 1000)]
	panel.note_gains([row.call(450)], 60000)
	panel.note_gains([row.call(472)], 420000)
	said.append(panel.session_text(row.call(472), 60000 + 720000))
	panel.free()
	if said != ["", "This session: +72 XP\n360 XP an hour\nLevel 6 in about 7 min"]:
		return "the session reads %s" % [said]
	return ""

## Every quality preset can follow every other and leaves nothing behind, and lamp shadows follow you instead of piling up.
func _quality() -> Variant:
	var Quality: GDScript = load("res://scripts/quality.gd")
	for name: String in Quality.PRESETS:
		if Quality.preset_of(Quality.PRESETS[name]) != name:
			return "the %s preset is called %s" % [name, Quality.preset_of(Quality.PRESETS[name])]
	var old: Dictionary = Quality.clean({"shadows": false})
	if old.sun_shadows != 0 or Quality.preset_of(Quality.clean({})) != "High":
		return "an old settings file became %s" % [old]
	if Quality.clean({"aa": 99, "bloom": "lots"}).aa != 2 or Quality.clean({"bloom": "lots"}).bloom != 1:
		return "a settings file got past the levels"
	var env := Environment.new()
	env.ssao_enabled = true
	env.glow_enabled = true
	var sun := DirectionalLight3D.new()
	sun.shadow_enabled = true
	var view := SubViewport.new()
	add_child(view)
	var quality: Node = Quality.new()
	view.add_child(quality)
	quality.set_process(false)
	quality.attach(env, sun)
	var puddle: Shader = load("res://models/town/puddle.gdshader")
	var state := func() -> Array:
		var out := [puddle.code, view.msaa_3d, view.scaling_3d_scale]
		for property: String in quality._env_built:
			out.append(env.get(property))
		for property: String in quality._sun_built:
			out.append(sun.get(property))
		return out
	quality.choose(Quality.PRESETS.High)
	var high: Array = state.call()
	for name: String in ["Ultra", "Low", "Ultra", "Medium"]:
		quality.choose(Quality.PRESETS[name])
	quality.choose(Quality.PRESETS.High)
	if state.call() != high:
		return "High after the other presets is not High: %s, was %s" % [state.call(), high]
	quality.flip()
	if Quality.preset_of(quality.values) != "Ultra" or Quality.preset_of(quality.chosen) != "High":
		return "F10 went to %s" % Quality.preset_of(quality.values)
	quality.flip()
	if quality.values != quality.chosen or state.call() != high:
		return "F10 did not come back"
	var street := Node3D.new()
	view.add_child(street)
	for i in 30:
		var lamp := OmniLight3D.new()
		lamp.position.x = i * 3.0
		street.add_child(lamp)
	var lit := func() -> int:
		return street.get_children().filter(func(l: OmniLight3D) -> bool: return l.shadow_enabled).size()
	var few: Dictionary = Quality.PRESETS.High.duplicate()
	few.lamp_shadows = 1
	quality.choose(few)
	for at: float in [0.0, 30.0, 60.0, 87.0]:
		quality.choose_lamps(street, Vector3(at, 0, 0))
		if lit.call() != 4:
			return "%s lamps cast shadows after walking to %s, with Few" % [lit.call(), at]
	quality.choose(Quality.PRESETS.High)
	quality.choose_lamps(street, Vector3.ZERO)
	if lit.call() != 0:
		return "%s lamps still cast shadows with them off" % lit.call()
	view.queue_free()
	sun.free()
	return ""

## The Graphics page shows what it is told and says what is picked, and a settings file cannot set nonsense.
func _graphics_page() -> Variant:
	var prefs: GDScript = load("res://scripts/ui/display_prefs.gd")
	if [prefs.clean("frame_cap", -5), prefs.clean("camera_speed", 9000), prefs.clean("vsync", 0), prefs.clean("controls", 9)] != [0, 300, false, 2]:
		return "a settings file got past the limits"
	var panel: Control = load("res://scripts/ui/options_panel.gd").new()
	var heard := []
	panel.graphics_changed.connect(func(name: String, value: Variant) -> void: heard.append([name, value]))
	panel.show_graphics({"fullscreen": false, "vsync": false, "frame_cap": 120, "camera_speed": 150, "see_through": true, "controls": 2,
		"volume": 40, "air_volume": 0, "fight_volume": 60})
	if panel.graphics_control("volume").value != 40 or panel.graphics_control("air_volume").value != 0 or not heard.is_empty():
		return "the sound sliders show %s and %s, and said %s" % [panel.graphics_control("volume").value, panel.graphics_control("air_volume").value, heard]
	var shown := [panel.graphics_control("vsync").button_pressed, panel.graphics_control("frame_cap").selected,
		panel.graphics_control("camera_speed").value]
	if panel.graphics_control("controls").selected != 2:
		return "the controls setting is not shown"
	var quiet := heard.is_empty()
	panel.graphics_control("vsync").button_pressed = true
	var picked := []
	panel.quality_picked.connect(func(levels: Dictionary) -> void: picked.append(levels))
	panel.show_quality(panel.Quality.PRESETS.Low)
	var silent: bool = picked.is_empty() and panel.preset_button("Low").button_pressed
	panel.preset_button("Ultra").pressed.emit()
	var bloom: OptionButton = panel.effect_control("bloom")
	bloom.select(0)
	bloom.item_selected.emit(0)
	var custom: bool = panel._custom.visible and not panel.preset_button("Ultra").button_pressed
	panel.free()
	if shown != [false, 3, 150.0] or not quiet or heard != [["vsync", true]]:
		return "the Graphics page showed %s and said %s" % [shown, heard]
	if not silent or picked.size() != 2 or picked[0].bounce != 1 or picked[1].bloom != 0 or picked[1].bounce != 1 or not custom:
		return "presets and effects said %s, custom shown %s" % [picked, custom]
	return ""

## On the world map north is up and east is right.
func _map_points() -> Variant:
	var map: GDScript = load("res://scripts/ui/world_map.gd")
	var box := Vector2(400, 200)
	var got := [map.on_sheet(Vector2(100, 50), Vector2(100, 50), 2.0, box),
		map.on_sheet(Vector2(110, 50), Vector2(100, 50), 2.0, box), map.on_sheet(Vector2(100, 60), Vector2(100, 50), 2.0, box)]
	if got != [Vector2(200, 100), Vector2(220, 100), Vector2(200, 80)]:
		return "the world map put them at %s" % [got]
	return ""

## A bank search matches part of a name, whatever the case, and an empty one matches everything.
func _bank_search() -> Variant:
	var bank: GDScript = load("res://scripts/ui/bank_panel.gd")
	var bag: GDScript = load("res://scripts/ui/inventory_panel.gd")
	var got := [bag.matches("Scrap steel", "STE"), bag.matches("Scrap steel", "  "), bag.matches("Copper wire", "steel")]
	if got != [true, true, false]:
		return "a bank search answered %s" % [got]
	var panel: Control = bank.new(null)
	(Engine.get_main_loop() as SceneTree).root.add_child(panel)
	panel.visible = true
	panel.search.grab_focus()
	var held: bool = panel.search.has_focus()
	var click := InputEventMouseButton.new()
	click.button_index = MOUSE_BUTTON_LEFT
	click.pressed = true
	click.position = Vector2(-500, -500)
	panel.search._input(click)
	var kept: bool = panel.search.has_focus()
	panel.free()
	return "" if held and not kept else "the bank search held %s and after a click elsewhere %s" % [held, kept]

## Stops that are close on the line are moved apart on the departures map, and ones that are not stay put.
func _stop_spacing() -> Variant:
	var board: GDScript = load("res://scripts/ui/departures_panel.gd")
	var got := [board.spread(PackedFloat32Array([50, 55, 400]), 46.0, 50.0, 430.0),
		board.spread(PackedFloat32Array([50, 425, 430]), 46.0, 50.0, 430.0),
		board.spread(PackedFloat32Array([50, 240, 430]), 46.0, 50.0, 430.0)]
	var wanted := [PackedFloat32Array([50, 96, 400]), PackedFloat32Array([50, 384, 430]), PackedFloat32Array([50, 240, 430])]
	return "" if got == wanted else "departure stops were spread as %s" % [got]

## Skills' blurbs, pictures and work pointers come from content, as the world loads it.
func _load_skills() -> Variant:
	var library: RefCounted = ClassDB.instantiate("ContentLibrary")
	if not library.load(ProjectSettings.globalize_path("res://").path_join("../content")):
		return "content: %s" % library.last_error()
	var book: GDScript = load("res://scripts/ui/skill_book.gd")
	var icons: GDScript = load("res://scripts/ui/skill_icon.gd")
	var cursors: GDScript = load("res://scripts/cursors.gd")
	var foraging := {"name": "Foraging", "about": "Pick what grows.", "icon": "", "gather": "Forage", "make": "Dry"}
	book.use_list([foraging])
	var added: Control = icons.new("Foraging")
	var got := [book.about("Foraging"), added.art(), cursors.kind_of("Forage"), cursors.kind_of("Dry")]
	added.free()
	if got != ["Pick what grows.", icons.PLAIN, "work", "work"]:
		return "a skill from data alone shows %s" % [got]
	book.load_from(library)
	for skill: Dictionary in library.skills():
		var icon: Control = icons.new(skill.name)
		var art: String = icon.art()
		icon.free()
		if art == icons.PLAIN:
			return "%s names no drawn picture: '%s'" % [skill.name, skill.icon]
		for verb: String in [skill.gather, skill.make]:
			if not verb.is_empty() and cursors.kind_of(verb) != "work":
				return "%s does not show the work pointer" % verb
	return ""

## The pointer says what a click would do, and every picture it can show has something drawn beside the arrow.
func _cursor_kinds() -> Variant:
	var cursors: GDScript = load("res://scripts/cursors.gd")
	var got := ["Attack", "Talk to", "Pick up", "Salvage", "Examine"].map(func(verb: String) -> String: return cursors.kind_of(verb))
	if got != ["fight", "talk", "take", "work", ""]:
		return "the pointer showed %s" % [got]
	for kind: String in cursors.BADGES:
		if cursors.picture(kind).get_data() == cursors.picture("").get_data():
			return "the %s pointer is the plain arrow" % kind
	return ""

## Who wears a quest mark, as the quest moves along.
func _quest_marks() -> Variant:
	var guide: Node3D = load("res://scripts/quest_guide.gd").new()
	guide.quests = [{"var": 9, "npc": 4, "steps": [
		{"at": [1], "having": 7, "npc": 4, "text": "", "places": []},
		{"at": [1], "having": 0, "npc": 0, "text": "", "places": []},
		{"at": [2], "having": 0, "npc": 5, "text": "", "places": []}]}]
	var seen := [guide.marks()]
	guide.set_vars({9: 1})
	seen.append(guide.marks())
	guide.set_carried([{"item": 7}])
	seen.append(guide.marks())
	guide.set_vars({9: 2})
	seen.append(guide.marks())
	guide.set_vars({9: 3})
	seen.append(guide.marks())
	guide.quests = [{"var": 3, "npc": 6, "name": "Weld", "requires": PackedStringArray(["Fabrication 10, for the door"]), "steps": []}]
	var held := []
	for level: int in [4, 10]:
		guide.set_skills([{"name": "Fabrication", "level": level}])
		held.append(guide.blocked())
	guide.free()
	if held != [{6: "Weld needs Fabrication 10 (you are 4)"}, {}]:
		return "the grey marks went %s" % [held]
	if seen != [{4: "!"}, {}, {4: "?"}, {5: "?"}, {}]:
		return "the marks went %s" % [seen]
	return ""

## The skills window and the XP drops.
func _skills() -> Variant:
	var panel: Control = load("res://scripts/ui/skills_panel.gd").new()
	add_child(panel)
	panel.size = Vector2(212, 368)
	var row := func(name: String, level: int, xp: int, floor_xp: int, next: int) -> Dictionary:
		return {"name": name, "level": level, "max": 99, "xp": xp, "floor": floor_xp, "next": next}
	panel.show_skills([row.call("Salvaging", 5, 450, 388, 512), row.call("Fishing", 1, 0, 0, 83)])
	await get_tree().process_frame
	if panel.level_of("Salvaging") != 5 or panel.total() != 6:
		return "skills show %d and a total of %d" % [panel.level_of("Salvaging"), panel.total()]
	var shown := [panel.level_text("Salvaging"), panel.left_text("Salvaging"), panel.total_text()]
	if shown != ["5", "To next level: 62 XP", "6"]:
		return "skills read %s" % [shown]
	if not is_equal_approx(panel.progress_of("Salvaging"), 0.5) or panel.progress_of("Fishing") != 0.0:
		return "progress is %s and %s" % [panel.progress_of("Salvaging"), panel.progress_of("Fishing")]
	var low: Color = panel.bar_color(0.0)
	var high: Color = panel.bar_color(1.0)
	if low.r <= low.g or high.g <= high.r:
		return "the bar goes from %s to %s" % [low, high]
	if panel.tip_of("Salvaging") != "Salvaging
Pull useful metal and parts out of what was thrown away.
XP: 450
Next level at: 512
To go: 62":
		return "the tip reads %s" % panel.tip_of("Salvaging")
	panel.show_skills([row.call("Salvaging", 99, 14000000, 13034431, 0)])
	if panel.tip_of("Salvaging") != "Salvaging
Pull useful metal and parts out of what was thrown away.
XP: 14,000,000" or panel.total() != 99:
		return "at the top the tip reads %s" % panel.tip_of("Salvaging")
	if panel.left_text("Salvaging") != "Max level" or panel.progress_of("Salvaging") != 1.0:
		return "at the top: %s, %s" % [panel.left_text("Salvaging"), panel.progress_of("Salvaging")]
	if panel.health_text() != "-":
		return "health reads %s before it is told" % panel.health_text()
	panel.show_health(40, 100)
	panel.show_skills([row.call("Salvaging", 5, 450, 388, 512)])
	if panel.health_text() != "40/100":
		return "health reads %s" % panel.health_text()
	panel.unlocks = [{"skill": "Salvaging", "level": 1, "name": "scrap"}, {"skill": "Salvaging", "level": 5, "name": "wire"},
		{"skill": "Salvaging", "level": 15, "name": "spring steel"}, {"skill": "Fishing", "level": 5, "name": "eel"}]
	panel.open_ladder("Salvaging")
	var rungs: Array = panel.ladder_lines()
	if rungs != ["1 scrap", "5 wire", "15 spring steel (10 levels to go)", "99 Mastery (94 levels to go)"]:
		return "the ladder reads %s" % [rungs]
	panel.show_skills([row.call("Salvaging", 15, 2500, 2411, 2746)])
	if panel.ladder_lines() != ["1 scrap", "5 wire", "15 spring steel", "99 Mastery (84 levels to go)"]:
		return "after levelling the ladder reads %s" % [panel.ladder_lines()]
	panel.close_ladder()
	if not panel.ladder_lines().is_empty():
		return "the ladder stayed open"
	panel.queue_free()
	var drops: Control = load("res://scripts/ui/xp_drops.gd").new()
	add_child(drops)
	drops.set_skills([row.call("Salvaging", 5, 450, 388, 512)])
	drops.add("Salvaging", 15)
	drops.add("Fishing", 22)
	drops.add("Salvaging", 15)
	if drops.texts() != ["Salvaging +30", "Fishing +22"]:
		return "drops read %s" % [drops.texts()]
	var ring: Dictionary = drops.ring_of("Salvaging")
	if ring.level != "5" or not is_equal_approx(ring.progress, 0.5):
		return "the Salvaging ring reads %s" % [ring]
	if drops.ring_of("Fishing").level != "":
		return "an unknown skill's ring reads %s" % [drops.ring_of("Fishing")]
	drops.set_skills([row.call("Fishing", 2, 100, 83, 174)])
	if drops.ring_of("Fishing").level != "2":
		return "the ring did not follow the skills: %s" % [drops.ring_of("Fishing")]
	await get_tree().create_timer(drops.GLIDE * 0.3).timeout
	if drops.gliding() != 3:
		return "%d gains floating, not 3" % drops.gliding()
	await get_tree().create_timer(drops.RING_SECONDS + 0.3).timeout
	if not drops.texts().is_empty():
		return "drops stayed: %s" % [drops.texts()]
	drops.queue_free()

	# The abilities book: tabs by style, a grid, the detail of the one pointed at.
	var shared: RefCounted = load("res://scripts/ui/ability_state.gd").new()
	var def := func(id: int, key: String, name: String, skill: String, level: int, kind := "Basic") -> Dictionary:
		return {"id": id, "key": key, "name": name, "description": "Does it.", "kind": kind, "skill": skill,
			"level": level, "cooldown": 3.0, "cost": 0, "targeted": false, "charge": 20}
	shared.list = [def.call(1, "ability.jab", "Jab", "Attack", 1), def.call(2, "ability.one_two", "One-two", "Attack", 10),
		def.call(3, "ability.brace", "Brace", "Defence", 5), def.call(4, "ability.clamp", "Clamp", "", 1, "Implant")]
	var book: Control = load("res://scripts/ui/ability_book.gd").new(shared)
	add_child(book)
	book.size = Vector2(212, 328)
	shared.set_levels({"Attack": 1, "Defence": 1})
	await get_tree().process_frame
	if book.tabs() != ["Attack", "Defence", "Implants"] or book.current_tab() != "Attack":
		return "the book's tabs are %s on %s" % [book.tabs(), book.current_tab()]
	for key: String in ["ability.jab", "ability.one_two", "ability.clamp"]:
		if not book.keys_shown().has(key):
			return "the book lists %s, not %s" % [book.keys_shown(), key]
	book.show_ability("ability.clamp")
	if book.current_tab() != "Implants":
		return "the book is on %s after showing an implant" % book.current_tab()
	book.select_tab("Attack")
	var tip: String = book.tooltip("ability.one_two")
	if not tip.begins_with("One-two") or "Needs Attack 10." not in tip:
		return "pointing at One-two says %s" % tip
	book.queue_free()
	var markup_problem: String = load("res://scripts/markup.gd").check()
	if not markup_problem.is_empty():
		return markup_problem
	var vitals: Control = load("res://scripts/ui/ability_bar.gd").new(load("res://scripts/ui/ability_state.gd").new())
	vitals.size = Vector2(500.0, 76.0)
	add_child(vitals)
	vitals._arrange()
	vitals.set_health(62, 100)
	if vitals.vitals_text() != "62 0%":
		return "the vitals read '%s'" % vitals.vitals_text()
	vitals.set_fitted(true)
	if vitals.vitals_text() != "62 0% 100%" or "62 / 100" not in vitals._get_tooltip(vitals.vitals()[0][1].get_center()):
		return "with an implant the vitals read '%s'" % vitals.vitals_text()
	# The same gap above the bars as below the slots.
	var last_cell: Control = vitals._cells[11]
	var below: float = vitals.size.y - (last_cell.position.y + last_cell.size.y - vitals.BOX_MARGIN)
	if absf(vitals.vitals()[0][1].position.y - below) > 1.0 or vitals.vitals()[0][1].position.y != vitals.INSET + floorf((vitals.size.y - vitals.INSET * 2.0 - vitals.VITALS - 4.0 + vitals.BOX_MARGIN * 2.0 - last_cell.size.y) / 2.0):
		return "the bar's gaps differ: %s above, %s below" % [vitals.vitals()[0][1].position.y, below]
	# The padlock ends the strip: clear of the bars, it reports a click and says what it would do.
	var pad: Rect2 = vitals.lock_global_rect()
	if pad.size.x <= 0.0 or vitals.vitals().any(func(bar: Array) -> bool: return bar[1].intersects(vitals.lock_rect())):
		return "the padlock is %s, among the bars %s" % [pad, vitals.vitals()]
	var presses := [0]
	vitals.lock_pressed.connect(func() -> void: presses[0] += 1)
	_button(pad.get_center(), true)
	_button(pad.get_center(), false)
	var says := func() -> Array: return vitals.tip_at(pad.get_center()).map(func(part: Array) -> String: return part[0])
	if presses[0] != 1 or says.call() != ["Lock ", "interface and bar (Ctrl+L)"]:
		return "the padlock: %d presses, says %s" % [presses[0], says.call()]
	vitals.set_locked(true)
	if says.call() != ["Unlock ", "interface and bar (Ctrl+L)"]:
		return "the shut padlock says %s" % [says.call()]
	# Locked, the abilities stay where they are.
	vitals.slots[0] = "strike"
	vitals.remove(0)
	vitals.place("dash", 1)
	if vitals.slots[0] != "strike" or vitals.slots[1] != "" or vitals._can_drop(Vector2.ZERO, {"ability": "dash"}):
		return "a locked bar changed: %s" % [vitals.slots]
	vitals.set_locked(false)
	if not vitals._can_drop(Vector2.ZERO, {"ability": "dash"}):
		return "an unlocked bar will not take a drop"
	vitals.queue_free()
	var dial: Control = load("res://scripts/minimap.gd").new()
	dial.size = Vector2(200.0, 200.0)
	add_child(dial)
	dial._arrange()
	var clock := RegEx.create_from_string("^[0-2][0-9]:[0-5][0-9]$")
	if clock.search(dial.clock_text()) == null:
		return "the minimap clock reads '%s'" % dial.clock_text()
	if dial._atlas.tooltip_text.is_empty() or dial._atlas.position.y <= dial._compass.position.y \
			or dial._clock.position.y <= dial._orb.position.y:
		return "the world map button or clock is out of place: %s, %s" % [dial._atlas.position, dial._clock.position]
	dial.queue_free()
	return await _notices()

## The health bar over a fighter and the numbers that rise from a hit.
func _fighting() -> Variant:
	var view: Node3D = load("res://scripts/entity_view.gd").new()
	add_child(view)
	view.setup(7, false, "Dog")
	if view.health_bar() != -1.0:
		return "a bar shows over someone unhurt"
	view.set_health(30, 40)
	if not is_equal_approx(view.health_bar(), 0.75):
		return "the bar reads %s, not 0.75" % view.health_bar()
	view.show_hit(12)
	view.show_hit(0, "miss")
	view.show_hit(5, "guarded")
	view.show_hit(9, "sure")
	view.show_hit(3, "over_time")
	view.show_hit(0, "parried")
	if view.hit_count() != 6:
		return "%d hit numbers, not 6" % view.hit_count()
	var looks := []
	for kind in ["hit", "miss", "guarded", "sure", "over_time", "parried"]:
		looks.append(view.hit_look(7, kind))
	var texts := looks.map(func(l: Array) -> String: return l[0])
	if texts != ["7", "-", "7", "7", "7", "7"]:
		return "hit kinds read as %s" % [texts]
	var colours := looks.map(func(l: Array) -> Color: return l[1])
	for i in colours.size():
		if colours.count(colours[i]) != 1:
			return "two kinds of hit share a colour: %s" % [colours]
	await get_tree().create_timer(view.HIT_SECONDS + 0.3).timeout
	if view.hit_count() != 0:
		return "%d hit numbers stayed" % view.hit_count()
	view.queue_free()
	var dog: Node3D = load("res://scripts/entity_view.gd").new()
	add_child(dog)
	dog.setup(8, false, "Feral dog", "neon/machines/hound.tscn")
	if dog.bounds().size.y > 1.0:
		return "the dog is as tall as a person: %s" % dog.bounds().size
	dog.set_motion(2)
	if dog.clip() != "Run":
		return "the dog runs as '%s'" % dog.clip()
	dog.attack(Vector3(0.0, 0.0, 5.0))
	await get_tree().create_timer(0.07).timeout
	if dog.jolt_distance() <= 0.01:
		return "a swing does not move the body"
	await get_tree().create_timer(0.5).timeout
	if dog.jolt_distance() > 0.001:
		return "the body stayed %s out of place" % dog.jolt_distance()
	dog.queue_free()
	return ""

## Notices over the action area: they stack to three, repeat as one, and fade.
func _notices() -> Variant:
	var notices: Control = load("res://scripts/ui/notice.gd").new()
	add_child(notices)
	for text in ["One.", "Two.", "Two.", "Three.", "Four."]:
		notices.show_text(text)
	if notices.texts() != ["Two.", "Three.", "Four."]:
		return "notices read %s" % [notices.texts()]
	var long := "word ".repeat(40)
	notices.show_text(long)
	var shown: Control = notices._stack.get_child(notices._stack.get_child_count() - 1)
	await get_tree().process_frame
	await get_tree().process_frame
	if shown.size.x > notices.WIDTH + 2.0 * 40.0 or shown.get_global_rect().end.y > get_viewport().get_visible_rect().size.y:
		return "a long notice is %s" % [shown.get_global_rect()]
	if notices.seconds_for("x") != notices.SECONDS or notices.seconds_for("x".repeat(80)) <= notices.SECONDS:
		return "durations are %s, %s" % [notices.seconds_for("x"), notices.seconds_for("x".repeat(80))]
	await get_tree().create_timer(notices.seconds_for(long) + notices.FADE + 0.3).timeout
	if not notices.texts().is_empty():
		return "notices stayed: %s" % [notices.texts()]
	# No notice is drawn over another: up out of the way, or down when the top of the screen is.
	var there: Array[Rect2] = [Rect2(100, 60, 200, 30), Rect2(100, 26, 200, 30)]
	for at: Rect2 in [Rect2(120, 70, 100, 30), Rect2(120, 200, 100, 30)]:
		var put: Rect2 = notices.clear_of(at, there)
		if put.position.y < 0.0 or there.any(func(r: Rect2) -> bool: return r.intersects(put)):
			return "a notice at %s is put at %s, over another" % [at, put]
	notices.queue_free()
	return await _floating_notices()

## A notice about a thing in the world floats over it and follows it; one about nothing stacks below.
func _floating_notices() -> Variant:
	var camera := Camera3D.new()
	add_child(camera)
	camera.look_at_from_position(Vector3(0.0, 3.0, 6.0), Vector3(0.0, 0.5, 0.0))
	var notices: Control = load("res://scripts/ui/notice.gd").new()
	notices.camera = camera
	add_child(notices)
	var spot := [Vector3(0.0, 0.4, 0.0)]
	notices.show_text("The fish have gone.", false, func() -> Variant: return spot[0])
	notices.show_text("Level gained.")
	await get_tree().process_frame
	var found: Array = notices.floating()
	if found.size() != 1 or notices.texts().size() != 2:
		return "floating %s, all %s" % [found, notices.texts()]
	var home: Vector2 = camera.unproject_position(spot[0])
	var at: Vector2 = found[0][1]
	if absf(at.x - home.x) > 2.0 or at.y >= home.y:
		return "the notice sits at %s, not above %s" % [at, home]
	# A second line about the same thing stacks clear of the first, with the older one above.
	notices.show_text("The water is still.", false, func() -> Variant: return spot[0])
	await get_tree().process_frame
	var two: Array = notices.floating()
	if two.size() != 2 or two[0][1].y > two[1][1].y - 20.0:
		return "two notices over one thing sit at %s" % [two]
	notices.show_text("The fish have gone.", false, func() -> Variant: return spot[0])
	await get_tree().process_frame
	spot[0] = Vector3(1.5, 0.4, 0.0)
	await get_tree().process_frame
	await get_tree().process_frame
	var moved: Vector2 = notices.floating()[0][1]
	if moved.x <= at.x + 5.0:
		return "the notice did not follow: %s then %s" % [at, moved]
	spot[0] = null
	await get_tree().process_frame
	if not notices.floating().is_empty():
		return "a notice stayed over something that is gone"
	# One whose time ran out since the last frame, when the next message comes.
	for held: Dictionary in notices._over:
		held.panel.free()
	notices.show_text("The tide is out.")
	if notices.texts().back() == null or not notices.texts().has("The tide is out."):
		return "after a notice ended there are %s" % [notices.texts()]
	notices.queue_free()
	camera.queue_free()
	return _quest_guide()

## The quest marker picks the step that fits the var and what is carried, and the way there from this level.
func _quest_guide() -> Variant:
	var guide: Node3D = load("res://scripts/quest_guide.gd").new()
	guide.quests = [{"name": "Q", "var": 7, "steps": [
		{"at": PackedInt32Array([1, 2]), "having": 5, "text": "Return", "places": [Vector3i(1, 1, 0), Vector3i(2, 2, -1)]},
		{"at": PackedInt32Array([1]), "having": 0, "text": "Fetch", "places": [Vector3i(3, 3, -1), Vector3i(4, 4, 0)]},
	]}]
	if not guide.objective(0).is_empty():
		return "a marker with nothing started"
	guide.set_vars({7: 1})
	if guide.objective(0) != {"tile": Vector2i(4, 4), "level": 0, "text": "Fetch"}:
		return "from the street: %s" % [guide.objective(0)]
	if guide.objective(-1).tile != Vector2i(3, 3) or guide.objective(2).tile != Vector2i(3, 3):
		return "below and above: %s, %s" % [guide.objective(-1), guide.objective(2)]
	guide.set_carried([{"slot": 0, "item": 5, "count": 1}])
	if guide.objective(0).text != "Return":
		return "carrying: %s" % [guide.objective(0)]
	guide.set_vars({7: 4})
	if not guide.objective(0).is_empty():
		return "a marker after the end"
	guide.free()
	return ""

## The dialogue window: a line, choices, and what clicks and keys ask for.
func _dialogue() -> Variant:
	var panel: Control = load("res://scripts/ui/dialogue_panel.gd").new()
	add_child(panel)
	var asked := []
	panel.continued.connect(func(seq: int) -> void: asked.append(["on", seq]))
	panel.chose.connect(func(seq: int, option: int) -> void: asked.append(["pick", seq, option]))
	panel.dismissed.connect(func() -> void: asked.append(["close"]))
	if panel.visible or panel.key(KEY_SPACE) or panel.key(KEY_1):
		return "a closed dialogue takes keys"
	panel.show_line("Mara", "characters/worker.tscn", 7, "Forty-one.")
	await get_tree().process_frame
	if not panel.visible or panel.speaker() != "Mara" or panel.line() != "Forty-one." or not panel.choices().is_empty():
		return "a line shows as %s '%s' %s" % [panel.speaker(), panel.line(), panel.choices()]
	if not panel.has_face():
		return "there is no face"
	if panel.key(KEY_1) or not panel.key(KEY_SPACE) or asked != [["on", 7]]:
		return "Space on a line asked %s" % [asked]
	asked.clear()
	var click := InputEventMouseButton.new()
	click.button_index = MOUSE_BUTTON_LEFT
	click.pressed = true
	panel._gui_input(click)
	if asked != [["on", 7]]:
		return "clicking a line asked %s" % [asked]
	asked.clear()
	panel.show_choices("Mara", "characters/worker.tscn", 8, PackedStringArray(["One?", "Two?", "Three?"]))
	await get_tree().process_frame
	if panel.choices() != PackedStringArray(["1. One?", "2. Two?", "3. Three?"]) or panel.line() != "":
		return "choices show as %s '%s'" % [panel.choices(), panel.line()]
	panel._gui_input(click)
	if panel.key(KEY_SPACE) or panel.key(KEY_4) or not asked.is_empty():
		return "choices were answered by %s" % [asked]
	if not panel.key(KEY_2) or not panel.key(KEY_KP_3):
		return "number keys did nothing"
	panel.choice_button(0).pressed.emit()
	if asked != [["pick", 8, 1], ["pick", 8, 2], ["pick", 8, 0]]:
		return "choosing asked %s" % [asked]
	asked.clear()
	# A locked choice shows its reason, cannot be taken by click or key, and says why instead.
	var refusals := []
	panel.refused.connect(func(why: String) -> void: refusals.append(why))
	panel.show_choices("Mara", "characters/worker.tscn", 10, PackedStringArray(["Open", "Shut", "Wait"]),
			PackedStringArray(["", "Needs a key.", ""]))
	await get_tree().process_frame
	if panel.choices() != PackedStringArray(["1. Open", "2. Shut  (Needs a key.)", "3. Wait"]):
		return "a locked choice shows as %s" % [panel.choices()]
	if panel.choice_button(1).get_theme_color(&"font_color") == panel.choice_button(0).get_theme_color(&"font_color"):
		return "a locked choice is not dimmed"
	panel.choice_button(1).pressed.emit()
	panel.key(KEY_2)
	if not asked.is_empty() or refusals != ["Needs a key.", "Needs a key."]:
		return "a locked choice asked %s and refused %s" % [asked, refusals]
	if not panel.key(KEY_3) or asked != [["pick", 10, 2]]:
		return "the choice after a locked one asked %s" % [asked]
	asked.clear()
	panel.close_button.pressed.emit()
	if panel.visible or asked != [["close"]]:
		return "the cross asked %s" % [asked]
	# Five long choices still fit the smallest screen we aim for.
	get_tree().root.size = Vector2i(1024, 640)
	panel.pin()
	var long := "A rather long thing to say, long enough that it has to be wrapped onto a second line of its own."
	panel.show_choices("Mara", "characters/worker.tscn", 9, PackedStringArray([long, long, long, long, long]))
	for i in 3:
		await get_tree().process_frame
	var screen := Rect2(Vector2.ZERO, Vector2(1024, 640))
	if not screen.encloses(panel.get_global_rect()):
		return "five long choices cover %s" % panel.get_global_rect()
	# Going back and forth between lines and choices, it stays on the bottom edge and shrinks back for a line.
	var edges := []
	var heights := []
	for step in 6:
		if step % 2 == 0:
			panel.show_line("Mara", "characters/worker.tscn", step, "Forty-one.")
		else:
			panel.show_choices("Mara", "characters/worker.tscn", step, PackedStringArray(["One?", "Two?", "Three?"]))
		for i in 3:
			await get_tree().process_frame
		edges.append(roundi(panel.get_global_rect().end.y))
		heights.append(roundi(panel.size.y))
	if edges.count(640 - 8) != edges.size():
		return "the dialogue's bottom edge wanders: %s" % [edges]
	if heights[0] >= heights[1] or heights[2] != heights[0] or heights[4] != heights[0]:
		return "the dialogue does not shrink back: %s" % [heights]
	# Pinned higher, it keeps its height and its foot where it was told.
	panel.pin(98)
	for i in 2:
		await get_tree().process_frame
	if roundi(panel.get_global_rect().end.y) != 640 - 98:
		return "the dialogue is not 98 px up: ends at %s" % panel.get_global_rect().end.y
	if roundi(panel.size.y) != heights[5]:
		return "pinning the dialogue higher changed its height: %s" % panel.size.y
	get_tree().root.size = Vector2i(SCREEN)
	panel.queue_free()
	return ""

## Names over the world, shared vegetation meshes, the close button, the shade over a window and the run orb.
func _parts() -> Variant:
	# Words over the world are the same size in pixels however tall the window is.
	var label: Label3D = load("res://scripts/overhead_label.gd").new()
	add_child(label)
	for tall: int in [720, 1080, 640]:
		get_tree().root.size = Vector2i(1280, tall)
		await get_tree().process_frame
		if not is_equal_approx(label.pixel_size * tall, 0.648):
			return "at %d px tall a name has pixel size %f" % [tall, label.pixel_size]
	label.queue_free()
	get_tree().root.size = Vector2i(SCREEN)

	# Two of the same plant are drawn from one mesh and material, or they cannot be batched.
	for model: String in ["pine", "broadleaf", "dead_tree", "grass_tuft"]:
		var found := []
		for i in 2:
			var plant: Node = load("res://models/%s.tscn" % model).instantiate()
			add_child(plant)
			var meshes := []
			for node: Node in [plant] + _internal(plant):
				if node is MeshInstance3D:
					meshes.append([node.mesh, node.material_override])
			found.append(meshes)
			plant.queue_free()
		if found[0].is_empty() or found[0] != found[1]:
			return "two of %s do not share their meshes" % model

	var close: Button = load("res://scripts/ui/close_button.gd").new()
	var row := HBoxContainer.new()
	row.add_child(close)
	var tall_neighbour := Control.new()
	tall_neighbour.custom_minimum_size = Vector2(10.0, 50.0)
	row.add_child(tall_neighbour)
	add_child(row)
	await get_tree().process_frame
	if close.size.x != close.size.y:
		return "the close button is %s" % close.size
	row.queue_free()

	var veil: Control = load("res://scripts/ui/veil.gd").new(Control.new(), "Equipment")
	add_child(veil)
	if veil.notice() != "":
		return "a window is shaded from the start"
	veil.set_shut(true)
	if veil.notice() != "Equipment\nCurrently unavailable":
		return "the shade says '%s'" % veil.notice()
	veil.set_shut(false)
	if veil.notice() != "":
		return "the shade stayed"
	veil.queue_free()

	var minimap: Control = load("res://scripts/minimap.gd").new()
	add_child(minimap)
	minimap.show_run(false)
	minimap.queue_free()
	return ""

## Every node under `root`, including internal ones, which is how the trees add their parts.
func _internal(root: Node) -> Array:
	var all := []
	for child: Node in root.get_children(true):
		all.append(child)
		all.append_array(_internal(child))
	return all

## A drawn icon must stay loaded after the call that drew it, or it comes out as a white square.
func _icons() -> Variant:
	var icons: Script = load("res://scripts/ui/item_icons.gd")
	var first: int = icons.of("item.bin_lid").get_instance_id()
	if not is_instance_id_valid(first):
		return "an icon was freed as soon as nothing drawing it held on"
	return ""

func _frame(tabs: Array, corner: int, x: float, y: float, w: float, h: float) -> Dictionary:
	return {"tabs": tabs, "active": tabs[0], "corner": corner, "x": x, "y": y, "w": w, "h": h}

func _defaults() -> Dictionary:
	return {"v": 1, "frames": [
		_frame(["minimap"], 1, 12, 12, 220, 220),
		_frame(["messages"], 2, 12, 12, 460, 170),
		_frame(["inventory", "skills"], 3, 12, 12, 200, 300),
	]}

## The frame holding `id`.
func _of(layout: Dictionary, id: String) -> Dictionary:
	for frame: Dictionary in layout.frames:
		if frame.tabs.has(id):
			return frame
	return {}

## Every window exactly once, whatever happened to the layout.
func _all_ids(layout: Dictionary) -> Array:
	var ids := []
	for frame: Dictionary in layout.frames:
		ids.append_array(frame.tabs)
	ids.sort()
	return ids

func _model() -> Variant:
	var Layout: Script = load("res://scripts/ui/layout.gd")
	var every := ["inventory", "messages", "minimap", "skills"]

	# Anchoring: a window keeps its distance from the nearest screen corner.
	var rect := Rect2(1068, 12, 200, 100)
	var anchored: Dictionary = Layout.anchor(rect, SCREEN)
	if anchored.corner != 1 or anchored.x != 12 or anchored.y != 12:
		return "a top-right window anchored as %s" % [anchored]
	var small := Vector2(80, 60)
	if Layout.place(anchored, Vector2(1920, 1080), small).position != Vector2(1708, 12):
		return "on a big screen it went to %s" % [Layout.place(anchored, Vector2(1920, 1080), small)]
	for corner: Rect2 in [Rect2(5, 7, 200, 100), Rect2(1000, 600, 200, 100), Rect2(30, 590, 200, 100)]:
		var kept: Dictionary = Layout.anchor(corner, SCREEN)
		Layout.place(kept, Vector2(1024, 640), small)
		if Layout.place(kept, SCREEN, small) != corner:
			return "%s came back as %s" % [corner, Layout.place(kept, SCREEN, small)]
	var far := _frame(["messages"], 0, 5000, 5000, 200, 100)
	if Layout.place(far, SCREEN, small) != Rect2(1080, 620, 200, 100):
		return "an off-screen window was placed at %s" % [Layout.place(far, SCREEN, small)]
	var huge := _frame(["messages"], 3, 0, 0, 9000, 10)
	if Layout.place(huge, SCREEN, small) != Rect2(0, 660, 1280, 60):
		return "a huge, flat window was placed at %s" % [Layout.place(huge, SCREEN, small)]

	# Snapping: within 10 px, to other windows and to the screen.
	var other := Rect2(500, 300, 200, 100)
	for near: Array in [
		[Rect2(291, 300, 200, 100), Vector2(300, 310)],  # 9 px short of its left side; its middle is 10 px short of the screen's
		[Rect2(289, 150, 200, 100), Vector2(289, 150)],  # 11 px: left alone
		[Rect2(709, 305, 200, 100), Vector2(700, 300)],  # right side, tops level
		[Rect2(9, 611, 200, 100), Vector2(0, 620)],  # screen edges
		[Rect2(1071, 40, 200, 100), Vector2(1080, 40)],
	]:
		var moved: Rect2 = Layout.snap_move(near[0], [other], SCREEN)
		if moved != Rect2(near[1], near[0].size):
			return "moving %s snapped to %s, expected %s" % [near[0], moved, near[1]]
	var sized: Rect2 = Layout.snap_resize(Rect2(100, 100, 391, 191), [other], SCREEN, Vector2i(1, 1))
	if sized != Rect2(100, 100, 400, 200):
		return "resizing snapped to %s" % [sized]
	if Layout.snap_resize(Rect2(100, 100, 380, 170), [other], SCREEN, Vector2i(1, 1)) != Rect2(100, 100, 380, 170):
		return "resizing snapped from 20 px away"
	# From the left or top it is that side that snaps, and the far one stays.
	var pulled: Rect2 = Layout.snap_resize(Rect2(706, 8, 194, 292), [other], SCREEN, Vector2i(-1, -1))
	if pulled != Rect2(700, 0, 200, 300):
		return "resizing from the top left snapped to %s" % [pulled]
	if Layout.snap_resize(Rect2(706, 100, 194, 100), [other], SCREEN, Vector2i(1, 0)) != Rect2(706, 100, 194, 100):
		return "a side that was not being dragged snapped"

	# Reading what was saved: nothing broken may lose a window.
	var defaults := _defaults()
	for junk: String in ["", "nonsense", "[]", "{\"v\":99}", "{\"v\":1,\"frames\":7}", "12", "{"]:
		var read: Dictionary = Layout.parse(junk, defaults)
		if read != defaults:
			return "'%s' read as %s" % [junk, read]
	var mine := _defaults()
	_of(mine, "messages").x = 77.0
	var text: String = Layout.serialize(mine)
	var back: Dictionary = Layout.parse(text, defaults)
	if _of(back, "messages").x != 77 or _of(back, "inventory").tabs != ["inventory", "skills"]:
		return "'%s' read back as %s" % [text, back]
	# Layouts saved while windows could be hidden, with the icon strip: everything is shown, the strip is gone.
	var old: Dictionary = Layout.parse(JSON.stringify({"v": 1, "hidden": ["messages", "skills"], "frames": [
		_frame(["messages"], 0, 5, 5, 300, 100), _frame(["strip"], 3, 0, 0, 200, 40)]}), defaults)
	if old.has("hidden") or _all_ids(old) != every or _of(old, "messages").x != 5:
		return "an old layout read as %s" % [old]
	var odd: Dictionary = Layout.parse(JSON.stringify({"v": 1, "frames": [
		{"tabs": ["ghost", "messages", "messages"], "active": "ghost", "corner": 9, "x": "left", "y": -50, "w": 1, "h": null},
		{"tabs": ["ghost"], "corner": 0, "x": 0, "y": 0, "w": 100, "h": 100},
		{"tabs": ["inventory", "minimap"], "active": "minimap", "corner": 0, "x": 1, "y": 2, "w": 300, "h": 300},
		"rubbish",
	]}), defaults, {"messages": Vector2(120, 80)})
	if _all_ids(odd) != every:
		return "a damaged layout holds %s" % [_all_ids(odd)]
	var repaired := _of(odd, "messages")
	if repaired.tabs != ["messages"] or repaired.active != "messages" or repaired.corner != 3:
		return "damaged frame read as %s" % [repaired]
	if repaired.x != 12 or repaired.y != 0 or repaired.w != 120 or repaired.h != 170:
		return "damaged numbers read as %s" % [repaired]
	if _of(odd, "inventory").tabs.has("minimap") or _of(odd, "minimap").tabs != ["minimap"]:
		return "the minimap stayed in a tab group: %s" % [odd.frames]
	# A window the text does not know joins a window it usually shares tabs with, wherever that now is.
	if _of(odd, "skills").tabs != ["inventory", "skills"] or _of(odd, "inventory").active != "inventory":
		return "a missing window got %s" % [_of(odd, "skills")]

	# Tabs.
	var tabs := _defaults()
	if not Layout.join(tabs, "messages", "skills"):
		return "messages would not join"
	if _of(tabs, "messages").tabs != ["inventory", "skills", "messages"] or _of(tabs, "messages").active != "messages":
		return "joined as %s" % [_of(tabs, "messages")]
	Layout.pull_out(tabs, "messages", Rect2(40, 500, 460, 170), SCREEN)
	if _of(tabs, "messages").tabs != ["messages"] or _of(tabs, "inventory").tabs != ["inventory", "skills"]:
		return "pulled out as %s" % [tabs.frames]
	if Layout.place(_of(tabs, "messages"), SCREEN, small) != Rect2(40, 500, 460, 170):
		return "pulled out to %s" % [Layout.place(_of(tabs, "messages"), SCREEN, small)]
	if not _of(tabs, "inventory").tabs.has(_of(tabs, "inventory").active):
		return "the group's front tab is gone"
	for refused: Array in [["minimap", "inventory"], ["inventory", "minimap"], ["inventory", "skills"]]:
		if Layout.join(tabs, refused[0], refused[1]):
			return "%s joined %s" % refused
	# A whole group dropped on another window keeps its tabs together.
	Layout.join(tabs, "inventory", "messages")
	if _of(tabs, "messages").tabs != ["messages", "inventory", "skills"] or _of(tabs, "messages").active != "inventory":
		return "a group joined as %s" % [_of(tabs, "messages")]

	# Bringing a window forward puts its tab and its frame in front.
	var raised := _defaults()
	Layout.bring_forward(raised, "skills")
	if _of(raised, "skills").active != "skills" or raised.frames.back() != _of(raised, "skills"):
		return "bringing skills forward gave %s" % [raised]

	# Closing: a window put away leaves its frame, which goes if it was alone; the fixed pieces cannot be closed.
	var shut := _defaults()
	if Layout.close(shut, "minimap") or Layout.close(shut, "ghost") or Layout.is_closed(shut, "minimap"):
		return "the minimap or a window that does not exist was closed"
	if not Layout.close(shut, "messages") or not Layout.is_closed(shut, "messages") or _of(shut, "messages") != {}:
		return "closing messages gave %s" % [shut]
	if not Layout.close(shut, "inventory") or _of(shut, "skills").tabs != ["skills"] or _of(shut, "skills").active != "skills":
		return "closing the front tab gave %s" % [shut]
	# It comes back in front, beside what it shared a frame with, else alone where it was.
	if not Layout.reopen(shut, "inventory") or _of(shut, "skills").tabs != ["skills", "inventory"] \
			or _of(shut, "skills").active != "inventory" or shut.frames.back() != _of(shut, "skills"):
		return "reopening inventory gave %s" % [shut]
	if not Layout.reopen(shut, "messages") or _of(shut, "messages").tabs != ["messages"] \
			or _of(shut, "messages").x != 12 or _of(shut, "messages").corner != 2 or shut.has("closed"):
		return "reopening messages gave %s" % [shut]
	if Layout.reopen(shut, "messages"):
		return "an open window was reopened"
	var alone := _defaults()
	Layout.close(alone, "skills")
	Layout.close(alone, "inventory")
	Layout.reopen(alone, "skills")
	Layout.reopen(alone, "inventory")
	# Skills left beside inventory and returned while it was away, so it has a frame of its own; so has inventory.
	if _of(alone, "inventory").tabs != ["inventory"] or _of(alone, "skills").tabs != ["skills"]:
		return "two windows closed from one frame came back as %s" % [alone]
	# What is closed is saved and read back, and nothing in it may lose or duplicate a window.
	var away := _defaults()
	Layout.close(away, "skills")
	Layout.close(away, "messages")
	var kept: Dictionary = Layout.parse(Layout.serialize(away), defaults)
	if not Layout.is_closed(kept, "skills") or not Layout.is_closed(kept, "messages") or _all_ids(kept) != ["inventory", "minimap"]:
		return "closed windows were lost: %s" % [kept]
	var spoiled: Dictionary = Layout.parse(JSON.stringify({"v": 1, "closed": {
		"minimap": {"corner": 0}, "ghost": {}, "skills": "x", "messages": {"corner": 9, "x": "no", "y": -4, "with": 5}},
		"frames": [_frame(["inventory"], 3, 12, 12, 200, 300), _frame(["minimap"], 1, 12, 12, 220, 220)]}), defaults)
	if _all_ids(spoiled) != ["inventory", "minimap", "skills"] or Layout.is_closed(spoiled, "skills") \
			or Layout.is_closed(spoiled, "minimap") or Layout.is_closed(spoiled, "ghost") or not Layout.is_closed(spoiled, "messages"):
		return "a damaged closed list read as %s" % [spoiled]
	var fixed: Dictionary = spoiled.closed.messages
	if fixed.corner != 3 or fixed.x != 12 or fixed.y != 0 or fixed.with != "":
		return "a damaged closed entry read as %s" % [fixed]
	# The lock is saved, and only a real true counts.
	var frozen := _defaults()
	frozen["locked"] = true
	if not Layout.is_locked(Layout.parse(Layout.serialize(frozen), defaults)) or Layout.is_locked(defaults):
		return "the lock was not kept"
	for odd_lock: Variant in ["yes", 1, null, [], false]:
		if Layout.is_locked(Layout.parse(JSON.stringify({"v": 1, "locked": odd_lock, "frames": frozen.frames}), defaults)):
			return "%s locked the layout" % [odd_lock]
	# A window both shown and listed as closed is shown.
	var both: Dictionary = Layout.parse(JSON.stringify({"v": 1, "closed": {"inventory": {}}, "frames": [
		_frame(["inventory"], 3, 12, 12, 200, 300)]}), defaults)
	if Layout.is_closed(both, "inventory") or _of(both, "inventory").is_empty():
		return "a shown window was also closed: %s" % [both]
	return ""

const MINIMUM := Vector2(120, 80)

## The window manager, driven by real mouse events.
func _manager() -> Variant:
	var manager: Control = load("res://scripts/ui/window_manager.gd").new()
	manager.reference = SCREEN
	add_child(manager)
	var side := Rect2(1068, 396, 200, 312)
	for window: Array in [
		["minimap", Rect2(1048, 12, 220, 220)], ["messages", Rect2(12, 538, 460, 170)],
		["inventory", side], ["skills", side],
	]:
		manager.add_window(window[0], window[0].capitalize(), Control.new(), MINIMUM, window[1],
			Vector2(480, 480) if window[0] == "minimap" else Vector2.INF)
	await get_tree().process_frame
	var sent: Array[String] = []
	manager.changed.connect(func(text: String) -> void: sent.append(text))
	var at := func(id: String) -> Rect2: return manager.window_rect(id)

	if at.call("messages") != Rect2(12, 538, 460, 170) or at.call("skills") != side:
		return "default rects are %s and %s" % [at.call("messages"), at.call("skills")]
	if not manager.is_shown("inventory") or manager.is_shown("skills"):
		return "inventory and skills are not tabbed with inventory in front"
	if manager.covers(SCREEN / 2.0) or not manager.covers(at.call("messages").get_center()):
		return "the manager does not know what it covers"

	# Contents sit inside the frame, and tabs are drawn inside it too.
	var framed: Rect2 = at.call("messages")
	if not framed.grow(-5.0).encloses(manager.content_rect("messages")):
		return "the content of %s covers the frame: %s" % [framed, manager.content_rect("messages")]
	var tabbed: Rect2 = at.call("inventory")
	for id: String in ["inventory", "skills"]:
		var tab_at: Rect2 = manager.tab_rect(id)
		if not tabbed.grow(-3.0).encloses(tab_at) or manager.content_rect("inventory").position.y < tab_at.end.y:
			return "the %s tab is at %s in %s" % [id, tab_at, tabbed]

	# Locked: nothing moves.
	var handle: Vector2 = manager.handle_rect("messages").get_center()
	_drag(handle, handle + Vector2(300, -250))
	if at.call("messages").position != Vector2(12, 538) or not sent.is_empty():
		return "a locked window moved to %s" % [at.call("messages")]

	# Editing: it moves, and says so once, on release.
	manager.set_editing(true)
	if not manager.editing():
		return "not editing"
	handle = manager.handle_rect("messages").get_center()
	_button(handle, true)
	_motion(handle + Vector2(150, -100))
	_motion(handle + Vector2(300, -250))
	if not sent.is_empty():
		return "the layout was sent in the middle of a drag"
	_button(handle + Vector2(300, -250), false)
	if at.call("messages") != Rect2(312, 288, 460, 170):
		return "dragged to %s" % [at.call("messages")]
	if sent != [manager.serialize()]:
		return "after one drag %d layouts were sent" % sent.size()
	handle = manager.handle_rect("messages").get_center()
	_button(handle, true)
	_button(handle, false)
	if sent.size() != 1:
		return "a click on the handle counted as a change"

	# Six pixels from the screen edge snaps; with Alt it stays put.
	_drag(handle, handle + Vector2(-306, 0))
	if at.call("messages").position != Vector2(0, 288):
		return "did not snap: %s" % [at.call("messages")]
	handle = manager.handle_rect("messages").get_center()
	_drag(handle, handle + Vector2(6, 0), true)
	if at.call("messages").position != Vector2(6, 288):
		return "Alt still snapped: %s" % [at.call("messages")]
	# Never off the screen.
	handle = manager.handle_rect("messages").get_center()
	_drag(handle, handle + Vector2(-500, 900))
	if at.call("messages").position != Vector2(0, 550):
		return "dragged off screen to %s" % [at.call("messages")]

	# Every edge and corner resizes, and the sides not dragged stay where they are.
	handle = manager.handle_rect("messages").get_center()
	_drag(handle, handle + Vector2(300, -300))
	var start := Rect2(300, 250, 460, 170)
	for case: Array in [
		[Vector2i(1, 1), Rect2(300, 250, 500, 200)], [Vector2i(-1, -1), Rect2(340, 280, 420, 140)],
		[Vector2i(1, -1), Rect2(300, 280, 500, 140)], [Vector2i(-1, 1), Rect2(340, 250, 420, 200)],
		[Vector2i(1, 0), Rect2(300, 250, 500, 170)], [Vector2i(-1, 0), Rect2(340, 250, 420, 170)],
		[Vector2i(0, 1), Rect2(300, 250, 460, 200)], [Vector2i(0, -1), Rect2(300, 280, 460, 140)],
	]:
		manager.apply(_arranged({"messages": start}, "messages"))
		var edge: Vector2 = manager.resize_rect("messages", case[0]).get_center()
		_drag(edge, edge + Vector2(40, 30), true)
		if at.call("messages") != case[1]:
			return "dragging edge %s gave %s, expected %s" % [case[0], at.call("messages"), case[1]]
	# A window alone in its frame also needs room for its title bar.
	var bar: float = load("res://scripts/ui/ui_window.gd").BAR_EXTRA
	for case: Array in [
		[Vector2i(-1, -1), Vector2(1000, 1000), Rect2(640, 340 - bar, 120, 80 + bar)],
		[Vector2i(1, 1), Vector2(-1000, -1000), Rect2(300, 250, 120, 80 + bar)],
		[Vector2i(-1, -1), Vector2(-1000, -1000), Rect2(0, 0, 760, 420)],
	]:
		manager.apply(_arranged({"messages": start}, "messages"))
		var corner: Vector2 = manager.resize_rect("messages", case[0]).get_center()
		_drag(corner, corner + case[1])
		if at.call("messages") != case[2]:
			return "past the limit at %s gave %s, expected %s" % [case[0], at.call("messages"), case[2]]
	var low: Vector2 = manager.resize_rect("minimap", Vector2i(0, 1)).get_center()
	_drag(low, low + Vector2(0, 600))
	if at.call("minimap").size.y != 480:
		return "the minimap grew to %s" % [at.call("minimap")]
	# Locked, an edge does nothing.
	manager.set_editing(false)
	manager.apply(_arranged({"messages": start}, "messages"))
	manager.set_locked(true)
	var shut: Vector2 = manager.resize_rect("messages", Vector2i(-1, 0)).get_center()
	_drag(shut, shut + Vector2(-60, 0))
	if at.call("messages") != start:
		return "a locked window was resized to %s" % [at.call("messages")]
	manager.set_editing(true)
	# Tabs carry words where they fit, and only icons where they do not.
	manager.apply(_arranged({}, "inventory"))
	if not manager.tabs_labelled("inventory"):
		return "two tabs in 200 px have no words"
	manager.apply(_arranged({"inventory": Rect2(300, 100, 130, 200)}, "inventory"))
	if manager.tabs_labelled("inventory"):
		return "two tabs in 130 px still have words"
	manager.apply(_arranged({"messages": start}, "messages"))
	handle = manager.handle_rect("messages").get_center()
	_drag(handle, handle + Vector2(-300, 100), true)

	# Dropped on another handle: tabs, which work while locked too.
	var from: Vector2 = manager.handle_rect("messages").get_center()
	_drag(from, manager.handle_rect("inventory").get_center())
	if at.call("messages") != at.call("inventory") or not manager.is_shown("messages") or manager.is_shown("inventory"):
		return "dropping on a handle made no tabs: %s" % [manager.serialize()]
	manager.set_editing(false)
	sent.clear()
	var tab: Vector2 = manager.tab_rect("inventory").get_center()
	_button(tab, true)
	_button(tab, false)
	if not manager.is_shown("inventory") or manager.is_shown("messages") or sent.size() != 1:
		return "clicking a tab did not bring it forward"
	var grouped: Rect2 = at.call("inventory")
	tab = manager.tab_rect("messages").get_center()
	manager.set_locked(true)
	_drag(tab, Vector2(500, 300))
	if at.call("messages") != grouped:
		return "a locked tab was pulled out"
	manager.set_editing(true)
	tab = manager.tab_rect("messages").get_center()
	_drag(tab, Vector2(500, 300))
	if at.call("messages") == at.call("inventory") or not at.call("messages").has_point(Vector2(500, 300)):
		return "the tab was not pulled out: %s and %s" % [at.call("messages"), at.call("inventory")]
	if not manager.is_shown("messages") or not manager.is_shown("inventory"):
		return "after pulling out, a window is not shown"

	# A release outside the game ends the drag, and so does a release that never arrived.
	for release: bool in [true, false]:
		handle = manager.handle_rect("messages").get_center()
		_button(handle, true)
		_motion(handle + Vector2(-60, 40))
		if release:
			_motion(Vector2(-300, -300))
			_button(Vector2(-300, -300), false)
		else:
			_motion(handle + Vector2(-60, 40), false, 0)
		var left: Rect2 = at.call("messages")
		_motion(Vector2(640, 360), false, 0)
		_motion(Vector2(700, 400))
		if at.call("messages") != left or not Rect2(Vector2.ZERO, SCREEN).encloses(left):
			return "the drag went on after the release (%s): %s" % [release, at.call("messages")]
		if not release:
			_button(Vector2(700, 400), false)  # lets Godot's own mouse focus go

	# A smaller screen keeps everything reachable and forgets nothing.
	var saved: String = manager.serialize()
	var before := {}
	for id: String in ["minimap", "messages", "inventory"]:
		before[id] = at.call(id)
	get_tree().root.size = Vector2i(1024, 640)
	await get_tree().process_frame
	for id: String in before:
		if not Rect2(0, 0, 1024, 640).encloses(at.call(id)):
			return "on a small screen %s is at %s" % [id, at.call(id)]
	get_tree().root.size = Vector2i(SCREEN)
	await get_tree().process_frame
	for id: String in before:
		if at.call(id) != before[id]:
			return "%s did not come back: %s was %s" % [id, at.call(id), before[id]]
	if manager.serialize() != saved:
		return "a screen change altered the saved layout"

	# Reset, then what was saved can be applied again.
	sent.clear()
	manager.reset()
	if at.call("messages") != Rect2(12, 538, 460, 170) or manager.is_shown("skills") or sent.size() != 1:
		return "reset left %s" % [manager.serialize()]
	manager.apply(saved)
	if at.call("messages") != before.messages or sent.size() != 1:
		return "applying a saved layout gave %s" % [at.call("messages")]
	manager.apply("nonsense")
	if at.call("messages") != Rect2(12, 538, 460, 170):
		return "nonsense was applied"

	# A window flush under another can still be taken by its handle.
	manager.set_editing(true)
	manager.apply(_arranged({"messages": Rect2(300, 300, 200, 100), "inventory": Rect2(300, 400, 200, 120)}, "messages"))
	await get_tree().process_frame
	handle = manager.handle_rect("inventory").get_center()
	_drag(handle, handle + Vector2(300, 50))
	if at.call("inventory").position != Vector2(600, 450) or at.call("messages").position != Vector2(300, 300):
		return "the lower window's handle was buried: %s, %s" % [at.call("inventory"), at.call("messages")]
	# So can one under the Reset layout and Done bar.
	manager.apply(_arranged({"messages": Rect2(540, 60, 200, 100)}, "messages"))
	await get_tree().process_frame
	handle = manager.handle_rect("messages").get_center()
	_drag(handle, handle + Vector2(-200, 200))
	if not manager.editing() or at.call("messages").position != Vector2(340, 260):
		return "the bar buried a handle: %s" % [at.call("messages")]
	# Unlocked, the title bar of a window alone moves it with no editing: lines and a readout show while it goes, and
	# snapping to the screen's edge puts a line there.
	manager.set_editing(false)
	manager.apply(_arranged({"messages": Rect2(300, 300, 300, 160)}, "messages"))
	manager.set_locked(false)
	await get_tree().process_frame
	var title: Vector2 = manager.tab_rect("messages").get_center()
	if not title.is_finite() or manager.tab_rect("messages").size.x <= 0.0:
		return "a window alone has no title bar to drag: %s" % [manager.tab_rect("messages")]
	_button(title, true)
	_motion(title + Vector2(-150, 0))
	_motion(title + Vector2(-296, 0))
	if not manager.guide_lines().any(func(line: Dictionary) -> bool: return line.axis == 0 and line.at == 0.0) \
			or not manager.readout_text().begins_with("0, 300"):
		return "no line or readout while snapped to the edge: %s, '%s'" % [manager.guide_lines(), manager.readout_text()]
	_button(title + Vector2(-296, 0), false)
	if at.call("messages").position != Vector2(0, 300) or not manager.guide_lines().is_empty() or manager.readout_text() != "":
		return "after the title drag it is at %s, lines %s" % [at.call("messages"), manager.guide_lines()]
	# Centred on the game view, a window's middle is marked in earnest, and a moment before that only faintly.
	manager.apply(_arranged({"messages": Rect2(300, 300, 300, 160)}, "messages"))
	manager.set_locked(false)
	title = manager.tab_rect("messages").get_center()
	_button(title, true)
	_motion(title + Vector2(100, 0))
	_motion(title + Vector2(194, 0))  # 494..794: its middle, 644, is 4 px off 640
	if not manager.guide_lines().any(func(line: Dictionary) -> bool: return line.axis == 0 and line.at == 640.0 and not line.has("faint")):
		return "no line on the middle of the game view: %s" % [manager.guide_lines()]
	_button(title + Vector2(194, 0), false)
	if at.call("messages").get_center().x != 640.0:
		return "the window did not centre: %s" % [at.call("messages")]
	manager.set_locked(true)
	title = manager.tab_rect("messages").get_center()
	if manager.tab_rect("messages").has_area():
		return "a locked window alone still has a title bar"
	manager.set_locked(false)

	# Saved arrangements: kept in the layout text, bringing back where windows were and leaving the lock and the bar be.
	manager.apply(_arranged({"messages": Rect2(300, 300, 300, 160)}, "messages"))
	manager.set_bar_slots(["strike"])
	if manager.slot_saved("1") or manager.load_slot("1"):
		return "an empty layout slot loaded"
	manager.save_slot("1")
	title = manager.tab_rect("messages").get_center()
	_drag(title, title + Vector2(0, -150), true)
	if at.call("messages").position == Vector2(300, 300):
		return "the window did not move before loading the slot"
	manager.apply(manager.serialize())
	if not manager.slot_saved("1") or not manager.load_slot("1") or at.call("messages") != Rect2(300, 300, 300, 160) \
			or manager.bar_slots() != ["strike"]:
		return "layout slot 1 brought back %s, bar %s" % [at.call("messages"), manager.bar_slots()]
	manager.set_bar_slots([])
	var stuck: Variant = await _ribbon(manager, sent)
	if stuck != "":
		return stuck
	manager.queue_free()
	return ""

## The ribbon and putting windows away, driven by real clicks.
func _ribbon(manager: Control, sent: Array[String]) -> Variant:
	var click := func(at: Vector2) -> void:
		_button(at, true)
		_button(at, false)
	manager.set_editing(false)
	manager.reset()
	await get_tree().process_frame
	sent.clear()
	var at := func(id: String) -> Rect2: return manager.window_rect(id)
	var home: Rect2 = at.call("messages")

	if manager.ribbon.ids() != ["messages", "inventory", "skills", "options"]:
		return "the ribbon has %s" % [manager.ribbon.ids()]
	var ribbon_rect: Rect2 = Rect2(manager.ribbon.position, manager.ribbon.size)
	if not Rect2(Vector2.ZERO, SCREEN).encloses(ribbon_rect):
		return "the ribbon is at %s" % [ribbon_rect]
	if ribbon_rect.end.distance_to(SCREEN) > 20.0 or not manager.covers(ribbon_rect.get_center()):
		return "the ribbon is not by the bottom right corner, or lets clicks through: %s" % [ribbon_rect]
	var ribbon_standing: Array = ["messages", "inventory", "skills"].map(func(id: String) -> int: return manager.ribbon.standing(id))
	if ribbon_standing != [2, 2, 1]:
		return "the ribbon shows %s for messages, inventory and skills" % [ribbon_standing]

	# A window behind another comes forward; the one in front is put away; a put-away one comes back in front.
	click.call(manager.ribbon_rect("skills").get_center())
	if not manager.is_shown("skills") or sent.size() != 1 or manager.ribbon.standing("inventory") != 1:
		return "the skills button gave front %s, saved %d times" % [manager.is_shown("skills"), sent.size()]
	click.call(manager.ribbon_rect("skills").get_center())
	if not manager.is_closed("skills") or manager.is_shown("skills") or at.call("skills") != Rect2() \
			or not manager.is_shown("inventory") or manager.ribbon.standing("skills") != 0:
		return "pressing skills in front did not put it away"
	var saved: Dictionary = JSON.parse_string(sent.back())
	if not saved.get("closed", {}).has("skills"):
		return "putting skills away saved '%s'" % [sent.back()]
	# It survives being saved and read back (a new session), and the other windows do not move.
	manager.apply(manager.serialize())
	if not manager.is_closed("skills") or at.call("messages") != home:
		return "a layout with skills away was read back with skills %s" % [manager.is_closed("skills")]
	click.call(manager.ribbon_rect("skills").get_center())
	if manager.is_closed("skills") or not manager.is_shown("skills") or at.call("skills") != at.call("inventory"):
		return "the skills button did not bring it back beside inventory"

	# The cross on the title bar does the same, and only the window in front has one.
	var cross: Rect2 = manager.close_rect("skills")
	if not cross.has_area() or manager.close_rect("inventory").has_area() or not at.call("skills").encloses(cross):
		return "the cross is at %s, inventory's at %s" % [cross, manager.close_rect("inventory")]
	click.call(cross.get_center())
	if not manager.is_closed("skills"):
		return "the cross did not put skills away"
	manager.show_window("skills")  # what opening chat does for messages
	if manager.is_closed("skills") or not manager.is_shown("skills"):
		return "showing a window did not open it"

	# A window alone in its frame leaves it, and comes back where it was.
	click.call(manager.ribbon_rect("messages").get_center())
	if not manager.is_closed("messages") or manager.covers(home.get_center()) or manager.ribbon.standing("messages") != 0:
		return "putting messages away left it at %s" % [at.call("messages")]
	click.call(manager.ribbon_rect("messages").get_center())
	if at.call("messages") != home:
		return "messages came back at %s, not %s" % [at.call("messages"), home]

	# The cross says what it does, beside the pointer.
	var cross_tip: Array = manager.tip_at(manager.close_rect("skills").get_center()).map(func(part: Array) -> String: return part[0])
	if cross_tip != ["Close ", "skills"]:
		return "the cross says %s" % [cross_tip]

	# The fixed pieces stay, with no cross.
	manager.close_window("minimap")
	if manager.is_closed("minimap") or manager.close_rect("minimap").has_area() or manager.ribbon.ids().has("minimap"):
		return "the minimap can be put away"
	var asked := [0]
	manager.menu_requested.connect(func() -> void: asked[0] += 1)
	click.call(manager.ribbon_rect("options").get_center())
	if asked[0] != 1:
		return "the menu button asked %d times" % asked[0]
	var tip: Array = manager.ribbon.tip_at(manager.ribbon_rect("skills").get_center())
	if tip.map(func(part: Array) -> String: return part[0]) != ["Close ", "skills"]:
		return "the skills button says %s" % [tip]
	manager.close_window("skills")
	tip = manager.ribbon.tip_at(manager.ribbon_rect("skills").get_center())
	if tip.map(func(part: Array) -> String: return part[0]) != ["Open ", "skills"]:
		return "the button of a window put away says %s" % [tip]

	# Locked: no title bars on single windows, no crosses, nothing put away from the ribbon, no editing; and unlocking
	# is what editing asks for.
	manager.reset()
	var bare: Rect2 = manager.content_rect("messages")
	var locks: Array[bool] = []
	manager.locked_changed.connect(func(on: bool) -> void: locks.append(on))
	sent.clear()
	manager.set_locked(true)
	if not manager.locked() or locks != [true] or sent.size() != 1 or not JSON.parse_string(sent.back()).get("locked", false):
		return "the padlock did not lock: %s, told %s, saved %d" % [manager.locked(), locks, sent.size()]
	if manager.content_rect("messages").size.y <= bare.size.y or manager.close_rect("skills").has_area():
		return "locked, messages is %s (was %s), and skills has a cross: %s" % [manager.content_rect("messages"), bare, manager.close_rect("skills")]
	if manager.tab_rect("inventory").has_area() == false:
		return "a tabbed frame lost its tabs"
	click.call(manager.ribbon_rect("skills").get_center())  # skills is in front: locked, it stays
	if manager.is_closed("skills"):
		return "the ribbon put a window away while locked"
	click.call(manager.ribbon_rect("inventory").get_center())  # but a tab behind can still be brought forward
	if not manager.is_shown("inventory"):
		return "the ribbon would not bring a tab forward while locked"
	manager.apply(manager.serialize())
	if not manager.locked():
		return "the lock was lost on reading the layout back"
	manager.reset()
	if not manager.locked():
		return "reset layout undid the lock"
	manager.set_editing(true)
	if manager.locked() or not manager.editing() or locks != [true, false]:
		return "editing did not unlock: locked %s, told %s" % [manager.locked(), locks]
	manager.set_editing(false)
	if manager.content_rect("messages").size.y != bare.size.y:
		return "unlocked, messages is %s, not %s" % [manager.content_rect("messages"), bare]
	manager.set_locked(false)

	# Click through frees one part of the Messages window (its lines): never the title bar, the frame or the rest of
	# the content, and only while nobody is chatting or editing.
	var UiThemeScript: Script = load("res://scripts/ui/ui_theme.gd")
	var lines := Control.new()
	lines.anchor_right = 1.0
	lines.anchor_bottom = 0.7
	manager._specs["messages"].content.add_child(lines)
	manager.set_through_part("messages", lines)
	await get_tree().process_frame
	var content: Rect2 = manager.content_rect("messages")
	var inside := content.position + Vector2(content.size.x / 2.0, content.size.y * 0.3)
	var typing := content.position + Vector2(content.size.x / 2.0, content.size.y * 0.9)
	var title: Vector2 = manager.window_rect("messages").position + Vector2(40.0, 10.0)
	if manager.is_through("messages") or not manager.covers(inside):
		return "the messages lines were see-through before it was asked"
	manager.set_click_through(true)
	if not manager.is_through("messages") or manager.covers(inside) or manager.top_at(inside) != "":
		return "click-through left the lines solid: covers %s" % manager.covers(inside)
	if not manager.covers(typing) or not manager.covers(title) or manager.top_at(typing) != "messages":
		return "click-through freed more than the lines: input %s, title bar %s" % [manager.covers(typing), manager.covers(title)]
	if manager.is_through("skills") or not manager.covers(at.call("inventory").get_center()):
		return "click-through reached another window"
	manager.set_chatting(true)
	if manager.is_through("messages") or not manager.covers(inside):
		return "the lines let clicks by while chatting"
	manager.set_chatting(false)
	manager.set_editing(true)
	if manager.is_through("messages"):
		return "the lines let clicks by while editing"
	manager.set_editing(false)
	if not manager.is_through("messages"):
		return "click-through did not come back after editing"
	manager.set_click_through(false)
	if manager.is_through("messages") or not manager.covers(inside):
		return "turning click-through off left the lines see-through"
	# Opacity changes the faces and nothing below the floor.
	manager.set_opacity(0.5)
	var face: Color = UiThemeScript.style_box("slot").bg_color
	if not is_equal_approx(face.a, UiThemeScript.SLOT.a * 0.5):
		return "a half-opaque face has alpha %s" % face.a
	var body: Color = UiThemeScript.style_box("window").parts[1].box.texture.gradient.colors[0]
	if absf(body.a - 0.48) > 0.01:
		return "a half-opaque window has alpha %s" % body.a
	manager.set_opacity(0.0)
	if not is_equal_approx(UiThemeScript.window_opacity, UiThemeScript.MIN_OPACITY):
		return "opacity went below its floor: %s" % UiThemeScript.window_opacity
	manager.set_opacity(1.0)
	var plain: Variant = load("res://scripts/ui/options_panel.gd").new()
	add_child(plain)
	var heard := []
	plain.opacity_changed.connect(func(value: float) -> void: heard.append(value))
	plain.click_through_toggled.connect(func(on: bool) -> void: heard.append(on))
	plain.show_window_settings(0.6, true)
	if not heard.is_empty() or not plain.click_through_box().button_pressed or not is_equal_approx(plain.opacity_slider().value, 60.0):
		return "showing the window settings said '%s' or set them wrong" % [heard]
	var scales: Array = []
	plain.scale_changed.connect(func(percent: int) -> void: scales.append(percent))
	plain.scale_slider().value = 150.0
	if not scales.is_empty():
		return "the scale changed while still being dragged"
	plain.scale_slider().drag_ended.emit(true)
	if scales != [150]:
		return "letting go of the scale slider did not say 150: %s" % [scales]
	plain.opacity_slider().value = 80.0
	plain.click_through_box().button_pressed = false
	if heard.size() != 2 or not is_equal_approx(heard[0], 0.8) or heard[1] != false:
		return "picking the window settings said %s" % [heard]
	plain.queue_free()

	# Resetting brings everything back.
	manager.reset()
	if manager.is_closed("skills") or at.call("messages") != home:
		return "reset left a window away"
	return ""

## A saved layout with the default windows, some moved to the given rects; `top` is drawn above the rest.
func _arranged(rects: Dictionary, top: String) -> String:
	var Layout: Script = load("res://scripts/ui/layout.gd")
	var layout := _defaults()
	for id: String in rects:
		_of(layout, id).merge(Layout.anchor(rects[id], SCREEN), true)
	var front := _of(layout, top)
	layout.frames.erase(front)
	layout.frames.append(front)
	return Layout.serialize(layout)

## Every kind of layer a frame can have becomes a box that draws, and one that is a single plain face is the engine's own.
func _frames() -> Variant:
	var UiTheme: Script = load("res://scripts/ui/ui_theme.gd")
	if not UiTheme.error.is_empty():
		return "the interface files are broken: %s" % UiTheme.error
	var kinds := {"slot": "StyleBoxFlat", "button": "StyleBoxTexture", "window": "StyleBox", "tab": "StyleBoxEmpty", "drag_source": "StyleBox"}
	for style: String in kinds:
		var box: StyleBox = UiTheme.style_box(style)
		if box.get_class() != kinds[style]:
			return "the box of %s is a %s" % [style, box.get_class()]
		if box != UiTheme.style_box(style):
			return "a new box for %s is made on every call" % style
	if UiTheme.style_box("window").parts.size() != 3 or UiTheme.style_box("tab", "pressed").parts.size() != 2:
		return "a layer of the window or the front tab is missing"
	if UiTheme.style_box("button", "hover_pressed").texture != UiTheme.style_box("button", "pressed").texture:
		return "a button held under the pointer does not look pressed"
	if UiTheme.FRAME != 5.0 or UiTheme.PAD != 14 or UiTheme.AMBER != Color("ffbe6a"):
		return "the names are not filled from the file: %s, %s, %s" % [UiTheme.FRAME, UiTheme.PAD, UiTheme.AMBER]
	return ""

## The shared look: textured 9-slice panels and buttons, from one theme.
func _theme() -> Variant:
	var UiTheme: Script = load("res://scripts/ui/ui_theme.gd")
	var theme: Theme = UiTheme.theme()
	if theme != UiTheme.theme():
		return "a new theme is built on every call"
	var wanted := [["panel", "PanelContainer"], ["panel", "MenuPanel"], ["panel", "ScreenPanel"],
		["normal", "Button"], ["hover", "Button"], ["pressed", "Button"], ["panel", "TooltipPanel"]]
	for item: Array in wanted:
		var box := theme.get_stylebox(item[0], item[1]) as StyleBoxTexture if theme.has_stylebox(item[0], item[1]) else null
		if box == null or box.texture == null:
			return "%s %s is not textured" % [item[1], item[0]]
		if box.texture_margin_left <= 0.0 or box.axis_stretch_horizontal != StyleBoxTexture.AXIS_STRETCH_MODE_TILE:
			return "%s %s would stretch its corners" % [item[1], item[0]]
	# Text fields and lists of text are screens set into the frame: near black, not textured.
	for item: Array in [["normal", "LineEdit"], ["panel", "Inset"]]:
		var well := theme.get_stylebox(item[0], item[1]) as StyleBoxFlat
		if well == null or well.bg_color != UiTheme.SCREEN:
			return "%s %s is not a screen inset" % [item[1], item[0]]
	if (UiTheme.style_box("chat_input") as StyleBoxFlat).bg_color != UiTheme.SCREEN:
		return "the box to type in is not a screen inset"
	for variation: String in ["MenuPanel", "ScreenPanel"]:
		if theme.get_type_variation_base(variation) != &"PanelContainer":
			return "%s is not a panel" % variation
	if not theme.has_stylebox("scroll", "VScrollBar") or not theme.has_stylebox("grabber", "VScrollBar"):
		return "the scroll bar is plain"
	# Every panel keeps the same distance from its edge to what is in it.
	var window: float = load("res://scripts/ui/ui_window.gd").PADDING
	var spacing := [window + theme.get_stylebox("panel", "Padded").content_margin_left,
		theme.get_stylebox("panel", "BoardPanel").content_margin_left,
		theme.get_stylebox("panel", "ScreenPanel").content_margin_left]
	if spacing.any(func(pad: float) -> bool: return pad != 14.0):
		return "the padding differs from panel to panel: %s" % [spacing]
	return ""

func _button(at: Vector2, pressed: bool) -> void:
	var event := InputEventMouseButton.new()
	event.button_index = MOUSE_BUTTON_LEFT
	event.pressed = pressed
	event.position = at
	event.global_position = at
	get_viewport().push_input(event, true)

func _motion(at: Vector2, alt := false, mask := MOUSE_BUTTON_MASK_LEFT) -> void:
	var event := InputEventMouseMotion.new()
	event.position = at
	event.global_position = at
	event.button_mask = mask
	event.alt_pressed = alt
	get_viewport().push_input(event, true)

func _drag(from: Vector2, to: Vector2, alt := false) -> void:
	_button(from, true)
	_motion(from.lerp(to, 0.5), alt)
	_motion(to, alt)
	_button(to, false)

func _fail(reason: String) -> void:
	print("UI_FAIL:", reason)
	get_tree().quit(1)
