extends ScrollContainer
## A window of each kind the game has, side by side, to see a change of the look on all of them. Made again a moment after
## the look has changed: panels written by hand copy their colours when they are made.

const States := preload("res://scripts/gallery/states.gd")
const Cells := preload("res://scripts/gallery/cells.gd")
const StandIn := preload("res://scripts/gallery/stand_in.gd")
const UiTheme := preload("res://scripts/ui/ui_theme.gd")
const DELAY := 0.35
## None that fills the screen (the dialogue, a level gained): each would take the room of all the others.
const SHOWN := ["Kit: every widget", "Bank: all slots", "Shop: full shelf", "Inventory: full", "Equipment: all worn", "Skills: mid-level",
	"Character: level 99, all worn", "Journal: one in hand", "Abilities: level 99", "Tracker: every quest pinned",
	"Messages: full log"]

var broken := PackedStringArray()
var _flow := HFlowContainer.new()
var _conn := StandIn.new()
var _states: Array = []
var _source: States  # kept, or the callables in the states would point at nothing
var _wait := -1.0

func _init(library: RefCounted) -> void:
	size_flags_vertical = Control.SIZE_EXPAND_FILL
	_flow.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_flow.add_theme_constant_override(&"h_separation", UiTheme.PAD)
	_flow.add_theme_constant_override(&"v_separation", UiTheme.PAD)
	_flow.theme = UiTheme.theme()
	add_child(_flow)
	add_child(_conn)
	_source = States.new(library, _conn)

func remake_soon() -> void:
	_wait = DELAY

func remake() -> void:
	_wait = -1.0
	empty()
	_states = _source.list().filter(func(state: Dictionary) -> bool: return state.name in SHOWN)
	_states.sort_custom(func(a: Dictionary, b: Dictionary) -> bool: return SHOWN.find(a.name) < SHOWN.find(b.name))
	broken = Cells.fill(_flow, _states)

func empty() -> void:
	for cell: Node in _flow.get_children():
		_flow.remove_child(cell)
		cell.queue_free()

func _process(delta: float) -> void:
	if _wait > 0.0 and is_visible_in_tree():
		_wait -= delta
		if _wait <= 0.0:
			remake()
