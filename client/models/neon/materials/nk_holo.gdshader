shader_type spatial;
render_mode unshaded, blend_add, cull_disabled, depth_draw_never, shadows_disabled, fog_disabled;
// Light standing in the air: a cell of the sign atlas, drawn by addition, with scan lines, a slow shiver and a tear now
// and then.
#include "nk_common.gdshaderinc"

uniform sampler2D atlas : source_color, filter_linear_mipmap_anisotropic, repeat_disable;

varying flat vec3 how;
varying vec3 at;

void vertex() {
	how = COLOR.rgb;
	at = VERTEX;
	VERTEX.y += sin(TIME * 0.7 + how.g * 20.0) * 0.06;
}

void fragment() {
	float slot = floor(TIME * 9.0);
	float tear = step(0.965, nk_hash(vec2(slot, how.g * 31.0))) * nk_flicker;
	float band = step(0.7, nk_hash(vec2(floor(at.y * 3.0), slot)));
	vec2 uv = UV + vec2(tear * band * 0.012, 0.0);
	vec3 ink = texture(atlas, uv).rgb;
	float lines = 0.62 + 0.38 * sin(at.y * 95.0 - TIME * 5.0);
	float wash = 0.035 * smoothstep(0.93, 1.0, fract(at.y * 0.3 - TIME * 0.12)) * step(0.02, dot(textureLod(atlas, uv, 4.0).rgb, vec3(0.333)));
	float edge = clamp(abs(dot(NORMAL, VIEW)) * 1.6, 0.0, 1.0);
	ALBEDO = (ink * lines + wash * vec3(0.35, 0.75, 0.9)) * how.r * 4.0 * edge * mix(1.0, 0.8 + 0.2 * nk_stutter(how.g, TIME), nk_flicker);
}
