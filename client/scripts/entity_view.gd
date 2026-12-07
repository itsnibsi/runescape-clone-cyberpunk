extends Node3D
## Any person in the world: the simple figure with a billboard name tag. The player's coat is rust orange, other
## players' moss green and NPCs' a faded work yellow (CLAUDE.md palette).

const TileSpace := preload("res://scripts/tile_space.gd")
const Figure := preload("res://scripts/figure.gd")
const SELF_COLOR := Color(0.78, 0.42, 0.16)
const OTHER_COLOR := Color(0.42, 0.55, 0.30)
const NPC_COLOR := Color(0.70, 0.56, 0.20)
const TURN_SPEED := 12.0

var entity_id := 0

var _facing := 0.0

func setup(id: int, mine: bool, display_name: String = "", npc := false) -> void:
	entity_id = id
	add_child(Figure.build(SELF_COLOR if mine else (NPC_COLOR if npc else OTHER_COLOR)))
	var tag := Label3D.new()
	tag.text = "You" if mine else (display_name if not display_name.is_empty() else "Player %d" % id)
	tag.billboard = BaseMaterial3D.BILLBOARD_ENABLED
	tag.no_depth_test = true
	tag.fixed_size = true
	tag.pixel_size = 0.0009
	tag.outline_size = 8
	tag.position.y = Figure.HEIGHT + 0.35
	add_child(tag)

## The box a click has to hit.
func bounds() -> AABB:
	return AABB(position - Vector3(0.35, 0.0, 0.35), Vector3(0.7, Figure.HEIGHT, 0.7))

## Turn (over the next frames) towards a world position.
func face(point: Vector3) -> void:
	var towards := point - position
	if Vector2(towards.x, towards.z).length() > 0.001:
		_facing = atan2(towards.x, towards.z)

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
