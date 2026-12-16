extends Node3D
## Where the quest in hand wants you next: an amber marker over the spot, with a few words. It works out the step from
## the quest's data (`content/data/quests/<name>.toml`), the vars the server sends and what is carried; the minimap shows the
## same place. When the goal is on another level, the data names the ladder or stairs on the way.

const TileSpace := preload("res://scripts/tile_space.gd")
const OverheadLabel := preload("res://scripts/overhead_label.gd")
const UiTheme := preload("res://scripts/ui/ui_theme.gd")

const HEIGHT := 2.9
const BOB := 0.12
const FONT_SIZE := 20

## As `ContentLibrary.quests()` gives them.
var quests: Array = []

var _vars := {}  # var id -> value
var _carried := {}  # item id -> true
var _levels := {}  # skill name -> level
var _gem := MeshInstance3D.new()
var _label := OverheadLabel.new()
var _time := 0.0

func _init() -> void:
	var shape := SphereMesh.new()  # four sides and one ring make an octahedron
	shape.radius = 0.16
	shape.height = 0.46
	shape.radial_segments = 4
	shape.rings = 1
	var material := StandardMaterial3D.new()
	material.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED
	material.albedo_color = UiTheme.AMBER
	material.no_depth_test = true
	material.render_priority = 8
	_gem.mesh = shape
	_gem.material_override = material
	add_child(_gem)
	_label.modulate = UiTheme.AMBER
	_label.font_size = FONT_SIZE
	_label.offset = Vector2(0.0, 26.0)
	add_child(_label)
	visible = false

func set_vars(values: Dictionary) -> void:
	_vars.merge(values, true)

func set_carried(items: Array) -> void:
	_carried.clear()
	for entry: Dictionary in items:
		_carried[entry.item] = true

## Our skills, as `GameConnection` lists them: they decide whether a quest on offer is one we could finish yet.
func set_skills(skills: Array) -> void:
	_levels.clear()
	for skill: Dictionary in skills:
		_levels[skill.name] = skill.level

## NPC content id -> what is missing, for one whose every quest on offer asks for a skill level we do not have.
func blocked() -> Dictionary:
	var out := {}
	var open := {}
	for quest: Dictionary in quests:
		var npc: int = quest.get("npc", 0)
		if npc == 0 or _vars.get(quest.var, 0) != 0:
			continue
		var missing := PackedStringArray()
		for need: String in quest.get("requires", PackedStringArray()):
			var words := need.split(" ", false, 2)
			if words.size() < 2 or not _levels.has(words[0]):
				continue
			var level := words[1].to_int()
			if level > _levels[words[0]]:
				missing.append("%s %d (you are %d)" % [words[0], level, _levels[words[0]]])
		if missing.is_empty():
			open[npc] = true
		else:
			out[npc] = "%s needs %s" % [quest.name, ", ".join(missing)]
	for npc: int in open:
		out.erase(npc)
	return out

## `{tile, level, text}` for someone standing on `plane`, or an empty dictionary with nothing to do. The quest named `preferred` (the open card of the tracker) goes first.
func objective(plane: int, preferred := "") -> Dictionary:
	var ordered := quests.filter(func(q: Dictionary) -> bool: return q.name == preferred)
	ordered.append_array(quests.filter(func(q: Dictionary) -> bool: return q.name != preferred))
	for quest: Dictionary in ordered:
		var value: int = _vars.get(quest.var, 0)
		for step: Dictionary in quest.steps:
			if not step.at.has(value) or (step.having != 0 and not _carried.has(step.having)):
				continue
			var place: Vector3i = step.places[0]
			for other: Vector3i in step.places:
				if other.z == plane:
					place = other
					break
			return {"tile": Vector2i(place.x, place.y), "level": place.z, "text": step.text}
	return {}

## NPC content id -> "!" for one with a quest to give, "?" for one a quest under way is waiting at.
func marks() -> Dictionary:
	var out := {}
	for quest: Dictionary in quests:
		var value: int = _vars.get(quest.var, 0)
		if value == 0:
			if quest.get("npc", 0) != 0 and not out.has(quest.npc):
				out[quest.npc] = "!"
			continue
		for step: Dictionary in quest.steps:
			if not step.at.has(value) or (step.having != 0 and not _carried.has(step.having)):
				continue
			if step.get("npc", 0) != 0:
				out[step.npc] = "?"
			break
	return out

## Every quest as `{name, giver, state: "new" | "active" | "done", log, text, step, steps, ending, rewards}` (`step` counts from
## 1 while active; `ending` is the last log line and `rewards` the listed ones, once done), those under way first. A quest
## with nothing left to say once begun is done: no step at all is for its value. A step that wants an item not carried is
## still the step, so dropping the item does not finish the quest.
func journal() -> Array:
	var entries := {"active": [], "new": [], "done": []}
	for quest: Dictionary in quests:
		var value: int = _vars.get(quest.var, 0)
		var state := "new" if value == 0 else "done"
		var text: String = quest.start if value == 0 else "Complete"
		var at_step := 0
		for pass_fits in [true, false]:
			for index in quest.steps.size():
				var step: Dictionary = quest.steps[index]
				var fits: bool = step.having == 0 or _carried.has(step.having)
				if step.at.has(value) and (fits or not pass_fits):
					state = "active"
					text = step.text
					at_step = index + 1
					break
			if at_step > 0:
				break
		var log := PackedStringArray()
		for line: Dictionary in quest.get("log", []):
			if line.at.has(value):
				log.append(line.text)
		var rewards := PackedStringArray()
		var offers := PackedStringArray()
		for end: Dictionary in quest.get("done", []):
			for reward: String in end.rewards:
				if not offers.has(reward):
					offers.append(reward)
			if state == "done" and end.at.has(value):
				rewards.append_array(end.rewards)
		entries[state].append({"name": quest.name, "giver": quest.get("giver", ""), "state": state, "log": log,
			"text": text, "step": at_step if state == "active" else 0, "steps": quest.steps.size(),
			"ending": log[-1] if state == "done" and not log.is_empty() else "", "rewards": rewards, "offers": offers,
			"facts": Array([quest.get("difficulty", ""), quest.get("length", ""), quest.get("region", "")]).filter(
				func(fact: String) -> bool: return not fact.is_empty()),
			"requires": quest.get("requires", PackedStringArray())})
	return entries.active + entries["new"] + entries.done

## Stand the marker where `found` (from `objective`) says.
func show_objective(found: Dictionary, delta: float) -> void:
	visible = not found.is_empty()
	if not visible:
		return
	_time += delta
	position = TileSpace.to_flat(Vector2(found.tile), TileSpace.plane_y(found.level) + (0.0 if found.level < 0 else TileSpace.ground(Vector2(found.tile) + Vector2(0.5, 0.5))) + HEIGHT + sin(_time * 3.0) * BOB)
	_label.text = found.text
