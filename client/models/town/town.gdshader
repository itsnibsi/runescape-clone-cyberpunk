shader_type spatial;
// The market town kit: colour comes from the vertices. Solid, except right up against the camera.

#include "res://models/near_fade.gdshaderinc"

uniform float glow = 0.0;

void fragment() {
	vec3 paint = pow(COLOR.rgb, vec3(2.2));  // the kit's vertex colours arrive as sRGB
	ALBEDO = paint;
	ROUGHNESS = 0.88;
	EMISSION = paint * glow;
	if (!IN_SHADOW_PASS && against_the_lens(VERTEX, FRAGCOORD.xy)) {
		discard;
	}
}
