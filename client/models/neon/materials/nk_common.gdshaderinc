// What every neon kit shader shares. The globals are declared in project.godot > [shader_globals] and set by
// `client/scripts/atmosphere.gd`: how wet the street is, how hard it is raining, and whether lights may flicker (the accessibility setting).
global uniform float nk_wet;
global uniform float nk_flicker;
global uniform float nk_rain;

float nk_hash(vec2 p) {
	p = fract(p * vec2(123.34, 456.21));
	p += dot(p, p + 45.32);
	return fract(p.x * p.y);
}

float nk_hash3(vec3 p) {
	return nk_hash(p.xy + p.z * 17.31);
}

// A tired tube: on nearly always, with a short stutter now and then. 1 when flicker is switched off.
float nk_stutter(float seed, float time) {
	float slot = floor(time * 0.7 + seed * 40.0);
	float spell = step(0.86, nk_hash(vec2(slot, seed * 91.0)));
	float blink = step(0.45, nk_hash(vec2(floor(time * 17.0), seed * 13.0)));
	return mix(1.0, mix(1.0, 0.12 + 0.88 * blink, spell), nk_flicker);
}
