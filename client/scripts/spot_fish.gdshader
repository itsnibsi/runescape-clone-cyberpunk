// Now and then one of them clears the water. A plain sphere is drawn out into a fish and thrown along an arc; between
// jumps it is nothing at all.
shader_type spatial;
render_mode cull_disabled;

uniform vec3 back : source_color = vec3(0.16, 0.24, 0.28);
uniform vec3 belly : source_color = vec3(0.72, 0.80, 0.82);
uniform float length_ = 0.55;
uniform float high = 0.6;
/** Seconds between jumps, how long one takes, and how far into the wait this one starts. */
uniform float every = 4.0;
uniform float air = 0.85;
uniform float start = 0.0;

varying float side;

void vertex() {
	float clock = TIME + start;
	float t = mod(clock, every) / air;
	// Each jump goes its own way.
	float way = fract(floor(clock / every) * 0.618) * TAU;
	vec3 p = VERTEX * 2.0;  // the sphere, -1 to 1
	side = p.y;
	float tail = smoothstep(-0.55, -1.0, p.x);
	float pinch = 1.0 - 0.75 * smoothstep(0.2, -0.75, p.x) * (1.0 - tail);
	p = vec3(p.x * length_ * 0.5, p.y * length_ * 0.17 * pinch + p.y * tail * length_ * 0.2, p.z * length_ * 0.09 * pinch);
	p.z += sin(TIME * 22.0 + p.x * 14.0) * 0.015;
	float u = clamp(t, 0.0, 1.0);
	float tilt = (0.5 - u) * 2.4;
	p.xy = mat2(vec2(cos(tilt), sin(tilt)), vec2(-sin(tilt), cos(tilt))) * p.xy;
	p.x += (u - 0.5) * 0.55;
	p.y += sin(u * PI) * high - 0.05;
	p.xz = mat2(vec2(cos(way), sin(way)), vec2(-sin(way), cos(way))) * p.xz;
	VERTEX = t < 1.0 ? p : vec3(0.0);
}

void fragment() {
	ALBEDO = mix(belly, back, smoothstep(-0.3, 0.4, side));
	EMISSION = ALBEDO * 0.3;
	ROUGHNESS = 0.25;
	METALLIC = 0.35;
}
