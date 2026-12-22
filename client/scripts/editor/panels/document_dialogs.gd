extends Node
## What an editor asks about its files: saving, files changed on disk, unsaved work and recovery. The editor has `doc` (a
## `DataDocument` or `UiDocument`), `say`, `refresh`, `changed()` (what differs from the disk, by name),
## `saved(changed, report)`, `taken_from_disk()`, and `can_show(problem)` with `show_problem(problem)`.

const Modal := preload("res://scripts/editor/panels/modal.gd")
const Kit := preload("res://scripts/editor/panels/panel_kit.gd")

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

# ---- saving ----

func save(then := Callable()) -> void:
	var doc: Object = editor.doc
	if doc.dirty().is_empty():
		if then.is_valid():
			then.call()
		else:
			editor.say("Nothing to save.")
		return
	var changed: PackedStringArray = editor.changed()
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
	if not report.problems.is_empty() and editor.can_show(report.problems[0]):
		asked.button("Show me", func() -> void: editor.show_problem(report.problems[0]))
	asked.button("OK")

func _conflict(files: PackedStringArray, then: Callable) -> void:
	var asked := _ask("Changed on disk", "Not saved. Changed by something else since they were read here:\n%s\n\nTaking the disk's version drops your changes to those files. Everything else stays as you have it." % "\n".join(files))
	asked.button("Take the disk's", func() -> void:
		for file: String in files:
			var error: String = editor.doc.take_disk(file)
			if not error.is_empty():
				editor.say(error, true)
				return
		editor.taken_from_disk()
		save(then))
	asked.button("Cancel")

## Do `then` once nothing unsaved would be lost, or the author says to lose it.
func guard(then: Callable) -> void:
	var dirty: PackedStringArray = editor.doc.dirty()
	if dirty.is_empty():
		then.call()
		return
	var asked := _ask("Unsaved changes", "Changed and not saved: %s." % ", ".join(editor.changed() if not editor.changed().is_empty() else dirty))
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
	asked.must_answer = true  # until then nothing new is kept for recovery
	asked.button("Recover", func() -> void:
		var error: String = editor.doc.recover()
		editor.taken_from_disk()
		editor.say(error if not error.is_empty() else "Recovered. Nothing is written until you save.", not error.is_empty()))
	asked.button("Throw it away", func() -> void: editor.doc.discard_recovery())
