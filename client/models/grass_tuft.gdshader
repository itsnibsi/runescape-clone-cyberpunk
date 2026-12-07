// Dry grass: darker at the root, swaying a little at the tip.
shader_type spatial;
render_mode cull_disabled;

varying float tip;

void vertex() {
	tip = clamp(VERTEX.y / 0.45, 0.0, 1.0);
	vec3 world = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	VERTEX.x += sin(TIME * 1.6 + world.x * 1.7 + world.z * 1.3) * 0.05 * tip;
}

void fragment() {
	ALBEDO = mix(vec3(0.05, 0.06, 0.025), vec3(0.36, 0.31, 0.13), tip);
	ROUGHNESS = 1.0;
	NORMAL = (VIEW_MATRIX * vec4(0.0, 1.0, 0.0, 0.0)).xyz;
}
