// Dev-view ground: worn concrete with the tile grid drawn in world space.
// Lines sit on integer world coordinates, which are tile edges. Every 8 tiles (a chunk) is a warmer line, every
// 64 tiles (a map square) a rust-orange one, so the server's spatial units are visible while walking around.
shader_type spatial;
render_mode diffuse_lambert, specular_disabled;

uniform vec3 base_color : source_color = vec3(0.34, 0.34, 0.32);
uniform vec3 tile_line_color : source_color = vec3(0.22, 0.22, 0.21);
uniform vec3 chunk_line_color : source_color = vec3(0.45, 0.38, 0.27);
uniform vec3 square_line_color : source_color = vec3(0.78, 0.42, 0.16);

varying vec3 world_pos;

void vertex() {
	world_pos = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
}

float hash(vec2 p) {
	return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453);
}

// 1 on a grid line of the given cell size, 0 elsewhere, antialiased by the screen-space derivative.
float grid_line(vec2 p, float cell, float width_px) {
	vec2 coord = p / cell;
	vec2 fw = max(fwidth(coord), vec2(0.00001));
	vec2 g = abs(fract(coord - 0.5) - 0.5) / fw;
	float line = 1.0 - clamp(min(g.x, g.y) / width_px, 0.0, 1.0);
	// Fade lines that would be thinner than a pixel so distant ground does not shimmer.
	return line * clamp(1.0 - max(fw.x, fw.y) * 0.8, 0.0, 1.0);
}

void fragment() {
	vec2 p = world_pos.xz;
	float shade = 0.94 + 0.12 * hash(floor(p)); // per-tile brightness variation: it reads as slabs, not a flat plane
	vec3 col = base_color * shade;
	col = mix(col, tile_line_color, grid_line(p, 1.0, 1.0) * 0.8);
	col = mix(col, chunk_line_color, grid_line(p, 8.0, 1.2));
	col = mix(col, square_line_color, grid_line(p, 64.0, 1.6));
	ALBEDO = col;
	ROUGHNESS = 0.95;
}
