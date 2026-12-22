extends Node3D
## The editor's free camera: it looks at a point on the ground (`focus`) from `distance`, turned by `yaw` and tilted by
## `pitch`; `top` looks straight down without perspective, for tracing and measuring.

const TileSpace := preload("res://scripts/tile_space.gd")

const MIN_DISTANCE := 4.0
const MAX_DISTANCE := 220.0
const PITCH := deg_to_rad(52.0)
const MIN_PITCH := deg_to_rad(12.0)
const MAX_PITCH := deg_to_rad(89.0)
const TURN_STEP := PI / 4.0
## Tiles a second per tile of distance, so panning feels the same at any zoom.
const PAN_SPEED := 0.9
const ORBIT := 0.006

var camera := Camera3D.new()
var focus := Vector3.ZERO
var yaw := 0.0
var pitch := PITCH
var distance := 22.0
var top := false
var level := 0
var _yaw_goal := 0.0
## Set while a text field has the keys.
var keys_blocked := false

func _ready() -> void:
	camera.fov = 45.0
	camera.near = 0.3
	camera.far = 1500.0
	add_child(camera)
	apply()

func look(at: Vector2, to_level: int) -> void:
	level = to_level
	focus = Vector3(at.x, _height(at), -at.y)
	apply()

## Where the camera looks, in tiles east and north.
func focus_tile() -> Vector2:
	return Vector2(focus.x, -focus.z)

func _height(at: Vector2) -> float:
	return TileSpace.plane_y(level) + (0.0 if level < 0 else TileSpace.ground(at))

func turn(steps: int) -> void:
	_yaw_goal = snappedf(_yaw_goal + steps * TURN_STEP, TURN_STEP)

func toggle_top() -> void:
	top = not top
	if top:
		# North up, as a plan is drawn.
		_yaw_goal = snappedf(yaw, PI / 2.0)
	apply()

func orbit(by: Vector2) -> void:
	yaw -= by.x * ORBIT
	_yaw_goal = yaw
	if not top:
		pitch = clampf(pitch + by.y * ORBIT, MIN_PITCH, MAX_PITCH)
	apply()

## Drag the ground along with the pointer.
func drag(by: Vector2) -> void:
	var metres := (camera.size if top else 2.0 * distance * tan(deg_to_rad(camera.fov / 2.0))) / get_viewport().get_visible_rect().size.y
	var down := 1.0 if top else maxf(sin(pitch), 0.25)
	_pan(Vector2(-by.x, by.y / down) * metres)

## `by` in metres right and forward, as seen.
func _pan(by: Vector2) -> void:
	var right := Vector3(cos(yaw), 0.0, -sin(yaw))
	var forward := Vector3(-sin(yaw), 0.0, -cos(yaw))
	focus += right * by.x + forward * by.y
	focus.y = _height(focus_tile())
	apply()

## Zoom by `factor`, keeping the ground point `toward` where it is on the screen.
func zoom(factor: float, toward: Variant) -> void:
	var before := distance
	distance = clampf(distance * factor, MIN_DISTANCE, MAX_DISTANCE)
	if toward != null:
		var share := 1.0 - distance / before
		focus = focus.lerp(toward as Vector3, share)
		focus.y = _height(focus_tile())
	apply()

## Look at all of `tiles`.
func frame(tiles: Rect2i) -> void:
	var middle := Vector2(tiles.position) + Vector2(tiles.size) / 2.0
	distance = clampf(maxf(tiles.size.x, tiles.size.y) * 1.8 + 8.0, MIN_DISTANCE, MAX_DISTANCE)
	look(middle, level)

func _process(delta: float) -> void:
	if absf(_yaw_goal - yaw) > 0.001:
		yaw = lerp_angle(yaw, _yaw_goal, 1.0 - exp(-14.0 * delta))
		apply()
	if not visible or keys_blocked or Input.is_key_pressed(KEY_CTRL) or Input.is_key_pressed(KEY_META):
		return
	var held := func(key: Key) -> float: return float(Input.is_physical_key_pressed(key))
	var move := Vector2(held.call(KEY_D) - held.call(KEY_A), held.call(KEY_W) - held.call(KEY_S))
	if move != Vector2.ZERO:
		var fast := 2.5 if Input.is_key_pressed(KEY_SHIFT) else 1.0
		_pan(move.normalized() * maxf(distance, 10.0) * PAN_SPEED * fast * delta)

func apply() -> void:
	if not is_inside_tree():
		return
	position = focus
	var tilt := PI / 2.0 if top else pitch
	rotation = Vector3(-tilt, yaw, 0.0)
	camera.projection = Camera3D.PROJECTION_ORTHOGONAL if top else Camera3D.PROJECTION_PERSPECTIVE
	camera.size = distance * 1.1
	camera.position = Vector3(0.0, 0.0, 300.0 if top else distance)

## Where the pointer's ray meets the ground of the level, or null.
func ground_hit(screen: Vector2) -> Variant:
	var from := camera.project_ray_origin(screen)
	var along := camera.project_ray_normal(screen)
	var base := TileSpace.plane_y(level)
	var flat: Variant = Plane(Vector3.UP, base).intersects_ray(from, along)
	if level < 0 or not TileSpace.hilly:
		return flat
	# March until under the ground, then close in.
	var above := func(at: Vector3) -> float: return at.y - base - TileSpace.ground(Vector2(at.x, -at.z))
	var near := 0.0
	var far := 0.0
	while above.call(from + along * far) > 0.0:
		near = far
		far += 0.5
		if far > 700.0:
			return flat
	for i in 10:
		var middle := (near + far) / 2.0
		if above.call(from + along * middle) > 0.0:
			near = middle
		else:
			far = middle
	return from + along * far

func state() -> Dictionary:
	return {"focus": focus, "yaw": _yaw_goal, "pitch": pitch, "distance": distance, "top": top}
