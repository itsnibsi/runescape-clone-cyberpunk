## The rendered icon of an item.

## `key` is the content key (`item.rag`); null if there is no such picture.
static func of(key: String) -> Texture2D:
	var path := "res://icons/%s.png" % key.trim_prefix("item.")
	return load(path) if ResourceLoader.exists(path) else null
