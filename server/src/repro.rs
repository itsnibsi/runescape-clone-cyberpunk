//! Repro bundles: what a dev server was given each tick, saved so the same world can be run again and checked against
//! where it ended up (`::trace capture`, `replay`). Only the inputs are kept, since the world is deterministic.

use crate::world::{World, WorldInput};
use serde::{Deserialize, Serialize};

/// Bumped when a bundle written before could no longer be replayed.
pub const FORMAT: u32 = 1;
/// Most inputs one recording keeps. Past it the recording stops, and the bundle says it is incomplete.
pub const MOST_INPUTS: usize = 200_000;

/// One input and the tick it was handed to (`World::tick_count` before that tick ran).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Recorded {
    pub tick: u64,
    pub input: WorldInput,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Bundle {
    pub format: u32,
    pub seed: u64,
    pub dev: bool,
    /// False when the recording ran out of room or scripts were reloaded, so a replay cannot be expected to match.
    pub complete: bool,
    /// Ticks the world had run when it was captured.
    pub ticks: u64,
    /// `World::digest` at that point.
    pub digest: u64,
    pub inputs: Vec<Recorded>,
}

/// Keeps what the tick runner hands the world, from the first tick.
#[derive(Debug)]
pub struct Recorder {
    seed: u64,
    dev: bool,
    complete: bool,
    inputs: Vec<Recorded>,
}

impl Recorder {
    pub fn new(seed: u64, dev: bool) -> Self {
        Recorder {
            seed,
            dev,
            complete: true,
            inputs: Vec::new(),
        }
    }

    /// The inputs about to be given to tick number `tick`.
    pub fn record(&mut self, tick: u64, inputs: &[WorldInput]) {
        for input in inputs {
            if self.inputs.len() >= MOST_INPUTS {
                self.complete = false;
                return;
            }
            self.inputs.push(Recorded {
                tick,
                input: input.clone(),
            });
        }
    }

    /// The world's behaviour changed from outside its inputs, so what follows cannot be replayed from them.
    pub fn lose_track(&mut self) {
        self.complete = false;
    }

    /// The bundle as of now: `world` is between ticks.
    pub fn bundle(&self, world: &World) -> Bundle {
        Bundle {
            format: FORMAT,
            seed: self.seed,
            dev: self.dev,
            complete: self.complete,
            ticks: world.tick_count(),
            digest: world.digest(),
            inputs: self.inputs.clone(),
        }
    }
}

/// Run `world`, freshly built with `bundle.seed`, through the bundle's ticks. `Ok` holds the digest, which matched.
pub fn replay(bundle: &Bundle, mut world: World) -> Result<u64, String> {
    if bundle.format != FORMAT {
        return Err(format!(
            "bundle format {} is not the {FORMAT} this build reads",
            bundle.format
        ));
    }
    let mut next = 0;
    while world.tick_count() < bundle.ticks {
        let tick = world.tick_count();
        let mut inputs = Vec::new();
        while next < bundle.inputs.len() && bundle.inputs[next].tick == tick {
            inputs.push(bundle.inputs[next].input.clone());
            next += 1;
        }
        world.tick(inputs);
    }
    let digest = world.digest();
    if digest == bundle.digest {
        Ok(digest)
    } else {
        Err(format!(
            "replay ended differently after {} ticks: digest {digest:016x}, recorded {:016x}{}",
            bundle.ticks,
            bundle.digest,
            if bundle.complete {
                ""
            } else {
                " (the recording was incomplete)"
            }
        ))
    }
}

/// A file name made of letters, digits, `-` and `_`.
pub fn safe_name(text: &str) -> String {
    let name: String = text
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_'))
        .take(40)
        .collect();
    if name.is_empty() {
        "capture".to_string()
    } else {
        name
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::harness::TestWorld;
    use crate::world::WorldConfig;
    use crate::world::demo::open_map;
    use shared::protocol::ClientMessage;

    fn fresh() -> TestWorld {
        TestWorld::with_map(WorldConfig::default(), open_map())
    }

    /// Plays a short session on a world and records exactly what the runner would.
    fn session() -> (Bundle, WorldConfig) {
        let mut played = fresh();
        played.recorder = Some(Recorder::new(1, false));
        let conn = played.join();
        played.step(1);
        played.send(
            conn,
            ClientMessage::Say {
                text: "hello".into(),
            },
        );
        played.step(5);
        let recorder = played.recorder.take().expect("it was set");
        (recorder.bundle(&played.world), WorldConfig::default())
    }

    #[test]
    fn a_recorded_session_replays_to_the_same_world() {
        let (bundle, cfg) = session();
        assert!(bundle.complete && !bundle.inputs.is_empty());
        let json = serde_json::to_string(&bundle).expect("it writes");
        let bundle: Bundle = serde_json::from_str(&json).expect("it reads back");
        let world = TestWorld::with_map(cfg, open_map()).world;
        assert_eq!(replay(&bundle, world), Ok(bundle.digest));
    }

    #[test]
    fn a_changed_input_is_caught() {
        let (mut bundle, cfg) = session();
        bundle
            .inputs
            .retain(|r| !matches!(r.input, WorldInput::Intent(..)));
        let world = TestWorld::with_map(cfg, open_map()).world;
        assert!(replay(&bundle, world).is_err());
    }

    /// The real content with its scripts: a walk, a fight and some chat, played once and then replayed from the file.
    #[test]
    fn a_session_on_the_real_content_replays_through_a_file() {
        let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../content");
        let mut played =
            TestWorld::from_world(crate::setup::build_world(&root, 7, true).expect("builds"));
        played.recorder = Some(Recorder::new(7, true));
        let conn = played.join();
        played.step(2);
        for text in [
            "::tele dog",
            "::spawn feral_dog 2",
            "::item scrip 5",
            "hello",
        ] {
            played.send(conn, ClientMessage::Say { text: text.into() });
            played.step(4);
        }
        played.beats(10);
        let recorder = played.recorder.take().expect("it was set");
        let bundle = recorder.bundle(&played.world);
        assert!(bundle.complete);
        let path = std::env::temp_dir().join("repro_replay_test.json");
        std::fs::write(&path, serde_json::to_vec(&bundle).expect("writes")).expect("saves");
        let read: Bundle =
            serde_json::from_slice(&std::fs::read(&path).expect("reads")).expect("parses");
        let _ = std::fs::remove_file(&path);
        let fresh = crate::setup::build_world(&root, read.seed, read.dev).expect("builds");
        assert_eq!(replay(&read, fresh), Ok(bundle.digest));
    }

    #[test]
    fn names_are_safe_to_use_as_files() {
        assert_eq!(safe_name("../../etc/passwd"), "etcpasswd");
        assert_eq!(safe_name("!!"), "capture");
        assert_eq!(safe_name("fight_1-a"), "fight_1-a");
    }
}
