## The author's favourites and recently used keys, kept between sessions.

const PATH := "user://editor_palette.json"
const RECENT_MAX := 24

var favourites: Array = []
## Newest first.
var recent: Array = []
var path := PATH

func load_from(file := PATH) -> void:
	path = file
	favourites = []
	recent = []
	if not FileAccess.file_exists(path):
		return
	var parsed: Variant = JSON.parse_string(FileAccess.get_file_as_string(path))
	if parsed is Dictionary:
		favourites = _strings(parsed.get("favourites"))
		recent = _strings(parsed.get("recent"))

func is_favourite(key: String) -> bool:
	return favourites.has(key)

func toggle_favourite(key: String) -> void:
	if favourites.has(key):
		favourites.erase(key)
	else:
		favourites.append(key)
	_save()

func used(key: String) -> void:
	recent.erase(key)
	recent.push_front(key)
	recent.resize(mini(recent.size(), RECENT_MAX))
	_save()

func _save() -> void:
	var file := FileAccess.open(path, FileAccess.WRITE)
	if file != null:
		file.store_string(JSON.stringify({"favourites": favourites, "recent": recent}, "\t") + "\n")

static func _strings(value: Variant) -> Array:
	var out: Array = []
	if value is Array:
		for item: Variant in value:
			if item is String:
				out.append(item)
	return out
