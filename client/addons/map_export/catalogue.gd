## The object catalogue for the map tools, read once through the `ContentLibrary` extension class.

static var _library: RefCounted

static func library() -> RefCounted:
	if _library == null:
		reload()
	return _library

## Read `content/` again, after editing the definitions.
static func reload() -> void:
	_library = ClassDB.instantiate("ContentLibrary")
	var path := ProjectSettings.globalize_path("res://").path_join("../content").simplify_path()
	if not _library.load(path):
		push_error("content: %s" % _library.last_error())

## The model file of an object key, or "" if there is no such object.
static func model_of(key: String) -> String:
	return library().object(key).get("model", "")
