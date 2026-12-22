shader_type spatial;
render_mode unshaded, blend_add, cull_disabled, depth_draw_never, shadows_disabled, fog_disabled;
// The soft edge of a light: halos round lamps, the pool on the ground under one, a cone of lit haze. COLOR is the light
// already scaled by its strength; UV runs across the quad and it fades out from the middle.
#include "nk_common.gdshaderinc"

varying vec3 tint;

void vertex() {
	tint = COLOR.rgb * COLOR.rgb;
}

void fragment() {
	float d = length(UV - 0.5) * 2.0;
	float soft = max(1.0 - d, 0.0);
	// Gone right in front of the lens, and in the far haze.
	float near = smoothstep(0.8, 3.0, -VERTEX.z) * (1.0 - smoothstep(60.0, 110.0, -VERTEX.z));
	ALBEDO = tint * soft * soft * near * (1.0 + 0.35 * nk_wet);
}
