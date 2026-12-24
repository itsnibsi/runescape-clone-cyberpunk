extends Node
## Makes the interface of the world scene: every window, card and menu, and what each does when used. The parts themselves
## are kept on `world` (`world.bank`, `world.menu`), where the rest of the scene finds them.

const ContextMenu := preload("res://scripts/context_menu.gd")
const MessageBox := preload("res://scripts/message_box.gd")
const ChatBox := preload("res://scripts/chat_box.gd")
const Minimap := preload("res://scripts/minimap.gd")
const WindowManager := preload("res://scripts/ui/window_manager.gd")
const SkillsPanel := preload("res://scripts/ui/skills_panel.gd")
const XpDrops := preload("res://scripts/ui/xp_drops.gd")
const Notice := preload("res://scripts/ui/notice.gd")
const EquipmentPanel := preload("res://scripts/ui/equipment_panel.gd")
const BuiltWindow := preload("res://scripts/ui/built_window.gd")
const BankPanel := preload("res://scripts/ui/bank_panel.gd")
const DeparturesPanel := preload("res://scripts/ui/departures_panel.gd")
const RideOverlay := preload("res://scripts/ui/ride_overlay.gd")
const IntroCinema := preload("res://scripts/intro_cinema.gd")
const DepartureEffect := preload("res://scripts/departure_effect.gd")
const TramFleet := preload("res://scripts/tram_fleet.gd")
const ShopPanel := preload("res://scripts/ui/shop_panel.gd")
const TradePanel := preload("res://scripts/ui/trade_panel.gd")
const ExchangePanel := preload("res://scripts/ui/exchange_panel.gd")
const MakePanel := preload("res://scripts/ui/make_panel.gd")
const DialoguePanel := preload("res://scripts/ui/dialogue_panel.gd")
const Veil := preload("res://scripts/ui/veil.gd")
const DevView := preload("res://scripts/dev_view.gd")
const Banner := preload("res://scripts/ui/banner.gd")
const CombatHud := preload("res://scripts/ui/combat_hud.gd")
const DevOverlays := preload("res://scripts/dev_overlays.gd")
const DevRender := preload("res://scripts/dev_render.gd")
const UiInspector := preload("res://scripts/ui_inspector.gd")
const OptionsPanel := preload("res://scripts/ui/options_panel.gd")
const WorldMap := preload("res://scripts/ui/world_map.gd")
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
const RecoveryCache := preload("res://scripts/recovery_cache.gd")
const SettingsScreen := preload("res://scripts/ui/settings_screen.gd")
const UiTheme := preload("res://scripts/ui/ui_theme.gd")
const HoverTip := preload("res://scripts/ui/hover_tip.gd")
const HoverFrame := preload("res://scripts/ui/hover_frame.gd")

var world: Node3D

## Makes everything; called once, by the scene.
func build() -> void:
	var layer := CanvasLayer.new()
	world.add_child(layer)
	_build_corner(layer)
	_build_windows(layer)
	world.bank = BankPanel.new(world._library)
	world.shop = ShopPanel.new(world._library)
	world.making = MakePanel.new(world._library)
	world.trade = TradePanel.new(world._library)
	world.exchange = ExchangePanel.new(world._library)
	for panel: Control in [world.bank, world.shop, world.making, world.trade, world.exchange]:
		panel.set_anchors_preset(Control.PRESET_CENTER)
		panel.grow_horizontal = Control.GROW_DIRECTION_BOTH
		panel.grow_vertical = Control.GROW_DIRECTION_BOTH
		panel.chosen.connect(world.perform)
		panel.menu_requested.connect(func(entries: Array, at: Vector2) -> void: world.menu.open(at, entries))
		panel.visibility_changed.connect(world._shade_windows)
		layer.add_child(panel)
	world.hover_frame = HoverFrame.new()
	layer.add_child(world.hover_frame)
	world.departures = DeparturesPanel.new()
	world.departures.set_anchors_preset(Control.PRESET_CENTER)
	world.departures.grow_horizontal = Control.GROW_DIRECTION_BOTH
	world.departures.grow_vertical = Control.GROW_DIRECTION_BOTH
	world.departures.ride.connect(func(stop: int) -> void:
		if world._can_send():
			world.conn.ride(stop))
	layer.add_child(world.departures)
	world.ride_overlay = RideOverlay.new()
	layer.add_child(world.ride_overlay)
	world._ui_layer = layer
	world.cinema = IntroCinema.new()
	world.add_child(world.cinema)
	world.trams = TramFleet.new()
	world.add_child(world.trams)
	world.departure = DepartureEffect.new()
	world.add_child(world.departure)
	world.dialogue = DialoguePanel.new()
	world.dialogue.pin(world.DIALOGUE_FOOT)
	world.dialogue.continued.connect(func(seq: int) -> void:
		if world._can_send():
			world.conn.dialogue_continue(seq))
	world.dialogue.chose.connect(func(seq: int, option: int) -> void:
		if world._can_send():
			world.conn.dialogue_choose(seq, option))
	world.dialogue.refused.connect(func(reason: String) -> void: world.messages.add_line(reason, "", UiTheme.CHAT_GAME))
	world.dialogue.dismissed.connect(func() -> void:
		if world._can_send():
			world.conn.dialogue_close())
	layer.add_child(world.dialogue)
	world.xp_drops = XpDrops.new()
	layer.add_child(world.xp_drops)
	world.xp_drops.tips = world.slot_panels.skills.tip_of
	world.notices = Notice.new()
	layer.add_child(world.notices)
	world.tooltip = HoverTip.new()
	layer.add_child(world.tooltip)
	world.menu = ContextMenu.new()
	world.menu.chosen.connect(world.perform)
	layer.add_child(world.menu)
	world.settings = SettingsScreen.new()
	world.settings.edit_requested.connect(func() -> void:
		world.settings.close()
		world.windows.set_editing(true))
	world.settings.help_requested.connect(func() -> void:
		world.settings.close()
		world.help.open())
	world.settings.quit_requested.connect(world._quit)
	world.settings.logout_requested.connect(world._log_out)
	world.settings.settings_requested.connect(world.open_options)
	layer.add_child(world.settings)
	world.overlays = DevOverlays.new()
	world.add_child(world.overlays)
	if OS.is_debug_build():
		var inspector := UiInspector.new()
		world.add_child(inspector)
		world.overlays.changed.connect(func() -> void: inspector.set_active(world.overlays.is_on("ui")))
	world.combat_hud = CombatHud.new()
	layer.add_child(world.combat_hud)
	layer.move_child(world.combat_hud, 0)  # under every window and menu
	world.banner = Banner.new()
	layer.add_child(world.banner)
	world.level_card = LevelCard.new()
	world.level_card.unlocks = world.slot_panels.skills.unlocks
	layer.add_child(world.level_card)
	world.quest_card = QuestCard.new()
	layer.add_child(world.quest_card)
	world.options = OptionsPanel.new(DevOverlays.NAMES, OS.is_debug_build(), world.binds,
		DevRender.mode_titles() if world.dev_render != null else {},
		DevRender.kind_titles() if world.dev_render != null else {})
	if world.dev_render != null:
		world.options.render_mode_picked.connect(world.dev_render.set_mode)
		world.options.render_kind_toggled.connect(world.dev_render.set_shown)
		world.options.render_reset.connect(world.dev_render.reset)
		world.dev_render.changed.connect(func() -> void:
			world.options.show_render(world.dev_render.mode, DevRender.KINDS.keys().filter(
				func(kind: String) -> bool: return not world.dev_render.is_shown(kind))))
		world.options.show_render(world.dev_render.mode)
	world.options.dev_view_picked.connect(func(mode: int) -> void:
		world.dev_view.set_mode(mode)
		world._remember_dev_view())
	world.options.overlay_toggled.connect(world.overlays.set_on)
	world.options.command_pressed.connect(func(text: String) -> void: world._say(text))
	layer.add_child(world.options)
	world.quest_book = QuestBook.new()
	layer.add_child(world.quest_book)
	world.world_map = WorldMap.new()
	world.world_map.library = world._library
	layer.add_child(world.world_map)
	world.minimap.map_requested.connect(world._toggle_map)
	world.quest_book.pin_toggled.connect(world.toggle_pin)
	world.journal.picked.connect(func(quest: String) -> void:
		world.help.close()
		world.quest_book.show_quest(quest))
	world.help = HelpPanel.new()
	world.help.place_picked.connect(func(place: String) -> void: world._say("::tele " + place))
	world.help.command_picked.connect(func(text: String) -> void:
		world._open_chat()
		world.chat.input.text = text
		world.chat.input.caret_column = text.length())
	layer.add_child(world.help)
	layer.move_child(world.settings, -1)  # the Esc screen covers it
	layer.move_child(world.menu, -1)  # a menu is above everything it can open over
	world._highlight = world._unshaded(Color(1.0, 0.72, 0.30, 0.035))
	world._highlight.blend_mode = BaseMaterial3D.BLEND_MODE_ADD

	world._banner = PanelContainer.new()
	world._banner.set_anchors_preset(Control.PRESET_CENTER_TOP)
	world._banner.grow_horizontal = Control.GROW_DIRECTION_BOTH
	world._banner.position.y = 48.0
	world._banner.theme = UiTheme.theme()
	world._banner_label = Label.new()
	world._banner.add_child(world._banner_label)
	world._banner.visible = false
	layer.add_child(world._banner)

## Top left: the dev view.
func _build_corner(layer: CanvasLayer) -> void:
	world.dev_view = DevView.new(world)
	# On a layer of its own above the interface: the F1 readout is never covered by a window, menu or the Esc screen.
	var top := CanvasLayer.new()
	top.layer = layer.layer + 50
	world.add_child(top)
	top.add_child(world.dev_view)

## The default places are for a 1280 x 720 screen; each window keeps to its corner on others.
func _build_windows(layer: CanvasLayer) -> void:
	world.messages = MessageBox.new()
	world.chat = ChatBox.new(world.messages)
	world.chat.send = world._say
	world.minimap = Minimap.new()
	world.minimap.library = world._library
	world.minimap.walk_requested.connect(world._walk)
	world.minimap.north_requested.connect(func() -> void: world.rig.set_angles(0.0, world.rig.pitch))
	world.minimap.run_requested.connect(world.toggle_run)
	world.haul_timer = Label.new()
	world.haul_timer.visible = false
	world.haul_timer.mouse_filter = Control.MOUSE_FILTER_IGNORE
	world.haul_timer.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	world.haul_timer.add_theme_color_override(&"font_color", RecoveryCache.SIGNAL)
	world.haul_timer.add_theme_color_override(&"font_outline_color", Color(0.0, 0.0, 0.0, 0.8))
	world.haul_timer.add_theme_constant_override(&"outline_size", 6)
	layer.add_child(world.haul_timer)
	world.haul_timer.set_anchors_and_offsets_preset(Control.PRESET_CENTER_TOP)
	world.haul_timer.grow_horizontal = Control.GROW_DIRECTION_BOTH
	world.haul_timer.offset_top = 40.0
	world.windows = WindowManager.new()
	layer.add_child(world.windows)
	world.windows.changed.connect(world._on_layout_changed)
	world.windows.locked_changed.connect(func(on: bool) -> void:
		world.notify("Interface locked." if on else "Interface unlocked."))
	world.windows.menu_requested.connect(func() -> void:
		world.menu.close()
		world.settings.close() if world.settings.visible else world.settings.open())
	world.bag_window = BuiltWindow.new("inventory", world._library)
	world.windows.add_window("minimap", "Minimap", world.minimap, Vector2(160, 160), Rect2(1652, 8, 260, 260), Vector2(480, 480))
	_add_built(world.chat)
	world.chat.rebuilt.connect(func() -> void: world.windows.set_through_part("messages", world.chat.well))
	world.windows.set_through_part("messages", world.chat.well)  # click-through frees the lines only, not the title bar or the box to type in
	world.bag_window.asking.connect(func(intent: String) -> void:
		world.stop_using()
		if intent != "move_item":
			world._acting = {})
	world.bag_window.first_say = world._use_on_slot
	world.bag_window.needs = {"bag": "slots"}
	world.bag_window.rebuilt.connect(func() -> void:
		world.menu.close()  # what it offers belongs to the old controls
		world.stop_using()
		world.slot_panels.inventory = world.bag_window.parts.bag
		world._shade_windows())
	world.bag_window.chosen.connect(world.perform)
	world.bag_window.menu_requested.connect(func(entries: Array, at: Vector2) -> void: world.menu.open(at, entries))
	var gear := EquipmentPanel.new(world._library)
	gear.rebuilt.connect(func() -> void: world.menu.close())
	gear.chosen.connect(world.perform)
	gear.menu_requested.connect(func(entries: Array, at: Vector2) -> void: world.menu.open(at, entries))
	var skills := SkillsPanel.new()
	skills.goal_toggled.connect(func(skill: String, level: int) -> void: world.toggle_pin(Goals.name_of(skill, level)))
	world.character = CharacterPanel.new()
	world.character.style_chosen.connect(func(style: int) -> void:
		if world._can_send():
			world.conn.set_combat_style(style))
	world.slot_panels = {"inventory": world.bag_window.parts.bag, "equipment": gear, "skills": skills}
	world.veils = {"inventory": Veil.new(world.bag_window, world.bag_window.window.title), "equipment": Veil.new(gear, gear.window.title)}
	_add_built(world.bag_window, world.veils.inventory)
	_add_built(gear, world.veils.equipment)
	_add_built(skills)
	_add_built(world.character)
	world.journal = JournalPanel.new()
	_add_built(world.journal)
	world.tracker = TrackerPanel.new()
	world.windows.add_window("tracker", "Tracker", world.tracker, Vector2(160, 100), Rect2(1384, 8, 260, 330))
	world.journal.pin_toggled.connect(world.toggle_pin)
	world.tracker.unpinned.connect(world.toggle_pin)
	world.tracker.book_requested.connect(func(quest: String) -> void:
		world.help.close()
		world.quest_book.show_quest(quest))
	_build_abilities()

## A dock window made from its file, as it says to open it. `content` is what holds it, if not itself.
func _add_built(built: BuiltWindow, content: Control = built) -> void:
	var said: Dictionary = built.window
	world.windows.add_window(built.id(), said.title, content, said.min, said.home, said.max if said.max != Vector2.ZERO else Vector2.INF)

## The bar sits along the bottom, between the messages and the side windows; the book shares their tabs.
func _build_abilities() -> void:
	world.ability_bar = AbilityBar.new(world.abilities)
	world.ability_book = AbilityBook.new(world.abilities)
	world.windows.add_window("bar", "Ability bar", world.ability_bar, Vector2(220, 76), Rect2(666, 910, 588, 82))
	_add_built(world.ability_book)
	world.abilities.load_from(world._library)
	world.ability_bar.set_slots([])
	world.abilities.pressed.connect(func(id: int) -> void:
		if world._can_send():
			world.fight_with(id)
			world.conn.use_ability(id))
	world.ability_bar.arranged.connect(func(keys: Array) -> void:
		world.windows.set_bar_slots(keys)
		send_auto())
	world.binds.changed.connect(world.ability_bar.refresh)
	world.ability_bar.lock_pressed.connect(func() -> void: world.windows.set_locked(not world.windows.locked()))
	world.windows.locked_changed.connect(world.ability_bar.set_locked)
	world.ability_bar.menu_requested.connect(func(slot: int, at: Vector2) -> void:
		world.menu.open(at, _ability_entries(world.ability_bar.slots[slot], slot)))
	world.ability_book.menu_wanted.connect(func(key: String, at: Vector2) -> void:
		world.menu.open(at, _ability_entries(key, -1)))
	world.ability_book.clicked.connect(func(key: String) -> void: world.perform(_ability_entries(key, -1)[0]))

func send_auto() -> void:
	if world._can_send():
		world.conn.set_auto_abilities(world.ability_bar.auto_ids())

func _toggle_auto(key: String) -> void:
	var keys: Array = world.windows.auto_keys().duplicate()
	if keys.has(key):
		keys.erase(key)
	else:
		keys.append(key)
	world.windows.set_auto_keys(keys)
	world.ability_bar.set_auto(keys)
	send_auto()

## What can be done with an ability, in the book (`slot` -1) or on the bar; the left click's choice first.
func _ability_entries(key: String, slot: int) -> Array:
	var def: Dictionary = world.abilities.by_key(key)
	var target := {"kind": "item", "name": def.name, "examine": def.description, "level": 0}
	var waiting: bool = def.id == world.abilities.queued or def.id == world.abilities.armed
	var entries := [{"kind": "panel", "verb": "Unqueue" if waiting else "Use", "target": target,
		"run": func() -> void: world.abilities.press(def.id)}]
	# Only an attack can be left to itself. The lock holds the bar's arrangement, not this.
	if slot >= 0 and def.get("targeted", false) and not AbilityState.of_implant(def):
		entries.append({"kind": "panel", "verb": "Use by hand" if world.ability_bar.auto.has(key) else "Use automatically",
			"target": target, "run": func() -> void: _toggle_auto(key)})
	if world.ability_bar.is_locked():
		pass  # the bar is locked: nothing is added or taken off
	elif slot >= 0:
		entries.append({"kind": "panel", "verb": "Remove", "target": target,
			"run": func() -> void: world.ability_bar.remove(slot)})
	elif not world.ability_bar.slots.has(key) and world.ability_bar.slots.has(""):
		entries.append({"kind": "panel", "verb": "Add to bar", "target": target,
			"run": func() -> void: world.ability_bar.add(key)})
	entries.append({"kind": "examine", "target": target})
	entries.append({"kind": "cancel"})
	return entries
