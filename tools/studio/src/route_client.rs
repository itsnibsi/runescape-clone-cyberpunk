//! Judges the client half of the route benchmark: the frame times `studio godot route` records
//! (`client/scripts/route_profile.gd`) against the 16.67 ms frame budget. The server half is `bench_route`.

use serde_json::Value;

/// A frame at 60 FPS, in microseconds. The 99th percentile of every phase must stay within it.
pub const FRAME_BUDGET_US: u64 = 16_670;
/// No single frame may take longer than this, whatever the average says.
pub const WORST_FRAME_US: u64 = 50_000;

/// One phase of one stop: standing, walking or arriving.
#[derive(Debug, PartialEq, Eq)]
pub struct Phase {
    pub frames: usize,
    pub avg_us: u64,
    pub p99_us: u64,
    pub max_us: u64,
}

impl Phase {
    pub fn of(frames: &[u64]) -> Phase {
        let mut sorted = frames.to_vec();
        sorted.sort_unstable();
        let total: u64 = sorted.iter().sum();
        let count = sorted.len().max(1);
        let at = (sorted.len() * 99 / 100).min(sorted.len().saturating_sub(1));
        Phase {
            frames: sorted.len(),
            avg_us: total / count as u64,
            p99_us: sorted.get(at).copied().unwrap_or(0),
            max_us: sorted.last().copied().unwrap_or(0),
        }
    }

    pub fn within_budget(&self) -> bool {
        self.p99_us <= FRAME_BUDGET_US && self.max_us <= WORST_FRAME_US
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct Stop {
    pub name: String,
    pub arrival: Phase,
    pub idle: Phase,
    pub walk: Phase,
    pub draw_calls_max: u64,
    pub nodes_max: u64,
}

impl Stop {
    pub fn within_budget(&self) -> bool {
        self.arrival.within_budget() && self.idle.within_budget() && self.walk.within_budget()
    }
}

fn frames(stop: &Value, key: &str) -> Vec<u64> {
    stop[key]
        .as_array()
        .map(|list| list.iter().filter_map(Value::as_u64).collect())
        .unwrap_or_default()
}

/// The stops of a trace file, or why it cannot be read. A stop with no frames at all is an error: nothing was measured.
pub fn judge(trace: &Value) -> Result<Vec<Stop>, String> {
    let stops = trace["stops"].as_array().ok_or("no `stops` in the trace")?;
    stops
        .iter()
        .map(|stop| {
            let name = stop["name"].as_str().unwrap_or("?").to_string();
            let stop_phase = |key: &str| {
                let list = frames(stop, key);
                if list.is_empty() {
                    Err(format!("{name}: no {key} frames"))
                } else {
                    Ok(Phase::of(&list))
                }
            };
            Ok(Stop {
                arrival: stop_phase("arrival_us")?,
                idle: stop_phase("idle_us")?,
                walk: stop_phase("walk_us")?,
                draw_calls_max: stop["draw_calls_max"].as_u64().unwrap_or(0),
                nodes_max: stop["nodes_max"].as_u64().unwrap_or(0),
                name,
            })
        })
        .collect()
}

/// Printable lines, one per stop and phase, ending in the verdict.
pub fn lines(stops: &[Stop]) -> Vec<String> {
    let mut out = Vec::new();
    for stop in stops {
        for (label, phase) in [
            ("arrive", &stop.arrival),
            ("idle", &stop.idle),
            ("walk", &stop.walk),
        ] {
            out.push(format!(
                "{:<10} {:<6} avg {:>6} us   p99 {:>6} us   max {:>6} us   {}",
                stop.name,
                label,
                phase.avg_us,
                phase.p99_us,
                phase.max_us,
                if phase.within_budget() {
                    "ok"
                } else {
                    "OVER BUDGET"
                }
            ));
        }
        out.push(format!(
            "{:<10} draw calls up to {}, nodes up to {}",
            stop.name, stop.draw_calls_max, stop.nodes_max
        ));
    }
    let over = stops.iter().filter(|s| !s.within_budget()).count();
    out.push(if over == 0 {
        format!("client frame budget ok (p99 <= {FRAME_BUDGET_US} us, max <= {WORST_FRAME_US} us)")
    } else {
        format!("client frame budget: {over} stop(s) OVER")
    });
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn percentile_and_worst_come_from_sorted_frames() {
        let mut list: Vec<u64> = vec![10_000; 99];
        list.push(40_000);
        let phase = Phase::of(&list);
        assert_eq!(phase.frames, 100);
        assert_eq!(phase.max_us, 40_000);
        assert_eq!(phase.p99_us, 40_000);
        assert!(!phase.within_budget());
        assert!(Phase::of(&[10_000; 300]).within_budget());
    }

    #[test]
    fn one_frame_over_the_worst_limit_fails_even_when_p99_is_fine() {
        let mut list: Vec<u64> = vec![8_000; 1000];
        list.push(60_000);
        let phase = Phase::of(&list);
        assert!(phase.p99_us <= FRAME_BUDGET_US);
        assert!(!phase.within_budget());
    }

    #[test]
    fn an_empty_phase_is_an_error_not_a_pass() {
        let trace =
            json!({"stops": [{"name": "a", "arrival_us": [1], "idle_us": [], "walk_us": [1]}]});
        assert!(judge(&trace).unwrap_err().contains("idle_us"));
        assert!(judge(&json!({})).is_err());
    }

    #[test]
    fn a_good_trace_reads_and_prints_ok() {
        let trace = json!({"stops": [{"name": "junction", "arrival_us": [9000, 12000], "idle_us": [8000],
            "walk_us": [9000], "draw_calls_max": 700, "nodes_max": 5000}]});
        let stops = judge(&trace).unwrap();
        assert!(stops[0].within_budget());
        assert_eq!(stops[0].draw_calls_max, 700);
        assert!(lines(&stops).last().unwrap().contains("budget ok"));
    }
}
