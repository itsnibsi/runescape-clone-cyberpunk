--!strict
-- The arithmetic of a dig (`skills/dig.luau`), apart from it so that the numbers are in one place.

local Digs = {}

-- The drone's signal, 0 to 100: it climbs while you dig under the drone and fades while you dig anywhere else.
Digs.SIGNAL_STEP = 10
-- With the better receiver.
Digs.SIGNAL_STEP_TUNED = 15
Digs.SIGNAL_GOOD = 40
Digs.SIGNAL_FULL = 100
Digs.SIGNAL_AFTER_FULL = 60

-- One turn in this many, the drone moves on to another spot of the same kind.
Digs.DRONE_MOVES = 7
-- With the drone steadied.
Digs.DRONE_MOVES_STEADY = 12

-- The signal after a turn.
function Digs.signal(now: number, under_drone: boolean, tuned: boolean): number
    local climb = if tuned then Digs.SIGNAL_STEP_TUNED else Digs.SIGNAL_STEP
    local step = if under_drone then climb else -Digs.SIGNAL_STEP
    return math.clamp(now + step, 0, Digs.SIGNAL_FULL)
end

-- How far a turn uncovers the find, and what it teaches: a tenth more and a fifth more on a good signal.
function Digs.turn(precision: number, xp: number, signal: number): (number, number)
    if signal < Digs.SIGNAL_GOOD then
        return precision, xp
    end
    return precision + precision // 10, xp + xp // 5
end

return Digs
