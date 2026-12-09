# 0014: NPC timers, not endless scripts

**Decision.** A script gives a kind of NPC a named timer with a range of beats (`on_npc_timer`). The world holds the
time left, draws each wait from its seeded generator and sets the timer again before the handler runs. The handler runs
to the end and asks the world for what it wants (`relocate`). Later NPC behaviour (attacked, died, spawned) takes the
same shape as more events.

**Why.** A loop that never ends keeps what an NPC remembers inside Luau, where the world digest cannot see it, a reload
loses it, and one error stops that NPC for good. With a timer the state is the world's, a failed run costs one run, and
a reload keeps the time left (clamped to a shorter new interval).

**Costs.** A sequence over time is several runs, not one script reading top to bottom. A short pause inside one run
(`wait`) arrives with the first content that needs it, a special attack winding up.

**Also.** A jump is seen as leaving and, a tick later, appearing, because the client handles arrivals before departures
within a message and would otherwise drop the NPC.
