extends Node
## Headless check of the UI gallery, run with `-- --quit-after-gallery-smoke`. No server. Builds every state on the
## stage at each screen size and then all at once. Prints `GALLERY_OK` or `GALLERY_FAIL:<reason>`. It does not judge
## looks.

func run(_args: PackedStringArray) -> void:
	var gallery: Control = load("res://gallery.tscn").instantiate()
	add_child(gallery)
	await get_tree().process_frame
	if gallery.states.is_empty():
		return _fail("no states")
	for screen in gallery.SCREENS.size():
		gallery.set_screen(screen)
		var bounds := Rect2(Vector2.ZERO, Vector2(gallery.SCREENS[screen]))
		for index in gallery.states.size():
			var title: String = gallery.states[index].name
			if not gallery.show_state(index):
				return _fail("'%s' did not build" % title)
			for i in 3:
				await get_tree().process_frame
			var rect: Rect2 = gallery.shown.get_global_rect()
			if not gallery.shown.is_visible_in_tree() or rect.size.x <= 0.0 or rect.size.y <= 0.0:
				return _fail("'%s' shows nothing" % title)
			if not bounds.encloses(rect):
				return _fail("'%s' leaves a %s screen: %s" % [title, bounds.size, rect])
	var broken: PackedStringArray = gallery.show_all(true)
	for i in 3:
		await get_tree().process_frame
	if not broken.is_empty():
		return _fail("all at once, these did not build: %s" % ", ".join(broken))
	print("GALLERY_OK")
	get_tree().quit(0)

func _fail(reason: String) -> void:
	print("GALLERY_FAIL:", reason)
	get_tree().quit(1)
