extends Node3D
## The root of a market town kit piece: gives its imported meshes the town's shader, which lets buildings open up
## over the player. Meshes named `*_glow` shine, `*_pane` are glass to see through,
## `*_small` are too fine to cast shadows.

const SHADER := preload("res://models/town/town.gdshader")

static var _solid: ShaderMaterial
static var _glow: ShaderMaterial
static var _pane: StandardMaterial3D

func _ready() -> void:
	if _solid == null:
		_solid = ShaderMaterial.new()
		_solid.shader = SHADER
		_glow = ShaderMaterial.new()
		_glow.shader = SHADER
		_glow.set_shader_parameter("glow", 1.6)
		_pane = StandardMaterial3D.new()
		_pane.albedo_color = Color(0.6, 0.78, 0.74, 0.14)
		_pane.roughness = 0.12
		_pane.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA
	for mesh: MeshInstance3D in find_children("*", "MeshInstance3D", true, false):
		if "_pane" in mesh.name:
			mesh.material_override = _pane
			mesh.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
		else:
			mesh.material_override = _glow if "_glow" in mesh.name else _solid
			if "_small" in mesh.name:
				mesh.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
