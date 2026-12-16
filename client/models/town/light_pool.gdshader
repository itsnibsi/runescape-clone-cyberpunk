shader_type spatial;
// Lamplight on the ground without a lamp: a soft warm patch added on top. A real light costs; this does not.
render_mode unshaded, blend_add, depth_draw_never, fog_disabled;

void fragment() {
	float d = length(UV - 0.5) * 2.0;
	float fall = pow(clamp(1.0 - d, 0.0, 1.0), 2.2);
	ALBEDO = vec3(0.55, 0.25, 0.06) * fall;
}
