extends Node
## Graphics quality: each effect has levels, and a preset is a level for every effect. Presentation only. Whatever a
## level does not say is put back to how the world was built, so any level can follow any other. `F10` flips to Ultra
## and back without touching what is saved.

## The rows of the Graphics page, in order. `cost` is measured (`docs/design/maps.md`).
const EFFECTS: Array[Dictionary] = [
	{"id": "bounce", "group": "Lighting", "title": "Bounced light", "levels": ["Off", "On"], "cost": "heavy",
		"about": "Lamps and windows light up the walls and street around them."},
	{"id": "lamp_shadows", "group": "Lighting", "title": "Lamp shadows", "levels": ["Off", "Few", "Many"], "cost": "",
		"about": "People and stalls throw shadows from the lamps nearest you. Few is some cost, Many is heavy."},
	{"id": "sun_shadows", "group": "Lighting", "title": "Sun shadows", "levels": ["Off", "Normal", "Soft"], "cost": "",
		"about": "The long shadows from the sky. Normal costs little. Soft reaches further, and is the heaviest setting here."},
	{"id": "ao", "group": "Lighting", "title": "Ambient occlusion", "levels": ["Off", "On", "Strong"], "cost": "light",
		"about": "Darkens corners, and the ground where things stand on it."},
	{"id": "air", "group": "Atmosphere", "title": "Light in the air", "levels": ["Off", "On"], "cost": "light",
		"about": "A thin haze that catches lamplight and rain."},
	{"id": "bloom", "group": "Atmosphere", "title": "Bloom", "levels": ["Off", "On", "Strong"], "cost": "light",
		"about": "Bright windows and bulbs glow past their edges."},
	{"id": "film", "group": "Atmosphere", "title": "Film colours", "levels": ["Off", "On"], "cost": "light",
		"about": "More contrast and gentler highlights, like a photograph."},
	{"id": "life", "group": "Atmosphere", "title": "Wildlife", "levels": ["Off", "Some", "All"], "cost": "light",
		"about": "Birds, small animals, moths and fireflies. They are only for looking at."},
	{"id": "puddles", "group": "Image", "title": "Reflective puddles", "levels": ["Off", "On"], "cost": "light",
		"about": "Standing water reflects what is around it."},
	{"id": "aa", "group": "Image", "title": "Anti-aliasing", "levels": ["Off", "2x", "4x"], "cost": "light",
		"about": "Smooths jagged edges."},
	{"id": "resolution", "group": "Image", "title": "Render resolution", "levels": ["50%", "67%", "77%", "100%"], "cost": "",
		"about": "Below 100% the world is drawn smaller and sharpened up. Faster, a little softer."},
]
const PRESETS := {
	"Low": {"life": 1, "bounce": 0, "lamp_shadows": 0, "sun_shadows": 0, "ao": 0, "air": 0, "bloom": 0, "film": 0, "puddles": 0, "aa": 0, "resolution": 2},
	"Medium": {"life": 2, "bounce": 0, "lamp_shadows": 0, "sun_shadows": 1, "ao": 0, "air": 0, "bloom": 1, "film": 0, "puddles": 0, "aa": 0, "resolution": 3},
	"High": {"life": 2, "bounce": 0, "lamp_shadows": 0, "sun_shadows": 1, "ao": 1, "air": 0, "bloom": 1, "film": 0, "puddles": 1, "aa": 1, "resolution": 3},
	"Ultra": {"life": 2, "bounce": 1, "lamp_shadows": 2, "sun_shadows": 2, "ao": 2, "air": 1, "bloom": 2, "film": 1, "puddles": 1, "aa": 1, "resolution": 2},
}
const DEFAULT_PRESET := "High"
const PHONE_PRESET := "Low"

## What a level changes about the environment and the sun. An empty or missing entry is "as built".
const ENV := {
	"bounce": [{}, {"ssil_enabled": true, "ssil_intensity": 0.7, "ssil_radius": 6.0, "sdfgi_enabled": true,
		"sdfgi_use_occlusion": true, "sdfgi_bounce_feedback": 0.3, "sdfgi_energy": 0.55}],
	"ao": [{"ssao_enabled": false}, {}, {"ssao_radius": 1.4, "ssao_intensity": 3.2}],
	"air": [{}, {"volumetric_fog_enabled": true, "volumetric_fog_density": 0.0065,
		"volumetric_fog_albedo": Color(0.55, 0.58, 0.78), "volumetric_fog_length": 90.0, "volumetric_fog_anisotropy": 0.55,
		"volumetric_fog_ambient_inject": 0.3, "volumetric_fog_sky_affect": 0.0}],
	"bloom": [{"glow_enabled": false}, {}, {"glow_intensity": 1.0, "glow_bloom": 0.06, "glow_hdr_threshold": 0.9}],
	"film": [{}, {"tonemap_mode": Environment.TONE_MAPPER_AGX, "tonemap_exposure": 1.15, "adjustment_enabled": true,
		"adjustment_contrast": 1.14}],
	"puddles": [{}, {"ssr_enabled": true, "ssr_max_steps": 64}],
}
const SUN := {
	"sun_shadows": [{"shadow_enabled": false}, {}, {"directional_shadow_mode": DirectionalLight3D.SHADOW_PARALLEL_4_SPLITS,
		"directional_shadow_max_distance": 110.0, "directional_shadow_blend_splits": true, "light_angular_distance": 1.2}],
}
const LAMPS := [0, 4, 14]
const LAMP_REACH := 34.0
const SCALES := [0.5, 0.67, 0.77, 1.0]
const MSAA := [Viewport.MSAA_DISABLED, Viewport.MSAA_2X, Viewport.MSAA_4X]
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

## Something other than the Graphics page changed what is shown (`F10`).
signal flipped(values: Dictionary)

var world: Node3D
## What is on screen now: effect id -> level.
var values: Dictionary = PRESETS[DEFAULT_PRESET].duplicate()
## What the player chose; `values` differs from it only while `F10` has flipped to something else.
var chosen: Dictionary = values.duplicate()

var _env: Environment
var _sun: DirectionalLight3D
var _env_built := {}
var _sun_built := {}
var _puddle: Shader = load("res://models/town/puddle.gdshader")
var _puddle_built := ""
var _lamps: Array[Light3D] = []  # the lamps whose shadows we switched on
var _until_lamps := 0.0
## Every lamp under `_known_root`, kept up to date as squares come and go: searching the whole world for them is a
## hitch of several milliseconds.
var _known := {}  # OmniLight3D -> true
var _known_root: Node

## Remember how the world was built. Call once, before any level is applied.
func attach(env: Environment, sun: DirectionalLight3D) -> void:
	_env = env
	_sun = sun
	for levels: Array in ENV.values():
		for level: Dictionary in levels:
			for property: String in level:
				_env_built[property] = env.get(property)
	for levels: Array in SUN.values():
		for level: Dictionary in levels:
			for property: String in level:
				_sun_built[property] = sun.get(property)
	_puddle_built = _puddle.code

## `saved` as a level for every effect, whatever a settings file said. `shadows` is the old on/off setting.
static func clean(saved: Dictionary) -> Dictionary:
	var out: Dictionary = PRESETS[PHONE_PRESET if OS.has_feature("mobile") else DEFAULT_PRESET].duplicate()
	if saved.get("shadows", true) is bool and not saved.get("shadows", true):
		out.sun_shadows = 0
	for effect: Dictionary in EFFECTS:
		var level: Variant = saved.get(effect.id)
		if level is int:
			out[effect.id] = clampi(level, 0, effect.levels.size() - 1)
	return out

## The preset these levels are, or "Custom".
static func preset_of(levels: Dictionary) -> String:
	for name: String in PRESETS:
		if PRESETS[name] == levels:
			return name
	return "Custom"

## Show these levels now and remember them as the player's choice.
func choose(levels: Dictionary) -> void:
	chosen = levels.duplicate()
	_show(levels)

func _show(levels: Dictionary) -> void:
	var before := values
	values = levels.duplicate()
	var env_now: Dictionary = _env_built.duplicate()
	for id: String in ENV:
		env_now.merge(ENV[id][values[id]], true)
	for property: String in env_now:
		if _env.get(property) != env_now[property]:
			_env.set(property, env_now[property])
	var sun_now: Dictionary = _sun_built.duplicate()
	sun_now.merge(SUN.sun_shadows[values.sun_shadows], true)
	for property: String in sun_now:
		if _sun.get(property) != sun_now[property]:
			_sun.set(property, sun_now[property])
	var code: String = MIRROR if values.puddles == 1 else _puddle_built
	if _puddle.code != code:
		_puddle.code = code
	var scale: float = SCALES[values.resolution]
	# Only what differs: setting a viewport to what it already is can still make the renderer rebuild its buffers.
	var view_now := {"msaa_3d": MSAA[values.aa], "scaling_3d_scale": scale, "use_debanding": values.film == 1,
		"scaling_3d_mode": Viewport.SCALING_3D_MODE_FSR if scale < 1.0 and not OS.has_feature("mobile") else Viewport.SCALING_3D_MODE_BILINEAR}
	var view := get_viewport()
	for property: String in view_now:
		if view.get(property) != view_now[property]:
			view.set(property, view_now[property])
	var soft: bool = values.sun_shadows == 2
	if soft != (before.get("sun_shadows", 1) == 2):
		RenderingServer.directional_shadow_atlas_set_size(6144 if soft else 4096, true)
		var filter := RenderingServer.SHADOW_QUALITY_SOFT_HIGH if soft else RenderingServer.SHADOW_QUALITY_SOFT_LOW
		RenderingServer.directional_soft_shadow_filter_set_quality(filter)
	_until_lamps = 0.0

## To Ultra and back. With Ultra as the choice, the way back is High.
func flip() -> void:
	var other: Dictionary = chosen if values != chosen else PRESETS["Ultra" if preset_of(chosen) != "Ultra" else "High"]
	_show(other)
	flipped.emit(values)

func _unhandled_key_input(event: InputEvent) -> void:
	var key := event as InputEventKey
	if key != null and key.pressed and not key.echo and key.keycode == KEY_F10:
		flip()
		world.messages.add_line("Graphics: %s. F10 to switch." % preset_of(values))
		get_viewport().set_input_as_handled()

## Lamps come and go with the map and with where you walk, so which of them cast shadows is looked at again now and then.
func _process(delta: float) -> void:
	_until_lamps -= delta
	if _until_lamps > 0.0 or world == null:
		return
	_until_lamps = 0.7
	choose_lamps(world, world.rig.global_position)

## Shadows on for the nearest lamps under `root`, as many as the level allows, and off again for those we had lit before.
func choose_lamps(root: Node, eye: Vector3) -> void:
	var most: int = LAMPS[values.lamp_shadows]
	_lamps.assign(_lamps.filter(func(l: Variant) -> bool: return is_instance_valid(l)))
	var near: Array = []
	if most > 0:
		near = _lights_under(root).filter(func(l: OmniLight3D) -> bool:
			# One that was built with a shadow keeps it and is none of ours.
			return (not l.shadow_enabled or l in _lamps) and l.is_inside_tree() and l.is_visible_in_tree() and l.global_position.distance_to(eye) < LAMP_REACH)
		near.sort_custom(func(a: OmniLight3D, b: OmniLight3D) -> bool:
			return a.global_position.distance_squared_to(eye) < b.global_position.distance_squared_to(eye))
		near = near.slice(0, most)
	for lamp: Light3D in _lamps:
		if lamp not in near:
			lamp.shadow_enabled = false
	_lamps.assign(near)
	for lamp: Light3D in _lamps:
		lamp.shadow_enabled = true

func _lights_under(root: Node) -> Array:
	if root != _known_root:
		_known_root = root
		_known.clear()
		for light: Node in root.find_children("*", "OmniLight3D", true, false):
			_known[light] = true
		var tree := root.get_tree()
		if not tree.node_added.is_connected(_on_node_added):
			tree.node_added.connect(_on_node_added)
	for light: Variant in _known.keys():
		if not is_instance_valid(light):
			_known.erase(light)
	return _known.keys()

func _on_node_added(node: Node) -> void:
	if node is OmniLight3D and is_instance_valid(_known_root) and _known_root.is_ancestor_of(node):
		_known[node] = true
