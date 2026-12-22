shader_type spatial;
render_mode cull_disabled;
// Standing wheat: the model's own vertex colours, bent by gusts that roll across the fields from the west. The bend
// grows with the square of the height, so the roots stay put.

void vertex() {
	vec3 at = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	float gust = 0.55 + 0.45 * sin(TIME * 0.45 - at.x * 0.045 + sin(at.z * 0.06) * 1.6);
	float sway = sin(TIME * 1.9 - at.x * 0.55 + at.z * 0.23) * 0.35 + 0.65;
	vec3 push = vec3(1.0, 0.0, 0.3) * gust * sway * VERTEX.y * VERTEX.y * 0.24;
	VERTEX += (vec4(push, 0.0) * MODEL_MATRIX).xyz;
}

void fragment() {
	vec3 straw = COLOR.rgb * COLOR.rgb;  // the kit stores the square roots of its colours
	ALBEDO = straw;
	BACKLIGHT = straw * 0.5;  // ears and straw let the low sun through
	ROUGHNESS = 0.95;
}
