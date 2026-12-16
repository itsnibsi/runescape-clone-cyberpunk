shader_type spatial;
// The market town kit: colour comes from the vertices. A building opens a dithered hole where it stands between the
// camera and the player or their enemy, like the trees do (the points are set by `scripts/see_through.gd`).

uniform float glow = 0.0;

global uniform vec4 see_through_self;
global uniform vec4 see_through_target;

const float RADIUS = 4.2;
// With the camera tipped low a house fills the screen, so the hole grows as the view flattens.
const float LOW_RADIUS = 9.0;
const float MOST = 0.88;

float hole(vec3 at, vec3 eye, vec4 focus) {
	if (focus.w <= 0.0) {
		return 0.0;
	}
	vec3 line = focus.xyz - eye;
	float length_to = length(line);
	vec3 along = line / length_to;
	float depth = dot(at - eye, along);
	if (depth <= 0.0) {
		return 0.0;
	}
	float wide = mix(LOW_RADIUS, RADIUS, smoothstep(0.35, 0.58, -along.y));
	float radius = wide * depth / length_to;
	float off = length(at - eye - along * depth);
	float in_front = 1.0 - smoothstep(length_to - 0.2, length_to + 0.6, depth);
	return (1.0 - smoothstep(radius * 0.65, radius, off)) * in_front * focus.w;
}

void fragment() {
	vec3 paint = pow(COLOR.rgb, vec3(2.2));  // the kit's vertex colours arrive as sRGB
	ALBEDO = paint;
	ROUGHNESS = 0.88;
	EMISSION = paint * glow;
	if (!IN_SHADOW_PASS) {
		vec3 at = (INV_VIEW_MATRIX * vec4(VERTEX, 1.0)).xyz;
		float open = MOST * max(hole(at, CAMERA_POSITION_WORLD, see_through_self),
				hole(at, CAMERA_POSITION_WORLD, see_through_target));
		float noise = fract(52.9829189 * fract(dot(FRAGCOORD.xy, vec2(0.06711056, 0.00583715))));
		if (noise < open) {
			discard;
		}
	}
}
