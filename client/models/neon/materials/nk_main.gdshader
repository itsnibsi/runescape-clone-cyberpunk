shader_type spatial;
render_mode cull_back;
// Everything solid in the neon kit. Colour is the vertex colour; UV.x says what it is made of (sixteen classes, the
// numbers in tools/blender/neon/nk.py) and UV.y is a spare number: strength for a light, a seed for the rest. Patterns
// (brick, corrugation, panels, tiles) and wear are drawn in the model's own space, so nothing needs unwrapping and one
// material serves every model.
#include "nk_common.gdshaderinc"

uniform sampler2D detail : filter_linear_mipmap, repeat_enable;  // R broad grime, G streaks and scratches, B grain

varying vec3 at;
varying flat vec3 face;

// Per class: roughness, metallic, how much grime shows, how much the wear lightens.
const vec4 LOOK[16] = vec4[](
	vec4(0.92, 0.0, 0.55, 0.10), vec4(0.55, 0.15, 0.50, 0.30), vec4(0.42, 0.75, 0.45, 0.25), vec4(0.95, 0.25, 0.80, 0.20),
	vec4(0.45, 0.0, 0.30, 0.12), vec4(0.98, 0.0, 0.40, 0.10), vec4(0.08, 0.3, 0.12, 0.05), vec4(0.85, 0.0, 0.50, 0.18),
	vec4(0.90, 0.0, 0.50, 0.10), vec4(0.52, 0.55, 0.60, 0.25), vec4(0.60, 0.25, 0.50, 0.25), vec4(0.30, 0.0, 0.40, 0.10),
	vec4(0.5, 0.0, 0.0, 0.0), vec4(0.5, 0.0, 0.0, 0.0), vec4(0.5, 0.0, 0.0, 0.0), vec4(0.5, 0.0, 0.0, 0.0));

void vertex() {
	at = VERTEX;
	face = NORMAL;
}

void fragment() {
	int kind = int(UV.x * 16.0);
	float seed = UV.y;
	vec3 base = COLOR.rgb * COLOR.rgb;
	if (kind >= 12) {
		float power = seed * 8.0;
		if (kind == 13) {
			power *= nk_stutter(fract(dot(floor(at * 2.0), vec3(0.13, 0.37, 0.71))), TIME);
		} else if (kind == 14) {
			power *= mix(0.6, 0.08 + 0.92 * smoothstep(0.72, 0.8, fract(TIME * 0.55 + dot(floor(NODE_POSITION_WORLD), vec3(0.37, 0.0, 0.61)))), nk_flicker);
		} else if (kind == 15) {
			float row = floor(at.y * 26.0);
			power *= 0.35 + 0.65 * step(0.4, nk_hash(vec2(floor(at.x * 34.0 + at.z * 34.0), row + floor(TIME * 1.5))));
		}
		ALBEDO = base * 0.2;
		EMISSION = base * power;
		ROUGHNESS = 0.4;
	} else {
		// The flat face this pixel is on, seen square: across and up in metres.
		vec3 n = abs(face);
		vec2 flat_at = n.y > 0.7 ? at.xz : (n.x > n.z ? at.zy : at.xy);
		vec3 across = n.y > 0.7 ? vec3(1.0, 0.0, 0.0) : normalize(cross(vec3(0.0, 1.0, 0.0), face));
		vec4 look = LOOK[kind];
		vec3 broad = texture(detail, flat_at * 0.23 + seed * 3.7).rgb;
		vec3 fine = texture(detail, flat_at * 1.1 + seed).rgb;
		float streak = n.y > 0.7 ? broad.g : texture(detail, vec2(flat_at.x * 0.9 + seed, flat_at.y * 0.09)).g;
		float rough = look.x;
		float metal = look.y;
		vec3 colour = base;
		float tilt = 0.0;  // how far the surface leans along `across`
		float lean = 0.0;  // and up
		if (kind == 8) {
			vec2 b = flat_at / vec2(0.42, 0.16);
			b.x += mod(floor(b.y), 2.0) * 0.5;
			vec2 inside = fract(b);
			float mortar = max(step(inside.x, 0.05), step(inside.y, 0.12));
			float tone = nk_hash(floor(b) + seed * 9.0);
			colour *= mix(0.62 + 0.75 * tone, 0.55, mortar);
			colour *= mix(1.0, 0.55, step(0.93, tone));
		} else if (kind == 9) {
			float wave = flat_at.x * 6.2831 / 0.17;
			tilt = cos(wave) * 0.75;
			colour *= 0.86 + 0.18 * sin(wave);
			float sheet = floor(flat_at.x / 1.02);
			colour *= 0.82 + 0.3 * nk_hash(vec2(sheet, seed * 7.0 + floor(flat_at.y / 2.4)));
			colour *= 1.0 - 0.45 * step(fract(flat_at.y / 2.4), 0.018);
		} else if (kind == 10) {
			vec2 p = flat_at / vec2(1.25, 0.9);
			p.x += floor(p.y) * 0.37;
			vec2 inside = fract(p);
			vec2 rim = min(inside, 1.0 - inside) * vec2(1.25, 0.9);
			float seam = 1.0 - smoothstep(0.008, 0.022, min(rim.x, rim.y));
			float tone = nk_hash(floor(p) + seed * 5.0);
			colour *= (0.8 + 0.32 * tone) * (1.0 - 0.6 * seam);
			float rivet = 1.0 - smoothstep(0.012, 0.02, length(rim - vec2(0.07)));
			colour *= 1.0 + 0.7 * rivet;
			rough += (tone - 0.5) * 0.25;
		} else if (kind == 11) {
			vec2 t = fract(flat_at / 0.22);
			float grout = max(step(t.x, 0.06), step(t.y, 0.06));
			float tone = nk_hash(floor(flat_at / 0.22) + seed);
			colour *= mix(0.84 + 0.2 * tone, 0.35, grout);
			rough = mix(rough, 0.9, grout);
			colour *= mix(1.0, 0.3, step(0.97, tone));
		} else if (kind == 7) {
			float plank = floor(flat_at.y / 0.19);
			colour *= 0.72 + 0.5 * nk_hash(vec2(plank, seed * 11.0));
			colour *= 1.0 - 0.55 * step(fract(flat_at.y / 0.19), 0.07);
			colour *= 0.85 + 0.3 * texture(detail, vec2(flat_at.x * 0.12, flat_at.y * 1.9)).b;
		} else if (kind == 3) {
			colour = mix(colour, vec3(0.17, 0.062, 0.022), smoothstep(0.42, 0.7, broad.r));
			colour *= 0.7 + 0.6 * fine.b;
		}
		// Weather: broad patches, streaks running down, and rust where paint has let go.
		float dirt = look.z * smoothstep(0.35, 0.8, broad.r * 0.6 + streak * 0.55);
		colour *= 1.0 - 0.62 * dirt;
		if (kind == 1 || kind == 9 || kind == 10) {
			float bare = smoothstep(0.70, 0.76, broad.r + fine.r * 0.22 - 0.06 + 0.10 * streak);
			colour = mix(colour, vec3(0.115, 0.05, 0.026) * (0.7 + 0.6 * fine.b), bare * 0.85);
			rough = mix(rough, 0.95, bare);
			metal = mix(metal, 0.1, bare);
		}
		colour += look.w * 0.09 * smoothstep(0.6, 0.9, fine.g);
		colour *= 0.9 + 0.2 * fine.b;
		rough = clamp(rough + (fine.r - 0.5) * 0.25, 0.04, 1.0);
		lean = (fine.b - 0.5) * 0.10;
		// Rain: darker and shinier, most of all on what faces up.
		float up = clamp((INV_VIEW_MATRIX * vec4(NORMAL, 0.0)).y, 0.0, 1.0);
		float soak = nk_wet * (kind == 5 || kind == 0 || kind == 8 ? 0.9 : 0.55);
		colour *= 1.0 - 0.32 * soak * (0.45 + 0.55 * up);
		float film = nk_wet * mix(0.45, 0.9, up);
		rough = mix(rough, 0.14, film * smoothstep(0.25, 0.6, broad.b + 0.25 * up));
		ALBEDO = colour;
		ROUGHNESS = rough;
		METALLIC = metal;
		SPECULAR = 0.5;
		if (tilt != 0.0 || lean != 0.0) {
			vec3 side = normalize(MODEL_NORMAL_MATRIX * across);
			vec3 side_view = normalize((VIEW_MATRIX * vec4(side, 0.0)).xyz);
			vec3 up_view = cross(NORMAL, side_view);
			NORMAL = normalize(NORMAL + side_view * tilt * 0.55 + up_view * lean);
		}
	}
}
