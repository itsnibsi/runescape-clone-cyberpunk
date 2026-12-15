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

/// What one kind of map-building step (`land`, `model`, `objects`, ...) cost during a stop.
#[derive(Debug, PartialEq, Eq)]
pub struct StepKind {
    pub kind: String,
    pub count: u64,
    pub total_us: u64,
    pub max_us: u64,
}

/// What the built squares cost the renderer, as `MapView.square_stats` counts it.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Squares {
    pub meshes: u64,
    pub lights: u64,
    pub casters: u64,
    pub nodes: u64,
    /// `MultiMesh` nodes, and the instances they draw in one call each.
    pub batches: u64,
    pub batched: u64,
}

/// One model's share of the built squares.
#[derive(Debug, PartialEq, Eq)]
pub struct ModelCost {
    pub model: String,
    pub placed: u64,
    pub meshes: u64,
    pub casters: u64,
}

/// The models with the most meshes first, at most `limit` of them: where a dense square's cost comes from.
pub fn top_models(stop: &Value, limit: usize) -> Vec<ModelCost> {
    let mut models: Vec<ModelCost> = stop["squares"]["models"]
        .as_object()
        .into_iter()
        .flatten()
        .map(|(model, v)| ModelCost {
            model: model.clone(),
            placed: v["placed"].as_u64().unwrap_or(0),
            meshes: v["meshes"].as_u64().unwrap_or(0),
            casters: v["casters"].as_u64().unwrap_or(0),
        })
        .collect();
    models.sort_by(|a, b| b.meshes.cmp(&a.meshes).then(a.model.cmp(&b.model)));
    models.truncate(limit);
    models
}

/// Steps grouped by kind, the one with the most total time first. Not a verdict: it says where a long frame came from.
pub fn step_kinds(stop: &Value) -> Vec<StepKind> {
    let mut kinds: Vec<StepKind> = Vec::new();
    for step in stop["steps"].as_array().into_iter().flatten() {
        let (Some(kind), Some(us)) = (step["kind"].as_str(), step["us"].as_u64()) else {
            continue;
        };
        match kinds.iter_mut().find(|k| k.kind == kind) {
            Some(k) => {
                k.count += 1;
                k.total_us += us;
                k.max_us = k.max_us.max(us);
            }
            None => kinds.push(StepKind {
                kind: kind.to_string(),
                count: 1,
                total_us: us,
                max_us: us,
            }),
        }
    }
    kinds.sort_by(|a, b| b.total_us.cmp(&a.total_us).then(a.kind.cmp(&b.kind)));
    kinds
}

#[derive(Debug, PartialEq, Eq)]
pub struct Stop {
    pub name: String,
    pub arrival: Phase,
    pub idle: Phase,
    pub walk: Phase,
    pub draw_calls_max: u64,
    /// The most draw calls in one idle frame: what standing still costs, apart from loading.
    pub idle_draw_calls: u64,
    pub nodes_max: u64,
    pub models: Vec<ModelCost>,
    pub steps: Vec<StepKind>,
    pub squares: Squares,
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
                idle_draw_calls: stop["idle_draw_calls"].as_u64().unwrap_or(0),
                nodes_max: stop["nodes_max"].as_u64().unwrap_or(0),
                models: top_models(stop, 8),
                steps: step_kinds(stop),
                squares: Squares {
                    meshes: stop["squares"]["meshes"].as_u64().unwrap_or(0),
                    lights: stop["squares"]["lights"].as_u64().unwrap_or(0),
                    casters: stop["squares"]["casters"].as_u64().unwrap_or(0),
                    nodes: stop["squares"]["nodes"].as_u64().unwrap_or(0),
                    batches: stop["squares"]["batches"].as_u64().unwrap_or(0),
                    batched: stop["squares"]["batched"].as_u64().unwrap_or(0),
                },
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
            "{:<10} draw calls up to {} (idle {}), nodes up to {}",
            stop.name, stop.draw_calls_max, stop.idle_draw_calls, stop.nodes_max
        ));
        for m in &stop.models {
            out.push(format!(
                "{:<10}   model {} x{}: {} meshes, {} casting",
                stop.name, m.model, m.placed, m.meshes, m.casters
            ));
        }
        let sq = &stop.squares;
        out.push(format!(
            "{:<10} built squares: {} meshes, {} lights, {} shadow casters, {} nodes, {} batches of {} instances",
            stop.name, sq.meshes, sq.lights, sq.casters, sq.nodes, sq.batches, sq.batched
        ));
        for k in &stop.steps {
            out.push(format!(
                "{:<10}   step {:<8} x{:<4} total {:>7} us   max {:>7} us",
                stop.name, k.kind, k.count, k.total_us, k.max_us
            ));
        }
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
        assert!(stops[0].steps.is_empty());
    }

    #[test]
    fn steps_group_by_kind_with_the_costliest_first() {
        let stop = json!({"steps": [{"kind": "land", "us": 5000}, {"kind": "model", "us": 90000},
            {"kind": "land", "us": 7000}, {"kind": "bad"}, {"kind": "water", "us": 100}]});
        let kinds = step_kinds(&stop);
        let names: Vec<&str> = kinds.iter().map(|k| k.kind.as_str()).collect();
        assert_eq!(names, ["model", "land", "water"]);
        assert_eq!(kinds[1].count, 2);
        assert_eq!(kinds[1].total_us, 12_000);
        assert_eq!(kinds[1].max_us, 7000);
    }

    #[test]
    fn the_heaviest_models_come_first_and_are_capped() {
        let stop = json!({"squares": {"models": {
            "res://a.glb": {"placed": 4, "meshes": 40, "casters": 40},
            "res://b.glb": {"placed": 100, "meshes": 300, "casters": 0},
            "res://c.glb": {"placed": 1, "meshes": 2, "casters": 2}}}});
        let top = top_models(&stop, 2);
        assert_eq!(top.len(), 2);
        assert_eq!(top[0].model, "res://b.glb");
        assert_eq!(top[0].placed, 100);
        assert_eq!(top[1].meshes, 40);
        assert!(top_models(&json!({}), 3).is_empty());
    }

    #[test]
    fn square_counts_are_read_and_default_to_zero() {
        let trace = json!({"stops": [{"name": "a", "arrival_us": [1], "idle_us": [1], "walk_us": [1],
            "squares": {"meshes": 40, "lights": 3, "casters": 22, "nodes": 300,
                "batches": 6, "batched": 900}}]});
        let stops = judge(&trace).unwrap();
        assert_eq!(stops[0].squares.lights, 3);
        assert_eq!(stops[0].squares.nodes, 300);
        assert_eq!(stops[0].squares.batched, 900);
        assert_eq!(Squares::default().meshes, 0);
    }
}
