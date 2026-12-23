// Small lights and marks of the wildlife (`wildlife.gd`): moths round a lamp, fireflies over the grass, rings on water.
// All are flat quads that move themselves; INSTANCE_CUSTOM is each one's seed (for a ring, x is when it began).
shader_type spatial;
render_mode unshaded, cull_disabled, blend_mix, depth_draw_never, shadows_disabled;

uniform int motion = 0; // 0 moth, 1 firefly, 2 ring on water
uniform vec4 colour : source_color = vec4(1.0);
uniform float glow = 1.0;
uniform float size = 0.1;
uniform float clock = 0.0;
uniform float steady = 0.0; // 1: fireflies do not blink
uniform vec3 player;
uniform vec2 fade = vec2(24.0, 31.0);

varying float seen;
varying float age;
varying float lit;

void vertex() {
	vec4 d = INSTANCE_CUSTOM;
	vec3 root = (MODEL_MATRIX * vec4(0.0, 0.0, 0.0, 1.0)).xyz;
	seen = 1.0 - smoothstep(fade.x, fade.y, distance(root.xz, player.xz));
	if (motion == 2) {
		age = (clock - d.x) / 1.6;
		float r = (0.12 + 0.9 * clamp(age, 0.0, 1.0)) * (0.7 + 0.6 * d.y);
		VERTEX = vec3(VERTEX.x * r, 0.0, VERTEX.y * r);
	} else {
		vec3 at;
		float t = TIME;
		if (motion == 0) {
			// Round and round the lamp, never quite the same way, bumping in and out.
			float a = t * (2.1 + d.x * 2.4) * (d.y > 0.5 ? 1.0 : -1.0) + d.z * TAU;
			float r = 0.28 + d.w * 0.42 + sin(t * 3.3 + d.x * 17.0) * 0.16;
			at = vec3(cos(a) * r, sin(t * 2.6 + d.z * 11.0) * 0.22 + sin(t * 7.1 + d.x * 5.0) * 0.07 + 0.02, sin(a) * r);
			// How far the wings are open, and how much of the lamp falls on them this near to it.
			age = abs(sin(t * 31.0 + d.x * 9.0)) * 0.75 + 0.25;
			lit = 1.0 - smoothstep(0.25, 0.85, length(at)) * 0.55;
		} else {
			at = vec3(sin(t * (0.23 + d.x * 0.2) + d.y * TAU) * 1.3 + sin(t * 0.61 + d.z * 9.0) * 0.4,
					0.35 + d.z * 0.9 + sin(t * (0.5 + d.y * 0.4) + d.x * 9.0) * 0.3,
					cos(t * (0.19 + d.z * 0.2) + d.w * TAU) * 1.3);
			float beat = sin(t * (1.1 + d.w * 0.9) + d.x * 29.0);
			age = mix(smoothstep(0.1, 0.75, beat), 0.7, steady);
		}
		// Face the camera.
		vec3 right = normalize(INV_VIEW_MATRIX[0].xyz);
		vec3 up = normalize(INV_VIEW_MATRIX[1].xyz);
		if (motion == 0) {
			// A moth is turned the way it is going.
			float a = t * (2.1 + d.x * 2.4) * (d.y > 0.5 ? 1.0 : -1.0) + d.z * TAU;
			vec3 going = vec3(-sin(a), cos(t * 2.6 + d.z * 11.0) * 0.4, cos(a)) * (d.y > 0.5 ? 1.0 : -1.0);
			vec2 h = normalize(vec2(dot(going, right), dot(going, up)) + vec2(0.0, 0.001));
			vec3 ahead = right * h.x + up * h.y;
			right = right * h.y - up * h.x;
			up = ahead;
		}
		vec3 world = root + at + (right * VERTEX.x + up * VERTEX.y) * size;
		MODELVIEW_MATRIX = VIEW_MATRIX;
		VERTEX = world;
	}
}

void fragment() {
	vec2 p = UV * 2.0 - 1.0;
	float r = length(p);
	float alpha;
	vec3 tint = colour.rgb;
	if (motion == 2) {
		float line = 1.0 - smoothstep(0.02, 0.14, abs(r - 0.82));
		float inner = 1.0 - smoothstep(0.02, 0.1, abs(r - 0.45));
		alpha = (line + inner * 0.5) * (age >= 0.0 && age < 1.0 ? 1.0 - age : 0.0);
	} else if (motion == 0) {
		// Two swept wings that close and open, and a darker body between them; head at the top.
		float u = abs(p.x) / age;
		float v = p.y - u * 0.4 + u * (1.0 - age) * 0.5;
		float wing = 1.0 - smoothstep(0.75, 1.0, length(vec2((u - 0.45) / 0.55, (v + 0.12) / (0.22 + 0.22 * u))));
		float body = 1.0 - smoothstep(0.7, 1.0, length(p / vec2(0.16, 0.6)));
		alpha = max(wing * 0.85, body);
		tint *= lit * mix(1.0, 0.5, body) * (0.75 + 0.25 * age);
	} else {
		alpha = (pow(max(1.0 - r, 0.0), 2.0) * 0.55 + (1.0 - smoothstep(0.14, 0.3, r))) * age;
	}
	ALBEDO = tint * glow;
	ALPHA = clamp(alpha * colour.a * seen, 0.0, 1.0);
}
