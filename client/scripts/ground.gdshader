// Land of one map square. Two one-texel-a-tile weight maps say what lies where: `weights` (R dirt, G gravel, B concrete,
// A grass) and `streets` (R asphalt, G paving). Earth gives way to earth in ragged patches; what people laid (concrete,
// asphalt, paving) lies on top with a cut edge and a kerb. The laid surfaces are drawn here (slabs, patches, cracks,
// seams), so they never repeat, and rain stands on them in puddles that mirror the lights. Water is a separate mesh with
// hard edges, because it blocks walking and its outline must be readable.
shader_type spatial;
#include "res://models/neon/materials/nk_common.gdshaderinc"

uniform sampler2D weights : filter_linear, repeat_disable;
uniform sampler2D streets : filter_linear, repeat_disable;
uniform sampler2D noise : filter_linear_mipmap, repeat_enable;
uniform sampler2D detail : filter_linear_mipmap_anisotropic, repeat_enable;  // the neon kit's: R grime, G scratches, B grain
uniform sampler2D dirt_color : source_color, filter_linear_mipmap_anisotropic, repeat_enable;
uniform sampler2D dirt_normal : hint_normal, filter_linear_mipmap_anisotropic, repeat_enable;
uniform sampler2D gravel_color : source_color, filter_linear_mipmap_anisotropic, repeat_enable;
uniform sampler2D gravel_normal : hint_normal, filter_linear_mipmap_anisotropic, repeat_enable;
uniform sampler2D grass_color : source_color, filter_linear_mipmap_anisotropic, repeat_enable;
uniform sampler2D grass_normal : hint_normal, filter_linear_mipmap_anisotropic, repeat_enable;
uniform vec3 dirt_tint : source_color;
uniform vec3 gravel_tint : source_color;
uniform vec3 grass_tint : source_color;
uniform float repeat_metres = 3.0;
// World x and z of the weight map's north-west corner.
uniform vec2 origin;
uniform float size = 64.0;

// West of this the grass is wheat country, straw coloured.
uniform float wheat_from = -272.0;

varying vec3 world;
varying vec3 up;

void vertex() {
	world = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	up = NORMAL;
}

// Slabs `across` metres wide: colour multiplier, seam (0 to 1) and a number a slab.
// `soft` is how much ground a pixel covers.
vec3 slabs(vec2 at, vec2 across, float shift, float gap, float soft) {
	vec2 p = at / across;
	p.x += mod(floor(p.y), 2.0) * shift;
	vec2 inside = fract(p);
	vec2 rim = min(inside, 1.0 - inside) * across;
	float own = nk_hash(floor(p) + 3.7);
	float seam = 1.0 - smoothstep(gap, gap + soft, min(rim.x, rim.y));
	return vec3(own, seam * clamp(gap * 6.0 / soft, 0.25, 1.0), nk_hash(floor(p) * 1.3 + 9.1));
}

// Rings from the drops landing in a puddle: how the surface leans.
vec2 ripples(vec2 at, float time) {
	vec2 lean = vec2(0.0);
	for (int i = 0; i < 2; i++) {
		vec2 p = at * (2.1 + float(i) * 0.9) + float(i) * 5.3;
		vec2 cell = floor(p);
		float own = nk_hash(cell);
		float age = fract(time * 1.1 + own);
		vec2 to = fract(p) - 0.5 - (vec2(nk_hash(cell + 1.7), nk_hash(cell + 8.3)) - 0.5) * 0.5;
		float far = length(to);
		float ring = sin((far - age * 0.5) * 42.0) * smoothstep(0.09, 0.0, abs(far - age * 0.5)) * (1.0 - age);
		lean += to / max(far, 0.01) * ring;
	}
	return lean;
}

void fragment() {
	vec2 at = world.xz;
	vec3 grit = texture(detail, at * 0.61).rgb;
	vec3 broad = texture(detail, at * 0.071).rgb;
	vec2 jitter = vec2(texture(noise, at * 0.11).r, texture(noise, at * 0.11 + vec2(0.37, 0.61)).r) - 0.5;
	vec4 w = texture(weights, (at - origin + jitter * 1.6) / size);
	// Sharpen the blend, with grain, so one earth gives way to the next in patches.
	float grain = texture(noise, at * 0.47).r - 0.5;
	vec3 earth = pow(max(w.rga + grain * 0.35 * step(vec3(0.01), w.rga), vec3(0.0)), vec3(3.0));
	float total = earth.x + earth.y + earth.z;
	earth = total > 0.0001 ? earth / total : vec3(1.0, 0.0, 0.0);

	vec2 uv = at / repeat_metres;
	// Each earth is read only where it lies. The gradients are taken out here, where every pixel has them.
	vec2 uv_x = dFdx(uv);
	vec2 uv_y = dFdy(uv);
	vec3 albedo = vec3(0.0);
	vec3 lie = vec3(0.0);
	if (earth.x > 0.0) {
		albedo += textureGrad(dirt_color, uv, uv_x, uv_y).rgb * dirt_tint * earth.x;
		lie += textureGrad(dirt_normal, uv, uv_x, uv_y).rgb * earth.x;
	}
	if (earth.y > 0.0) {
		albedo += textureGrad(gravel_color, uv, uv_x, uv_y).rgb * gravel_tint * earth.y;
		lie += textureGrad(gravel_normal, uv, uv_x, uv_y).rgb * earth.y;
	}
	if (earth.z > 0.0) {
		albedo += textureGrad(grass_color, uv, uv_x, uv_y).rgb * mix(grass_tint, vec3(0.60, 0.53, 0.32),
			smoothstep(wheat_from + 12.0, wheat_from - 12.0, world.x)) * earth.z;
		lie += textureGrad(grass_normal, uv, uv_x, uv_y).rgb * earth.z;
	}
	albedo *= mix(0.72, 1.12, texture(noise, at * 0.023).r);
	float rough = 0.95;
	// How well rain stands here.
	float holds = 0.42 * earth.x + 0.12 * earth.y + 0.05 * earth.z;

	// What was laid on top, with a crumbling but cut edge.
	vec2 cut = (at - origin + jitter * 0.22 + (grit.rb - 0.5) * 0.10) / size;
	float concrete = texture(weights, cut).b;
	vec2 street = texture(streets, cut).rg;
	float laid = concrete + street.r + street.g;
	float on = smoothstep(0.46, 0.54, laid);
	float soft = max(fwidth(at.x) + fwidth(at.y), 0.004);
	if (on > 0.0) {
		vec3 cover = vec3(0.0);
		float cracks = smoothstep(0.035, 0.0, abs(texture(noise, at * 0.19 + jitter * 0.05).r - 0.5)) * smoothstep(0.45, 0.7, broad.r);
		// Each covering is drawn only where some of it lies.
		vec3 poured = vec3(0.0);
		vec3 tar = vec3(0.0);
		vec3 paved = vec3(0.0);
		float steel = 0.0;
		if (concrete > 0.0) {
			// Concrete: big poured slabs, stained along the seams, some replaced.
			vec3 slab = slabs(at, vec2(3.0, 3.0), 0.0, 0.018, soft);
			poured = mix(vec3(0.075, 0.082, 0.086), vec3(0.125, 0.126, 0.122), slab.x);
			poured *= mix(1.0, 0.72, smoothstep(0.35, 0.75, broad.r)) * (0.86 + 0.28 * grit.b);
			poured *= 1.0 - 0.6 * slab.y;
		}
		if (street.r > 0.0) {
			// Asphalt: dark and fine, with squared-off patches of newer and older, and tar along the joints.
			vec3 patch_a = slabs(at + 1.3, vec2(4.6, 3.1), 0.41, 0.03, soft);
			float patched = step(0.72, patch_a.x);
			tar = vec3(0.036, 0.038, 0.043) * (0.72 + 0.6 * grit.b) * mix(1.0, 1.0 + 0.7 * (patch_a.z - 0.35), patched);
			tar *= mix(1.0, 0.6, patch_a.y * patched);
			tar = mix(tar, vec3(0.075, 0.074, 0.070), smoothstep(0.55, 0.85, broad.g) * 0.35);
		}
		if (street.g > 0.0) {
			// Paving: metre slabs in running bond, each its own shade, a few missing and a few swapped for steel plate.
			vec3 tile = slabs(at, vec2(1.0, 0.5), 0.5, 0.012, soft);
			paved = mix(vec3(0.075, 0.080, 0.088), vec3(0.135, 0.135, 0.135), tile.x);
			paved *= (0.82 + 0.34 * grit.b) * mix(1.0, 0.75, smoothstep(0.4, 0.8, broad.r));
			float gone = step(0.965, tile.z);
			paved = mix(paved, albedo * 0.7, gone);
			vec3 plate = slabs(at, vec2(2.0, 2.0), 0.0, 0.02, soft);
			steel = step(0.955, plate.z);
			float tread = step(0.72, abs(sin((at.x + at.y) * 21.0)) * step(0.5, fract((at.x - at.y) * 3.3)));
			paved = mix(paved * (1.0 - 0.7 * tile.y), vec3(0.085, 0.08, 0.078) * (1.0 + 0.5 * tread) * (1.0 - 0.7 * plate.y), steel);
		}
		float sum = max(laid, 0.001);
		cover = (poured * concrete + tar * street.r + paved * street.g) / sum;
		cover *= 1.0 - 0.65 * cracks * (1.0 - steel);
		// The kerb: where a street stops, and where asphalt meets what people walk on.
		float edge = smoothstep(0.40, 0.46, laid) * (1.0 - smoothstep(0.54, 0.62, laid));
		float road = street.r / sum;
		float kerb = smoothstep(0.36, 0.42, road) * (1.0 - smoothstep(0.52, 0.58, road)) * step(0.7, laid);
		float stones = slabs(at, vec2(1.2, 1.2), 0.0, 0.02, soft).y;
		cover = mix(cover, vec3(0.20, 0.195, 0.18) * (0.75 + 0.4 * grit.b) * (1.0 - 0.6 * stones), max(kerb, edge * 0.5));
		// Dirt drifts in from the sides.
		cover = mix(cover, albedo, 0.55 * smoothstep(0.62, 0.9, broad.r + grain * 0.4) * (1.0 - road * 0.6));
		albedo = mix(albedo, cover, on);
		lie = mix(lie, vec3(0.5 + (grit.r - 0.5) * 0.16, 0.5 + (grit.b - 0.5) * 0.16, 1.0), on);
		rough = mix(rough, mix(0.86, 0.72, road), on);
		holds = mix(holds, (0.62 * concrete + 0.95 * street.r + 0.7 * street.g) / sum, on);
	}

	// Mountains: bare rock where it is steep or high, in bands of strata, and snow lying on the tops.
	vec3 n = normalize(up);
	float wobble = texture(noise, at * 0.031).r - 0.5;
	float rock = max(1.0 - smoothstep(0.56, 0.76, n.y + wobble * 0.25), smoothstep(42.0, 64.0, world.y + wobble * 25.0));
	rock *= smoothstep(1.5, 6.0, world.y) * (1.0 - earth.y * (1.0 - step(n.y, 0.6)));
	if (rock > 0.0) {
		vec2 side = abs(n.x) > abs(n.z) ? vec2(world.z, world.y) : vec2(world.x, world.y);
		vec3 stone = texture(gravel_color, side / 9.0).rgb * vec3(0.62, 0.66, 0.70)
			* mix(0.68, 1.15, texture(noise, vec2(world.x * 0.004 + world.z * 0.003, world.y * 0.055 + wobble * 0.5)).r);
		albedo = mix(albedo, stone, rock);
		float snow = smoothstep(74.0, 90.0, world.y + wobble * 40.0) * smoothstep(0.22, 0.5, n.y);
		albedo = mix(albedo, vec3(0.70, 0.74, 0.8), snow);
	}

	// Rain: everything darkens and shines a little; on the flat it gathers in pools that mirror the street.
	float flat_here = smoothstep(0.965, 0.995, n.y) * (1.0 - rock);
	float hollow = texture(noise, at * 0.034 + 0.13).r * 0.78 + texture(noise, at * 0.12 + 0.4).r * 0.18 + grit.r * 0.04;
	float level = mix(0.86, 0.50, clamp(nk_wet * holds, 0.0, 1.0));
	float pool = smoothstep(level - 0.02, level + 0.05, hollow) * flat_here * step(0.02, holds * nk_wet);
	float damp = nk_wet * mix(0.35, 0.8, holds);
	albedo *= 1.0 - 0.42 * damp;
	rough = mix(rough, 0.34, damp * 0.75 * on);
	rough = mix(rough, 0.6, damp * 0.5 * (1.0 - on));
	albedo = mix(albedo, vec3(0.20, 0.23, 0.26), pool * 0.92);
	rough = mix(rough, 0.035, pool);
	vec3 lay = mix(lie, vec3(0.5, 0.5, 1.0), pool);
	if (nk_rain > 0.01 && pool > 0.05) {
		lay.xy += ripples(at, TIME) * 0.13 * nk_rain * pool;
	}
	ALBEDO = albedo;
	NORMAL_MAP = lay;
	ROUGHNESS = rough;
	SPECULAR = mix(0.4, 0.75, max(pool, damp * on));
	METALLIC = pool * 0.88;  // more mirror than water is, so a street seen from above still shows its lights
}
