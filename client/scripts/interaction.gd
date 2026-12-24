## What can be done with what is under the cursor. A *target* is
## `{kind: "npc"|"object"|"item"|"cache"|"player", name, examine, options, level, id, x, y, node, bounds}`: `id` is the entity id of an NPC or
## the content id of an object, `x`/`y` the object's anchor tile. An *entry* is `{kind, target, option}` with kind
## "option", "walk", "examine" or "cancel"; a carried item also has "use", what a window asks of the server is "panel" (with its `verb`, what to `run` and maybe a `note` for the tooltip), and while a carried one is being used the world offers "useon" entries, which carry the `slot`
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
static func entries(targets: Array, can_walk: bool) -> Array:
	var list := []
	# What is offered on another player comes after Walk here, so that a left click on somebody still walks.
	var later := []
	for target: Dictionary in targets:
		for i in target.options.size():
			var entry := {"kind": "option", "target": target, "option": i}
			if target.kind == "player":
				later.append(entry)
			else:
				list.append(entry)
	if can_walk:
		list.append({"kind": "walk"})
	list.append_array(later)
	for target: Dictionary in targets:
		list.append({"kind": "examine", "target": target})
	list.append({"kind": "cancel"})
	return list

## The menu while the item `using` from `slot` is selected: everything that can be interacted with, and Walk here.
static func use_entries(targets: Array, can_walk: bool, slot: int, using: String) -> Array:
	var list := []
	for target: Dictionary in targets:
		if not target.options.is_empty() and target.kind != "player":
			list.append({"kind": "useon", "target": target, "slot": slot, "using": using})
	if can_walk:
		list.append({"kind": "walk"})
	list.append({"kind": "cancel"})
	return list

static func verb(entry: Dictionary) -> String:
	match entry.kind:
		"option": return entry.target.options[entry.option]
		"walk": return "Walk here"
		"examine": return "Examine"
		"use": return "Use"
		"useon": return "Use"
		"panel": return entry.verb
	return "Cancel"

## The entry as coloured words, `[text, color]` each: the verb plain, names by what they are.
static func parts(entry: Dictionary) -> Array:
	var words := using_parts(entry.using) if entry.kind == "useon" else [[verb(entry), UiTheme.TEXT]]
	if entry.has("target"):
		var target: Dictionary = entry.target
		var tint: Color = {"npc": UiTheme.NAME_NPC, "item": UiTheme.NAME_ITEM, "player": UiTheme.CHAT_PLAYER}.get(target.kind, UiTheme.NAME_OBJECT)
		words.append([target.name, tint])
		if target.level > 0:
			words.append(["(level-%d)" % target.level, UiTheme.DIM])
	return words

## The dim hint beside a tooltip's words when the menu holds more than the left click: "+ 3 more options". Cancel and the
## entry itself do not count; empty when there is nothing more.
static func more_hint(entries: Array) -> String:
	var others := entries.filter(func(e: Dictionary) -> bool: return e.kind != "cancel").size() - 1
	if others < 1:
		return ""
	return "+ %d more option%s" % [others, "" if others == 1 else "s"]

## The start of a "use on" line, while nothing is under the pointer to use it on.
static func using_parts(item: String) -> Array:
	return [["Use", UiTheme.TEXT], [item, UiTheme.NAME_ITEM], ["→", UiTheme.DIM]]

## The entry as plain text, e.g. "Attack Scav Raider (level-14)".
static func text(entry: Dictionary) -> String:
	return " ".join(parts(entry).map(func(w: Array) -> String: return w[0]))
