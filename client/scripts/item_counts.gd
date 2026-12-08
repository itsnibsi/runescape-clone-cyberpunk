## How a number of items, or of Scrip, is written: in the inventory, over the ground and in shops.

## In full to 99,999, then `100K`, then `10M`, then `2.1B` and `1T`. Never rounded up, so it cannot promise money that
## is not there.
static func short(count: int) -> String:
	if count < 100_000:
		return str(count)
	@warning_ignore("integer_division")
	if count < 10_000_000:
		return "%dK" % (count / 1000)
	@warning_ignore("integer_division")
	if count < 1_000_000_000:
		return "%dM" % (count / 1_000_000)
	if count < 1_000_000_000_000:
		return _tenths(count, 1_000_000_000) + "B"
	return _tenths(count, 1_000_000_000_000) + "T"

## The colour that goes with `short`'s letter: yellow without one, then white, green, blue and violet.
static func color(count: int) -> Color:
	if count < 100_000:
		return Color(1.0, 0.90, 0.45)
	if count < 10_000_000:
		return Color(0.93, 0.94, 0.95)
	if count < 1_000_000_000:
		return Color(0.52, 0.87, 0.52)
	if count < 1_000_000_000_000:
		return Color(0.50, 0.77, 1.0)
	return Color(0.80, 0.63, 1.0)

## 14000000 as 14,000,000.
static func grouped(number: int) -> String:
	var digits := str(number)
	for at in range(digits.length() - 3, 0, -3):
		digits = digits.insert(at, ",")
	return digits

## `count` in `unit`s with one decimal, left off when it is 0.
static func _tenths(count: int, unit: int) -> String:
	@warning_ignore("integer_division")
	var tenths := count / (unit / 10)
	@warning_ignore("integer_division")
	var whole := str(tenths / 10)
	return whole if tenths % 10 == 0 else "%s.%d" % [whole, tenths % 10]
