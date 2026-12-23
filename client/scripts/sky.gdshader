shader_type sky;
// Night over a drowned industrial country: a cold dark sky, low cloud lit from underneath by the City in the east, a
// last seam of dirty amber in the west, a few stars through the gaps, a hazed moon and, now and then, lightning far off
// inside the cloud. At and below the horizon it is `horizon_color`, so land fogged to that colour has no seam.
#include "res://models/neon/materials/nk_common.gdshaderinc"

uniform vec3 horizon_color : source_color = vec3(0.17, 0.215, 0.255);
uniform vec3 mid_color : source_color = vec3(0.075, 0.115, 0.165);
uniform vec3 top_color : source_color = vec3(0.022, 0.036, 0.065);
uniform vec3 cloud_color : source_color = vec3(0.10, 0.125, 0.155);
// What lights the cloud from below, and where: the City, and the seam of dusk opposite.
uniform vec3 city_color : source_color = vec3(0.86, 0.46, 0.30);
uniform vec3 city_dir = vec3(1.0, 0.0, 0.0);
uniform vec3 dusk_color : source_color = vec3(0.60, 0.42, 0.24);
uniform vec3 dusk_dir = vec3(-0.94, 0.0, 0.34);
// How strongly the two glows show, and how much of the sky is cloud: 1 is the open country's.
uniform float city_glow = 1.0;
uniform float dusk_glow = 1.0;
uniform float cloudy = 1.0;
uniform vec3 moon_dir = vec3(0.45, 0.52, -0.72);

float noise(vec2 p) {
	vec2 i = floor(p);
	vec2 f = fract(p);
	f = f * f * (3.0 - 2.0 * f);
	return mix(mix(nk_hash(i), nk_hash(i + vec2(1, 0)), f.x), mix(nk_hash(i + vec2(0, 1)), nk_hash(i + vec2(1, 1)), f.x), f.y);
}

float fbm(vec2 p) {
	float v = 0.0;
	float a = 0.5;
	for (int i = 0; i < 4; i++) {
		v += a * noise(p);
		p = p * 2.02 + 7.1;
		a *= 0.5;
	}
	return v;
}

void sky() {
	vec3 dir = normalize(EYEDIR);
	float e = max(dir.y, 0.0);
	vec3 col = mix(horizon_color, mid_color, smoothstep(0.0, 0.26, e));
	col = mix(col, top_color, smoothstep(0.18, 0.9, e));
	vec3 flat_dir = normalize(vec3(dir.x, 0.0001, dir.z));
	float to_city = max(dot(flat_dir, normalize(city_dir)), 0.0);
	float to_dusk = max(dot(flat_dir, normalize(dusk_dir)), 0.0);
	float low = smoothstep(0.0, 0.035, e) * exp(-e * 6.5);
	col += city_color * pow(to_city, 5.0) * low * 0.42 * city_glow;
	col += dusk_color * pow(to_dusk, 4.0) * smoothstep(0.0, 0.03, e) * exp(-e * mix(15.0, 7.0, clamp(dusk_glow - 1.0, 0.0, 1.0))) * 0.38 * dusk_glow;
	if (dir.y > 0.0) {
		vec2 cp = dir.xz / (dir.y + 0.14) * 0.62 + vec2(TIME * 0.007, TIME * 0.003);
		float thick = fbm(cp);
		float deep = fbm(cp * 1.9 + 4.0);
		float cover = smoothstep(0.36, 0.66, thick - (1.0 - cloudy) * 0.22);
		// Stars, only in the gaps.
		vec2 sp = dir.xz / (dir.y + 0.25) * 60.0;
		vec2 cell = floor(sp);
		float pin = smoothstep(0.22, 0.0, length(fract(sp) - 0.5)) * step(0.985, nk_hash(cell));
		col += vec3(0.75, 0.85, 1.0) * pin * (0.6 + 0.4 * sin(TIME * 2.0 + nk_hash(cell) * 40.0)) * smoothstep(0.15, 0.5, e) * (1.0 - cover);
		// The moon and its haze, behind the cloud.
		float m = max(dot(dir, normalize(moon_dir)), 0.0);
		col += vec3(0.72, 0.82, 0.95) * smoothstep(0.9991, 0.9995, m) * (1.0 - 0.8 * cover);
		col += vec3(0.16, 0.22, 0.32) * (pow(m, 240.0) * 0.7 + pow(m, 24.0) * 0.18);
		// The cloud itself: dark on top, its belly lit from the ground, torn at the edges.
		float belly = exp(-e * 2.6);
		vec3 cloud = cloud_color * (0.55 + 0.75 * deep);
		cloud += city_color * pow(to_city, 2.5) * belly * deep * 0.55 * city_glow;
		cloud += dusk_color * pow(to_dusk, 3.0) * belly * deep * 0.28 * dusk_glow;
		cloud += vec3(0.16, 0.22, 0.32) * pow(m, 40.0) * (1.0 - thick) * 1.2;
		// Lightning a long way off: a slow bloom inside the cloud, never a strobe, and none with flicker switched off.
		float slot = floor(TIME / 11.0);
		float age = fract(TIME / 11.0) * 11.0;
		vec2 where = normalize(vec2(nk_hash(vec2(slot, 2.0)) - 0.5, nk_hash(vec2(slot, 5.0)) - 0.5) + 0.001);
		float flash = smoothstep(0.0, 0.12, age) * exp(-age * 2.4) * step(0.45, nk_hash(vec2(slot, 9.0))) * nk_flicker;
		cloud += vec3(0.50, 0.62, 0.90) * flash * pow(max(dot(flat_dir.xz, where), 0.0), 9.0) * belly * deep * 1.3;
		col = mix(col, cloud, cover * smoothstep(0.0, 0.16, e) * 0.9);
	}
	COLOR = col;
}
