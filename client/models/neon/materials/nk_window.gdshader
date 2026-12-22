shader_type spatial;
// Glass with rooms behind it. One quad, one UV cell a room: the room is found by following the eye through the glass into
// a box (interior mapping), so walls, floor, a shelf, a lamp and now and then someone standing there all shift as the
// camera moves, for no geometry at all. COLOR.rgb is the light most rooms use, COLOR.a the share of rooms lit.
#include "nk_common.gdshaderinc"

void fragment() {
	// The glass's own axes, from how UV and position change over the screen.
	vec3 px = dFdx(VERTEX);
	vec3 py = dFdy(VERTEX);
	vec2 ux = dFdx(UV);
	vec2 uy = dFdy(UV);
	float det = ux.x * uy.y - ux.y * uy.x;
	vec3 along = (px * uy.y - py * ux.y) / det;
	vec3 upward = (py * ux.x - px * uy.x) / det;
	vec3 eye = -VIEW;  // from the camera into the glass
	vec3 dir = vec3(dot(eye, along) / dot(along, along), dot(eye, upward) / dot(upward, upward), dot(eye, -NORMAL) / 2.6);
	dir.z = max(dir.z, 0.02);
	vec2 cell = floor(UV);
	vec2 inside = fract(UV);
	float r1 = nk_hash(cell + 3.1);
	float r2 = nk_hash(cell * 1.7 + 11.3);
	float r3 = nk_hash(cell * 2.3 + 29.7);
	float share = COLOR.a;
	vec3 glow = COLOR.rgb * COLOR.rgb;
	bool lit = r1 < share;
	// Where the eye meets the room's back, side, floor or ceiling.
	vec3 from = vec3(inside, 0.0);
	vec3 far = (step(vec3(0.0), dir) - from) / (abs(dir) + 1e-4) * sign(dir + 1e-6);
	float t = min(min(far.x, far.y), far.z);
	vec3 hit = from + dir * t;
	vec3 wall = mix(vec3(0.42, 0.36, 0.30), vec3(0.24, 0.34, 0.36), step(0.5, r2)) * (0.7 + 0.5 * r3);
	if (far.z <= t + 1e-4) {
		// The back wall: a shelf with things on it, or a doorway.
		float shelf = step(0.46, hit.y) * step(hit.y, 0.50) + step(0.70, hit.y) * step(hit.y, 0.73);
		float stuff = step(0.5, hit.y) * step(hit.y, 0.52 + 0.14 * nk_hash(vec2(floor(hit.x * 13.0), r3 * 50.0)));
		wall *= r2 < 0.6 ? 1.0 - 0.65 * max(shelf, stuff) : 1.0 - 0.75 * step(abs(hit.x - 0.3 - 0.4 * r3), 0.13) * step(hit.y, 0.74);
	} else if (far.y <= t + 1e-4) {
		wall *= dir.y < 0.0 ? 0.45 : 0.9;
	} else {
		wall *= 0.72;
	}
	// Someone in a few of the rooms, half way back, shifting their weight.
	float sway = 0.03 * sin(TIME * 0.6 + r2 * 30.0) * nk_flicker;
	vec3 mid = from + dir * (0.45 / dir.z);
	vec2 body = vec2((mid.x - 0.25 - 0.5 * r3 - sway) * 1.0, mid.y);
	bool someone = r2 > 0.72 && (length(vec2(body.x * 1.1, body.y - 0.60)) < 0.085 || (abs(body.x) < 0.13 - 0.06 * smoothstep(0.3, 0.52, body.y) && body.y < 0.52));
	vec3 lamp_colour = r3 > 0.86 ? vec3(0.25, 0.85, 0.95) : (r3 < 0.08 ? vec3(0.95, 0.32, 0.65) : glow);
	float tv = r2 < 0.12 ? 0.55 + 0.45 * nk_hash(vec2(floor(TIME * 3.0), r1 * 40.0)) * nk_flicker : 1.0;
	vec3 room = wall * lamp_colour * (0.55 + 0.75 * smoothstep(0.1, 1.0, hit.y)) * (1.0 - 0.35 * hit.z);
	room += lamp_colour * 1.6 * smoothstep(0.13, 0.05, length((hit - vec3(0.5, 1.0, 0.45)) * vec3(1.0, 1.0, 0.9)));
	if (someone) {
		room *= 0.08;
	}
	// Blinds, drawn part of the way down in some, and dirt towards the frame.
	float drawn = r3 > 0.45 ? r1 * 2.2 * 0.8 : 0.0;
	if (1.0 - inside.y < drawn && fract(inside.y * 17.0) < 0.62) {
		room = lamp_colour * 0.32;
	}
	vec2 rim = min(inside, 1.0 - inside);
	float grime = smoothstep(0.0, 0.16, min(rim.x, rim.y));
	float facing = clamp(dot(NORMAL, VIEW), 0.0, 1.0);
	ALBEDO = vec3(0.012, 0.016, 0.02);
	EMISSION = lit ? room * tv * 1.5 * mix(0.55, 1.0, grime) : wall * vec3(0.02, 0.028, 0.04);
	METALLIC = 0.0;
	SPECULAR = 0.7;
	ROUGHNESS = mix(0.35, 0.07, grime) + 0.05 * (1.0 - facing);
}
