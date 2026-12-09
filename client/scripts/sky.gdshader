shader_type sky;
// Dusk after the sun has gone: a warm afterglow low in the west, deep blue above, stars, a small moon and slow
// clouds. Below the horizon it is the same colour as the horizon, so far land fogged to that colour has no seam.

uniform vec3 horizon_color : source_color = vec3(0.30, 0.18, 0.21);
uniform vec3 glow_color : source_color = vec3(0.62, 0.30, 0.22);
uniform vec3 mid_color : source_color = vec3(0.09, 0.09, 0.20);
uniform vec3 top_color : source_color = vec3(0.02, 0.03, 0.09);
uniform vec3 glow_dir = vec3(-0.75, 0.0, -0.66);
uniform vec3 moon_dir = vec3(0.45, 0.40, 0.80);
uniform vec3 cloud_color : source_color = vec3(0.17, 0.12, 0.17);

float hash(vec2 p) {
	p = fract(p * vec2(123.34, 456.21));
	p += dot(p, p + 45.32);
	return fract(p.x * p.y);
}

float noise(vec2 p) {
	vec2 i = floor(p);
	vec2 f = fract(p);
	f = f * f * (3.0 - 2.0 * f);
	return mix(mix(hash(i), hash(i + vec2(1, 0)), f.x), mix(hash(i + vec2(0, 1)), hash(i + vec2(1, 1)), f.x), f.y);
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
	// Colour up the sky: horizon, then a band of mid-blue, then the top.
	vec3 col = mix(horizon_color, mid_color, smoothstep(0.0, 0.22, e));
	col = mix(col, top_color, smoothstep(0.15, 0.85, e));
	// Afterglow, strongest where the sun went down.
	vec3 flat_dir = normalize(vec3(dir.x, 0.0, dir.z));
	float toward = max(dot(flat_dir, normalize(glow_dir)), 0.0);
	col += glow_color * pow(toward, 3.0) * exp(-e * 7.0) * 0.8;
	if (dir.y > 0.0) {
		// Stars, fading in with height, each twinkling on its own beat.
		vec2 sp = dir.xz / (dir.y + 0.25) * 60.0;
		vec2 cell = floor(sp);
		float star = step(0.985, hash(cell));
		vec2 at = fract(sp) - 0.5;
		float pin = smoothstep(0.22, 0.0, length(at));
		float twinkle = 0.6 + 0.4 * sin(TIME * (1.0 + hash(cell + 3.0) * 3.0) + hash(cell) * 6.28);
		col += vec3(0.85, 0.9, 1.0) * star * pin * twinkle * smoothstep(0.12, 0.5, e);
		// Clouds on a slowly sliding plane; the near-horizon ones catch the afterglow.
		vec2 cp = dir.xz / (dir.y + 0.12) * 0.55 + vec2(TIME * 0.006, TIME * 0.002);
		float c = smoothstep(0.50, 0.78, fbm(cp));
		float lit = pow(toward, 2.0) * exp(-e * 4.0);
		vec3 cloud = cloud_color + glow_color * lit * 1.1;
		col = mix(col, cloud, c * smoothstep(0.0, 0.18, e) * 0.85);
		// The moon.
		float m = dot(dir, normalize(moon_dir));
		col += vec3(0.70, 0.75, 0.85) * smoothstep(0.9993, 0.9996, m);
		col += vec3(0.12, 0.15, 0.22) * pow(max(m, 0.0), 220.0) * 0.5;
	}
	COLOR = col;
}
