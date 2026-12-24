extends Node3D
## Any person in the world: an animated character with a billboard name tag. The player's jacket is rust orange and
## other players' moss green (palette in docs/world/world.md); NPCs wear what their model wears.

const TileSpace := preload("res://scripts/tile_space.gd")
const Character := preload("res://scripts/character.gd")
const OverheadLabel := preload("res://scripts/overhead_label.gd")
const HitBadge := preload("res://scripts/hit_badge.gd")
const Markup := preload("res://scripts/markup.gd")
const Models := preload("res://scripts/models.gd")
const Life := preload("res://scripts/life.gd")
const WorkTools := preload("res://scripts/work_tools.gd")
const PLAYER_MODEL := "characters/traveller.tscn"
const SELF_COLOR := Color(0.66, 0.32, 0.12)
const OTHER_COLOR := Color(0.36, 0.45, 0.22)
const TURN_SPEED := 12.0
## Names and speech over heads.
const FONT_SIZE := 23
## Speech is larger than the names, in a colour no name has; a line may start with a colour tag to change it.
const SPEECH_FONT_SIZE := 24
const SPEECH_WIDTH := 640.0
const SPEECH_SECONDS := 4.0
const SPEECH_SECONDS_MOST := 12.0
const SPEECH_COLOR := Color(1.0, 0.84, 0.45)
## The click box of something lying on the water, and how high its name floats.
const LOW := 0.35
## The health bar over a fighter, and the numbers that rise from a hit.
const BAR_WIDTH := 0.8
const BAR_THICK := 0.11
const BAR_SHADER := preload("res://scripts/health_bar.gdshader")
const NAIL_LENGTH := 0.35
const NAIL_HEIGHT := 1.0
## Metres a second: quick, but slow enough to be seen.
const NAIL_SPEED := 28.0
const NAIL_COLOR := Color(0.9, 0.88, 0.8)
const REAR_BACK := 0.35  # radians, winding up
const LUNGE := 0.3
const BAR_SECONDS := 8.0
## While the bar shows, the name and what is said lift this many pixels, so they never sit on it at any zoom.
const BAR_CLEARANCE := 18.0
const HIT_SECONDS := 1.2
const HIT_RISE := 0.7
## Where a splat starts, as a share of the body's height: the waist.
const HIT_START := 0.5
const HIT_FONT_SIZE := 34
## The badge's texture is drawn at this share of the number's pixel size.
const HIT_BADGE_SCALE := 1.0
## Blows landing together fan out round the waist instead of printing over each other (pixels, up is positive).
const HIT_FAN := [Vector2(0, 0), Vector2(-34, 14), Vector2(34, 14), Vector2(0, 40)]
const HIT_TOGETHER := 0.35

var entity_id := 0

var _facing := 0.0
## What it was last told to face. A walk still being drawn turns it along the way, so it turns back on arrival.
var _look: Variant = null
var _stood := false  # has stood still facing `_look`
var _character: Node3D
var _speech: Label3D
var _speech_left := 0.0
var _bar: MeshInstance3D
var _fill := 1.0
## How many nails have been sent from here, for the smoke test.
var shots_shown := 0
var _strike: Tween
var _bar_left := 0.0
var _health := Vector2i(-1, -1)
var _hits := []  # [label, age]
var _effects := {}  # word -> seconds left
var _effect_label: Label3D
var _tag_height := 0.0
var _tag: Label3D
var _role: Label3D
var _mark: Label3D
var _targeted := false
var _placed := Vector2(INF, INF)  # the tile last placed on, the floor then, and where that is in the world
var _placed_floor := 0.0
var _placed_below := false
var _placed_revision := 0
var _placed_at := Vector3.ZERO
var _mine := false
var _near := true
var _life: Life  # what an NPC is doing while it stands
var _tools: WorkTools  # what is held while working
var _shift := Vector3.ZERO  # how far a pose draws the body off its tile
var _laid := false  # lying down, along the way it faces

## `model` is an NPC's model under `client/models/`; empty for a player.
func setup(id: int, mine: bool, display_name: String = "", model := "") -> void:
	entity_id = id
	_mine = mine
	_character = Character.new()
	if mine:
		_character.seen_through = ShaderMaterial.new()
		_character.seen_through.shader = preload("res://scripts/seen_through.gdshader")
	add_child(_character)
	var coat: Variant = (SELF_COLOR if mine else OTHER_COLOR) if model.is_empty() else null
	if not _character.setup(PLAYER_MODEL if model.is_empty() else model, coat):
		push_warning("no usable character model for entity %d" % id)
	elif model.is_empty():
		_character.wear([])  # a player starts with nothing on, not even the build's own pack
	var tag := OverheadLabel.new()
	tag.text = display_name if not display_name.is_empty() else "Player %d" % id
	tag.font_size = FONT_SIZE
	tag.position.y = 0.7 if _character.still else _character.height() + 0.3
	add_child(tag)
	tag.visible = not mine  # you know who you are
	_tag_height = tag.position.y
	_tag = tag
	# Over the name tag, in screen space, so it stays readable at any zoom.
	_speech = tag.duplicate()
	_speech.text = ""
	_speech.modulate = SPEECH_COLOR
	_speech.font_size = SPEECH_FONT_SIZE
	_speech.offset = Vector2(0.0, 20.0)
	_speech.width = SPEECH_WIDTH
	_speech.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_speech.vertical_alignment = VERTICAL_ALIGNMENT_BOTTOM
	_speech.visible = false
	add_child(_speech)

## Which kind of NPC this is, for what it does with itself while it stands (`life.gd`).
func set_life(key: String) -> void:
	if not _character.still:
		_life = Life.new()
		_life.setup(self, _character, key)

## Whether it was told to face something, and so may not face the way it steers.
func looking() -> bool:
	return _look != null

func facing() -> float:
	return _facing

## The pose held while standing about, "" for none; and where the name hangs, for tests.
func posed() -> String:
	return _character.pose_name()

func tag_point() -> Vector3:
	return position + _tag.position.rotated(Vector3.UP, rotation.y)

## A pose has begun (turn to `turned`, the body drawn `shift` off the tile) or ended (null): the name and bar follow.
func settle(turned: Variant, shift: Vector3) -> void:
	_shift = shift
	_laid = _character.lying()
	if turned != null:
		_look = null
		_facing = turned
	_tag_height = _character.height() + 0.3
	var over := shift.rotated(Vector3.UP, -_facing)  # the labels turn with the entity
	_tag.position = Vector3(over.x, _tag_height, over.z)
	for label: Label3D in [_role, _mark, _speech, _effect_label]:
		if label != null:
			label.position = _tag.position
	if _bar != null:
		_bar.position = Vector3(over.x, _character.height() + 0.12, over.z)

## Who they are, in a word or two, small under the name.
func set_role(text: String) -> void:
	if text.is_empty():
		return
	_role = _tag.duplicate()
	_role.text = text
	_role.font_size = FONT_SIZE - 7
	_role.modulate = Color(0.78, 0.72, 0.6)
	_role.offset = Vector2(0.0, -21.0)
	_role.visible = _tag.visible
	add_child(_role)

## The quest mark over the head: "!", "?" or nothing.
## `blocked`: there is a quest here, but not one we can finish yet, so the mark is grey.
func set_quest_mark(text: String, blocked := false) -> void:
	if _mark == null:
		if text.is_empty():
			return
		_mark = _tag.duplicate()
		_mark.font_size = FONT_SIZE * 2
		_mark.outline_size = 14
		_mark.offset = Vector2(0.0, 44.0)
		add_child(_mark)
	_mark.modulate = Color(0.62, 0.62, 0.6) if blocked else Color(1.0, 0.72, 0.2)
	_mark.text = text
	_mark.visible = not text.is_empty() and _near

func quest_mark() -> String:
	return _mark.text if _mark != null else ""

## Float a line over the head for a few seconds, longer ones for longer; a newer line replaces it.
func say(text: String) -> void:
	_speech.text = Markup.strip(text)
	_speech.modulate = Markup.lead_color(text, SPEECH_COLOR)
	_speech.visible = true
	_speech_left = clampf(SPEECH_SECONDS + (_speech.text.length() - 60) * 0.05, SPEECH_SECONDS, SPEECH_SECONDS_MOST)

## What is floating over the head, or "" for nothing.
func speech() -> String:
	return _speech.text if _speech.visible else ""

func _process(delta: float) -> void:
	if _role != null:
		_role.visible = _tag.visible
	if _speech_left > 0.0:
		_speech_left -= delta
		if _speech_left <= 0.0:
			_speech.visible = false
	if _bar_left > 0.0:
		_bar_left -= delta
		if _bar_left <= 0.0 and _health.x >= _health.y:
			_show_bar(false)
	for word: String in _effects.keys():
		_effects[word] -= delta
		if _effects[word] <= 0.0:
			_effects.erase(word)
			_write_effects()
	for hit: Array in _hits.duplicate():
		hit[1] += delta
		var holder: Node3D = hit[0]
		holder.position.y += delta * HIT_RISE / HIT_SECONDS
		# Solid for most of its life, then gone.
		var alpha := clampf((1.0 - hit[1] / HIT_SECONDS) / 0.4, 0.0, 1.0)
		hit[2].modulate.a = alpha
		hit[3].modulate.a = alpha
		if hit[1] >= HIT_SECONDS:
			holder.queue_free()
			_hits.erase(hit)

## Health as `current` of `max`: a bar over the head while hurt or just hit.
func set_health(current: int, max_health: int) -> void:
	if _bar == null:
		_make_bar()
	_health = Vector2i(current, max_health)
	_fill = clampf(float(current) / float(maxi(max_health, 1)), 0.0, 1.0)
	(_bar.material_override as ShaderMaterial).set_shader_parameter("fill", _fill)
	if current < max_health:
		_show_bar(true)
		_bar_left = BAR_SECONDS

## Being the one fought: the enemy strip over the head says the name and health, so the name and bar here step aside.
## The mark on the ground under whoever we are fighting, seen through anything in the way.
var _ring: MeshInstance3D
static var _ring_mesh: TorusMesh

func _show_ring(on: bool) -> void:
	if _ring == null:
		if not on:
			return
		if _ring_mesh == null:
			_ring_mesh = TorusMesh.new()
			_ring_mesh.inner_radius = 0.58
			_ring_mesh.outer_radius = 0.7
			_ring_mesh.rings = 32
			_ring_mesh.ring_segments = 3
			var paint := StandardMaterial3D.new()
			paint.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED
			paint.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA
			paint.albedo_color = Color(0.95, 0.27, 0.18, 0.75)
			paint.no_depth_test = true
			_ring_mesh.material = paint
		_ring = MeshInstance3D.new()
		_ring.mesh = _ring_mesh
		_ring.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
		_ring.scale.y = 0.15
		_ring.position.y = 0.06
		add_child(_ring)
	_ring.visible = on

## Whether the ring is under them, for tests.
func ringed() -> bool:
	return _ring != null and _ring.visible

func set_targeted(on: bool) -> void:
	_targeted = on
	_show_ring(on)
	_tag.visible = _near and not on and not _mine
	if _bar != null:
		_bar.visible = not on and _bar_left > 0.0

## Animate this one as finely as anyone can see: `away` metres from the camera, and whether it is in the picture at all.
func tend(away: float, seen: bool, delta: float) -> void:
	_character.pace = 0 if not seen and away > 12.0 else 1 if away < 26.0 else 2 if away < 45.0 else 4
	_character.tend(delta, Engine.get_process_frames() + entity_id)

## Whether there is a reason to seek this one out: a trade or a quest, not one more face in the crowd.
func notable() -> bool:
	return _role != null or not quest_mark().is_empty()

## Whether it is close enough to be named. People are seen from much further off than their names are worth reading.
func set_near(near: bool) -> void:
	if near == _near:
		return
	_near = near
	_tag.visible = near and not _targeted and not _mine
	if _mark != null:
		_mark.visible = near and not _mark.text.is_empty()

func _show_bar(on: bool) -> void:
	_bar.visible = on and not _targeted
	var lift := BAR_CLEARANCE if on else 0.0
	_tag.offset.y = lift
	_speech.offset.y = 20.0 + lift
	if _effect_label != null:
		_effect_label.offset.y = -22.0 + lift

## `word` is true of them for the next `seconds`: floated over the name until art says it better.
func show_effect(word: String, seconds: float) -> void:
	if _effect_label == null:
		_effect_label = OverheadLabel.new()
		_effect_label.font_size = SPEECH_FONT_SIZE - 8
		_effect_label.modulate = Color(1.0, 0.72, 0.30)
		_effect_label.position.y = _tag_height
		_effect_label.offset = Vector2(0.0, -22.0 + (BAR_CLEARANCE if _bar != null and _bar.visible else 0.0))
		add_child(_effect_label)
	_effects[word] = seconds
	_write_effects()

## `(current, max)`, or `(-1, -1)` before the server has said.
func health() -> Vector2i:
	return _health

## What is true of this one: word -> seconds left.
func effects() -> Dictionary:
	return _effects.duplicate()

func effects_text() -> String:
	return _effect_label.text if _effect_label != null and _effect_label.visible else ""

func _write_effects() -> void:
	_effect_label.text = "  ".join(_effects.keys())
	_effect_label.visible = not _effects.is_empty()

## Winding up a heavy blow at a tile: it rears back, and a mark on that tile fills until the blow lands. Zero seconds
## calls it off.
var _marked_tile: Node3D
var _winding: Tween
var wind_ups_shown := 0  # for tests

## How long before it lands a parry turns an aimed blow (`PARRY_TICKS` in `shared/src/combat.rs`), when its tile flashes.
const PARRY_SECONDS := 0.5
const AIMED := Color(1.0, 0.42, 0.08)
const FLASH := Color(1.0, 0.95, 0.72)
const WIDE_SHADER := preload("res://scripts/wide_mark.gdshader")
## A blow told of is a heavy one if it lands within this of its time.
const LANDS_WITHIN := 0.5
var _heavy_until := 0

## `reach` is how many tiles round the marked one it strikes: 0 is aimed, and can be parried.
func wind_up(tile: Vector2, seconds: float, reach := 0) -> void:
	_end_wind_up()
	if seconds <= 0.0:
		return
	wind_ups_shown += 1
	_heavy_until = Time.get_ticks_msec() + int((seconds + LANDS_WITHIN) * 1000.0)
	var at := TileSpace.to_world(tile)
	face(at)
	_marked_tile = Node3D.new()
	_marked_tile.top_level = true
	add_child(_marked_tile)
	_marked_tile.global_position = at
	_winding = create_tween().set_parallel()
	if reach > 0:
		_winding.tween_property(_mark_wide(reach), "shader_parameter/fill", 1.0, seconds)
	else:
		_mark_square(0.35, 0.05)
		var filling := _mark_square(0.7, 0.06)
		filling.scale = Vector3(0.05, 1.0, 0.05)
		_winding.tween_property(filling, "scale", Vector3.ONE, seconds)
		_winding.tween_property(filling.mesh.material, "albedo_color", Color(FLASH, 0.95), 0.06) \
				.set_delay(maxf(seconds - PARRY_SECONDS, 0.0))
	_winding.tween_property(_character, "rotation:x", -REAR_BACK, seconds * 0.4).set_ease(Tween.EASE_OUT)
	_winding.chain().tween_callback(_end_wind_up)

## Seconds until the blow being wound up lands, or -1.
func lands_in() -> float:
	return (_heavy_until - Time.get_ticks_msec()) / 1000.0 - LANDS_WITHIN if winding_up() else -1.0

## Whether a blow is being wound up, for tests.
func winding_up() -> bool:
	return _marked_tile != null

func _end_wind_up() -> void:
	if _winding != null:
		_winding.kill()
		_winding = null
	if _marked_tile != null:
		_marked_tile.queue_free()
		_marked_tile = null
		create_tween().tween_property(_character, "rotation:x", 0.0, 0.12)

func _mark_square(alpha: float, height: float) -> MeshInstance3D:
	var square := MeshInstance3D.new()
	var shape := PlaneMesh.new()
	shape.size = Vector2(0.94, 0.94)
	var paint := StandardMaterial3D.new()
	paint.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED
	paint.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA
	paint.albedo_color = Color(AIMED, alpha)
	paint.no_depth_test = true  # the one winding up is often big enough to stand on it
	shape.material = paint
	square.mesh = shape
	square.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	square.position.y = height
	_marked_tile.add_child(square)
	return square

## The square a wide blow strikes, as its material.
func _mark_wide(reach: int) -> ShaderMaterial:
	var side := 2.0 * reach + 1.0
	var square := MeshInstance3D.new()
	var shape := PlaneMesh.new()
	shape.size = Vector2(side, side)
	var paint := ShaderMaterial.new()
	paint.shader = WIDE_SHADER
	paint.set_shader_parameter("side", side)
	paint.set_shader_parameter("fill", 0.0)
	shape.material = paint
	square.mesh = shape
	square.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	square.position.y = 0.05
	_marked_tile.add_child(square)
	return paint

## Whether the blow it lands now is one it was winding up.
func heavy() -> bool:
	return Time.get_ticks_msec() < _heavy_until

var _stance: Tween

## Reeling, open to blows: thrown back and swaying until it is over.
func reel(seconds: float) -> void:
	_heavy_until = 0
	_end_wind_up()
	_take_stance()
	if seconds <= 0.0:
		return
	_stance = create_tween()
	_stance.tween_property(_character, "rotation", Vector3(-0.4, 0.0, 0.12), 0.1).set_ease(Tween.EASE_OUT)
	var sways := maxi(int(seconds / 0.5) - 1, 1)
	for i in sways:
		_stance.tween_property(_character, "rotation", Vector3(-0.16, 0.0, 0.14 if i % 2 else -0.14),
				(seconds - 0.3) / sways).set_trans(Tween.TRANS_SINE)
	_stance.tween_property(_character, "rotation", Vector3.ZERO, 0.2)

## Set against a blow: a short lean into it.
func brace(seconds: float) -> void:
	_take_stance()
	if seconds <= 0.0:
		return
	_stance = create_tween()
	_stance.tween_property(_character, "rotation", Vector3(0.2, 0.45, 0.0), 0.05).set_ease(Tween.EASE_OUT)
	_stance.tween_interval(maxf(seconds - 0.15, 0.0))
	_stance.tween_property(_character, "rotation", Vector3.ZERO, 0.1)

func _take_stance() -> void:
	if _stance != null:
		_stance.kill()
	_character.rotation = Vector3.ZERO
	_stance = null

## How full the bar is (0 to 1), or -1 while it is not showing.
func health_bar() -> float:
	return _fill if _bar != null and _bar.visible else -1.0

## A heavy blow goes further, and hangs there this long before both let go.
const HEAVY_REACH := 1.8
const HEAVY_HOLD := 0.08

## Swing at something over there: turn to it and lunge.
func attack(point: Vector3, hard := false) -> void:
	face(point)
	_jolt(Vector3(0.0, 0.0, LUNGE * (HEAVY_REACH if hard else 1.0)), 0.09, 0.2, HEAVY_HOLD if hard else 0.0)

## Fire at `point`: turn to it, kick back, and send a nail there.
func shoot(point: Vector3) -> void:
	face(point)
	_jolt(Vector3(0.0, 0.0, -LUNGE * 0.3), 0.04, 0.12)
	var nail := MeshInstance3D.new()
	var shape := BoxMesh.new()
	shape.size = Vector3(0.03, 0.03, NAIL_LENGTH)
	var paint := StandardMaterial3D.new()
	paint.albedo_color = NAIL_COLOR
	paint.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED
	shape.material = paint
	nail.mesh = shape
	nail.top_level = true
	add_child(nail)
	var from := global_position + Vector3.UP * NAIL_HEIGHT
	var to := point + Vector3.UP * NAIL_HEIGHT
	nail.global_position = from
	if not from.is_equal_approx(to):
		nail.look_at(to)
	var flight := nail.create_tween()
	flight.tween_property(nail, "global_position", to, from.distance_to(to) / NAIL_SPEED)
	flight.tween_callback(nail.queue_free)
	shots_shown += 1

## Take a hit: knocked back a little.
func flinch(hard := false) -> void:
	if _tools != null:
		_tools.drop()
	if _life != null:
		_life.attend()
	_jolt(Vector3(0.0, 0.0, -LUNGE * 0.6 * (HEAVY_REACH if hard else 1.0)), 0.06, 0.18, HEAVY_HOLD if hard else 0.0)

## How far the body is thrown out of place by a lunge or a flinch.
func jolt_distance() -> float:
	return _character.position.length()

func _jolt(offset: Vector3, out_seconds: float, back_seconds: float, hold := 0.0) -> void:
	if _strike != null:
		_strike.kill()
	_character.position = Vector3.ZERO
	_strike = create_tween()
	_strike.tween_property(_character, "position", offset, out_seconds).set_ease(Tween.EASE_OUT)
	if hold > 0.0:
		_strike.tween_interval(hold)
	_strike.tween_property(_character, "position", Vector3.ZERO, back_seconds).set_ease(Tween.EASE_IN_OUT)

## What a hit of this kind reads as: its number and the colour of its badge. A miss is a dash, so it is not mistaken for
## a 0 that landed; every kind also has a badge shape of its own (`hit_badge.gd`).
static func hit_look(damage: int, kind: String) -> Array:
	return ["-" if kind == "miss" else str(damage), HitBadge.fill(kind)]

## A badge with a number in it rises from the waist: what a blow did, drawn by its kind.
func show_hit(damage: int, kind := "hit") -> void:
	var look := hit_look(damage, kind)
	var together := 0
	for hit: Array in _hits:
		if hit[1] < HIT_TOGETHER:
			together += 1
	var fan: Vector2 = HIT_FAN[together % HIT_FAN.size()]
	var holder := Node3D.new()
	holder.position.y = (0.4 if _character.still else _character.height() * HIT_START)
	var badge := Sprite3D.new()
	badge.texture = HitBadge.texture(kind)
	badge.billboard = BaseMaterial3D.BILLBOARD_ENABLED
	badge.no_depth_test = true
	badge.fixed_size = true
	badge.render_priority = 10
	badge.offset = fan / HIT_BADGE_SCALE
	var number := OverheadLabel.new()
	number.text = look[0]
	number.font_size = HIT_FONT_SIZE
	number.modulate = Color.WHITE
	number.outline_modulate = HitBadge.EDGE
	number.render_priority = 12
	number.outline_render_priority = 11
	number.offset = fan
	holder.add_child(badge)
	holder.add_child(number)
	add_child(holder)
	badge.pixel_size = number.pixel_size * HIT_BADGE_SCALE  # set after entering the tree, where the label has fitted itself
	_hits.append([holder, 0.0, badge, number])

func hit_count() -> int:
	return _hits.size()

func _make_bar() -> void:
	var quad := QuadMesh.new()
	quad.size = Vector2(BAR_WIDTH, BAR_THICK)
	var material := ShaderMaterial.new()
	material.shader = BAR_SHADER
	material.render_priority = 9
	_bar = MeshInstance3D.new()
	_bar.mesh = quad
	_bar.material_override = material
	_bar.position = _shift.rotated(Vector3.UP, -_facing) + Vector3.UP * (_character.height() + 0.12 if not _character.still else 0.55)
	_bar.visible = false
	add_child(_bar)

## The box a click has to hit.
func bounds() -> AABB:
	if _character.still:
		return AABB(position - Vector3(0.45, 0.0, 0.45), Vector3(0.9, LOW, 0.9))
	var at := position + _shift
	if _laid:
		var long := Vector3(sin(_facing), 0.0, cos(_facing)).abs() * 0.95 + Vector3(0.35, 0.0, 0.35)
		return AABB(at - Vector3(long.x, 0.0, long.z), Vector3(long.x * 2.0, maxf(_character.height(), LOW), long.z * 2.0))
	return AABB(at - Vector3(0.35, 0.0, 0.35), Vector3(0.7, _character.height(), 0.7))

## What is in the hands for a job, "" for nothing.
func holding() -> String:
	return _tools.holding() if _tools != null else ""

## Something bit: the float dips, if a line is out.
func bite() -> void:
	if _tools != null:
		_tools.bite()

## Work at the thing on this tile (tile indices) with `tool` (an item key, "" for none), or stop with null.
func set_working(at: Variant, tool := "") -> void:
	if _tools == null and not tool.is_empty():
		_tools = WorkTools.new()
		_tools.setup(_character)
	if _tools != null:
		_tools.take(tool if at != null else "", at if at != null else Vector2.ZERO)
	_character.working = at != null
	if at != null:
		face(TileSpace.to_world(at))

## On a Line tram (or off it): the tram itself is the world view's, round whoever it carries.
func set_riding(on: bool) -> void:
	riding = on

var riding := false

## Draws the body this far above its tile: aboard something that runs on raised track.
func set_lift(height: float) -> void:
	_character.position.y = height

## Whether it goes on two feet, as people do.
func on_foot() -> bool:
	if _feet == null:
		_feet = _character.skeleton() != null and _character._creature == null
	return _feet

var _feet: Variant = null  # as `on_foot` found it

## Off the ground by `height`, and leaning `lean` radians (east, north).
func set_air(height: float, lean: Vector2) -> void:
	if height == _air and lean == _lean:
		return
	_air = height
	_lean = lean
	_character.position.y = height
	var over := Vector3(lean.x, 0.0, -lean.y).rotated(Vector3.UP, -rotation.y)
	_character.rotation = Vector3(over.z, 0.0, -over.x)

var _air := 0.0
var _lean := Vector2.ZERO

func working() -> bool:
	return _character.working

## Turn (over the next frames) towards a world position.
func face(point: Vector3) -> void:
	if _life != null:
		_life.attend()
	_look = point
	_stood = false
	_turn_to(point)

func _turn_to(point: Vector3) -> void:
	var towards := point - position
	if Vector2(towards.x, towards.z).length() > 0.001:
		_facing = atan2(towards.x, towards.z)

## Stand turned this way at once: quarter turns from south, anticlockwise.
func stand_facing(quarters: int) -> void:
	_facing = quarters * PI / 2.0
	rotation.y = _facing

## Put the entity on a tile (tile indices; the body is centred on the tile) without turning it.
func snap(tile: Vector2) -> void:
	position = TileSpace.to_world(tile)

const STEER_TURN_SPEED := 20.0
## A creature that goes faster than this, in metres a second, moves its legs to match.
const FAST := 3.8
var _pace := 0.0
## Further off than this from where it faces, someone is backing away and not stepping aside.
const BACKING := deg_to_rad(100.0)

## Turn the body of someone who steers and faces `heading` (radians clockwise from north): along the way they go, or with
## their back to it if they are backing away. `by` is how far they have come, east and north.
func _carry(heading: float, by: Vector2, delta: float) -> void:
	var speed := by.length() / maxf(delta, 0.001)
	if speed < 0.4:
		_character.pass_ground(0.0)
		if _look == null:
			_facing = PI - heading
		return
	_look = null
	var off := wrapf(atan2(by.x, by.y) - heading, -PI, PI)
	var backing := absf(off) > BACKING
	_facing = PI - heading - (wrapf(off + PI, -PI, PI) if backing else off)
	_character.pass_ground(-speed if backing else speed)

## Move to `tile` and turn smoothly towards the direction of travel, or as `heading` has it for someone who steers.
func place(tile: Vector2, delta: float, heading := NAN) -> void:
	# Looking up the ground's height is most of the work here, and most people stand where they stood last frame.
	if tile != _placed or TileSpace.floor_y != _placed_floor or TileSpace.below != _placed_below or TileSpace.revision != _placed_revision:
		_placed = tile
		_placed_floor = TileSpace.floor_y
		_placed_below = TileSpace.below
		_placed_revision = TileSpace.revision
		_placed_at = TileSpace.to_world(tile)
	var target := _placed_at
	var moving := Vector2(target.x - position.x, target.z - position.z).length() > 0.001
	if _life != null:
		_life.tick(delta, moving)
	if _tools != null:
		_tools.tick(moving)
	if not is_nan(heading):
		_carry(heading, Vector2(target.x - position.x, position.z - target.z), delta)
		_stood = _look != null
		if _look != null:
			_turn_to(_look)
	elif moving:
		# Evened out over a few frames: what is drawn hurries and lingers a little as messages come.
		_pace = lerpf(_pace, Vector2(target.x - position.x, target.z - position.z).length() / maxf(delta, 0.001), minf(1.0, 8.0 * delta))
		_character.pass_ground(_pace if _pace > FAST else 0.0)
		if _stood:
			_look = null  # setting off again
		_turn_to(target)
	elif _look != null:
		_stood = true
		_turn_to(_look)
	# Only when it differs: setting a transform, even to what it was, moves every mesh of the person in the renderer,
	# and most people are standing still.
	var turned := lerp_angle(rotation.y, _facing, minf(1.0, (TURN_SPEED if is_nan(heading) else STEER_TURN_SPEED) * delta))
	if not is_equal_approx(turned, rotation.y):
		rotation.y = turned
	if position != target:
		position = target

## Dress in these worn models and nothing else (see `character.gd`).
func wear(models: Array) -> void:
	_character.wear(models)

func worn_pieces() -> Array:
	return _character.worn_pieces()

func shows_part(part: String) -> bool:
	return _character.shows_part(part)

func hair_triangles() -> int:
	return _character.hair_triangles()

## Animate: 0 standing, 1 walking, 2 running.
func set_motion(motion: int) -> void:
	_character.play(motion)

func clip() -> String:
	return _character.clip()
