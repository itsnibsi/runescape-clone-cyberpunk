shader_type spatial;
// Standing water on the street: an irregular dark patch that catches the light. Drawn on a flat quad.
render_mode blend_mix, depth_draw_never;

float hash(vec2 p) {
	return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453);
}

float noise(vec2 p) {
	vec2 i = floor(p);
	vec2 f = fract(p);
	f = f * f * (3.0 - 2.0 * f);
	return mix(mix(hash(i), hash(i + vec2(1.0, 0.0)), f.x), mix(hash(i + vec2(0.0, 1.0)), hash(i + vec2(1.0)), f.x), f.y);
}

varying vec3 at;

void vertex() {
	at = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
}

void fragment() {
	float ragged = noise(at.xz * 1.7) * 0.34 + noise(at.xz * 4.3) * 0.14;
	float shape = 1.0 - smoothstep(0.2, 0.33, length(UV - 0.5) + ragged - 0.16);
	ALBEDO = vec3(0.03, 0.027, 0.038);
	ROUGHNESS = 0.22;
	SPECULAR = 0.6;
	ALPHA = shape * 0.9;
}
