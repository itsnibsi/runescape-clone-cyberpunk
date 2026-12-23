extends LineEdit
## A line of text to type in. Enter or a click anywhere else leaves it, or the ability and camera keys would go on typing.

## Another decides when it is left, as the chat does.
var stays := false

func _init() -> void:
	text_submitted.connect(func(_text: String) -> void:
		if not stays:
			release_focus())

func _input(event: InputEvent) -> void:
	var click := event as InputEventMouseButton
	if not stays and click != null and click.pressed and has_focus() and not get_global_rect().has_point(click.position):
		release_focus()
