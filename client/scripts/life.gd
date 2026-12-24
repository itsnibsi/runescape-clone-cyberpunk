extends RefCounted
## What an NPC is visibly doing while it stands: the pose `client/life/people/poses.json` gives its tile (or its kind), what it
## holds, and the small breaks. Looks only. Walking, being talked to, fighting or being hit end the pose at once; it
## comes back on its own. See `docs/design/characters.md`.

const Shapes := preload("res://scripts/life_shapes.gd")
const TileSpace := preload("res://scripts/tile_space.gd")

const DATA := "res://life/people/poses.json"
## Standing this long before settling: the server's steps leave a moment between them.
const SETTLE := 0.35
## Left to the ordinary behaviour after being talked to or struck.
const ATTENTION := 7.0
const BREAK_EVERY := [6.0, 17.0]
## Head height of a pose above the floor in the build's metres, and above the seat where `seated`; 0 is standing.
const HEIGHTS := {"sit": 1.03, "sit_talk": 1.03, "sit_eat": 1.0, "sit_cards": 1.0, "sit_work": 0.98, "sit_ground": 1.08,
	"sleep": 0.38, "crouch": 1.4, "reap": 1.45, "sit_doze": 0.95}
## What a pose has in the hand unless its entry names something else (or "").
const PROPS := {"hammer": "hammer", "sweep": "broom", "stir": "ladle", "smoke": "cigarette", "sit_eat": "bowl",
	"sit_cards": "cards", "carry": "crate", "read": "paper", "eat": "bowl",
	"fish": "rod", "reap": "sickle", "push": "mower"}
const Tools := preload("res://scripts/life_tools.gd")

static var _table := {}
static var _read := false
static var _baked_on := -1  # the frame the last pose was baked in

var _view: Node3D
var _character: Node3D
var _key := ""
var _still := 0.0
var _away := 0.0  # seconds left of someone's attention
var _entry := {}
var _tile := Vector2i(1 << 30, 0)
var _break_in := 0.0
var _break_left := 0.0
var _prop: Node3D
var _prop_name := ""
var _rng := RandomNumberGenerator.new()

static func table() -> Dictionary:
	if not _read:
		_read = true
		if not FileAccess.file_exists(DATA):
			return _table
		var parsed: Variant = JSON.parse_string(FileAccess.get_file_as_string(DATA))
		if parsed is Dictionary:
			_table = parsed
		else:
			push_warning("%s does not read" % DATA)
	return _table

func setup(view: Node3D, character: Node3D, key: String) -> void:
	_view = view
	_character = character
	_key = key
	_rng.seed = hash(key) ^ (view.entity_id * 7919)
	_break_in = _rng.randf_range(1.0, BREAK_EVERY[1])

## Something has its attention: stand as anyone would until it passes.
func attend() -> void:
	_away = ATTENTION
	_drop()

## Call every frame from the entity, `moving` while its walk is being drawn.
func tick(delta: float, moving: bool) -> void:
	if moving:
		_still = 0.0
		_away = 0.0
		_drop()
		_haul()
		return
	# Out of the picture and already settled: nothing it could do would be seen.
	if _character.pace == 0 and _character.posed():
		return
	_still += delta
	_away = maxf(0.0, _away - delta)
	if _still < SETTLE or _away > 0.0:
		return
	if not _character.posed():
		_take()
		return
	if _break_left > 0.0:
		_break_left -= delta
		if _break_left <= 0.0:
			_character.resume()
	else:
		_break_in -= delta
		if _break_in <= 0.0:
			_break_in = _rng.randf_range(BREAK_EVERY[0], BREAK_EVERY[1])
			var gaps := Shapes.BREAKS.filter(func(gap: String) -> bool: return _character.has_break(gap))
			if not gaps.is_empty():
				_break_left = Shapes.BREAK_SECONDS - 0.35
				_character.take_break(gaps[_rng.randi() % gaps.size()])
	if _prop != null and _character.pace != 0:
		_hold()

## A load that goes along on a walk (`"keys": {"npc.x": {"haul": "sack"}}`).
func _haul() -> void:
	var kind: Variant = table().get("keys", {}).get(_key)
	if kind is Dictionary and kind.has("haul"):
		_arm(kind["haul"])
		if _prop != null:
			Tools.walk(_character.get("_player"), _character.skeleton(), _character.build(), _prop_name)
			_hold()

func _entry_for(tile: Vector2i) -> Dictionary:
	var data := table()
	var here: Variant = data.get("tiles", {}).get("%d,%d" % [tile.x, tile.y])
	if here is Dictionary and here.get("who", _key) == _key:
		return here
	var kind: Variant = data.get("keys", {}).get(_key)
	return kind if kind is Dictionary else {}

func _take() -> void:
	var tile := TileSpace.to_tile(_view.position)
	if tile != _tile:
		_tile = tile
		_entry = _entry_for(tile)
	if _entry.is_empty():
		return
	var pose: String = _entry.get("pose", "stand")
	var scale: float = _character.size_factor()
	var seat: float = float(_entry.get("seat", 0.0)) / scale
	if not Shapes.baked(_character.build(), pose, seat):
		if _baked_on == Engine.get_process_frames():
			return
		_baked_on = Engine.get_process_frames()
	var tall: float = HEIGHTS.get(pose, 1.86) + (seat if pose.begins_with("sit") and pose != "sit_ground" or pose == "sleep" else 0.0)
	var spot := Vector2(tile)
	var at: Array = _entry.get("at", [])
	if at.size() == 2:
		spot = Vector2(at[0], at[1])
	var shift := TileSpace.to_world(spot) - TileSpace.to_world(Vector2(tile))
	var towards: Variant = _entry.get("face")
	var turned: float = _view.facing()
	if towards is float or towards is int:
		turned = float(towards) * PI / 2.0
	elif towards is Array:
		var to := TileSpace.to_world(Vector2(towards[0], towards[1])) - TileSpace.to_world(spot)
		turned = atan2(to.x, to.z)
	if not _character.pose(pose, seat, shift.rotated(Vector3.UP, -turned), tall * scale, _rng.randf_range(0.88, 1.14), _rng.randf()):
		return
	_view.settle(turned, shift)
	_arm(_entry.get("prop", PROPS.get(pose, "")))

func _drop() -> void:
	if _character == null or not _character.posed():
		return
	_break_left = 0.0
	_character.unpose()
	_view.settle(null, Vector3.ZERO)
	_arm("")

# ---- what is held ----

func _arm(name: String) -> void:
	if name == _prop_name:
		return
	_prop_name = name
	if _prop != null:
		_prop.queue_free()
		_prop = null
	if name.is_empty() or _character.skeleton() == null:
		return
	_prop = _make(name)
	_prop.visible = false  # until it has been put in the hand
	_character.skeleton().add_child(_prop)

## Keep the thing in the hand that has it, turned for what it is used for.
func _hold() -> void:
	var skeleton: Skeleton3D = _character.skeleton()
	var right := skeleton.get_bone_global_pose(skeleton.find_bone("Wrist.R"))
	var left := skeleton.get_bone_global_pose(skeleton.find_bone("Wrist.L"))
	var hand := right.origin + right.basis.y.normalized() * 0.07
	var other := left.origin + left.basis.y.normalized() * 0.07
	var along := Vector3.UP
	if _prop_name in Tools.NAMES:
		Tools.hold(_prop, _prop_name, hand, other)
		return
	match _prop_name:
		"broom":
			# From just above the upper hand, through the lower one, to the floor.
			var down := (hand - other).normalized()
			var floor_at := hand + down * (maxf(hand.y - 0.06, 0.1) / maxf(-down.y, 0.3))
			var top := other - down * 0.12
			along = top - floor_at
			_prop.position = floor_at
			_prop.scale.y = along.length()
		"hammer":
			var arm := right.basis.y.normalized()
			along = arm.cross(Vector3.LEFT).normalized()
			_prop.position = hand
		"ladle":
			along = Vector3(0.0, 1.0, -0.35)
			_prop.position = hand
		"bowl", "cards":
			along = Vector3.UP if _prop_name == "bowl" else Vector3(0.0, 0.6, -0.8)
			_prop.position = other + Vector3(0.0, 0.03, 0.03)
		"bucket":  # hanging from the right hand
			_prop.position = hand + Vector3(0.0, -0.2, 0.0)
		"crate":
			_prop.position = (hand + other) * 0.5 + Vector3(0.0, -0.04, 0.07)
		"paper":
			along = Vector3(0.0, 0.75, -0.65)
			_prop.position = (hand + other) * 0.5 + Vector3(0.0, 0.03, 0.02)
		"bag":  # under whoever sits on it: from the ground to just below the hips
			var hips := (skeleton.get_bone_global_pose(skeleton.find_bone("UpperLeg.L")).origin
					+ skeleton.get_bone_global_pose(skeleton.find_bone("UpperLeg.R")).origin) * 0.5
			_prop.position = Vector3(hips.x, 0.0, hips.z - 0.05)
			_prop.scale.y = maxf(hips.y - 0.07, 0.1)
		_:
			along = Vector3(0.0, 1.0, 0.0)
			_prop.position = hand + Vector3(0.0, 0.01, 0.05)
	_prop.quaternion = Quaternion(Vector3.UP, along.normalized())
	_prop.visible = true

static var _paints := {}

static func _paint(color: Color, glow := false) -> StandardMaterial3D:
	var key := color.to_html() + str(glow)
	if not _paints.has(key):
		var paint := StandardMaterial3D.new()
		paint.albedo_color = color
		paint.roughness = 0.85
		if glow:
			paint.emission_enabled = true
			paint.emission = color
			paint.emission_energy_multiplier = 2.0
		_paints[key] = paint
	return _paints[key]

static func _part(into: Node3D, mesh: Mesh, at: Vector3, color: Color, glow := false) -> void:
	var part := MeshInstance3D.new()
	part.mesh = mesh
	part.material_override = _paint(color, glow)
	part.position = at
	part.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	part.visibility_range_end = 45.0
	into.add_child(part)

static func _box(x: float, y: float, z: float) -> BoxMesh:
	var mesh := BoxMesh.new()
	mesh.size = Vector3(x, y, z)
	return mesh

static func _rod(radius: float, length: float, top := -1.0) -> CylinderMesh:
	var mesh := CylinderMesh.new()
	mesh.bottom_radius = radius
	mesh.top_radius = radius if top < 0.0 else top
	mesh.height = length
	mesh.radial_segments = 6
	mesh.rings = 1
	return mesh

static func _make(name: String) -> Node3D:
	var thing := Node3D.new()
	var wood := Color(0.36, 0.25, 0.15)
	var steel := Color(0.34, 0.35, 0.37)
	match name:
		"broom":  # one metre of it, scaled to reach from hand to floor
			_part(thing, _rod(0.016, 1.0), Vector3(0.0, 0.5, 0.0), wood)
			_part(thing, _box(0.3, 0.09, 0.09), Vector3(0.0, 0.04, 0.0), Color(0.55, 0.43, 0.2))
		"hammer":
			_part(thing, _rod(0.018, 0.3), Vector3(0.0, 0.1, 0.0), wood)
			_part(thing, _box(0.07, 0.07, 0.16), Vector3(0.0, 0.26, 0.0), steel)
		"ladle":
			_part(thing, _rod(0.012, 0.34), Vector3(0.0, -0.1, 0.0), steel)
			_part(thing, _rod(0.035, 0.045, 0.05), Vector3(0.0, -0.28, 0.0), steel)
		"bowl":
			_part(thing, _rod(0.045, 0.07, 0.085), Vector3(0.0, 0.02, 0.0), Color(0.75, 0.73, 0.66))
			_part(thing, _rod(0.072, 0.012), Vector3(0.0, 0.052, 0.0), Color(0.62, 0.4, 0.16))
		"cup":
			_part(thing, _rod(0.033, 0.09, 0.042), Vector3(0.0, 0.01, 0.0), Color(0.55, 0.5, 0.44))
		"cards":
			_part(thing, _box(0.13, 0.085, 0.006), Vector3(0.0, 0.05, 0.0), Color(0.82, 0.8, 0.72))
		"bucket":
			_part(thing, _rod(0.09, 0.2, 0.12), Vector3.ZERO, Color(0.42, 0.45, 0.47))
			_part(thing, _rod(0.108, 0.008), Vector3(0.0, 0.085, 0.0), Color(0.2, 0.42, 0.5))
		"paper":
			_part(thing, _box(0.2, 0.26, 0.006), Vector3(0.0, 0.05, 0.0), Color(0.86, 0.84, 0.76))
		"bag":  # one metre of holdall, squashed to the height it is sat at
			_part(thing, _box(0.46, 1.0, 0.32), Vector3(0.0, 0.5, 0.0), Color(0.2, 0.23, 0.2))
			_part(thing, _box(0.48, 0.14, 0.34), Vector3(0.0, 0.62, 0.0), Color(0.36, 0.3, 0.2))
		"crate":
			_part(thing, _box(0.36, 0.22, 0.26), Vector3.ZERO, wood)
			_part(thing, _box(0.38, 0.03, 0.28), Vector3(0.0, 0.09, 0.0), Color(0.48, 0.36, 0.22))
		"cigarette":
			_part(thing, _rod(0.008, 0.085), Vector3(0.0, 0.03, 0.0), Color(0.85, 0.83, 0.78))
			_part(thing, _box(0.018, 0.018, 0.018), Vector3(0.0, 0.08, 0.0), Color(1.0, 0.45, 0.1), true)
		"tool":
			_part(thing, _rod(0.016, 0.2), Vector3(0.0, 0.05, 0.0), steel)
			_part(thing, _box(0.09, 0.05, 0.03), Vector3(0.0, 0.16, 0.0), steel)
		_ when name in Tools.NAMES:
			Tools.make(thing, name, _part)
		_:
			push_warning("nothing to hold called %s" % name)
	return thing
