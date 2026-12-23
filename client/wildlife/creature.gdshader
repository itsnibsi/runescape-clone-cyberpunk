// A bird of the fauna kit, moved by its instance data (`wildlife.gd`). UV.x says what a corner is (0 body, 1 wing,
// 2 head, 3 leg), UV.y how far out on a wing (tools/blender/neon/fauna.py). INSTANCE_CUSTOM: x wing beat, y how big a
// beat (radians), z how folded, w head dip.
shader_type spatial;
render_mode cull_back, diffuse_lambert, specular_disabled;

uniform float shoulder = 0.07;
uniform float shoulder_y = 0.215;
uniform vec2 hip = vec2(0.11, 1.0); // y of the hips: the legs tuck up to it in flight
uniform vec2 neck = vec2(0.2, 0.08); // y and z the head turns about
uniform float lift = 0.1; // a little light of its own, so it reads against dark ground
uniform vec3 player;
uniform vec2 fade = vec2(40.0, 46.0);
varying float far_off;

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
		v.y = mix(hip.x - 0.01, v.y, clamp(fold, 0.0, 1.0));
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
	ALBEDO = base;
	ROUGHNESS = 0.85;
	float rim = pow(1.0 - clamp(abs(dot(NORMAL, VIEW)), 0.0, 1.0), 2.0);
	EMISSION = base * lift + (base * 0.6 + vec3(0.012, 0.016, 0.026)) * rim * lift * 3.0;
}
