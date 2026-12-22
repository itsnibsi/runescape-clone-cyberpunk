shader_type spatial;
// Signs, screens and posters, cut from one atlas. COLOR.r is the power (over 4), COLOR.g a seed, COLOR.b what it does:
// 1 steady, 0.75 flickers, 0.5 runs along (the cell must join itself), 0.25 a screen that rolls. Power 0 is paint: no
// light, and black is cut away.
#include "nk_common.gdshaderinc"

uniform sampler2D atlas : source_color, filter_linear_mipmap_anisotropic, repeat_disable;

varying flat vec3 how;

void vertex() {
	how = COLOR.rgb;
}

void fragment() {
	vec2 uv = UV;
	float power = how.r * 4.0;
	float seed = how.g;
	if (how.b < 0.6 && how.b > 0.4) {
		// The running lines are 1020 texels wide and start at texel 0 or 1024 of 2048.
		float start = floor(uv.x * 2.0) * 0.5;
		float wide = 1020.0 / 2048.0;
		uv.x = start + fract((uv.x - start) / wide + TIME * 0.035) * wide;
	}
	vec3 ink = textureGrad(atlas, uv, dFdx(UV), dFdy(UV)).rgb;
	if (power < 0.01) {
		if (dot(ink, vec3(0.333)) < 0.02) {
			discard;
		}
		ALBEDO = ink * 0.8;
		ROUGHNESS = 0.9;
	} else {
		if (how.b > 0.6 && how.b < 0.9) {
			power *= nk_stutter(seed, TIME);
		} else if (how.b < 0.4) {
			float roll = fract(UV.y * 9.0 - TIME * 0.4 + seed);
			power *= 0.85 + 0.25 * smoothstep(0.0, 0.1, roll) * smoothstep(0.35, 0.1, roll) * nk_flicker;
			power *= 0.9 + 0.1 * step(0.5, fract(UV.y * 380.0));
		}
		ALBEDO = ink * 0.15;
		EMISSION = ink * power * 1.25;
		ROUGHNESS = 0.25;
	}
}
