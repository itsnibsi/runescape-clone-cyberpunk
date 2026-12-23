extends "res://scripts/ui/built_window.gd"
## The Skills window (`content/ui/skills.toml`): health, the skills as tiles, and the total; or in their place what each level of
## one skill opens. This gives the lists their rows. Hovering a skill gives its level and XP.

const Card := preload("res://scripts/ui/widgets/card.gd")
const Text := preload("res://scripts/ui/widgets/text.gd")
const ItemCounts := preload("res://scripts/item_counts.gd")
const SkillBook := preload("res://scripts/ui/skill_book.gd")
const SkillTile := preload("res://scripts/ui/widgets/skill_tile.gd")
## A level on a ladder was chosen, or unchosen, as a goal to track.
signal goal_toggled(skill: String, level: int)

## As `ContentLibrary.unlocks()` gives them: what each level opens.
var unlocks: Array = []

var _rows := {}  # skill name -> {tile, level, left, progress}
var _total := 0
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
	super("skills", null)
	needs = {"overview": "column", "ladder": "column", "tiles": "list", "rungs": "list"}
	acted.connect(func(action: String) -> void:
		if action == "back":
			close_ladder())
	rebuilt.connect(_rebuild)
	_rebuild()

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
	if parts[window.root] is ScrollContainer:
		parts[window.root].scroll_vertical = 0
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
	_rows.clear()
	_total = 0
	_ladder_lines = []
	var tiles := []
	var rungs := []
	for skill: Dictionary in _skills:
		tiles.append(_tile(skill))
		_total += skill.level
		if skill.name == _ladder:
			rungs = _rungs(skill)
	fill_list("skills.tiles", tiles)
	fill_list("skills.ladder", rungs)
	tell("skills.total", str(_total))
	tell("skills.health", health_text())
	parts.overview.visible = rungs.is_empty()
	parts.ladder.visible = not rungs.is_empty()

## What each level of a skill opens, a card each, under the skill itself and what was earned today.
func _rungs(skill: Dictionary) -> Array:
	var cards := []
	var head := HBoxContainer.new()
	head.mouse_filter = Control.MOUSE_FILTER_IGNORE
	head.add_theme_constant_override("separation", UiTheme.GAP)
	head.add_child(SkillIcon.new(skill.name))
	head.add_child(_line(skill.name, _label("%d/%d" % [skill.level, skill.max], UiTheme.AMBER)))
	cards.append(Card.make(head))
	cards[0].tooltip_text = _tip(skill)
	var today := session_text(skill, Time.get_ticks_msec())
	if not today.is_empty():
		var note := _label(today, UiTheme.DIM)
		note.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
		note.custom_minimum_size.x = 60
		cards.append(Card.make(note))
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
		var card := Card.make(box)
		cards.append(card)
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
	return cards

## Our health as `current` out of `max`, at the top of the window.
func show_health(current: int, max_health: int) -> void:
	_health = Vector2i(current, max_health)
	tell("skills.health", health_text())

func health_text() -> String:
	return "%d/%d" % [_health.x, _health.y] if _health.y > 0 else "-"

func level_of(skill: String) -> int:
	return _rows[skill].level if _rows.has(skill) else 0

func level_text(skill: String) -> String:
	return str(_rows[skill].level) if _rows.has(skill) else ""

func left_text(skill: String) -> String:
	return _rows[skill].left if _rows.has(skill) else ""

## How far through the current level, 0 to 1.
func progress_of(skill: String) -> float:
	return _rows[skill].progress if _rows.has(skill) else 0.0

func total() -> int:
	return _total

func total_text() -> String:
	return shown_text("skills.total")

func tip_of(skill: String) -> String:
	return _rows[skill].tile.tooltip_text if _rows.has(skill) else ""

func bar_color(progress: float) -> Color:
	return SkillTile.bar_color(progress)

func _tile(skill: Dictionary) -> Control:
	var progress := 1.0
	var left := "Max level"
	if skill.next > 0:
		progress = clampf(float(skill.xp - skill.floor) / float(skill.next - skill.floor), 0.0, 1.0)
		left = "To next level: %s XP" % ItemCounts.grouped(skill.next - skill.xp)

	var card := SkillTile.make(skill.name, skill.level, progress)
	card.gui_input.connect(func(event: InputEvent) -> void:
		var click := event as InputEventMouseButton
		if click != null and click.pressed and click.button_index == MOUSE_BUTTON_LEFT:
			open_ladder.call_deferred(skill.name))
	card.tooltip_text = _tip(skill)
	_rows[skill.name] = {"tile": card, "level": skill.level, "left": left, "progress": progress}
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

func _tip(skill: Dictionary) -> String:
	var text: String = skill.name
	var about := SkillBook.about(skill.name)
	if not about.is_empty():
		text += "\n" + about
	text += "\nXP: %s" % ItemCounts.grouped(skill.xp)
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
