extends ScrollContainer
## The lines of the Messages window, newest last: what people say and what the game tells you. Scrolls.

const UiTheme := preload("res://scripts/ui/ui_theme.gd")
const Markup := preload("res://scripts/markup.gd")

const KEPT := 50
const BREAK := "\u200b"  # an invisible place to wrap

var _rows := VBoxContainer.new()
var _follow := true  # stay on the newest line
var _last := ""  # the newest line, if it is a game message, and how many times running it has come
var _times := 0

func _init() -> void:
	theme_type_variation = &"Padded"  # padding round the text, from the interface theme
	horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	mouse_filter = Control.MOUSE_FILTER_PASS
	_rows.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_rows.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	add_child(_rows)
	# The bar learns the new height after layout, so that is when to move to the end.
	var bar := get_v_scroll_bar()
	bar.changed.connect(func() -> void:
		if _follow:
			bar.value = bar.max_value)
	bar.value_changed.connect(func(value: float) -> void: _follow = value >= bar.max_value - bar.page - 1.0)

## With a `speaker`, their name leads in its colour; without one it is a game message. `text` may carry markup (`markup.gd`); the server has already stripped it from what players type.
func add_line(text: String, speaker := "", speaker_color := UiTheme.CHAT_PLAYER) -> void:
	# The same game message again is counted on the line it already has, so steady work does not fill the window.
	if speaker.is_empty() and text == _last and _rows.get_child_count() > 0:
		_times += 1
		var newest: RichTextLabel = _rows.get_child(_rows.get_child_count() - 1)
		newest.set_meta(&"times", _times)
		newest.set_meta(&"text", "%s (x%d)" % [text, _times])
		_fill(newest, newest.get_meta(&"text"), speaker, speaker_color)
		return
	_last = text if speaker.is_empty() else ""
	_times = 1
	var label := RichTextLabel.new()
	label.set_meta(&"text", text)
	label.set_meta(&"once", text)
	label.set_meta(&"times", 1)
	label.theme_type_variation = &"ChatLine"
	label.fit_content = true
	label.scroll_active = false
	label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	label.mouse_filter = Control.MOUSE_FILTER_IGNORE
	label.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_rows.add_child(label)
	_fill(label, text, speaker, speaker_color)
	# Which words are too long depends on the width, so a resized window fills its lines again.
	label.resized.connect(func() -> void:
		if label.size.x != label.get_meta(&"width"):
			_fill(label, label.get_meta(&"text"), speaker, speaker_color), CONNECT_DEFERRED)
	while _rows.get_child_count() > KEPT:
		var oldest := _rows.get_child(0)
		_rows.remove_child(oldest)
		oldest.queue_free()

func _fill(label: RichTextLabel, text: String, speaker: String, speaker_color: Color) -> void:
	label.set_meta(&"width", label.size.x)
	label.clear()
	var lead := "" if speaker.is_empty() else speaker + ": "
	if not lead.is_empty():
		label.push_color(speaker_color)
		label.add_text(lead)
		label.pop()
	var first := true
	for span: Dictionary in Markup.spans(text):
		var tint: Variant = span.color if span.color != null else (UiTheme.CHAT_GAME if lead.is_empty() else null)
		if tint != null:
			label.push_color(tint)
		if span.bold:
			label.push_bold()
		if span.italic:
			label.push_italics()
		label.add_text(_breakable(label, span.text, lead if first else ""))
		if span.italic:
			label.pop()
		if span.bold:
			label.pop()
		if tint != null:
			label.pop()
		first = false

## Words wrap whole, but one too long for its room (the first shares its line with the name) may break anywhere, so a
## message always starts beside the name and never runs past the edge.
func _breakable(label: RichTextLabel, text: String, lead: String) -> String:
	if label.size.x <= 0.0:
		return text
	var font := label.get_theme_font(&"normal_font")
	var font_size := label.get_theme_font_size(&"normal_font_size")
	var taken := font.get_string_size(lead, HORIZONTAL_ALIGNMENT_LEFT, -1, font_size).x
	var words := text.split(" ")
	for i in words.size():
		var room := label.size.x - (taken if i == 0 else 0.0)
		if font.get_string_size(words[i], HORIZONTAL_ALIGNMENT_LEFT, -1, font_size).x >= room:
			words[i] = BREAK.join(words[i].split(""))
	return " ".join(words)

## Every message as it came: one that is shown counted is here as many times as it was said.
func lines() -> PackedStringArray:
	var out := PackedStringArray()
	for label: RichTextLabel in _rows.get_children():
		var times: int = label.get_meta(&"times")
		var line := label.get_parsed_text().replace(BREAK, "")
		if times > 1:
			line = "".join(Markup.spans(label.get_meta(&"once")).map(func(s: Dictionary) -> String: return s.text))
		for i in times:
			out.append(line)
	return out

## The lines as the window shows them, repeats counted.
func shown() -> PackedStringArray:
	var out := PackedStringArray()
	for label: RichTextLabel in _rows.get_children():
		out.append(label.get_parsed_text().replace(BREAK, ""))
	return out
