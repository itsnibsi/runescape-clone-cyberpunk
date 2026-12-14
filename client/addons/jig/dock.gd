@tool
extends TabContainer
## The Jig panel: one tab per tool. Tools register with `add_tab`; none appears before it exists.

func add_tab(title: String, control: Control) -> void:
	control.name = title
	add_child(control)
