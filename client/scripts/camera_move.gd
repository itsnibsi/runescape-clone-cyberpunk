extends RefCounted
## A planned camera movement: keyframes of `yaw`, `pitch`, `distance` and how far `east` and `north` of the followed
## target the camera looks, each `at` a number of seconds from the start,
## eased from one to the next. Each value moves between the keyframes that name it and ignores the others, so the camera
## can rise and come down again in the middle of one long turn. Naming the same value twice holds it still in between.
## Played by `camera_rig.gd`'s `play`.

const CHANNELS: Array[String] = ["yaw", "pitch", "distance", "east", "north"]
## A frame counts for at most this long, so a hitch while the world loads slows the move instead of jumping it.
const LONGEST_FRAME := 1.0 / 20.0

## For each channel, its keyframes as `Vector2(seconds, value)` in order.
var _tracks := {}
var _length := 0.0
var _clock := 0.0

## `start` is where the camera is now; a keyframe `at` 0 overrides it.
func _init(keys: Array, start: Dictionary) -> void:
	for channel in CHANNELS:
		var track: Array[Vector2] = [Vector2(0.0, start[channel])]
		for key: Dictionary in keys:
			if not key.has(channel):
				continue
			if is_equal_approx(key.at, 0.0):
				track[0].y = key[channel]
			else:
				track.append(Vector2(key.at, key[channel]))
		_tracks[channel] = track
		_length = maxf(_length, track[-1].x)

func advance(delta: float) -> Dictionary:
	_clock += minf(delta, LONGEST_FRAME)
	return sample(_clock)

func done() -> bool:
	return _clock >= _length

func sample(time: float) -> Dictionary:
	var out := {}
	for channel in CHANNELS:
		out[channel] = _value(_tracks[channel], time)
	return out

func _value(track: Array[Vector2], time: float) -> float:
	for i in range(1, track.size()):
		var to := track[i]
		if time < to.x:
			var from := track[i - 1]
			var x := clampf((time - from.x) / (to.x - from.x), 0.0, 1.0)
			# Smootherstep: no jolt in speed or in acceleration at either end.
			return lerpf(from.y, to.y, x * x * x * (x * (x * 6.0 - 15.0) + 10.0))
	return track[-1].y
