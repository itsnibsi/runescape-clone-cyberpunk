extends "res://scripts/ui/built_window.gd"
## The Character window (`content/ui/character.toml`): how you fare in a fight, what your fights train, and the time you
## have put in.

## The life record: the var each line is counted in, and the data name that shows it.
const RECORD := {
	"var.record_gathered": "character.gathered",
	"var.record_made": "character.made",
	"var.record_felled": "character.felled",
	"var.record_knocked_out": "character.knocked_out",
}

## A combat style was picked: its place in the server's order.
signal style_chosen(style: int)

func _init() -> void:
	super("character", null)
	needs = {"style": "choice"}
	rebuilt.connect(_listen)
	_listen()
	for data: String in RECORD.values():
		tell(data, "0")

func _listen() -> void:
	parts.style.chosen.connect(style_chosen.emit)

## Takes what it wants from vars as the server sends them: `values` by id, `id_of` giving a key's id.
func show_record(values: Dictionary, id_of: Callable) -> void:
	for key: String in RECORD:
		var id: int = id_of.call(key)
		if values.has(id):
			tell(RECORD[key], str(values[id]))

func recorded(key: String) -> String:
	return shown_text(RECORD[key])

## `figures` as `ContentLibrary.combat_figures` gives them.
func show_figures(figures: Dictionary) -> void:
	tell("character.level", str(figures.level))
	tell("character.max_hit", str(figures.max_hit))
	tell("character.accuracy", "+%d" % figures.accuracy)
	tell("character.armour", "+%d" % figures.armour)

func show_health(current: int, max_health: int) -> void:
	tell("character.health", "%d/%d" % [current, max_health])

func show_playtime(minutes: int) -> void:
	@warning_ignore("integer_division")
	tell("character.playtime", "%d h %d min" % [minutes / 60, minutes % 60] if minutes >= 60 else "%d min" % minutes)

## Which style is in force; the server's word, or ours the moment a button is pressed.
func show_style(style: int) -> void:
	parts.style.show_pick(style)

func chosen_style() -> int:
	return parts.style.picked

func style_button(style: int) -> Button:
	return parts.style.button(style)

## What stands beside these words, or "".
func figure(words: String) -> String:
	for part: Control in parts.values():
		if part is Line and part.words.text == words:
			return part.figure.text
	return ""
