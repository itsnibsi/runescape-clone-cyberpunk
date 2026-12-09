shader_type spatial;
render_mode unshaded, depth_test_disabled, cull_disabled;
// A bar that always faces the camera, drawn in one piece so its fill cannot drift from its frame.
uniform float fill : hint_range(0.0, 1.0) = 1.0;

void vertex() {
	// Face the camera, keeping the position but ignoring the node's own turn and scale.
	MODELVIEW_MATRIX = VIEW_MATRIX * mat4(INV_VIEW_MATRIX[0], INV_VIEW_MATRIX[1], INV_VIEW_MATRIX[2], MODEL_MATRIX[3]);
}

void fragment() {
	vec2 edge = vec2(0.025, 0.22);
	bool frame = UV.x < edge.x || UV.x > 1.0 - edge.x || UV.y < edge.y || UV.y > 1.0 - edge.y;
	float along = (UV.x - edge.x) / (1.0 - 2.0 * edge.x);
	vec3 colour = mix(vec3(0.78, 0.18, 0.12), vec3(0.32, 0.72, 0.22), fill);
	if (frame) {
		ALBEDO = vec3(0.03, 0.03, 0.035);
		ALPHA = 0.9;
	} else if (along <= fill) {
		ALBEDO = colour;
		ALPHA = 1.0;
	} else {
		ALBEDO = vec3(0.12, 0.12, 0.13);
		ALPHA = 0.85;
	}
}
