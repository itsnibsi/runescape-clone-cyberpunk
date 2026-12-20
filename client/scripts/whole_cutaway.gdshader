// A set's surfaces while someone walks in it: the same paint and light, but anything in the way of the walker is lowered
// to its street level (`walk.gd` says how far, a whole object at a time), and what still hides them gets a hole.
// Shadows are left whole.
shader_type spatial;
render_mode cull_disabled;

uniform sampler2D albedo_map : source_color, hint_default_white, filter_linear_mipmap_anisotropic, repeat_enable;
uniform sampler2D light_map : source_color, hint_default_white, filter_linear_mipmap, repeat_enable;
uniform vec4 tint : source_color = vec4(1.0);
uniform vec3 glow_colour : source_color = vec3(0.0);
uniform float glow = 0.0;
uniform float rough = 0.85;
/// The walker's chest, in the world.
uniform vec3 hero;
uniform bool cut = true;
/// Nothing of this object is drawn above this height; far above the roof when it is out of the way.
instance uniform float cut_height = 1000.0;
/// The object's own top, so the edge is only drawn where something was really taken off.
instance uniform float whole_height = 1000.0;

varying vec3 world;
varying float upward;

void vertex() {
	world = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	upward = normalize(mat3(MODEL_MATRIX) * NORMAL).y;
}

void fragment() {
	bool lowered = cut && !IN_SHADOW_PASS && cut_height < 999.0;
	if (lowered && world.y > cut_height) {
		discard;
	}
	// The inside of a wall is only ever seen through a cut: without one it is not there.
	if (!lowered && !IN_SHADOW_PASS && !FRONT_FACING) {
		discard;
	}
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
	}
	if (lowered) {
		if (!FRONT_FACING) {
			// Looking into a cut wall: a flat dark section, like a drawing.
			ALBEDO = vec3(0.0);
			EMISSION = vec3(0.012, 0.015, 0.02);
			ROUGHNESS = 1.0;
		} else if (cut_height < whole_height - 0.3 && world.y > 3.9) {
			if (upward < 0.5 && world.y > cut_height - 0.1) {
				EMISSION = vec3(0.3, 0.2, 0.08);  // a thin lit edge round what is left
			} else if (upward > 0.5) {
				ALBEDO *= 0.45;  // the stump's top sits back, so the street reads first
				EMISSION *= 0.3;
			}
		}
	}
}
