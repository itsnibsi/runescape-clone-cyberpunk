// A gathering spot: the water stirred up over one tile, with rings, bubbles and the shadows of what is under it.
// Everything moves here; the model (client/models/spots/) sets what this one place looks like.
shader_type spatial;
render_mode blend_mix, depth_draw_never, cull_back;

/** What has been stirred up: lighter than the water round it, so that the shadows show. */
uniform vec4 silt : source_color = vec4(0.20, 0.34, 0.30, 0.92);
uniform vec3 foam : source_color = vec3(0.55, 0.68, 0.68);
uniform vec3 fish : source_color = vec3(0.01, 0.02, 0.025);
/** Light coming up from below, for the places that have a reason. */
uniform vec3 under : source_color = vec3(0.0);
uniform int shadows : hint_range(0, 6) = 3;
/** Half a fish, and half as wide as it is. */
uniform float fish_length = 0.26;
uniform float fish_width = 0.078;
/** Radius of the round they swim, and how fast, in turns a second. */
uniform float orbit = 0.40;
uniform float swim = 0.12;
uniform float churn : hint_range(0.0, 1.0) = 0.5;
uniform float ring_rate = 0.42;
/** How sharp the rings are: still water hardly shows them. */
uniform float rings : hint_range(0.0, 1.0) = 0.8;
uniform float bubbles : hint_range(0.0, 1.0) = 0.6;
/** Metres the mesh is across. */
uniform float across = 2.1;
/** How far the body bends as it swims, and how many bends along it: an eel is all bend. */
uniform float bend = 0.55;
uniform float bends = 3.5;
/** A broad flat one with wings and a whip of a tail, in place of a fish. */
uniform bool ray = false;
/** Water running: metres a second, along x and z. */
uniform vec2 flow = vec2(0.0);
/** How dark the middle is, for water with no bottom. */
uniform float depth : hint_range(0.0, 1.0) = 0.0;
/** Ceiling lights lying under the surface, still on. */
uniform vec3 panels : source_color = vec3(0.0);

float hash(vec2 at) {
	// Without `sin`: its last bits differ from cell to cell, which showed as square seams in the noise.
	vec3 mixed = fract(at.xyx * 0.1031);
	mixed += dot(mixed, mixed.yzx + 33.33);
	return fract((mixed.x + mixed.y) * mixed.z);
}

float noise(vec2 at) {
	vec2 cell = floor(at);
	vec2 part = fract(at);
	part = part * part * (3.0 - 2.0 * part);
	return mix(mix(hash(cell), hash(cell + vec2(1.0, 0.0)), part.x),
			mix(hash(cell + vec2(0.0, 1.0)), hash(cell + vec2(1.0, 1.0)), part.x), part.y);
}

// How much of a fish's shadow covers `at`, its nose along +x.
float shape(vec2 at, float beat) {
	// The body bends further the nearer the tail. `along` runs from -1 at the tail to 1 at the nose.
	float along = at.x / fish_length;
	float across_ = at.y / fish_width + sin(along * bends + beat) * bend * smoothstep(0.3, -1.0, along);
	if (ray) {
		// A diamond of wings that beat, and a tail like a wire behind it.
		float flap = 1.0 + 0.14 * sin(beat * 0.45);
		// Wider than long, its wing tips swept back.
		float side = at.y / fish_width / flap;
		vec2 half_disc = vec2((along - 0.15 + side * side * 0.55) * 1.6, side);
		float disc = 1.0 - smoothstep(0.75, 1.05, mix(abs(half_disc.x) + abs(half_disc.y), length(half_disc), 0.6));
		float whip = (1.0 - smoothstep(0.05, 0.14, abs(across_ + sin(along * 4.0 + beat * 0.5) * 0.12)))
				* smoothstep(-2.0, -1.6, along) * step(along, -0.5);
		return max(disc, whip);
	}
	// Blunt at the nose, thinning to the root of the tail, which spreads again.
	float half_ = along > 0.0 ? sqrt(max(1.0 - along * along, 0.0)) : mix(1.0, 0.16, smoothstep(0.0, -0.9, along));
	float body = 1.0 - smoothstep(half_ * 0.7, half_ * 1.25 + 0.05, abs(across_));
	body *= smoothstep(-1.05, -0.85, along) * (1.0 - smoothstep(0.9, 1.1, along));
	float wide = smoothstep(-0.8, -1.35, along);
	float tail = (1.0 - smoothstep(wide * 0.85, wide * 0.85 + 0.25, abs(across_))) * smoothstep(-1.5, -1.3, along)
			* smoothstep(-0.75, -0.95, along);
	return max(body, tail);
}

void fragment() {
	vec2 at = (UV - 0.5) * across;
	float far = length(at);
	float wobble = (noise(at * 6.0 + vec2(TIME * 0.6, -TIME * 0.4)) - 0.5) * 0.06;
	float ragged = (noise(at * 3.2 + vec2(TIME * 0.12, TIME * 0.09)) - 0.5) * 0.34;
	float patch = smoothstep(0.98, 0.34, far + wobble * 3.0 + ragged);
	vec3 colour = silt.rgb * (0.75 + 0.5 * noise(at * 4.0 + vec2(-TIME * 0.25, TIME * 0.18)));
	float alpha = silt.a * patch;
	vec3 glow = under * patch * (0.7 + 0.3 * sin(TIME * 1.3 + far * 6.0));
	colour = mix(colour, vec3(0.004, 0.008, 0.012), depth * smoothstep(0.75, 0.05, far));

	vec2 running = at - flow * TIME;
	float speed = length(flow);
	float streak = 0.0;
	if (speed > 0.0) {
		vec2 way = flow / speed;
		vec2 lay = vec2(dot(running, way) * 2.2, dot(running, vec2(-way.y, way.x)) * 11.0);
		streak = smoothstep(0.66, 0.82, noise(lay)) * patch;
	}

	// Lights under the water swim a little with it.
	vec2 sway = at + vec2(noise(at * 3.0 + TIME * 0.5), noise(at * 3.0 - TIME * 0.4)) * 0.07;
	vec2 cell = abs(fract(sway / vec2(0.56, 0.44) + 0.5) - 0.5);
	float lamp = (1.0 - smoothstep(0.26, 0.32, cell.x)) * (1.0 - smoothstep(0.14, 0.20, cell.y)) * smoothstep(0.90, 0.40, far)
			* step(0.001, dot(panels, vec3(1.0)));
	float dead = step(0.25, hash(floor(sway / vec2(0.56, 0.44) + 0.5)));
	glow += panels * lamp * dead;
	colour = mix(colour, panels, lamp * dead * 0.7);
	alpha = max(alpha, lamp * dead * 0.9);

	float dark = 0.0;
	for (int i = 0; i < shadows; i++) {
		float way = i % 2 == 0 ? 1.0 : -1.0;
		float own = hash(vec2(float(i), 3.0));
		float turn = TIME * TAU * swim * way * (0.8 + 0.4 * own) + float(i) * 2.4;
		float out_ = orbit * (0.65 + 0.5 * own) + 0.07 * sin(TIME * 0.9 + float(i) * 4.0);
		vec2 centre = vec2(cos(turn), sin(turn)) * out_;
		vec2 ahead = vec2(-sin(turn), cos(turn)) * way;
		vec2 off = at - centre;
		dark = max(dark, shape(vec2(dot(off, ahead), dot(off, vec2(-ahead.y, ahead.x))), TIME * (4.0 + 40.0 * swim) + float(i)));
	}
	colour = mix(colour, fish, dark);
	alpha = max(alpha, dark * 0.9);
	glow *= 1.0 - dark;

	// Broken water in the middle.
	float speck = noise(at * 13.0 + vec2(TIME * 1.1, TIME * 0.7)) * noise(at * 9.0 - vec2(TIME * 0.8, TIME * 1.3));
	float broken = smoothstep(0.52 - churn * 0.22, 0.62 - churn * 0.15, speck) * smoothstep(0.62, 0.15, far) * step(0.01, churn);

	float ring = 0.0;
	for (int i = 0; i < 3; i++) {
		float age = fract(TIME * ring_rate + float(i) / 3.0);
		float reach = 0.10 + age * 0.72;
		ring += smoothstep(0.028, 0.006, abs(far - reach - 0.08 + wobble * 0.7)) * (1.0 - age) * rings;
	}

	float pop = 0.0;
	for (int i = 0; i < 6; i++) {
		float clock = TIME * (0.7 + 0.1 * float(i)) + float(i) * 0.37;
		float age = fract(clock);
		vec2 seed = vec2(float(i), floor(clock));
		vec2 centre = (vec2(hash(seed), hash(seed + 7.0)) - 0.5) * 0.8;
		float size = 0.015 + age * 0.04;
		pop += smoothstep(0.018, 0.004, abs(length(at - centre) - size)) * step(age, 0.6) * step(hash(seed + 3.0), bubbles);
	}

	float white = clamp(broken + ring + pop + streak * 0.6, 0.0, 1.0);
	white *= 1.0 - dark * 0.6;
	ALBEDO = mix(colour, foam, white);
	ALPHA = max(alpha, white * 0.95);
	// The night would swallow it otherwise; the white keeps a little light of its own.
	EMISSION = foam * white * 0.18 + silt.rgb * patch * (1.0 - dark) * 0.12 + fish * dark * 0.08 + glow;
	ROUGHNESS = mix(0.18, 0.7, white);
	SPECULAR = 0.4;
}
