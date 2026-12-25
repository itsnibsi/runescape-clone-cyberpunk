extends Control
## Our health as a bar at the foot of the screen, and at its end the padlock that locks the interface.

const UiTheme := preload("res://scripts/ui/ui_theme.gd")
const WindowIcons := preload("res://scripts/ui/window_icons.gd")

## The space round everything, inside the window's own padding.
const INSET := 4.0
const LOCK := 20.0
## Health at or under this share is drawn brighter, so it is noticed without flashing.
const HURT := 0.3

## The padlock was clicked.
signal lock_pressed

var _health := Vector2i(100, 100)
var _locked := false
var _lock_hot := false

func _init() -> void:
	theme = UiTheme.theme()
	mouse_filter = Control.MOUSE_FILTER_PASS
	resized.connect(queue_redraw)

## Health, as the server last said it.
func set_health(current: int, maximum: int) -> void:
	if Vector2i(current, maximum) != _health:
		_health = Vector2i(current, maximum)
		queue_redraw()

func text() -> String:
	return "%d / %d" % [_health.x, _health.y]

## Lock or unlock, as the padlock shows it.
func set_locked(on: bool) -> void:
	if on != _locked:
		_locked = on
		queue_redraw()

func bar_rect() -> Rect2:
	return Rect2(INSET, INSET, size.x - LOCK - INSET * 3.0, size.y - INSET * 2.0)

## The padlock, in this control's own space and on screen.
func lock_rect() -> Rect2:
	return Rect2(size.x - LOCK - INSET, floorf((size.y - LOCK) / 2.0), LOCK, LOCK)

func lock_global_rect() -> Rect2:
	return Rect2(get_global_rect().position + lock_rect().position, lock_rect().size)

## What a click on the padlock at a screen point does, as `[text, colour]` parts for the pointer's tip, or none.
func tip_at(point: Vector2) -> Array:
	if not visible or not lock_global_rect().has_point(point):
		return []
	return [["Unlock " if _locked else "Lock ", UiTheme.TEXT], ["interface (Ctrl+L)", UiTheme.LABEL]]

func _get_tooltip(at_position: Vector2) -> String:
	return "Health " + text() if bar_rect().has_point(at_position) else ""

func _gui_input(event: InputEvent) -> void:
	if event is InputEventMouseMotion:
		var over := lock_rect().has_point(event.position)
		if over != _lock_hot:
			_lock_hot = over
			queue_redraw()
	elif event is InputEventMouseButton and event.button_index == MOUSE_BUTTON_LEFT and lock_rect().has_point(event.position):
		accept_event()
		if event.pressed:
			lock_pressed.emit()

func _draw() -> void:
	var pad := lock_rect()
	if _locked or _lock_hot:
		draw_rect(pad, UiTheme.ink("ability_lock", "plain" if _locked else "hover"))
	WindowIcons.draw(self, "lock" if _locked else "unlock", pad.position + (pad.size - Vector2(12.0, 12.0)) / 2.0, 12.0,
		UiTheme.TEXT if _locked or _lock_hot else Color(UiTheme.DIM, 0.8))
	var track := bar_rect()
	var share := clampf(float(_health.x) / float(maxi(_health.y, 1)), 0.0, 1.0)
	draw_rect(track, UiTheme.ink("meter"))
	draw_rect(Rect2(track.position, Vector2(track.size.x * share, track.size.y)),
		Color(UiTheme.LIFE.lightened(0.25) if share <= HURT else UiTheme.LIFE, 0.9))
	draw_rect(track, UiTheme.ink("ability_edge"), false, 1.0)
	var font := get_theme_default_font()
	var extent := font.get_string_size(text(), HORIZONTAL_ALIGNMENT_LEFT, -1, UiTheme.FONT_SMALL)
	var at := track.get_center() + Vector2(-extent.x / 2.0, font.get_ascent(UiTheme.FONT_SMALL) - extent.y / 2.0)
	draw_string_outline(font, at, text(), HORIZONTAL_ALIGNMENT_LEFT, -1, UiTheme.FONT_SMALL, 3, Color.BLACK)
	draw_string(font, at, text(), HORIZONTAL_ALIGNMENT_LEFT, -1, UiTheme.FONT_SMALL, UiTheme.TEXT)
