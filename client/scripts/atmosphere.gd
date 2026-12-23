extends RefCounted
## The look of the air: every colour and distance of sky, haze, moon and ambient light, for each kind of place, and the
## shader globals the neon kit reads (`nk_wet`, `nk_rain`, `nk_flicker`). One place, so the game, the workbench and the
## horizon agree. It is always night here: cold light from the sky, warm and coloured light from people.
## What changes from one stretch of country to the next is `region_air.gd`.

const SKY_SHADER := preload("res://scripts/sky.gdshader")
const Accessibility := preload("res://scripts/ui/accessibility.gd")

## Where the sky meets the land. Far land and fog fade into it, so there is no edge to see.
const HORIZON := Color(0.17, 0.215, 0.255)
## Below ground: no sky, a close dark haze the lamps push back.
const UNDERGROUND := Color(0.035, 0.036, 0.040)

## A place's look. `background` is only set where the sky itself is not drawn.
const OUTSIDE := {
	"moon": Color(0.60, 0.73, 0.95), "moon_energy": 0.62, "moon_from": Vector3(-46.0, -38.0, 0.0), "shadows_to": 70.0,
	"ambient": Color(0.35, 0.46, 0.60), "ambient_energy": 0.80,
	"fog": HORIZON, "fog_from": 26.0, "fog_to": 620.0, "fog_density": 0.84,
}
const CITY := {
	"moon": Color(0.62, 0.71, 0.84), "moon_energy": 0.5, "moon_from": Vector3(-52.0, -30.0, 0.0), "shadows_to": 110.0,
	"ambient": Color(0.35, 0.44, 0.55), "ambient_energy": 0.75,
	"fog": Color(0.18, 0.23, 0.28), "fog_from": 120.0, "fog_to": 650.0, "fog_density": 0.85,
	"background": Color(0.106, 0.145, 0.188),
}
const BELOW := {
	"moon": Color.WHITE, "moon_energy": 0.0, "moon_from": Vector3(-46.0, -38.0, 0.0), "shadows_to": 60.0,
	"ambient": Color(0.50, 0.55, 0.58), "ambient_energy": 1.35,
	"fog": UNDERGROUND, "fog_from": 0.0, "fog_to": 0.0, "fog_density": 0.055,
	"background": UNDERGROUND,
}

## Where the fog begins and ends in this place's own air, for what closes it in for a while (a departure) to go back to.
const CLEAR := &"clear_air"
## How high mist reaches, in metres, and how thick it gets under that.
const MIST_TOP := 1.6
const MIST_DENSITY := 0.13

## The game's environment and moon, new each time, as `[Environment, DirectionalLight3D]`.
static func build() -> Array:
	var sky_material := ShaderMaterial.new()
	sky_material.shader = SKY_SHADER
	sky_material.set_shader_parameter("horizon_color", HORIZON)
	var sky := Sky.new()
	sky.sky_material = sky_material
	sky.radiance_size = Sky.RADIANCE_SIZE_128
	sky.process_mode = Sky.PROCESS_MODE_QUALITY  # drawn once for reflections; the clouds still move in view
	var env := Environment.new()
	env.sky = sky
	env.ambient_light_source = Environment.AMBIENT_SOURCE_COLOR
	env.reflected_light_source = Environment.REFLECTION_SOURCE_SKY
	env.tonemap_mode = Environment.TONE_MAPPER_FILMIC
	env.tonemap_exposure = 1.12
	env.tonemap_white = 1.6
	env.ssao_enabled = true
	env.ssao_radius = 0.9
	env.ssao_intensity = 2.0
	env.glow_enabled = true
	env.glow_intensity = 0.75
	env.glow_hdr_threshold = 1.0
	env.fog_enabled = true
	env.fog_sky_affect = 0.0
	env.fog_aerial_perspective = 0.25
	var moon := DirectionalLight3D.new()
	moon.shadow_enabled = true
	moon.shadow_blur = 1.2
	moon.light_specular = 0.12  # pools mirror the lamps; the moon would turn every one of them white
	moon.directional_shadow_mode = DirectionalLight3D.SHADOW_PARALLEL_2_SPLITS  # four cost far more draws and looked the same
	apply(env, moon, OUTSIDE)
	return [env, moon]

## Give `env` and `moon` a place's look.
static func apply(env: Environment, moon: DirectionalLight3D, look: Dictionary) -> void:
	env.background_mode = Environment.BG_COLOR if look.has("background") else Environment.BG_SKY
	env.background_color = look.get("background", HORIZON)
	env.ambient_light_color = look.ambient
	env.ambient_light_energy = look.ambient_energy
	env.fog_light_color = look.fog
	# By depth: clear where you are, thickening into the dark beyond. Below ground it simply thickens.
	env.fog_mode = Environment.FOG_MODE_DEPTH if look.fog_to > 0.0 else Environment.FOG_MODE_EXPONENTIAL
	env.fog_depth_begin = look.fog_from
	env.fog_depth_end = look.fog_to
	env.fog_density = look.fog_density
	env.set_meta(CLEAR, Vector2(look.fog_from, look.fog_to))
	# Mist lies on the ground, whatever the distance.
	env.fog_height = MIST_TOP
	env.fog_height_density = look.get("mist", 0.0) * MIST_DENSITY
	moon.visible = look.moon_energy > 0.0
	moon.light_color = look.moon
	moon.light_energy = look.moon_energy
	moon.rotation_degrees = look.moon_from
	moon.directional_shadow_max_distance = look.shadows_to

## The sky over a place: `look` is a `region_air.gd` one. Drawing the sky afresh for the reflections costs something, so only on a
## real change.
static func show_sky(env: Environment, look: Dictionary) -> void:
	var sky := env.sky.sky_material as ShaderMaterial
	sky.set_shader_parameter("horizon_color", look.fog)
	sky.set_shader_parameter("mid_color", look.mid)
	sky.set_shader_parameter("top_color", look.top)
	sky.set_shader_parameter("city_glow", look.city)
	sky.set_shader_parameter("dusk_glow", look.dusk)
	sky.set_shader_parameter("cloudy", look.cloud)

## How wet everything is and how hard it is raining, 0 to 1 each, for every shader that shows it.
static func show_weather(wet: float, rain: float) -> void:
	RenderingServer.global_shader_parameter_set(&"nk_wet", wet)
	RenderingServer.global_shader_parameter_set(&"nk_rain", rain)
	RenderingServer.global_shader_parameter_set(&"nk_flicker", 0.0 if Accessibility.reduced_flicker else 1.0)
