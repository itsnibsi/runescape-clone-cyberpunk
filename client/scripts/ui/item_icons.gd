## The rendered icon of an item.

## Kept for good: a texture drawn and then let go is freed before it reaches the screen, and shows as a white square.
static var _loaded := {}  # path -> Texture2D

## `key` is the content key (`item.rag`); null if there is no such picture.
static func of(key: String) -> Texture2D:
	var path := "res://icons/%s.png" % key.trim_prefix("item.")
	if not _loaded.has(path):
		_loaded[path] = load(path) if ResourceLoader.exists(path) else null
		if _loaded[path] == null and OS.is_debug_build() and FileAccess.file_exists(path):
			# Drawn by the data editor and not imported yet.
			_loaded[path] = ImageTexture.create_from_image(Image.load_from_file(path))
	return _loaded[path]

## A picture that has just been drawn again.
static func replace(key: String, image: Image) -> void:
	_loaded["res://icons/%s.png" % key.trim_prefix("item.")] = ImageTexture.create_from_image(image)
