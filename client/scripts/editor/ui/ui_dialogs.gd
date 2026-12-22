extends "res://scripts/editor/panels/document_dialogs.gd"
## The interface editor's questions: a new window, another name for a part; those about its files are in
## `document_dialogs.gd`.

const DataDialogs := preload("res://scripts/editor/data/data_dialogs.gd")

func create() -> void:
	_name("New window", "It is made in a file of its own. Code has to open it before it shows in the game.", "Create", "", func(name: String) -> String:
		var error: String = editor.doc.create_window(name)
		if error.is_empty():
			editor.show_window(name)
			editor.say("%s is new. Nothing is written until you save." % name)
		return error)

func rename() -> void:
	var old: String = editor.part
	if old.is_empty():
		return
	if editor.needs().has(old):
		editor.say("The game's code asks for `%s` by this name." % old, true)
		return
	_name("Rename %s" % old, "", "Rename", old, func(name: String) -> String:
		var error: String = editor.doc.rename_part(editor.window, old, name)
		if error.is_empty():
			editor.part = name
			editor.refresh()
			editor.say("%s is now %s." % [old, name])
		return error)

## Ask for a name; `act.call(name)` answers why not, or "".
func _name(title: String, message: String, words: String, start: String, act: Callable) -> void:
	var asked := _ask(title, message)
	var field := LineEdit.new()
	field.text = start
	field.placeholder_text = "name"
	asked.add(field)
	var refusal := Kit.note(" ")
	asked.add(refusal)
	var apply := func() -> void:
		var why: String = act.call(DataDialogs.key_from(field.text))
		if why.is_empty():
			asked.close()
		else:
			refusal.text = why
	field.text_submitted.connect(func(_t: String) -> void: apply.call())
	asked.buttons.add_child(Kit.chip(words, apply))
	asked.button("Cancel")
	field.grab_focus()
	field.select_all()
