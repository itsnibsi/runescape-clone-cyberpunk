// A set's surfaces while someone walks in it: the same paint and light, but what stands between the camera and the
// walker is cut away, and the storeys over the line of sight are sliced off. Shadows are left whole.
shader_type spatial;
render_mode cull_back;

uniform sampler2D albedo_map : source_color, hint_default_white, filter_linear_mipmap_anisotropic, repeat_enable;
uniform sampler2D light_map : source_color, hint_default_white, filter_linear_mipmap, repeat_enable;
uniform vec4 tint : source_color = vec4(1.0);
uniform vec3 glow_colour : source_color = vec3(0.0);
uniform float glow = 0.0;
uniform float rough = 0.85;
/// The walker's chest, in the world.
uniform vec3 hero;
uniform bool cut = true;
/// How far round the line of sight the upper storeys go, in metres; 0 keeps them.
uniform float slice_radius = 0.0;

varying vec3 world;

void vertex() {
	world = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
}

void fragment() {
	ALBEDO = texture(albedo_map, UV).rgb * tint.rgb;
	ROUGHNESS = rough;
	EMISSION = glow_colour * texture(light_map, UV).rgb * glow;
	// The ground stays: everything else can get out of the way.
	if (cut && !IN_SHADOW_PASS && world.y > 0.35) {
		vec3 target = (VIEW_MATRIX * vec4(hero, 1.0)).xyz;
		float off = length(VERTEX.xy / max(-VERTEX.z, 0.1) - target.xy / max(-target.z, 0.1)) / 0.577;
		float noise = fract(52.9829189 * fract(dot(FRAGCOORD.xy, vec2(0.06711056, 0.00583715))));
		if (-VERTEX.z < -target.z - 1.2 && off < 0.42 + noise * 0.08) {
			discard;
		}
		if (slice_radius > 0.0 && world.y > hero.y + 2.4) {
			vec2 from = INV_VIEW_MATRIX[3].xz;
			vec2 line = hero.xz - from;
			float along = dot(world.xz - from, line) / max(dot(line, line), 0.001);
			if (along < 1.15 && distance(world.xz, from + line * clamp(along, 0.0, 1.0)) < slice_radius) {
				discard;
			}
		}
	}
}
