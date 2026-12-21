//! How long each part of the tick takes, so `::trace stages` can say where the time goes. Reading a clock changes
//! nothing the world does, so none of this is in its digest.

use std::time::{Duration, Instant};

/// The parts of a tick that are timed, in the order they run (`docs/tech/tick-order.md`).
pub const GROUPS: [&str; 7] = [
    "input",
    "interaction",
    "movement",
    "combat",
    "npcs",
    "upkeep",
    "views",
];

pub const INPUT: usize = 0;
pub const INTERACTION: usize = 1;
pub const MOVEMENT: usize = 2;
pub const COMBAT: usize = 3;
pub const NPCS: usize = 4;
pub const UPKEEP: usize = 5;
pub const VIEWS: usize = 6;

#[derive(Debug, Default)]
pub struct StageClock {
    sums: [Duration; GROUPS.len()],
    worst: [Duration; GROUPS.len()],
    last: [Duration; GROUPS.len()],
    ticks: u32,
    mark: Option<Instant>,
}

impl StageClock {
    /// The tick begins.
    pub fn start(&mut self) {
        self.ticks += 1;
        self.mark = Some(Instant::now());
    }

    /// The group that just ran ends here.
    pub fn lap(&mut self, group: usize) {
        let now = Instant::now();
        if let Some(mark) = self.mark.replace(now) {
            let took = now - mark;
            self.sums[group] += took;
            self.worst[group] = self.worst[group].max(took);
            self.last[group] = took;
        }
    }

    /// Microseconds each group took in the latest tick.
    pub fn last_micros(&self) -> [u64; GROUPS.len()] {
        self.last
            .map(|d| u64::try_from(d.as_micros()).unwrap_or(u64::MAX))
    }

    /// Averages and worst cases since the last report, as one line each, and starts over. `None` if no tick ran.
    pub fn report(&mut self) -> Option<Vec<String>> {
        if self.ticks == 0 {
            return None;
        }
        let ticks = self.ticks;
        let mut lines = vec![format!("{ticks} ticks, microseconds: average / worst")];
        for (i, name) in GROUPS.iter().enumerate() {
            lines.push(format!(
                "{name:<12}{:>7} /{:>7}",
                (self.sums[i] / ticks).as_micros(),
                self.worst[i].as_micros()
            ));
        }
        *self = Self::default();
        Some(lines)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_report_names_every_group_and_starts_over() {
        let mut clock = StageClock::default();
        assert!(clock.report().is_none());
        for _ in 0..3 {
            clock.start();
            for group in 0..GROUPS.len() {
                clock.lap(group);
            }
        }
        let lines = clock.report().expect("ticks ran");
        assert_eq!(lines.len(), 1 + GROUPS.len());
        assert!(lines[0].starts_with("3 ticks"));
        assert!(lines[1].starts_with("input"));
        assert!(clock.report().is_none());
    }
}
