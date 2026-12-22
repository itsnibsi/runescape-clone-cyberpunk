extends Node
## The data editor's questions: new, rename, delete, saving, files changed on disk, unsaved work and recovery.

const Modal := preload("res://scripts/editor/panels/modal.gd")
const Kit := preload("res://scripts/editor/panels/panel_kit.gd")
## What a new definition starts as. Texts say TODO until they are written; the problems list counts them.
const STARTS := {
	"item": {"name": "", "examine": "TODO: one dry line.", "value": 1, "tradeable": true, "model": "neon/items/plank.glb"},
	"npc": {"name": "", "examine": "TODO: one dry line.", "model": "characters/watcher.tscn", "options": ["Talk to"], "says": ["TODO: what they say."]},
	"object": {"name": "", "examine": "TODO: one dry line.", "model": "crate.tscn"},
	"recipe": {"data": {"stat": "stat.fabrication", "level": 1, "xp": 10, "station": "object.workbench", "inputs": {"item.scrap_steel": 1}, "output": ""}},
	"shop": {"name": "", "stock": []},
	"quest": {"name": "", "stages": {"not_started": 0, "started": 1, "done": 2}, "region": "", "start": "TODO: where to take it up.", "giver": "",
		"log": [{"at": [1], "text": "TODO: what has happened so far."}],
		"steps": [{"at": [1], "text": "TODO: what to do next", "places": [[0, 0, 0]]}], "done": [{"at": [2], "rewards": ["TODO: what they get"]}]},
	"ability": {"name": "", "description": "TODO: what it does.", "kind": "basic", "stat": "stat.strength", "level": 1, "cooldown": 14, "hits": [100]},
}

const QUEST_SCRIPT := """-- {title}. Stage.{quest}: {stages}.

local Quest = require("../shared/quest")
local quest = Quest.bind("{var}")

local function offer()
    say("TODO: what they want.")
    if options("TODO: yes.", "TODO: no.") == 1 then
        quest.set(Stage.{quest}.{going})
    end
end

local function collect()
    if not exchange({ take = { ["item.scrap_steel"] = 1 }, give = { ["item.scrip"] = 10 } }) then
        say("TODO: what is still missing.")
        return
    end
    quest.set(Stage.{quest}.{done})
    say("TODO: thanks.")
end

quest.on_talk("{npc}", {
    [Stage.{quest}.{before}] = offer,
    [Stage.{quest}.{going}] = collect,
}, function()
    say("TODO: what they say afterwards.")
end)
"""

var editor: Object
## The question that is up, if any.
var modal: CanvasLayer

func _init(of: Object) -> void:
	editor = of

func _ask(title: String, message := "") -> CanvasLayer:
	if is_instance_valid(modal):
		modal.close()
	modal = Modal.make(title, message)
	add_child(modal)
	return modal

# ---- making ----

func create() -> void:
	_new(editor.kind, "", {}, "")

func duplicate_shown() -> void:
	if editor.doc.has(editor.key):
		_new(editor.kind, editor.key, {}, editor.name_of(editor.key))

func recipe_for() -> void:
	var item: String = editor.key
	var start: Dictionary = STARTS.recipe.duplicate(true)
	start.data.output = item
	var name := item.get_slice(".", 1)
	if editor.doc.has("recipe." + name):
		editor.show_key("recipe." + name)
		editor.say("There is a recipe for it already.")
		return
	_make("recipe." + name, _file_for("recipe"), "", start)

func sell_in() -> void:
	var item: String = editor.key
	editor.pick("shop", "", func(shop: String) -> void:
		var stock: Array = editor.doc.value(shop).get("stock", [])
		for line: Dictionary in stock:
			if line.item == item:
				editor.show_key(shop)
				editor.say("It is on that shelf already.")
				return
		var error: String = editor.doc.insert(shop, ["stock"], stock.size(), {"item": item, "count": 5}, false)
		if error.is_empty():
			editor.show_key(shop)
		else:
			editor.say(error, true))

func shop_for() -> void:
	var keeper: String = editor.key
	var name := keeper.get_slice(".", 1)
	var shop := "shop." + name
	if not editor.doc.has(shop) and not _make(shop, _file_for("shop"), "", {"name": editor.name_of(keeper), "stock": []}):
		return
	var options: Array = editor.doc.value(keeper).get("options", [])
	if "Trade" not in options:
		editor.doc.set_value(keeper, ["options"], ["Trade"] + options, false)
	editor.doc.set_value(keeper, ["shop"], shop, false)
	editor.show_key(shop)

## A quest that the shown person gives: asked for its name, then made with its script.
func quest_from() -> void:
	var giver: String = editor.key
	var start: Dictionary = STARTS.quest.duplicate(true)
	start.npc = giver
	start.giver = editor.name_of(giver)
	start.steps[0].npc = giver
	_new("quest", "", start, "", quest_script)

## A script that already plays: the quest is offered, wants something, takes it and ends.
func quest_script() -> void:
	var quest: String = editor.key
	var value: Dictionary = editor.doc.value(quest)
	if value.get("npc", "").is_empty():
		editor.pick("npc", "", func(npc: String) -> void:
			editor.doc.set_value(quest, ["npc"], npc, false)
			quest_script())
		return
	var name := quest.get_slice(".", 1)
	var file := "scripts/server/quests/%s.luau" % name
	if not editor.doc.script_text(file).is_empty():
		editor.go_to_script(file, 1)
		return
	var stages: Dictionary = value.get("stages", {})
	var order: Array = stages.keys()
	order.sort_custom(func(a: String, b: String) -> bool: return stages[a] < stages[b])
	if order.size() < 3:
		editor.say("Give it three stages first: before, under way and done.", true)
		return
	var text := QUEST_SCRIPT.format({"title": value.name, "quest": name, "var": value.get("var", "var." + name), "npc": value.npc,
		"stages": ", ".join(order), "before": order[0], "going": order[1], "done": order[-1]})
	var error: String = editor.doc.write_script(file, text, false)
	if not error.is_empty():
		editor.say(error, true)
		return
	editor.show_script(true)
	editor.say("It plays as it is: write the lines marked TODO, and save.")

func _file_for(kind: String) -> String:
	var beside: String = editor.doc.file_of(editor.key) if editor.key.begins_with(kind + ".") else ""
	if kind == "quest" or (beside.is_empty() and editor.doc.keys(kind).is_empty()):
		return "data/%ss/new.toml" % kind
	return beside if not beside.is_empty() else editor.doc.file_of(editor.doc.keys(kind)[-1])

func _new(kind: String, like: String, start: Dictionary, name: String, then := Callable()) -> void:
	var asked := _ask("New %s" % kind if like.is_empty() else "Copy of %s" % name)
	var names := kind != "recipe" and kind not in ["var", "varbit", "container"]
	var title := LineEdit.new()
	title.placeholder_text = "Name, as the player reads it"
	title.text = name
	title.visible = names
	asked.add(title)
	var key := LineEdit.new()
	key.placeholder_text = "key"
	asked.add(key)
	var file := OptionButton.new()
	file.theme_type_variation = &"Chip"
	file.focus_mode = Control.FOCUS_NONE
	var files: Array = []
	for one: String in editor.doc.keys(kind):
		if editor.doc.file_of(one) not in files:
			files.append(editor.doc.file_of(one))
	var suggested := _file_for(kind)
	if suggested not in files:
		files.append(suggested)
	for one: String in files:
		file.add_item(one)
	file.select(files.find(suggested))
	asked.add(file)
	var refusal := Kit.note(" ")
	asked.add(refusal)
	var typed := [false]
	var full := func() -> String: return "%s.%s" % [kind, key.text.strip_edges()]
	var go: Button
	var apply := func() -> void:
		if not editor.doc.refuses_name(full.call()).is_empty():
			return
		var fields: Dictionary = start.duplicate(true)
		if like.is_empty() and fields.is_empty():
			fields = STARTS.get(kind, {}).duplicate(true)
			if fields.is_empty():
				fields = editor.Schema.fresh(editor.schema.kind(kind))
		if names:
			fields.name = title.text.strip_edges() if not title.text.strip_edges().is_empty() else key.text.capitalize()
		if kind == "quest" and like.is_empty():
			fields.steps[0].places[0] = editor._here()
		var into: String = files[file.selected]
		if kind == "quest" and into == "data/quests/new.toml":
			into = "data/quests/%s.toml" % key.text.strip_edges()
		asked.close()
		if _make(full.call(), into, like, fields) and then.is_valid():
			then.call()
	go = Kit.chip("Create", apply)
	var check := func() -> void:
		var why: String = editor.doc.refuses_name(full.call())
		refusal.text = why if not key.text.is_empty() else " "
		go.disabled = not why.is_empty()
	title.text_changed.connect(func(text: String) -> void:
		if not typed[0]:
			key.text = key_from(text)
		check.call())
	key.text_changed.connect(func(_t: String) -> void:
		typed[0] = true
		check.call())
	title.text_submitted.connect(func(_t: String) -> void: apply.call())
	key.text_submitted.connect(func(_t: String) -> void: apply.call())
	asked.buttons.add_child(go)
	asked.button("Cancel")
	if not name.is_empty():
		key.text = key_from(name) + "_2"
	check.call()
	(title if names else key).grab_focus()
	if names:
		title.select_all()

func _make(key: String, file: String, like: String, fields: Dictionary) -> bool:
	var error: String = editor.doc.create(key, file, like, fields)
	if not error.is_empty():
		editor.say(error, true)
		return false
	editor.search.text = ""
	editor.show_key(key)
	editor.form.focus_unwritten.call_deferred()
	editor.say("%s is new, in %s. Nothing is written until you save." % [key, file])
	return true

static func key_from(text: String) -> String:
	var out := ""
	for letter: String in text.to_lower().strip_edges():
		if letter in "abcdefghijklmnopqrstuvwxyz0123456789":
			out += letter
		elif letter in " -_" and not out.ends_with("_"):
			out += "_"
	return out.trim_suffix("_").lstrip("0123456789_")

## A field that only scripts read: its name and what sort of value. `then.call(name, value)`.
func script_field(then: Callable) -> void:
	var asked := _ask("A field for scripts", "The engine ignores it. A script reads it with def(key).name.")
	var name := LineEdit.new()
	name.placeholder_text = "name"
	asked.add(name)
	for choice: Array in [["Number", 1], ["Text", ""], ["Yes or no", true], ["List", []]]:
		var add := Kit.chip(choice[0], func() -> void:
			var called := key_from(name.text)
			if called.is_empty():
				name.grab_focus()
				return
			asked.close()
			then.call(called, choice[1]))
		asked.buttons.add_child(add)
	asked.button("Cancel")
	name.grab_focus()

func rename() -> void:
	var old: String = editor.key
	if not editor.doc.has(old):
		return
	var kind := old.get_slice(".", 0)
	var asked := _ask("Rename %s" % old, "The key, not the name the player reads. It changes in the data, the maps and the scripts, and keeps its id. Maps with unsaved changes should be saved first.")
	var name := LineEdit.new()
	name.text = old.get_slice(".", 1)
	asked.add(name)
	var refusal := Kit.note(" ")
	asked.add(refusal)
	var apply := func() -> void:
		var new := "%s.%s" % [kind, name.text.strip_edges()]
		var why: String = editor.doc.refuses_name(new)
		if not why.is_empty():
			refusal.text = why
			return
		asked.close()
		var done: Dictionary = editor.doc.rename(old, new)
		if not done.error.is_empty():
			editor.say(done.error, true)
			return
		editor._read_names()
		editor.show_key(new, false)
		editor.say("%s is now %s, in %d places." % [old, new, done.places])
	name.text_submitted.connect(func(_t: String) -> void: apply.call())
	asked.buttons.add_child(Kit.chip("Rename", apply))
	asked.button("Cancel")
	name.grab_focus()
	name.select_all()

func delete() -> void:
	var key: String = editor.key
	if not editor.doc.has(key):
		return
	var uses: Array = editor.doc.uses(key)
	var act := func() -> void:
		var keys: PackedStringArray = editor.doc.keys(editor.kind)
		var at := keys.find(key)
		var error: String = editor.doc.delete(key)
		if not error.is_empty():
			editor.say(error, true)
			return
		keys.remove_at(at)
		editor.key = ""
		if keys.is_empty():
			editor.refresh()
		else:
			editor.show_key(keys[mini(at, keys.size() - 1)], false)
		editor.say("%s is gone. Ctrl+Z brings it back." % key)
	if uses.is_empty():
		act.call()
		return
	var lines := PackedStringArray()
	for use: Dictionary in uses.slice(0, 8):
		lines.append(use.key if not use.key.is_empty() else "%s:%d" % [use.file, use.line])
	if uses.size() > 8:
		lines.append("and %d more" % (uses.size() - 8))
	var asked := _ask("Delete %s?" % key, "It is still named by:\n%s\n\nThose have to change before this can be saved." % "\n".join(lines))
	asked.button("Delete", act)
	asked.button("Cancel")

# ---- saving ----

func save(then := Callable()) -> void:
	var doc: Object = editor.doc
	if doc.dirty().is_empty():
		if then.is_valid():
			then.call()
		else:
			editor.say("Nothing to save.")
		return
	var changed: PackedStringArray = doc.changed_keys()
	var report: Dictionary = doc.save()
	if report.ok:
		var said := "Saved %d file%s" % [report.written.size(), "" if report.written.size() == 1 else "s"]
		if not report.new_ids.is_empty():
			said += ", %d new" % report.new_ids.size()
		editor.say(said + ".")
		editor.refresh()
		editor.saved(changed, report)
		if then.is_valid():
			then.call()
		return
	if not report.conflicts.is_empty():
		_conflict(report.conflicts, then)
		return
	var lines := PackedStringArray()
	for problem: Dictionary in report.problems.slice(0, 6):
		lines.append("%s:%d  %s: %s" % [problem.file, problem.line, problem.key, problem.message])
	if report.problems.size() > 6:
		lines.append("and %d more" % (report.problems.size() - 6))
	var asked := _ask("Not saved", "The game would not start with this.\n\n%s" % "\n\n".join(lines) if not lines.is_empty() else report.error)
	if not report.problems.is_empty() and editor.doc.has(report.problems[0].key):
		asked.button("Show me", func() -> void: editor.show_key(report.problems[0].key))
	asked.button("OK")

func _conflict(files: PackedStringArray, then: Callable) -> void:
	var asked := _ask("Changed on disk", "Not saved. Changed by something else since they were read here:\n%s\n\nTaking the disk's version drops your changes to those files. Everything else stays as you have it." % "\n".join(files))
	asked.button("Take the disk's", func() -> void:
		for file: String in files:
			var error: String = editor.doc.take_disk(file)
			if not error.is_empty():
				editor.say(error, true)
				return
		editor._read_names()
		if not editor.doc.has(editor.key):
			editor.show_kind(editor.kind)
		editor.refresh()
		save(then))
	asked.button("Cancel")

## Do `then` once nothing unsaved would be lost, or the author says to lose it.
func guard(then: Callable) -> void:
	var dirty: PackedStringArray = editor.doc.dirty()
	if dirty.is_empty():
		then.call()
		return
	var asked := _ask("Unsaved changes", "Changed and not saved: %s." % ", ".join(editor.doc.changed_keys() if not editor.doc.changed_keys().is_empty() else dirty))
	asked.button("Save", func() -> void: save(then))
	asked.button("Keep for later", then).tooltip_text = "They stay here, unsaved, until you come back"
	asked.button("Cancel")

func offer_recovery() -> void:
	var found: Dictionary = editor.doc.recovery()
	if found.is_empty() or not editor.doc.dirty().is_empty():
		return
	var when := Time.get_datetime_string_from_unix_time(found.when + Time.get_time_zone_from_system().bias * 60, true)
	var message := "Work that was not saved, from %s:\n%s" % [when, "\n".join(found.files)]
	if found.stale:
		message += "\n\nThe files on disk have changed since. Recovering brings back the older work."
	var asked := _ask("Recover unsaved work?", message)
	asked.button("Recover", func() -> void:
		var error: String = editor.doc.recover()
		editor._read_names()
		editor.refresh()
		editor.say(error if not error.is_empty() else "Recovered. Nothing is written until you save.", not error.is_empty()))
	asked.button("Throw it away", func() -> void: editor.doc.discard_recovery())
