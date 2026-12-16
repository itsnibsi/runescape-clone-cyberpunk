shader_type spatial;
// A flat-coloured tree. Solid, except right up against the camera.

#include "res://models/near_fade.gdshaderinc"

uniform vec4 albedo : source_color = vec4(1.0);

void fragment() {
	ALBEDO = albedo.rgb;
	ROUGHNESS = 1.0;
	if (!IN_SHADOW_PASS && against_the_lens(VERTEX, FRAGCOORD.xy)) {
		discard;
	}
}
