extends RefCounted
## The settings kept as `graphics`: the display, the camera and the sound. What each starts as, and what applying it does.

const AirSound := preload("res://scripts/air_sound.gd")
const FightSound := preload("res://scripts/fight_sound.gd")

const DEFAULTS := {"fullscreen": false, "vsync": true, "frame_cap": 0, "camera_speed": 100, "see_through": true, "controls": 0,
	"volume": 80, "air_volume": 80, "fight_volume": 80, "camera_kick": true}

## `value` as something `name` can be set to, whatever the settings file said.
static func clean(name: String, value: Variant) -> Variant:
	match name:
		"frame_cap":
			return clampi(int(value), 0, 360)
		"camera_speed":
			return clampi(int(value), 25, 300)
		"controls":
			return clampi(int(value), 0, 2)
		"volume", "air_volume", "fight_volume":
			return clampi(int(value), 0, 100)
	return bool(value)

static func apply(name: String, value: Variant, rig: Node3D) -> void:
	match name:
		"fullscreen":
			DisplayServer.window_set_mode(DisplayServer.WINDOW_MODE_FULLSCREEN if value else DisplayServer.WINDOW_MODE_WINDOWED)
		"vsync":
			DisplayServer.window_set_vsync_mode(DisplayServer.VSYNC_ENABLED if value else DisplayServer.VSYNC_DISABLED)
		"frame_cap":
			Engine.max_fps = value
		"camera_speed":
			rig.speed = value / 100.0
		"volume":
			AirSound.set_loudness(&"Master", value)
		"air_volume":
			AirSound.set_loudness(AirSound.BUS, value)
		"fight_volume":
			FightSound.make_bus()
			AirSound.set_loudness(FightSound.BUS, value)
		"camera_kick":
			rig.kicks = value
		"controls":
			rig.controls = value
