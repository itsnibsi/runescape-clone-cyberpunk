// The player's outline where something stands between them and the camera, so a tall street never loses you. Drawn over
// everything, and only where the picture's depth is nearer than the body.
shader_type spatial;
render_mode unshaded, depth_test_disabled, depth_draw_never, cull_back, shadows_disabled, fog_disabled;

uniform sampler2D depth : hint_depth_texture, filter_nearest;
uniform vec3 colour : source_color = vec3(1.0, 0.68, 0.32);

void fragment() {
	float raw = texture(depth, SCREEN_UV).r;
	vec4 there = INV_PROJECTION_MATRIX * vec4(SCREEN_UV * 2.0 - 1.0, raw, 1.0);
	float nearer = VERTEX.z * -1.0 - there.z / there.w * -1.0;
	if (nearer < 0.6) {
		discard;
	}
	float rim = pow(1.0 - abs(dot(normalize(NORMAL), normalize(VIEW))), 1.5);
	ALBEDO = colour;
	ALPHA = 0.16 + 0.6 * rim;
}
