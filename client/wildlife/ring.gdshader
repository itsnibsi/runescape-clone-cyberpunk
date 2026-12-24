// The ring left on open water by a fish or a drop (`wildlife.gd`): one thin line that spreads and is gone.
// Lit like the water round it, so that it is dim in the dark: nothing here must look like a thing to click, which
// the gathering spots (`spot_water.gdshader`) are. INSTANCE_CUSTOM.x is when it began, y how big.
shader_type spatial;
render_mode cull_disabled, blend_mix, depth_draw_never, shadows_disabled;

uniform vec4 colour : source_color = vec4(0.48, 0.60, 0.66, 0.6);
uniform float clock = 0.0;
uniform vec3 player;
uniform vec2 fade = vec2(24.0, 31.0);

varying float seen;
varying float age;

void vertex() {
	vec3 root = (MODEL_MATRIX * vec4(0.0, 0.0, 0.0, 1.0)).xyz;
	seen = 1.0 - smoothstep(fade.x, fade.y, distance(root.xz, player.xz));
	age = (clock - INSTANCE_CUSTOM.x) / 1.6;
	float r = (0.08 + 0.5 * clamp(age, 0.0, 1.0)) * (0.7 + 0.6 * INSTANCE_CUSTOM.y);
	VERTEX = vec3(VERTEX.x * r, 0.0, VERTEX.y * r);
	NORMAL = vec3(0.0, 1.0, 0.0);
}

void fragment() {
	float r = length(UV * 2.0 - 1.0);
	float line = 1.0 - smoothstep(0.01, 0.08, abs(r - 0.9));
	float left = age >= 0.0 && age < 1.0 ? 1.0 - age : 0.0;
	ALBEDO = colour.rgb;
	ROUGHNESS = 0.35;
	SPECULAR = 0.3;
	ALPHA = line * left * colour.a * seen;
}
