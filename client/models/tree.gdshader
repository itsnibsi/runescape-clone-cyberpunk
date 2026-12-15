shader_type spatial;
// A flat-coloured tree that opens a dithered hole where it stands between the camera and the player or their enemy.
// The two points are set each frame by `scripts/see_through.gd`: xyz in the world, w how open the hole is (0 to 1).

uniform vec4 albedo : source_color = vec4(1.0);

global uniform vec4 see_through_self;
global uniform vec4 see_through_target;

const float RADIUS = 1.7;  // metres, at the point itself; narrower towards the camera, so it is round on screen
const float MOST = 0.85;   // how much of the tree goes at the middle of the hole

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
	float radius = RADIUS * depth / length_to;
	float off = length(at - eye - along * depth);
	float in_front = 1.0 - smoothstep(length_to + 0.2, length_to + 0.9, depth);
	return (1.0 - smoothstep(radius * 0.6, radius, off)) * in_front * focus.w;
}

void fragment() {
	ALBEDO = albedo.rgb;
	ROUGHNESS = 1.0;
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
