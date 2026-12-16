shader_type spatial;
// A tree, coloured by its vertices. Solid, except right up against the camera.

#include "res://models/near_fade.gdshaderinc"

void fragment() {
	ALBEDO = COLOR.rgb;
	ROUGHNESS = 1.0;
	if (!IN_SHADOW_PASS && against_the_lens(VERTEX, FRAGCOORD.xy)) {
		discard;
	}
}
