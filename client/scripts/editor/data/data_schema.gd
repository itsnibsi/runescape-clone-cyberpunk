## What the forms are made of: `content/schemas/data.schema.json`, which is generated from the types that read the
## content, so a new field shows up here by itself. `field(...)` turns a property into a plain dictionary:
## `{type, about, optional, default, low, high, choices, fields, required, items, least, most, names, keys, file, slot,
## places}`, with `type` one of text, int, bool, enum, either (a number or one of `choices`), table, list, map or any.

var error := ""
var _definitions := {}
var _kinds := {}

func load_from(content_dir: String, file := "data.schema.json") -> bool:
	var path := content_dir.path_join("schemas").path_join(file)
	var read: Variant = JSON.parse_string(FileAccess.get_file_as_string(path))
	if not read is Dictionary:
		error = "%s cannot be read; run `content-check -- --write`" % path
		return false
	_definitions = read.definitions
	_kinds = read.properties
	return true

func kinds() -> PackedStringArray:
	return PackedStringArray(_kinds.keys())

func kind(name: String) -> Dictionary:
	return field(_kinds[name].additionalProperties)

func field(of: Dictionary) -> Dictionary:
	var out := {"type": "any", "about": _plain(of.get("description", "")), "optional": false}
	_read(of, out)
	if of.has("default"):
		out.default = _whole(of.default)
	for extra: String in ["names", "keys", "file", "slot", "places"]:
		if of.has("x-" + extra):
			out[extra] = of["x-" + extra]
	return out

func _read(of: Dictionary, out: Dictionary) -> void:
	if of.has("$ref"):
		var target: Dictionary = _definitions[of["$ref"].get_file()]
		if out.about.is_empty():
			out.about = _plain(target.get("description", ""))
		_read(target, out)
		return
	for part: Dictionary in of.get("allOf", []):
		_read(part, out)
	if of.has("anyOf"):
		var parts: Array = of.anyOf.filter(func(p: Dictionary) -> bool: return p.get("type") != "null")
		out.optional = parts.size() < of.anyOf.size()
		if parts.size() == 1:
			_read(parts[0], out)
		elif parts.size() == 2 and parts[0].get("type") == "integer":
			_read(parts[0], out)
			var word := field(parts[1])
			out.type = "either"
			out.choices = word.get("choices", [])  # a word that is only text is for the one who asked to list
		return
	if of.has("oneOf"):
		out.type = "enum"
		out.choices = []
		for part: Dictionary in of.oneOf:
			out.choices.append_array(part.get("enum", [part.get("const")]))
		return
	var type: Variant = of.get("type")
	if type is Array:
		out.optional = out.optional or "null" in type
		type = type.filter(func(t: String) -> bool: return t != "null")
		if type.size() != 1:
			return
		type = type[0]
	if of.has("enum"):
		out.type = "enum"
		out.choices = of["enum"]
		return
	match type:
		"string":
			out.type = "text"
		"integer":
			out.type = "int"
			out.low = int(of.get("minimum", -2147483648))
			out.high = int(of.get("maximum", 2147483647))
		"number":
			out.type = "number"
		"boolean":
			out.type = "bool"
		"array":
			out.type = "list"
			out.items = field(of["items"]) if of.get("items") is Dictionary else {"type": "any", "about": "", "optional": false}
			out.least = int(of.get("minItems", 0))
			out.most = int(of.get("maxItems", 1000))
		"object":
			if of.has("properties"):
				out.type = "table"
				out.fields = {}
				out.required = of.get("required", [])
				for name: String in of.properties:
					out.fields[name] = field(of.properties[name])
				out.open = of.get("additionalProperties", true) is bool and of.get("additionalProperties", true)
			else:
				out.type = "map"
				var values: Variant = of.get("additionalProperties")
				out.items = field(values) if values is Dictionary else {"type": "any", "about": "", "optional": false}

## The least that can stand in a field: what a new row or section starts with.
static func fresh(of: Dictionary) -> Variant:
	if of.has("default") and of.default != null and not of.optional:
		return of.default
	match of.type:
		"int", "either":
			return clampi(1, of.low, of.high)
		"bool":
			return true
		"enum":
			return of.choices[0]
		"list":
			var list: Array = []
			for i: int in of.least:
				list.append(fresh(of.items))
			return list
		"table":
			var table := {}
			for name: String in of.required:
				table[name] = fresh(of.fields[name])
			return table
		"map":
			return {}
	return ""

## How a value that no field describes is edited.
static func like(value: Variant) -> Dictionary:
	var out := {"type": "text", "about": "", "optional": true}
	match typeof(value):
		TYPE_BOOL:
			out.type = "bool"
		TYPE_INT, TYPE_FLOAT:
			out.merge({"type": "int", "low": -2147483648, "high": 2147483647}, true)
		TYPE_ARRAY:
			var items := like(value[0]) if not value.is_empty() else {"type": "text", "about": "", "optional": false}
			out.merge({"type": "list", "items": items, "least": 0, "most": 1000}, true)
		TYPE_DICTIONARY:
			out.merge({"type": "table", "fields": {}, "required": [], "open": true}, true)
	return out

## Whether it fits on one line beside others.
static func is_small(of: Dictionary) -> bool:
	return of.type in ["int", "bool", "enum", "either"] or of.type == "list" and of.least == of.most and of.items.type == "int"

## JSON has no whole numbers of its own.
static func _whole(value: Variant) -> Variant:
	if value is float:
		return int(value)
	if value is Array:
		return value.map(_whole)
	return value

## The descriptions are written for documentation.
static func _plain(text: String) -> String:
	return text.replace("`", "").replace("\n", " ")
