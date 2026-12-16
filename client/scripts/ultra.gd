extends Node
## Ultra graphics, an experiment: everything the renderer has, on at once. `F10` flips it while playing, `--ultra` starts
## with it. Presentation only, and all of it is put back when it is switched off.

var _puddle: Shader = load("res://models/town/puddle.gdshader")
## Standing water as a mirror. Opaque, because screen-space reflections skip what is see-through.
const MIRROR := """shader_type spatial;
float hash(vec2 p) { return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453); }
float noise(vec2 p) {
	vec2 i = floor(p);
	vec2 f = fract(p);
	f = f * f * (3.0 - 2.0 * f);
	return mix(mix(hash(i), hash(i + vec2(1.0, 0.0)), f.x), mix(hash(i + vec2(0.0, 1.0)), hash(i + vec2(1.0)), f.x), f.y);
}
varying vec3 at;
void vertex() { at = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz; }
void fragment() {
	float ragged = noise(at.xz * 1.7) * 0.34 + noise(at.xz * 4.3) * 0.14;
	if (length(UV - 0.5) + ragged - 0.16 > 0.27) { discard; }
	ALBEDO = vec3(0.13, 0.115, 0.14);
	METALLIC = 0.35;
	ROUGHNESS = 0.04;
	SPECULAR = 1.0;
	EMISSION = vec3(0.006, 0.005, 0.011);
}
"""
## The nearest lamps cast real shadows, up to this many and this far (metres).
const SHADOWED_LAMPS := 14
const LAMP_REACH := 34.0

var world: Node3D
var on := false

var _env_before := {}
var _sun_before := {}
var _puddle_before := ""
var _lamps: Array[Light3D] = []
var _until_lamps := 0.0

func _ready() -> void:
	if "--ultra" in OS.get_cmdline_user_args():
		set_on.call_deferred(true)

func _unhandled_key_input(event: InputEvent) -> void:
	var key := event as InputEventKey
	if key != null and key.pressed and not key.echo and key.keycode == KEY_F10:
		set_on(not on)
		world.messages.add_line("Ultra graphics on. F10 for normal." if on else "Normal graphics. F10 for ultra.")
		get_viewport().set_input_as_handled()

func set_on(value: bool) -> void:
	if value == on:
		return
	on = value
	var env: Environment = world._env
	var sun: DirectionalLight3D = world._sun
	var view := get_viewport()
	if on:
		_apply(env, _env_before, {
			"tonemap_mode": Environment.TONE_MAPPER_AGX, "tonemap_exposure": 1.15,
			"ssao_radius": 1.4, "ssao_intensity": 3.2,
			"ssil_enabled": true, "ssil_intensity": 0.7, "ssil_radius": 6.0,
			"ssr_enabled": true, "ssr_max_steps": 128,
			"sdfgi_enabled": true, "sdfgi_use_occlusion": true, "sdfgi_bounce_feedback": 0.3, "sdfgi_energy": 0.55,
			"glow_intensity": 1.0, "glow_bloom": 0.06, "glow_hdr_threshold": 0.9,
			"volumetric_fog_enabled": true, "volumetric_fog_density": 0.0065, "volumetric_fog_albedo": Color(0.55, 0.58, 0.78),
			"volumetric_fog_length": 90.0, "volumetric_fog_anisotropy": 0.55, "volumetric_fog_ambient_inject": 0.3,
			"volumetric_fog_sky_affect": 0.0,
			"adjustment_enabled": true, "adjustment_contrast": 1.14, "adjustment_saturation": 1.0,
		})
		_apply(sun, _sun_before, {
			"directional_shadow_mode": DirectionalLight3D.SHADOW_PARALLEL_4_SPLITS, "directional_shadow_max_distance": 110.0,
			"directional_shadow_blend_splits": true, "light_angular_distance": 1.2, "light_volumetric_fog_energy": 1.5,
			"shadow_contact_shadows_allow": true,
		})
		_puddle_before = _puddle.code
		_puddle.code = MIRROR
	else:
		_apply(env, {}, _env_before)
		_apply(sun, {}, _sun_before)
		_puddle.code = _puddle_before
		for lamp in _lamps:
			if is_instance_valid(lamp):
				lamp.shadow_enabled = false
		_lamps.clear()
	view.msaa_3d = Viewport.MSAA_2X if on else Viewport.MSAA_DISABLED
	view.scaling_3d_mode = Viewport.SCALING_3D_MODE_FSR if on else Viewport.SCALING_3D_MODE_BILINEAR
	view.scaling_3d_scale = 0.77 if on else 1.0
	view.use_debanding = on
	view.anisotropic_filtering_level = Viewport.ANISOTROPY_16X if on else Viewport.ANISOTROPY_4X
	view.positional_shadow_atlas_size = 4096 if on else 2048
	RenderingServer.directional_shadow_atlas_set_size(6144 if on else 4096, true)
	var soft := RenderingServer.SHADOW_QUALITY_SOFT_HIGH if on else RenderingServer.SHADOW_QUALITY_SOFT_LOW
	RenderingServer.directional_soft_shadow_filter_set_quality(soft)
	RenderingServer.positional_soft_shadow_filter_set_quality(soft)

func _apply(target: Object, keep: Dictionary, values: Dictionary) -> void:
	for property: String in values:
		keep[property] = target.get(property)
		target.set(property, values[property])

## Lamps come and go with the map, so which of them cast shadows is looked at again now and then.
func _process(delta: float) -> void:
	_until_lamps -= delta
	if not on or _until_lamps > 0.0:
		return
	_until_lamps = 0.7
	var eye: Vector3 = world.rig.global_position
	var near: Array = world.find_children("*", "OmniLight3D", true, false).filter(func(l: OmniLight3D) -> bool:
		return l.is_visible_in_tree() and l.global_position.distance_to(eye) < LAMP_REACH)
	near.sort_custom(func(a: OmniLight3D, b: OmniLight3D) -> bool:
		return a.global_position.distance_squared_to(eye) < b.global_position.distance_squared_to(eye))
	for lamp: OmniLight3D in near.slice(0, SHADOWED_LAMPS):
		if not lamp.shadow_enabled:
			lamp.shadow_enabled = true
			lamp.light_volumetric_fog_energy = 1.3
			_lamps.append(lamp)
