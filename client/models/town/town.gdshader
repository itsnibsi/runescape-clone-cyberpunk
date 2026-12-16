shader_type spatial;
// The market town kit: colour comes from the vertices. Solid, except right up against the camera.

#include "res://models/near_fade.gdshaderinc"

uniform float glow = 0.0;

void fragment() {
	// The kit's vertex colours arrive as sRGB. MSAA can extrapolate a dark one below zero at an edge, and pow() of that
	// is NaN, which bloom smears into a white flash.
	vec3 paint = pow(max(COLOR.rgb, vec3(0.0)), vec3(2.2));
	ALBEDO = paint;
	ROUGHNESS = 0.88;
	EMISSION = paint * glow;
	if (!IN_SHADOW_PASS && against_the_lens(VERTEX, FRAGCOORD.xy)) {
		discard;
	}
}
