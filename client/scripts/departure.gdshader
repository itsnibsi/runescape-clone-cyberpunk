// The front of a dissolve: scan lines that drift up the body, brightest where the body is going (or coming back).
// Added over the character's own materials, which are faded by the caller.
shader_type spatial;
render_mode unshaded, blend_add, depth_draw_never, cull_back;

uniform float progress : hint_range(0.0, 1.0) = 0.0;
uniform float body_height = 1.9;
uniform vec4 tint : source_color = vec4(0.50, 0.68, 0.72, 1.0);
uniform float scan = 1.0;

varying float height;

void vertex() {
	height = VERTEX.y;
}

void fragment() {
	float front = progress * body_height;
	float near = exp(-abs(height - front) * 5.0);
	float lines = step(0.5, fract(height * 16.0 - TIME * 1.5 * scan));
	float strength = near * (0.25 + 0.75 * lines) * sin(progress * 3.14159);
	ALBEDO = tint.rgb * strength;
}
