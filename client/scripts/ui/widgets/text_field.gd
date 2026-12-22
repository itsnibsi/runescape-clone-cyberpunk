extends LineEdit
## A line of text to type in. Enter or a click anywhere else leaves it, or the ability and camera keys would go on typing.

func _init() -> void:
	text_submitted.connect(func(_text: String) -> void: release_focus())

func _input(event: InputEvent) -> void:
	var click := event as InputEventMouseButton
	if click != null and click.pressed and has_focus() and not get_global_rect().has_point(click.position):
		release_focus()
