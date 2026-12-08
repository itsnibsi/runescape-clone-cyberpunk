extends Node3D
## Any person in the world: an animated character with a billboard name tag. The player's jacket is rust orange and
## other players' moss green (palette in docs/world/world.md); NPCs wear what their model wears.

const TileSpace := preload("res://scripts/tile_space.gd")
const Character := preload("res://scripts/character.gd")
const OverheadLabel := preload("res://scripts/overhead_label.gd")
const PLAYER_MODEL := "characters/traveller.tscn"
const SELF_COLOR := Color(0.66, 0.32, 0.12)
const OTHER_COLOR := Color(0.36, 0.45, 0.22)
const TURN_SPEED := 12.0
## Names and speech over heads.
const FONT_SIZE := 22
const SPEECH_WIDTH := 640.0
const SPEECH_SECONDS := 4.0
const SPEECH_SECONDS_MOST := 12.0
const SPEECH_COLOR := Color(1.0, 0.84, 0.45)
## The click box of something lying on the water, and how high its name floats.
const LOW := 0.35

var entity_id := 0

var _facing := 0.0
var _character: Node3D
var _speech: Label3D
var _speech_left := 0.0

## `model` is an NPC's model under `client/models/`; empty for a player.
func setup(id: int, mine: bool, display_name: String = "", model := "") -> void:
	entity_id = id
	_character = Character.new()
	add_child(_character)
	var coat: Variant = (SELF_COLOR if mine else OTHER_COLOR) if model.is_empty() else null
	if not _character.setup(PLAYER_MODEL if model.is_empty() else model, coat):
		push_warning("no usable character model for entity %d" % id)
	elif model.is_empty():
		_character.wear([])  # a player starts with nothing on, not even the build's own pack
	var tag := OverheadLabel.new()
	tag.text = "You" if mine else (display_name if not display_name.is_empty() else "Player %d" % id)
	tag.font_size = FONT_SIZE
	tag.position.y = 0.7 if _character.still else Character.HEIGHT + 0.3
	add_child(tag)
	# Over the name tag, in screen space, so it stays readable at any zoom.
	_speech = tag.duplicate()
	_speech.text = ""
	_speech.modulate = SPEECH_COLOR
	_speech.offset = Vector2(0.0, 24.0)
	_speech.width = SPEECH_WIDTH
	_speech.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_speech.vertical_alignment = VERTICAL_ALIGNMENT_BOTTOM
	_speech.visible = false
	add_child(_speech)

## Float a line over the head for a few seconds, longer ones for longer; a newer line replaces it.
func say(text: String) -> void:
	_speech.text = text
	_speech.visible = true
	_speech_left = clampf(SPEECH_SECONDS + (text.length() - 60) * 0.05, SPEECH_SECONDS, SPEECH_SECONDS_MOST)

## What is floating over the head, or "" for nothing.
func speech() -> String:
	return _speech.text if _speech.visible else ""

func _process(delta: float) -> void:
	if _speech_left > 0.0:
		_speech_left -= delta
		if _speech_left <= 0.0:
			_speech.visible = false

## The box a click has to hit.
func bounds() -> AABB:
	if _character.still:
		return AABB(position - Vector3(0.45, 0.0, 0.45), Vector3(0.9, LOW, 0.9))
	return AABB(position - Vector3(0.35, 0.0, 0.35), Vector3(0.7, Character.HEIGHT, 0.7))

## Work at the thing on this tile (tile indices), or stop with null.
func set_working(at: Variant) -> void:
	_character.working = at != null
	if at != null:
		face(TileSpace.to_world(at))

func working() -> bool:
	return _character.working

## Turn (over the next frames) towards a world position.
func face(point: Vector3) -> void:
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

## Move to `tile` and turn smoothly towards the direction of travel.
func place(tile: Vector2, delta: float) -> void:
	var target := TileSpace.to_world(tile)
	if Vector2(target.x - position.x, target.z - position.z).length() > 0.001:
		face(target)
	rotation.y = lerp_angle(rotation.y, _facing, minf(1.0, TURN_SPEED * delta))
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
