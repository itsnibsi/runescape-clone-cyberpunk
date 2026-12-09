extends Label3D
## Words over something in the world: names, speech and ground items. They face the camera, show through walls and are
## the same size in pixels whatever the zoom or the window's height.

## `pixel_size` times the viewport's height. Gives the sizes chosen on a 720 px tall window.
const PER_HEIGHT := 0.648

func _init() -> void:
	billboard = BaseMaterial3D.BILLBOARD_ENABLED
	no_depth_test = true
	# Words are drawn over everything transparent, water included, whatever the sort order of the moment.
	render_priority = 10
	outline_render_priority = 9
	fixed_size = true
	outline_size = 6

func _enter_tree() -> void:
	get_viewport().size_changed.connect(_fit)
	_fit()

func _exit_tree() -> void:
	get_viewport().size_changed.disconnect(_fit)

func _fit() -> void:
	pixel_size = PER_HEIGHT / maxf(get_viewport().get_visible_rect().size.y, 1.0)
