extends VBoxContainer
## The server scripts of what the data editor shows, edited in place: colours, line numbers, and the content's keys and
## the script functions offered while typing.

const Kit := preload("res://scripts/editor/panels/panel_kit.gd")
const UiTheme := preload("res://scripts/ui/ui_theme.gd")
const WORDS := ["and", "break", "continue", "do", "else", "elseif", "end", "false", "for", "function", "if", "in", "local",
	"nil", "not", "or", "repeat", "return", "then", "true", "until", "while"]
const COMMENT := Color(0.5, 0.52, 0.5)
const STRING := Color(0.72, 0.68, 0.52)
const NUMBER := Color(0.6, 0.7, 0.74)
const KEYWORD := Color(0.83, 0.6, 0.44)

var doc: Object
var file := ""
var code := CodeEdit.new()
var _choice := OptionButton.new()
var _files: Array = []
var _known := PackedStringArray()  # the names in the typings
var _filling := false
var _marked := -1

func _init(document: Object, content_dir: String) -> void:
	doc = document
	size_flags_vertical = Control.SIZE_EXPAND_FILL
	add_theme_constant_override(&"separation", UiTheme.TIGHT)
	_choice.theme_type_variation = &"Chip"
	_choice.focus_mode = Control.FOCUS_NONE
	_choice.size_flags_horizontal = Control.SIZE_SHRINK_BEGIN
	_choice.item_selected.connect(func(at: int) -> void: show_file(_files[at].file, _files[at].line))
	add_child(_choice)
	code.size_flags_vertical = Control.SIZE_EXPAND_FILL
	code.gutters_draw_line_numbers = true
	code.indent_automatic = true
	code.indent_use_spaces = true
	code.auto_brace_completion_enabled = true
	code.auto_brace_completion_highlight_matching = true
	code.highlight_current_line = true
	code.draw_tabs = false
	code.scroll_smooth = true
	code.code_completion_enabled = true
	code.code_completion_prefixes = PackedStringArray(["\"", "'", ".", "_"])
	code.add_theme_font_override(&"font", _mono())
	code.add_theme_color_override(&"font_color", UiTheme.TEXT)
	code.add_theme_color_override(&"background_color", Color.TRANSPARENT)
	code.syntax_highlighter = _colours()
	code.text_changed.connect(_typed)
	code.code_completion_requested.connect(_complete)
	add_child(code)
	var typings := FileAccess.get_file_as_string(content_dir.path_join("scripts/types/server.d.luau"))
	for line: String in typings.split("\n"):
		if line.begins_with("declare "):
			_known.append(line.trim_prefix("declare ").trim_prefix("function ").split("(")[0].split(":")[0])

static func _mono() -> Font:
	var font := SystemFont.new()
	font.font_names = PackedStringArray(["Cascadia Mono", "Consolas", "DejaVu Sans Mono", "monospace"])
	return font

static func _colours() -> CodeHighlighter:
	var out := CodeHighlighter.new()
	out.number_color = NUMBER
	out.symbol_color = UiTheme.TEXT
	out.function_color = UiTheme.TEXT.lightened(0.2)
	out.member_variable_color = UiTheme.TEXT
	for word: String in WORDS:
		out.add_keyword_color(word, KEYWORD)
	out.add_color_region("--", "", COMMENT, true)
	out.add_color_region("\"", "\"", STRING)
	out.add_color_region("'", "'", STRING)
	return out

## `files` are `{file, line}`, the first of them shown unless the one on show is among them.
func offer(files: Array) -> void:
	_files = files
	_choice.clear()
	var at := 0
	for i: int in files.size():
		_choice.add_item(files[i].file.trim_prefix("scripts/server/"))
		if files[i].file == file:
			at = i
	if files.is_empty():
		file = ""
		return
	_choice.select(at)
	if files[at].file != file:
		show_file(files[at].file, files[at].line)
	else:
		reread()

func show_file(which: String, line := 0) -> void:
	file = which
	mark(-1)
	_filling = true
	code.text = doc.script_text(file)
	code.clear_undo_history()
	_filling = false
	if line > 0:
		go_to(line)

## The document changed by other means than typing here: undo, a rename, the disk.
func reread() -> void:
	var now: String = doc.script_text(file)
	if file.is_empty() or now == code.text:
		return
	var at := Vector2i(code.get_caret_column(), code.get_caret_line())
	var scroll := code.scroll_vertical
	_filling = true
	code.text = now
	_filling = false
	code.set_caret_line(mini(at.y, code.get_line_count() - 1))
	code.set_caret_column(at.x)
	code.scroll_vertical = scroll

func go_to(line: int) -> void:
	var at := clampi(line - 1, 0, code.get_line_count() - 1)
	code.set_caret_line(at)
	code.set_caret_column(0)
	code.center_viewport_to_caret.call_deferred()

## Tint the line something is wrong with, or none.
func mark(line: int) -> void:
	if _marked >= 0 and _marked < code.get_line_count():
		code.set_line_background_color(_marked, Color.TRANSPARENT)
	_marked = line - 1 if line > 0 else -1
	if _marked >= 0 and _marked < code.get_line_count():
		code.set_line_background_color(_marked, Color(UiTheme.WORSE, 0.18))

func _typed() -> void:
	if _filling:
		return
	mark(-1)
	doc.write_script(file, code.text, true)
	code.request_code_completion()

## Inside quotes the keys of the content, elsewhere the functions scripts are given.
func _complete() -> void:
	var line := code.get_line(code.get_caret_line()).left(code.get_caret_column())
	var quote := maxi(line.rfind("\""), line.rfind("'"))
	var inside := quote >= 0 and (line.count("\"") % 2 == 1 or line.count("'") % 2 == 1)
	if inside:
		var typed := line.substr(quote + 1)
		var kind := typed.get_slice(".", 0)
		if typed.contains(".") and kind in ["item", "npc", "object", "var", "shop", "stat", "recipe"]:
			# What stands before the dot is there already.
			for key: String in doc.keys(kind):
				code.add_code_completion_option(CodeEdit.KIND_CONSTANT, key, key.get_slice(".", 1), STRING)
	elif not line.ends_with("."):
		for name: String in _known:
			code.add_code_completion_option(CodeEdit.KIND_FUNCTION, name, name, UiTheme.TEXT)
	code.update_code_completion_options(false)
