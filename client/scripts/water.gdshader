// Still, murky water with slow ripples, and a shore. The mesh covers the water tiles and the land tiles touching them;
// `shore` has one texel a tile (255 = water), and the fragment measures its distance to the nearest tile of the other
// kind. That signed distance, roughened by noise and a slow lap, places the waterline: shallows and a thin broken line
// of foam on the water side, a darker wet band that fades out on the bank.
shader_type spatial;

uniform sampler2D noise : filter_linear_mipmap, repeat_enable;
uniform sampler2D shore : filter_nearest, repeat_disable;
// World x and z of the mask's north-west corner.
uniform vec2 shore_origin;
varying vec3 world;

// Distance in tiles to the nearest tile of the other kind, negative on the water side. Looks two tiles out, which is as
// far as anything here is drawn.
float shore_distance(vec2 at) {
	vec2 p = at - shore_origin;
	ivec2 c = ivec2(floor(p));
	bool in_water = texelFetch(shore, c, 0).r > 0.5;
	float d = 2.0;
	for (int j = -2; j <= 2; j++) {
		for (int i = -2; i <= 2; i++) {
			ivec2 q = c + ivec2(i, j);
			if ((texelFetch(shore, q, 0).r > 0.5) != in_water) {
				vec2 low = vec2(q);
				vec2 gap = max(max(low - p, p - (low + 1.0)), vec2(0.0));
				d = min(d, length(gap));
			}
		}
	}
	return in_water ? -d : d;
}

void vertex() {
	world = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
}

void fragment() {
	float a = texture(noise, world.xz * 0.09 + vec2(TIME * 0.013, TIME * 0.007)).r;
	float b = texture(noise, world.xz * 0.17 - vec2(TIME * 0.011, TIME * 0.017)).r;
	float ripple = smoothstep(0.03, 0.0, abs(a - b));
	vec3 deep = mix(vec3(0.03, 0.07, 0.08), vec3(0.07, 0.13, 0.12), a) + ripple * vec3(0.10, 0.09, 0.08);

	// The waterline wanders with the noise and laps in and out a little.
	float rough = texture(noise, world.xz * 0.55).r - 0.5;
	float lap = sin(TIME * 0.7 + world.x * 1.7 + world.z * 1.3) * 0.025 + sin(TIME * 0.43 - world.x * 0.9 + world.z * 2.1) * 0.02;
	float edge = shore_distance(world.xz) + rough * 0.4 + lap;

	// Shallows: lighter, greener, clearer towards the bank.
	vec3 colour = mix(deep, vec3(0.16, 0.25, 0.21), smoothstep(-1.5, 0.0, edge) * 0.8);
	// Foam: a thin line at the waterline, torn into pieces by finer noise, and a few flecks drifting just outside it.
	float lace = texture(noise, world.xz * 1.6 + vec2(TIME * 0.025, -TIME * 0.018)).r;
	float line = smoothstep(0.16, 0.0, abs(edge + 0.04)) * smoothstep(0.30, 0.58, lace + (0.16 - abs(edge)) * 1.2);
	float flecks = smoothstep(0.40, 0.0, abs(edge + 0.22)) * smoothstep(0.66, 0.76, lace) * 0.5;
	float foam = clamp(line + flecks, 0.0, 1.0);
	colour = mix(colour, vec3(0.50, 0.56, 0.52), foam * 0.6);

	// On the bank side the water is a damp film that thins out over about half a tile.
	float wet = smoothstep(0.5, 0.0, edge);
	vec3 mud = vec3(0.045, 0.055, 0.045);
	float bank = step(0.0, edge);
	ALBEDO = mix(colour, mud, bank * 0.8 * (1.0 - foam));
	ALPHA = mix(1.0, wet * 0.75, bank);
	ALPHA = max(ALPHA, foam * 0.7);
	ROUGHNESS = mix(0.34, 0.65, bank);
	METALLIC = mix(0.15, 0.0, bank);
	SPECULAR = 0.22;  // the low sun otherwise burns a white hole in the canal
	NORMAL = normalize((VIEW_MATRIX * vec4((a - 0.5) * 0.25, 1.0, (b - 0.5) * 0.25, 0.0)).xyz);
}
