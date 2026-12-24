shader_type spatial;
render_mode unshaded, depth_test_disabled, cull_disabled, shadows_disabled;
// Where a wide blow will land: a bordered square with stripes that fill it from the middle out. The border and stripes
// tell it from an aimed blow's plain tile without the colour.
uniform float fill : hint_range(0.0, 1.0) = 0.0;
uniform float side = 3.0;
uniform vec3 paint : source_color = vec3(0.92, 0.12, 0.08);

void fragment() {
	vec2 at = (UV - 0.5) * side;
	float out_from = max(abs(at.x), abs(at.y));
	float border = step(side * 0.5 - 0.09, out_from);
	float stripe = step(0.5, fract((at.x + at.y) * 1.6));
	float reached = step(out_from, fill * side * 0.5);
	ALBEDO = paint;
	ALPHA = max(border * 0.95, mix(0.12, mix(0.3, 0.72, stripe), reached));
}
