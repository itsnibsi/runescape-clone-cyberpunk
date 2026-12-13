## What can be done with what is under the cursor. A *target* is
## `{kind: "npc"|"object"|"item"|"cache", name, examine, options, level, id, x, y, node, bounds}`: `id` is the entity id of an NPC or
## the content id of an object, `x`/`y` the object's anchor tile. An *entry* is `{kind, target, option}` with kind
## "option", "walk", "examine" or "cancel"; a carried item also has its own "wear" (with its `verb`), "use" and "drop", a
## worn one "unequip", one in the bank or shop panel "panel" (with its `verb`, what to `run` and maybe a `note` for the tooltip), and while a carried one is being used the world offers "useon" entries, which carry the `slot`
## and the item's name as `using`.

const UiTheme := preload("res://scripts/ui/ui_theme.gd")

## Targets whose box the ray passes through, nearest first.
static func along(targets: Array, origin: Vector3, direction: Vector3, reach: float) -> Array:
	var hits := []
	for target: Dictionary in targets:
		var hit: Variant = (target.bounds as AABB).intersects_ray(origin, direction)
		if hit != null and origin.distance_to(hit) <= reach:
			# Equally near (two items on a tile) keeps the order given.
			hits.append([origin.distance_to(hit), hits.size(), target])
	hits.sort_custom(func(a: Array, b: Array) -> bool: return [a[0], a[1]] < [b[0], b[1]])
	return hits.map(func(h: Array) -> Dictionary: return h[2])

## The menu for `targets` (nearest first): their options, Walk here, an Examine each, Cancel. The first entry is what a
## left click does.
static func entries(targets: Array, can_walk: bool, riding := false) -> Array:
	var list := []
	for target: Dictionary in targets:
		for i in target.options.size():
			list.append({"kind": "option", "target": target, "option": i})
	if can_walk:
		list.append({"kind": "walk"})
	if riding and targets.is_empty():  # only on bare ground: a rider's menu on a thing is that thing's
		list.append({"kind": "cargo", "target": {"name": "Cargo bed", "kind": "object", "level": 0}})
		list.append({"kind": "getoff", "target": {"name": "Handcar", "kind": "object", "level": 0}})
	for target: Dictionary in targets:
		list.append({"kind": "examine", "target": target})
	list.append({"kind": "cancel"})
	return list

## The menu while the item `using` from `slot` is selected: everything that can be interacted with, and Walk here.
static func use_entries(targets: Array, can_walk: bool, slot: int, using: String) -> Array:
	var list := []
	for target: Dictionary in targets:
		if not target.options.is_empty():
			list.append({"kind": "useon", "target": target, "slot": slot, "using": using})
	if can_walk:
		list.append({"kind": "walk"})
	list.append({"kind": "cancel"})
	return list

static func verb(entry: Dictionary) -> String:
	match entry.kind:
		"option": return entry.target.options[entry.option]
		"walk": return "Walk here"
		"getoff": return "Get off"
		"cargo": return "Open"
		"examine": return "Examine"
		"use": return "Use"
		"drop": return "Drop"
		"useon": return "Use"
		"wear", "panel": return entry.verb
		"unequip": return "Unequip"
	return "Cancel"

## The entry as coloured words, `[text, color]` each: the verb plain, names by what they are.
static func parts(entry: Dictionary) -> Array:
	var words := using_parts(entry.using) if entry.kind == "useon" else [[verb(entry), UiTheme.TEXT]]
	if entry.has("target"):
		var target: Dictionary = entry.target
		var tint: Color = {"npc": UiTheme.NAME_NPC, "item": UiTheme.NAME_ITEM}.get(target.kind, UiTheme.NAME_OBJECT)
		words.append([target.name, tint])
		if target.level > 0:
			words.append(["(level-%d)" % target.level, UiTheme.DIM])
	return words

## The start of a "use on" line, while nothing is under the pointer to use it on.
static func using_parts(item: String) -> Array:
	return [["Use", UiTheme.TEXT], [item, UiTheme.NAME_ITEM], ["→", UiTheme.DIM]]

## The entry as plain text, e.g. "Attack Scav Raider (level-14)".
static func text(entry: Dictionary) -> String:
	return " ".join(parts(entry).map(func(w: Array) -> String: return w[0]))
