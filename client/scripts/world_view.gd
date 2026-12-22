extends Node3D
## Dev world view: the world built from map data, an orbit camera, one person per entity the server tells us about,
## and the point-and-click layer (hover, left click, right-click menu).
##
## The client draws what `content/maps/` says and the server walks on the same files. All gameplay state comes from the
## `GameConnection` node; this script renders it and turns clicks into intents. Examine is local: it is fixed text.
##
## `tile_space.gd` maps server tiles to world positions.

const EntityView := preload("res://scripts/entity_view.gd")
const CameraRig := preload("res://scripts/camera_rig.gd")
const TileSpace := preload("res://scripts/tile_space.gd")
const MapView := preload("res://scripts/map_view.gd")
const Interaction := preload("res://scripts/interaction.gd")
const ContextMenu := preload("res://scripts/context_menu.gd")
const MessageBox := preload("res://scripts/message_box.gd")
const ChatBox := preload("res://scripts/chat_box.gd")
const Cursors := preload("res://scripts/cursors.gd")
const SkillBook := preload("res://scripts/ui/skill_book.gd")
const GroundMarker := preload("res://scripts/ground_marker.gd")
const Minimap := preload("res://scripts/minimap.gd")
const Horizon := preload("res://scripts/horizon.gd")
const Atmosphere := preload("res://scripts/atmosphere.gd")
const TownWeather := preload("res://scripts/town_weather.gd")
var _weather := TownWeather.new()
const AreaLook := preload("res://scripts/area_look.gd")
const District := preload("res://scripts/district/district.gd")
const DISTRICT_DATA := "res://models/city/district.json"
## What flies, steams and sounds over the towns whose buildings are on the map: one file each, all of them loaded.
const PLACE_LIFE := "res://life"
const RegionBanner := preload("res://scripts/ui/region_banner.gd")
## People and items are drawn out to the interest radius, but only named this close to the player, in metres.
const NAME_REACH := 17.0
## Passers-by with nothing to offer are only named this close; hovering names them from anywhere.
const PASSER_REACH := 5.0
## A tick, in seconds (`shared::constants::TICK_MS`).
const TICK_SECONDS := 0.1
const WindowManager := preload("res://scripts/ui/window_manager.gd")
const SkillsPanel := preload("res://scripts/ui/skills_panel.gd")
const XpDrops := preload("res://scripts/ui/xp_drops.gd")
const Notice := preload("res://scripts/ui/notice.gd")
const EquipmentPanel := preload("res://scripts/ui/equipment_panel.gd")
const BuiltWindow := preload("res://scripts/ui/built_window.gd")
const UiWatch := preload("res://scripts/ui/ui_watch.gd")
const BankPanel := preload("res://scripts/ui/bank_panel.gd")
const DeparturesPanel := preload("res://scripts/ui/departures_panel.gd")
const RideOverlay := preload("res://scripts/ui/ride_overlay.gd")
const IntroCinema := preload("res://scripts/intro_cinema.gd")
const DepartureEffect := preload("res://scripts/departure_effect.gd")
const TramFleet := preload("res://scripts/tram_fleet.gd")
const ShopPanel := preload("res://scripts/ui/shop_panel.gd")
const MakePanel := preload("res://scripts/ui/make_panel.gd")
const DialoguePanel := preload("res://scripts/ui/dialogue_panel.gd")
## Room for a message of two lines above the box to type in.
const MESSAGES_SMALLEST := Vector2(240, 96)
const Veil := preload("res://scripts/ui/veil.gd")
const DevView := preload("res://scripts/dev_view.gd")
const Banner := preload("res://scripts/ui/banner.gd")
const CombatHud := preload("res://scripts/ui/combat_hud.gd")
const PlanView := preload("res://scripts/ui/plan_view.gd")
const DevOverlays := preload("res://scripts/dev_overlays.gd")
const DevRender := preload("res://scripts/dev_render.gd")
var dev_render: DevRender  # developer builds only
const UiInspector := preload("res://scripts/ui_inspector.gd")
const OptionsPanel := preload("res://scripts/ui/options_panel.gd")
const WorldMap := preload("res://scripts/ui/world_map.gd")
const Quality := preload("res://scripts/quality.gd")
var quality: Quality
const DisplayPrefs := preload("res://scripts/ui/display_prefs.gd")
const Preferences := preload("res://scripts/preferences.gd")
const Phone := preload("res://scripts/phone.gd")
const ContentFolder := preload("res://scripts/content_folder.gd")
const TouchInput := preload("res://scripts/touch_input.gd")
const PhoneDetail := preload("res://scripts/phone_detail.gd")
const HitBadge := preload("res://scripts/hit_badge.gd")
const Keybinds := preload("res://scripts/ui/keybinds.gd")
const Accessibility := preload("res://scripts/ui/accessibility.gd")
const QuestGuide := preload("res://scripts/quest_guide.gd")
const JournalPanel := preload("res://scripts/ui/journal_panel.gd")
const QuestBook := preload("res://scripts/ui/quest_book.gd")
const TrackerPanel := preload("res://scripts/ui/tracker_panel.gd")
const Goals := preload("res://scripts/ui/goals.gd")
const QuestCard := preload("res://scripts/ui/quest_card.gd")
const LevelCard := preload("res://scripts/ui/level_card.gd")
const CharacterPanel := preload("res://scripts/ui/character_panel.gd")
const AbilityState := preload("res://scripts/ui/ability_state.gd")
const AbilityBar := preload("res://scripts/ui/ability_bar.gd")
const AbilityBook := preload("res://scripts/ui/ability_book.gd")
const HelpPanel := preload("res://scripts/ui/help_panel.gd")
const GroundItems := preload("res://scripts/ground_items.gd")
const WorkJolt := preload("res://scripts/work_jolt.gd")
var _jolt := WorkJolt.new()
const RecoveryCache := preload("res://scripts/recovery_cache.gd")
const SettingsScreen := preload("res://scripts/ui/settings_screen.gd")
const UiTheme := preload("res://scripts/ui/ui_theme.gd")
const HoverTip := preload("res://scripts/ui/hover_tip.gd")
const HoverFrame := preload("res://scripts/ui/hover_frame.gd")
const EditorMode := preload("res://scripts/editor/editor_mode.gd")
const DataEditor := preload("res://scripts/editor/data/data_editor.gd")
const UiEditor := preload("res://scripts/editor/ui/ui_editor.gd")

## Rays hitting the ground further away than this are ignored (near-horizon clicks give absurd tiles).
const MAX_CLICK_DISTANCE := 150.0
const ARRIVE_EPSILON := 0.05
## A target answered at once stays marked this long, so the click still registers.
const MIN_MARK_SECONDS := 0.6

## Emitted from `_ready` when the local server could not be started or the login was refused.
signal start_failed(message: String)
## The player chose Log out; the server has stopped.
signal logged_out
## The server went away mid-play: the player is sent back to the login screen with the reason.
signal connection_lost(message: String)

## Who to log in as, and which database file the local server uses. Set before adding the node to the tree; the
## defaults come from `--name=` / `--db=` and then from the user data directory.
var player_name := ""
var db_path := ""

var conn: Node
var rig: Node3D
var run_enabled := true
var views: Dictionary = {}  # entity id -> EntityView
var _firing := 0  # the ability last queued, to be named over the player when the server starts it
var map: Node3D
var _backdrop: MeshInstance3D
var _horizon: Node3D
var _region_card: CanvasLayer
var _studio := false  # standing in a studio square (`area_look.gd`): no sky, skyline or drifting things
var _district: District
var _places: Array[District] = []
var _night := false  # under a district's own night sky
var _env: Environment
var _sun: DirectionalLight3D
## The level the player stands on: 0 the ground, below ground negative.
var plane := 0
var destination := Vector2i.ZERO
var has_destination := false
var npcs: Dictionary = {}  # entity id -> NPC definition
var energy := 100.0  # percent, as last told by the server
var menu: PanelContainer
var haul_timer: Label  # how long is left to fetch what was dropped on being knocked out
var minimap: Control
var messages: ScrollContainer
var chat: VBoxContainer
var dev_view: DevView  # the F1 overlay
var banner: Banner  # quests begun
var quest_card: Control  # a quest finished
var level_card: Control  # a level gained
var combat_hud: CombatHud
var _startup_commands: Array = []  # `--cmd="::tele 476 17;::var crossing 2"`, sent once when in the world (dev builds)
## Whether tall things outside the City fade when they hide the player (Graphics page), and how far.
var see_through := true
const GHOST := 0.85
var _quest_states := {}  # quest name -> its journal state, once the server has told us our vars
var overlays: DevOverlays  # developer builds only draw anything
var options: OptionsPanel  # the Settings window
var world_map: WorldMap
var preferences: Preferences
var binds: RefCounted = Keybinds.new()  # which keys do what
var _clock := 0  # when logging in began, and its last stage
var _clock_last := 0
## A frame part slower than this is printed as a `[hitch]` in debug builds.
const HITCH_MS := 100
## Seconds between `[perf]` lines in debug builds.
const PERF_EVERY := 4.0
var _perf_frames := 0
var _perf_time := 0.0
var _perf_worst := 0.0
var _stages_left := 3
## Over everything until the first complete frame: before it the camera has no player and shows the bare scene.
var _cover: CanvasLayer
var journal: Control
var tracker: Control
var character: Control
var abilities := AbilityState.new()
var ability_bar: AbilityBar
var ability_book: AbilityBook
var _levels := {}  # skill name -> level
var _worn_ids: Array = []
## Entity ids whose next hit has been shown as a shot.
var _shooters := {}
var help: Control
var quest_book: Control
const RAY_STEP := 0.25
const RAY_REACH := 150.0
var _health := Vector2i.ZERO  # own current and maximum
var _targeted := -1  # the one whose name and bar the enemy strip stands in for
## Takes up changed interface files, in developer builds.
var ui_watch: UiWatch
## The inventory, made from its file.
var bag_window: BuiltWindow
var slot_panels := {}  # window id -> its slot grid
var bank: BankPanel
var departures: DeparturesPanel
var ride_overlay: RideOverlay
var _ui_layer: CanvasLayer
var departure: DepartureEffect  # the dissolve while a jump is announced
var trams: TramFleet
## Where the tram we are on started and how long its ride is (in tiles), for the progress bar.
var _ride := {}
var plan_view: PlanView  # `::plan`, made when first asked for
## The camera as it was before the ride in on the cart turned it: pitch and distance, to give back at the end.
var _before_cart := {}
## The camera on the way in: it holds on where the cart came from, then swings round to face the town, craning up over the cargo on the way.
const CART_SHOT := [
	{"at": 0.0, "yaw": 1.4, "pitch": 0.56, "distance": 10.5},
	{"at": 1.6, "yaw": 1.4, "pitch": 0.56},
	{"at": 4.1, "pitch": 0.95},
	{"at": 6.6, "yaw": -1.2, "pitch": 0.56},
]
## The camera in each shot the ride in opens with. Out of the tunnel: low in front of the cart, looking back at the
## mouth, then round to its shoulder as the wheat opens up. Past Array Halt: from behind, looking ahead along the
## track with the solar field south of it, then swinging round as the cart passes the halt, to look back at the
## panels over the line.
const INTRO_SHOTS := [
	[
		{"at": 0.0, "yaw": 1.57, "pitch": 0.10, "distance": 11.0, "east": 0.0, "north": 0.0},
		{"at": 3.0, "yaw": 1.57, "pitch": 0.13},
		{"at": 10.5, "yaw": -1.22, "pitch": 0.30, "distance": 15.0},
		{"at": 12.0, "pitch": 0.36},
	],
	[
		{"at": 0.0, "yaw": -1.15, "pitch": 0.16, "distance": 22.0, "east": 0.0, "north": 5.0},
		{"at": 5.0, "yaw": -0.35, "pitch": 0.24, "distance": 27.0, "north": 8.0},
		{"at": 7.5, "pitch": 0.50},
		{"at": 9.0, "yaw": 0.55, "pitch": 0.48, "distance": 25.0, "north": 6.0},
		{"at": 12.5, "yaw": 0.85, "pitch": 0.34, "distance": 22.0, "north": 4.0},
	],
]
var cinema: IntroCinema
## Off the cart, the camera goes out over the town, round it, and comes down behind the player, who faces south into
## it, at their own tilt and zoom. Seconds, radians and tiles.
const LOOK_ROUND_SECONDS := 10.0
const LOOK_ROUND_OUT := 2.4
const LOOK_ROUND_IN := 7.0
const LOOK_ROUND_PITCH := 0.72
const LOOK_ROUND_DISTANCE := 44.0
const LOOK_ROUND_NORTH := -20.0
## The camera looks south from here, and turns at least this far to get there.
const LOOK_ROUND_YAW := PI
const LOOK_ROUND_LEAST := PI * 1.1
var shop: ShopPanel
var making: MakePanel
var dialogue: DialoguePanel
## The dialogue sits this far from the screen's foot: over the ability bar's default place (82 high, 8 up) and a gap.
const DIALOGUE_FOOT := 98
var xp_drops: XpDrops
var notices: Notice
var guide: Node3D
var veils := {}  # window id -> the shade over it while the bank or a shop is open
var ground: Node3D  # the items lying about
var cache: Node3D  # what we dropped when knocked out
var using := {}  # {slot, name, item} while a carried item is selected for use
var windows: Control
var settings: Control
var last_layout_sent := ""
var destination_marker: Node3D
var target_marker: Node3D
var _selected: Dictionary = {}  # the target an option was chosen on, until it answers
var _selected_for := 0.0
## What the player is doing something to, until they do something else: what game messages are about.
var _acting: Dictionary = {}
var _answered := false

var _library: RefCounted
var hover_frame: Control  # corner brackets round what is under the pointer
var tooltip: PanelContainer  # what a left click would do, by the pointer
var _pointer_gone := false  # the mouse has left the game window
var _highlighted: Node3D
var _highlight: StandardMaterial3D
var editor: EditorMode  # the map editor, developer builds only, made when first opened
var data_editor: DataEditor  # the data editor, likewise
var ui_editor: UiEditor  # the interface editor, likewise
var _data_changed := PackedStringArray()  # the keys the reload under way is for
var _data_then := Callable()

var _banner: PanelContainer
var _banner_label: Label

func _exit_tree() -> void:
	HitBadge.release()

func _ready() -> void:
	Keybinds.current = binds
	if OS.is_debug_build():
		for command in _cmdline_value("--cmd=").split(";", false):
			_startup_commands.append(command.strip_edges())
	_clock = Time.get_ticks_msec()
	_clock_last = _clock
	if OS.is_debug_build():  # before any mesh is made, for the wireframes
		dev_render = DevRender.new(self)
		add_child(dev_render)
	Cursors.use()
	if Phone.touch():  # before anything of the world is made
		add_child(PhoneDetail.new())
	_build_environment()
	_build_map()
	_build_backdrop()
	_horizon = Horizon.new()
	add_child(_horizon)
	_district = District.new(DISTRICT_DATA)
	add_child(_district)
	for file in ResourceLoader.list_directory(PLACE_LIFE):
		if file.ends_with(".json"):
			_places.append(District.new(PLACE_LIFE.path_join(file)))
			add_child(_places[-1])
	add_child(_weather)
	_build_markers()
	_build_ui()
	_build_cover()
	_stage("scene and interface built")
	ground = GroundItems.new()
	ground.library = _library
	add_child(ground)
	cache = RecoveryCache.new()
	cache.library = _library
	add_child(cache)
	guide = QuestGuide.new()
	guide.quests = _library.quests() if _library != null else []
	add_child(guide)
	_show_journal()
	quality = Quality.new()
	quality.world = self
	quality.attach(_env, _sun)
	add_child(quality)
	rig = CameraRig.new()
	add_child(rig)
	notices.camera = rig.camera
	conn = ClassDB.instantiate("GameConnection")
	add_child(conn)
	chat.max_chars = conn.max_chat_chars()
	slot_panels.skills.unlocks = _library.unlocks() if _library != null else []
	slot_panels.skills.show_skills(conn.untrained_skills())
	help.show_commands(conn.commands())
	if OS.is_debug_build():
		chat.completions = PackedStringArray(conn.commands().map(func(c: Dictionary) -> String: return c.name))
		chat.completions.append_array(["::show", "::shot", "::plan", "::view"])
		help.show_places(conn.places())
		help.show_commands([{"name": "::show", "args": "<%s> | off" % "|".join(DevOverlays.NAMES.keys()),
			"does": "Switch a debug overlay on or off. Also under Settings in the Esc screen."},
			{"name": "::shot", "args": "[name] [seconds]", "does": "Save a screenshot to target/shots/ in the repository."},
			{"name": "::plan", "args": "", "does": "The world around you from above, color-coded, to compare with a blueprint. Drag, scroll, Esc."},
			{"name": "::view", "args": "<%s> | reset" % "|".join(DevRender.MODES.keys()),
				"does": "Draw the world another way. reset also shows anything hidden under Settings."}])
	_apply_preferences()
	if OS.is_debug_build() and not Phone.packaged():
		ui_watch = UiWatch.new()
		ui_watch.reloaded.connect(func(wrong: String) -> void:
			notify("The interface was read again." if wrong.is_empty() else "content/ui: " + wrong))
		add_child(ui_watch)
	bank.conn = conn
	bag_window.conn = conn
	shop.conn = conn
	making.conn = conn
	conn.set_dev(OS.is_debug_build())  # `::item` and friends, on our own server only
	var link := get_node_or_null("/root/JigLink")
	if link != null and OS.is_debug_build():
		link.say_requested.connect(_say)
	if not conn.start_local(_server_path(), content_path(), _db_path(), _player_name()):
		_show_banner(conn.last_error())
		start_failed.emit.call_deferred(conn.last_error())
	if Phone.touch():
		add_child(TouchInput.new(self))
	_stage("server started and connected")

## Debug builds print the frame rate, frame time and draw load every few seconds, for measuring a place against the budget.
func _report_perf(delta: float) -> void:
	if not OS.is_debug_build():
		return
	_perf_frames += 1
	_perf_time += delta
	_perf_worst = maxf(_perf_worst, delta)
	if _perf_time < PERF_EVERY:
		return
	print("[perf] %d fps, mean %.1f ms, worst %.1f ms, %d draw calls, %d objects, %d primitives (tile %s)" % [
			roundi(_perf_frames / _perf_time), _perf_time / _perf_frames * 1000.0, _perf_worst * 1000.0,
			Performance.get_monitor(Performance.RENDER_TOTAL_DRAW_CALLS_IN_FRAME),
			Performance.get_monitor(Performance.RENDER_TOTAL_OBJECTS_IN_FRAME),
			Performance.get_monitor(Performance.RENDER_TOTAL_PRIMITIVES_IN_FRAME),
			TileSpace.to_tile(views[conn.own_id()].position) if views.has(conn.own_id()) else "-"])
	_perf_frames = 0
	_perf_time = 0.0
	_perf_worst = 0.0

## Debug builds name any part of a frame that took over `HITCH_MS`, so a stall says what it was.
func _slow(what: String, since_usec: int) -> void:
	if OS.is_debug_build() and Time.get_ticks_usec() - since_usec > HITCH_MS * 1000:
		print("[hitch] %s: %d ms (%d ms since Play)" % [what, (Time.get_ticks_usec() - since_usec) / 1000, Time.get_ticks_msec() - _clock])

## Debug builds say how long each part of logging in took, for finding what is slow.
func _stage(what: String) -> void:
	if not OS.is_debug_build():
		return
	var now := Time.get_ticks_msec()
	print("[login] %s: %d ms (%d ms since Play)" % [what, now - _clock_last, now - _clock])
	_clock_last = now

# ---- input ----

## A click anywhere but the chat's own window leaves chat, so that game keys are not typed into it. The click goes on
## to do what it does. Scrolling and turning the camera leave chat alone.
func _input(event: InputEvent) -> void:
	if editing_map() or editing_data() or editing_ui():
		return
	if cinema != null and cinema.active and event is InputEventKey:
		if event.pressed and not event.echo and event.keycode in [KEY_SPACE, KEY_ESCAPE]:
			skip_cinema()
		get_viewport().set_input_as_handled()
		return
	if event is InputEventMouseButton and event.pressed \
			and (event.button_index == MOUSE_BUTTON_LEFT or event.button_index == MOUSE_BUTTON_RIGHT) \
			and chat.active() and not windows.window_rect("messages").has_point(event.position):
		chat.deactivate()
	# A click on any other part of the interface ends a Use. The world, the inventory and the menu decide for themselves.
	if event is InputEventMouseButton and event.pressed and event.button_index == MOUSE_BUTTON_LEFT \
			and not using.is_empty() and windows.covers(event.position) \
			and not windows.window_rect("inventory").has_point(event.position) \
			and not (menu.visible and menu.get_global_rect().has_point(event.position)):
		stop_using()

func skip_cinema() -> void:
	if _can_send():
		cinema.skip()
		conn.skip_arrival()

func _unhandled_input(event: InputEvent) -> void:
	if editing_map() or editing_data() or editing_ui():
		return
	if event is InputEventKey and event.pressed and not event.echo and event.keycode == KEY_F4 and OS.is_debug_build() \
			and _can_send() and not cinema.active and not riding:
		open_editor()
		get_viewport().set_input_as_handled()
	elif event is InputEventKey and event.pressed and not event.echo and event.keycode == KEY_F6 and OS.is_debug_build() \
			and _can_send() and not cinema.active and not riding:
		open_data_editor(key_at(get_viewport().get_mouse_position()))
		get_viewport().set_input_as_handled()
	elif event is InputEventKey and event.pressed and not event.echo and event.keycode == KEY_F7 and OS.is_debug_build() \
			and _can_send() and not cinema.active and not riding:
		open_ui_editor(window_at(get_viewport().get_mouse_position()))
		get_viewport().set_input_as_handled()
	elif event is InputEventKey and event.pressed and not event.echo and event.keycode == KEY_F1:
		dev_view.cycle()
		_remember_dev_view()
		options.refresh(dev_view.mode, overlays.shown())
	elif event is InputEventKey and event.pressed and not event.echo and event.keycode == KEY_F2:
		help.toggle()
	elif event is InputEventKey and event.pressed and not event.echo and event.keycode == KEY_ESCAPE:
		_escape()
	elif settings.visible or (event is InputEventKey and (chat.active() or typing_amount())):
		return
	elif event is InputEventKey and event.pressed and not event.echo and dialogue.key(event.keycode):
		get_viewport().set_input_as_handled()
	elif event is InputEventKey and event.pressed and not event.echo and not event.alt_pressed \
			and (event.keycode == KEY_ENTER or event.keycode == KEY_KP_ENTER):
		_open_chat()
	elif event is InputEventMouseButton and event.pressed and event.button_index == MOUSE_BUTTON_LEFT \
			and event.alt_pressed and OS.is_debug_build():
		inspect_at(event.position)
	elif event is InputEventMouseButton and event.pressed and event.button_index == MOUSE_BUTTON_LEFT:
		click_at(event.position)
	elif event is InputEventMouseButton and event.pressed and event.button_index == MOUSE_BUTTON_RIGHT:
		open_menu(event.position)
	elif event is InputEventKey and event.pressed and not event.echo and binds.matches("lock", event):
		windows.set_locked(not windows.locked())
	elif event is InputEventKey and event.pressed and not event.echo and binds.matches("run", event):
		toggle_run()
	elif event is InputEventKey and event.pressed and not event.echo and binds.matches("map", event):
		_toggle_map()
	elif event is InputEventKey and event.pressed and not event.echo and binds.slot_of(event) >= 0:
		ability_bar.press_slot(binds.slot_of(event))

# ---- the data editor ----

func editing_data() -> bool:
	return data_editor != null and data_editor.visible

## With the definition of `key` shown, or the one last looked at.
func open_data_editor(key := "") -> void:
	if data_editor == null:
		var made := DataEditor.new(self, content_path())
		add_child(made)
		if not made.open_content():
			made.queue_free()
			messages.add_line("The data editor could not open the content; see the output.")
			return
		data_editor = made
	menu.close()
	tooltip.visible = false
	data_editor.enter(key)

# ---- the interface editor ----

func editing_ui() -> bool:
	return ui_editor != null and ui_editor.visible

## The window made from a file at a screen point, or "".
func window_at(point: Vector2) -> String:
	var found := ""
	for one: BuiltWindow in get_tree().get_nodes_in_group(BuiltWindow.GROUP):
		if one.is_visible_in_tree() and one.get_global_rect().has_point(point) and (found.is_empty() or one.window.place == "center"):
			found = one.id()
	return found

## `F7` in developer builds: the interface editor over the game, on the window `id`.
func open_ui_editor(id := "") -> void:
	if ui_editor == null:
		var made := UiEditor.new(self, content_path())
		add_child(made)
		if not made.open_content():
			made.queue_free()
			messages.add_line("The interface editor could not open the files; see the output.")
			return
		ui_editor = made
	menu.close()
	tooltip.visible = false
	ui_editor.enter(id)

## The definitions were edited and saved: have the server take them up, then the client. `then.call(ok, message)`.
func reload_data(changed: PackedStringArray, then: Callable) -> void:
	_data_changed = changed
	_data_then = then
	if not say_to_server("::reload data"):
		_data_then = Callable()
		then.call(false, "Saved, but the server is not there to take it up.")

func _on_data_reloaded(text: String) -> void:
	var then := _data_then
	var changed := _data_changed
	_data_then = Callable()
	_data_changed = PackedStringArray()
	if text == "Data reloaded.":
		_take_definitions(changed)
		if not then.is_valid() and editor != null:
			editor.definitions_changed()  # edited outside the game
	if then.is_valid():
		then.call(text == "Data reloaded.", text)

## Read the definitions again from disk, and show anew what `changed` (or anything, if that is empty) may have changed.
func _take_definitions(changed: PackedStringArray) -> void:
	var path := content_path()
	if _library == null or not _library.load(path) or not _library.load_squares(path) or not _library.load_collision(path):
		push_error("content: %s" % (_library.last_error() if _library != null else "no library"))
		return
	SkillBook.load_from(_library)
	abilities.load_from(_library)
	slot_panels.skills.unlocks = _library.unlocks()
	guide.quests = _library.quests()
	var kinds := {}
	for key: String in changed:
		kinds[key.get_slice(".", 0)] = true
	if editing_map():
		editor.show_maps_on_leaving()
	elif changed.is_empty() or kinds.has("object") or kinds.has("var"):
		reload_maps()
	if changed.is_empty() or kinds.has("npc"):
		for id: int in npcs.keys():
			var content: int = npcs[id].content
			var def: Dictionary = _library.npc(content)
			if changed.is_empty() or changed.has(def.get("key", "")):
				_remove_view(id)
				_add_npc(id, content)
	_mark_quests()
	_show_journal()
	for panel: CanvasItem in find_children("*", "Control", true, false):
		if panel.get("library") == _library:
			panel.queue_redraw()

## The definition of what is under the pointer, or "".
func key_at(pos: Vector2) -> String:
	if windows.covers(pos):
		return ""
	var there := targets_at(pos)
	# What the tooltip names comes before a lamp that happens to stand in front of it.
	for target: Dictionary in there:
		if not target.options.is_empty():
			return target.get("key", "")
	return there[0].get("key", "") if not there.is_empty() else ""

## Where the character is, as the content writes a place.
func standing() -> Array:
	var at := TileSpace.to_tile(views[conn.own_id()].position) if views.has(conn.own_id()) else Vector2i.ZERO
	return [at.x, at.y, plane]

## The map editor with `key` in hand.
func place_from_data(key: String) -> void:
	open_editor()
	if editing_map():
		editor.take_up(key)

# ---- the map editor ----

func editing_map() -> bool:
	return editor != null and editor.active

func open_editor() -> void:
	if editor == null:
		editor = EditorMode.new(self)
		add_child(editor)
	editor.enter()

## Read the maps again from disk, after the editor has saved them.
func reload_maps() -> void:
	if _library == null:
		return
	var path := content_path()
	if not _library.load_squares(path) or not _library.load_collision(path):
		push_error("maps: %s" % _library.last_error())
		return
	TileSpace.set_hills(_library.hills())
	var picked_clean: Dictionary = map.exhausted()
	map.queue_free()
	map = MapView.new()
	map.library = _library
	add_child(map)
	for thing: Vector4i in picked_clean:
		map.set_exhausted(thing, true)
	minimap.repaint()
	world_map.repaint()

## A chat line for the server, sent by the editor. False if there is no server to hear it.
func say_to_server(text: String) -> bool:
	return _say(text)

func quit_now() -> void:
	_quit()

func _toggle_map() -> void:
	var me: int = conn.own_id()
	if views.has(me):
		world_map.library = _library
		world_map.toggle_at(Vector2(conn.entity_position(me)))

## One step back out: the bank, shop, make window or conversation closes or editing ends, else the screen closes or opens.
func _escape() -> void:
	stop_using()
	if plan_view != null and plan_view.visible:
		plan_view.close()
	elif typing_amount():
		bank.picks.stop_typing()
		bank.search.release_focus()
		shop.stop_typing()
		making.picks.stop_typing()
	elif help.visible and not settings.visible:
		help.close()
	elif options.visible and not settings.visible:
		options.close()
	elif quest_book.visible and not settings.visible:
		quest_book.close()
	elif world_map.visible and not settings.visible:
		world_map.close()
	elif departures.visible:
		departures.close()
	elif _panel() != null:
		menu.close()
		_panel().dismiss()
		_shade_windows()
	elif dialogue.visible:
		dialogue.dismiss()
	elif windows.editing():
		windows.set_editing(false)
	elif settings.visible:
		settings.close()
	else:
		menu.close()
		settings.open()

## `::show <overlay> | off`.
func _show_command(what: String) -> void:
	if what == "off":
		for name: String in overlays.shown():
			overlays.set_on(name, false)
	elif DevOverlays.NAMES.has(what):
		overlays.set_on(what, not overlays.is_on(what))
	else:
		messages.add_line("Usage: ::show <%s> | off" % "|".join(DevOverlays.NAMES.keys()))
		return
	options.refresh(dev_view.mode, overlays.shown())

func open_options() -> void:
	settings.close()
	help.close()
	options.refresh(dev_view.mode, overlays.shown())
	options.open()

## Smoke tests and screenshots start from the defaults and leave the player's own settings alone.
func _apply_preferences() -> void:
	var scripted := Array(OS.get_cmdline_user_args()).any(func(a: String) -> bool:
		return a.begins_with("--screenshot=") or a.begins_with("--route-profile=") or a.begins_with("--quit-after"))
	preferences = Preferences.new("" if scripted else Preferences.DEFAULT_PATH)
	binds.use(preferences)
	dev_view.set_mode(preferences.read("display", "dev_view", int(dev_view.mode)))
	if OS.is_debug_build():
		for name: String in DevOverlays.NAMES:
			overlays.set_on(name, preferences.read("overlays", name, false))
	overlays.changed.connect(func() -> void:
		for name: String in DevOverlays.NAMES:
			preferences.write("overlays", name, overlays.is_on(name)))
	var opacity: float = clampf(preferences.read("display", "window_opacity", 1.0), UiTheme.MIN_OPACITY, 1.0)
	var through: bool = preferences.read("display", "click_through", false)
	windows.set_opacity(opacity)
	windows.set_click_through(through)
	var scale_percent: int = clampi(preferences.read("display", "interface_scale", Phone.interface_scale(get_window().size)), 75, 200)
	get_window().content_scale_factor = scale_percent / 100.0
	options.show_window_settings(opacity, through, scale_percent)
	options.scale_changed.connect(func(percent: int) -> void:
		get_window().content_scale_factor = percent / 100.0
		preferences.write("display", "interface_scale", percent))
	options.opacity_changed.connect(func(value: float) -> void:
		windows.set_opacity(value)
		preferences.write("display", "window_opacity", value))
	options.click_through_toggled.connect(func(on: bool) -> void:
		windows.set_click_through(on)
		preferences.write("display", "click_through", on))
	var graphics := {}
	for name: String in DisplayPrefs.DEFAULTS:
		var usual: Variant = DisplayPrefs.DEFAULTS[name]
		graphics[name] = DisplayPrefs.clean(name, preferences.read("graphics", name, usual))
		# Only what was changed is applied: the window is otherwise left as it was opened.
		if graphics[name] != usual:
			DisplayPrefs.apply(name, graphics[name], rig)
	see_through = graphics.see_through
	options.show_graphics(graphics)
	var saved := {"shadows": preferences.read("graphics", "shadows", true)}
	for effect: Dictionary in Quality.EFFECTS:
		var level: int = preferences.read("graphics", effect.id, -1)
		if level >= 0:
			saved[effect.id] = level
	quality.choose(Quality.clean(saved))
	options.show_quality(quality.values)
	quality.flipped.connect(options.show_quality)
	options.quality_picked.connect(func(levels: Dictionary) -> void:
		quality.choose(levels)
		for id: String in levels:
			preferences.write("graphics", id, levels[id]))
	options.graphics_changed.connect(func(name: String, value: Variant) -> void:
		if name == "see_through":
			see_through = value
		DisplayPrefs.apply(name, value, rig)
		preferences.write("graphics", name, value))
	Accessibility.reduced_motion = preferences.read("access", "reduced_motion", false)
	Accessibility.reduced_flicker = preferences.read("access", "reduced_flicker", false)
	options.show_accessibility(Accessibility.reduced_motion, Accessibility.reduced_flicker)
	options.accessibility_toggled.connect(func(name: String, on: bool) -> void:
		if name == "reduced_motion":
			Accessibility.reduced_motion = on
		else:
			Accessibility.reduced_flicker = on
		preferences.write("access", name, on))

func _remember_dev_view() -> void:
	preferences.write("display", "dev_view", int(dev_view.mode))

func _draw_overlays() -> void:
	var own: int = conn.own_id()
	if overlays.shown().is_empty() or not views.has(own):
		return
	var mouse := get_viewport().get_mouse_position()
	var pointer: Variant = tile_at_screen(mouse) if overlays.is_on("path") and pointer_in_world(mouse) else null
	var ids := {}
	if overlays.is_on("ids"):
		for id: int in views:
			ids[id] = [str(id), views[id].position + Vector3.UP * 0.05]
		for tile: Vector2i in ground.ids_by_tile():
			var there: Array = ground.ids_by_tile()[tile]
			ids[tile] = [" ".join(there.map(func(g: int) -> String: return "g%d" % g)),
				TileSpace.to_world(Vector2(tile), 0.05)]
	var squares: Dictionary = map.square_states() if overlays.is_on("chunks") else {}
	overlays.update(_library, TileSpace.to_tile(views[own].position), plane, pointer, ids, squares)

## The enemy strip, what is true of us and the low health rim, from what the views already know.
func _draw_combat(delta: float) -> void:
	var shown := {}
	var head := Vector2.ZERO
	if views.has(combat_hud.target) and npcs.has(combat_hud.target):
		var def: Dictionary = npcs[combat_hud.target]
		var view: Node3D = views[combat_hud.target]
		var health: Vector2i = view.health()
		shown = {"name": def.name, "level": def.level, "current": health.x, "max": health.y,
			"effects": view.effects_text()}
		head = rig.camera.unproject_position(view.position + Vector3.UP * (view.bounds().size.y + 0.1))
	combat_hud.show_target(shown, head, delta)
	var fought: int = combat_hud.target if combat_hud.strip_rect().size != Vector2.ZERO else -1
	if fought != _targeted:
		if views.has(_targeted):
			views[_targeted].set_targeted(false)
		if views.has(fought):
			views[fought].set_targeted(true)
		_targeted = fought
	var own: int = conn.own_id()
	var bar: Rect2 = windows.window_rect("bar")
	combat_hud.show_self(views[own].effects() if views.has(own) else {}, _health.x, _health.y,
		Vector2(bar.get_center().x, bar.position.y), delta)

## A blow or shot between us and a creature makes it the target. One we are hitting counts over one hitting us.
func _engage(attacker: int, target: int) -> void:
	var own: int = conn.own_id()
	if attacker == own and npcs.has(target):
		combat_hud.engage(target)
	elif target == own and npcs.has(attacker) and (combat_hud.target < 0 or combat_hud.target == attacker):
		combat_hud.engage(attacker)

## A quest that has left "new" since we last looked has just been begun.
func _announce_quests() -> void:
	var first := _quest_states.is_empty()
	for entry: Dictionary in guide.journal():
		if not first and _quest_states.get(entry.name) == "new" and entry.state != "new":
			banner.announce("New quest: %s" % entry.name, entry.text if entry.state == "active" else "")
			# A quest just begun is pinned; after that it is up to the player.
			var pins: Array = windows.pins().duplicate()
			if not pins.has(entry.name):
				pins.append(entry.name)
				windows.set_pins(pins)
		if not first and _quest_states.get(entry.name, "new") != "done" and entry.state == "done":
			quest_card.show_quest(entry)
			messages.add_line("Quest complete: %s." % entry.name, "", UiTheme.AMBER)
		_quest_states[entry.name] = entry.state

func _open_chat() -> void:
	if windows.editing():
		return
	windows.show_window("messages")
	chat.activate()

## The line shows up when the server sends it back.
func _say(text: String) -> bool:
	if text.begins_with("::") and text.contains(";"):
		return _say_commands(text)
	if text == "::help":  # ours to answer
		help.open()
		return true
	if OS.is_debug_build() and (text == "::show" or text.begins_with("::show ")):  # ours too
		_show_command(text.trim_prefix("::show").strip_edges())
		return true
	if OS.is_debug_build() and text == "::plan":
		toggle_plan()
		return true
	if OS.is_debug_build() and (text == "::shot" or text.begins_with("::shot ")):  # and this
		_shot_command(text.trim_prefix("::shot").strip_edges())
		return true
	if dev_render != null and (text == "::view" or text.begins_with("::view ")):
		_view_command(text.trim_prefix("::view").strip_edges())
		return true
	if not _can_send():
		return false
	conn.say(text)
	return true

## `::tele market; ::view wireframe; ::item pry_bar`: ours are answered here, and the server's go as one message, since
## a tick takes only a few messages from a connection.
func _say_commands(text: String) -> bool:
	var theirs: PackedStringArray = []
	for part: String in text.split(";", false):
		var one := part.strip_edges()
		var word := one.get_slice(" ", 0)
		var ours := one == "::help" or (OS.is_debug_build() and word in ["::show", "::plan", "::shot", "::view"])
		if ours:
			_say(one)
		elif not one.is_empty():
			theirs.append(one)
	if theirs.is_empty():
		return true
	if not _can_send():
		return false
	conn.say(";".join(theirs))
	return true

## The camera's way round the town after the ride in, from `yaw`, ending at `pitch` and `distance`.
func _look_round(yaw: float, pitch: float, distance: float) -> Array:
	var behind := LOOK_ROUND_YAW
	while behind - yaw < LOOK_ROUND_LEAST:
		behind += TAU
	while behind - yaw >= LOOK_ROUND_LEAST + TAU:
		behind -= TAU
	var out := {"pitch": LOOK_ROUND_PITCH, "distance": LOOK_ROUND_DISTANCE, "north": LOOK_ROUND_NORTH}
	return [
		out.merged({"at": LOOK_ROUND_OUT}),
		out.merged({"at": LOOK_ROUND_IN}),
		{"at": LOOK_ROUND_SECONDS, "yaw": behind, "pitch": pitch, "distance": distance, "north": 0.0},
	]

## `::plan`: show or put away the plan of the world around the player, `span` tiles across.
func toggle_plan(span := 120.0) -> void:
	if plan_view == null:
		var layer := CanvasLayer.new()
		layer.layer = 20
		add_child(layer)
		plan_view = PlanView.new()
		layer.add_child(plan_view)
	if plan_view.visible:
		plan_view.close()
	elif views.has(conn.own_id()):
		plan_view.open(_library, Vector2(TileSpace.to_tile(views[conn.own_id()].position)), plane, span)

## `::view <mode> | reset`.
func _view_command(what: String) -> void:
	if what == "reset":
		dev_render.reset()
	elif not dev_render.set_mode(what):
		messages.add_line("Usage: ::view <%s> | reset" % "|".join(DevRender.MODES.keys()))

## `::shot [name] [seconds]`: a frame, now or after that many seconds, as `target/shots/<name>.png` in the repository
## (the time if no name).
func _shot_command(what: String) -> void:
	var words := what.split(" ", false)
	var delay := 0.0
	if not words.is_empty() and words[-1].is_valid_float():
		delay = clampf(words[-1].to_float(), 0.0, 60.0)
		words.remove_at(words.size() - 1)
	var name := "-".join(words).validate_filename()
	if name.is_empty():
		name = Time.get_datetime_string_from_system().replace(":", "-")
	var folder := ProjectSettings.globalize_path("res://").path_join("../target/shots").simplify_path()
	if delay > 0.0:
		await get_tree().create_timer(delay).timeout
	await RenderingServer.frame_post_draw
	var path := folder.path_join(name + ".png")
	var error := DirAccess.make_dir_recursive_absolute(folder)
	if error == OK:
		error = get_viewport().get_texture().get_image().save_png(path)
	messages.add_line("Saved %s" % path if error == OK else "Could not save %s: %s" % [path, error_string(error)])
	print("SHOT_SAVED:%s" % path if error == OK else "SHOT_FAILED:%s" % path)

func _notification(what: int) -> void:
	if what == NOTIFICATION_WM_MOUSE_EXIT:
		_pointer_gone = true
	elif what == NOTIFICATION_WM_MOUSE_ENTER:
		_pointer_gone = false
	elif what == NOTIFICATION_WM_GO_BACK_REQUEST:  # Android's back button
		skip_cinema() if cinema != null and cinema.active else _escape()

func _log_out() -> void:
	var leave_now := func() -> void:
		conn.shutdown()  # the server saves as it stops
		logged_out.emit()
	if editor != null:
		editor.guard(leave_now)  # unsaved map edits go with the world
	else:
		leave_now.call()

func _quit() -> void:
	conn.shutdown()
	get_tree().quit()

## Keep what the player arranged. The server sends it back at the next login.
func _on_layout_changed(text: String) -> void:
	last_layout_sent = text
	if _can_send():
		conn.set_layout(text)

func toggle_run() -> void:
	run_enabled = not run_enabled
	if _can_send():
		conn.set_run(run_enabled)

## Where a ray from the camera meets the ground the player stands on, or null.
func _ground_hit(from: Vector3, along: Vector3) -> Variant:
	if not TileSpace.hilly or TileSpace.below:
		return Plane(Vector3.UP, TileSpace.floor_y).intersects_ray(from, along)
	var above := func(at: Vector3) -> float: return at.y - TileSpace.floor_y - TileSpace.ground(Vector2(at.x, -at.z))
	var near := 0.0
	var far := 0.0
	# Walk along the ray until it is under the ground, then close in on where it went through.
	while above.call(from + along * far) > 0.0:
		near = far
		far += RAY_STEP
		if far > RAY_REACH:
			return null
	for i in 8:
		var middle := (near + far) / 2.0
		if above.call(from + along * middle) > 0.0:
			near = middle
		else:
			far = middle
	return from + along * far

## The tile under a screen position, or null if the ray misses the ground (sky, or too far away).
func tile_at_screen(pos: Vector2) -> Variant:
	var cam: Camera3D = rig.camera
	var hit: Variant = _ground_hit(cam.project_ray_origin(pos), cam.project_ray_normal(pos))
	if hit == null or (hit as Vector3).distance_to(cam.global_position) > MAX_CLICK_DISTANCE:
		return null
	return TileSpace.to_tile(hit)

## The things under a screen position, nearest first.
func targets_at(pos: Vector2) -> Array:
	var cam: Camera3D = rig.camera
	var from := cam.project_ray_origin(pos)
	var along := cam.project_ray_normal(pos)
	var all: Array = map.targets(from, along)
	all.append_array(ground.targets())
	all.append_array(cache.targets())
	for id: int in npcs:
		var def: Dictionary = npcs[id]
		all.append({"kind": "npc", "name": def.name, "examine": def.examine, "options": def.options,
			"level": def.level, "id": id, "node": views[id], "bounds": views[id].bounds(),
			"key": def.get("key", "")})
	return Interaction.along(all, from, along, MAX_CLICK_DISTANCE)

## `Alt`+click, in a debug build: ask our own dev server what it knows of the nearest thing under the pointer, else of the
## tile. The answer lands in Messages like any command's.
func inspect_at(pos: Vector2) -> void:
	var line := inspect_line(targets_at(pos), tile_at_screen(pos))
	if line.is_empty() or not _can_send():
		return
	conn.say(line)

## The `::inspect` line for what is at a point: the nearest thing under it (`targets` come nearest first), else the
## tile, else nothing. Creatures and ground items are asked for by id; an object or the recovery cache by the tile it
## stands on. `tile` is a Vector2i or null.
static func inspect_line(targets: Array, tile: Variant) -> String:
	if not targets.is_empty():
		var target: Dictionary = targets[0]
		match target.kind:
			"npc":
				return "::inspect npc %d" % target.id
			"item":
				return "::inspect item %d" % target.id
			"object":
				return "::inspect %d %d" % [target.x, target.y]
			"cache":
				if target.has("tile"):
					return "::inspect %d %d" % [target.tile.x, target.tile.y]
	if tile == null:
		return ""
	return "::inspect %d %d" % [tile.x, tile.y]

## Left click: the first option of what is there, else walk. Returns whether an intent was sent.
func click_at(pos: Vector2) -> bool:
	var first: Dictionary = _entries_at(pos)[0]
	if first.kind == "option" or first.kind == "useon":
		return perform(first)
	stop_using()
	return _walk(tile_at_screen(pos))

## What can be done at a screen position, the left click's choice first.
func _entries_at(pos: Variant) -> Array:
	var targets: Array = [] if pos == null else targets_at(pos)
	var walkable: bool = pos != null and tile_at_screen(pos) != null
	if using.is_empty():
		return Interaction.entries(targets, walkable)
	return Interaction.use_entries(targets, walkable, using.slot, using.name)

## We are on a Line tram: carried to the end of the line, taking no orders.
var riding := false

func open_menu(pos: Vector2) -> void:
	var tile: Variant = tile_at_screen(pos)
	var entries: Array = _entries_at(pos)
	for entry: Dictionary in entries:
		if entry.kind == "walk":
			entry.tile = tile
	menu.open(pos, entries)

## Carry out a menu entry. Returns whether an intent was sent.
func perform(entry: Dictionary) -> bool:
	match entry.kind:
		"walk":
			stop_using()
			return _walk(entry.tile)
		"cancel":
			stop_using()
		"use":
			_start_using(entry.target.slot)
		"panel":
			if _can_send():
				entry.run.call()
				return true
		"unequip":
			if _can_send():
				conn.unequip(entry.target.slot)
				return true
		"useon":
			stop_using()
			if not _can_send():
				return false
			var on: Dictionary = entry.target
			conn.use_item(entry.slot, on.kind, on.id, on.get("x", 0), on.get("y", 0), run_enabled)
			_mark(on)
			return true
		"examine":
			# Shown where it was asked for: at the menu's click, or at the pointer.
			var asked := get_viewport().get_mouse_position()
			if Time.get_ticks_msec() - menu.chosen_msec < 250:
				asked = menu.opened_at
			notify(entry.target.examine, entry.target, asked)
		"option":
			if not _can_send():
				return false
			var target: Dictionary = entry.target
			match target.kind:
				"npc": conn.interact_npc(target.id, entry.option, run_enabled)
				"item": conn.pick_up(target.id, run_enabled)
				"cache": conn.recover_cache(run_enabled)
				_: conn.interact_object(target.id, target.x, target.y, entry.option, run_enabled)
			_mark(target)
			return true
	return false

## Mark what is being walked up to.
func _mark(target: Dictionary) -> void:
	has_destination = false
	_selected = target
	_acting = target
	target_marker.restart()
	_selected_for = 0.0
	_answered = false

# ---- the bank, shops and stations ----

## Whichever is open over the middle of the screen, or null.
func _panel() -> Control:
	if bank.visible:
		return bank
	if shop.visible:
		return shop
	return making if making.visible else null

func typing_amount() -> bool:
	return bank.picks.typing() or bank.search.has_focus() or shop.typing() or making.picks.typing()

## While the bank or a shop is open the ordinary inventory and gear windows are out of use. Read from what is shown, since one may
## close just after the other has opened.
func _shade_windows() -> void:
	for id: String in veils:
		var shut := [bank, shop].any(func(panel: Control) -> bool: return panel.visible and panel.window.suspends.has(id))
		veils[id].set_shut(shut)
		slot_panels[id].locked = shut

func _open_bank(items: Array) -> void:
	stop_using()
	menu.close()
	bank.open(items)
	_shade_windows()

func _open_shop(id: int, items: Array) -> void:
	stop_using()
	menu.close()
	shop.open(id, items)
	_shade_windows()

## Making uses what is carried, so the windows stay in use.
func _open_make(station: int) -> void:
	stop_using()
	menu.close()
	making.open(station)

## The server closed one.
func _close_panel(panel: Control) -> void:
	menu.close()
	panel.close()
	_shade_windows()

# ---- the inventory ----

func _start_using(slot: int) -> void:
	var bag: Control = slot_panels.inventory
	if not bag.items.has(slot):
		return
	using = {"slot": slot, "name": bag.info(slot).name, "item": bag.items[slot].item}
	bag.selected = slot

func stop_using() -> void:
	using = {}
	if slot_panels.has("inventory"):
		slot_panels.inventory.selected = -1

## A left click on a slot while something is being used: use it on what is there. The same slot or an empty one ends it.
func _use_on_slot(_node: String, slot: int) -> bool:
	if using.is_empty():
		return false
	var from: int = using.slot
	stop_using()
	if slot != from and slot_panels.inventory.items.has(slot) and _can_send():
		conn.use_item(from, "slot", slot, 0, 0, false)
	return true

## What can be done with a worn item, the left click's choice first.
func _worn_entries(slot: int) -> Array:
	var def: Dictionary = slot_panels.equipment.info(slot)
	var target := {"kind": "item", "name": def.name, "examine": def.examine, "level": 0, "slot": slot}
	return [{"kind": "unequip", "target": target}, {"kind": "examine", "target": target}, {"kind": "cancel"}]

## What can be done with a fitted implant: only a look at it. Dr. Lask takes them out.
func _implant_entries(slot: int) -> Array:
	var def: Dictionary = slot_panels.equipment.implants.info(slot)
	var target := {"kind": "item", "name": def.name, "examine": def.examine, "level": 0, "slot": slot}
	return [{"kind": "examine", "target": target}, {"kind": "cancel"}]

## The charge orb and the ability bar follow what is fitted and what is left in it.
func _show_charge() -> void:
	var page: Control = slot_panels.equipment.implants
	ability_bar.set_fitted(not page.items.is_empty())
	abilities.set_charge(page.charge)

## The models that show for these item ids.
func _worn_models(ids: Array) -> Array:
	var models := []
	for id: int in ids:
		var model: String = _library.item(id).get("worn_model", "") if _library != null else ""
		if not model.is_empty():
			models.append(model)
	return models

## The carried item in a slot, as a target.
func _carried(slot: int) -> Dictionary:
	var def: Dictionary = slot_panels.inventory.info(slot)
	return {"kind": "item", "name": def.name, "examine": def.examine, "level": 0, "slot": slot}

## `--cmd=` after `--` sets a scene up for a playtest (Jig's Quest Lab uses it): the chat commands go out once, in
## order, as soon as we are in. Only debug builds read it, and the server only obeys them when it is a dev server.
func _send_startup_commands() -> void:
	if _startup_commands.is_empty() or not _can_send():
		return
	var commands := _startup_commands
	_startup_commands = []
	for command: String in commands:
		_say(command)

func _can_send() -> bool:
	return conn != null and conn.is_connected_to_server() and conn.own_id() >= 0

## The mark appears immediately (cosmetic); the entity only moves when the server says so. A tile that cannot be
## reached gets none: the server still walks as near as it can.
## The trams: those aboard follow their riders, a tram now and then passes, and the ride overlay's bar moves.
func _update_trams(delta: float) -> void:
	var own: int = conn.own_id()
	if not views.has(own):
		return
	var here := Vector2(TileSpace.to_tile(views[own].position))
	trams.update(views, here, plane == 0 and not riding, delta)
	if not _ride.is_empty():
		var gone: float = absf(here.x - _ride.from.x) + absf(here.y - _ride.from.y)
		ride_overlay.progress(gone / _ride.steps)

func _walk(tile: Variant) -> bool:
	# A rider takes no orders; the tram is carrying them to the end of the line.
	if tile == null or riding or not _can_send():
		return false
	departures.close()
	conn.walk_to(tile.x, tile.y, run_enabled)
	destination = tile
	var own: int = conn.own_id()
	has_destination = _library == null or _library.can_walk(TileSpace.to_tile(views[own].position), tile, plane) 		if views.has(own) else true
	destination_marker.restart()
	_selected = {}
	_acting = {}
	return true

# ---- per frame ----

func _process(delta: float) -> void:
	_report_perf(delta)
	_send_startup_commands()
	_draw_overlays()
	_draw_combat(delta)
	var began := Time.get_ticks_usec()
	_build_late()
	_slow("late build", began)
	for event: Dictionary in conn.poll_events():
		_handle_event(event)
	for id: int in views:
		views[id].place(conn.entity_position(id), delta)
		views[id].set_motion(conn.entity_motion(id))
	if editing_map():
		editor.hide_game()  # the editor has the screen and the camera
		return
	var own: int = conn.own_id()
	if views.has(own):
		var centre: Vector3 = views[own].position
		for id: int in views:
			var reach: float = NAME_REACH if views[id].notable() else PASSER_REACH
			var from_eye: Vector3 = rig.camera.global_position
			views[id].tend(from_eye.distance_to(views[id].position), rig.camera.is_position_in_frustum(views[id].position + Vector3.UP), delta)
			views[id].set_near(not cinema.active and views[id].position.distance_squared_to(centre) <= reach * reach)
		ground.name_within(centre, 0.0 if cinema.active else NAME_REACH)
	_jolt.update(delta)
	_update_trams(delta)
	if views.has(own) and conn.entity_plane(own) != plane:
		_set_plane(conn.entity_plane(own))
	if views.has(own):
		rig.follow(views[own].position, delta)
		var first_map := _stages_left == 3
		if first_map:
			_stage("server let us in")
		var mapped := Time.get_ticks_usec()
		map.show_around(TileSpace.to_tile(views[own].position), plane)
		_slow("map around the player", mapped)
		var back: Vector3 = rig.camera.global_position - views[own].global_position
		map.cut_walls(TileSpace.to_tile(views[own].position), Vector2(back.x, -back.z))
		if first_map:
			_stage("map built")
			_stages_left = 2
		elif _stages_left > 0:
			_stages_left -= 1
			if _stages_left == 0:
				_stage("first frame drawn")
				_cover.queue_free()
		# Under the lowest floor drawn: from upstairs the ground below stays in view.
		_backdrop.position = Vector3(views[own].position.x, minf(TileSpace.floor_y, 0.0) + TileSpace.lowest - 0.05, views[own].position.z)
		_horizon.follow(views[own].position, delta)
		var at: Vector3 = views[own].position
		_weather.update(at, Vector2(at.x, -at.z), plane == 0 and not _studio and not _night, _sun, _env, delta)
		var people := [at]
		for id: int in views:
			if id != own:
				people.append(views[id].position)
		var districted := Time.get_ticks_usec()
		_district.update(TileSpace.to_tile(at), plane, rig.camera, people, delta)
		_slow("district (%s)" % _district.stage, districted)
		for place in _places:
			place.update(TileSpace.to_tile(at), plane, rig.camera, people, delta)
		var night := plane >= 0 and _district.near(TileSpace.to_tile(at))
		var seen := [at + Vector3.UP * 1.2]
		if views.has(combat_hud.target) and combat_hud.strip_rect().size != Vector2.ZERO:
			seen.append(views[combat_hud.target].position + Vector3.UP * 0.6)
		map.step_aside(delta, rig.camera.global_position, seen, night or (see_through and plane >= 0), 1.0 if night else GHOST)
		if night != _night:
			_night = night
			_set_plane(plane)
		if _region_card == null:
			_region_card = RegionBanner.new()
			add_child(_region_card)
		_region_card.update(TileSpace.to_tile(views[own].position), plane)
		var in_studio := AreaLook.is_studio(TileSpace.to_tile(views[own].position))
		if in_studio != _studio:
			_studio = in_studio
			_set_plane(plane)  # redraws the background and haze for the new look
	if chat.active() and (settings.visible or windows.editing()):
		chat.deactivate()
	rig.keys_blocked = settings.visible or chat.active() or typing_amount() or editing_data() or editing_ui()
	windows.set_chatting(chat.active())
	cache.update(delta, plane)
	dialogue.keep_clear(windows.window_rect("messages") if windows.is_shown("messages") else Rect2(), DIALOGUE_FOOT)
	_update_hover()
	_update_destination(own)
	_update_selection(delta)
	_update_minimap(own)

## Arriving in a town brings a couple of dozen people into view at once, and each takes a few ms to build: what does not
## fit in a frame's share waits for the next.
const NPC_BUDGET_USEC := 8000
var _late: Array = []  # [id, npc] in view and not built yet
var _npc_usec := 0
var _npc_frame := -1

func _build_npc(id: int, npc: Variant) -> void:
	var started := Time.get_ticks_usec()
	_add_npc(id, npc)
	_npc_usec += Time.get_ticks_usec() - started

func _build_late() -> void:
	if Engine.get_process_frames() != _npc_frame:
		_npc_frame = Engine.get_process_frames()
		_npc_usec = 0
	while not _late.is_empty() and _npc_usec < NPC_BUDGET_USEC:
		var next: Array = _late.pop_front()
		_build_npc(next[0], next[1])

## Something is being said about people who are still waiting to be built: they are built now, or it would be lost.
func _build_named(event: Dictionary) -> void:
	if event.type == "entered" or event.type == "left":
		return
	for field: String in ["id", "speaker", "attacker", "target"]:
		var named: Variant = event.get(field)
		if typeof(named) != TYPE_INT:
			continue
		for index in _late.size():
			if _late[index][0] == named:
				var next: Array = _late.pop_at(index)
				_build_npc(next[0], next[1])
				break

func _handle_event(event: Dictionary) -> void:
	if not _late.is_empty():
		_build_named(event)
	match event.type:
		"welcomed":
			_add_view(event.player_id, true)
			rig.snap_to(views[event.player_id].position)
		"entered":
			if event.kind == "npc":
				if _late.is_empty() and _npc_usec < NPC_BUDGET_USEC:
					_build_npc(event.id, event.npc)
				else:
					_late.append([event.id, event.npc])
			else:
				_add_view(event.id, false, event.name)
		"left":
			_late = _late.filter(func(e: Array) -> bool: return e[0] != event.id)
			_remove_view(event.id)
		"message":
			# The editor takes the new maps up itself when it is left.
			var editing := editing_map()
			if editor != null:
				editor.on_server_message(event.text)
			if not editing and event.text == "Maps reloaded.":
				reload_maps()
			if event.text.begins_with("Data reloaded.") or event.text.begins_with("Data not reloaded:"):
				_on_data_reloaded(event.text)
			_answered = true
			# Someone speaking: their name in the box, the words over their head, and they turn to you.
			if npcs.has(event.speaker):
				messages.add_line(event.text, npcs[event.speaker].name, UiTheme.CHAT_NPC)
				views[event.speaker].say(event.text)
				if views.has(conn.own_id()):
					views[event.speaker].face(views[conn.own_id()].position)
			else:
				notify(event.text, _acting)
			var link := get_node_or_null("/root/JigLink")  # the Jig panel's link, in the editor's own runs
			if link != null:
				link.heard(event.text)
		"chat":
			messages.add_line(event.text, event.name)
			if views.has(event.speaker):
				views[event.speaker].say(event.text)
		"bank_opened":
			_open_bank(event.items)
		"bank":
			bank.fill("bank.slots", event.items)
		"bank_closed":
			_close_panel(bank)
		"shop_opened":
			_open_shop(event.shop, event.items)
		"shop":
			shop.show_shelf(event.items)
		"shop_closed":
			_close_panel(shop)
		"make_opened":
			_open_make(event.station)
		"make_closed":
			_close_panel(making)
		"dialogue_say":
			_answered = true
			if npcs.has(event.speaker):
				var them: Dictionary = npcs[event.speaker]
				stop_using()
				menu.close()
				dialogue.show_line(them.name, them.model, event.seq, event.text)
				messages.add_line(event.text, them.name, UiTheme.CHAT_NPC)
				if views.has(conn.own_id()):
					views[event.speaker].face(views[conn.own_id()].position)
		"dialogue_options":
			_answered = true
			if npcs.has(event.speaker):
				var them: Dictionary = npcs[event.speaker]
				dialogue.show_choices(them.name, them.model, event.seq, event.options, event.locked)
		"dialogue_closed":
			dialogue.close()
		"exhausted":
			for thing: Vector4i in event.added:
				map.set_exhausted(thing, true)
			for thing: Vector4i in event.removed:
				map.set_exhausted(thing, false)
		"vars":
			if _library.set_vars(event.values):
				map.apply_stage()
				minimap.repaint()
				world_map.repaint()
			guide.set_vars(event.values)
			_mark_quests()
			_show_journal()
			_announce_quests()
			var style_var: int = _library.id_of("var.combat_style")
			if event.values.has(style_var):
				character.show_style(event.values[style_var])
			character.show_record(event.values, _library.id_of)
			var played_var: int = _library.id_of("var.playtime")
			if event.values.has(played_var):
				character.show_playtime(event.values[played_var])
		"inventory":
			guide.set_carried(event.items)
			_mark_quests()
			_show_journal()
			bank.fill("inventory.slots", event.items)
			shop.show_carried(event.items)
			making.show_carried(event.items)
			bag_window.fill("inventory.slots", event.items)
			# What was being used may have gone or moved.
			var bag: Control = slot_panels.inventory
			if not using.is_empty() and bag.items.get(using.slot, {}).get("item") != using.item:
				stop_using()
		"equipment":
			bank.fill("equipment.slots", event.items)
			slot_panels.equipment.show_items(event.items)
			_worn_ids = event.items.map(func(i: Dictionary) -> int: return i.item)
			abilities.set_gun(_library != null and _worn_ids.any(func(id: int) -> bool: return _library.item(id).get("gun", false)))
			_show_figures()
			if views.has(conn.own_id()):
				var ids: Array = event.items.map(func(i: Dictionary) -> int: return i.item)
				views[conn.own_id()].wear(_worn_models(ids))
		"appearance":
			if views.has(event.id):
				views[event.id].wear(_worn_models(Array(event.items)))
		"ground":
			ground.apply(event.added, event.removed)
		"cache":
			cache.apply(event)
		"layout":
			windows.apply(event.text)
			ability_bar.set_slots(windows.bar_slots())
			ability_bar.set_auto(windows.auto_keys())
			_send_auto()
			ability_bar.set_locked(windows.locked())
			_show_pins()
		"skills":
			slot_panels.skills.show_skills(event.skills)
			quest_book.set_skills(event.skills)
			guide.set_skills(event.skills)
			_mark_quests()
			_skills_now = event.skills
			for goal: String in Goals.reached(windows.pins(), _skills_now):
				messages.add_line("Goal reached: %s." % goal, "", UiTheme.AMBER)
				toggle_pin(goal)
			_show_pins()
			xp_drops.set_skills(event.skills)
			for skill: Dictionary in event.skills:
				_levels[skill.name] = skill.level
			_show_figures()
			var levels := {}
			for skill: Dictionary in event.skills:
				levels[skill.name] = skill.level
			making.show_levels(levels)
			abilities.set_levels(levels)
			slot_panels.equipment.implants.show_constitution(levels.get("Constitution", 10))
		"implants":
			slot_panels.equipment.implants.show_items(event.items)
			abilities.set_given(event.items.map(func(i: Dictionary) -> int: return _library.item(i.item).get("gives", 0)))
			_show_charge()
		"charge":
			slot_panels.equipment.implants.show_charge(event.percent)
			_show_charge()
		"adrenaline":
			abilities.set_adrenaline(event.percent)
		"cooldowns":
			abilities.set_waits(event.global, event.abilities)
			if _firing != 0 and event.global > 0.0 and views.has(conn.own_id()):
				views[conn.own_id()].show_effect(str(abilities.by_id(_firing).get("name", "")), 1.2)
				_firing = 0
		"ability_queued":
			abilities.set_queued(event.next, event.armed)
			if event.next != 0:
				_firing = event.next
		"ability_refused":
			abilities.refused()
			_firing = 0
			_refuse_ability(event.ability, event.why)
		"effect":
			if views.has(event.id):
				views[event.id].show_effect(event.word, event.seconds)
		"xp_gained":
			xp_drops.add(event.name, event.amount)
		"health":
			if views.has(event.id):
				views[event.id].set_health(event.current, event.max)
			if event.id == conn.own_id():
				_health = Vector2i(event.current, event.max)
				slot_panels.skills.show_health(event.current, event.max)
				character.show_health(event.current, event.max)
				ability_bar.set_health(event.current, event.max)
		"shot":
			if views.has(event.attacker) and views.has(event.target):
				views[event.attacker].shoot(views[event.target].position)
				_shooters[event.attacker] = true
		"hit":
			_engage(event.attacker, event.target)
			if views.has(event.target):
				views[event.target].show_hit(event.damage, event.kind)
			if views.has(event.attacker) and views.has(event.target):
				# A shot is already shown; only a blow lunges.
				if not _shooters.erase(event.attacker):
					views[event.attacker].attack(views[event.target].position)
				if event.damage > 0:
					views[event.target].flinch()
		"riding":
			if event.id == conn.own_id():
				riding = event.on
				if event.on:
					departures.close()
				else:
					_ride = {}
					ride_overlay.end()
					cinema.finish()
					rig.locked = false
					if not _before_cart.is_empty():
						rig.play(_look_round(rig.yaw, _before_cart.pitch, _before_cart.distance))
						_before_cart = {}
			if views.has(event.id):
				views[event.id].set_riding(event.on)
			trams.riding(event.id, event.on, views.get(event.id))
		"departures":
			stop_using()
			menu.close()
			departures.open(event.stops, Vector2i(event.x, event.y), event.name)
		"ride_started":
			var at := Vector2(event.x, event.y)
			var ahead := Vector2(event.ahead_x, event.ahead_y)
			if event.cart:
				trams.cart(event.id, at, ahead)
			else:
				trams.called(event.id, at, ahead)
			if event.id == conn.own_id():
				_ride = {"from": at, "steps": maxf(event.steps, 1.0)}
				if event.cart:
					if _before_cart.is_empty():
						_before_cart = {"pitch": rig.pitch, "distance": rig.distance}
					var shot: int = event.get("shot", 0)
					rig.locked = shot > 0
					if shot > 0:
						_ride = {}
						ride_overlay.end()
						cinema.shot(_shot_seconds(event.steps), [_ui_layer, _region_card])
						rig.play(INTRO_SHOTS[mini(shot, INTRO_SHOTS.size()) - 1])
					else:
						cinema.finish()
						ride_overlay.begin_cart(event.to)
						rig.play(CART_SHOT)
					if views.has(event.id):
						rig.snap_to(views[event.id].position)
				else:
					ride_overlay.begin(event.to)
		"working":
			var worked: Variant = Vector2(event.x, event.y) if event.active else null
			_jolt.set_working(event.id, worked, map.targets() if event.active else [])
			if views.has(event.id):
				views[event.id].set_working(worked)
		"departing":
			# The server will move us in `ticks` ticks: build the place meanwhile, and dissolve; zero calls it off.
			if event.ticks == 0:
				departure.cancel()
				map.cancel_prepare()
			else:
				map.prepare(Vector2i(event.x, event.y), event.plane)
				departure.start(views.get(conn.own_id()), _env, event.ticks * TICK_SECONDS)
		"teleported":
			var own_id: int = conn.own_id()
			if views.has(own_id):
				views[own_id].snap(Vector2(event.x, event.y))
				rig.snap_to(views[own_id].position)
				departure.arrive(views[own_id])
			has_destination = false
		"facing":
			if views.has(event.id):
				views[event.id].face(TileSpace.to_world(Vector2(event.x, event.y)))
		"run_energy":
			energy = event.percent
			if energy <= 0.0:
				run_enabled = false
		"disconnected":
			connection_lost.emit("Disconnected: %s" % event.reason)

## How long a shot of `steps` lasts: the cart's moment standing, then two ticks a tile. The server pads a shot's steps
## by the tiles a cart brakes over (`CART_BRAKE_TILES`), so that it does not.
func _shot_seconds(steps: int) -> float:
	return (10 + (steps - 8) * 2) * TICK_SECONDS

## Why a press did nothing, said over the slot it was made on.
func _refuse_ability(id: int, why: String) -> void:
	var slot: int = ability_bar.slots.find(abilities.by_id(id).get("key", ""))
	if slot < 0:
		notices.show_text(why)
		return
	var rect: Rect2 = ability_bar.cell_rect(slot)
	var over := Vector2(rect.get_center().x, rect.position.y)
	notices.show_text(why, false, func() -> Variant: return over)

func _show_figures() -> void:
	if _library == null or _levels.is_empty():
		return
	character.show_figures(_library.combat_figures(_levels.get("Attack", 1), _levels.get("Strength", 1),
		_levels.get("Defence", 1), _levels.get("Constitution", 1), _levels.get("Ranged", 1),
		PackedInt64Array(_worn_ids)))

func _show_journal() -> void:
	var entries: Array = guide.journal()
	journal.show_quests(entries)
	quest_book.show_quests(entries)
	_show_pins()

## Pin or unpin a quest on the tracker.
func toggle_pin(quest: String) -> void:
	var pins: Array = windows.pins().duplicate()
	if pins.has(quest):
		pins.erase(quest)
	else:
		pins.append(quest)
	windows.set_pins(pins)
	_show_pins()

var _tracker_empty := false  # whether the last look found nothing pinned
var _skills_now: Array = []  # as the server last listed them, for goals
var _greeted := false
var _in_world_for := 0.0
## Long enough for the server to have said what this character has already done.
const GREET_AFTER := 2.0

## Someone who has never earned a point of XP is told where to start, once a session.
func _greet(delta: float) -> void:
	if _greeted:
		return
	_in_world_for += delta
	if _in_world_for < GREET_AFTER:
		return
	_greeted = true
	if _skills_now.all(func(skill: Dictionary) -> bool: return skill.xp == 0 or skill.name == "Constitution"):
		messages.add_line("Someone with a ! over their head has work for you. Click a skill to see what it leads to.", "", UiTheme.AMBER)

func _show_pins() -> void:
	var entries: Array = guide.journal()
	# A finished quest has nothing left to follow: it comes off the tracker.
	var open_pins: Array = windows.pins().filter(func(name: String) -> bool:
		return not entries.any(func(e: Dictionary) -> bool: return e.name == name and e.state == "done"))
	if open_pins != windows.pins():
		windows.set_pins(open_pins)
	journal.set_pins(open_pins)
	quest_book.set_pins(open_pins)
	slot_panels.skills.set_pins(open_pins)
	tracker.show_quests(entries + Goals.entries(open_pins, _skills_now), open_pins)
	# The tracker goes away with its last pin and comes back with the next one; closed by hand, it stays closed until then.
	if open_pins.is_empty() != _tracker_empty:
		_tracker_empty = open_pins.is_empty()
		if _tracker_empty:
			windows.close_window("tracker")
		else:
			windows.show_window("tracker")

## What the game tells you that is not speech: a notice to catch the eye, and a line in Messages to read back.
## A level gained is the one piece of good news, in amber.
## One about a thing in the world (`target`) stays over that thing as the camera moves; one asked for about something
## on screen, such as an item in the bag, stays at `screen_at`.
func notify(text: String, target: Dictionary = {}, screen_at: Variant = null) -> void:
	messages.add_line(text)
	var level_up := Banner.level_up(text)
	if not level_up.is_empty():
		var gained: Array = String(level_up[0]).rsplit(" level ", true, 1)
		level_card.announce(gained[0], int(gained[1]))
		xp_drops.pulse(gained[0])
		return
	var in_world: bool = target.get("kind", "") == "npc" or target.has("bounds")
	if in_world:
		notices.show_text(text, false, _over.bind(target))
	elif screen_at != null:
		notices.show_text(text, false, func() -> Variant: return screen_at)
	else:
		notices.show_text(text)

## The world point over a target, or null once it has gone.
func _over(target: Dictionary) -> Variant:
	var box: AABB
	if target.kind == "npc":
		if not views.has(target.id):
			return null
		box = views[target.id].bounds()
	else:
		box = target.bounds
	return box.position + Vector3(box.size.x / 2.0, box.size.y, box.size.z / 2.0)

func _add_npc(id: int, content_id: int) -> void:
	var def: Dictionary = _library.npc(content_id) if _library != null else {}
	if def.is_empty():
		push_warning("unknown npc %d" % content_id)
		return
	_add_view(id, false, def.name, def.model)
	views[id].stand_facing(def.facing)
	views[id].set_role(def.get("role", ""))
	npcs[id] = def
	npcs[id]["content"] = content_id
	views[id].set_quest_mark(guide.marks().get(content_id, ""), guide.blocked().has(content_id))

## Puts the right quest mark, or none, over everyone in view.
func _mark_quests() -> void:
	var marks: Dictionary = guide.marks()
	var blocked: Dictionary = guide.blocked()
	for id: int in npcs:
		if views.has(id):
			views[id].set_quest_mark(marks.get(npcs[id].content, ""), blocked.has(npcs[id].content))

func _add_view(id: int, mine: bool, display_name: String = "", model := "") -> void:
	if views.has(id):
		return
	var view: Node3D = EntityView.new()
	view.setup(id, mine, display_name, model)
	add_child(view)
	view.snap(conn.entity_position(id))
	views[id] = view

func _remove_view(id: int) -> void:
	trams.gone(id)
	if views.has(id):
		views[id].queue_free()
		views.erase(id)
		npcs.erase(id)

func _update_hover() -> void:
	hover_at(null if _pointer_gone else get_viewport().get_mouse_position())
	if Input.is_mouse_button_pressed(MOUSE_BUTTON_MIDDLE):
		tooltip.hide()  # turning the camera

## Over the menu, a window or the `Esc` screen, or off the game window, nothing in the world is under the pointer.
func pointer_in_world(point: Vector2) -> bool:
	return not (menu.visible or settings.visible or windows.covers(point) or help.covers(point) or options.covers(point) or world_map.covers(point) or quest_book.covers(point) or quest_card.covers(point) or level_card.covers(point) or _over_panel(point) or _over_dialogue(point)) \
		and get_viewport().get_visible_rect().has_point(point)

func _over_panel(point: Vector2) -> bool:
	return _panel() != null and _panel().get_global_rect().has_point(point)

func _over_dialogue(point: Vector2) -> bool:
	return dialogue.visible and dialogue.get_global_rect().has_point(point)

## Highlight and tooltip for a screen position (null for none).
func hover_at(pos: Variant) -> void:
	var in_world: bool = pos != null and pointer_in_world(pos)
	var entries := _entries_at(pos if in_world else null)
	var first: Dictionary = entries[0]
	var acting: bool = first.kind == "option" or first.kind == "useon"
	Cursors.point(("Use" if first.kind == "useon" else str(first.get("verb", ""))) if acting else "")
	_set_highlight(first.target.node if acting else null)  # scenery with nothing to do stays dark
	if acting and first.target.has("bounds"):
		hover_frame.show_bounds(first.target.bounds, rig.camera)
	else:
		hover_frame.clear()
	var words := []  # plain walking says nothing
	var note := ""
	var gear := []  # `[text, color]` lines comparing gear with what is worn
	var scrip := false
	var more := ""  # "+ N more options", when the right-click menu has others
	if acting:
		words = Interaction.parts(first)
		more = Interaction.more_hint(entries)
		if first.target.kind == "cache":
			note = cache.note()
		elif first.target.kind == "npc" and npcs.has(first.target.id):
			note = guide.blocked().get(npcs[first.target.id].content, "")
	elif in_world and not using.is_empty():
		words = Interaction.using_parts(using.name)
	elif pos != null and not in_world:
		var window_tip: Array = [] if menu.visible else windows.tip_at(pos)
		if window_tip.is_empty() and not menu.visible:
			window_tip = ability_bar.tip_at(pos)
		if not window_tip.is_empty():
			words = window_tip
		elif _over_panel(pos):
			if _panel() == shop:
				var tip: Dictionary = {} if menu.visible else shop.tip_at(pos)
				words = tip.get("words", [])
				note = tip.get("note", "")
				scrip = tip.get("scrip", false)
			elif _panel() == bank:
				var offered: Array = [] if menu.visible else bank.entries_at(pos)
				words = [] if offered.is_empty() else Interaction.parts(offered[0])
		elif _panel() in [null, making] and not _over_dialogue(pos):
			words = _inventory_words(pos) + _equipment_words(pos)
			more = _inventory_more(pos)
			note = _heal_note(pos)
			gear = _gear_lines(pos)
	tooltip.show_words(words, Vector2.ZERO if pos == null else pos, note, scrip, more, gear)

## What a left click would do in the inventory at a screen position.
func _inventory_words(pos: Vector2) -> Array:
	var bag: Control = slot_panels.inventory
	if menu.visible or settings.visible or windows.editing() or bag.dragging() or windows.top_at(pos) != "inventory":
		return []
	var slot: int = bag.slot_under(pos)
	if using.is_empty():
		if not bag.items.has(slot):
			return []
		return Interaction.parts(bag_window.entries("bag", slot)[0])
	if bag.items.has(slot) and slot != using.slot:
		return Interaction.parts({"kind": "useon", "using": using.name, "target": _carried(slot)})
	return Interaction.using_parts(using.name)

## The hint for the item under the pointer in the inventory, when it has other right-click options.
func _inventory_more(pos: Vector2) -> String:
	if _inventory_words(pos).is_empty() or not using.is_empty():
		return ""
	return Interaction.more_hint(bag_window.entries("bag", slot_panels.inventory.slot_under(pos)))

## What eating or using up the item under the pointer would give: its full amount, and for food what of it there is
## room for now.
func _heal_note(pos: Vector2) -> String:
	var bag: Control = slot_panels.inventory
	if not using.is_empty() or not _bag_tells("restores") or _inventory_words(pos).is_empty():
		return ""
	var def: Dictionary = bag.info(bag.slot_under(pos))
	if def.get("charge", 0) > 0:
		return "Restores %d%% implant charge" % def.charge
	var heal: int = def.get("heal", 0)
	if heal == 0:
		return ""
	return "Heals %d (%d now)" % [heal, clampi(_health.y - _health.x, 0, heal)]

## The gear comparison for the item under the pointer in the inventory, as `[text, color]` lines; empty for anything else.
func _gear_lines(pos: Vector2) -> Array:
	var bag: Control = slot_panels.inventory
	if not using.is_empty() or not _bag_tells("gear_compare") or _inventory_words(pos).is_empty():
		return []
	var def: Dictionary = bag.info(bag.slot_under(pos))
	if def.get("charge", 0) > 0 or def.get("heal", 0) > 0:
		return []
	return gear_note(def, _worn_def(def.get("wear_slot", -1)))

## Whether the inventory's file asks for this under an item's name.
func _bag_tells(extra: String) -> bool:
	return bag_window.window.nodes.bag.tooltip_extras.has(extra)

## The definition of what is worn in a gear slot, or empty.
func _worn_def(slot: int) -> Dictionary:
	var gear: Control = slot_panels.equipment
	return gear.info(slot) if slot >= 0 and gear.items.has(slot) else {}

## What fitting a piece of gear would change against what is worn in its place, one `[text, color]` line per stat that
## differs, such as `["+2 Armour", better]`; unchanged stats are left out. Empty for anything that is not gear. A lower beat count is faster, so for speed less is better.
static func gear_note(def: Dictionary, worn: Dictionary) -> Array:
	var lines := []
	for stat: Array in [["accuracy", "Accuracy"], ["damage", "Damage"], ["armour", "Armour"], ["speed", "Speed"]]:
		var now: int = def.get(stat[0], 0)
		var was: int = worn.get(stat[0], 0)
		if now == 0 and was == 0:
			continue
		var diff := now - was
		if diff == 0:
			continue
		var color: Color = UiTheme.BETTER if (diff < 0) == (stat[0] == "speed") else UiTheme.WORSE
		lines.append(["%+d %s" % [diff, stat[1]], color])
	return lines

## The same for what is worn.
func _equipment_words(pos: Vector2) -> Array:
	var gear: Control = slot_panels.equipment
	if menu.visible or settings.visible or windows.editing() or windows.top_at(pos) != "equipment":
		return []
	var implant: int = gear.implants.slot_under(pos)
	if implant >= 0:
		return Interaction.parts(_implant_entries(implant)[0])
	var slot: int = gear.slot_under(pos)
	return Interaction.parts(_worn_entries(slot)[0]) if gear.items.has(slot) else []

func hover_text() -> String:
	return tooltip.text()

## What is lit under the pointer, or null.
func highlighted() -> Node3D:
	return _highlighted if is_instance_valid(_highlighted) else null

func _set_highlight(node: Node3D) -> void:
	if is_instance_valid(_highlighted):
		if node == _highlighted:
			return
		_overlay(_highlighted, null)
	_highlighted = node
	if node != null:
		_overlay(node, _highlight)

func _overlay(node: Node3D, material: Material) -> void:
	for part: GeometryInstance3D in node.find_children("*", "GeometryInstance3D", true, false):
		if not (part is Label3D or part is CPUParticles3D):
			part.material_overlay = material

func _update_destination(own: int) -> void:
	if has_destination and views.has(own):
		var here := Vector2(views[own].position.x, views[own].position.z)
		var goal := TileSpace.to_world(Vector2(destination))
		if here.distance_to(Vector2(goal.x, goal.z)) < ARRIVE_EPSILON:
			has_destination = false
	destination_marker.visible = false
	if has_destination:
		destination_marker.show_brackets(TileSpace.to_world(Vector2(destination)), 0.9, 0.9)

## The name of what is marked as being acted on, or "".
func selected_name() -> String:
	return _selected.get("name", "")

## Keep the mark on the chosen target: under a person as they move, around an object where it stands.
func _update_selection(delta: float) -> void:
	_selected_for += delta
	var person: bool = _selected.get("kind", "") == "npc"
	# Picking up has no reply: the item going is the answer.
	if _selected.get("kind", "") == "item" and not ground.has(_selected.id):
		_answered = true
	# Nor does asking again for what is already being worked at.
	if views.has(conn.own_id()) and views[conn.own_id()].working():
		_answered = true
	if (_answered and _selected_for >= MIN_MARK_SECONDS) or (person and not views.has(_selected.id)):
		_selected = {}
	target_marker.visible = false
	if _selected.is_empty():
		return
	if person:
		target_marker.show_brackets(views[_selected.id].position, 0.9, 0.9)  # follows them about
	else:
		var box: AABB = _selected.bounds
		target_marker.show_brackets(box.get_center(), box.size.x + 0.15, box.size.z + 0.15)

func _update_minimap(own: int) -> void:
	minimap.show_run(energy, run_enabled)
	if not views.has(own):
		return
	_greet(get_process_delta_time())
	# The minimap measures from tile corners; entity positions are tile indices.
	var middle := Vector2(0.5, 0.5)
	var people := []
	for id: int in views:
		if id != own:
			var badge: String = "" if not npcs.has(id) else minimap.badge_of(views[id].quest_mark(), Array(npcs[id].options))
			people.append([conn.entity_position(id) + middle, npcs.has(id), badge])
	var flag: Variant = Vector2(destination) + middle if has_destination else null
	var heaps: Array = ground.tiles().map(func(tile: Vector2i) -> Vector2: return Vector2(tile) + middle)
	var goal: Dictionary = guide.objective(plane, tracker.open_quest())
	guide.show_objective(goal, get_process_delta_time())
	world_map.show_state(Vector2(conn.entity_position(own)), null if goal.is_empty() else Vector2(goal.tile))
	var point: Variant = null if goal.is_empty() else Vector2(goal.tile) + middle
	minimap.show_objective(point, "" if goal.is_empty() else goal.text)
	minimap.show_cache(Vector2(cache.tile()) + middle if cache.there() else null)
	haul_timer.visible = cache.there()
	if cache.there():
		haul_timer.text = "Your things: %s" % cache.time_text()
	minimap.show_state(conn.entity_position(own) + middle, rig.yaw, people, flag, heaps)

# ---- scene construction ----

func _cmdline_value(prefix: String) -> String:
	for arg in OS.get_cmdline_user_args():
		if arg.begins_with(prefix):
			return arg.substr(prefix.length())
	return ""

func _player_name() -> String:
	if not player_name.is_empty():
		return player_name
	var from_cmdline := _cmdline_value("--name=")
	return from_cmdline if not from_cmdline.is_empty() else "Player"

func _db_path() -> String:
	if not db_path.is_empty():
		return db_path
	var from_cmdline := _cmdline_value("--db=")
	if not from_cmdline.is_empty():
		return from_cmdline
	return OS.get_user_data_dir().path_join("last_neon.db")

## The folder with the game data.
static func content_path() -> String:
	return ContentFolder.path()

func _server_path() -> String:
	for arg in OS.get_cmdline_user_args():
		if arg.begins_with("--server="):
			return arg.substr("--server=".length())
	if Phone.packaged():
		return conn.packaged_server()
	var binary := "server.exe" if OS.get_name() == "Windows" else "server"
	return ProjectSettings.globalize_path("res://").path_join("../target/debug").path_join(binary).simplify_path()

func _build_environment() -> void:
	var light := Atmosphere.build()
	_env = light[0]
	var world_env := WorldEnvironment.new()
	world_env.environment = _env
	add_child(world_env)
	_sun = light[1]
	add_child(_sun)

## Stand on another level: everything sent from now on is drawn at its height. Below ground there is no sky, sun or
## horizon, only a close, dark haze that the lamps down there have to push back.
func _set_plane(to: int) -> void:
	plane = to
	TileSpace.floor_y = TileSpace.plane_y(to)
	TileSpace.below = to < 0
	var below := to < 0
	_horizon.visible = not below and not _studio and not _night
	_backdrop.visible = not below and not _studio
	# The City has its own night: a cold moon from high up, a near-black sky and the far towers lost in murk.
	var city := _night and not below
	Atmosphere.apply(_env, _sun, Atmosphere.BELOW if below else (Atmosphere.CITY if city else Atmosphere.OUTSIDE))
	if _studio and not below:
		_env.background_mode = Environment.BG_COLOR
		_env.background_color = AreaLook.STUDIO_BACKGROUND
		_env.fog_light_color = AreaLook.STUDIO_BACKGROUND
		_env.ambient_light_color = AreaLook.STUDIO_AMBIENT
		_env.ambient_light_energy = 1.0
	rig.sky_look = not below
	_weather.forget()
	minimap.plane = to
	for id: int in views:
		views[id].snap(conn.entity_position(id))
	if conn.own_id() in views:
		rig.snap_to(views[conn.own_id()].position)

## Dim land under and beyond the map, so its edge never floats in the sky. Cosmetic: it cannot be walked on.
func _build_backdrop() -> void:
	_backdrop = MeshInstance3D.new()
	var plane := PlaneMesh.new()
	plane.size = Vector2(2400.0, 2400.0)
	_backdrop.mesh = plane
	var material := StandardMaterial3D.new()
	material.albedo_color = Color(0.10, 0.10, 0.085)
	material.roughness = 1.0
	_backdrop.material_override = material
	_backdrop.position.y = -0.05
	add_child(_backdrop)

func _build_map() -> void:
	map = MapView.new()
	add_child(map)
	var library: RefCounted = ClassDB.instantiate("ContentLibrary")
	var path := content_path()
	if library.load(path) and library.load_squares(path):
		map.library = library
		_library = library
		TileSpace.set_hills(library.hills())
		SkillBook.load_from(library)
		if not library.load_collision(path):
			push_error("maps: %s" % library.last_error())
	else:
		push_error("maps: %s" % library.last_error())

func _build_markers() -> void:
	destination_marker = GroundMarker.new()
	add_child(destination_marker)
	target_marker = GroundMarker.new()
	add_child(target_marker)

func _unshaded(color: Color) -> StandardMaterial3D:
	var m := StandardMaterial3D.new()
	m.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED
	m.albedo_color = color
	if color.a < 1.0:
		m.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA
	return m

func _build_cover() -> void:
	_cover = CanvasLayer.new()
	_cover.layer = 100
	var shade := ColorRect.new()
	shade.color = Color(0.03, 0.035, 0.04)
	shade.mouse_filter = Control.MOUSE_FILTER_IGNORE
	shade.set_anchors_preset(Control.PRESET_FULL_RECT)
	var words := Label.new()
	words.text = "Loading..."
	words.theme = UiTheme.theme()
	words.add_theme_color_override(&"font_color", UiTheme.DIM)
	words.set_anchors_preset(Control.PRESET_FULL_RECT)
	words.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	words.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
	shade.add_child(words)
	_cover.add_child(shade)
	add_child(_cover)

func _build_ui() -> void:
	var layer := CanvasLayer.new()
	add_child(layer)
	_build_corner(layer)
	_build_windows(layer)
	bank = BankPanel.new(_library)
	shop = ShopPanel.new(_library)
	making = MakePanel.new(_library)
	for panel: Control in [bank, shop, making]:
		panel.set_anchors_preset(Control.PRESET_CENTER)
		panel.grow_horizontal = Control.GROW_DIRECTION_BOTH
		panel.grow_vertical = Control.GROW_DIRECTION_BOTH
		panel.chosen.connect(perform)
		panel.menu_requested.connect(func(entries: Array, at: Vector2) -> void: menu.open(at, entries))
		panel.visibility_changed.connect(_shade_windows)
		layer.add_child(panel)
	hover_frame = HoverFrame.new()
	layer.add_child(hover_frame)
	departures = DeparturesPanel.new()
	departures.set_anchors_preset(Control.PRESET_CENTER)
	departures.grow_horizontal = Control.GROW_DIRECTION_BOTH
	departures.grow_vertical = Control.GROW_DIRECTION_BOTH
	departures.ride.connect(func(stop: int) -> void:
		if _can_send():
			conn.ride(stop))
	layer.add_child(departures)
	ride_overlay = RideOverlay.new()
	layer.add_child(ride_overlay)
	_ui_layer = layer
	cinema = IntroCinema.new()
	add_child(cinema)
	trams = TramFleet.new()
	add_child(trams)
	departure = DepartureEffect.new()
	add_child(departure)
	dialogue = DialoguePanel.new()
	dialogue.pin(DIALOGUE_FOOT)
	dialogue.continued.connect(func(seq: int) -> void:
		if _can_send():
			conn.dialogue_continue(seq))
	dialogue.chose.connect(func(seq: int, option: int) -> void:
		if _can_send():
			conn.dialogue_choose(seq, option))
	dialogue.refused.connect(func(reason: String) -> void: messages.add_line(reason, "", UiTheme.CHAT_GAME))
	dialogue.dismissed.connect(func() -> void:
		if _can_send():
			conn.dialogue_close())
	layer.add_child(dialogue)
	xp_drops = XpDrops.new()
	layer.add_child(xp_drops)
	xp_drops.tips = slot_panels.skills.tip_of
	notices = Notice.new()
	layer.add_child(notices)
	tooltip = HoverTip.new()
	layer.add_child(tooltip)
	menu = ContextMenu.new()
	menu.chosen.connect(perform)
	layer.add_child(menu)
	settings = SettingsScreen.new()
	settings.edit_requested.connect(func() -> void:
		settings.close()
		windows.set_editing(true))
	settings.help_requested.connect(func() -> void:
		settings.close()
		help.open())
	settings.quit_requested.connect(_quit)
	settings.logout_requested.connect(_log_out)
	settings.settings_requested.connect(open_options)
	layer.add_child(settings)
	overlays = DevOverlays.new()
	add_child(overlays)
	if OS.is_debug_build():
		var inspector := UiInspector.new()
		add_child(inspector)
		overlays.changed.connect(func() -> void: inspector.set_active(overlays.is_on("ui")))
	combat_hud = CombatHud.new()
	layer.add_child(combat_hud)
	layer.move_child(combat_hud, 0)  # under every window and menu
	banner = Banner.new()
	layer.add_child(banner)
	level_card = LevelCard.new()
	level_card.unlocks = slot_panels.skills.unlocks
	layer.add_child(level_card)
	quest_card = QuestCard.new()
	layer.add_child(quest_card)
	options = OptionsPanel.new(DevOverlays.NAMES, OS.is_debug_build(), binds,
		DevRender.mode_titles() if dev_render != null else {},
		DevRender.kind_titles() if dev_render != null else {})
	if dev_render != null:
		options.render_mode_picked.connect(dev_render.set_mode)
		options.render_kind_toggled.connect(dev_render.set_shown)
		options.render_reset.connect(dev_render.reset)
		dev_render.changed.connect(func() -> void:
			options.show_render(dev_render.mode, DevRender.KINDS.keys().filter(
				func(kind: String) -> bool: return not dev_render.is_shown(kind))))
		options.show_render(dev_render.mode)
	options.dev_view_picked.connect(func(mode: int) -> void:
		dev_view.set_mode(mode)
		_remember_dev_view())
	options.overlay_toggled.connect(overlays.set_on)
	options.command_pressed.connect(func(text: String) -> void: _say(text))
	layer.add_child(options)
	quest_book = QuestBook.new()
	layer.add_child(quest_book)
	world_map = WorldMap.new()
	world_map.library = _library
	layer.add_child(world_map)
	minimap.map_requested.connect(_toggle_map)
	quest_book.pin_toggled.connect(toggle_pin)
	journal.picked.connect(func(quest: String) -> void:
		help.close()
		quest_book.show_quest(quest))
	help = HelpPanel.new()
	help.place_picked.connect(func(place: String) -> void: _say("::tele " + place))
	help.command_picked.connect(func(text: String) -> void:
		_open_chat()
		chat.input.text = text
		chat.input.caret_column = text.length())
	layer.add_child(help)
	layer.move_child(settings, -1)  # the Esc screen covers it
	layer.move_child(menu, -1)  # a menu is above everything it can open over
	_highlight = _unshaded(Color(1.0, 0.72, 0.30, 0.035))
	_highlight.blend_mode = BaseMaterial3D.BLEND_MODE_ADD

	_banner = PanelContainer.new()
	_banner.set_anchors_preset(Control.PRESET_CENTER_TOP)
	_banner.grow_horizontal = Control.GROW_DIRECTION_BOTH
	_banner.position.y = 48.0
	_banner.theme = UiTheme.theme()
	_banner_label = Label.new()
	_banner.add_child(_banner_label)
	_banner.visible = false
	layer.add_child(_banner)

## Top left: the dev view.
func _build_corner(layer: CanvasLayer) -> void:
	dev_view = DevView.new(self)
	# On a layer of its own above the interface: the F1 readout is never covered by a window, menu or the Esc screen.
	var top := CanvasLayer.new()
	top.layer = layer.layer + 50
	add_child(top)
	top.add_child(dev_view)

## The default places are for a 1280 x 720 screen; each window keeps to its corner on others.
func _build_windows(layer: CanvasLayer) -> void:
	messages = MessageBox.new()
	chat = ChatBox.new(messages)
	chat.send = _say
	minimap = Minimap.new()
	minimap.library = _library
	minimap.walk_requested.connect(_walk)
	minimap.north_requested.connect(func() -> void: rig.set_angles(0.0, rig.pitch))
	minimap.run_requested.connect(toggle_run)
	haul_timer = Label.new()
	haul_timer.visible = false
	haul_timer.mouse_filter = Control.MOUSE_FILTER_IGNORE
	haul_timer.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	haul_timer.add_theme_color_override(&"font_color", RecoveryCache.SIGNAL)
	haul_timer.add_theme_color_override(&"font_outline_color", Color(0.0, 0.0, 0.0, 0.8))
	haul_timer.add_theme_constant_override(&"outline_size", 6)
	layer.add_child(haul_timer)
	haul_timer.set_anchors_and_offsets_preset(Control.PRESET_CENTER_TOP)
	haul_timer.grow_horizontal = Control.GROW_DIRECTION_BOTH
	haul_timer.offset_top = 40.0
	windows = WindowManager.new()
	layer.add_child(windows)
	windows.changed.connect(_on_layout_changed)
	windows.locked_changed.connect(func(on: bool) -> void:
		notify("Interface locked." if on else "Interface unlocked."))
	windows.menu_requested.connect(func() -> void:
		menu.close()
		settings.close() if settings.visible else settings.open())
	bag_window = BuiltWindow.new("inventory", _library)
	var side: Rect2 = bag_window.window.home  # the bag and its tabs, bottom right, ending above the ribbon
	windows.add_window("minimap", "Minimap", minimap, Vector2(160, 160), Rect2(1652, 8, 260, 260), Vector2(480, 480))
	windows.add_window("messages", "Messages", chat, MESSAGES_SMALLEST, Rect2(8, 740, 620, 252))
	windows.set_through_part("messages", chat.well)  # click-through frees the lines only, not the title bar or the box to type in
	bag_window.asking.connect(func(intent: String) -> void:
		stop_using()
		if intent != "move_item":
			_acting = {})
	bag_window.first_say = _use_on_slot
	bag_window.needs = {"bag": "slots"}
	bag_window.rebuilt.connect(func() -> void:
		menu.close()  # what it offers belongs to the old controls
		stop_using()
		slot_panels.inventory = bag_window.parts.bag
		_shade_windows())
	bag_window.chosen.connect(perform)
	bag_window.menu_requested.connect(func(entries: Array, at: Vector2) -> void: menu.open(at, entries))
	var gear := EquipmentPanel.new()
	gear.library = _library
	gear.clicked.connect(func(slot: int) -> void: perform(_worn_entries(slot)[0]))
	gear.menu_requested.connect(func(slot: int, at: Vector2) -> void: menu.open(at, _worn_entries(slot)))
	gear.implants.menu_requested.connect(func(slot: int, at: Vector2) -> void:
		menu.open(at, _implant_entries(slot)))
	var skills := SkillsPanel.new()
	skills.goal_toggled.connect(func(skill: String, level: int) -> void: toggle_pin(Goals.name_of(skill, level)))
	character = CharacterPanel.new()
	character.style_chosen.connect(func(style: int) -> void:
		if _can_send():
			conn.set_combat_style(style))
	slot_panels = {"inventory": bag_window.parts.bag, "equipment": gear, "skills": skills}
	veils = {"inventory": Veil.new(bag_window, bag_window.window.title), "equipment": Veil.new(gear, "Equipment")}
	windows.add_window("inventory", bag_window.window.title, veils.inventory, bag_window.window.min, side,
		bag_window.window.max if bag_window.window.max != Vector2.ZERO else Vector2.INF)
	windows.add_window("equipment", "Equipment", veils.equipment, Vector2(160, 100), side)
	windows.add_window("skills", "Skills", slot_panels.skills, Vector2(160, 100), side)
	windows.add_window("character", "Character", character, Vector2(160, 100), side)
	journal = JournalPanel.new()
	windows.add_window("journal", "Journal", journal, Vector2(160, 100), side)
	tracker = TrackerPanel.new()
	windows.add_window("tracker", "Tracker", tracker, Vector2(160, 100), Rect2(1384, 8, 260, 330))
	journal.pin_toggled.connect(toggle_pin)
	tracker.unpinned.connect(toggle_pin)
	tracker.book_requested.connect(func(quest: String) -> void:
		help.close()
		quest_book.show_quest(quest))
	_build_abilities(side)

## The bar sits along the bottom, between the messages and the side windows; the book shares their tabs.
func _build_abilities(side: Rect2) -> void:
	ability_bar = AbilityBar.new(abilities)
	ability_book = AbilityBook.new(abilities)
	windows.add_window("bar", "Ability bar", ability_bar, Vector2(220, 76), Rect2(666, 910, 588, 82))
	windows.add_window("abilities", "Abilities", ability_book, Vector2(160, 100), side)
	abilities.load_from(_library)
	ability_bar.set_slots([])
	abilities.pressed.connect(func(id: int) -> void:
		if _can_send():
			conn.use_ability(id))
	ability_bar.arranged.connect(func(keys: Array) -> void:
		windows.set_bar_slots(keys)
		_send_auto())
	binds.changed.connect(ability_bar.refresh)
	ability_bar.lock_pressed.connect(func() -> void: windows.set_locked(not windows.locked()))
	windows.locked_changed.connect(ability_bar.set_locked)
	ability_bar.menu_requested.connect(func(slot: int, at: Vector2) -> void:
		menu.open(at, _ability_entries(ability_bar.slots[slot], slot)))
	ability_book.menu_requested.connect(func(key: String, at: Vector2) -> void:
		menu.open(at, _ability_entries(key, -1)))
	ability_book.clicked.connect(func(key: String) -> void: perform(_ability_entries(key, -1)[0]))

func _send_auto() -> void:
	if _can_send():
		conn.set_auto_abilities(ability_bar.auto_ids())

func _toggle_auto(key: String) -> void:
	var keys: Array = windows.auto_keys().duplicate()
	if keys.has(key):
		keys.erase(key)
	else:
		keys.append(key)
	windows.set_auto_keys(keys)
	ability_bar.set_auto(keys)
	_send_auto()

## What can be done with an ability, in the book (`slot` -1) or on the bar; the left click's choice first.
func _ability_entries(key: String, slot: int) -> Array:
	var def: Dictionary = abilities.by_key(key)
	var target := {"kind": "item", "name": def.name, "examine": def.description, "level": 0}
	var waiting: bool = def.id == abilities.queued or def.id == abilities.armed
	var entries := [{"kind": "panel", "verb": "Unqueue" if waiting else "Use", "target": target,
		"run": func() -> void: abilities.press(def.id)}]
	# Only an attack can be left to itself. The lock holds the bar's arrangement, not this.
	if slot >= 0 and def.get("targeted", false) and not AbilityState.of_implant(def):
		entries.append({"kind": "panel", "verb": "Use by hand" if ability_bar.auto.has(key) else "Use automatically",
			"target": target, "run": func() -> void: _toggle_auto(key)})
	if ability_bar.is_locked():
		pass  # the bar is locked: nothing is added or taken off
	elif slot >= 0:
		entries.append({"kind": "panel", "verb": "Remove", "target": target,
			"run": func() -> void: ability_bar.remove(slot)})
	elif not ability_bar.slots.has(key) and ability_bar.slots.has(""):
		entries.append({"kind": "panel", "verb": "Add to bar", "target": target,
			"run": func() -> void: ability_bar.add(key)})
	entries.append({"kind": "examine", "target": target})
	entries.append({"kind": "cancel"})
	return entries

func _show_banner(text: String) -> void:
	_banner_label.text = text
	_banner.visible = true
