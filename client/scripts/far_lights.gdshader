shader_type spatial;
render_mode unshaded, cull_disabled, fog_disabled;
// Lit windows in the far skyline. Vertex colour is the light's colour; its alpha is a phase, so each one
// flickers on its own beat and a few are mostly dark.

uniform float flicker = 0.35;

varying vec4 tint;

void vertex() {
	tint = COLOR;
}

void fragment() {
	float phase = tint.a * 40.0;
	float wave = 0.5 + 0.5 * sin(TIME * (0.6 + tint.a * 2.5) + phase);
	float on = mix(1.0, 0.25 + 0.75 * wave, flicker * step(0.75, fract(phase * 7.0)) + flicker * 0.3);
	ALBEDO = tint.rgb * on;
}
