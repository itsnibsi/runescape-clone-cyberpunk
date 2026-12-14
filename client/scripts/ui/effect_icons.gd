extends Control
## What is true of you, as a row of small icons with the seconds left under each; hovering one says what it does.
## It only shows what it is told.

const UiTheme := preload("res://scripts/ui/ui_theme.gd")

const SIDE := 28.0
const SPACE := 4.0
## Words the server may send, with what they do and whether they help.
const KNOWN := {
	"Bleeding": {"text": "Losing health over time.", "harm": true},
	"Stunned": {"text": "You cannot act until it wears off.", "harm": true},
	"Guarding": {"text": "Part of each blow is turned aside.", "harm": false},
	"Braced": {"text": "Braced: you take less from blows.", "harm": false},
}

var _effects := {}  # word -> seconds left

func _init() -> void:
	mouse_filter = Control.MOUSE_FILTER_PASS
	visible = false

## The words and seconds left (`{word: seconds}`). Hidden while there are none.
func show_effects(effects: Dictionary) -> void:
	var words := effects.keys()
	words.sort()
	if effects != _effects:
		_effects = effects
		custom_minimum_size = Vector2(maxf(words.size() * (SIDE + SPACE) - SPACE, 0.0), SIDE + 12.0)
		size = custom_minimum_size
		queue_redraw()
	visible = not _effects.is_empty()

## What the row reads, for tests: "Word 5" for each.
func texts() -> Array:
	return _words().map(func(word: String) -> String: return "%s %d" % [word, ceili(_effects[word])])

func icon_rect(word: String) -> Rect2:
	return Rect2(get_global_rect().position + Vector2(_words().find(word) * (SIDE + SPACE), 0.0), Vector2(SIDE, SIDE))

func _words() -> Array:
	var words := _effects.keys()
	words.sort()
	return words

func _get_tooltip(at_position: Vector2) -> String:
	var slot := int(at_position.x / (SIDE + SPACE))
	var words := _words()
	if slot < 0 or slot >= words.size() or at_position.y > SIDE + 12.0:
		return ""
	var word: String = words[slot]
	var text: String = KNOWN[word].text if KNOWN.has(word) else "In effect."
	return "%s\n%s\n%d s left." % [word, text, ceili(_effects[word])]

func _draw() -> void:
	var font := get_theme_default_font()
	var words := _words()
	for i in words.size():
		var word: String = words[i]
		var harm: bool = KNOWN[word].harm if KNOWN.has(word) else false
		var color := UiTheme.LIFE.lightened(0.15) if harm else UiTheme.AMBER
		var box := Rect2(i * (SIDE + SPACE), 0.0, SIDE, SIDE)
		draw_rect(box, Color(0.0, 0.0, 0.0, 0.5))
		draw_rect(box, Color(color, 0.7), false, 1.0)
		_glyph(word, box.get_center(), color)
		var seconds := str(ceili(_effects[word]))
		var wide := font.get_string_size(seconds, HORIZONTAL_ALIGNMENT_LEFT, -1, UiTheme.FONT_SMALL).x
		var at := Vector2(box.get_center().x - wide / 2.0, box.end.y + font.get_ascent(UiTheme.FONT_SMALL) - 1.0)
		draw_string_outline(font, at, seconds, HORIZONTAL_ALIGNMENT_LEFT, -1, UiTheme.FONT_SMALL, 3, Color.BLACK)
		draw_string(font, at, seconds, HORIZONTAL_ALIGNMENT_LEFT, -1, UiTheme.FONT_SMALL, UiTheme.TEXT)

## A plain mark for each word: a drop, a starburst, a shield; anything else shows its first letter.
func _glyph(word: String, c: Vector2, color: Color) -> void:
	match word:
		"Bleeding":
			draw_colored_polygon([c + Vector2(0, -9), c + Vector2(6, 2), c + Vector2(0, 8), c + Vector2(-6, 2)], color)
			draw_circle(c + Vector2(0, 2), 6.0, color)
		"Stunned":
			for turn in 4:
				var ray := Vector2.UP.rotated(turn * PI / 4.0) * 9.0
				draw_line(c - ray, c + ray, color, 2.0, true)
		"Guarding", "Braced":
			draw_colored_polygon([c + Vector2(-7, -8), c + Vector2(7, -8), c + Vector2(7, 1), c + Vector2(0, 9),
				c + Vector2(-7, 1)], color)
		_:
			var font := get_theme_default_font()
			draw_string(font, c + Vector2(-5.0, 5.0), word.left(1), HORIZONTAL_ALIGNMENT_LEFT, -1, UiTheme.FONT, color)
