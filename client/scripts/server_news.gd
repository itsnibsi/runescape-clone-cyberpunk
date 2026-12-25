extends Node
## What the server says, done to the world scene and the interface: one function for each kind of event `GameConnection`
## hands over, named `_on_<type>`. Add one here when the protocol gains a message; anything it needs from the scene is
## reached through `world`.

const WorkTools := preload("res://scripts/work_tools.gd")
const TileSpace := preload("res://scripts/tile_space.gd")
const Goals := preload("res://scripts/ui/goals.gd")
const UiTheme := preload("res://scripts/ui/ui_theme.gd")

var world: Node3D
## A tick, in seconds (`shared::constants::TICK_MS`).
const TICK_SECONDS := 0.1
var _firing := 0  # the ability last queued, to be named over the player when the server starts it
## Entity ids whose next hit has been shown as a shot.
var _shooters := {}
## How a line on each channel is led in, and its colour.
var _channels := {
	"world": ["[World] %s", UiTheme.CHAT_WORLD],
	"party": ["[Party] %s", UiTheme.CHAT_PARTY],
	"whisper_from": ["From %s", UiTheme.CHAT_WHISPER],
	"whisper_to": ["To %s", UiTheme.CHAT_WHISPER],
}
var _fitted: Array = []  # models of implants that show
const BRACE := "neon/items/worn_grip_brace.tscn"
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

## Everything the server says, after it is done: for `play_bot.gd`, which keeps score.
signal heard(event: Dictionary)

func handle(event: Dictionary) -> void:
	var on := "_on_" + str(event.type)
	if has_method(on):
		call(on, event)
	heard.emit(event)

func _on_welcomed(event: Dictionary) -> void:
	world._add_view(event.player_id, true)
	world.rig.snap_to(world.views[event.player_id].position)

func _on_entered(event: Dictionary) -> void:
	if event.kind == "npc":
		if world._late.is_empty() and world._npc_usec < world.NPC_BUDGET_USEC:
			world._build_npc(event.id, event.npc)
		else:
			world._late.append([event.id, event.npc])
	else:
		world.others[event.id] = event.name
		world._add_view(event.id, false, event.name)

func _on_left(event: Dictionary) -> void:
	world._late = world._late.filter(func(e: Array) -> bool: return e[0] != event.id)
	world._remove_view(event.id)

func _on_message(event: Dictionary) -> void:
	# The editor takes the new maps up itself when it is left.
	var editing: bool = world.editing_map()
	if world.editor != null:
		world.editor.on_server_message(event.text)
	if not editing and event.text == "Maps reloaded.":
		world.reload_maps()
	if event.text.begins_with("Data reloaded.") or event.text.begins_with("Data not reloaded:"):
		world._on_data_reloaded(event.text)
	world._answered = true
	# Someone speaking: their name in the box, the words over their head, and they turn to you.
	if world.npcs.has(event.speaker):
		world.messages.add_line(event.text, world.npcs[event.speaker].name, UiTheme.CHAT_NPC)
		world.views[event.speaker].say(event.text)
		if world.views.has(world.conn.own_id()):
			world.views[event.speaker].face(world.views[world.conn.own_id()].position)
	else:
		world.notify(event.text, world._acting)
	var link := get_node_or_null("/root/JigLink")  # the Jig panel's link, in the editor's own runs
	if link != null:
		link.heard(event.text)

func _on_chat(event: Dictionary) -> void:
	world.messages.add_line(event.text, event.name)
	if world.views.has(event.speaker):
		world.views[event.speaker].say(event.text)

func _on_channel_chat(event: Dictionary) -> void:
	var kind: Array = _channels[event.channel]
	world.messages.add_line(event.text, kind[0] % event.name, kind[1])

func _on_bank_opened(event: Dictionary) -> void:
	world._open_bank(event.items)

func _on_bank(event: Dictionary) -> void:
	world.bank.fill("bank.slots", event.items)

func _on_bank_closed(_event: Dictionary) -> void:
	world._close_panel(world.bank)

func _on_shop_opened(event: Dictionary) -> void:
	world._open_shop(event.shop, event.items)

func _on_shop(event: Dictionary) -> void:
	world.shop.show_shelf(event.items)

func _on_shop_closed(_event: Dictionary) -> void:
	world._close_panel(world.shop)

func _on_trade(event: Dictionary) -> void:
	world._open_trade(event)

func _on_trade_closed(_event: Dictionary) -> void:
	world._close_panel(world.trade)

func _on_exchange_opened(event: Dictionary) -> void:
	world._open_exchange(event.slots, event.offers)

func _on_exchange(event: Dictionary) -> void:
	world.exchange.show_offers(event.offers)

func _on_exchange_closed(_event: Dictionary) -> void:
	world._close_panel(world.exchange)

func _on_exchange_prices(event: Dictionary) -> void:
	world.exchange.show_prices(event)

func _on_make_opened(event: Dictionary) -> void:
	world._open_make(event.station)

func _on_make_closed(_event: Dictionary) -> void:
	world._close_panel(world.making)

func _on_dialogue_say(event: Dictionary) -> void:
	world._answered = true
	if world.npcs.has(event.speaker):
		var them: Dictionary = world.npcs[event.speaker]
		world.stop_using()
		world.menu.close()
		world.dialogue.show_line(them.name, them.model, event.seq, event.text)
		world.messages.add_line(event.text, them.name, UiTheme.CHAT_NPC)
		if world.views.has(world.conn.own_id()):
			world.views[event.speaker].face(world.views[world.conn.own_id()].position)

func _on_dialogue_options(event: Dictionary) -> void:
	world._answered = true
	if world.npcs.has(event.speaker):
		var them: Dictionary = world.npcs[event.speaker]
		world.dialogue.show_choices(them.name, them.model, event.seq, event.options, event.locked)

func _on_dialogue_closed(_event: Dictionary) -> void:
	world.dialogue.close()

func _on_exhausted(event: Dictionary) -> void:
	for thing: Vector4i in event.added:
		world.map.set_exhausted(thing, true)
	for thing: Vector4i in event.removed:
		world.map.set_exhausted(thing, false)

func _on_vars(event: Dictionary) -> void:
	if world._library.set_vars(event.values):
		world.map.apply_stage()
		world._horizon.light_tower(world._library)
		world.minimap.repaint()
		world.world_map.repaint()
	world.guide.set_vars(event.values)
	world._mark_quests()
	world._show_journal()
	world._announce_quests()
	var style_var: int = world._library.id_of("var.combat_style")
	if event.values.has(style_var):
		world.character.show_style(event.values[style_var])
	world.character.show_record(event.values, world._library.id_of)
	var played_var: int = world._library.id_of("var.playtime")
	if event.values.has(played_var):
		world.character.show_playtime(event.values[played_var])

func _on_inventory(event: Dictionary) -> void:
	world.guide.set_carried(event.items)
	world._mark_quests()
	world._show_journal()
	world.bank.fill("inventory.slots", event.items)
	world.shop.show_carried(event.items)
	world.trade.show_carried(event.items)
	world.exchange.show_carried(event.items)
	world.making.show_carried(event.items)
	world.bag_window.fill("inventory.slots", event.items)
	# What was being used may have gone or moved.
	var bag: Control = world.slot_panels.inventory
	if not world.using.is_empty() and bag.items.get(world.using.slot, {}).get("item") != world.using.item:
		world.stop_using()

func _on_equipment(event: Dictionary) -> void:
	world.bank.fill("equipment.slots", event.items)
	world.slot_panels.equipment.show_items(event.items)
	world._worn_ids = event.items.map(func(i: Dictionary) -> int: return i.item)
	world.abilities.set_gun(world._library != null and world._worn_ids.any(func(id: int) -> bool: return world._library.item(id).get("gun", false)))
	world._show_figures()
	_dress_own()

## What is worn, and what is fitted that shows. Implants are only told of one's own, so only one's own brace shows.
func _dress_own() -> void:
	if world.views.has(world.conn.own_id()):
		world.views[world.conn.own_id()].wear(world._worn_models(world._worn_ids) + _fitted)

func _on_appearance(event: Dictionary) -> void:
	if world.views.has(event.id):
		world.views[event.id].wear(world._worn_models(Array(event.items)))

func _on_ground(event: Dictionary) -> void:
	world.ground.apply(event.added, event.removed)

func _on_cache(event: Dictionary) -> void:
	world.cache.apply(event)

func _on_layout(event: Dictionary) -> void:
	world.windows.apply(event.text)
	world.ability_bar.set_slots(world.windows.bar_slots())
	world.ability_bar.set_auto(world.windows.auto_keys())
	world.ui.send_auto()
	world.ability_bar.set_locked(world.windows.locked())
	world._show_pins()

func _on_skills(event: Dictionary) -> void:
	world.slot_panels.skills.show_skills(event.skills)
	world.quest_book.set_skills(event.skills)
	world.guide.set_skills(event.skills)
	world._mark_quests()
	world._skills_now = event.skills
	for goal: String in Goals.reached(world.windows.pins(), world._skills_now):
		world.messages.add_line("Goal reached: %s." % goal, "", UiTheme.AMBER)
		world.toggle_pin(goal)
	world._show_pins()
	world.xp_drops.set_skills(event.skills)
	for skill: Dictionary in event.skills:
		world._levels[skill.name] = skill.level
	world._show_figures()
	var levels := {}
	for skill: Dictionary in event.skills:
		levels[skill.name] = skill.level
	world.making.show_levels(levels)
	world.abilities.set_levels(levels)
	world.slot_panels.equipment.show_constitution(levels.get("Constitution", 10))

func _on_implants(event: Dictionary) -> void:
	var brace: int = world._library.id_of("item.grip_brace")
	_fitted = [BRACE] if event.items.any(func(i: Dictionary) -> bool: return i.item == brace) else []
	_dress_own()
	world.slot_panels.equipment.show_implants(event.items)
	world.abilities.set_given(event.items.map(func(i: Dictionary) -> int: return world._library.item(i.item).get("gives", 0)))
	world._show_charge()

func _on_charge(event: Dictionary) -> void:
	world.slot_panels.equipment.show_charge(event.percent)
	world._show_charge()

func _on_adrenaline(event: Dictionary) -> void:
	world.abilities.set_adrenaline(event.percent)

func _on_cooldowns(event: Dictionary) -> void:
	world.abilities.set_waits(event.global, event.abilities)
	if _firing != 0 and event.global > 0.0 and world.views.has(world.conn.own_id()):
		world.views[world.conn.own_id()].show_effect(str(world.abilities.by_id(_firing).get("name", "")), 1.2)
		_firing = 0

func _on_ability_queued(event: Dictionary) -> void:
	world.abilities.set_queued(event.next, event.armed)
	if event.next != 0:
		_firing = event.next

func _on_ability_refused(event: Dictionary) -> void:
	world.abilities.refused()
	_firing = 0
	_refuse_ability(event.ability, event.why)

func _on_effect(event: Dictionary) -> void:
	if not world.views.has(event.id):
		return
	var view: Node3D = world.views[event.id]
	if event.word == "Parrying":
		if event.id != world.conn.own_id():  # our own was shown at the key
			view.brace(event.seconds)
		return
	view.show_effect(event.word, event.seconds)
	if event.word == "Open":
		view.reel(event.seconds)
		if event.seconds > 0.0:
			world.fight_sound.play("open", view.position)

func _on_parry_wait(event: Dictionary) -> void:
	world.parry_left = event.seconds
	if event.seconds == 0.0 and world.views.has(world.conn.own_id()):
		world.views[world.conn.own_id()].brace(0.0)

func _on_wind_up(event: Dictionary) -> void:
	if world.views.has(event.id):
		world.views[event.id].wind_up(Vector2(event.x, event.y), event.seconds, event.reach)
		if event.seconds > 0.0:
			world.fight_sound.play("tell", world.views[event.id].position)

func _on_xp_gained(event: Dictionary) -> void:
	world.xp_drops.add(event.name, event.amount)
	# The only word of a catch the client gets: experience, while a line is out.
	if world.views.has(world.conn.own_id()):
		world.views[world.conn.own_id()].bite()

func _on_health(event: Dictionary) -> void:
	if world.views.has(event.id):
		world.views[event.id].set_health(event.current, event.max)
		if event.current == 0:
			world.fight_sound.play("fall", world.views[event.id].position)
	if event.id == world.conn.own_id():
		world._health = Vector2i(event.current, event.max)
		world.slot_panels.skills.show_health(event.current, event.max)
		world.character.show_health(event.current, event.max)
		world.ability_bar.set_health(event.current, event.max)

func _on_shot(event: Dictionary) -> void:
	if world.views.has(event.attacker) and world.views.has(event.target):
		world.views[event.attacker].shoot(world.views[event.target].position)
		_shooters[event.attacker] = true

func _on_hit(event: Dictionary) -> void:
	world._engage(event.attacker, event.target)
	if world.views.has(event.target):
		world.views[event.target].show_hit(event.damage, event.kind)
	if world.views.has(event.attacker) and world.views.has(event.target):
		var target: Node3D = world.views[event.target]
		var hard: bool = event.damage > 0 and (world.views[event.attacker].heavy() or target.effects().has("Open"))
		# A shot is already shown; only a blow lunges.
		if not _shooters.erase(event.attacker):
			world.views[event.attacker].attack(target.position, hard)
		if event.damage > 0:
			target.flinch(hard)
		if event.kind != "over_time":
			world.fight_sound.play("parry" if event.kind == "parried" else "miss" if event.damage == 0 else "heavy" if hard else "hit",
					target.position)
		var ours: bool = world.conn.own_id() in [event.attacker, event.target]
		if ours and event.kind == "parried":
			world.rig.kick(0.05)
		elif ours and hard:
			world.rig.kick(0.09 if event.target == world.conn.own_id() else 0.05)

func _on_riding(event: Dictionary) -> void:
	if event.id == world.conn.own_id():
		world.riding = event.on
		if event.on:
			world.departures.close()
		else:
			world._ride = {}
			world.ride_overlay.end()
			world.cinema.finish()
			world.rig.locked = false
			if not _before_cart.is_empty():
				world.rig.play(world._look_round(world.rig.yaw, _before_cart.pitch, _before_cart.distance))
				_before_cart = {}
	if world.views.has(event.id):
		world.views[event.id].set_riding(event.on)
	world.trams.riding(event.id, event.on, world.views.get(event.id))

func _on_departures(event: Dictionary) -> void:
	world.stop_using()
	world.menu.close()
	world.departures.open(event.stops, Vector2i(event.x, event.y), event.name)

func _on_ride_started(event: Dictionary) -> void:
	var at := Vector2(event.x, event.y)
	var ahead := Vector2(event.ahead_x, event.ahead_y)
	if event.cart:
		world.trams.cart(event.id, at, ahead)
	else:
		world.trams.called(event.id, at, ahead)
	if event.id == world.conn.own_id():
		world._ride = {"from": at, "steps": maxf(event.steps, 1.0)}
		if event.cart:
			if _before_cart.is_empty():
				_before_cart = {"pitch": world.rig.pitch, "distance": world.rig.distance}
			var shot: int = event.get("shot", 0)
			world.rig.locked = shot > 0
			if shot > 0:
				world._ride = {}
				world.ride_overlay.end()
				world.cinema.shot(_shot_seconds(event.steps), [world._ui_layer, world._region_card])
				world.rig.play(INTRO_SHOTS[mini(shot, INTRO_SHOTS.size()) - 1])
			else:
				world.cinema.finish()
				world.ride_overlay.begin_cart(event.to)
				world.rig.play(CART_SHOT)
			if world.views.has(event.id):
				world.rig.snap_to(world.views[event.id].position)
		else:
			world.ride_overlay.begin(event.to)

func _on_working(event: Dictionary) -> void:
	var worked: Variant = Vector2(event.x, event.y) if event.active else null
	world._jolt.set_working(event.id, worked, world.map.targets() if event.active else [])
	if world.views.has(event.id):
		world.views[event.id].set_working(worked, WorkTools.tool_at(world, worked) if event.active else "")

func _on_departing(event: Dictionary) -> void:
	# The server will move us in `ticks` ticks: build the place meanwhile, and dissolve; zero calls it off.
	if event.ticks == 0:
		world.departure.cancel()
		world.map.cancel_prepare()
	else:
		world.map.prepare(Vector2i(event.x, event.y), event.plane)
		world.departure.start(world.views.get(world.conn.own_id()), world._env, event.ticks * TICK_SECONDS)

func _on_teleported(event: Dictionary) -> void:
	var own_id: int = world.conn.own_id()
	if world.views.has(own_id):
		world.views[own_id].snap(Vector2(event.x, event.y))
		world.rig.snap_to(world.views[own_id].position)
		world.departure.arrive(world.views[own_id])
	world.steering.stop()
	world.has_destination = false

func _on_facing(event: Dictionary) -> void:
	if world.views.has(event.id):
		world.views[event.id].face(TileSpace.to_world(Vector2(event.x, event.y)))

func _on_disconnected(event: Dictionary) -> void:
	world.connection_lost.emit(event.reason)

func _on_line_dropped(event: Dictionary) -> void:
	world.line_dropped.emit(event.restart)

## How long a shot of `steps` lasts: the cart's moment standing, then two ticks a tile. The server pads a shot's steps
## by the tiles a cart brakes over (`CART_BRAKE_TILES`), so that it does not.
func _shot_seconds(steps: int) -> float:
	return (10 + (steps - 8) * 2) * TICK_SECONDS

## Why a press did nothing, said over the slot it was made on.
func _refuse_ability(id: int, why: String) -> void:
	var slot: int = world.ability_bar.slots.find(world.abilities.by_id(id).get("key", ""))
	if slot < 0:
		world.notices.show_text(why)
		return
	var rect: Rect2 = world.ability_bar.cell_rect(slot)
	var over := Vector2(rect.get_center().x, rect.position.y)
	world.notices.show_text(why, false, func() -> Variant: return over)
