//! How much processor and memory processes use, for the dev view.

use crate::numeric::count_f32;
use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, System};

/// One process's use.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Usage {
    /// Percent of the whole machine, since the last sample (0 on the first).
    pub cpu_percent: f32,
    pub memory_bytes: u64,
}

/// Keeps what it needs between samples to work out processor use.
pub struct Meter {
    /// `None` where the system cannot be read at all.
    system: Option<System>,
}

impl Default for Meter {
    fn default() -> Self {
        Self {
            system: System::new().ok(),
        }
    }
}

impl Meter {
    /// The use of each process in `pids`, in order; `None` for one that cannot be read.
    pub fn sample(&mut self, pids: &[u32]) -> Vec<Option<Usage>> {
        let wanted: Vec<Pid> = pids.iter().map(|&p| Pid::from_u32(p)).collect();
        let Some(system) = &mut self.system else {
            return vec![None; pids.len()];
        };
        system.refresh_processes_specifics(
            ProcessesToUpdate::Some(&wanted),
            true,
            ProcessRefreshKind::nothing().with_cpu().with_memory(),
        );
        // `cpu_usage` counts one busy core as 100.
        let cores = std::thread::available_parallelism().map_or(1, usize::from);
        let cores = count_f32(cores);
        wanted
            .iter()
            .map(|&pid| {
                system.process(pid).map(|p| Usage {
                    cpu_percent: (p.cpu_usage() / cores).clamp(0.0, 100.0),
                    memory_bytes: p.memory(),
                })
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_reads_this_process_and_not_one_that_does_not_exist() {
        let mut meter = Meter::default();
        let own = meter.sample(&[std::process::id(), u32::MAX - 1]);
        assert_eq!(own.len(), 2);
        let me = own[0].expect("this process");
        assert!(me.memory_bytes > 1_000_000, "{me:?}");
        assert!((0.0..=100.0).contains(&me.cpu_percent), "{me:?}");
        assert_eq!(own[1], None);
    }
}
