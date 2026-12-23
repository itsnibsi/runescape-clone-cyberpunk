## One skill in the Skills window: its picture, its level, and a thin bar towards the next one. The rest is in the tooltip.

const UiTheme := preload("res://scripts/ui/ui_theme.gd")
const Card := preload("res://scripts/ui/widgets/card.gd")
const Text := preload("res://scripts/ui/widgets/text.gd")
const Meter := preload("res://scripts/ui/widgets/meter.gd")
const SkillIcon := preload("res://scripts/ui/skill_icon.gd")
const ICON := 24.0
const BAR := 3.0

static func make(skill: String, level: int, progress: float) -> PanelContainer:
	var number := Text.label(str(level), UiTheme.ink("figure"))
	number.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	var icon := SkillIcon.new(skill, ICON)
	icon.size_flags_horizontal = Control.SIZE_SHRINK_CENTER
	var tile := VBoxContainer.new()
	tile.mouse_filter = Control.MOUSE_FILTER_IGNORE
	tile.add_theme_constant_override(&"separation", UiTheme.TIGHT)
	tile.add_child(icon)
	tile.add_child(number)
	tile.add_child(Meter.make(progress, bar_color(progress), BAR))
	var card := Card.make(tile)
	card.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	card.mouse_default_cursor_shape = Control.CURSOR_POINTING_HAND
	return card

## From one colour of the look at the start of a level, round the wheel, to the other just before the next.
static func bar_color(progress: float) -> Color:
	var low := UiTheme.ink("skill_bar_empty")
	var high := UiTheme.ink("skill_bar_full")
	return Color.from_hsv(lerpf(low.h, high.h, progress), lerpf(low.s, high.s, progress), lerpf(low.v, high.v, progress))
