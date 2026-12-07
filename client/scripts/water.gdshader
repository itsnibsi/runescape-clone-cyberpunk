// Still, murky water with slow ripples.
shader_type spatial;

uniform sampler2D noise : filter_linear_mipmap, repeat_enable;
varying vec3 world;

void vertex() {
	world = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
}

void fragment() {
	float a = texture(noise, world.xz * 0.09 + vec2(TIME * 0.013, TIME * 0.007)).r;
	float b = texture(noise, world.xz * 0.17 - vec2(TIME * 0.011, TIME * 0.017)).r;
	float ripple = smoothstep(0.03, 0.0, abs(a - b));
	ALBEDO = mix(vec3(0.03, 0.07, 0.08), vec3(0.07, 0.13, 0.12), a) + ripple * vec3(0.10, 0.09, 0.08);
	ROUGHNESS = 0.12;
	METALLIC = 0.35;
	NORMAL = normalize((VIEW_MATRIX * vec4((a - 0.5) * 0.25, 1.0, (b - 0.5) * 0.25, 0.0)).xyz);
}
