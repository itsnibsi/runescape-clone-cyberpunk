## What can be done with what is under the cursor. A *target* is
## `{kind: "npc"|"object", name, examine, options, level, id, x, y, node, bounds}`: `id` is the entity id of an NPC or
## the content id of an object, `x`/`y` the object's anchor tile. An *entry* is `{kind, target, option}` with kind
## "option", "walk", "examine" or "cancel".

## Targets whose box the ray passes through, nearest first.
static func along(targets: Array, origin: Vector3, direction: Vector3, reach: float) -> Array:
	var hits := []
	for target: Dictionary in targets:
		var hit: Variant = (target.bounds as AABB).intersects_ray(origin, direction)
		if hit != null and origin.distance_to(hit) <= reach:
			hits.append([origin.distance_to(hit), target])
	hits.sort_custom(func(a: Array, b: Array) -> bool: return a[0] < b[0])
	return hits.map(func(h: Array) -> Dictionary: return h[1])

## The menu for `targets` (nearest first): their options, Walk here, an Examine each, Cancel. The first entry is what a
## left click does.
static func entries(targets: Array, can_walk: bool) -> Array:
	var list := []
	for target: Dictionary in targets:
		for i in target.options.size():
			list.append({"kind": "option", "target": target, "option": i})
	if can_walk:
		list.append({"kind": "walk"})
	for target: Dictionary in targets:
		list.append({"kind": "examine", "target": target})
	list.append({"kind": "cancel"})
	return list

static func verb(entry: Dictionary) -> String:
	match entry.kind:
		"option": return entry.target.options[entry.option]
		"walk": return "Walk here"
		"examine": return "Examine"
	return "Cancel"

## The entry as plain text, e.g. "Attack Scav Raider (level-14)".
static func text(entry: Dictionary) -> String:
	var line := verb(entry)
	if entry.has("target"):
		line += " " + entry.target.name
		if entry.target.level > 0:
			line += " (level-%d)" % entry.target.level
	return line
