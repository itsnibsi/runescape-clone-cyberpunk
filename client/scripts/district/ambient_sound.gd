extends Node3D
## Sounds that belong to a spot: each plays its tune every so often, heard only nearby (3D). A sound is
## `{file, at, range, every, walk?}` and `sound_dir` names the folder under `res://sounds/`. One with `walk` is a crossing
## beep and plays only while the nearest signal says the way is clear.

var life
var _sounds: Array[Dictionary] = []

func start(data: Dictionary) -> void:
	for spec: Dictionary in data.get("sounds", []):
		var path := "res://sounds/%s/%s.wav" % [data.get("sound_dir", ""), spec.file]
		if not ResourceLoader.exists(path):
			continue
		var player := AudioStreamPlayer3D.new()
		player.stream = load(path)
		player.position = Vector3(spec.at[0], spec.at[1], spec.at[2])
		player.max_distance = float(spec.range)
		player.unit_size = float(spec.range) / 5.0
		player.volume_db = -8.0
		add_child(player)
		_sounds.append({"player": player, "every": float(spec.every), "walk": spec.get("walk", false),
				"wait": life.rng.randf() * minf(float(spec.every), 12.0)})

func _process(delta: float) -> void:
	for sound: Dictionary in _sounds:
		sound.wait -= delta
		if sound.wait > 0.0:
			continue
		sound.wait = sound.every
		var player: AudioStreamPlayer3D = sound.player
		if player.position.distance_to(life.focus) > player.max_distance:
			continue
		if sound.walk and life.traffic != null and not life.traffic.may_walk(player.position):
			sound.wait = 1.0
			continue
		player.play()
