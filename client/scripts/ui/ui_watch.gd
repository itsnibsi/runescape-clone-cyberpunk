extends Timer
## In developer builds: takes up `content/ui` when a file in it changes, while the game runs. Every file is read together;
## with an error in any, what was there stays.

const UiTheme := preload("res://scripts/ui/ui_theme.gd")
const BuiltWindow := preload("res://scripts/ui/built_window.gd")
const ContentFolder := preload("res://scripts/content_folder.gd")
const EVERY := 0.5

## The new files are on screen, or `error` says why not.
signal reloaded(error: String)

var folder := ContentFolder.path().path_join("ui")

var _taken := _look()
var _seen := _taken

func _init() -> void:
	wait_time = EVERY
	autostart = true
	timeout.connect(check)

## A change is taken once it has stayed the same for one look, or a file could be read half written.
func check() -> void:
	var now := _look()
	var settled := now == _seen
	_seen = now
	if settled and now != _taken:
		_taken = now
		reloaded.emit(take())

## Read the files again and show them. Returns what is wrong, or "".
func take() -> String:
	var wrong := UiTheme.reload()
	return wrong if not wrong.is_empty() else BuiltWindow.reload_all(get_tree())

func _look() -> Dictionary:
	var marks := {}
	for file in DirAccess.get_files_at(folder):
		if file.get_extension() == "toml":
			marks[file] = FileAccess.get_md5(folder.path_join(file))
	return marks
