// An animal of the fauna kit, moved by its instance data (`wildlife.gd`). UV.x says what a corner is (0 body, 1 wing,
// 2 head, 3 leg), UV.y how far out on a wing or which half of the step a leg takes (tools/blender/neon/fauna.py).
// INSTANCE_CUSTOM: x wing beat or step phase, y its size (radians of wing, or of leg), z folded (birds) or standing
// (beasts), w head dip. A leaf or a bat flies by itself from TIME, and x, y, z, w are only its seed.
shader_type spatial;
render_mode cull_back, diffuse_lambert, specular_disabled;

uniform int motion = 0; // 0 moved by the script, 1 circling (bats), 2 falling (leaves)
uniform float shoulder = 0.07;
uniform float shoulder_y = 0.215;
uniform vec2 hip = vec2(0.11, 0.0); // y of the hips, and whether the legs tuck up in flight (1) or swing (0)
uniform vec2 neck = vec2(0.2, 0.08); // y and z the head turns about
uniform float lift = 0.1; // a little light of its own, so it reads against dark ground
uniform vec3 player;
uniform vec2 fade = vec2(40.0, 46.0);
uniform float tint_strength = 0.0;
uniform vec3 tint : source_color = vec3(1.0);

varying float far_off;

vec3 spin_y(vec3 v, float a) {
	return vec3(v.x * cos(a) + v.z * sin(a), v.y, -v.x * sin(a) + v.z * cos(a));
}

vec3 spin_x(vec3 v, float a) {
	return vec3(v.x, v.y * cos(a) - v.z * sin(a), v.y * sin(a) + v.z * cos(a));
}

void vertex() {
	int kind = int(UV.x + 0.5);
	float along = UV.y;
	vec4 d = INSTANCE_CUSTOM;
	float phase = d.x;
	float amp = d.y;
	float fold = d.z;
	float dip = d.w;
	if (motion == 1) {
		phase = TIME * 17.0 + d.x * 40.0;
		amp = 0.9;
		fold = 0.0;
		dip = 0.0;
	} else if (motion == 2) {
		phase = 0.0;
		amp = 0.0;
	}
	vec3 v = VERTEX;
	if (kind == 1) {
		float side = sign(v.x);
		float span = abs(v.x) - shoulder;
		float a = amp * sin(phase - along * 0.9) * (0.65 + 0.55 * along) + amp * 0.12;
		vec3 open = vec3(side * (shoulder + span * cos(a)), v.y + span * sin(a), v.z);
		// Shut, the wing is a panel on the flank that narrows to the tail; what lay on top now faces out.
		float out_ = shoulder * 1.36 - 0.055 * along + (v.y - shoulder_y);
		vec3 shut = vec3(side * out_, shoulder_y - 0.036 + v.z * 0.55 - 0.008 * along, v.z * 0.2 - span * 0.66);
		v = mix(open, shut, clamp(fold, 0.0, 1.0));
		if (fold > 0.5) {
			NORMAL = normalize(vec3(side, 0.35, 0.0));
		}
	} else if (kind == 2) {
		vec3 pivot = vec3(0.0, neck.x, neck.y);
		v = spin_x(v - pivot, dip) + pivot;
	} else if (kind == 3) {
		if (hip.y > 0.5) {
			v.y = mix(hip.x - 0.01, v.y, clamp(fold, 0.0, 1.0));
		} else if (v.y < hip.x) {
			float swing = sin(phase + along * PI) * amp;
			v = spin_x(v - vec3(0.0, hip.x, v.z), swing) + vec3(0.0, hip.x, VERTEX.z);
		}
	}
	if (motion == 1) {
		// Bats: ragged loops about the instance's own spot.
		float t = TIME * (0.6 + 0.5 * d.y) + d.x * TAU;
		float r = 2.0 + 4.0 * d.z;
		vec3 at = vec3(cos(t) * r + sin(t * 2.7 + d.w * 9.0) * 0.9, sin(t * 1.9 + d.x * 7.0) * 0.8 + sin(t * 4.3) * 0.25,
				sin(t) * r * 0.8 + cos(t * 3.1) * 0.9);
		vec3 next = vec3(-sin(t) * r + cos(t * 2.7 + d.w * 9.0) * 2.4, 0.0, cos(t) * r * 0.8 - sin(t * 3.1) * 2.8);
		v = spin_y(v, atan(next.x, next.z)) + at;
		NORMAL = vec3(0.0, 1.0, 0.0);
	} else if (motion == 2) {
		// Leaves: down from the crown, turning, drifting with the wind, and round again.
		float fall = fract(TIME * (0.045 + 0.03 * d.y) + d.x);
		vec3 at = vec3((d.z - 0.5) * 3.2 + fall * 2.2 + sin(TIME * 1.7 + d.w * 20.0) * 0.35,
				-fall * (3.2 + d.w * 1.2),
				(d.w - 0.5) * 3.2 + fall * 0.7 + cos(TIME * 1.3 + d.z * 20.0) * 0.35);
		float grow = smoothstep(0.0, 0.08, fall) * (1.0 - smoothstep(0.9, 1.0, fall));
		v = spin_y(spin_x(v * grow, TIME * 2.6 + d.z * 9.0), TIME * 1.1 + d.w * 9.0) + at;
	}
	VERTEX = v;
	vec3 root = (MODEL_MATRIX * vec4(0.0, 0.0, 0.0, 1.0)).xyz;
	far_off = smoothstep(fade.x, fade.y, distance(root.xz, player.xz));
}

void fragment() {
	// Never seen to appear: what is far enough to be made or dropped is dithered away to nothing.
	if (far_off > 0.0 && far_off >= fract(52.9829189 * fract(dot(FRAGCOORD.xy, vec2(0.06711056, 0.00583715))))) {
		discard;
	}
	vec3 base = COLOR.rgb * COLOR.rgb;
	base = mix(base, base * tint, tint_strength);
	ALBEDO = base;
	ROUGHNESS = 0.85;
	float rim = pow(1.0 - clamp(abs(dot(NORMAL, VIEW)), 0.0, 1.0), 2.0);
	EMISSION = base * lift + (base * 0.6 + vec3(0.012, 0.016, 0.026)) * rim * lift * 3.0;
}
