// Scenery is solid; to see past it you turn the camera. Only what is right up against the lens dissolves, so a canopy
// or an eave cannot fill the screen.

const float GONE_WITHIN = 1.2;  // metres from the camera
const float SOLID_FROM = 2.8;

bool against_the_lens(vec3 view_position, vec2 pixel) {
	float open = 1.0 - smoothstep(GONE_WITHIN, SOLID_FROM, -view_position.z);
	float noise = fract(52.9829189 * fract(dot(pixel, vec2(0.06711056, 0.00583715))));
	return noise < open;
}
