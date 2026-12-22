extends HBoxContainer
## An amount of Scrip: words, the mark that stands for Scrip and the number, short and in the colour of its size. It can say
## what the number is about to become. Hovering gives the exact figure.

const UiTheme := preload("res://scripts/ui/ui_theme.gd")
const ItemCounts := preload("res://scripts/item_counts.gd")
const ScripMark := preload("res://scripts/ui/scrip_mark.gd")

var words := Label.new()

var _unit: String
var _value := Label.new()
var _then := Label.new()

## `unit` is written after the number: "14 each".
func _init(text: String, unit: String) -> void:
	_unit = unit
	words.text = text
	words.visible = not text.is_empty()
	for label: Label in [_value, _then]:
		label.mouse_filter = Control.MOUSE_FILTER_PASS
	for part: Control in [words, ScripMark.new(), _value, _then]:
		add_child(part)
	show_price(0, 0)

## `after` is what it becomes.
func show_price(count: int, after: int) -> void:
	var now := ItemCounts.short(count)
	var then := ItemCounts.short(after)
	_value.text = now if _unit.is_empty() else "%s %s" % [now, _unit]
	# A change too small for the short form would read "150K → 150K".
	_then.text = "" if then == now else "→ " + then
	_then.visible = not _then.text.is_empty()
	_value.add_theme_color_override(&"font_color", ItemCounts.color(count))
	_then.add_theme_color_override(&"font_color", ItemCounts.color(after))
	_value.tooltip_text = ItemCounts.grouped(count) if _unit.is_empty() else ""
	if after != count:
		_value.tooltip_text += " → " + ItemCounts.grouped(after)

func text() -> String:
	return " ".join([words.text, _value.text, _then.text].filter(func(part: String) -> bool: return not part.is_empty()))
