extends Node
## Headless check of the content workbench, run with `-- --quit-after-workbench-smoke`. No server. Puts every subject on
## the bench, plays every clip, and checks that a changed file is shown and a broken one is not.

const TEMP_DIR := "res://models/drafts"
const TEMP := "res://models/drafts/_workbench_smoke.tscn"
const SCENE := """[gd_scene format=3]

[sub_resource type="BoxMesh" id="b"]
size = Vector3(%s, 1, 1)

[node name="Probe" type="Node3D"]

[node name="Part" type="MeshInstance3D" parent="."]
mesh = SubResource("b")
"""

func run(_args: PackedStringArray) -> void:
	var bench: Node3D = load("res://workbench.tscn").instantiate()
	add_child(bench)
	bench.set_process(false)
	await get_tree().process_frame
	var subjects: Array[String] = bench.Loader.subjects()
	if subjects.size() < 20:
		return _fail("only %d subjects found" % subjects.size())
	var clips := 0
	for subject in subjects:
		if not bench.show_subject(subject):
			return _fail(bench.problem)
		var names: PackedStringArray = bench.clips()
		for index in names.size():
			bench.play_clip(index)
			clips += 1
	if clips == 0:
		return _fail("no animation clips were found")

	DirAccess.make_dir_recursive_absolute(TEMP_DIR)
	_write(SCENE % "1")
	if not bench.show_subject(TEMP) or not is_equal_approx(bench.bounds().size.x, 1.0):
		return _fail("the probe model did not show at 1 m")
	_write(SCENE % "3")
	bench.poll()
	if not is_equal_approx(bench.bounds().size.x, 3.0):
		return _fail("an edited model was not reloaded")
	_write("[gd_scene format=3]\n\n[node name=\"Probe\" type=\"Node\"]\n")
	bench.poll()
	if bench.problem.is_empty() or not is_equal_approx(bench.bounds().size.x, 3.0):
		return _fail("a broken model did not leave the last good one up")
	_write(SCENE % "1")
	bench.poll()
	if not bench.problem.is_empty():
		return _fail("the bench did not recover from a broken model")

	bench.set_copies(Vector2i(20, 1), Vector2.ONE)
	if bench.subject.get_child_count() != 20 or not is_equal_approx(bench.bounds().size.x, 20.0):
		return _fail("a row of 20 copies did not come out 20 m long")
	for view in 4:
		bench.set_view(view)
	bench.set_view(0)

	bench.show_subject("res://models/characters/traveller.tscn")
	bench.leave()
	for i in 5:
		await get_tree().create_timer(0.1).timeout
	if bench._departure.gone() <= 0.0:
		return _fail("the departure effect did not run")

	bench.frame()
	var from: Vector3 = bench._target
	_key(KEY_W, true)
	bench._fly(0.5)
	_key(KEY_W, false)
	if bench._target.is_equal_approx(from):
		return _fail("W did not move the camera")

	DirAccess.remove_absolute(TEMP)
	print("WORKBENCH_OK:%d subjects, %d clips" % [subjects.size(), clips])
	get_tree().quit()

func _key(key: Key, down: bool) -> void:
	var event := InputEventKey.new()
	event.physical_keycode = key
	event.pressed = down
	Input.parse_input_event(event)
	Input.flush_buffered_events()

func _write(text: String) -> void:
	var file := FileAccess.open(TEMP, FileAccess.WRITE)
	file.store_string(text)
	file.close()

func _fail(why: String) -> void:
	DirAccess.remove_absolute(TEMP)
	print("WORKBENCH_FAIL:", why)
	get_tree().quit(1)
