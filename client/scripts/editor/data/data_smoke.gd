## The data editor's part of the editor smoke (`editor_smoke.gd`), on a copy of the content: makes an item, its recipe
## and a shop line by the buttons, saves, and asks the running game for the new item. Answers what went wrong, or "".

const Modal := preload("res://scripts/editor/panels/modal.gd")

var _smoke: Node
var _world: Node
var _data: Object
var _doc: Object

func _init(smoke: Node, world: Node) -> void:
	_smoke = smoke
	_world = world

func run() -> String:
	_smoke._key(KEY_F6)
	await _smoke._frames(3)
	if not _world.editing_data():
		return "F6 did not open the data editor"
	_data = _world.data_editor
	_doc = _data.doc
	for part: Callable in [_every_form, _makes_things, _keeps_work, _saves_and_plays, _scripts, _refuses]:
		var why: String = await part.call()
		if not why.is_empty():
			return why
	# F5 is back in the game with the thing to try, here one more in the bag.
	_data.show_key("item.smoke_kettle")
	_smoke._key(KEY_F5)
	if not await _smoke._until(func() -> bool: return not _world.editing_data()):
		return "F5 did not go back to the game: %s" % _data._status.text
	var kettles := func() -> int:
		return _world.slot_panels.inventory.items.values().filter(func(i: Dictionary) -> bool:
			return _world._library.item(i.item).key == "item.smoke_kettle").size()
	if not await _smoke._until(func() -> bool: return kettles.call() == 2):
		return "F5 on an item did not give one to try (%d)" % kettles.call()
	# What is clicked in the game knows its definition, so F6 can open on it.
	for target: Dictionary in _world.map.targets(_world.rig.camera.global_position, Vector3.DOWN).slice(0, 5):
		if not _doc.has(target.get("key", "")):
			return "a thing in the game does not know its definition: %s" % target.name
	return "the data editor stayed open" if _world.editing_data() or Modal.open_count != 0 else ""

## Every kind opens, and looking at a definition changes nothing.
func _every_form() -> String:
	for kind: String in _data.schema.kinds():
		for key: String in _doc.keys(kind).slice(0, 12):
			_data.show_key(key)
			await _smoke._frames(1)
			if _data.form._controls.is_empty():
				return "no form for %s" % key
	if not _doc.dirty().is_empty():
		return "looking at definitions changed %s" % _doc.dirty()
	return ""

func _makes_things() -> String:
	_data.show_kind("item")
	_smoke._key(KEY_N, true)
	await _smoke._frames(2)
	if not is_instance_valid(_data.dialogs.modal):
		return "Ctrl+N asked nothing"
	var fields: Array = _data.dialogs.modal.find_children("*", "LineEdit", true, false)
	fields[0].text = "Smoke Kettle"
	fields[0].text_changed.emit(fields[0].text)
	if fields[1].text != "smoke_kettle":
		return "the key made of the name is %s" % fields[1].text
	_smoke._key(KEY_ENTER)
	await _smoke._frames(2)
	if _data.key != "item.smoke_kettle":
		return "the new item is not shown (%s)" % _data.key
	# Typing a word is one step to take back.
	var examine: LineEdit = _data.form._controls[str(["examine"])]
	for text: String in ["H", "Ho", "Hot", "Hot."]:
		examine.text = text
		examine.text_changed.emit(text)
	await _smoke._frames(2)
	if _doc.value(_data.key).examine != "Hot.":
		return "typing did not reach the document"
	_data.undo()
	if not _doc.value(_data.key).examine.begins_with("TODO"):
		return "one undo did not take the typing back (%s)" % _doc.value(_data.key).examine
	_data.redo()
	_press("Recipe for it")
	await _smoke._frames(2)
	if _data.key != "recipe.smoke_kettle" or _doc.value(_data.key).data.output != "item.smoke_kettle":
		return "no recipe was made for it"
	_data.show_key("item.smoke_kettle")
	_press("Sell it in")
	await _smoke._frames(2)
	var picker: CanvasLayer = null
	for child: Node in _data.get_children():
		if child.has_method("take"):
			picker = child
	if picker == null:
		return "no picker for the shop"
	picker.take()
	await _smoke._frames(2)
	if not _data.key.begins_with("shop.") or _doc.value(_data.key).stock[-1].item != "item.smoke_kettle":
		return "it is not in the shop"
	await _smoke._until(func() -> bool: return _data._problem_wait < 0.0)
	var errors: Array = _data.problems.filter(func(p: Dictionary) -> bool: return p.severity == "error")
	if not errors.is_empty():
		return "what was made has problems: %s" % [errors]
	await _smoke._shot("d1_data")
	return ""

## Unsaved work is offered by a document that never saw this one closed.
func _keeps_work() -> String:
	var after: Object = ClassDB.instantiate("DataDocument")
	after.open(_world.content_path())
	after.set_recovery_dir(_data.Kit.recovery_dir(_data.RECOVERY_DIR))
	if after.recovery().is_empty():
		return "nothing to recover after a crash"
	if not after.recover().is_empty() or not after.has("item.smoke_kettle"):
		return "the recovered work lacks the item"
	return ""

func _saves_and_plays() -> String:
	var file: String = _world.content_path().path_join(_doc.file_of("item.smoke_kettle"))
	var before := FileAccess.get_file_as_string(file)
	_smoke._key(KEY_S, true)
	if not await _smoke._until(func() -> bool: return _data._status.text.contains("The game has it") or is_instance_valid(_data.dialogs.modal)):
		return "saving ended with: %s" % _data._status.text
	if not _doc.dirty().is_empty():
		return "not saved: %s" % _data._status.text
	if not FileAccess.get_file_as_string(file).begins_with(before.strip_edges(false)):
		return "saving changed more of %s than was edited" % file
	var id: int = 0
	for one: int in _world._library.item_ids():
		if _world._library.item(one).key == "item.smoke_kettle":
			id = one
	if id == 0:
		return "the client does not know the new item"
	_world.say_to_server("::item smoke_kettle")
	if not await _smoke._until(func() -> bool: return _world.slot_panels.inventory.items.values().any(func(i: Dictionary) -> bool: return i.item == id)):
		return "the running game does not give the new item"
	return ""

## A quest made from a person plays once saved, and a script that does not load is shown at its line.
func _scripts() -> String:
	var giver := ""
	var about: Array = _world.npcs.values().map(func(n: Dictionary) -> String: return _world._library.npc(n.content).key)
	for one: String in _doc.keys("npc"):
		if one in about and _data.scripts_of(one).is_empty() and "Talk to" in _doc.value(one).get("options", []):
			giver = one
			break
	_data.show_key(giver)
	_press("Quest from them")
	await _smoke._frames(2)
	var title: LineEdit = _data.dialogs.modal.find_children("*", "LineEdit", true, false)[0]
	title.text = "Smoke Errand"
	title.text_changed.emit(title.text)
	title.text_submitted.emit(title.text)
	await _smoke._frames(2)
	if _data.key != "quest.smoke_errand" or not _data.scripting or _data.script_view.file != "scripts/server/quests/smoke_errand.luau":
		return "no quest with a script came of it (%s)" % _data._status.text
	await _smoke._shot("d2_script")
	_smoke._key(KEY_S, true)
	if not await _smoke._until(func() -> bool: return _data._status.text.contains("The game")):
		return "saving the quest ended with: %s" % _data._status.text
	if not _data._status.text.contains("The game has it"):
		return "the script made for a quest does not load: %s" % _data._status.text
	# Their mark is there at once, and goes when it is taken up.
	var id: int = 0
	for one: int in _world.npcs:
		if _world._library.npc(_world.npcs[one].content).key == giver:
			id = one
	if id != 0:
		if _world.views[id].quest_mark() != "!":
			return "whoever gives the new quest has no mark"
		_world.say_to_server("::var smoke_errand 1")
		if not await _smoke._until(func() -> bool: return _world.views[id].quest_mark() != "!"):
			return "the mark stays after the quest is taken up"
	var code: CodeEdit = _data.script_view.code
	var good := code.text
	code.text = good.replace("item.scrap_steel", "item.scrap_stele")
	code.text_changed.emit()
	_data.save()
	if not await _smoke._until(func() -> bool: return _data._status.text.contains("did you mean item.scrap_steel?")):
		return "a misspelt key is not explained: %s" % _data._status.text
	if not code.get_line(code.get_caret_line()).contains("item.scrap_stele"):
		return "the wrong line is shown: %s" % code.get_line(code.get_caret_line())
	await _smoke._shot("d3_refused")
	code.text = good
	code.text_changed.emit()
	_data.save()
	if not await _smoke._until(func() -> bool: return _data._status.text.contains("The game has it")):
		return "the mended script is not taken: %s" % _data._status.text
	_data.show_script(false)
	_data.show_key(_doc.keys("shop")[0])
	return ""

func _refuses() -> String:
	# Broken content is not written.
	var shop: String = _data.key
	var file: String = _world.content_path().path_join(_doc.file_of(shop))
	var before := FileAccess.get_file_as_string(file)
	_doc.set_value(shop, ["stock", 0, "item"], "item.nowhere", false)
	_data.save()
	await _smoke._frames(2)
	if not is_instance_valid(_data.dialogs.modal) or FileAccess.get_file_as_string(file) != before:
		return "content with an error in it was saved"
	_data.dialogs.modal.close()
	_data.undo()
	# Nor over someone else's changes.
	_doc.set_value(shop, ["name"], "Mine", false)
	var theirs := before + "\n# theirs\n"
	FileAccess.open(file, FileAccess.WRITE).store_string(theirs)
	_data.save()
	await _smoke._frames(2)
	if FileAccess.get_file_as_string(file) != theirs:
		return "a file changed on disk was written over"
	for button: Button in _data.dialogs.modal.buttons.get_children():
		if button.text == "Take the disk's":
			button.pressed.emit()
	await _smoke._frames(2)
	if not _doc.dirty().is_empty() or _doc.value(shop).name == "Mine":
		return "the disk's version was not taken"
	return ""

func _press(text: String) -> void:
	for button: Node in _data._actions.get_children():
		if button is Button and button.text == text:
			button.pressed.emit()
			return
