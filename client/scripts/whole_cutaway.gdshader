// A set's surfaces while someone walks in it: the same paint and light, but anything in the way of the walker is lowered
// to its street level (`walk.gd` says how far, a whole object at a time), and what still hides them gets a hole. What
// cannot be lowered, whole rows of shops and shacks in one mesh, gets only the hole.
// Shadows are left whole.
shader_type spatial;
render_mode cull_disabled;

uniform sampler2D albedo_map : source_color, hint_default_white, filter_linear_mipmap_anisotropic, repeat_enable;
uniform sampler2D light_map : source_color, hint_default_white, filter_linear_mipmap, repeat_enable;
uniform vec4 tint : source_color = vec4(1.0);
uniform vec3 glow_colour : source_color = vec3(0.0);
uniform float glow = 0.0;
uniform float rough = 0.85;
/// The walker's chest, in the world.
uniform vec3 hero;
uniform bool cut = true;
/// Drawn from both sides even when nothing is lowered, as the paint it stands in for is.
uniform bool two_sided = false;
/// The radius of that opening round the walker's chest, in metres; a person is drawn taller than wide, so is the opening.
const float SIGHT = 1.6;
/// How far round the walker the ground is kept in sight, in metres.
const float OPENING = 4.5;
/// How high the inside of a lowered wall is still drawn, in metres.
const float SECTION = 0.6;
/// Nothing of this object is drawn above this height; far above the roof when it is out of the way.
instance uniform float cut_height = 1000.0;
/// The object's own top, so the edge is only drawn where something was really taken off.
instance uniform float whole_height = 1000.0;

varying vec3 world;
varying float upward;

void vertex() {
	world = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	upward = normalize(mat3(MODEL_MATRIX) * NORMAL).y;
}

void fragment() {
	bool lowered = cut && !IN_SHADOW_PASS && cut_height < 999.0;
	// A lowered building is cut again on its inside: seen from within, a wall kept to street height would stand as a
	// flat slab across the street behind it, so only a kerb of the section is drawn.
	if (lowered && (world.y > cut_height || (!FRONT_FACING && world.y > SECTION))) {
		discard;
	}
	// The inside of a wall is only ever seen through a cut: without one it is not there.
	if (!lowered && !two_sided && !IN_SHADOW_PASS && !FRONT_FACING) {
		discard;
	}
	ALBEDO = texture(albedo_map, UV).rgb * tint.rgb;
	ROUGHNESS = rough;
	EMISSION = glow_colour * texture(light_map, UV).rgb * glow;
	// What still stands in the way opens up: whatever hides the ground within a few steps of the walker. Only what
	// is taller than a person and on the camera's side of them, so railings stay and walls behind are not holed.
	float ground = hero.y - 1.0;
	if (cut && !IN_SHADOW_PASS && world.y > ground + 2.2 && world.y < CAMERA_POSITION_WORLD.y - 0.1) {
		vec3 eye = CAMERA_POSITION_WORLD;
		vec2 hidden = eye.xz + (world.xz - eye.xz) * ((eye.y - ground) / (eye.y - world.y));
		vec2 toward = eye.xz - hero.xz;
		float before = dot(world.xz - hero.xz, toward / max(length(toward), 0.001));
		float noise = fract(52.9829189 * fract(dot(FRAGCOORD.xy, vec2(0.06711056, 0.00583715))));
		if (before > 0.8 && distance(hidden, hero.xz) < OPENING * (0.88 + noise * 0.12)) {
			discard;
		}
	}
	// Whatever wears this is in the way, so it is also cut open round the line of sight, down to the floor: what is left
	// of a lowered building still stands over a low camera, and a row of shops or shacks is never lowered at all.
	if (cut && !IN_SHADOW_PASS && world.y > hero.y - 1.05) {
		vec3 ray = world - CAMERA_POSITION_WORLD;
		// Where along this pixel's line of sight the walker is: past 1 means the walker is behind what is drawn here.
		float along = dot(hero - CAMERA_POSITION_WORLD, ray) / dot(ray, ray);
		vec3 off = CAMERA_POSITION_WORLD + ray * along - hero;
		off.y *= 0.75;
		float noise = fract(52.9829189 * fract(dot(FRAGCOORD.xy, vec2(0.06711056, 0.00583715))));
		if ((along - 1.0) * length(ray) > 0.45 && length(off) < SIGHT * (0.9 + noise * 0.1)) {
			discard;
		}
	}
	if (lowered) {
		if (!FRONT_FACING) {
			// Looking into a cut wall: a flat dark section, like a drawing.
			ALBEDO = vec3(0.0);
			EMISSION = vec3(0.012, 0.015, 0.02);
			ROUGHNESS = 1.0;
		} else if (cut_height < whole_height - 0.3 && world.y > 3.9) {
			if (upward < 0.5 && world.y > cut_height - 0.1) {
				EMISSION = vec3(0.3, 0.2, 0.08);  // a thin lit edge round what is left
			} else if (upward > 0.5) {
				ALBEDO *= 0.45;  // the stump's top sits back, so the street reads first
				EMISSION *= 0.3;
			}
		}
	}
}
