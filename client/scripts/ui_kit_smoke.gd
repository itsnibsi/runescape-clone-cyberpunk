extends RefCounted
## Part of the UI smoke: windows built from files (`ui/built_window.gd`) are laid out as `docs/design/ui-format.md` says,
## and their widgets answer. Each check returns "" or what is wrong.

const BuiltWindow := preload("res://scripts/ui/built_window.gd")
const BankPanel := preload("res://scripts/ui/bank_panel.gd")
const UiTheme := preload("res://scripts/ui/ui_theme.gd")
const ContentFolder := preload("res://scripts/content_folder.gd")
const States := preload("res://scripts/gallery/states.gd")

var _host: Node
var _library: RefCounted

func check(host: Node) -> Variant:
	_host = host
	_library = ClassDB.instantiate("ContentLibrary")
	if not _library.load(ContentFolder.path()):
		return "content: %s" % _library.last_error()
	for part: Callable in [_files, _layout, _answers, _bank_as_today]:
		var wrong: Variant = await part.call()
		if not (wrong is String and wrong.is_empty()):
			return "kit: %s" % wrong
	return ""

func _files() -> Variant:
	if UiTheme.files.windows() != PackedStringArray(["bank", "inventory"]):
		return "the windows are %s" % [UiTheme.files.windows()]
	if not UiTheme.files.window("nothing").is_empty():
		return "a window that is not there is described"
	var files := _read(FileAccess.get_file_as_string(States.KIT).replace("across = 4,", "acros = 4,"))
	if not files.last_error().contains("acros") or not files.windows().is_empty():
		return "a broken file said '%s'" % files.last_error()
	return ""

func _read(kit: String) -> RefCounted:
	var files: RefCounted = ClassDB.instantiate("UiFiles")
	files.load_with(ContentFolder.path(), "ui/kit.toml", kit)
	return files

func _show(description: Dictionary, size := Vector2.ZERO) -> BuiltWindow:
	var made := BuiltWindow.new(description, _library)
	_host.add_child(made)
	made.size = size
	var items := range(28).map(func(slot: int) -> Dictionary: return {"slot": slot, "item": _library.item_ids()[slot], "count": 2})
	for data: String in ["inventory.slots", "bank.slots"]:
		made.fill(data, items)
	return made

func _settled() -> void:
	for i in 3:
		await _host.get_tree().process_frame

## The sampler, wide enough that what is left over is shared.
func _layout() -> Variant:
	var kit := _show(_read(FileAccess.get_file_as_string(States.KIT)).window("kit"), Vector2(800, 600))
	await _settled()
	var p := kit.parts
	if p.all.size != Vector2(800, 600):
		return "a docked root does not take the whole frame: %s" % p.all.size
	if absf(p.left.size.x - p.right.size.x) > 1.0 or p.left.size.x < 200.0:
		return "two that fill are %s and %s wide" % [p.left.size.x, p.right.size.x]
	if p.short.size.x != 90.0 or p.fit.size.x != p.fit.get_combined_minimum_size().x:
		return "a size in points is %s, one that fits %s" % [p.short.size.x, p.fit.size.x]
	if p.fit.position.x - 90.0 != 6.0 or p.controls.position.y - p.sizes.get_rect().end.y != UiTheme.GAP:
		return "the gaps are %s and %s" % [p.fit.position.x - 90.0, p.controls.position.y - p.sizes.get_rect().end.y]
	for square: String in ["bag", "shut"]:
		if p[square].size != Vector2(26, 26):
			return "the button `%s` is stretched to %s" % [square, p[square].size]
	if p.fixed.columns() != 4 or p.fixed.size.x != 172.0 or p.fixed.slot_rect(0).position.x != p.fixed.global_position.x - 2.0:
		return "4 across is %s across, %s wide, from %s" % [p.fixed.columns(), p.fixed.size.x, p.fixed.slot_rect(0).position]
	if p.centred.size.x < 250.0 or p.centred.columns() != int(p.centred.size.x / 40.0):
		return "slots that flow are %s across in %s" % [p.centred.columns(), p.centred.size.x]
	var names: PackedStringArray = _library.gear_slots()
	for placed: Array in [["Head", 0, 0], ["Pocket", 1, 0], ["Back", 2, 0], ["Ring", 2, 3]]:
		var at: Vector2 = p.worn.slot_rect(names.find(placed[0])).position - p.worn.global_position
		if p.worn.size.x != 120.0 or at != Vector2(placed[1], placed[2]) * 40.0:
			return "the %s slot is at %s of %s" % [placed[0], at, p.worn.size]
	if p.heading.get_theme_font_size("font_size") != UiTheme.type_of("title").size or not p.caps.uppercase \
			or p.note.get_theme_color("font_color") != UiTheme.ink("note"):
		return "a label is not in its style"
	if p.card.get_theme_stylebox("panel") != UiTheme.style_box("card"):
		return "a panel is not in its style"
	var before: Vector2 = kit.get_combined_minimum_size()
	p.pages.button(1).pressed.emit()
	await _settled()
	if kit.get_combined_minimum_size() != before or p.words.size != p.grids.size or p.grids.visible or not p.words.visible:
		return "turning a page moves things: %s to %s" % [before, kit.get_combined_minimum_size()]
	if kit.is_shown("grids") or not kit.is_shown("words"):
		return "the window does not know which page is shown"
	kit.queue_free()
	return ""

func _answers() -> Variant:
	var kit := _show(_read(FileAccess.get_file_as_string(States.KIT)).window("kit"))
	await _settled()
	var p := kit.parts
	var heard := []
	kit.pressed.connect(func(node: String) -> void: heard.append(node))
	kit.slot_clicked.connect(func(node: String, slot: int) -> void: heard.append([node, slot]))
	kit.slot_menu.connect(func(node: String, slot: int, _at: Vector2) -> void: heard.append([node, slot, "menu"]))
	kit.slot_moved.connect(func(node: String, from: int, to: int) -> void: heard.append([node, from, to]))
	p.shut.pressed.emit()
	p.fixed.clicked.emit(3)
	p.fixed.clicked.emit(99)  # nothing there
	p.centred.menu_requested.emit(4, Vector2.ZERO)
	p.centred.moved.emit(1, 2)
	if heard != ["shut", ["fixed", 3], ["centred", 4, "menu"], ["centred", 1, 2]]:
		return "the window said %s" % [heard]
	if not p.fixed.fixed or p.centred.fixed:
		return "`drag` does not say what can be dragged"
	if p.amount.amount != 2 or p.amount.label.text != "How many":
		return "the first amount is %s" % p.amount.amount
	p.amount.button(BuiltWindow.AmountRow.ALL).pressed.emit()
	var words: Array = p.amount.entries("Take", {}, func(_n: int) -> void: pass).map(func(e: Dictionary) -> String: return e.get("verb", e.kind))
	if words != ["Take All", "Take 2", "Take 50", "Take X…", "examine", "cancel"]:
		return "the amounts offer %s" % [words]
	p.search.text = _library.item(_library.item_ids()[27]).name
	p.search.text_changed.emit(p.search.text)
	if p.fixed.fade.call(27) or not p.fixed.fade.call(0) or p.fixed.scroll_vertical == 0:
		return "a search does not show what it finds"
	p.search.grab_focus()
	p.search.text_submitted.emit("")
	if p.search.has_focus():
		return "Enter does not leave the search"
	kit.queue_free()
	return ""

## The bank from its file has every part where the one in code has it, so step 4 can swap them.
func _bank_as_today() -> Variant:
	var built := _show(UiTheme.files.window("bank"))
	var today := BankPanel.new(_library)
	_host.add_child(today)
	today.open([])
	for tab in 2:
		today.show_tab(tab)
		built.parts.pages.show_page(tab)
		await _settled()
		var pairs := {"heading": today.title_label, "shut": today.close_button, "search": today.search, "stored": today.grid,
			"picks": today.picks, "bank_all": today.deposit_all}
		var page := "gear" if tab == 1 else "carried"
		var old: Control = today.gear if tab == 1 else today.carried
		for slot in 12 if tab == 1 else 28:
			if built.parts[page].slot_rect(slot) != old.slot_rect(slot):
				return "%s slot %d is at %s, today at %s" % [page, slot, built.parts[page].slot_rect(slot), old.slot_rect(slot)]
		for part: String in pairs:
			var here: Rect2 = built.parts[part].get_global_rect()
			var there: Rect2 = pairs[part].get_global_rect()
			if part == "heading":  # as tall as its row, with its text in the middle, where today's is
				there = Rect2(there.position.x, there.get_center().y - here.size.y / 2.0, there.size.x, here.size.y)
			if here != there:
				return "the bank's `%s` is at %s, today at %s" % [part, here, there]
	if built.size != today.size:
		return "the bank from its file is %s, today %s" % [built.size, today.size]
	built.queue_free()
	today.queue_free()
	return ""
