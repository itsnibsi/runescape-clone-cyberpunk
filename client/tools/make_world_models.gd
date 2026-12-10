extends SceneTree
## Builds the world pieces in `res://models/world/` (ladders, stairs, buildings, fences...) from solid shapes:
## `godot --headless --path client -s res://tools/make_world_models.gd`, then commit them.
##
## Each model is merged into one mesh with one surface per material, and the materials are shared files in
## `res://models/world/materials/`, so a model costs a draw call per material it uses, not one per part.
## A model's origin is the middle of its anchor tile; a bigger footprint runs east (+x) and north (-z).
## Parts named in `ROOF_PARTS` go into a separate `Roof` node, which the game hides when the player is inside.

const DIR := "res://models/world/"
const MATERIALS := "res://models/world/materials/"
const TEXTURES := "res://assets/third_party/ambientcg/"
const STOREY := 3.0

## name: [colour, texture folder or "", roughness, emission energy (0 for none), triplanar scale]
const PALETTE := {
	"concrete": [Color(0.56, 0.55, 0.52), "Concrete034", 0.9, 0.0, 0.5],
	"concrete_dark": [Color(0.34, 0.33, 0.31), "Concrete034", 0.9, 0.0, 0.5],
	"brick": [Color(0.50, 0.30, 0.22), "Concrete034", 0.9, 0.0, 0.9],
	"plaster": [Color(0.62, 0.58, 0.50), "Concrete034", 0.9, 0.0, 0.35],
	"plaster_green": [Color(0.42, 0.48, 0.40), "Concrete034", 0.9, 0.0, 0.35],
	"plaster_blue": [Color(0.40, 0.45, 0.52), "Concrete034", 0.9, 0.0, 0.35],
	"steel": [Color(0.40, 0.39, 0.36), "", 0.7, 0.0, 1.0],
	"iron": [Color(0.17, 0.15, 0.13), "", 0.8, 0.0, 1.0],
	"rust": [Color(0.55, 0.30, 0.18), "CorrugatedSteel005", 0.85, 0.0, 1.4],
	"tin": [Color(0.60, 0.55, 0.48), "CorrugatedSteel005", 0.8, 0.0, 1.2],
	"tin_red": [Color(0.48, 0.20, 0.15), "CorrugatedSteel005", 0.8, 0.0, 1.2],
	"wood": [Color(0.42, 0.30, 0.19), "", 0.85, 0.0, 1.0],
	"wood_dark": [Color(0.24, 0.17, 0.11), "", 0.85, 0.0, 1.0],
	"tar": [Color(0.13, 0.12, 0.12), "", 0.95, 0.0, 1.0],
	"shingle": [Color(0.30, 0.22, 0.20), "CorrugatedSteel005", 0.9, 0.0, 2.5],
	"void": [Color(0.02, 0.02, 0.02), "", 1.0, 0.0, 1.0],
	"window_lit": [Color(1.0, 0.70, 0.36), "", 0.6, 1.3, 1.0],
	"window_dark": [Color(0.10, 0.12, 0.14), "", 0.3, 0.0, 1.0],
	"lamp": [Color(1.0, 0.62, 0.25), "", 0.5, 3.0, 1.0],
	"hazard": [Color(0.70, 0.55, 0.12), "", 0.8, 0.0, 1.0],
	"paint_white": [Color(0.70, 0.68, 0.62), "", 0.85, 0.0, 1.0],
	"hedge": [Color(0.20, 0.28, 0.15), "", 1.0, 0.0, 1.0],
	"lawn": [Color(0.28, 0.34, 0.18), "", 1.0, 0.0, 1.0],
	"slag": [Color(0.20, 0.17, 0.15), "Gravel022", 1.0, 0.0, 0.8],
	"slag_hot": [Color(0.85, 0.32, 0.08), "", 0.8, 1.6, 1.0],
	"earth": [Color(0.24, 0.20, 0.15), "Ground037", 1.0, 0.0, 0.6],
	"rock": [Color(0.30, 0.29, 0.27), "Concrete034", 1.0, 0.0, 0.25],
	"screen": [Color(0.30, 0.74, 0.72), "", 0.4, 0.9, 1.0],
	"screen_amber": [Color(0.95, 0.66, 0.26), "", 0.4, 0.9, 1.0],
	"screen_off": [Color(0.07, 0.10, 0.11), "", 0.25, 0.0, 1.0],
	"led_red": [Color(0.95, 0.16, 0.10), "", 0.5, 2.0, 1.0],
	"led_green": [Color(0.30, 0.90, 0.40), "", 0.5, 1.6, 1.0],
	"solar": [Color(0.07, 0.10, 0.19), "", 0.2, 0.0, 1.0],
}

var _materials := {}

func _initialize() -> void:
	DirAccess.make_dir_recursive_absolute(MATERIALS)
	for name: String in PALETTE:
		_materials[name] = _material(name)
	for name: String in MODELS:
		if name == "pylon":
			# The wires and arms get a mesh of their own: overhead parts may reach past the footprint.
			var high := func(part: Array) -> bool: return part[2].y > 9.0
			_save(name, MODELS[name].filter(func(part: Array) -> bool: return not high.call(part)),
				MODELS[name].filter(high), "Overhead")
		else:
			_save(name, MODELS[name])
	for house: Array in [["house_beige", "plaster", "shingle"], ["house_green", "plaster_green", "tin_red"],
			["house_blue", "plaster_blue", "shingle"]]:
		var made := _house(6, 6, house[1], house[2])
		_save(house[0], made[0], made[1])
	quit()

## Each part: [shape, size, centre, turn in degrees, material]. Shapes: box, cylinder, prism (ridge along x).
var MODELS := {
	"ladder_up": _ladder(STOREY + 0.4, -0.32),
	"ladder_down": _hatch() + _ladder(0.9, -0.32),
	"manhole": _manhole(),
	"stairs_up": _stairs(),
	"stairs_down": _stairwell(),
	"rock_wall": [["box", Vector3(1.0, 1.5, 0.3), Vector3(0.0, 0.75, -0.5), Vector3.ZERO, "rock"],
		["box", Vector3(0.62, 0.34, 0.36), Vector3(-0.18, 1.55, -0.5), Vector3(0, 0, 5), "rock"],
		["box", Vector3(0.5, 0.5, 0.38), Vector3(0.22, 0.28, -0.46), Vector3(0, 8, 0), "earth"]],
	"house_wall": [["box", Vector3(1.0, 2.9, 0.14), Vector3(0.0, 1.45, -0.5), Vector3.ZERO, "plaster"],
		["box", Vector3(1.0, 0.3, 0.18), Vector3(0.0, 0.15, -0.5), Vector3.ZERO, "concrete_dark"],
		["box", Vector3(1.0, 0.08, 0.18), Vector3(0.0, 2.9, -0.5), Vector3.ZERO, "wood_dark"]],
	"house_window": [["box", Vector3(1.0, 1.0, 0.14), Vector3(0.0, 0.5, -0.5), Vector3.ZERO, "plaster"],
		["box", Vector3(1.0, 0.9, 0.14), Vector3(0.0, 2.45, -0.5), Vector3.ZERO, "plaster"],
		["box", Vector3(0.14, 1.0, 0.14), Vector3(-0.43, 1.5, -0.5), Vector3.ZERO, "plaster"],
		["box", Vector3(0.14, 1.0, 0.14), Vector3(0.43, 1.5, -0.5), Vector3.ZERO, "plaster"],
		["box", Vector3(0.05, 1.0, 0.06), Vector3(0.0, 1.5, -0.5), Vector3.ZERO, "wood_dark"],
		["box", Vector3(0.76, 0.06, 0.24), Vector3(0.0, 1.0, -0.5), Vector3.ZERO, "wood_dark"],
		["box", Vector3(1.0, 0.08, 0.18), Vector3(0.0, 2.9, -0.5), Vector3.ZERO, "wood_dark"]],
	"filing_cabinet": [["box", Vector3(0.62, 1.4, 0.5), Vector3(0.0, 0.7, -0.15), Vector3.ZERO, "steel"],
		["box", Vector3(0.52, 0.36, 0.04), Vector3(0.0, 1.12, 0.11), Vector3.ZERO, "tin"],
		["box", Vector3(0.52, 0.36, 0.04), Vector3(0.0, 0.7, 0.11), Vector3.ZERO, "tin"],
		["box", Vector3(0.52, 0.36, 0.04), Vector3(0.03, 0.27, 0.19), Vector3.ZERO, "rust"],
		["box", Vector3(0.2, 0.04, 0.04), Vector3(0.0, 1.14, 0.14), Vector3.ZERO, "iron"],
		["box", Vector3(0.3, 0.1, 0.24), Vector3(0.08, 1.45, -0.18), Vector3(0, 20, 0), "paint_white"]],
	"desk": [["box", Vector3(0.9, 0.07, 0.6), Vector3(0.0, 0.76, 0.0), Vector3.ZERO, "wood"],
		["box", Vector3(0.08, 0.74, 0.54), Vector3(-0.38, 0.37, 0.0), Vector3.ZERO, "wood_dark"],
		["box", Vector3(0.08, 0.74, 0.54), Vector3(0.38, 0.37, 0.0), Vector3.ZERO, "wood_dark"],
		["box", Vector3(0.28, 0.02, 0.2), Vector3(-0.1, 0.81, 0.05), Vector3(0, -12, 0), "paint_white"]],
	"hedge": _hedge(),
	"estate_gate": _gate(),
	"mailbox": [["box", Vector3(0.07, 0.9, 0.07), Vector3(0.0, 0.45, 0.0), Vector3.ZERO, "wood_dark"],
		["box", Vector3(0.26, 0.22, 0.42), Vector3(0.0, 1.0, 0.0), Vector3.ZERO, "tin"],
		["box", Vector3(0.03, 0.16, 0.12), Vector3(0.15, 1.07, -0.1), Vector3.ZERO, "tin_red"]],
	"street_lamp": [["box", Vector3(0.12, 3.4, 0.12), Vector3(0.0, 1.7, 0.0), Vector3.ZERO, "iron"],
		["box", Vector3(0.5, 0.08, 0.1), Vector3(0.2, 3.4, 0.0), Vector3.ZERO, "iron"],
		["box", Vector3(0.22, 0.14, 0.18), Vector3(0.4, 3.3, 0.0), Vector3.ZERO, "lamp"]],
	"coke_slag": _coke_slag(),
	"coke_oven": _coke_oven(),
	"chimney": [["box", Vector3(1.7, 0.6, 1.7), Vector3(0.5, 0.3, -0.5), Vector3.ZERO, "concrete_dark"],
		["cylinder", Vector3(1.2, 9.0, 1.2), Vector3(0.5, 4.8, -0.5), Vector3.ZERO, "brick"],
		["cylinder", Vector3(1.34, 0.35, 1.34), Vector3(0.5, 9.3, -0.5), Vector3.ZERO, "concrete_dark"],
		["cylinder", Vector3(1.0, 0.1, 1.0), Vector3(0.5, 9.5, -0.5), Vector3.ZERO, "void"],
		["cylinder", Vector3(1.28, 0.5, 1.28), Vector3(0.5, 5.6, -0.5), Vector3.ZERO, "rust"]],
	"overpass_pillar": [["box", Vector3(1.5, 4.4, 1.5), Vector3(0.5, 2.2, -0.5), Vector3.ZERO, "concrete"],
		["box", Vector3(1.9, 0.5, 1.9), Vector3(0.5, 4.6, -0.5), Vector3.ZERO, "concrete_dark"],
		["box", Vector3(0.06, 0.9, 0.06), Vector3(0.15, 5.2, -0.2), Vector3(14, 0, -9), "rust"],
		["box", Vector3(0.06, 0.7, 0.06), Vector3(0.9, 5.1, -0.8), Vector3(-11, 0, 12), "rust"]],
	"bush": [["box", Vector3(0.62, 0.42, 0.56), Vector3(-0.08, 0.22, 0.02), Vector3(8, 24, 6), "hedge"],
		["box", Vector3(0.44, 0.40, 0.46), Vector3(0.22, 0.30, -0.12), Vector3(-10, -18, 12), "lawn"],
		["box", Vector3(0.38, 0.32, 0.36), Vector3(0.02, 0.50, 0.12), Vector3(14, 40, -8), "hedge"]],
	"boulder": [["box", Vector3(0.80, 0.52, 0.66), Vector3(0.0, 0.18, 0.0), Vector3(6, 22, -9), "rock"],
		["box", Vector3(0.46, 0.40, 0.50), Vector3(0.22, 0.34, -0.12), Vector3(-14, 48, 11), "rock"],
		["box", Vector3(0.30, 0.20, 0.34), Vector3(-0.32, 0.08, 0.24), Vector3(8, -30, 5), "rock"]],
	"reeds": _reeds(),
	"fallen_log": [["cylinder", Vector3(0.38, 1.9, 0.38), Vector3(0.5, 0.18, 0.0), Vector3(0, 0, 90), "wood_dark"],
		["cylinder", Vector3(0.14, 0.5, 0.14), Vector3(0.15, 0.34, 0.08), Vector3(30, 0, -25), "wood_dark"],
		["cylinder", Vector3(0.12, 0.34, 0.12), Vector3(0.95, 0.30, -0.06), Vector3(-35, 0, 20), "wood"]],
	"pylon": _pylon(),
	"terminal": [["box", Vector3(0.9, 0.12, 0.66), Vector3(0.0, 0.06, -0.1), Vector3.ZERO, "concrete_dark"],
		["box", Vector3(0.7, 1.4, 0.38), Vector3(0.0, 0.8, -0.14), Vector3.ZERO, "steel"],
		["box", Vector3(0.94, 0.8, 0.2), Vector3(0.0, 1.88, -0.08), Vector3(-10, 0, 0), "iron"],
		["box", Vector3(0.78, 0.6, 0.02), Vector3(0.0, 1.899, 0.027), Vector3(-10, 0, 0), "screen"],
		["box", Vector3(0.54, 0.06, 0.2), Vector3(0.0, 1.26, 0.1), Vector3(14, 0, 0), "iron"],
		["box", Vector3(0.07, 0.07, 0.02), Vector3(0.27, 1.05, 0.06), Vector3.ZERO, "led_green"],
		["box", Vector3(1.0, 0.07, 0.56), Vector3(0.0, 2.4, -0.06), Vector3(-7, 0, 0), "tin"]],
	"vending_machine": [["box", Vector3(0.88, 1.8, 0.6), Vector3(0.0, 0.9, -0.12), Vector3.ZERO, "tin_red"],
		["box", Vector3(0.52, 1.06, 0.03), Vector3(-0.12, 1.12, 0.19), Vector3.ZERO, "screen_off"],
		["box", Vector3(0.46, 0.06, 0.04), Vector3(-0.12, 1.4, 0.2), Vector3.ZERO, "screen_amber"],
		["box", Vector3(0.46, 0.06, 0.04), Vector3(-0.12, 1.05, 0.2), Vector3.ZERO, "screen_amber"],
		["box", Vector3(0.46, 0.06, 0.04), Vector3(-0.12, 0.7, 0.2), Vector3.ZERO, "screen_amber"],
		["box", Vector3(0.18, 0.24, 0.03), Vector3(0.27, 1.35, 0.19), Vector3.ZERO, "screen"],
		["box", Vector3(0.14, 0.18, 0.03), Vector3(0.27, 1.02, 0.19), Vector3.ZERO, "iron"],
		["box", Vector3(0.52, 0.2, 0.05), Vector3(-0.12, 0.36, 0.19), Vector3.ZERO, "void"],
		["box", Vector3(0.94, 0.12, 0.66), Vector3(0.0, 1.84, -0.12), Vector3.ZERO, "iron"]],
	"ad_screen": _billboard(),
	"relay_mast": _relay_mast(),
	"camera_pole": [["box", Vector3(0.3, 0.16, 0.3), Vector3(0.0, 0.08, 0.0), Vector3.ZERO, "concrete_dark"],
		["cylinder", Vector3(0.11, 3.5, 0.11), Vector3(0.0, 1.75, 0.0), Vector3.ZERO, "iron"],
		["box", Vector3(0.44, 0.07, 0.07), Vector3(0.18, 3.42, 0.0), Vector3.ZERO, "iron"],
		["box", Vector3(0.2, 0.18, 0.34), Vector3(0.36, 3.3, 0.06), Vector3(22, 0, 0), "paint_white"],
		["box", Vector3(0.1, 0.1, 0.05), Vector3(0.36, 3.23, 0.24), Vector3(22, 0, 0), "void"],
		["box", Vector3(0.035, 0.035, 0.02), Vector3(0.43, 3.28, 0.245), Vector3(22, 0, 0), "led_red"],
		["box", Vector3(0.16, 0.28, 0.12), Vector3(-0.08, 1.4, 0.0), Vector3.ZERO, "steel"]],
	"cable_cabinet": [["box", Vector3(0.9, 0.08, 0.56), Vector3(0.0, 0.04, -0.1), Vector3.ZERO, "concrete_dark"],
		["box", Vector3(0.8, 1.05, 0.44), Vector3(0.0, 0.6, -0.1), Vector3.ZERO, "plaster_green"],
		["box", Vector3(0.84, 0.07, 0.5), Vector3(0.0, 1.15, -0.1), Vector3.ZERO, "tin"],
		["box", Vector3(0.015, 0.9, 0.02), Vector3(0.0, 0.58, 0.125), Vector3.ZERO, "iron"],
		["box", Vector3(0.04, 0.04, 0.02), Vector3(-0.28, 0.98, 0.125), Vector3.ZERO, "led_green"],
		["box", Vector3(0.04, 0.04, 0.02), Vector3(-0.2, 0.98, 0.125), Vector3.ZERO, "led_green"],
		["box", Vector3(0.04, 0.04, 0.02), Vector3(-0.12, 0.98, 0.125), Vector3.ZERO, "led_red"],
		["box", Vector3(0.06, 0.06, 0.42), Vector3(0.34, 0.04, 0.3), Vector3(0, 18, 0), "tar"]],
	"solar_array": _solar_array(),
	"drone": _drone(),
	"bridge_rail": [["box", Vector3(1.0, 0.14, 0.22), Vector3(0.0, 0.07, -0.5), Vector3.ZERO, "concrete_dark"],
		["box", Vector3(0.09, 1.05, 0.09), Vector3(-0.45, 0.6, -0.5), Vector3.ZERO, "iron"],
		["box", Vector3(0.09, 1.05, 0.09), Vector3(0.05, 0.6, -0.5), Vector3.ZERO, "iron"],
		["box", Vector3(1.0, 0.09, 0.11), Vector3(0.0, 1.12, -0.5), Vector3.ZERO, "rust"],
		["box", Vector3(1.0, 0.06, 0.06), Vector3(0.0, 0.62, -0.5), Vector3.ZERO, "steel"]],
	"notice_board": _notice_board(),
	"rail_wagon": _rail_wagon(),
	"road_barrier": [["box", Vector3(1.0, 0.5, 0.22), Vector3(0.0, 0.25, -0.38), Vector3.ZERO, "concrete"],
		["box", Vector3(1.0, 0.2, 0.34), Vector3(0.0, 0.1, -0.38), Vector3.ZERO, "concrete_dark"]],
}

## A screen on two legs over a 3 x 1 footprint, still selling.
func _billboard() -> Array:
	var parts := []
	for x: float in [0.05, 1.95]:
		parts.append(["box", Vector3(0.14, 2.4, 0.14), Vector3(x, 1.2, -0.1), Vector3.ZERO, "iron"])
		parts.append(["box", Vector3(0.4, 0.16, 0.4), Vector3(x, 0.08, -0.1), Vector3.ZERO, "concrete_dark"])
	parts.append(["box", Vector3(2.8, 1.5, 0.14), Vector3(1.0, 2.8, -0.1), Vector3.ZERO, "iron"])
	parts.append(["box", Vector3(2.6, 1.32, 0.02), Vector3(1.0, 2.8, -0.02), Vector3.ZERO, "screen_off"])
	# What is left of the picture: some panels still lit, one stuck on another advert.
	parts.append(["box", Vector3(1.1, 1.32, 0.02), Vector3(0.25, 2.8, -0.01), Vector3.ZERO, "screen"])
	parts.append(["box", Vector3(0.9, 0.18, 0.02), Vector3(1.6, 3.1, -0.005), Vector3.ZERO, "screen_amber"])
	parts.append(["box", Vector3(0.62, 0.1, 0.02), Vector3(1.46, 2.8, -0.005), Vector3.ZERO, "screen_amber"])
	parts.append(["box", Vector3(0.4, 0.4, 0.02), Vector3(0.2, 2.9, 0.0), Vector3.ZERO, "paint_white"])
	for x: float in [0.4, 1.6]:
		parts.append(["box", Vector3(0.1, 0.12, 0.22), Vector3(x, 3.62, 0.06), Vector3.ZERO, "lamp"])
	return parts

## A guyed mast with dishes on a 2 x 2 footing: what the district still talks through.
func _relay_mast() -> Array:
	var parts := [["box", Vector3(1.7, 0.2, 1.7), Vector3(0.5, 0.1, -0.5), Vector3.ZERO, "concrete_dark"],
		["box", Vector3(0.7, 0.9, 0.55), Vector3(0.05, 0.65, -0.05), Vector3.ZERO, "tin"],
		["box", Vector3(0.05, 0.05, 0.02), Vector3(-0.1, 0.9, 0.235), Vector3.ZERO, "led_green"],
		["cylinder", Vector3(0.24, 9.5, 0.24), Vector3(0.75, 4.95, -0.75), Vector3.ZERO, "steel"]]
	for y: float in [3.0, 5.5, 8.0]:
		parts.append(["box", Vector3(0.9, 0.06, 0.06), Vector3(0.75, y, -0.75), Vector3(0, y * 30.0, 0), "iron"])
	for at: Array in [[7.2, 0.95, -0.6, 0.0], [6.1, 0.55, -0.55, 80.0], [8.4, 0.7, -0.95, -130.0]]:
		parts.append(["cylinder", Vector3(0.6, 0.09, 0.6), Vector3(at[1], at[0], at[2]), Vector3(90, at[3], 0), "paint_white"])
	parts.append(["box", Vector3(0.05, 1.1, 0.05), Vector3(0.75, 10.2, -0.75), Vector3.ZERO, "iron"])
	parts.append(["box", Vector3(0.16, 0.16, 0.16), Vector3(0.75, 10.8, -0.75), Vector3.ZERO, "led_red"])
	return parts

## Two patched panels on a frame over a 2 x 1 footprint, tilted south.
func _solar_array() -> Array:
	var parts := []
	for x: float in [0.0, 1.0]:
		parts.append(["box", Vector3(0.9, 0.05, 0.82), Vector3(x, 0.72, -0.02), Vector3(32, 0, 0), "steel"])
		parts.append(["box", Vector3(0.82, 0.02, 0.74), Vector3(x, 0.752, 0.0), Vector3(32, 0, 0), "solar"])
		parts.append(["box", Vector3(0.07, 0.9, 0.07), Vector3(x, 0.45, -0.28), Vector3.ZERO, "iron"])
		parts.append(["box", Vector3(0.07, 0.5, 0.07), Vector3(x, 0.25, 0.24), Vector3.ZERO, "iron"])
	parts.append(["box", Vector3(0.34, 0.012, 0.2), Vector3(0.9, 0.80, 0.05), Vector3(32, 24, 0), "paint_white"])
	parts.append(["box", Vector3(0.28, 0.3, 0.2), Vector3(0.5, 0.15, -0.3), Vector3.ZERO, "tin"])
	return parts

## A delivery drone that did not make it, one arm bent, its beacon still going.
func _drone() -> Array:
	var parts := [["box", Vector3(0.42, 0.18, 0.36), Vector3(0.0, 0.14, 0.0), Vector3(8, 24, -10), "paint_white"],
		["box", Vector3(0.26, 0.14, 0.24), Vector3(0.12, 0.07, 0.22), Vector3(0, -14, 0), "wood"],
		["box", Vector3(0.05, 0.05, 0.05), Vector3(-0.04, 0.26, -0.02), Vector3.ZERO, "led_red"]]
	for at: Array in [[-0.3, 0.2, -0.26, 0.0], [0.3, 0.12, -0.26, 0.0], [-0.3, 0.17, 0.26, 0.0], [0.34, 0.04, 0.2, 40.0]]:
		parts.append(["box", Vector3(0.3, 0.035, 0.035), Vector3(at[0] * 0.65, at[1], at[2] * 0.65),
			Vector3(at[3], rad_to_deg(atan2(-at[2], at[0])), 0), "iron"])
		parts.append(["cylinder", Vector3(0.24, 0.015, 0.24), Vector3(at[0], at[1] + 0.03, at[2]), Vector3(at[3], 0, 0), "tar"])
	return parts

## A clump of dry reeds, for banks.
func _reeds() -> Array:
	var parts := []
	var stems := [[-0.28, -0.12, 0.9], [-0.12, 0.2, 1.15], [0.05, -0.05, 1.3], [0.2, 0.18, 0.95], [0.3, -0.22, 1.05],
		[-0.3, 0.26, 0.75], [0.12, -0.3, 0.8], [-0.04, 0.34, 0.7]]
	for i in stems.size():
		var stem: Array = stems[i]
		var lean := Vector3((i % 3 - 1) * 7, 0, (i % 2) * 12 - 6)
		parts.append(["box", Vector3(0.035, stem[2], 0.035), Vector3(stem[0], stem[2] / 2.0, stem[1]), lean,
			"lawn" if i % 3 else "wood"])
		if i % 3 == 0:
			parts.append(["box", Vector3(0.07, 0.18, 0.07), Vector3(stem[0], stem[2], stem[1]), lean, "wood_dark"])
	return parts

## A lattice pylon on a 2 x 2 footing carrying the old power line on to the next, 24 tiles east. The wires are above
## head height, so they may reach past the footing.
func _pylon() -> Array:
	var parts := []
	for x: float in [-0.2, 1.2]:
		for z: float in [0.2, -1.2]:
			# Each leg leans in towards the middle.
			parts.append(["box", Vector3(0.12, 11.0, 0.12), Vector3(lerpf(x, 0.5, 0.3), 5.5, lerpf(z, -0.5, 0.3)),
				Vector3(signf(z + 0.5) * -2.2, 0, signf(x - 0.5) * 2.2), "iron"])
			parts.append(["box", Vector3(0.3, 0.2, 0.3), Vector3(x, 0.1, z), Vector3.ZERO, "concrete_dark"])
	for at: Array in [[3.0, 1.2], [6.0, 0.95], [9.0, 0.7]]:
		parts.append(["box", Vector3(at[1] * 1.4, 0.07, 0.07), Vector3(0.5, at[0], -0.5 + at[1] / 2.0), Vector3.ZERO, "iron"])
		parts.append(["box", Vector3(at[1] * 1.4, 0.07, 0.07), Vector3(0.5, at[0], -0.5 - at[1] / 2.0), Vector3.ZERO, "iron"])
	for y: float in [10.9, 9.9]:
		parts.append(["box", Vector3(0.14, 0.12, 3.0), Vector3(0.5, y, -0.5), Vector3.ZERO, "iron"])
	for at: Vector2 in [Vector2(10.75, 0.9), Vector2(10.75, -1.9), Vector2(9.75, 0.9), Vector2(9.75, -1.9)]:
		parts.append(["box", Vector3(0.1, 0.18, 0.1), Vector3(0.5, at.x, at.y), Vector3.ZERO, "paint_white"])
		parts.append(["box", Vector3(24.0, 0.035, 0.035), Vector3(12.5, at.x - 0.1, at.y), Vector3.ZERO, "tar"])
	return parts

# ---- climbing ----

## Two rails and rungs against the north side of the tile, `height` tall.
func _ladder(height: float, z: float) -> Array:
	var parts := [["box", Vector3(0.06, height, 0.06), Vector3(-0.22, height / 2.0, z), Vector3.ZERO, "steel"],
		["box", Vector3(0.06, height, 0.06), Vector3(0.22, height / 2.0, z), Vector3.ZERO, "steel"]]
	var rung := 0.3
	while rung < height - 0.1:
		parts.append(["box", Vector3(0.44, 0.035, 0.035), Vector3(0.0, rung, z), Vector3.ZERO, "iron"])
		rung += 0.3
	return parts

## A square opening in the floor with a raised steel lip.
func _hatch() -> Array:
	return [["box", Vector3(0.76, 0.02, 0.76), Vector3(0.0, 0.005, 0.0), Vector3.ZERO, "void"],
		["box", Vector3(0.9, 0.08, 0.08), Vector3(0.0, 0.04, 0.41), Vector3.ZERO, "hazard"],
		["box", Vector3(0.9, 0.08, 0.08), Vector3(0.0, 0.04, -0.41), Vector3.ZERO, "hazard"],
		["box", Vector3(0.08, 0.08, 0.74), Vector3(0.41, 0.04, 0.0), Vector3.ZERO, "hazard"],
		["box", Vector3(0.08, 0.08, 0.74), Vector3(-0.41, 0.04, 0.0), Vector3.ZERO, "hazard"],
		# The lid, flipped open against the east side.
		["box", Vector3(0.05, 0.72, 0.72), Vector3(0.47, 0.40, 0.0), Vector3(0, 0, -8), "steel"]]

## A street manhole: the cast lid pulled aside, a black hole and the top of the ladder.
func _manhole() -> Array:
	var parts := [["cylinder", Vector3(0.74, 0.02, 0.74), Vector3(0.0, 0.006, 0.05), Vector3.ZERO, "void"],
		["cylinder", Vector3(0.86, 0.05, 0.86), Vector3(0.0, 0.0, 0.05), Vector3.ZERO, "iron"],
		["cylinder", Vector3(0.70, 0.04, 0.70), Vector3(0.28, 0.03, 0.30), Vector3(0, 0, 4), "rust"]]
	return parts + _ladder(0.55, -0.22)

## Ten concrete steps up the 2 x 3 footprint to one storey, with steel stringers and a handrail on the west side.
func _stairs() -> Array:
	var parts := []
	var steps := 10
	var depth := 3.0 / steps
	for i in steps:
		var top := (i + 1) * STOREY / steps
		parts.append(["box", Vector3(1.8, top, depth), Vector3(0.5, top / 2.0, 0.5 - depth * (i + 0.5)), Vector3.ZERO,
			"concrete"])
	var slope := rad_to_deg(atan2(STOREY, 3.0))
	var length := sqrt(STOREY * STOREY + 9.0)
	for x: float in [-0.43, 1.43]:
		parts.append(["box", Vector3(0.06, 0.22, length), Vector3(x, STOREY / 2.0 + 0.1, -1.0), Vector3(slope, 0, 0),
			"iron"])
	parts.append(["box", Vector3(0.05, 0.05, length), Vector3(-0.45, STOREY / 2.0 + 0.95, -1.0), Vector3(slope, 0, 0),
		"steel"])
	for i in 4:
		var z := 0.3 - i * 0.9
		var floor_y := (0.5 - z) / 3.0 * STOREY
		parts.append(["box", Vector3(0.04, 0.9, 0.04), Vector3(-0.45, floor_y + 0.45, z), Vector3.ZERO, "steel"])
	return parts

## The top of a staircase on the floor above: a rail round the opening, open at the north end where you step off.
func _stairwell() -> Array:
	var parts := []
	for x: float in [-0.46, 1.46]:
		parts.append(["box", Vector3(0.05, 0.05, 3.0), Vector3(x, 0.95, -1.0), Vector3.ZERO, "steel"])
		for z: float in [0.45, -1.0, -2.45]:
			parts.append(["box", Vector3(0.05, 0.95, 0.05), Vector3(x, 0.475, z), Vector3.ZERO, "steel"])
	parts.append(["box", Vector3(1.97, 0.05, 0.05), Vector3(0.5, 0.95, 0.46), Vector3.ZERO, "steel"])
	parts.append(["box", Vector3(1.9, 0.04, 0.12), Vector3(0.5, 0.02, -2.44), Vector3.ZERO, "hazard"])
	return parts

# ---- the estate and the works ----

## A clipped hedge along the north edge of the tile.
func _hedge() -> Array:
	return [["box", Vector3(1.0, 1.05, 0.34), Vector3(0.0, 0.53, -0.36), Vector3.ZERO, "hedge"],
		["box", Vector3(0.96, 0.16, 0.26), Vector3(0.0, 1.13, -0.36), Vector3.ZERO, "hedge"],
		["box", Vector3(0.1, 0.3, 0.38), Vector3(-0.45, 0.15, -0.36), Vector3.ZERO, "wood_dark"]]

## Two brick posts and a raised barrier over a 4 x 1 gap; it blocks nothing.
func _gate() -> Array:
	var parts := []
	for x: float in [-0.35, 3.35]:
		parts.append(["box", Vector3(0.3, 2.2, 0.3), Vector3(x, 1.1, 0.0), Vector3.ZERO, "brick"])
		parts.append(["box", Vector3(0.4, 0.14, 0.4), Vector3(x, 2.25, 0.0), Vector3.ZERO, "concrete"])
	parts.append(["box", Vector3(3.4, 0.36, 0.08), Vector3(1.5, 2.5, 0.0), Vector3.ZERO, "paint_white"])
	parts.append(["box", Vector3(0.08, 2.4, 0.08), Vector3(3.2, 2.1, 0.18), Vector3(0, 0, 22), "hazard"])
	return parts

## A 2 x 2 mound of coke waste, still glowing in places.
func _coke_slag() -> Array:
	var parts := [["box", Vector3(1.8, 0.4, 1.8), Vector3(0.5, 0.2, -0.5), Vector3.ZERO, "slag"],
		["box", Vector3(1.3, 0.45, 1.3), Vector3(0.45, 0.55, -0.55), Vector3(0, 24, 4), "slag"],
		["box", Vector3(0.75, 0.4, 0.75), Vector3(0.55, 0.9, -0.45), Vector3(7, -33, -6), "slag"]]
	for at: Vector3 in [Vector3(0.1, 0.52, 0.05), Vector3(1.05, 0.62, -0.7), Vector3(0.5, 1.1, -0.4), Vector3(0.2, 0.8, -1.0)]:
		parts.append(["box", Vector3(0.2, 0.08, 0.16), at, Vector3(12, 35, 8), "slag_hot"])
	return parts

## A 3 x 2 bank of coke ovens, doors to the south, one still lit.
func _coke_oven() -> Array:
	var parts := [["box", Vector3(2.9, 2.0, 1.8), Vector3(1.0, 1.0, -0.5), Vector3.ZERO, "brick"],
		["box", Vector3(3.0, 0.2, 1.9), Vector3(1.0, 2.1, -0.5), Vector3.ZERO, "concrete_dark"]]
	for i in 3:
		var x := float(i)
		parts.append(["box", Vector3(0.62, 1.3, 0.06), Vector3(x, 0.7, 0.43), Vector3.ZERO,
			"slag_hot" if i == 1 else "iron"])
		parts.append(["box", Vector3(0.74, 0.1, 0.1), Vector3(x, 1.45, 0.43), Vector3.ZERO, "steel"])
		parts.append(["cylinder", Vector3(0.3, 0.7, 0.3), Vector3(x, 2.5, -0.9), Vector3.ZERO, "rust"])
	return parts

## A tract house on a w x l footprint, its door to the south. Returns [walls, roof]. Sized for the people who live in it:
## the door is 2.3 m and the eaves 3.1 m.
func _house(w: int, l: int, wall: String, roof: String) -> Array:
	var cx := (w - 1) / 2.0
	var cz := -(l - 1) / 2.0
	var wide := w - 0.3
	var deep := l - 0.3
	var front := cz + deep / 2.0
	var parts := [["box", Vector3(wide, 3.1, deep), Vector3(cx, 1.55, cz), Vector3.ZERO, wall],
		["box", Vector3(wide + 0.08, 0.35, deep + 0.08), Vector3(cx, 0.175, cz), Vector3.ZERO, "concrete_dark"],
		["box", Vector3(1.3, 2.4, 0.04), Vector3(cx, 1.2, front + 0.01), Vector3.ZERO, "paint_white"],
		["box", Vector3(1.1, 2.3, 0.06), Vector3(cx, 1.15, front + 0.02), Vector3.ZERO, "wood_dark"],
		["box", Vector3(0.1, 0.1, 0.06), Vector3(cx + 0.35, 1.15, front + 0.07), Vector3.ZERO, "iron"],
		["box", Vector3(1.7, 0.1, 0.4), Vector3(cx, 2.6, front + 0.19), Vector3.ZERO, "paint_white"],
		["box", Vector3(1.5, 0.14, 0.14), Vector3(cx, 0.07, front + 0.07), Vector3.ZERO, "concrete"]]
	var side := wide / 2.0 - 1.15
	for i in [-1, 1]:
		var glass := "window_lit" if i == 1 else "window_dark"
		var at: float = cx + i * side
		parts.append(["box", Vector3(1.45, 1.25, 0.04), Vector3(at, 1.75, front + 0.01), Vector3.ZERO, "paint_white"])
		parts.append(["box", Vector3(1.3, 1.1, 0.05), Vector3(at, 1.75, front + 0.02), Vector3.ZERO, glass])
		parts.append(["box", Vector3(0.07, 1.1, 0.06), Vector3(at, 1.75, front + 0.03), Vector3.ZERO, "paint_white"])
		parts.append(["box", Vector3(1.6, 0.1, 0.16), Vector3(at, 1.08, front + 0.06), Vector3.ZERO, "paint_white"])
		for along: float in [-deep / 4.0, deep / 4.0]:
			parts.append(["box", Vector3(0.05, 1.1, 1.1), Vector3(cx + i * (wide / 2.0 + 0.02), 1.75, cz + along),
				Vector3.ZERO, "window_dark"])
	var top := [["prism", Vector3(wide + 0.3, 2.0, deep + 0.3), Vector3(cx, 4.1, cz), Vector3.ZERO, roof],
		["box", Vector3(0.55, 1.4, 0.55), Vector3(cx + side, 4.6, cz - 0.7), Vector3.ZERO, "brick"]]
	return [parts, top]

# ---- the station ----

## A roofed board on two posts over a 2 x 1 footprint, thick with paper.
func _notice_board() -> Array:
	var parts := []
	for x: float in [-0.35, 1.35]:
		parts.append(["box", Vector3(0.13, 2.7, 0.13), Vector3(x, 1.35, 0.0), Vector3.ZERO, "iron"])
	parts.append(["box", Vector3(1.8, 1.45, 0.1), Vector3(0.5, 1.75, 0.0), Vector3.ZERO, "wood_dark"])
	parts.append(["box", Vector3(1.95, 0.1, 0.42), Vector3(0.5, 2.72, 0.04), Vector3(6, 0, 0), "rust"])
	parts.append(["box", Vector3(1.0, 0.2, 0.02), Vector3(0.5, 2.34, 0.06), Vector3.ZERO, "hazard"])
	for paper: Array in [[0.0, 1.88, 0.42, 0.52, -3], [0.5, 1.95, 0.4, 0.4, 2], [1.0, 1.82, 0.46, 0.62, -1],
			[0.12, 1.3, 0.5, 0.34, 4], [0.66, 1.34, 0.3, 0.44, -6]]:
		parts.append(["box", Vector3(paper[2], paper[3], 0.02), Vector3(paper[0], paper[1], 0.06), Vector3(0, 0, paper[4]),
			"paint_white"])
	return parts

## A goods wagon off its line, over a 7 x 2 footprint: about 7 m long and 2.8 m high, one side torn open.
func _rail_wagon() -> Array:
	var parts := [["box", Vector3(6.7, 0.25, 1.8), Vector3(3.0, 0.85, -0.5), Vector3.ZERO, "iron"]]
	for x: float in [0.4, 1.6, 4.4, 5.6]:
		for z: float in [0.25, -1.25]:
			parts.append(["cylinder", Vector3(0.74, 0.14, 0.74), Vector3(x, 0.37, z), Vector3(90, 0, 0), "tar"])
			parts.append(["cylinder", Vector3(0.24, 0.18, 0.24), Vector3(x, 0.37, z), Vector3(90, 0, 0), "steel"])
	# The far side whole, the near one with a gap where the door was.
	parts.append(["box", Vector3(6.7, 1.8, 0.1), Vector3(3.0, 1.87, -1.35), Vector3.ZERO, "rust"])
	parts.append(["box", Vector3(2.5, 1.8, 0.1), Vector3(0.9, 1.87, 0.35), Vector3.ZERO, "rust"])
	parts.append(["box", Vector3(2.3, 1.8, 0.1), Vector3(5.2, 1.87, 0.35), Vector3.ZERO, "rust"])
	parts.append(["box", Vector3(1.4, 1.5, 0.08), Vector3(3.2, 1.7, 0.42), Vector3(0, 0, -7), "tin_red"])
	for x: float in [-0.35, 6.35]:
		parts.append(["box", Vector3(0.1, 1.8, 1.8), Vector3(x, 1.87, -0.5), Vector3.ZERO, "rust"])
	for x: float in [-0.35, 1.3, 3.0, 4.7, 6.35]:
		for z: float in [0.4, -1.4]:
			if x != 3.0 or z < 0.0:
				parts.append(["box", Vector3(0.12, 1.85, 0.06), Vector3(x, 1.87, z), Vector3.ZERO, "iron"])
	parts.append(["box", Vector3(6.75, 0.12, 0.14), Vector3(3.0, 2.8, -1.35), Vector3.ZERO, "iron"])
	parts.append(["box", Vector3(2.6, 0.12, 0.14), Vector3(0.9, 2.8, 0.35), Vector3.ZERO, "iron"])
	parts.append(["box", Vector3(0.9, 0.5, 0.9), Vector3(1.0, 1.22, -0.6), Vector3(0, 20, 0), "wood"])
	return parts

# ---- building ----

func _material(name: String) -> Material:
	var path := MATERIALS + name + ".tres"
	var spec: Array = PALETTE[name]
	var material := StandardMaterial3D.new()
	material.albedo_color = spec[0]
	material.roughness = spec[2]
	if not String(spec[1]).is_empty():
		material.albedo_texture = load(TEXTURES + spec[1] + "/color.jpg")
		material.normal_enabled = true
		material.normal_texture = load(TEXTURES + spec[1] + "/normalgl.jpg")
		material.uv1_triplanar = true
		material.uv1_scale = Vector3.ONE * float(spec[4])
	if spec[3] > 0.0:
		material.emission_enabled = true
		material.emission = spec[0]
		material.emission_energy_multiplier = spec[3]
	ResourceSaver.save(material, path)
	return load(path)

## `upper_parts` become a second mesh; named `Roof`, it is hidden when you are under it.
func _save(name: String, parts: Array, upper_parts := [], upper := "Roof") -> void:
	var root := Node3D.new()
	root.name = name.to_pascal_case()
	var body := MeshInstance3D.new()
	body.name = "Body"
	body.mesh = _merge(parts)
	root.add_child(body)
	body.owner = root
	if not upper_parts.is_empty():
		var above := MeshInstance3D.new()
		above.name = upper
		above.mesh = _merge(upper_parts)
		if upper == "Roof":
			above.add_to_group("roof", true)
		root.add_child(above)
		above.owner = root
	var scene := PackedScene.new()
	scene.pack(root)
	DirAccess.make_dir_recursive_absolute(DIR)
	var error := ResourceSaver.save(scene, DIR + name + ".tscn")
	if error != OK:
		print(name, " ", error_string(error))
	root.free()

## One mesh, one surface per material, from all the parts.
func _merge(parts: Array) -> ArrayMesh:
	var by_material := {}
	for part: Array in parts:
		by_material.get_or_add(part[4], []).append(part)
	var mesh := ArrayMesh.new()
	var names := by_material.keys()
	names.sort()
	for name: String in names:
		var tool := SurfaceTool.new()
		tool.begin(Mesh.PRIMITIVE_TRIANGLES)
		for part: Array in by_material[name]:
			var place := Transform3D(Basis.from_euler(part[3] * (PI / 180.0)), part[2])
			tool.append_from(_shape(part[0], part[1]), 0, place)
		tool.set_material(_materials[name])
		tool.commit(mesh)
	return mesh

func _shape(shape: String, size: Vector3) -> Mesh:
	match shape:
		"cylinder":
			var cylinder := CylinderMesh.new()
			cylinder.top_radius = size.x / 2.0
			cylinder.bottom_radius = size.x / 2.0
			cylinder.height = size.y
			cylinder.radial_segments = 12
			cylinder.rings = 1
			return cylinder
		"prism":
			var prism := PrismMesh.new()
			prism.size = size
			return prism
	var box := BoxMesh.new()
	box.size = size
	return box
