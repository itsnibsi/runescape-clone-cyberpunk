## Ground surfaces: the letter used in map files, and how each looks.

const ALL := {
	"dirt": {"letter": "d", "color": Color(0.35, 0.28, 0.21)},
	"gravel": {"letter": "g", "color": Color(0.40, 0.39, 0.36)},
	"concrete": {"letter": "c", "color": Color(0.52, 0.51, 0.48)},
	"grass": {"letter": "m", "color": Color(0.30, 0.36, 0.20)},
	"water": {"letter": "w", "color": Color(0.19, 0.27, 0.27)},
}

static func material(surface: String) -> StandardMaterial3D:
	var m := StandardMaterial3D.new()
	m.albedo_color = ALL[surface].color if ALL.has(surface) else Color.MAGENTA
	m.roughness = 0.15 if surface == "water" else 1.0
	return m
