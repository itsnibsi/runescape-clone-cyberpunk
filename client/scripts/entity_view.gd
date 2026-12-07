extends Node3D
## A person-shaped placeholder for any entity: a capsule body with a billboard name tag. The player is rust orange,
## everyone else moss green (CLAUDE.md palette); real character models come with the art pipeline.

const TileSpace := preload("res://scripts/tile_space.gd")
const SELF_COLOR := Color(0.78, 0.42, 0.16)
const OTHER_COLOR := Color(0.42, 0.55, 0.30)
const TURN_SPEED := 12.0
const HEIGHT := 1.7

var entity_id := 0

func setup(id: int, mine: bool, display_name: String = "") -> void:
	entity_id = id
	var body := MeshInstance3D.new()
	var capsule := CapsuleMesh.new()
	capsule.radius = 0.3
	capsule.height = HEIGHT
	body.mesh = capsule
	body.position.y = HEIGHT / 2.0
	var material := StandardMaterial3D.new()
	material.albedo_color = SELF_COLOR if mine else OTHER_COLOR
	material.roughness = 0.8
	body.material_override = material
	add_child(body)
	# A small "nose" so facing is readable on a symmetric capsule.
	var nose := MeshInstance3D.new()
	var nose_mesh := BoxMesh.new()
	nose_mesh.size = Vector3(0.12, 0.12, 0.2)
	nose.mesh = nose_mesh
	nose.position = Vector3(0.0, HEIGHT * 0.78, 0.3)
	nose.material_override = material
	add_child(nose)
	var tag := Label3D.new()
	tag.text = "You" if mine else (display_name if not display_name.is_empty() else "Player %d" % id)
	tag.billboard = BaseMaterial3D.BILLBOARD_ENABLED
	tag.no_depth_test = true
	tag.fixed_size = true
	tag.pixel_size = 0.0009
	tag.outline_size = 8
	tag.position.y = HEIGHT + 0.35
	add_child(tag)

## Put the entity on a tile (tile indices; the body is centred on the tile) without turning it.
func snap(tile: Vector2) -> void:
	position = TileSpace.to_world(tile)

## Move to `tile` and turn smoothly towards the direction of travel.
func place(tile: Vector2, delta: float) -> void:
	var target := TileSpace.to_world(tile)
	var step := target - position
	step.y = 0.0
	if step.length() > 0.001:
		rotation.y = lerp_angle(rotation.y, atan2(step.x, step.z), minf(1.0, TURN_SPEED * delta))
	position = target
