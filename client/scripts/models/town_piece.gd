extends Node3D
## The root of a market town kit piece: gives its imported meshes the town's shader, which lets buildings open up
## over the player. Meshes named `*_glow` shine.

const SHADER := preload("res://models/town/town.gdshader")

static var _solid: ShaderMaterial
static var _glow: ShaderMaterial

func _ready() -> void:
	if _solid == null:
		_solid = ShaderMaterial.new()
		_solid.shader = SHADER
		_glow = ShaderMaterial.new()
		_glow.shader = SHADER
		_glow.set_shader_parameter("glow", 1.6)
	for mesh: MeshInstance3D in find_children("*", "MeshInstance3D", true, false):
		mesh.material_override = _glow if "_glow" in mesh.name else _solid
