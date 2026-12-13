extends SceneTree
## Builds the simple item models in `res://models/items/`, what shows on a character in `res://models/worn/`, and a few
## things that stand in the world, from a few solid shapes each:
## `godot --headless --path client -s res://tools/make_item_models.gd`, then commit them.

const DIR := "res://models/items/"
const WORN_DIR := "res://models/worn/"
## The hard hat's brim, in metres up the character; hair above it is trimmed away.
const BRIM := 1.765

const STEEL := Color(0.42, 0.40, 0.38)
const RUST := Color(0.52, 0.28, 0.15)
const COPPER := Color(0.78, 0.45, 0.22)
const WOOD := Color(0.48, 0.34, 0.20)
const CLOTH := Color(0.45, 0.47, 0.38)
const TIN := Color(0.66, 0.67, 0.66)
const FISH := Color(0.48, 0.58, 0.56)
const PAPER := Color(0.62, 0.66, 0.46)
const WRAP := Color(0.66, 0.50, 0.26)
const DARK := Color(0.14, 0.14, 0.13)
const RED := Color(0.60, 0.17, 0.12)
const HAT := Color(0.80, 0.58, 0.12)
const CANVAS := Color(0.42, 0.38, 0.24)
const LEATHER := Color(0.36, 0.25, 0.16)
const TEAL := Color(0.35, 0.94, 0.82)

func _initialize() -> void:
	DirAccess.make_dir_recursive_absolute(DIR)
	# Each part: [shape, size, position, turn in degrees, colour].
	var models := {
		"violation_notice": [["box", Vector3(0.24, 0.012, 0.32), Vector3(0.0, 0.012, 0.0), Vector3(0, 14, 0), PAPER.lightened(0.3)],
			["box", Vector3(0.16, 0.014, 0.05), Vector3(0.01, 0.014, -0.09), Vector3(0, 14, 0), RED]],
		"crossing_deed": [["box", Vector3(0.28, 0.012, 0.34), Vector3(0.0, 0.012, 0.0), Vector3(0, -10, 0), PAPER],
			["cylinder", Vector3(0.08, 0.016, 0.08), Vector3(0.06, 0.018, 0.09), Vector3.ZERO, RUST],
			["box", Vector3(0.2, 0.014, 0.012), Vector3(-0.01, 0.014, -0.08), Vector3(0, -10, 0), DARK]],
		"scrap_steel": [["box", Vector3(0.42, 0.05, 0.26), Vector3(0.0, 0.05, 0.0), Vector3(0, 15, 6), STEEL],
			["box", Vector3(0.30, 0.05, 0.12), Vector3(0.05, 0.11, 0.03), Vector3(0, -35, -10), RUST],
			["cylinder", Vector3(0.07, 0.34, 0.07), Vector3(-0.06, 0.10, -0.07), Vector3(0, 40, 90), STEEL]],
		"raw_canal_fish": [["sphere", Vector3(0.40, 0.11, 0.16), Vector3(0.0, 0.07, 0.0), Vector3(0, 0, 0), FISH],
			["prism", Vector3(0.14, 0.13, 0.04), Vector3(-0.24, 0.07, 0.0), Vector3(90, 0, -90), FISH],
			["sphere", Vector3(0.035, 0.035, 0.035), Vector3(0.12, 0.11, 0.055), Vector3(0, 0, 0), DARK]],
		"scrip": [["box", Vector3(0.30, 0.015, 0.17), Vector3(0.0, 0.01, 0.0), Vector3(0, 8, 0), PAPER],
			["box", Vector3(0.30, 0.015, 0.17), Vector3(0.02, 0.03, 0.01), Vector3(0, -14, 0), PAPER.lightened(0.15)],
			["box", Vector3(0.05, 0.02, 0.19), Vector3(0.02, 0.045, 0.01), Vector3(0, -14, 0), RUST]],
		"copper_wire": [["torus", Vector3(0.36, 0.07, 0.36), Vector3(0.0, 0.04, 0.0), Vector3(0, 0, 0), COPPER],
			["torus", Vector3(0.30, 0.07, 0.30), Vector3(0.02, 0.09, 0.01), Vector3(6, 0, 0), COPPER.darkened(0.15)]],
		"spent_cell": [["cylinder", Vector3(0.14, 0.32, 0.14), Vector3(0.0, 0.07, 0.0), Vector3(0, 30, 90), DARK],
			["cylinder", Vector3(0.145, 0.10, 0.145), Vector3(0.0, 0.07, 0.0), Vector3(0, 30, 90), RED],
			["cylinder", Vector3(0.06, 0.37, 0.06), Vector3(0.0, 0.07, 0.0), Vector3(0, 30, 90), TIN]],
		"rag": [["box", Vector3(0.36, 0.03, 0.30), Vector3(0.0, 0.02, 0.0), Vector3(0, 10, 0), CLOTH],
			["box", Vector3(0.24, 0.04, 0.18), Vector3(0.04, 0.055, -0.03), Vector3(4, -30, 8), CLOTH.darkened(0.2)],
			["box", Vector3(0.12, 0.05, 0.14), Vector3(-0.09, 0.06, 0.06), Vector3(-10, 45, -6), CLOTH.lightened(0.15)]],
		"empty_tin": [["cylinder", Vector3(0.20, 0.24, 0.20), Vector3(0.0, 0.12, 0.0), Vector3(0, 0, 0), TIN],
			["cylinder", Vector3(0.205, 0.12, 0.205), Vector3(0.0, 0.11, 0.0), Vector3(0, 0, 0), RED],
			["cylinder", Vector3(0.17, 0.01, 0.17), Vector3(0.0, 0.245, 0.0), Vector3(0, 0, 0), DARK]],
		"pipe_wrench": [["box", Vector3(0.46, 0.05, 0.07), Vector3(-0.05, 0.05, 0.0), Vector3(0, 0, 0), RED],
			["box", Vector3(0.10, 0.06, 0.18), Vector3(0.20, 0.05, 0.03), Vector3(0, 0, 0), STEEL],
			["box", Vector3(0.14, 0.06, 0.05), Vector3(0.27, 0.05, 0.10), Vector3(0, 0, 0), STEEL],
			["box", Vector3(0.12, 0.06, 0.05), Vector3(0.26, 0.05, -0.04), Vector3(0, 0, 0), STEEL]],
		"plank": [["box", Vector3(0.80, 0.07, 0.17), Vector3(0.0, 0.04, 0.0), Vector3(0, 12, 0), WOOD],
			["cylinder", Vector3(0.025, 0.07, 0.025), Vector3(0.30, 0.09, -0.06), Vector3(8, 0, 12), STEEL],
			["cylinder", Vector3(0.025, 0.07, 0.025), Vector3(-0.28, 0.09, 0.07), Vector3(-10, 0, -6), STEEL]],
		"ration_bar": [["box", Vector3(0.28, 0.07, 0.13), Vector3(0.0, 0.04, 0.0), Vector3(0, 20, 0), WRAP],
			["box", Vector3(0.10, 0.075, 0.135), Vector3(0.0, 0.04, 0.0), Vector3(0, 20, 0), DARK],
			["box", Vector3(0.035, 0.03, 0.12), Vector3(0.15, 0.04, -0.055), Vector3(0, 20, 0), TIN]],
		"bin_lid": [["cylinder", Vector3(0.46, 0.035, 0.46), Vector3(0.0, 0.025, 0.0), Vector3(0, 0, 0), TIN],
			["cylinder", Vector3(0.30, 0.03, 0.30), Vector3(0.0, 0.055, 0.0), Vector3(0, 0, 0), STEEL],
			["torus", Vector3(0.14, 0.05, 0.14), Vector3(0.0, 0.08, 0.0), Vector3(0, 0, 0), DARK]],
		"hard_hat": [["dome", Vector3(0.28, 0.13, 0.30), Vector3(0.0, 0.015, 0.0), Vector3(0, 20, 0), HAT],
			["cylinder", Vector3(0.34, 0.016, 0.34), Vector3(0.0, 0.012, 0.0), Vector3(0, 0, 0), HAT.darkened(0.15)],
			["box", Vector3(0.05, 0.02, 0.26), Vector3(0.0, 0.138, 0.0), Vector3(0, 20, 0), HAT.darkened(0.15)]],
		"canvas_pack": [["box", Vector3(0.28, 0.14, 0.34), Vector3(0.0, 0.07, 0.0), Vector3(0, 15, 0), CANVAS],
			["box", Vector3(0.20, 0.05, 0.14), Vector3(0.01, 0.16, 0.05), Vector3(0, 15, 0), CANVAS.darkened(0.2)],
			["box", Vector3(0.04, 0.02, 0.36), Vector3(-0.08, 0.145, 0.0), Vector3(0, 15, 0), LEATHER],
			["box", Vector3(0.04, 0.02, 0.36), Vector3(0.08, 0.145, -0.04), Vector3(0, 15, 0), LEATHER]],
		"work_gloves": [["box", Vector3(0.14, 0.05, 0.20), Vector3(-0.09, 0.03, 0.0), Vector3(0, 12, 0), LEATHER],
			["box", Vector3(0.05, 0.04, 0.11), Vector3(-0.005, 0.03, 0.03), Vector3(0, 45, 0), LEATHER],
			["box", Vector3(0.14, 0.05, 0.20), Vector3(0.10, 0.03, -0.03), Vector3(0, -20, 0), LEATHER.darkened(0.15)],
			["box", Vector3(0.14, 0.055, 0.05), Vector3(-0.112, 0.03, -0.10), Vector3(0, 12, 0), CANVAS]],
		"pry_bar": [["box", Vector3(0.56, 0.04, 0.05), Vector3(-0.02, 0.03, 0.0), Vector3(0, 25, 0), RED],
			["box", Vector3(0.11, 0.045, 0.05), Vector3(0.26, 0.03, -0.09), Vector3(0, -35, 0), STEEL],
			["box", Vector3(0.07, 0.025, 0.06), Vector3(-0.29, 0.03, 0.12), Vector3(0, 25, 0), STEEL]],
		"hand_line": [["torus", Vector3(0.26, 0.09, 0.26), Vector3(-0.05, 0.05, 0.0), Vector3(0, 0, 0), WOOD],
			["torus", Vector3(0.19, 0.05, 0.19), Vector3(-0.05, 0.06, 0.0), Vector3(0, 0, 0), TIN],
			["box", Vector3(0.20, 0.008, 0.008), Vector3(0.15, 0.04, 0.07), Vector3(0, -20, 0), TIN],
			["sphere", Vector3(0.05, 0.05, 0.05), Vector3(0.25, 0.04, 0.10), Vector3(0, 0, 0), RED]],
		"eel_trap": [["torus", Vector3(0.26, 0.03, 0.26), Vector3(-0.20, 0.13, 0.0), Vector3(0, 0, 90), COPPER],
			["torus", Vector3(0.26, 0.03, 0.26), Vector3(0.0, 0.13, 0.0), Vector3(0, 0, 90), COPPER],
			["torus", Vector3(0.18, 0.03, 0.18), Vector3(0.20, 0.13, 0.0), Vector3(0, 0, 90), COPPER],
			["box", Vector3(0.42, 0.014, 0.014), Vector3(0.0, 0.25, 0.0), Vector3(0, 0, -4), STEEL],
			["box", Vector3(0.42, 0.014, 0.014), Vector3(0.0, 0.02, 0.0), Vector3(0, 0, 4), STEEL],
			["box", Vector3(0.42, 0.014, 0.014), Vector3(0.0, 0.13, 0.12), Vector3(0, 6, 0), STEEL],
			["box", Vector3(0.42, 0.014, 0.014), Vector3(0.0, 0.13, -0.12), Vector3(0, -6, 0), STEEL]],
		"spring_steel": [["box", Vector3(0.52, 0.025, 0.10), Vector3(0.0, 0.03, 0.0), Vector3(0, 20, 0), STEEL.darkened(0.3)],
			["box", Vector3(0.40, 0.025, 0.10), Vector3(0.0, 0.058, 0.0), Vector3(0, 20, 0), STEEL],
			["box", Vector3(0.26, 0.025, 0.10), Vector3(0.0, 0.086, 0.0), Vector3(0, 20, 0), STEEL.darkened(0.15)],
			["box", Vector3(0.05, 0.11, 0.12), Vector3(0.0, 0.06, 0.0), Vector3(0, 20, 0), RUST]],
		"raw_eel": [["torus", Vector3(0.34, 0.12, 0.34), Vector3(0.0, 0.04, 0.0), Vector3(0, 0, 0), DARK.lightened(0.18)],
			["sphere", Vector3(0.16, 0.07, 0.09), Vector3(0.14, 0.07, 0.07), Vector3(0, -40, 0), DARK.lightened(0.25)],
			["sphere", Vector3(0.022, 0.022, 0.022), Vector3(0.18, 0.105, 0.09), Vector3(0, 0, 0), HAT]],
		"raw_mudcarp": [["sphere", Vector3(0.46, 0.14, 0.26), Vector3(0.0, 0.08, 0.0), Vector3(0, 0, 0), LEATHER.lightened(0.25)],
			["prism", Vector3(0.20, 0.15, 0.04), Vector3(-0.28, 0.08, 0.0), Vector3(90, 0, -90), LEATHER],
			["prism", Vector3(0.14, 0.08, 0.03), Vector3(-0.02, 0.09, -0.14), Vector3(90, 0, 0), LEATHER],
			["sphere", Vector3(0.04, 0.04, 0.04), Vector3(0.14, 0.14, 0.08), Vector3(0, 0, 0), DARK]],
		"shiv": [["box", Vector3(0.24, 0.015, 0.06), Vector3(0.08, 0.02, 0.0), Vector3(0, 0, 0), STEEL],
			["prism", Vector3(0.06, 0.10, 0.015), Vector3(0.25, 0.02, 0.0), Vector3(90, 0, -90), STEEL],
			["box", Vector3(0.17, 0.04, 0.055), Vector3(-0.12, 0.025, 0.0), Vector3(0, 0, 0), DARK],
			["box", Vector3(0.03, 0.045, 0.06), Vector3(-0.09, 0.025, 0.0), Vector3(0, 0, 0), CLOTH]],
		"welding_mask": [["box", Vector3(0.28, 0.09, 0.34), Vector3(0.0, 0.05, 0.0), Vector3(0, 15, 0), DARK.lightened(0.12)],
			["box", Vector3(0.16, 0.02, 0.08), Vector3(0.01, 0.10, -0.04), Vector3(0, 15, 0), STEEL],
			["box", Vector3(0.12, 0.022, 0.05), Vector3(0.01, 0.105, -0.04), Vector3(0, 15, 0), DARK],
			["box", Vector3(0.30, 0.03, 0.04), Vector3(-0.04, 0.03, 0.16), Vector3(0, 15, 0), LEATHER]],
		"cooked_canal_fish": [["sphere", Vector3(0.40, 0.10, 0.16), Vector3(0.0, 0.06, 0.0), Vector3(0, 0, 0), WRAP],
			["prism", Vector3(0.14, 0.13, 0.03), Vector3(-0.24, 0.06, 0.0), Vector3(90, 0, -90), LEATHER],
			["box", Vector3(0.025, 0.012, 0.13), Vector3(-0.04, 0.11, 0.0), Vector3(0, 25, 0), LEATHER],
			["box", Vector3(0.025, 0.012, 0.13), Vector3(0.07, 0.11, 0.0), Vector3(0, 25, 0), LEATHER]],
		"cooked_eel": [["torus", Vector3(0.32, 0.11, 0.32), Vector3(0.0, 0.04, 0.0), Vector3(0, 0, 0), LEATHER],
			["sphere", Vector3(0.15, 0.07, 0.09), Vector3(0.13, 0.07, 0.07), Vector3(0, -40, 0), WRAP.darkened(0.2)],
			["torus", Vector3(0.28, 0.02, 0.28), Vector3(0.0, 0.07, 0.0), Vector3(0, 0, 0), WRAP]],
		"cooked_mudcarp": [["sphere", Vector3(0.46, 0.13, 0.25), Vector3(0.0, 0.07, 0.0), Vector3(0, 0, 0), WRAP.darkened(0.25)],
			["prism", Vector3(0.20, 0.15, 0.04), Vector3(-0.28, 0.07, 0.0), Vector3(90, 0, -90), LEATHER.darkened(0.2)],
			["box", Vector3(0.03, 0.012, 0.20), Vector3(-0.05, 0.138, 0.0), Vector3(0, 25, 0), DARK.lightened(0.15)],
			["box", Vector3(0.03, 0.012, 0.20), Vector3(0.07, 0.138, 0.0), Vector3(0, 25, 0), DARK.lightened(0.15)]],
		"burnt_fish": [["sphere", Vector3(0.36, 0.08, 0.14), Vector3(0.0, 0.045, 0.0), Vector3(0, 0, 0), DARK],
			["prism", Vector3(0.12, 0.11, 0.025), Vector3(-0.21, 0.045, 0.0), Vector3(90, 0, -90), DARK],
			["box", Vector3(0.07, 0.015, 0.05), Vector3(0.04, 0.085, 0.01), Vector3(0, 30, 0), STEEL.darkened(0.2)]],
		"grip_brace": [["cylinder", Vector3(0.16, 0.34, 0.16), Vector3(-0.02, 0.09, 0.0), Vector3(0, 20, 90), STEEL],
			["cylinder", Vector3(0.18, 0.05, 0.18), Vector3(-0.14, 0.09, 0.044), Vector3(0, 20, 90), LEATHER],
			["cylinder", Vector3(0.18, 0.05, 0.18), Vector3(0.09, 0.09, -0.04), Vector3(0, 20, 90), LEATHER],
			["box", Vector3(0.30, 0.04, 0.05), Vector3(-0.02, 0.19, 0.0), Vector3(0, 20, 0), DARK],
			["box", Vector3(0.07, 0.045, 0.055), Vector3(0.02, 0.20, -0.015), Vector3(0, 20, 0), TEAL],
			["box", Vector3(0.10, 0.04, 0.12), Vector3(0.20, 0.05, -0.08), Vector3(0, 20, 0), RUST]],
		"charge_cell": [["cylinder", Vector3(0.14, 0.32, 0.14), Vector3(0.0, 0.07, 0.0), Vector3(0, 30, 90), DARK],
			["cylinder", Vector3(0.145, 0.10, 0.145), Vector3(0.0, 0.07, 0.0), Vector3(0, 30, 90), TEAL],
			["torus", Vector3(0.17, 0.02, 0.17), Vector3(-0.07, 0.07, 0.04), Vector3(0, 30, 90), COPPER],
			["cylinder", Vector3(0.06, 0.37, 0.06), Vector3(0.0, 0.07, 0.0), Vector3(0, 30, 90), TIN]],
		"pipe_length": [["cylinder", Vector3(0.08, 0.55, 0.08), Vector3(0.0, 0.05, 0.0), Vector3(0, 25, 90), STEEL],
			["torus", Vector3(0.10, 0.02, 0.10), Vector3(-0.12, 0.05, -0.06), Vector3(0, 25, 90), STEEL.darkened(0.25)],
			["torus", Vector3(0.10, 0.02, 0.10), Vector3(0.12, 0.05, 0.06), Vector3(0, 25, 90), STEEL.darkened(0.25)]],
		"service_tag": [["box", Vector3(0.12, 0.012, 0.07), Vector3(0.0, 0.02, 0.0), Vector3(0, 15, 0), WRAP.lightened(0.1)],
			["cylinder", Vector3(0.02, 0.016, 0.02), Vector3(-0.045, 0.026, 0.0), Vector3(0, 0, 0), DARK]],
		"nails": [["cylinder", Vector3(0.025, 0.30, 0.025), Vector3(0.0, 0.03, -0.08), Vector3(0, 20, 90), STEEL],
			["cylinder", Vector3(0.07, 0.02, 0.07), Vector3(0.14, 0.035, -0.13), Vector3(0, 20, 90), STEEL],
			["cylinder", Vector3(0.025, 0.30, 0.025), Vector3(0.02, 0.03, 0.02), Vector3(0, -30, 90), TIN],
			["cylinder", Vector3(0.07, 0.02, 0.07), Vector3(0.15, 0.035, 0.095), Vector3(0, -30, 90), TIN],
			["cylinder", Vector3(0.025, 0.30, 0.025), Vector3(-0.03, 0.03, 0.11), Vector3(0, 10, 90), STEEL],
			["cylinder", Vector3(0.07, 0.02, 0.07), Vector3(0.12, 0.035, 0.084), Vector3(0, 10, 90), STEEL]],
		"nail_gun": [["box", Vector3(0.34, 0.09, 0.14), Vector3(0.0, 0.05, -0.03), Vector3(0, 0, 0), HAT],
			["box", Vector3(0.08, 0.07, 0.18), Vector3(-0.09, 0.04, 0.11), Vector3(0, 15, 0), DARK],
			["box", Vector3(0.12, 0.05, 0.05), Vector3(0.22, 0.05, -0.04), Vector3(0, 0, 0), STEEL]],
	}
	for name: String in models:
		_save(DIR + name + ".tscn", name, models[name])
	_props()

	# What shows on a character. The hat is fitted: placed as around the body the model was skinned with (it faces +z).
	# Things in a hand are placed from the wrist: +y runs down the hand, +z away from the body, and forwards is -x for
	# the right hand and +x for the left. The metadata says which bone carries a piece, or which part of the model it
	# brings out.
	var head := Vector3(0.0, BRIM, 0.045)
	_save(WORN_DIR + "hard_hat.tscn", "hard_hat", [
		["dome", Vector3(0.27, 0.125, 0.30), head, Vector3(0, 0, 0), HAT],
		["cylinder", Vector3(0.31, 0.014, 0.31), head + Vector3(0.0, 0.0, 0.012), Vector3(0, 0, 0), HAT.darkened(0.15)],
		["box", Vector3(0.045, 0.02, 0.13), head + Vector3(0.0, 0.118, 0.0), Vector3(0, 0, 0), HAT.darkened(0.15)]],
		{"bone": "Head", "fitted": true, "hair": "trim", "brim": BRIM})
	# Held by the end of the handle, the jaws forwards and down.
	var turn := Basis(Vector3.BACK, deg_to_rad(140.0)) * Basis(Vector3.RIGHT, deg_to_rad(90.0))
	var grip := Transform3D(turn.scaled_local(Vector3.ONE * 0.8), Vector3(0.0, 0.07, -0.01)) 		* Transform3D(Basis.IDENTITY, Vector3(0.17, -0.05, 0.0))
	_save(WORN_DIR + "pipe_wrench.tscn", "pipe_wrench", models.pipe_wrench, {"bone": "Wrist.R"}, grip)
	# Held by the plain end, the hook forwards.
	var lever := Transform3D(turn, Vector3(0.0, 0.07, -0.01)) * Transform3D(Basis.IDENTITY, Vector3(0.20, -0.025, 0.0))
	_save(WORN_DIR + "pry_bar.tscn", "pry_bar", models.pry_bar, {"bone": "Wrist.R"}, lever)
	# Held by the pistol grip, the nose forwards and the magazine ahead of the fingers.
	_save(WORN_DIR + "nail_gun.tscn", "nail_gun", [
		["box", Vector3(0.30, 0.11, 0.09), Vector3(-0.08, 0.17, 0.0), Vector3(0, 0, 0), HAT],
		["box", Vector3(0.07, 0.15, 0.065), Vector3(0.01, 0.08, 0.0), Vector3(0, 0, 12), DARK],
		["box", Vector3(0.11, 0.05, 0.05), Vector3(-0.28, 0.18, 0.0), Vector3(0, 0, 0), STEEL],
		["box", Vector3(0.06, 0.10, 0.05), Vector3(-0.16, 0.08, 0.0), Vector3(0, 0, -14), STEEL]],
		{"bone": "Wrist.R"})
	# Held by the taped end, the blade forwards.
	var blade := Transform3D(turn, Vector3(0.0, 0.07, -0.01)) * Transform3D(Basis.IDENTITY, Vector3(0.12, -0.025, 0.0))
	_save(WORN_DIR + "shiv.tscn", "shiv", models.shiv, {"bone": "Wrist.R"}, blade)
	# Worn down over the face on a head band.
	_save(WORN_DIR + "welding_mask.tscn", "welding_mask", [
		["box", Vector3(0.24, 0.26, 0.04), Vector3(0.0, 1.66, 0.205), Vector3(0, 0, 0), DARK.lightened(0.12)],
		["box", Vector3(0.05, 0.24, 0.10), Vector3(-0.135, 1.66, 0.165), Vector3(0, -18, 0), DARK.lightened(0.08)],
		["box", Vector3(0.05, 0.24, 0.10), Vector3(0.135, 1.66, 0.165), Vector3(0, 18, 0), DARK.lightened(0.08)],
		["box", Vector3(0.14, 0.06, 0.012), Vector3(0.0, 1.69, 0.23), Vector3(0, 0, 0), STEEL],
		["box", Vector3(0.11, 0.035, 0.014), Vector3(0.0, 1.69, 0.232), Vector3(0, 0, 0), DARK],
		["torus", Vector3(0.30, 0.035, 0.30), Vector3(0.0, 1.76, 0.045), Vector3(0, 0, 0), LEATHER]],
		{"bone": "Head", "fitted": true})
	# Flat against the outside of the left hand.
	var palm := Vector3(0.0, 0.07, 0.05)
	_save(WORN_DIR + "bin_lid.tscn", "bin_lid", [
		["cylinder", Vector3(0.46, 0.03, 0.46), palm, Vector3(90, 0, 0), TIN],
		["cylinder", Vector3(0.30, 0.03, 0.30), palm + Vector3(0.0, 0.0, 0.025), Vector3(90, 0, 0), STEEL],
		["torus", Vector3(0.14, 0.05, 0.14), palm + Vector3(0.0, 0.0, 0.05), Vector3(90, 0, 0), DARK]],
		{"bone": "Wrist.L"})
	_save(WORN_DIR + "canvas_pack.tscn", "canvas_pack", [], {"body_part": "Backpack"})
	quit()

## Things that stand in the world. An object's origin is the middle of its anchor tile, and a bigger footprint runs
## east (+x) and north (-z).
func _props() -> void:
	var spool := [
		["cylinder", Vector3(0.86, 0.09, 0.86), Vector3(0.0, 0.05, 0.0), Vector3(0, 0, 0), WOOD.darkened(0.2)],
		["cylinder", Vector3(0.50, 0.46, 0.50), Vector3(0.0, 0.32, 0.0), Vector3(0, 0, 0), COPPER.darkened(0.2)],
		["torus", Vector3(0.62, 0.12, 0.62), Vector3(0.0, 0.24, 0.0), Vector3(3, 0, 0), COPPER],
		["torus", Vector3(0.58, 0.12, 0.58), Vector3(0.0, 0.42, 0.0), Vector3(-4, 0, 2), COPPER.lightened(0.1)],
		["cylinder", Vector3(0.86, 0.09, 0.86), Vector3(0.0, 0.59, 0.0), Vector3(0, 0, 0), WOOD],
		["cylinder", Vector3(0.16, 0.02, 0.16), Vector3(0.0, 0.64, 0.0), Vector3(0, 0, 0), DARK]]
	_save("res://models/cable_spool.tscn", "cable_spool", spool)

	var foam := Color(0.72, 0.80, 0.78)
	_spot("fishing_spot", foam, 3)
	_spot("eel_run", Color(0.64, 0.74, 0.52), 4)
	_spot("deep_water", Color(0.46, 0.62, 0.76), 2)

## Rings on the water with a few bubbles. `still` tells the character code there is nobody here to animate.
func _spot(name: String, color: Color, count: int) -> void:
	var root := Node3D.new()
	root.name = name.to_pascal_case()
	root.set_meta("still", true)
	root.set_script(load("res://models/ripple.gd"))
	for i in count:
		_add(root, "Ring%d" % i, "torus", Vector3(0.84, 0.05, 0.84), Vector3(0.0, 0.03, 0.0), color)
	for at: Vector3 in [Vector3(0.10, 0.04, -0.06), Vector3(-0.12, 0.03, 0.08), Vector3(0.02, 0.03, 0.14)]:
		_add(root, "Bubble", "sphere", Vector3(0.09, 0.07, 0.09), at, color.lightened(0.2))
	_write("res://models/spots/%s.tscn" % name, root)

func _add(root: Node3D, name: String, shape: String, size: Vector3, at: Vector3, color: Color) -> void:
	var node := MeshInstance3D.new()
	node.name = name
	node.mesh = _mesh(shape, size, color)
	node.position = at
	root.add_child(node, true)
	node.owner = root

func _write(path: String, root: Node3D) -> void:
	DirAccess.make_dir_recursive_absolute(path.get_base_dir())
	var scene := PackedScene.new()
	scene.pack(root)
	var error := ResourceSaver.save(scene, path)
	print(path, " ", error_string(error))
	root.free()

func _save(path: String, name: String, parts: Array, meta := {}, place := Transform3D.IDENTITY) -> void:
	DirAccess.make_dir_recursive_absolute(path.get_base_dir())
	var root := Node3D.new()
	root.name = name.to_pascal_case()
	for key: String in meta:
		root.set_meta(key, meta[key])
	for part: Array in parts:
		var node := MeshInstance3D.new()
		node.mesh = _mesh(part[0], part[1], part[4])
		node.position = part[2]
		node.rotation_degrees = part[3]
		node.transform = place * node.transform
		root.add_child(node)
		node.owner = root
	_write(path, root)

func _mesh(shape: String, size: Vector3, color: Color) -> Mesh:
	var material := StandardMaterial3D.new()
	material.albedo_color = color
	material.roughness = 0.75
	var mesh: PrimitiveMesh
	match shape:
		"box":
			mesh = BoxMesh.new()
			mesh.size = size
		"prism":
			mesh = PrismMesh.new()
			mesh.size = size
		"cylinder":
			mesh = CylinderMesh.new()
			mesh.top_radius = size.x / 2.0
			mesh.bottom_radius = size.x / 2.0
			mesh.height = size.y
			mesh.radial_segments = 12
		"sphere":
			# A unit-wide ball squashed to size would need a scaled node, so build the squashed one.
			var ball := SphereMesh.new()
			ball.radius = 0.5
			ball.height = 1.0
			ball.radial_segments = 12
			ball.rings = 6
			var tool := SurfaceTool.new()
			tool.append_from(ball, 0, Transform3D(Basis.from_scale(size), Vector3.ZERO))
			tool.set_material(material)
			return tool.commit()
		"dome":
			# The top half of a ball, `size.y` high above its position.
			var half := SphereMesh.new()
			half.radius = 0.5
			half.height = 0.5
			half.is_hemisphere = true
			half.radial_segments = 16
			half.rings = 6
			var builder := SurfaceTool.new()
			builder.append_from(half, 0, Transform3D(Basis.from_scale(Vector3(size.x, size.y * 2.0, size.z)), Vector3.ZERO))
			builder.set_material(material)
			return builder.commit()
		"torus":
			mesh = TorusMesh.new()
			mesh.outer_radius = size.x / 2.0
			mesh.inner_radius = size.x / 2.0 - size.y / 2.0
			mesh.rings = 24
			mesh.ring_segments = 8
	mesh.material = material
	return mesh
