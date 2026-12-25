extends "res://scripts/ui/built_window.gd"
## The Combat window (`content/ui/combat.toml`): what is held, the styles it can be used in, and whether we hit back by
## ourselves when attacked.

## A style was picked: its number among those of what is held.
signal style_chosen(style: int)
signal retaliate_chosen(on: bool)

var _gun := false

func _init() -> void:
	super("combat", null)
	needs = {"style": "choice", "gun_style": "choice", "retaliate": "choice"}
	rebuilt.connect(_listen)
	_listen()

func _listen() -> void:
	parts.style.chosen.connect(style_chosen.emit)
	parts.gun_style.chosen.connect(style_chosen.emit)
	parts.retaliate.chosen.connect(func(index: int) -> void: retaliate_chosen.emit(index == 0))
	_show_choice()

func _show_choice() -> void:
	parts.style.visible = not _gun
	parts.gun_style.visible = _gun

## `weapon` is the name of what is held, "" for bare hands; `figures` as `ContentLibrary.combat_figures` gives them.
func show_figures(weapon: String, figures: Dictionary) -> void:
	_gun = figures.gun
	_show_choice()
	tell("combat.weapon", "Unarmed" if weapon.is_empty() else weapon)
	tell("character.level", str(figures.level))
	tell("character.max_hit", str(figures.max_hit))

## Which style is in force; the server's word, or ours the moment a button is pressed. One that is no style of a gun's is
## its first, as in the server's rules.
func show_style(style: int) -> void:
	parts.style.show_pick(style)
	parts.gun_style.show_pick(style if style < 3 else 0)

func show_retaliate(on: bool) -> void:
	parts.retaliate.show_pick(0 if on else 1)

func chosen_style() -> int:
	return (parts.gun_style if _gun else parts.style).picked

func style_button(style: int) -> Button:
	return (parts.gun_style if _gun else parts.style).button(style)

func retaliates() -> bool:
	return parts.retaliate.picked == 0

func retaliate_button(on: bool) -> Button:
	return parts.retaliate.button(0 if on else 1)
