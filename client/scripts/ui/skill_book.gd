extends RefCounted
## What content says about each skill, by the name the server calls it: its blurb, the name of its picture and the menu
## options that work with it. Filled once content is loaded; until then every skill is unknown.

static var _skills := {}  # skill name -> {about, icon}
static var _work := {}  # menu option -> true

static func load_from(library: RefCounted) -> void:
	use_list(library.skills())

## `list` as `ContentLibrary.skills()` gives it.
static func use_list(list: Array) -> void:
	_skills.clear()
	_work.clear()
	for skill: Dictionary in list:
		_skills[skill.name] = skill
		for verb: String in [skill.gather, skill.make]:
			if not verb.is_empty():
				_work[verb] = true

static func about(skill: String) -> String:
	return _skills.get(skill, {}).get("about", "")

static func icon(skill: String) -> String:
	return _skills.get(skill, {}).get("icon", "")

## Whether `verb` is the option that gathers or makes with some skill.
static func is_work(verb: String) -> bool:
	return _work.has(verb)
