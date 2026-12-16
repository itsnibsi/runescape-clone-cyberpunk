extends ScrollContainer
## The Skills window: health, which skill fights train, then a grid of the skills, each a picture with its level and a bar towards the next, then
## the total. Hovering a skill gives its level and XP.

const UiTheme := preload("res://scripts/ui/ui_theme.gd")
const Card := preload("res://scripts/ui/widgets/card.gd")
const Text := preload("res://scripts/ui/widgets/text.gd")
const Meter := preload("res://scripts/ui/widgets/meter.gd")
const ItemCounts := preload("res://scripts/item_counts.gd")
const SkillIcon := preload("res://scripts/ui/skill_icon.gd")
const ActionButton := preload("res://scripts/ui/widgets/action_button.gd")
const ICON := 22.0
const TILE_ICON := 24.0
const COLUMNS := 4
const BAR := 3.0
## What each skill is for, said on hovering it.
const ABOUT := {
	"Salvaging": "Pull useful metal and parts out of what was thrown away.",
	"Fabrication": "Turn salvage into things at a workbench.",
	"Fishing": "Take food out of the water.",
	"Cooking": "Make a catch safe to eat. Higher levels burn less.",
	"Attack": "How often your hits land.",
	"Strength": "How hard your hits can be.",
	"Defence": "How often others miss you.",
	"Constitution": "Your health: 10 for each level. Trained by dealing damage.",
	"Ranged": "How often your shots land and how hard. Trained by fighting with a gun.",
}

## A level on a ladder was chosen, or unchosen, as a goal to track.
signal goal_toggled(skill: String, level: int)

## As `ContentLibrary.unlocks()` gives them: what each level opens.
var unlocks: Array = []

var _list := VBoxContainer.new()
var _grid: GridContainer  # made by `show_skills`
var _rows := {}  # skill name -> {row, level, level label, left label, progress}
var _total := 0
var _total_label: Label
var _health_label: Label
var _health := Vector2i(-1, -1)
var _skills: Array = []
## The skill whose ladder is open, or "" for the grid.
var _ladder := ""
var _ladder_lines: Array = []
var _pins: Array = []
## skill name -> {base, since}: the XP before the first gain of this session, and when that gain came (ms).
var _session := {}
var _last_xp := {}

func _init() -> void:
	theme = UiTheme.theme()
	theme_type_variation = &"Padded"
	horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	mouse_filter = Control.MOUSE_FILTER_PASS
	_list.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_list.add_theme_constant_override("separation", UiTheme.TIGHT)
	add_child(_list)

## `skills` as `GameConnection` lists them: `name`, `level`, `max`, `xp`, `floor`, `next` (0 at the top).
func show_skills(skills: Array) -> void:
	note_gains(skills, Time.get_ticks_msec())
	_skills = skills
	_rebuild()

## Remembers when each skill first gained XP this session.
func note_gains(skills: Array, now_msec: int) -> void:
	for skill: Dictionary in skills:
		var before: int = _last_xp.get(skill.name, skill.xp)
		if skill.xp > before and not _session.has(skill.name):
			_session[skill.name] = {"base": before, "since": now_msec}
		_last_xp[skill.name] = skill.xp

## What a ladder says about today: what was earned, and how far off the next level is at that pace. Empty before any gain.
func session_text(skill: Dictionary, now_msec: int) -> String:
	if not _session.has(skill.name):
		return ""
	var gained: int = skill.xp - _session[skill.name].base
	var text := "This session: +%s XP" % ItemCounts.grouped(gained)
	# The first minute counts as a whole one, or a single catch would read as a fortune an hour.
	var hours := maxf(now_msec - _session[skill.name].since, 60000.0) / 3600000.0
	var rate := int(gained / hours)
	if rate <= 0:
		return text
	text += "\n%s XP an hour" % ItemCounts.grouped(rate)
	if skill.next > 0:
		var minutes := ceili((skill.next - skill.xp) * 60.0 / rate)
		var wait := "%d min" % minutes if minutes < 60 else "%d h %d min" % [minutes / 60, minutes % 60]
		text += "\nLevel %d in about %s" % [skill.level + 1, wait]
	return text

## Shows what each level of `skill` opens, in place of the grid.
func open_ladder(skill: String) -> void:
	_ladder = skill
	scroll_vertical = 0
	_rebuild()

func close_ladder() -> void:
	open_ladder("")

## What is pinned to the tracker, so a rung can say it is being tracked.
func set_pins(pins: Array) -> void:
	if pins == _pins:
		return
	_pins = pins.duplicate()
	if not _ladder.is_empty():
		_rebuild()

## The open ladder's rungs as text, or nothing while the grid shows.
func ladder_lines() -> Array:
	return _ladder_lines

func _rebuild() -> void:
	var skills := _skills
	for child: Node in _list.get_children():
		_list.remove_child(child)
		child.queue_free()
	_rows.clear()
	_total = 0
	_ladder_lines = []
	_health_label = null
	_total_label = null
	_add_health()
	_grid = GridContainer.new()
	_grid.columns = COLUMNS
	_grid.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_grid.add_theme_constant_override("h_separation", UiTheme.TIGHT)
	_grid.add_theme_constant_override("v_separation", UiTheme.TIGHT)
	_list.add_child(_grid)
	for skill: Dictionary in skills:
		_add_skill(skill)
		_total += skill.level
	_add_total()
	for skill: Dictionary in skills:
		if skill.name == _ladder:
			_show_ladder(skill)

func _show_ladder(skill: Dictionary) -> void:
	for child: Node in _list.get_children():
		(child as Control).visible = false
	_list.add_child(ActionButton.make("Back", close_ladder))
	var head := HBoxContainer.new()
	head.mouse_filter = Control.MOUSE_FILTER_IGNORE
	head.add_theme_constant_override("separation", UiTheme.GAP)
	head.add_child(_icon(skill.name))
	head.add_child(_line(skill.name, _label("%d/%d" % [skill.level, skill.max], UiTheme.AMBER)))
	_card(head).tooltip_text = _tip(skill)
	var today := session_text(skill, Time.get_ticks_msec())
	if not today.is_empty():
		var note := _label(today, UiTheme.DIM)
		note.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
		note.custom_minimum_size.x = 60
		_card(note)
	var rungs: Array = unlocks.filter(func(u: Dictionary) -> bool: return u.skill == skill.name)
	rungs.sort_custom(func(a: Dictionary, b: Dictionary) -> bool: return a.level < b.level)
	rungs.append({"level": skill.max, "name": "Mastery"})
	var next_shown := false
	for rung: Dictionary in rungs:
		var done: bool = skill.level >= rung.level
		var text: String = rung.name
		var away := ""
		if not done:
			var gap: int = rung.level - skill.level
			away = "%d level%s to go" % [gap, "" if gap == 1 else "s"]
		_ladder_lines.append("%d %s" % [rung.level, text] + ("" if done else " (%s)" % away))
		var box := VBoxContainer.new()
		box.mouse_filter = Control.MOUSE_FILTER_IGNORE
		box.add_theme_constant_override("separation", 0)
		var row := HBoxContainer.new()
		row.mouse_filter = Control.MOUSE_FILTER_IGNORE
		row.add_theme_constant_override("separation", UiTheme.GAP)
		var number := _label(str(rung.level), UiTheme.AMBER)
		number.custom_minimum_size.x = 22
		number.horizontal_alignment = HORIZONTAL_ALIGNMENT_RIGHT
		row.add_child(number)
		var what := _label(text.left(1).to_upper() + text.substr(1), UiTheme.TEXT)
		what.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		what.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
		what.custom_minimum_size.x = 60
		row.add_child(what)
		box.add_child(row)
		if not done and not next_shown:
			box.add_child(_label("Next, " + away, UiTheme.AMBER))
		var card := _card(box)
		card.tooltip_text = "Yours" if done else away + "\nPress to track this as a goal."
		if not done:
			var tracked: bool = _pins.has("%s %d" % [skill.name, rung.level])
			if tracked:
				box.add_child(_label("Tracking", UiTheme.AMBER))
				card.tooltip_text = away + "\nPress to stop tracking it."
			card.mouse_filter = Control.MOUSE_FILTER_STOP
			card.mouse_default_cursor_shape = Control.CURSOR_POINTING_HAND
			var level: int = rung.level
			card.gui_input.connect(func(event: InputEvent) -> void:
				var click := event as InputEventMouseButton
				if click != null and click.pressed and click.button_index == MOUSE_BUTTON_LEFT:
					goal_toggled.emit.call_deferred(skill.name, level))
			card.modulate.a = 0.85 if not next_shown else 0.45
			next_shown = true

## Our health as `current` out of `max`, at the top of the window.
func show_health(current: int, max_health: int) -> void:
	_health = Vector2i(current, max_health)
	if _health_label != null:
		_health_label.text = health_text()

func health_text() -> String:
	return "%d/%d" % [_health.x, _health.y] if _health.y > 0 else "-"

func _add_health() -> void:
	_health_label = _label(health_text(), UiTheme.AMBER)
	var row := HBoxContainer.new()
	row.mouse_filter = Control.MOUSE_FILTER_IGNORE
	row.add_theme_constant_override("separation", UiTheme.GAP)
	row.add_child(_icon("Constitution"))
	row.add_child(_line("Health", _health_label))
	_card(row).tooltip_text = "Health
Eat food to get it back."

func level_of(skill: String) -> int:
	return _rows[skill].level if _rows.has(skill) else 0

func level_text(skill: String) -> String:
	return _rows[skill].level_label.text if _rows.has(skill) else ""

func left_text(skill: String) -> String:
	return _rows[skill].left if _rows.has(skill) else ""

## How far through the current level, 0 to 1.
func progress_of(skill: String) -> float:
	return _rows[skill].progress if _rows.has(skill) else 0.0

func total() -> int:
	return _total

func total_text() -> String:
	return _total_label.text if _total_label else ""

func tip_of(skill: String) -> String:
	return _rows[skill].row.tooltip_text if _rows.has(skill) else ""

## Red at the start of a level, through amber, to green just before the next.
func bar_color(progress: float) -> Color:
	return Color.from_hsv(lerpf(0.0, 0.33, progress), 0.68, 0.78)

func _add_skill(skill: Dictionary) -> void:
	var progress := 1.0
	var left := "Max level"
	if skill.next > 0:
		progress = clampf(float(skill.xp - skill.floor) / float(skill.next - skill.floor), 0.0, 1.0)
		left = "To next level: %s XP" % ItemCounts.grouped(skill.next - skill.xp)

	# A tile: the picture, the level, and a thin bar towards the next one. The rest is in the tooltip.
	var level := _label(str(skill.level), UiTheme.AMBER)
	level.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	var icon := _icon(skill.name, TILE_ICON)
	icon.size_flags_horizontal = Control.SIZE_SHRINK_CENTER
	var tile := VBoxContainer.new()
	tile.mouse_filter = Control.MOUSE_FILTER_IGNORE
	tile.add_theme_constant_override("separation", UiTheme.TIGHT)
	tile.add_child(icon)
	tile.add_child(level)
	var bar := Control.new()
	bar.custom_minimum_size = Vector2(0, BAR)
	bar.mouse_filter = Control.MOUSE_FILTER_IGNORE
	bar.draw.connect(_paint_bar.bind(bar, progress))
	tile.add_child(bar)

	var card := Card.make(tile)
	card.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	card.mouse_default_cursor_shape = Control.CURSOR_POINTING_HAND
	card.gui_input.connect(func(event: InputEvent) -> void:
		var click := event as InputEventMouseButton
		if click != null and click.pressed and click.button_index == MOUSE_BUTTON_LEFT:
			open_ladder.call_deferred(skill.name))
	_grid.add_child(card)
	card.tooltip_text = _tip(skill)
	_rows[skill.name] = {"row": card, "level": skill.level, "level_label": level, "left": left,
		"progress": progress, "max": skill.max}

func _add_total() -> void:
	_total_label = _label(str(_total), UiTheme.AMBER)
	var row := HBoxContainer.new()
	row.mouse_filter = Control.MOUSE_FILTER_IGNORE
	row.add_theme_constant_override("separation", UiTheme.GAP)
	row.add_child(_icon("Total"))
	row.add_child(_line("Total level", _total_label))
	_card(row)

## Sets `content` apart as one entry of the list.
func _card(content: Control) -> PanelContainer:
	var card := Card.make(content)
	_list.add_child(card)
	return card

## A name on the left and a figure on the right.
func _line(text: String, figure: Label) -> HBoxContainer:
	var line := HBoxContainer.new()
	line.mouse_filter = Control.MOUSE_FILTER_IGNORE
	line.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	var name_label := _label(text, UiTheme.TEXT)
	name_label.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	name_label.clip_text = true
	line.add_child(name_label)
	line.add_child(figure)
	return line

func _label(text: String, color: Color) -> Label:
	return Text.label(text, color)

func _icon(kind: String, px := ICON) -> Control:
	return SkillIcon.new(kind, px)

func _paint_bar(on: Control, progress: float) -> void:
	Meter.paint(on, progress, bar_color(progress))

func _tip(skill: Dictionary) -> String:
	var text: String = "%s\n%s\nXP: %s" % [skill.name, ABOUT.get(skill.name, ""), ItemCounts.grouped(skill.xp)]
	if skill.next > 0:
		text += "\nNext level at: %s\nTo go: %s" % [ItemCounts.grouped(skill.next), ItemCounts.grouped(skill.next - skill.xp)]
	var ahead := next_unlock(skill.name, skill.level)
	if not ahead.is_empty():
		text += "\n" + ahead
	return text

## "At level 5: copper wire", the first thing a higher level opens, or "".
func next_unlock(skill: String, level: int) -> String:
	var names := PackedStringArray()
	var at := 0
	for unlock: Dictionary in unlocks:
		if unlock.skill != skill or unlock.level <= level or (at > 0 and unlock.level != at):
			continue
		at = unlock.level
		names.append(unlock.name)
	return "" if names.is_empty() else "At level %d: %s" % [at, ", ".join(names)]
