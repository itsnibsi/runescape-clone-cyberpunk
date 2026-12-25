//! The boss for five (`docs/design/combat.md`, "The Superintendent"), on the shipped world: bots that play fairly, through
//! the door and with nothing but what a client can send.

use super::player::{ConnId, PlayerId};
use super::work_fixture::id_of;
use super::*;
use crate::harness::TestWorld;
use crate::setup::build_world;
use shared::protocol::ClientMessage;
use shared::stats::StatId;
use shared::xp::xp_for_level;
use std::path::PathBuf;

/// Outside the core door.
const DOOR: TileCoord = TileCoord::new(22, 150, -1);
/// What each brings to eat.
const MEALS: u8 = 6;
/// Ten minutes.
const MOST_TICKS: u64 = 6000;

#[derive(Clone, Copy, PartialEq)]
enum Plays {
    /// Parries what can be parried and steps out of the rest, half a second after it is shown.
    Well,
    /// Only stands and swings.
    Stands,
}

struct Bot {
    conn: ConnId,
    id: PlayerId,
    eaten: u8,
    /// Has stepped out of a slam, and comes back when it is over.
    out_until: u64,
}

#[derive(Debug)]
#[expect(dead_code, reason = "printed when a number is off")]
struct Outcome {
    won: bool,
    seconds: u64,
    down: usize,
    /// Of the boss's health, in percent.
    left: u32,
    meals: u8,
}

fn boss(w: &TestWorld) -> Option<(u32, &Npc)> {
    let kind = id_of("npc.superintendent");
    let mut all = w.world.npcs.iter().filter(|(_, n)| n.scene.npc == kind);
    all.next().map(|(&id, n)| (id, n))
}

/// A person of combat skills at `level`, in what Brakeman's Cross sells.
fn bot(w: &mut TestWorld, name: &str, level: u8) -> Bot {
    let conn = w.join_with(name, DOOR, |p| {
        let stats = [
            StatId::ATTACK,
            StatId::STRENGTH,
            StatId::DEFENCE,
            StatId::CONSTITUTION,
        ];
        let index = |s: StatId| u8::try_from(s.index()).unwrap();
        p.skills = stats.map(|s| (index(s), xp_for_level(level))).to_vec();
        let gear = ["item.pry_bar", "item.riveted_vest", "item.welding_mask"].map(id_of);
        let meal = id_of("item.cooked_canal_fish");
        let items = gear.into_iter().chain((0..MEALS).map(|_| meal));
        p.inventory = (0..)
            .zip(items)
            .map(|(slot, item)| SlotItem {
                slot,
                item,
                count: 1,
            })
            .collect();
    });
    w.step(1);
    let id = w.world.player_for(conn).unwrap();
    for slot in 0..3 {
        w.send(conn, ClientMessage::Equip { slot });
    }
    w.send(
        conn,
        ClientMessage::SetAutoAbilities {
            abilities: vec![id_of("ability.haymaker")],
        },
    );
    w.step(1);
    Bot {
        conn,
        id,
        eaten: 0,
        out_until: 0,
    }
}

fn play(w: &mut TestWorld, bot: &mut Bot, plays: Plays) {
    let Some((npc, foe)) = boss(w) else { return };
    let tick = w.world.tick;
    let mark = foe.creature.mark;
    let me = &w.world.players[&bot.id];
    if me.pos.copy() == 0 {
        return;
    }
    let (here, busy, health) = (me.pos, me.creature.target.is_some(), me.creature.health);
    let max = World::max_health_of(me);
    if health * 2 < max && bot.eaten < MEALS && tick.is_multiple_of(12) {
        let slot = 3 + bot.eaten;
        bot.eaten += 1;
        w.send(bot.conn, ClientMessage::Eat { slot });
        return;
    }
    if plays == Plays::Well
        && let Some(mark) = mark
    {
        let left = mark.until.saturating_sub(tick);
        let reach = i32::try_from(mark.reach).unwrap();
        let far = (here.x - mark.at.x).abs().max((here.y - mark.at.y).abs());
        if mark.reach == 0 {
            if far == 0 && left == 3 {
                w.send(bot.conn, ClientMessage::Parry);
            }
        } else if far <= reach && left <= 13 && bot.out_until < tick {
            // Whichever way is open and out from under it soonest.
            bot.out_until = mark.until + 1;
            let away = [(1, 0), (-1, 0), (0, -1), (0, 1), (1, -1), (-1, -1)];
            let open = |t: &TileCoord| {
                let map = w.world.map_for(bot.id.0);
                shared::pathfinding::find_path(map, here, *t).reached
            };
            let to = away
                .iter()
                .map(|(dx, dy)| {
                    let step = reach + 1;
                    TileCoord::new(
                        if *dx == 0 {
                            here.x
                        } else {
                            mark.at.x + dx * step
                        },
                        if *dy == 0 {
                            here.y
                        } else {
                            mark.at.y + dy * step
                        },
                        here.plane,
                    )
                })
                .filter(open)
                .min_by_key(|t| (t.x - here.x).abs().max((t.y - here.y).abs()));
            if let Some(to) = to {
                w.walk(bot.conn, to.x, to.y, true);
            }
            return;
        }
    }
    if !busy && tick >= bot.out_until && tick.is_multiple_of(3) {
        w.send(
            bot.conn,
            ClientMessage::InteractNpc {
                entity: npc,
                option: 0,
                run: true,
            },
        );
    }
}

fn fight(people: usize, level: u8, seed: u64, plays: Plays) -> Outcome {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../content");
    let mut world = build_world(&root, seed, false).unwrap();
    // Nobody else's business is needed, and it is most of a tick.
    world.npcs.clear();
    world.timers.clear();
    let mut w = TestWorld::from_world(world);
    let names = ["Ann", "Bob", "Cyd", "Dee", "Eve"];
    let mut bots: Vec<Bot> = names[..people]
        .iter()
        .map(|n| bot(&mut w, n, level))
        .collect();
    let lead = bots[0].conn;
    for (bot, name) in bots.iter().zip(names).skip(1) {
        let say = |text: String| ClientMessage::Say { text };
        w.step(3);
        w.send(lead, say(format!("/invite {name}")));
        w.step(3);
        w.send(bot.conn, say("/accept".into()));
        w.step(1);
    }
    for bot in &bots {
        w.send(
            bot.conn,
            ClientMessage::InteractObject {
                object: id_of("object.tower_core_door"),
                x: 18,
                y: 152,
                option: 0,
                run: true,
            },
        );
    }
    w.step(30);
    let planes: BTreeSet<i16> = bots
        .iter()
        .map(|b| w.world.players[&b.id].pos.plane)
        .collect();
    assert_eq!(planes.len(), 1, "all in one shaft");
    assert!(boss(&w).is_some(), "nobody got in");
    let inside = |w: &TestWorld, b: &Bot| w.world.players[&b.id].pos.copy() != 0;
    let from = w.world.tick;
    let mut left = 100;
    loop {
        for bot in &mut bots {
            play(&mut w, bot, plays);
        }
        w.step(1);
        let down = bots.iter().filter(|b| !inside(&w, b)).count();
        let passed = w.world.tick - from;
        let won = boss(&w).is_none() && down < people;
        if let Some((_, foe)) = boss(&w) {
            let whole = foe.scene.life.fight.as_ref().unwrap().health;
            left = foe.creature.health * 100 / whole;
        }
        if won || down == people || passed >= MOST_TICKS {
            if won {
                let owners: BTreeSet<_> = w.world.ground.values().filter_map(|g| g.owner).collect();
                assert!(owners.len() + down >= people, "something for everyone");
            }
            return Outcome {
                won,
                seconds: passed / 10,
                down,
                left: if won { 0 } else { left },
                meals: bots.iter().map(|b| b.eaten).sum(),
            };
        }
    }
}

/// A tuning test: if it fails after a change of numbers, look at what it prints and decide again.
#[test]
fn five_beat_it_and_one_cannot() {
    let run = |people, plays, seed| {
        let took = fight(people, 15, seed, plays);
        println!("{people} people, well {}: {took:?}", plays == Plays::Well);
        took
    };
    std::thread::scope(|s| {
        let five: Vec<_> = (1..=3)
            .map(|seed| s.spawn(move || run(5, Plays::Well, seed)))
            .collect();
        let one = s.spawn(move || run(1, Plays::Well, 1));
        let three = s.spawn(move || run(3, Plays::Stands, 1));
        for took in five {
            let took = took.join().unwrap();
            assert!(took.won, "{took:?}");
            assert!((60..=360).contains(&took.seconds), "{took:?}");
        }
        assert!(!one.join().unwrap().won);
        assert!(!three.join().unwrap().won);
    });
}
