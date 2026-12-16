extends RefCounted
## The settings on the Graphics page: what each starts as, and what applying it does.

const DEFAULTS := {"fullscreen": false, "vsync": true, "frame_cap": 0, "shadows": true, "camera_speed": 100}

## `value` as something `name` can be set to, whatever the settings file said.
static func clean(name: String, value: Variant) -> Variant:
	match name:
		"frame_cap":
			return clampi(int(value), 0, 360)
		"camera_speed":
			return clampi(int(value), 25, 300)
	return bool(value)

static func apply(name: String, value: Variant, sun: DirectionalLight3D, rig: Node3D) -> void:
	match name:
		"fullscreen":
			DisplayServer.window_set_mode(DisplayServer.WINDOW_MODE_FULLSCREEN if value else DisplayServer.WINDOW_MODE_WINDOWED)
		"vsync":
			DisplayServer.window_set_vsync_mode(DisplayServer.VSYNC_ENABLED if value else DisplayServer.VSYNC_DISABLED)
		"frame_cap":
			Engine.max_fps = value
		"shadows":
			sun.shadow_enabled = value
		"camera_speed":
			rig.speed = value / 100.0
