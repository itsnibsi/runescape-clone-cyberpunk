## The rendered icon of an item.

## Kept for good: a texture drawn and then let go is freed before it reaches the screen, and shows as a white square.
static var _loaded := {}  # path -> Texture2D

## `key` is the content key (`item.rag`); null if there is no such picture.
static func of(key: String) -> Texture2D:
	var path := "res://icons/%s.png" % key.trim_prefix("item.")
	if not _loaded.has(path):
		_loaded[path] = load(path) if ResourceLoader.exists(path) else null
	return _loaded[path]
