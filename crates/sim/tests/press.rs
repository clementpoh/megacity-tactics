//! The press clock (ADR 0012): past a scrutiny threshold a news crew arrives at the
//! map's exits, heads for the chaos, takes no orders, is stopped by steam like anyone
//! else, and its sightings count double in the cover-up.

use proptest::prelude::*;
use sim::battle::{Battle, BattleError, Command as BattleCommand, Side, Unit};
use sim::civilians::{
    Awareness, CIVILIAN_STEPS, Civilian, CivilianId, PRESS_CREW, PRESS_FIRST_ID, PRESS_STANDOFF,
    Role,
};
use sim::grid::{
    Embedded, EmbeddedSystem, GridPos, MapPart, Material, PartKind, Surface, TileGrid,
    TileGridBuilder,
};
use sim::prototype_map::{prototype_state, prototype_state_with_heat};
use sim::replay::{Command, SimState, StepError, apply, replay, state_hash};
use sim::results::{MissionContext, Stance, mission_report};
use sim::scrutiny::{
    BURST, Band, GRACE_ROUNDS, PRESS_ARRIVES, WITNESS_COVER_UP, press_rounds_left, press_travel,
};
use sim::turn::UnitId;

const SQUAD: UnitId = UnitId(1);
const ENEMY: UnitId = UnitId(2);
const PRESS: CivilianId = CivilianId(PRESS_FIRST_ID);

fn at(x: u16, y: u16) -> GridPos {
    GridPos { x, y, z: 0 }
}

fn floor() -> MapPart {
    MapPart {
        kind: PartKind::Floor,
        material: Material::Concrete,
        owner: None,
        value: 0,
        hp: 20,
        embedded: None,
    }
}

fn system_wall(system: EmbeddedSystem) -> MapPart {
    MapPart {
        kind: PartKind::Wall,
        material: Material::Concrete,
        owner: None,
        value: 0,
        hp: 10,
        embedded: Some(Embedded {
            system,
            owner: None,
            value: 0,
        }),
    }
}

/// A `w` x `d` concrete floor with `parts` over it and `exits`.
fn map(w: u16, d: u16, parts: &[(GridPos, MapPart)], exits: &[GridPos]) -> TileGrid {
    let mut g = TileGridBuilder::new(w, d, 1);
    for y in 0..d {
        for x in 0..w {
            g.place(at(x, y), floor());
        }
    }
    for (p, part) in parts {
        g.place(*p, part.clone());
    }
    for p in exits {
        g.exit(*p);
    }
    g.build()
}

fn units(squad: GridPos, enemy: GridPos) -> Vec<Unit> {
    vec![
        Unit::new(SQUAD, Side::Squad, squad, 10, 9),
        Unit::new(ENEMY, Side::Enemy, enemy, 10, 1),
    ]
}

fn press(state: &SimState) -> Vec<Civilian> {
    state
        .battle
        .as_ref()
        .map(|b| {
            b.crowd()
                .present()
                .iter()
                .chain(b.crowd().evacuated())
                .filter(|c| c.role() == Role::Press)
                .copied()
                .collect()
        })
        .unwrap_or_default()
}

fn burst(p: GridPos) -> Command {
    Command::Damage { at: p, amount: 99 }
}

fn end_turn() -> Command {
    Command::Battle(BattleCommand::EndTurn)
}

fn mission() -> MissionContext {
    MissionContext {
        district_owner: sim::grid::FactionId(1),
        stance: Stance::Uninvited,
    }
}

/// A 9 x 4 street with a water main at (4, 0) and a gas line at (5, 0), one exit at
/// (4, 3) three tiles south of the main, the squad in a corner and an enemy at (4, 0)
/// (it stands in the main's cell, which is rubble once the main bursts).
fn street(district_heat: u32) -> SimState {
    let g = map(
        9,
        4,
        &[
            (at(4, 0), system_wall(EmbeddedSystem::WaterMain)),
            (at(5, 0), system_wall(EmbeddedSystem::GasLine)),
        ],
        &[at(4, 3)],
    );
    SimState::mission(g, 1, Battle::new(units(at(0, 3), at(4, 0))), district_heat)
}

/// End one round: both units pass.
fn round() -> [Command; 2] {
    [end_turn(), end_turn()]
}

fn round_number(s: &SimState) -> u32 {
    s.battle.as_ref().map_or(0, Battle::round_number)
}

#[test]
fn no_press_below_the_threshold() {
    // Heat and one burst stay one short of PRESS_ARRIVES: no crew is even dispatched.
    let heat = PRESS_ARRIVES - BURST - 1;
    let s = replay(street(heat), &[burst(at(4, 0))]);
    assert_eq!(sim::scrutiny::total(&s), PRESS_ARRIVES - 1);
    assert_eq!(s.press_due, None);
    assert!(press(&s).is_empty());
    assert_eq!(press_rounds_left(&s), None);
}

#[test]
fn the_press_is_dispatched_at_the_threshold_and_arrives_after_its_travel() {
    // ADR 0012 review: dispatched when scrutiny reaches PRESS_ARRIVES, arriving
    // press_travel(heat) rounds later, and the HUD counts the rounds down. A quiet
    // mission on an open street reaches the threshold by running long: heat plus one
    // per round past the grace period.
    for heat in [0, 2, 4] {
        let g = map(10, 3, &[], &[at(0, 1)]);
        let mut s = SimState::mission(g, 1, Battle::new(units(at(9, 0), at(9, 2))), heat);
        while s.press_due.is_none() {
            assert!(press(&s).is_empty());
            s = replay(s, &round());
        }
        let dispatched = round_number(&s);
        assert_eq!(
            dispatched,
            GRACE_ROUNDS + PRESS_ARRIVES - heat,
            "heat {heat}"
        );
        let travel = press_travel(heat);
        assert_eq!(s.press_due, Some(dispatched + travel));
        for left in (1..=travel).rev() {
            assert!(press(&s).is_empty(), "heat {heat}: still {left} rounds out");
            assert_eq!(press_rounds_left(&s), Some(left));
            s = replay(s, &round());
        }
        assert_eq!(round_number(&s), dispatched + travel);
        assert_eq!(
            press(&s).len(),
            1,
            "heat {heat}: the crew arrives as its round begins"
        );
        assert_eq!(press(&s)[0].pos(), at(0, 1));
        assert_eq!(press_rounds_left(&s), None, "no countdown once it is here");
    }
}

#[test]
fn the_press_arrival_round_is_part_of_the_replay_state() {
    let g = map(10, 3, &[], &[at(0, 1)]);
    let cold = SimState::mission(g, 1, Battle::new(units(at(9, 0), at(9, 2))), 0);
    let mut dispatched = cold.clone();
    dispatched.press_due = Some(99);
    assert_ne!(state_hash(&cold), state_hash(&dispatched));
}

#[test]
fn a_crew_arrives_on_the_free_exits_nearest_the_chaos() {
    // Four exits; the enemy and squad are in the east, so the two east exits win.
    let g = map(12, 5, &[], &[at(0, 2), at(11, 0), at(11, 4), at(5, 0)]);
    let s = SimState::mission(g, 1, Battle::new(units(at(10, 2), at(9, 2))), PRESS_ARRIVES);
    let mut cells: Vec<GridPos> = press(&s).iter().map(Civilian::pos).collect();
    cells.sort();
    assert_eq!(usize::from(PRESS_CREW), 2);
    assert_eq!(cells, vec![at(11, 0), at(11, 4)]);
}

#[test]
fn a_hot_district_has_the_press_on_site_from_the_start() {
    assert!(press(&street(PRESS_ARRIVES - 1)).is_empty());
    let s = street(PRESS_ARRIVES);
    assert_eq!(press(&s).len(), 1);
    // The prototype mission too: none in a cold district, a full crew in a hot one.
    assert!(press(&prototype_state()).is_empty());
    assert_eq!(
        press(&prototype_state_with_heat(PRESS_ARRIVES)).len(),
        usize::from(PRESS_CREW)
    );
}

#[test]
fn steam_blocks_the_press_like_anyone_else() {
    // Control: heat 4 plus the main bursting (2) reaches the threshold with no steam, and
    // the crew arrives a round later (heat 4 saves two of its three rounds). The crew at
    // (4, 3) sees the enemy standing in the flooded rubble at (4, 0).
    let clear = replay(street(4), &[burst(at(4, 0))]);
    assert!(press(&clear).is_empty(), "dispatched, still on its way");
    let clear = replay(clear, &round());
    assert_eq!(press(&clear).len(), 1);
    assert_eq!(press(&clear)[0].awareness(), Awareness::Witness);
    // The same, with the gas line next to it bursting too: its fire boils the water at
    // (4, 0) into steam, and steam hides a unit standing in it (ADR 0010).
    let steamy = replay(street(4), &[burst(at(4, 0)), burst(at(5, 0))]);
    let steamy = replay(steamy, &round());
    assert!(steamy.grid.cloud(at(4, 0)).is_some());
    assert_eq!(press(&steamy).len(), 1);
    assert_eq!(press(&steamy)[0].awareness(), Awareness::Unaware);
}

#[test]
fn a_press_witness_counts_double_in_the_cover_up() {
    let clear = replay(street(4), &[burst(at(4, 0)), end_turn(), end_turn()]);
    let report = mission_report(&clear, mission());
    assert_eq!(report.press_witnesses, 1);
    assert_eq!(report.public_witnesses, 0);
    // Scrutiny 4 + 2 = 6, the high band: 2 witnesses x 10 x 2.
    assert_eq!(report.scrutiny, 6);
    assert_eq!(report.scrutiny_band, Band::High);
    assert_eq!(
        report.cover_up_cost,
        Band::High.multiply(2 * WITNESS_COVER_UP)
    );
    assert_eq!(report.cover_up_cost, 40);
}

#[test]
fn the_press_takes_no_orders() {
    // The squad stands next to the exit the crew arrives on.
    let g = map(6, 3, &[], &[at(0, 1)]);
    let mut s = SimState::mission(g, 1, Battle::new(units(at(1, 1), at(5, 2))), PRESS_ARRIVES);
    assert_eq!(press(&s)[0].pos(), at(0, 1));
    let order = Command::Battle(BattleCommand::Evacuate {
        unit: SQUAD,
        civilian: PRESS,
    });
    assert_eq!(
        apply(&mut s, &order),
        Err(StepError::Battle(BattleError::Press))
    );
}

#[test]
fn the_press_holds_its_ground_by_a_flood_instead_of_fleeing() {
    // The main floods (4, 2), next to the crew's exit at (4, 3). A bystander there would
    // flee and leave by the exit; the press stays within reach of the chaos.
    let mut s = replay(street(4), &[burst(at(4, 0))]);
    assert_eq!(s.grid.surface(at(4, 2)), Some(Surface::Water));
    for _ in 0..4 {
        s = replay(s, &[end_turn(), end_turn()]);
    }
    let crew = press(&s);
    assert_eq!(crew.len(), 1);
    let b = s.battle.as_ref().map(|b| b.crowd());
    assert!(
        b.is_some_and(|c| c.evacuated().is_empty()),
        "the press never leaves"
    );
    assert_eq!(crew[0].pos(), at(4, 3));
}

#[test]
fn the_press_walks_toward_the_chaos_and_stops_at_its_standoff() {
    // A long street: the crew arrives at the west end, the fight is at the east end.
    let g = map(14, 3, &[], &[at(0, 1)]);
    let mut s = SimState::mission(
        g,
        1,
        Battle::new(units(at(12, 1), at(13, 1))),
        PRESS_ARRIVES,
    );
    let mut last = press(&s)[0].pos();
    for _ in 0..8 {
        s = replay(s, &[end_turn(), end_turn()]);
        let now = press(&s)[0].pos();
        assert!(now.x >= last.x, "the crew never backs off");
        assert!(now.x - last.x <= u16::from(CIVILIAN_STEPS));
        last = now;
    }
    // It stops at the first cell within PRESS_STANDOFF of the nearest unit, (12, 1).
    assert_eq!(last, at(12 - PRESS_STANDOFF, 1));
}

#[test]
fn the_press_holds_a_slight_gap_from_the_fight_and_never_closes_it() {
    // The crew keeps back from the fight rather than standing on its edge (ADR 0012): it
    // holds PRESS_STANDOFF tiles from the nearest unit, and no closer, however long it runs.
    let g = map(20, 3, &[], &[at(0, 1)]);
    let mut s = SimState::mission(
        g,
        1,
        Battle::new(units(at(16, 1), at(17, 1))),
        PRESS_ARRIVES,
    );
    for _ in 0..12 {
        s = replay(s, &[end_turn(), end_turn()]);
        let now = press(&s)[0].pos();
        let gap = 16u16.abs_diff(now.x);
        assert!(
            gap >= PRESS_STANDOFF,
            "the crew closed to {gap}, inside its standoff"
        );
    }
    let last = press(&s)[0].pos();
    assert_eq!(16 - last.x, PRESS_STANDOFF, "it holds exactly its standoff");
    // The gap is a decision (ADR 0012): a slight one, wider than the old edge of 3.
    assert_eq!(
        PRESS_STANDOFF, 4,
        "the press holds a gap of 4 from the fight"
    );
}

#[test]
fn replaying_a_mission_with_the_press_is_exact() {
    let log = vec![
        burst(at(4, 0)),
        burst(at(5, 0)),
        end_turn(),
        end_turn(),
        end_turn(),
        end_turn(),
    ];
    let a = replay(street(4), &log);
    let b = replay(street(4), &log);
    assert!(!press(&a).is_empty(), "the crew is on the map by the end");
    assert_eq!(state_hash(&a), state_hash(&b));
    // The press and the district's heat are both part of the hashed state.
    assert_ne!(state_hash(&street(0)), state_hash(&street(PRESS_ARRIVES)));
}

fn command_strategy() -> impl Strategy<Value = Command> {
    let pos = (0u16..8, 0u16..6).prop_map(|(x, y)| at(x, y));
    let unit = (1u16..=2).prop_map(UnitId);
    prop_oneof![
        (unit.clone(), pos.clone())
            .prop_map(|(unit, to)| Command::Battle(BattleCommand::Move { unit, to })),
        (
            unit,
            (PRESS_FIRST_ID..PRESS_FIRST_ID + 2).prop_map(CivilianId)
        )
            .prop_map(|(unit, civilian)| Command::Battle(BattleCommand::Evacuate {
                unit,
                civilian
            })),
        pos.prop_map(|at| Command::Damage { at, amount: 99 }),
        Just(end_turn()),
        Just(end_turn()),
    ]
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(128))]

    /// Over any command sequence: the press arrives at most once with at most a full
    /// crew, never leaves, never shares a tile, and arrives
    /// only once scrutiny has reached the threshold.
    #[test]
    fn press_invariants_hold(log in prop::collection::vec(command_strategy(), 0..60)) {
        let g = map(
            8,
            6,
            &[
                (at(3, 2), system_wall(EmbeddedSystem::WaterMain)),
                (at(4, 2), system_wall(EmbeddedSystem::GasLine)),
                (at(5, 2), system_wall(EmbeddedSystem::PowerConduit)),
            ],
            &[at(0, 0), at(7, 5), at(0, 5)],
        );
        let mut s = SimState::mission(g, 3, Battle::new(units(at(1, 1), at(6, 4))), 0);
        let mut had = 0usize;
        for c in log {
            let _ = apply(&mut s, &c);
            let crew = press(&s);
            prop_assert!(crew.len() >= had, "the press left");
            prop_assert!(crew.len() <= usize::from(PRESS_CREW));
            if had == 0 && !crew.is_empty() {
                prop_assert!(sim::scrutiny::total(&s) >= PRESS_ARRIVES);
            }
            had = crew.len();
            let b = s.battle.as_ref().map(|b| b.crowd().evacuated().iter()
                .all(|c| c.role() == Role::Bystander));
            prop_assert_eq!(b, Some(true));
            let mut tiles: Vec<GridPos> = Vec::new();
            if let Some(b) = &s.battle {
                tiles.extend(b.crowd().present().iter().map(|c| c.pos()));
                tiles.extend(b.unit_ids().iter().filter_map(|id| b.unit(*id)).map(|u| u.pos()));
            }
            let all = tiles.len();
            tiles.sort();
            tiles.dedup();
            prop_assert_eq!(tiles.len(), all, "two occupants on one tile");
        }
    }
}
