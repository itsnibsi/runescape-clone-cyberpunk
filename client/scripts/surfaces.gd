## Ground surfaces: the letter used in map files, and how each looks.

const TEXTURES := "res://assets/third_party/ambientcg/"
## Metres covered by one repeat of a ground texture.
const REPEAT := 3.0
## The letters that are ground you can stand on: everything but water and nothing.
const LAND := "dgcmap"

## `color` is the fallback when the texture is missing; `tint` pulls the photographs towards one palette.
const ALL := {
	"dirt": {"letter": "d", "color": Color(0.35, 0.28, 0.21), "texture": "Ground103", "tint": Color(0.52, 0.56, 0.58)},
	"gravel": {"letter": "g", "color": Color(0.40, 0.39, 0.36), "texture": "Gravel022", "tint": Color(0.56, 0.61, 0.65)},
	"concrete": {"letter": "c", "color": Color(0.52, 0.51, 0.48), "texture": "Concrete034", "tint": Color(0.82, 0.81, 0.78)},
	"grass": {"letter": "m", "color": Color(0.30, 0.36, 0.20), "texture": "Ground037", "tint": Color(0.46, 0.54, 0.49)},
	"asphalt": {"letter": "a", "color": Color(0.20, 0.20, 0.22), "texture": "", "tint": Color.WHITE},
	"paving": {"letter": "p", "color": Color(0.38, 0.39, 0.41), "texture": "", "tint": Color.WHITE},
	"water": {"letter": "w", "color": Color(0.09, 0.13, 0.12), "texture": "", "tint": Color.WHITE},
}

## A texture of a surface (`color`, `normalgl` or `roughness`), or null if there is none.
static func texture(surface: String, kind: String) -> Texture2D:
	var folder: String = ALL.get(surface, {}).get("texture", "")
	var path := "%s%s/%s.jpg" % [TEXTURES, folder, kind]
	if folder.is_empty() or not ResourceLoader.exists(path):
		return null
	return load(path) as Texture2D

## One surface on its own, textured in world space so neighbouring rectangles line up.
static func material(surface: String) -> StandardMaterial3D:
	var m := StandardMaterial3D.new()
	var info: Dictionary = ALL.get(surface, {})
	var albedo := texture(surface, "color")
	if albedo == null:
		m.albedo_color = info.get("color", Color.MAGENTA)
	else:
		m.albedo_texture = albedo
		m.albedo_color = info.tint
		m.normal_enabled = true
		m.normal_texture = texture(surface, "normalgl")
		m.roughness_texture = texture(surface, "roughness")
		m.uv1_triplanar = true
		m.uv1_world_triplanar = true
		m.uv1_scale = Vector3.ONE / REPEAT
	m.roughness = 1.0
	if surface == "water":
		m.roughness = 0.08
		m.metallic = 0.2
	return m
