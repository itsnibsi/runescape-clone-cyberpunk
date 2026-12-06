extends Node

func _ready() -> void:
	var hello = ClassDB.instantiate("Hello")
	print("EXT_OK:", hello.display_name())
	if "--quit-after-smoke" in OS.get_cmdline_user_args():
		get_tree().quit()
