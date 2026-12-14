@tool
extends RefCounted
## The Quest Lab's logic, apart from its controls so it can be tested without an editor: reading the
## `studio quest-graph` document and `studio test --scenarios --json` runs, laying the graph out, and turning a
## scenario timeline into quest events.

## The graph shape this reads (`content-check --quests`).
const VERSION := 1
const SCRIPT_DIR := "content/scripts/server"
const SCENARIO_DIR := "server/tests/scenarios"

## {error, quests: [{key, name, var, file, region, difficulty, length, requires, nodes, edges, scripts, references}]}
## sorted by key. A node is {value, name, log, steps, ending, place, written_by, read_by}.
static func parse_graph(text: String) -> Dictionary:
	var out := {"error": "", "quests": []}
	var json := JSON.new()
	if json.parse(text.strip_edges()) != OK or not json.data is Dictionary:
		out.error = "`studio quest-graph` did not print JSON: %s" % text.left(200)
		return out
	var data: Dictionary = json.data
	if int(data.get("version", 0)) != VERSION or not data.get("quests") is Dictionary:
		out.error = "The quest graph has version %s; this Jig reads version %d." % [str(data.get("version", "?")), VERSION]
		return out
	var keys: Array = data.quests.keys()
	keys.sort()
	for key: String in keys:
		var quest: Dictionary = data.quests[key].duplicate()
		quest.key = key
		out.quests.append(quest)
	return out

## What a node is called: its stage name, else its number.
static func node_label(node: Dictionary) -> String:
	var name: Variant = node.get("name")
	return "%d" % int(node.value) if name == null else "%d  %s" % [int(node.value), str(name)]

## Top-left corners for `count` boxes of `box` size, left to right and wrapping at `width`, `gap` apart.
static func layout(count: int, box: Vector2, gap: Vector2, width: float) -> Array:
	var per_row := maxi(1, int((width + gap.x) / (box.x + gap.x)))
	var out := []
	for i in count:
		out.append(Vector2((i % per_row) * (box.x + gap.x), (i / per_row) * (box.y + gap.y)))
	return out

## Edges as [from index, to index] into `nodes`, for the edges whose ends are both nodes.
static func edge_indices(quest: Dictionary) -> Array:
	var pairs := []
	for edge: Dictionary in quest.edges:
		pairs.append([int(edge.from), int(edge.to)])
	return indices(quest, pairs)

## [from value, to value] pairs as [from index, to index] into `nodes`; pairs with an end that is no node, or repeats, drop out.
static func indices(quest: Dictionary, pairs: Array) -> Array:
	var index := {}
	for i in quest.nodes.size():
		index[int(quest.nodes[i].value)] = i
	var out := []
	for pair: Array in pairs:
		var a: Variant = index.get(int(pair[0]))
		var b: Variant = index.get(int(pair[1]))
		if a != null and b != null and [a, b] not in out:
			out.append([a, b])
	return out

## The path of a script site `{file, line}`, for the external editor.
static func site_path(site: Dictionary, root: String) -> String:
	return root.path_join(SCRIPT_DIR).path_join(str(site.file))

## The scenario names (keys of `texts`, the file text of each) that touch this quest's var.
static func scenarios_for(quest: Dictionary, texts: Dictionary) -> Array:
	var out := []
	for name: String in texts:
		if ("\"%s\"" % quest.var) in texts[name]:
			out.append(name)
	out.sort()
	return out

## The `studio` arguments that run these scenarios and print JSON.
static func run_args(names: Array) -> PackedStringArray:
	var args := PackedStringArray(["test", "--scenarios", "--json"])
	args.append_array(PackedStringArray(names))
	return args

## {error, ok, runs: [{name, ok, failures, timeline: [{tick, beat, kind, text}]}]}
static func parse_run(text: String) -> Dictionary:
	var out := {"error": "", "ok": false, "runs": []}
	var json := JSON.new()
	if json.parse(text.strip_edges()) != OK or not json.data is Dictionary or not json.data.get("scenarios") is Array:
		out.error = "`studio test --scenarios --json` did not print JSON: %s" % text.left(200)
		return out
	out.ok = bool(json.data.get("ok", false))
	for run: Dictionary in json.data.scenarios:
		var timeline := []
		for line: String in run.get("timeline", []):
			var event := parse_event(line)
			if not event.is_empty():
				timeline.append(event)
		out.runs.append({
			"name": str(run.get("name", "")),
			"ok": bool(run.get("ok", false)),
			"failures": run.get("failures", []),
			"timeline": timeline,
		})
	return out

## `[14/2] VARS var.crossing=1` as {tick, beat, kind, text}; empty when it is not a timeline line.
static func parse_event(line: String) -> Dictionary:
	var re := RegEx.create_from_string("^\\[(\\d+)/(\\d+)\\] (\\S+)\\s?(.*)$")
	var m := re.search(line)
	if m == null:
		return {}
	return {"tick": int(m.get_string(1)), "beat": int(m.get_string(2)), "kind": m.get_string(3), "text": m.get_string(4)}

## The var changes a `VARS` event carries: {var key: value}.
static func var_changes(event: Dictionary) -> Dictionary:
	var out := {}
	if event.kind != "VARS":
		return out
	for pair: String in event.text.split(" ", false):
		var at := pair.rfind("=")
		if at > 0 and pair.substr(at + 1).is_valid_int():
			out[pair.substr(0, at)] = int(pair.substr(at + 1))
	return out

## A scenario's timeline as the quest saw it: dialogue and messages as they were, scenario steps, the script cost,
## and the quest's own var as QUEST_STARTED, STAGE (with its name) and QUEST_COMPLETED. Inventory lines are left out.
## [{tick, beat, kind, text}]
static func quest_events(timeline: Array, quest: Dictionary) -> Array:
	var names := {}
	var endings := {}
	for node: Dictionary in quest.nodes:
		if node.get("name") != null:
			names[int(node.value)] = str(node.name)
		if node.get("ending") != null:
			endings[int(node.value)] = true
	var out := []
	var last := start_value(timeline, quest.var)
	for event: Dictionary in timeline:
		match event.kind:
			"VARS":
				var changes := var_changes(event)
				if not changes.has(quest.var) or int(changes[quest.var]) == last:
					continue
				var value := int(changes[quest.var])
				var label: String = names.get(value, str(value))
				var kind := "STAGE"
				if endings.has(value):
					kind = "QUEST_COMPLETED"
				elif last == 0 and value > 0:
					kind = "QUEST_STARTED"
				last = value
				out.append({"tick": event.tick, "beat": event.beat, "kind": kind, "value": value, "text": "%d  %s" % [value, label]})
			"INV", "CHARGE":
				continue
			_:
				out.append(event)
	return out

## The var's value in the first `VARS` event: where the character starts (the server sends them all on joining).
static func start_value(timeline: Array, var_key: String) -> int:
	for event: Dictionary in timeline:
		var changes := var_changes(event)
		if changes.has(var_key):
			return int(changes[var_key])
	return 0

## The moves a run made, as [from, to] in order and each once, given `quest_events` and the value it started at.
static func observed_edges(events: Array, start: int) -> Array:
	var out := []
	var at := start
	for event: Dictionary in events:
		if not event.has("value"):
			continue
		var edge := [at, int(event.value)]
		at = int(event.value)
		if edge[0] != edge[1] and edge not in out:
			out.append(edge)
	return out

## What a script cost, from a `SCRIPT n resume(s), t interrupts, most m/b` event: {runs, total, most, budget}.
static func script_cost(event: Dictionary) -> Dictionary:
	var m := RegEx.create_from_string("^(\\d+) resume\\(s\\), (\\d+) interrupts, most (\\d+)/(\\d+)").search(event.text)
	if m == null:
		return {}
	return {"runs": int(m.get_string(1)), "total": int(m.get_string(2)), "most": int(m.get_string(3)), "budget": int(m.get_string(4))}

## The heaviest single resume in a timeline, and the budget: {most, budget}.
static func heaviest(timeline: Array) -> Dictionary:
	var out := {"most": 0, "budget": 0}
	for event: Dictionary in timeline:
		if event.kind != "SCRIPT":
			continue
		var cost := script_cost(event)
		if not cost.is_empty() and cost.most >= out.most:
			out = {"most": cost.most, "budget": cost.budget}
	return out

## `studio play` arguments that start the game on a quest's stage: at its step's place when it has one, the var set.
## Dev commands, so only a debug build of the game and a dev server take them. [] when the stage has no place to go.
static func playtest_args(quest: Dictionary, node: Dictionary, godot: String) -> PackedStringArray:
	var commands := PackedStringArray()
	var place: Variant = node.get("place")
	if place is Array and place.size() == 3:
		commands.append("::tele %d %d %d" % [int(place[0]), int(place[1]), int(place[2])])
	commands.append("::var %s %d" % [str(quest.var).trim_prefix("var."), int(node.value)])
	return PackedStringArray(["play", "--godot", godot, "--cmd=" + ";".join(commands)])
