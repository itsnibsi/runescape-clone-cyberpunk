extends Node

## Smoke modes must never hang a CI job: if one is still running after this long, fail loudly.
const SMOKE_WATCHDOG_S := 60.0

func _ready() -> void:
	var args := OS.get_cmdline_user_args()
	if "--quit-after-net-smoke" in args:
		_run_smoke("res://scripts/net_smoke.gd", args)
		return
	if "--quit-after-world-smoke" in args:
		_run_smoke("res://scripts/world_smoke.gd", args)
		return
	for arg in args:
		if arg.begins_with("--screenshot="):
			_run_smoke("res://scripts/dev_screenshot.gd", args)
			return
	var hello = ClassDB.instantiate("Hello")
	print("EXT_OK:", hello.display_name())
	if "--quit-after-smoke" in args:
		get_tree().quit()

func _run_smoke(script_path: String, args: PackedStringArray) -> void:
	get_tree().create_timer(SMOKE_WATCHDOG_S).timeout.connect(func() -> void:
		print("SMOKE_FAIL:watchdog after %ss" % SMOKE_WATCHDOG_S)
		get_tree().quit(1))
	var script: Script = load(script_path)
	if script == null:
		print("SMOKE_FAIL:cannot load ", script_path)
		get_tree().quit(1)
		return
	var smoke: Node = script.new()
	add_child(smoke)
	smoke.run(args)
