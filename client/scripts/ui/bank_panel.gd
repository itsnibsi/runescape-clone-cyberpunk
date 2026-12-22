extends "res://scripts/ui/built_window.gd"
## The bank, over the middle of the screen, made from `content/ui/bank.toml`. Here are only the names by which the rest of
## the client knows its parts. Its second page also says what a click on a banked piece of gear does: put it on.

var grid: InventoryPanel:
	get: return parts.stored
var carried: InventoryPanel:
	get: return parts.carried
var gear: WornGrid:
	get: return parts.gear
var picks: AmountRow:
	get: return parts.picks
var search: TextField:
	get: return parts.search
var title_label: Label:
	get: return parts.heading
var close_button: Button:
	get: return parts.shut
var deposit_all: Button:
	get: return parts.bank_all
## 0 the inventory, 1 the equipment.
var tab: int:
	get: return parts.pages.shown

func _init(library: RefCounted) -> void:
	super("bank", library)
	needs = {"stored": "slots", "carried": "slots", "gear": "slots", "picks": "amount", "search": "field", "heading": "label",
		"shut": "button", "bank_all": "button", "pages": "tabs"}
	visible = false

## The server says the bank is open, with this in it.
func open(items: Array) -> void:
	fill("bank.slots", items)
	grid.scroll_vertical = 0
	visible = true

func show_tab(index: int) -> void:
	parts.pages.show_page(index)

func tab_button(index: int) -> Button:
	return parts.pages.button(index)
