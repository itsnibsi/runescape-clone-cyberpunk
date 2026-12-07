extends Node
## Headless check of the window layout and the window manager, run with `-- --quit-after-ui-smoke`. No server.
## Prints `UI_OK` or `UI_FAIL:<reason>`.

const SCREEN := Vector2(1280, 720)

func run(_args: PackedStringArray) -> void:
	# Compared this way so that a script error inside a check (which returns null) cannot pass.
	var problem: Variant = _model()
	if not (problem is String and problem.is_empty()):
		return _fail(str(problem))
	print("UI_OK")
	get_tree().quit(0)

func _frame(tabs: Array, corner: int, x: float, y: float, w: float, h: float) -> Dictionary:
	return {"tabs": tabs, "active": tabs[0], "corner": corner, "x": x, "y": y, "w": w, "h": h}

func _defaults() -> Dictionary:
	return {"v": 1, "hidden": [], "frames": [
		_frame(["minimap"], 1, 12, 12, 220, 220),
		_frame(["messages"], 2, 12, 12, 460, 170),
		_frame(["inventory", "skills"], 3, 12, 60, 200, 300),
		_frame(["strip"], 3, 12, 12, 200, 40),
	]}

## The frame holding `id`.
func _of(layout: Dictionary, id: String) -> Dictionary:
	for frame: Dictionary in layout.frames:
		if frame.tabs.has(id):
			return frame
	return {}

## Every window exactly once, whatever happened to the layout.
func _all_ids(layout: Dictionary) -> Array:
	var ids := []
	for frame: Dictionary in layout.frames:
		ids.append_array(frame.tabs)
	ids.sort()
	return ids

func _model() -> Variant:
	var Layout: Script = load("res://scripts/ui/layout.gd")
	var every := ["inventory", "messages", "minimap", "skills", "strip"]

	# Anchoring: a window keeps its distance from the nearest screen corner.
	var rect := Rect2(1068, 12, 200, 100)
	var anchored: Dictionary = Layout.anchor(rect, SCREEN)
	if anchored.corner != 1 or anchored.x != 12 or anchored.y != 12:
		return "a top-right window anchored as %s" % [anchored]
	var small := Vector2(80, 60)
	if Layout.place(anchored, Vector2(1920, 1080), small).position != Vector2(1708, 12):
		return "on a big screen it went to %s" % [Layout.place(anchored, Vector2(1920, 1080), small)]
	for corner: Rect2 in [Rect2(5, 7, 200, 100), Rect2(1000, 600, 200, 100), Rect2(30, 590, 200, 100)]:
		var kept: Dictionary = Layout.anchor(corner, SCREEN)
		Layout.place(kept, Vector2(1024, 640), small)
		if Layout.place(kept, SCREEN, small) != corner:
			return "%s came back as %s" % [corner, Layout.place(kept, SCREEN, small)]
	var far := _frame(["messages"], 0, 5000, 5000, 200, 100)
	if Layout.place(far, SCREEN, small) != Rect2(1080, 620, 200, 100):
		return "an off-screen window was placed at %s" % [Layout.place(far, SCREEN, small)]
	var huge := _frame(["messages"], 3, 0, 0, 9000, 10)
	if Layout.place(huge, SCREEN, small) != Rect2(0, 660, 1280, 60):
		return "a huge, flat window was placed at %s" % [Layout.place(huge, SCREEN, small)]

	# Snapping: within 10 px, to other windows and to the screen.
	var other := Rect2(500, 300, 200, 100)
	for near: Array in [
		[Rect2(291, 300, 200, 100), Vector2(300, 300)],  # 9 px short of its left side
		[Rect2(289, 150, 200, 100), Vector2(289, 150)],  # 11 px: left alone
		[Rect2(709, 305, 200, 100), Vector2(700, 300)],  # right side, tops level
		[Rect2(9, 611, 200, 100), Vector2(0, 620)],  # screen edges
		[Rect2(1071, 40, 200, 100), Vector2(1080, 40)],
	]:
		var moved: Rect2 = Layout.snap_move(near[0], [other], SCREEN)
		if moved != Rect2(near[1], near[0].size):
			return "moving %s snapped to %s, expected %s" % [near[0], moved, near[1]]
	var sized: Rect2 = Layout.snap_resize(Rect2(100, 100, 391, 191), [other], SCREEN)
	if sized != Rect2(100, 100, 400, 200):
		return "resizing snapped to %s" % [sized]
	if Layout.snap_resize(Rect2(100, 100, 380, 170), [other], SCREEN) != Rect2(100, 100, 380, 170):
		return "resizing snapped from 20 px away"

	# Reading what was saved: nothing broken may lose a window.
	var defaults := _defaults()
	for junk: String in ["", "nonsense", "[]", "{\"v\":99}", "{\"v\":1,\"frames\":7}", "12", "{"]:
		var read: Dictionary = Layout.parse(junk, defaults)
		if read != defaults:
			return "'%s' read as %s" % [junk, read]
	var mine := _defaults()
	_of(mine, "messages").x = 77.0
	mine.hidden = ["skills"]
	var text: String = Layout.serialize(mine)
	var back: Dictionary = Layout.parse(text, defaults)
	if _of(back, "messages").x != 77 or back.hidden != ["skills"] or _of(back, "inventory").tabs != ["inventory", "skills"]:
		return "'%s' read back as %s" % [text, back]
	var odd: Dictionary = Layout.parse(JSON.stringify({"v": 1, "hidden": ["strip", "ghost", "messages", 4], "frames": [
		{"tabs": ["ghost", "messages", "messages"], "active": "ghost", "corner": 9, "x": "left", "y": -50, "w": 1, "h": null},
		{"tabs": ["ghost"], "corner": 0, "x": 0, "y": 0, "w": 100, "h": 100},
		{"tabs": ["inventory", "minimap"], "active": "minimap", "corner": 0, "x": 1, "y": 2, "w": 300, "h": 300},
		"rubbish",
	]}), defaults, {"messages": Vector2(120, 80)})
	if _all_ids(odd) != every:
		return "a damaged layout holds %s" % [_all_ids(odd)]
	var repaired := _of(odd, "messages")
	if repaired.tabs != ["messages"] or repaired.active != "messages" or repaired.corner != 3:
		return "damaged frame read as %s" % [repaired]
	if repaired.x != 12 or repaired.y != 0 or repaired.w != 120 or repaired.h != 170:
		return "damaged numbers read as %s" % [repaired]
	if odd.hidden != ["messages"]:
		return "hidden read as %s" % [odd.hidden]
	if _of(odd, "inventory").tabs != ["inventory"] or _of(odd, "minimap").tabs != ["minimap"]:
		return "the minimap stayed in a tab group: %s" % [odd.frames]
	if _of(odd, "skills").tabs != ["skills"]:
		return "a missing window got %s" % [_of(odd, "skills")]

	# Tabs.
	var tabs := _defaults()
	if not Layout.join(tabs, "messages", "skills"):
		return "messages would not join"
	if _of(tabs, "messages").tabs != ["inventory", "skills", "messages"] or _of(tabs, "messages").active != "messages":
		return "joined as %s" % [_of(tabs, "messages")]
	Layout.pull_out(tabs, "messages", Rect2(40, 500, 460, 170), SCREEN)
	if _of(tabs, "messages").tabs != ["messages"] or _of(tabs, "inventory").tabs != ["inventory", "skills"]:
		return "pulled out as %s" % [tabs.frames]
	if Layout.place(_of(tabs, "messages"), SCREEN, small) != Rect2(40, 500, 460, 170):
		return "pulled out to %s" % [Layout.place(_of(tabs, "messages"), SCREEN, small)]
	if not _of(tabs, "inventory").tabs.has(_of(tabs, "inventory").active):
		return "the group's front tab is gone"
	for refused: Array in [["minimap", "inventory"], ["inventory", "minimap"], ["messages", "strip"], ["strip", "messages"], ["inventory", "skills"]]:
		if Layout.join(tabs, refused[0], refused[1]):
			return "%s joined %s" % refused
	# A whole group dropped on another window keeps its tabs together.
	Layout.join(tabs, "inventory", "messages")
	if _of(tabs, "messages").tabs != ["messages", "inventory", "skills"] or _of(tabs, "messages").active != "inventory":
		return "a group joined as %s" % [_of(tabs, "messages")]

	# The icon's rule: show, bring forward, hide.
	var icons := _defaults()
	icons.hidden = ["skills"]
	Layout.toggle(icons, "skills")
	if not icons.hidden.is_empty() or _of(icons, "skills").active != "skills":
		return "showing skills gave %s" % [icons]
	Layout.toggle(icons, "inventory")
	if not icons.hidden.is_empty() or _of(icons, "skills").active != "inventory":
		return "raising inventory gave %s" % [icons]
	Layout.toggle(icons, "inventory")
	if icons.hidden != ["inventory"] or _of(icons, "skills").active != "skills":
		return "hiding inventory gave %s" % [icons]
	Layout.toggle(icons, "strip")
	if icons.hidden.has("strip"):
		return "the icon strip was hidden"
	return ""

func _fail(reason: String) -> void:
	print("UI_FAIL:", reason)
	get_tree().quit(1)
