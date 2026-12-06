extends Node

func _ready() -> void:
	var args := OS.get_cmdline_user_args()
	if "--quit-after-net-smoke" in args:
		var smoke: Node = load("res://scripts/net_smoke.gd").new()
		add_child(smoke)
		smoke.run(args)
		return
	var hello = ClassDB.instantiate("Hello")
	print("EXT_OK:", hello.display_name())
	if "--quit-after-smoke" in args:
		get_tree().quit()
