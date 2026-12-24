// Steam off warm water: a card that always faces the camera, with slow noise climbing it.
shader_type spatial;
render_mode blend_mix, depth_draw_never, unshaded, shadows_disabled;

uniform vec3 colour : source_color = vec3(0.45, 0.52, 0.55);
uniform float thick : hint_range(0.0, 1.0) = 0.3;

float hash(vec2 at) {
	vec3 mixed = fract(at.xyx * 0.1031);
	mixed += dot(mixed, mixed.yzx + 33.33);
	return fract((mixed.x + mixed.y) * mixed.z);
}

float noise(vec2 at) {
	vec2 cell = floor(at);
	vec2 part = fract(at);
	part = part * part * (3.0 - 2.0 * part);
	return mix(mix(hash(cell), hash(cell + vec2(1.0, 0.0)), part.x),
			mix(hash(cell + vec2(0.0, 1.0)), hash(cell + vec2(1.0, 1.0)), part.x), part.y);
}

void vertex() {
	MODELVIEW_MATRIX = VIEW_MATRIX * mat4(INV_VIEW_MATRIX[0], vec4(0.0, 1.0, 0.0, 0.0),
			vec4(normalize(cross(INV_VIEW_MATRIX[0].xyz, vec3(0.0, 1.0, 0.0))), 0.0), MODEL_MATRIX[3]);
}

void fragment() {
	// Each card its own steam.
	float own = fract(NODE_POSITION_WORLD.x * 1.7 + NODE_POSITION_WORLD.z * 2.3);
	vec2 at = vec2(UV.x * 2.5 + own * 9.0, UV.y * 2.0 + TIME * 0.28);
	float cloud = noise(at) * 0.65 + noise(at * 2.3 + vec2(0.0, TIME * 0.2)) * 0.35;
	float edge = smoothstep(0.5, 0.1, abs(UV.x - 0.5)) * smoothstep(0.0, 0.45, UV.y) * smoothstep(1.0, 0.7, UV.y);
	ALBEDO = colour;
	ALPHA = smoothstep(0.35, 0.8, cloud) * edge * thick;
}
