## A second look, to prove that a look is only data: made from the text of `base.toml` with every colour's lightness turned
## round, plain frames in place of the pictures, other spacing and another typeface for titles. Not for players.

const ContentFolder := preload("res://scripts/content_folder.gd")

static func text() -> String:
	var made := FileAccess.get_file_as_string(ContentFolder.path().path_join("ui/base.toml")).replace("[theme.base.", "[theme.second.")
	var colour := RegEx.create_from_string("\"#([0-9a-f]{6})([0-9a-f]{2})?\"")
	var at := 0
	while true:
		var found := colour.search(made, at)
		if found == null:
			break
		var turned := Color(found.get_string(1))
		turned.ok_hsl_l = 1.0 - turned.ok_hsl_l
		var written := "\"#%s%s\"" % [turned.to_html(false), found.get_string(2)]
		made = made.substr(0, found.get_start()) + written + made.substr(found.get_end())
		at = found.get_start() + written.length()
	var picture := RegEx.create_from_string("\\{ kind = \"image\"[^}]*\\}")
	made = picture.sub(made, "{ kind = \"fill\", color = \"face\", edge = \"steel\", radius = 4 }", true)
	for change: Array in [["pad = 14", "pad = 20"], ["gap = 8", "gap = 12"], ["\"barlow_condensed_semibold\", size = 18", "\"plex_mono\", size = 20"]]:
		made = made.replace(change[0], change[1])
	return made

## The game's files with this look among them, or null.
static func files() -> RefCounted:
	var read: RefCounted = ClassDB.instantiate("UiFiles")
	if not read.load_with(ContentFolder.path(), "ui/second.toml", text()):
		push_error("the second theme: %s" % read.last_error())
		return null
	return read
