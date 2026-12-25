#![expect(
    clippy::cast_possible_truncation,
    reason = "test fixtures cast small literals, slot indices and tick constants"
)]
use super::combat_tests::{DOG, HOME, attack, dog, health, scene, swings, t};
use super::demo::open_map;
use super::player::{ConnId, PlayerId};
use super::scene::{Fight, ItemInfo, Recipe, SceneObject};
use super::work_fixture::{id_of, shipped};
use super::*;
use crate::harness::{TestWorld, gear_slot};
use crate::script::CombatStat;
use shared::collision::CollisionFlags;
use shared::combat::AbilityKind;
use shared::content::{AbilityDef, GearDef};
use shared::inventory::ItemStack;
use shared::protocol::{ClientMessage, ServerMessage};
use shared::reach::Footprint;
use shared::stats::{StatId, StatTable};

const GUN: u32 = 200;
// `item.nails` and `item.scrap_steel`, so that the making script knows them.
const NAILS: u32 = 33;
const SCRAP: u32 = 2;
const BENCH: u32 = 40;
const MAKE_NAILS: u32 = 50;
const HAYMAKER: u32 = 1;
const DOUBLE_TAP: u32 = 2;

/// A dog that outlasts the test.
fn tough() -> Fight {
    Fight {
        health: 100_000,
        ..dog()
    }
}

fn ability(skill: StatId, hits: &[u32]) -> AbilityDef {
    AbilityDef {
        name: format!("{skill:?}"),
        description: "x".into(),
        kind: AbilityKind::Basic,
        stat: Some(StatTable::shipped().key(skill).unwrap().into()),
        level: 1,
        cooldown: 0,
        hits: hits.to_vec(),
        accuracy: 1_000_000,
        bleed: None,
        stun: 0,
        guard: None,
        heal: 0,
        charge: 0,
        sure: 0,
        around: false,
    }
}

fn world_on(fight: Fight, map: CollisionMap) -> TestWorld {
    let item = |name: &str| ItemInfo {
        name: name.into(),
        stackable: false,
        weight_g: 10,
        wear: None,
        value: 1,
        tradeable: true,
        gear: None,
        heal: 0,
        implant: None,
        charge: 0,
    };
    let gun = ItemInfo {
        wear: Some(gear_slot("main_hand")),
        gear: Some(GearDef {
            speed: 4,
            range: 7,
            ..GearDef::default()
        }),
        ..item("nail_gun")
    };
    let nails = ItemInfo {
        stackable: true,
        wear: Some(gear_slot("ammo")),
        ..item("nails")
    };
    let mut scene = scene(fight);
    scene
        .items
        .extend([(GUN, gun), (NAILS, nails), (SCRAP, item("scrap_steel"))]);
    scene.abilities = [
        (HAYMAKER, ability(StatId::STRENGTH, &[100])),
        (DOUBLE_TAP, ability(StatId::RANGED, &[65, 65])),
    ]
    .into();
    scene.objects = [(
        (BENCH, 31, 32, 0),
        SceneObject {
            when: None,
            also: Vec::new(),
            footprint: Footprint {
                x: 31,
                y: 32,
                width: 1,
                length: 1,
                plane: 0,
            },
            rot: 0,
            standable: false,
            options: vec!["Fabricate".into()],
            work: None,
        },
    )]
    .into();
    scene.recipes = [(
        MAKE_NAILS,
        Recipe {
            key: "recipe.shiv".into(),
            option: "Fabricate".into(),
            station: BENCH,
            inputs: vec![(SCRAP, 1)],
        },
    )]
    .into();
    let cfg = WorldConfig {
        seed: 3,
        autosave_ticks: 0,
        clinics: vec![t(30, 30)],
        dev: true,
        ..WorldConfig::default()
    };
    let mut w = TestWorld::with_scene(cfg, map, scene);
    assert_eq!(
        (id_of("item.nails"), id_of("item.scrap_steel")),
        (NAILS, SCRAP)
    );
    // Stands in for the content's nails: one scrap, fifteen of them.
    let nails = "stat = \"stat.fabrication\"\nlevel = 1\nxp = 10\nstation = \"object.workbench\"\n\
                 inputs = { \"item.scrap_steel\" = 1 }\noutput = \"item.nails\"\ncount = 15";
    let scripts = shipped(&[("recipe.shiv", nails.into())]);
    w.world.set_scripts_quietly(scripts, None);
    w
}

fn world(fight: Fight) -> TestWorld {
    world_on(fight, open_map())
}

/// A player at the default spawn, three tiles west of the dog, wearing the gun and `nails` nails.
fn armed(w: &mut TestWorld, nails: u32) -> (ConnId, PlayerId) {
    let c = w.join_wearing(&[(gear_slot("main_hand") as u8, GUN)]);
    w.step(1);
    let id = w.world.player_for(c).unwrap();
    if nails > 0 {
        let worn = &mut w.world.players.get_mut(&id).unwrap().worn;
        worn.put(
            gear_slot("ammo"),
            ItemStack {
                item: NAILS,
                count: nails,
            },
        );
    }
    (c, id)
}

fn nails_worn(w: &TestWorld, id: PlayerId) -> u32 {
    let held = w.world.players[&id].worn.get(gear_slot("ammo"));
    held.map_or(0, |s| s.count)
}

/// Shots `by` made, from what `c` was told.
fn shots(out: &[Outbound], c: ConnId, by: u32) -> usize {
    let mine = out.iter().filter(|o| o.conn == c);
    mine.filter(|o| matches!(o.msg, ServerMessage::Shot { attacker, .. } if attacker == by))
        .count()
}

fn said(out: &[Outbound], c: ConnId) -> Vec<String> {
    out.iter()
        .filter(|o| o.conn == c)
        .filter_map(|o| match &o.msg {
            ServerMessage::GameMessage { text, .. } => Some(text.clone()),
            _ => None,
        })
        .collect()
}

fn xp(w: &TestWorld, id: PlayerId, skill: StatId) -> u32 {
    w.world.players[&id].skills[skill.index()]
}

#[test]
fn a_gun_shoots_from_where_you_stand_and_each_shot_costs_a_nail() {
    let mut w = world(tough());
    let (c, id) = armed(&mut w, 100);
    attack(&mut w, c);
    let out = w.beats(12);
    assert_eq!(w.pos(c), t(32, 32));
    let fired = shots(&out, c, id.0);
    assert!(fired >= 2, "{fired}");
    let mine = swings(&out, c).iter().filter(|s| s.0 == id.0).count();
    assert_eq!(fired, mine);
    assert_eq!(nails_worn(&w, id), 100 - fired as u32);
}

#[test]
fn shooting_trains_ranged_and_constitution_only() {
    let mut w = world(tough());
    let (c, id) = armed(&mut w, 500);
    let before = xp(&w, id, StatId::CONSTITUTION);
    attack(&mut w, c);
    w.beats(60);
    assert!(xp(&w, id, StatId::RANGED) > 0);
    assert!(xp(&w, id, StatId::CONSTITUTION) > before);
    assert_eq!(xp(&w, id, StatId::ATTACK), 0);
    assert_eq!(xp(&w, id, StatId::STRENGTH), 0);
}

#[test]
fn out_of_range_you_walk_until_you_can_shoot() {
    let mut w = world(tough());
    let (c, id) = armed(&mut w, 100);
    w.tele(c, HOME.0 - 12, HOME.1);
    attack(&mut w, c);
    let out = w.beats(14);
    assert_eq!(w.pos(c), t(HOME.0 - 7, HOME.1));
    assert!(shots(&out, c, id.0) > 0);
}

#[test]
fn behind_something_tall_you_walk_to_a_clear_line() {
    let mut map = open_map();
    map.add(
        t(34, 32),
        CollisionFlags::BLOCKED | CollisionFlags::BLOCK_PROJECTILE,
    );
    let mut w = world_on(tough(), map);
    let (c, id) = armed(&mut w, 100);
    attack(&mut w, c);
    let first = w.step(1);
    assert_eq!(shots(&first, c, id.0), 0);
    let out = w.beats(8);
    assert!(shots(&out, c, id.0) > 0);
    assert_ne!(w.pos(c), t(32, 32));
}

#[test]
fn with_no_nails_there_is_no_fight_and_it_says_why() {
    let mut w = world(tough());
    let (c, id) = armed(&mut w, 0);
    attack(&mut w, c);
    let out = w.beats(12);
    assert_eq!(said(&out, c), ["You have no nails."]);
    assert!(swings(&out, c).is_empty());
    assert_eq!(health(&w, id), 100);
}

#[test]
fn the_last_nail_ends_the_fight_and_is_said_once_though_the_dog_keeps_biting() {
    let mut w = world(tough());
    let (c, id) = armed(&mut w, 2);
    attack(&mut w, c);
    let out = w.beats(60);
    assert_eq!(shots(&out, c, id.0), 2);
    assert_eq!(nails_worn(&w, id), 0);
    assert_eq!(said(&out, c), ["You have no nails."]);
    assert!(swings(&out, c).iter().any(|s| s.0 == DOG));
}

#[test]
fn the_dog_comes_at_you_and_you_go_on_shooting_up_close() {
    let mut w = world(tough());
    let (c, id) = armed(&mut w, 200);
    attack(&mut w, c);
    w.beats(10);
    let out = w.beats(20);
    assert!(swings(&out, c).iter().any(|s| s.0 == DOG));
    assert!(shots(&out, c, id.0) >= 3);
    assert_eq!(w.pos(c), t(32, 32));
}

#[test]
fn a_melee_ability_is_refused_with_a_gun_and_a_ranged_one_without() {
    let mut w = world(tough());
    let (c, _) = armed(&mut w, 100);
    attack(&mut w, c);
    w.step(1);
    w.send(c, ClientMessage::UseAbility { ability: HAYMAKER });
    let out = w.step(1);
    assert!(
        out.iter().any(|o| matches!(&o.msg, ServerMessage::AbilityRefused { why, .. } if why == "Not with a gun.")),
        "{out:?}"
    );

    let mut w = world(tough());
    let c = w.join();
    w.step(1);
    w.send(
        c,
        ClientMessage::UseAbility {
            ability: DOUBLE_TAP,
        },
    );
    let out = w.step(1);
    assert!(
        out.iter().any(
            |o| matches!(&o.msg, ServerMessage::AbilityRefused { why, .. } if why == "Needs a gun.")
        ),
        "{out:?}"
    );
}

#[test]
fn double_tap_fires_two_nails() {
    let mut w = world(tough());
    let (c, id) = armed(&mut w, 100);
    attack(&mut w, c);
    w.step(1);
    let before = nails_worn(&w, id);
    w.send(
        c,
        ClientMessage::UseAbility {
            ability: DOUBLE_TAP,
        },
    );
    let out = w.beats(3);
    assert_eq!(shots(&out, c, id.0), 2);
    assert_eq!(nails_worn(&w, id), before - 2);
}

#[test]
fn nails_put_on_join_the_pile_and_come_off_whole() {
    let mut w = world(tough());
    let c = w.join_carrying(t(32, 32), &[(0, NAILS, 20)]);
    w.step(1);
    let id = w.world.player_for(c).unwrap();
    w.send(c, ClientMessage::Equip { slot: 0 });
    w.step(1);
    assert_eq!(nails_worn(&w, id), 20);
    let more = ItemStack {
        item: NAILS,
        count: 5,
    };
    w.world.players.get_mut(&id).unwrap().inventory.put(3, more);
    w.send(c, ClientMessage::Equip { slot: 3 });
    w.step(1);
    assert_eq!(nails_worn(&w, id), 25);
    assert!(w.world.players[&id].inventory.items().is_empty());
    w.send(
        c,
        ClientMessage::Unequip {
            slot: gear_slot("ammo") as u8,
        },
    );
    w.step(1);
    assert_eq!(nails_worn(&w, id), 0);
    let held = w.world.players[&id].inventory.items();
    assert_eq!((held.len(), held[0].count), (1, 25));
}

#[test]
fn one_piece_of_scrap_makes_fifteen_nails() {
    let mut w = world(tough());
    let c = w.join_carrying(t(32, 32), &[(0, SCRAP, 1), (1, SCRAP, 1)]);
    w.step(1);
    let id = w.world.player_for(c).unwrap();
    w.send(
        c,
        ClientMessage::InteractObject {
            object: BENCH,
            x: 31,
            y: 32,
            option: 0,
            run: false,
        },
    );
    w.step(1);
    w.send(
        c,
        ClientMessage::Make {
            recipe: MAKE_NAILS,
            amount: u32::MAX,
        },
    );
    let out = w.beats(12);
    let held = w.world.players[&id].inventory.items();
    assert_eq!((held.len(), held[0].item, held[0].count), (1, NAILS, 30));
    assert!(
        said(&out, c).contains(&"You make nails.".to_string()),
        "{out:?}"
    );
}

/// The dog is 3 tiles from the spawn; ground up to `x` = 32 is safe.
fn world_with_a_safe_edge() -> TestWorld {
    let mut w = world(tough());
    w.world.cfg.zones = shared::zones::parse(
        "[[zone]]
kind = \"safe\"
min = [0, 0]
max = [32, 60]
",
    )
    .unwrap();
    w
}

#[test]
fn from_safe_ground_you_step_out_before_you_shoot() {
    let mut w = world_with_a_safe_edge();
    let (c, id) = armed(&mut w, 100);
    attack(&mut w, c);
    let out = w.beats(8);
    assert_eq!(said(&out, c), Vec::<String>::new());
    assert_eq!(w.pos(c), t(33, 32));
    assert!(shots(&out, c, id.0) > 0);
}

#[test]
fn a_creature_on_safe_ground_is_still_refused_with_the_reason() {
    let mut w = world_with_a_safe_edge();
    w.world.cfg.zones[0].max = [40, 60];
    let (c, id) = armed(&mut w, 100);
    attack(&mut w, c);
    let out = w.beats(8);
    assert_eq!(said(&out, c), ["You can't fight here."]);
    assert_eq!(shots(&out, c, id.0), 0);
}

#[test]
fn a_second_shot_at_what_the_first_killed_costs_no_nail() {
    let mut w = world(Fight {
        respawn: 1000,
        ..tough()
    });
    let (c, id) = armed(&mut w, 100);
    // Good enough a shot that neither half of the double does nothing.
    let skills = &mut w.world.players.get_mut(&id).unwrap().skills;
    skills[StatId::RANGED.index()] = 13_000_000;
    attack(&mut w, c);
    let first = w.step(1);
    assert_eq!(shots(&first, c, id.0), 1, "the swing that starts the fight");
    w.world.npcs.get_mut(&DOG).unwrap().creature.health = 1;
    w.send(
        c,
        ClientMessage::UseAbility {
            ability: DOUBLE_TAP,
        },
    );
    let out = w.beats(12);
    assert!(
        !w.world.npcs.contains_key(&DOG),
        "{:?} {:?}",
        swings(&out, c),
        said(&out, c)
    );
    assert_eq!(shots(&out, c, id.0), 1);
    assert_eq!(nails_worn(&w, id), 98);
}

#[test]
fn the_save_after_a_kill_holds_the_xp_of_the_killing_blow() {
    let mut w = world(Fight {
        health: 1,
        respawn: 1000,
        ..dog()
    });
    let (c, id) = armed(&mut w, 100);
    w.world.drain_saves();
    attack(&mut w, c);
    let mut saves = Vec::new();
    for _ in 0..600 {
        w.step(1);
        saves.extend(w.world.drain_saves());
    }
    assert!(!w.world.npcs.contains_key(&DOG));
    let skills = w.world.players[&id].skills.clone();
    assert!(xp(&w, id, StatId::CONSTITUTION) > StatTable::shipped().start_xp(StatId::CONSTITUTION));
    let saved = &saves.last().expect("a save").snapshot().skills;
    let saved: Vec<u32> = saved.iter().map(|s| s.1).collect();
    assert_eq!(saved, skills);
}

/// The same four numbers a gun is made of: Attack, Defence, beats between shots and reach.
#[test]
fn a_gun_has_styles_of_its_own() {
    let mut w = world(tough());
    let (c, id) = armed(&mut w, 100);
    let mut of = |style| {
        w.send(c, ClientMessage::SetCombatStyle { style });
        w.step(1);
        [
            CombatStat::Attack,
            CombatStat::Strength,
            CombatStat::Defence,
            CombatStat::Speed,
            CombatStat::Range,
        ]
        .map(|stat| w.world.combat_stat_of(id.0, stat))
    };
    assert_eq!(of(0), [4, 4, 1, 4, 7], "Accurate");
    assert_eq!(of(1), [1, 1, 1, 3, 7], "Rapid");
    assert_eq!(of(2), [1, 1, 4, 4, 9], "Long range");
    // Controlled is not a gun's.
    assert_eq!(of(3), of(0));
}

#[test]
fn long_range_trains_defence_as_well() {
    let mut w = world(tough());
    let (c, id) = armed(&mut w, 500);
    w.send(c, ClientMessage::SetCombatStyle { style: 2 });
    attack(&mut w, c);
    w.beats(60);
    let (ranged, defence) = (xp(&w, id, StatId::RANGED), xp(&w, id, StatId::DEFENCE));
    assert!(
        ranged > 0 && ranged.abs_diff(defence) <= 20,
        "{ranged} {defence}"
    );
}
