extends RefCounted
## Text formatting for game text: <col=ff0000>red</col>, <b>bold</b>, <i>italic</i>. Same rules as
## shared/src/markup.rs (tags nest, unclosed ones end with the text, anything else stays as text). The server strips
## these from what players type, so only the game's own words arrive with them.

const CASES := [
	["one <col=ff0000>two <b>three</b></col> four", ["one ", "two ", "three", " four"]],
	["a < b > c", ["a < b > c"]],
	["<col=zzzzzz>x</col>", ["<col=zzzzzz>x"]],
]

## Runs of one style: [{text, color: Color or null, bold, italic}].
static func spans(text: String) -> Array:
	var out := []
	var cols: Array[Color] = []
	var bold := 0
	var italic := 0
	var run := ""
	var rest := text
	while true:
		var i := rest.find("<")
		if i < 0:
			break
		run += rest.substr(0, i)
		rest = rest.substr(i)
		var end := rest.find(">")
		var body := rest.substr(1, end - 1) if end > 0 else ""
		var kind := ""
		var color := Color.WHITE
		match body:
			"b", "/b", "i", "/i", "/col":
				kind = body
			_:
				if body.begins_with("col=") and body.length() == 10 and body.substr(4).is_valid_hex_number():
					kind = "col"
					color = Color.html("#" + body.substr(4))
		if kind.is_empty():
			run += "<"
			rest = rest.substr(1)
			continue
		_flush(out, run, cols, bold, italic)
		run = ""
		match kind:
			"col": cols.append(color)
			"/col":
				if not cols.is_empty():
					cols.pop_back()
			"b": bold += 1
			"/b": bold = maxi(bold - 1, 0)
			"i": italic += 1
			"/i": italic = maxi(italic - 1, 0)
		rest = rest.substr(end + 1)
	run += rest
	_flush(out, run, cols, bold, italic)
	return out

static func _flush(out: Array, run: String, cols: Array[Color], bold: int, italic: int) -> void:
	if run.is_empty():
		return
	out.append({"text": run, "color": cols.back() if not cols.is_empty() else null, "bold": bold > 0, "italic": italic > 0})

## The words alone.
static func strip(text: String) -> String:
	if not text.contains("<"):
		return text
	var out := ""
	for s: Dictionary in spans(text):
		out += s.text
	return out

## The colour of the first run, or `fallback` when it has none: how a line over a head is tinted.
static func lead_color(text: String, fallback: Color) -> Color:
	if not text.contains("<"):
		return fallback
	var all := spans(text)
	if all.is_empty() or all[0].color == null:
		return fallback
	return all[0].color

## Empty when the parser agrees with the Rust one on `CASES`.
static func check() -> String:
	for c: Array in CASES:
		var words := []
		for s: Dictionary in spans(c[0]):
			words.append(s.text)
		if words != c[1]:
			return "markup %s gave %s" % [c[0], words]
	return ""
