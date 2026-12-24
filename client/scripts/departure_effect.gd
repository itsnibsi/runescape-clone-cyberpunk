extends Node
## The departure: while the server's notice of a jump runs out, the player's model dissolves (it fades, with a front of
## scan lines climbing it) and the distance haze closes in; on arrival the same runs backwards, shorter. It only draws:
## when the jump happens is the server's word. With reduced motion there are no scan lines and the haze stays.

const Atmosphere := preload("res://scripts/atmosphere.gd")
const Accessibility := preload("res://scripts/ui/accessibility.gd")
const SHADER := preload("res://scripts/departure.gdshader")
## How near the haze comes at the most, as a share of how far it normally begins and ends.
const HAZE_BEGIN_TO := 0.4
const HAZE_END_TO := 0.4
const ARRIVE_SECONDS := 0.5

enum Mode { IDLE, LEAVING, ARRIVING }

var _mode := Mode.IDLE
var _time := 0.0
var _length := 1.0
var _parts: Array[GeometryInstance3D] = []
var _overlay: ShaderMaterial
var _had := []  # what each part was drawn with over it before
var _env: Environment
var _begin := 0.0
var _end := 0.0

## Begin dissolving `view` over `seconds`, the haze of `env` closing in with it.
func start(view: Node3D, env: Environment, seconds: float) -> void:
	_finish_now()
	if view == null:
		return
	_env = env
	_know_the_air()
	_gather(view)
	_mode = Mode.LEAVING
	_time = 0.0
	_length = maxf(seconds, 0.1)

## The jump has been made: come back out of it. `view` is the same body, now somewhere else.
func arrive(view: Node3D) -> void:
	if _mode == Mode.IDLE or view == null:
		_finish_now()
		return
	_gather(view)
	_mode = Mode.ARRIVING
	_time = 0.0
	_length = ARRIVE_SECONDS

## The jump was called off: everything back at once.
func cancel() -> void:
	_finish_now()

func active() -> bool:
	return _mode != Mode.IDLE

## How far gone the model is, 0 whole to 1 gone; for tests.
func gone() -> float:
	return _share() if _mode != Mode.IDLE else 0.0

func _process(delta: float) -> void:
	if _mode == Mode.IDLE:
		return
	_time += delta
	if _mode == Mode.ARRIVING and _time >= _length:
		_finish_now()
		return
	_apply(_share())

## 0 to 1: how far into being gone. A leave holds at 1 until the move; an arrival runs from 1 to 0.
func _share() -> float:
	var along := clampf(_time / _length, 0.0, 1.0)
	along = along * along * (3.0 - 2.0 * along)
	return along if _mode == Mode.LEAVING else 1.0 - along

func _apply(share: float) -> void:
	for part in _parts:
		if is_instance_valid(part):
			part.transparency = share
	if _overlay != null:
		_overlay.set_shader_parameter("progress", share)
	if _env != null and not Accessibility.reduced_motion:
		_know_the_air()  # the jump may have landed somewhere with other air
		_env.fog_depth_begin = lerpf(_begin, _begin * HAZE_BEGIN_TO, share)
		_env.fog_depth_end = lerpf(_end, _end * HAZE_END_TO, share)

func _know_the_air() -> void:
	var clear: Vector2 = _env.get_meta(Atmosphere.CLEAR, Vector2(_env.fog_depth_begin, _env.fog_depth_end))
	_begin = clear.x
	_end = clear.y

func _gather(view: Node3D) -> void:
	_restore()  # a second jump may start before the first has let go
	for part: GeometryInstance3D in view.find_children("*", "GeometryInstance3D", true, false):
		if not (part is Label3D or part is CPUParticles3D):
			_parts.append(part)
			_had.append(part.material_overlay)
	if _overlay == null:
		_overlay = ShaderMaterial.new()
		_overlay.shader = SHADER
	_overlay.set_shader_parameter("scan", 0.0 if Accessibility.reduced_motion else 1.0)
	for part in _parts:
		part.material_overlay = _overlay

func _restore() -> void:
	for i in _parts.size():
		if is_instance_valid(_parts[i]):
			_parts[i].transparency = 0.0
			_parts[i].material_overlay = _had[i]
	_parts.clear()
	_had.clear()

func _finish_now() -> void:
	_restore()
	if _env != null:
		_know_the_air()
		_env.fog_depth_begin = _begin
		_env.fog_depth_end = _end
	_env = null
	_mode = Mode.IDLE
