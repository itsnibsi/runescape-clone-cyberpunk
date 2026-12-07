// Diamond wire mesh with holes, for fence panels.
shader_type spatial;
render_mode cull_disabled;

varying vec3 local;

void vertex() {
	local = VERTEX;
}

void fragment() {
	vec2 p = vec2(local.x + local.y, local.x - local.y) * 7.0;
	vec2 d = abs(fract(p) - 0.5);
	float wire = step(0.42, max(d.x, d.y));
	ALBEDO = vec3(0.27, 0.25, 0.22);
	METALLIC = 0.7;
	ROUGHNESS = 0.55;
	ALPHA = wire;
	ALPHA_SCISSOR_THRESHOLD = 0.5;
}
