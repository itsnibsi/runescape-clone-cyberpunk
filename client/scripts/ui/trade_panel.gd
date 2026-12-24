extends "res://scripts/ui/built_window.gd"
## Trading with another player, over the middle of the screen, made from `content/ui/trade.toml`: what I offer, what
## they offer and my inventory to offer from. The server holds the trade; this shows its last word. Here is what the file
## cannot say: which screen is up, what each side is worth and what has been taken out of their offer.

## The first screen, or the last look.
var confirm := false

var _with := ""
var _revision := 0
var _accepted := false

var mine: InventoryPanel:
	get: return parts.mine
var theirs: InventoryPanel:
	get: return parts.theirs
var carried: InventoryPanel:
	get: return parts.carried
var picks: AmountRow:
	get: return parts.picks
var accept_button: Button:
	get: return parts.accept

func _init(library: RefCounted) -> void:
	super("trade", library)
	needs = {"mine": "slots", "theirs": "slots", "carried": "slots", "picks": "amount", "accept": "button"}
	visible = false
	acted.connect(func(action: String) -> void:
		if action == "accept" and conn != null:
			asking.emit("trade_accept")
			conn.trade_accept(_revision))
	rebuilt.connect(_wire)
	_wire()

func _wire() -> void:
	carried.dim = func(slot: int) -> bool: return not carried.info(slot).get("tradeable", false)
	carried.fade = func(slot: int) -> bool: return mine.items.has(slot) and mine.items[slot].count >= carried.items[slot].count

## The server's `trade` event: `with`, `revision`, `confirm`, `mine`, `theirs`, `marked`, `accepted`, `they_accepted`.
func show_trade(event: Dictionary) -> void:
	_with = event.with
	_revision = event.revision
	_accepted = event.accepted
	confirm = event.confirm
	visible = true
	fill("trade.mine", event.mine)
	fill("trade.theirs", event.theirs)
	var marked := {}
	for slot: int in event.marked:
		marked[slot] = true
	theirs.flagged = marked
	carried.locked = confirm
	mine.locked = confirm
	carried.refresh()
	tell("trade.title", ("Confirm the trade with %s" if confirm else "Trading with %s") % _with)
	tell("trade.their_name", "%s offers" % _with)
	var mine_worth := _worth(mine)
	var their_worth := _worth(theirs)
	tell_price("trade.my_value", mine_worth, mine_worth)
	tell_price("trade.their_value", their_worth, their_worth)
	tell("trade.warning", "" if marked.is_empty() else "%s has changed the offer. Check the marked cells." % _with, "worse")
	var status := "Last look: check both sides." if confirm else "Offer, then accept."
	if event.accepted:
		status = "Waiting for %s." % _with
	elif event.they_accepted:
		status = "%s has accepted." % _with
	tell("trade.status", status, "amber" if event.they_accepted else "")
	accept_button.text = "Confirm" if confirm else "Accept"
	accept_button.disabled = _accepted

func show_carried(items: Array) -> void:
	fill("inventory.slots", items)

func warning_text() -> String:
	return shown_text("trade.warning")

func status_text() -> String:
	return shown_text("trade.status")

func title() -> String:
	return shown_text("trade.title")

func _worth(grid: InventoryPanel) -> int:
	var total := 0
	for slot: int in grid.items:
		total += int(grid.info(slot).get("value", 0)) * int(grid.items[slot].count)
	return total
