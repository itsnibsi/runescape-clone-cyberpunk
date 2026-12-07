## How a number of items is written, in the inventory and over the ground.

## In full to 99,999, then `100K`, then `10M`.
static func short(count: int) -> String:
	if count < 100_000:
		return str(count)
	@warning_ignore("integer_division")
	return "%dK" % (count / 1000) if count < 10_000_000 else "%dM" % (count / 1_000_000)
