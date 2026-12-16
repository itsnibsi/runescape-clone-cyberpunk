## Levels a player has set themselves to reach. A goal is a pin like a quest's, named "Fishing 15", so it is kept with
## the layout and shows on the tracker.

static func name_of(skill: String, level: int) -> String:
	return "%s %d" % [skill, level]

## `[skill, level]` of the goal called `pin`, or nothing when it is not one of `skills` and a level.
static func read(pin: String, skills: Array) -> Array:
	var cut := pin.rfind(" ")
	if cut < 1 or not pin.substr(cut + 1).is_valid_int():
		return []
	for skill: Dictionary in skills:
		if skill.name == pin.left(cut):
			return [skill, pin.substr(cut + 1).to_int()]
	return []

## A tracker entry for each goal among `pins` that is not reached yet, shaped like `quest_guide.journal()`'s.
static func entries(pins: Array, skills: Array) -> Array:
	var out := []
	for pin: String in pins:
		var goal := read(pin, skills)
		if goal.is_empty() or goal[0].level >= goal[1]:
			continue
		var skill: Dictionary = goal[0]
		var within := 0.0
		if skill.next > skill.floor:
			within = clampf(float(skill.xp - skill.floor) / float(skill.next - skill.floor), 0.0, 1.0)
		var gap: int = goal[1] - skill.level
		out.append({"name": pin, "giver": "", "state": "active", "goal": skill.name,
			"text": "You are %d. %d level%s to go." % [skill.level, gap, "" if gap == 1 else "s"],
			"progress": clampf((skill.level - 1 + within) / maxf(1.0, goal[1] - 1), 0.0, 1.0)})
	return out

## The goals among `pins` that `skills` have reached.
static func reached(pins: Array, skills: Array) -> Array:
	return pins.filter(func(pin: String) -> bool:
		var goal := read(pin, skills)
		return not goal.is_empty() and goal[0].level >= goal[1])
