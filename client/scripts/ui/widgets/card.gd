## A list entry set apart from the rest: the `Card` look around some content.

const NOT_FOUND := -1

## `content` inside a card. `filter` is how it takes the mouse (passes it on by default, so a list scrolls over it).
static func make(content: Control, filter := Control.MOUSE_FILTER_PASS) -> PanelContainer:
	var card := PanelContainer.new()
	card.theme_type_variation = &"Card"
	card.mouse_filter = filter
	card.add_child(content)
	return card
