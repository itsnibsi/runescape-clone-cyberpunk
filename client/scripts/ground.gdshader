// Land of one map square: up to four surfaces blended by a one-texel-per-tile weight map (R dirt, G gravel,
// B concrete, A grass). The lookup is jittered by noise so borders are ragged instead of ruled. Water is a separate
// mesh with hard edges, because it blocks walking and its outline must be readable.
shader_type spatial;

uniform sampler2D weights : filter_linear, repeat_disable;
uniform sampler2D noise : filter_linear_mipmap, repeat_enable;
uniform sampler2D dirt_color : source_color, filter_linear_mipmap_anisotropic, repeat_enable;
uniform sampler2D dirt_normal : hint_normal, filter_linear_mipmap_anisotropic, repeat_enable;
uniform sampler2D gravel_color : source_color, filter_linear_mipmap_anisotropic, repeat_enable;
uniform sampler2D gravel_normal : hint_normal, filter_linear_mipmap_anisotropic, repeat_enable;
uniform sampler2D concrete_color : source_color, filter_linear_mipmap_anisotropic, repeat_enable;
uniform sampler2D concrete_normal : hint_normal, filter_linear_mipmap_anisotropic, repeat_enable;
uniform sampler2D grass_color : source_color, filter_linear_mipmap_anisotropic, repeat_enable;
uniform sampler2D grass_normal : hint_normal, filter_linear_mipmap_anisotropic, repeat_enable;
uniform vec3 dirt_tint : source_color;
uniform vec3 gravel_tint : source_color;
uniform vec3 concrete_tint : source_color;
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

void fragment() {
	vec2 jitter = vec2(texture(noise, world.xz * 0.11).r, texture(noise, world.xz * 0.11 + vec2(0.37, 0.61)).r) - 0.5;
	vec4 w = texture(weights, (world.xz - origin + jitter * 1.6) / size);
	// Sharpen the blend, with grain, so one surface gives way to the next in patches.
	float grain = texture(noise, world.xz * 0.47).r - 0.5;
	w = pow(max(w + grain * 0.35 * step(vec4(0.01), w), vec4(0.0)), vec4(3.0));
	float total = w.r + w.g + w.b + w.a;
	w = total > 0.0001 ? w / total : vec4(1.0, 0.0, 0.0, 0.0);

	vec2 uv = world.xz / repeat_metres;
	vec3 albedo = texture(dirt_color, uv).rgb * dirt_tint * w.r
		+ texture(gravel_color, uv).rgb * gravel_tint * w.g
		+ texture(concrete_color, uv).rgb * concrete_tint * w.b
		+ texture(grass_color, uv).rgb * mix(grass_tint, vec3(1.55, 1.18, 0.42),
			smoothstep(wheat_from + 12.0, wheat_from - 12.0, world.x)) * w.a;
	// Mountains: bare rock where it is steep or high, in bands of strata, and snow lying on the tops.
	vec3 n = normalize(up);
	float wobble = texture(noise, world.xz * 0.031).r - 0.5;
	vec2 side = abs(n.x) > abs(n.z) ? vec2(world.z, world.y) : vec2(world.x, world.y);
	vec3 stone = texture(gravel_color, side / 9.0).rgb * vec3(0.78, 0.76, 0.76)
		* mix(0.68, 1.15, texture(noise, vec2(world.x * 0.004 + world.z * 0.003, world.y * 0.055 + wobble * 0.5)).r);
	float rock = max(1.0 - smoothstep(0.56, 0.76, n.y + wobble * 0.25), smoothstep(42.0, 64.0, world.y + wobble * 25.0));
	rock *= smoothstep(1.5, 6.0, world.y) * (1.0 - w.g * (1.0 - step(n.y, 0.6)));
	albedo = mix(albedo, stone, rock);
	float snow = smoothstep(74.0, 90.0, world.y + wobble * 40.0) * smoothstep(0.22, 0.5, n.y);
	albedo = mix(albedo, vec3(0.78, 0.76, 0.8), snow);
	// Broad darker and lighter patches hide the repeat.
	float patches = texture(noise, world.xz * 0.023).r;
	ALBEDO = albedo * mix(0.72, 1.12, patches);
	NORMAL_MAP = texture(dirt_normal, uv).rgb * w.r + texture(gravel_normal, uv).rgb * w.g
		+ texture(concrete_normal, uv).rgb * w.b + texture(grass_normal, uv).rgb * w.a;
	ROUGHNESS = 0.95;
}
