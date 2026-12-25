extends Node
## What the interact key does: the best thing within a few steps in front of us, named beside it with the key. The key
## does what a left click on it would. `Tab` picks out whom to fight: the nearest to straight ahead, or, seen from
## overhead, to the pointer.

const Interaction := preload("res://scripts/interaction.gd")
const HoverTip := preload("res://scripts/ui/hover_tip.gd")
const Keybinds := preload("res://scripts/ui/keybinds.gd")
const UiTheme := preload("res://scripts/ui/ui_theme.gd")

## Metres to the nearest side of a thing.
const REACH := 2.6
## Closer than this it need not be in front.
const TOUCHING := 0.9
const WIDEST := deg_to_rad(80.0)
## What turning to it is worth, in metres a radian, so that what we look at wins over what is merely nearer.
const TURN_COST := 1.1
## Whoever can be fought waits behind what can be used.
const FOE_COST := 1.5
const LOOK_EVERY := 0.1
## `Tab` looks this far, and this wide.
const SIGHT := 22.0
const SIGHT_WIDE := deg_to_rad(75.0)
## Overhead, a click this near someone is meant for them: a share of the screen's height.
var pointed := 0.07

var world: Node3D
## How far off someone may be for an attack to take them unasked.
const CLOSE := 8.0

var best := {}
var _wait := 0.0
var _tip := HoverTip.new()
var _passed := []  # whom `Tab` has been to in this round

func _init(of: Node3D, layer: CanvasLayer) -> void:
	world = of
	name = "NearAction"
	layer.add_child(_tip)

func update(delta: float) -> void:
	_wait -= delta
	if _wait <= 0.0:
		_wait = LOOK_EVERY
		best = _look()
	if best.is_empty() or not _shown():
		_tip.show_words([], Vector2.ZERO)
		return
	var at: Vector3 = best.bounds.get_center()
	at.y = best.bounds.end.y
	var camera: Camera3D = world.rig.camera
	if camera.is_position_behind(at):
		_tip.show_words([], Vector2.ZERO)
		return
	var key: int = Keybinds.current.keys("interact")[0]
	_tip.show_words([[Keybinds.key_name(key), UiTheme.AMBER]] + Interaction.parts(_entry()), camera.unproject_position(at))

func shown() -> Array:
	return _tip.words()

func _shown() -> bool:
	return Keybinds.current.keys("interact")[0] != 0 and not world.settings.visible and not world.dialogue.visible \
			and not world.menu.visible and world._panel() == null and world.steering.allowed()

func _entry() -> Dictionary:
	return {"kind": "option", "target": best, "option": 0}

## Do it. Whether there was anything to do.
func act() -> bool:
	best = _look()
	if best.is_empty() or not world.steering.allowed():
		return false
	world.steering.autorun = false
	return world.perform(_entry())

func _look() -> Dictionary:
	var own: int = world.conn.own_id()
	if not world.views.has(own):
		return {}
	var here: Vector3 = world.views[own].position
	var found := {}
	var cost := INF
	for target: Dictionary in world.things_near(here, REACH):
		if target.options.is_empty():
			continue
		var away := _away(here, target.bounds)
		var off := _off(here, target.bounds)
		if away > REACH or (off > WIDEST and away > TOUCHING):
			continue
		var asks := away + off * TURN_COST + (FOE_COST if target.options[0] == "Attack" else 0.0)
		if asks < cost:
			cost = asks
			found = target
	return found

## Pick out the next one that can be fought, the nearest to straight ahead first. Its id, or -1.
func next_foe() -> int:
	var foes := _foes(SIGHT)
	if foes.is_empty():
		_passed.clear()
		return -1
	var fresh := foes.filter(func(f: Array) -> bool: return not _passed.has(f[1]))
	if fresh.is_empty():
		_passed.clear()
		fresh = foes
	_passed.append(fresh[0][1])
	return fresh[0][1]

## Whom an attack with nobody picked out is for: the nearest to straight ahead within a short run. An id, or -1.
func nearest_foe() -> int:
	var foes := _foes(CLOSE)
	return -1 if foes.is_empty() else foes[0][1]

## Who can be fought nearest to `at` on the screen, if a click there is meant for them. An id, or -1.
func foe_by(at: Vector2) -> int:
	var foes := _by_pointer(SIGHT, at)
	return foes[0][1] if not foes.is_empty() and foes[0][0] <= pointed * get_viewport().get_visible_rect().size.y else -1

## Who can be fought within `reach`, as [pixels from `at`, id], the nearest first.
func _by_pointer(reach: float, at: Vector2) -> Array:
	var own: int = world.conn.own_id()
	if not world.views.has(own):
		return []
	var foes := []
	for id: int in world.npcs:
		if not world.npcs[id].options.has("Attack") or not world.views.has(id):
			continue
		var box: AABB = world.views[id].bounds()
		if _away(world.views[own].position, box) <= reach and not world.rig.camera.is_position_behind(box.get_center()):
			foes.append([world.rig.camera.unproject_position(box.get_center()).distance_to(at), id])
	foes.sort()
	return foes

## Who can be fought within `reach` and before us, as [how far out of the way, id], the likeliest first.
func _foes(reach: float) -> Array:
	if world.rig.controls != world.rig.BEHIND:
		return _by_pointer(reach, world.pointer())
	var own: int = world.conn.own_id()
	if not world.views.has(own):
		return []
	var here: Vector3 = world.views[own].position
	var foes := []
	for id: int in world.npcs:
		if not world.npcs[id].options.has("Attack") or not world.views.has(id):
			continue
		var box: AABB = world.views[id].bounds()
		var away := _away(here, box)
		var off := absf(wrapf(_way(here, box) + world.rig.yaw, -PI, PI))
		if away <= reach and off <= SIGHT_WIDE:
			foes.append([away * (1.0 + off), id])
	foes.sort()
	return foes

static func _away(here: Vector3, box: AABB) -> float:
	var near := here.clamp(box.position, box.end)
	return Vector2(near.x - here.x, near.z - here.z).length()

static func _way(here: Vector3, box: AABB) -> float:
	var to := box.get_center() - here
	return atan2(to.x, -to.z)

func _off(here: Vector3, box: AABB) -> float:
	var facing: float = PI - world.views[world.conn.own_id()].rotation.y
	return absf(wrapf(_way(here, box) - facing, -PI, PI))
