//! The third set of knacks and the separate slot for the uncanny one.
use super::fieldcraft::{FRIEND, deeds, give, guard, hall, kit, part, progress, start, unit};
use super::*;
use crate::battle::{Battle, BattleError, UnitKind};
use crate::civilians::{Affiliation, Awareness, Civilian, CivilianId, Movement};
use crate::equipment::Secondary;
use crate::fog::Facing;
use crate::grid::TileGrid;
use crate::soldiers::Knack::*;
use crate::soldiers::UNCANNY_CAP;

const PERSON: CivilianId = CivilianId(30);

fn knife() -> Loadout {
    kit(Secondary::Knife)
}

fn check(s: &SimState, c: Command) -> Result<(), BattleError> {
    s.battle().unwrap().check(s.grid(), c)
}

/// S1 with `count` towards `knack` and S2, on `grid` with these people.
fn field(
    (knack, count): (Knack, u8),
    grid: TileGrid,
    units: Vec<Unit>,
    people: Vec<Civilian>,
) -> SimState {
    let mut agent = Soldier::green(1);
    agent.knacks = progress(knack, count);
    let lineup = Lineup::checked([Some(agent), Some(Soldier::green(2))]).unwrap();
    let mut b = Battle::with_civilians(units, people);
    b.deploy(lineup.with_loadouts([knife(); FIELD_SIZE]));
    b.enable_extraction(&grid, None);
    SimState::mission(grid, 7, b, 0)
}

fn agent(id: UnitId, pos: GridPos, initiative: u8) -> Unit {
    Unit::with_facing(id, Side::Squad, pos, 10, initiative, Facing::East)
}

fn next_round(s: &mut SimState) {
    let round = s.battle().unwrap().round_number();
    while s.battle().unwrap().round_number() == round {
        give(s, Command::EndTurn);
    }
}

#[test]
fn the_uncanny_slot_is_separate_from_the_three_ordinary_ones() {
    assert_eq!(UNCANNY_CAP, 1);
    let uncanny: Vec<_> = Knack::ALL.into_iter().filter(|k| k.uncanny()).collect();
    assert_eq!(
        uncanny,
        [
            BorrowedEyes,
            WaterReader,
            ColdReader,
            HeatSense,
            Matador,
            Undertow,
            BadFeeling,
            DejaVu
        ]
    );
    let full = |extra: &[Knack]| {
        Knacks::checked(Knack::ALL.map(|k| {
            if [Quickdraw, Medic, Bouncer].contains(&k) || extra.contains(&k) {
                k.threshold()
            } else {
                0
            }
        }))
    };
    let mut three = full(&[]).unwrap();
    // A full set of ordinary knacks learns no more of them, and still has room for this.
    three.record(Judo);
    assert_eq!(three.count(Judo), 0);
    for _ in 0..5 {
        three.record(BorrowedEyes);
    }
    assert!(three.has(BorrowedEyes));
    assert_eq!((three.earned(), three.uncanny()), (3, 1));
    assert_eq!(full(&[BorrowedEyes]), Some(three));
    assert_eq!(full(&[Judo]), None);
    // It takes no ordinary slot either.
    let mut first = progress(BorrowedEyes, 3);
    first.record(Medic);
    assert_eq!(first.count(Medic), 1);
}

#[test]
fn veterans_resume_partial_uncanny_deeds_and_stop_at_two() {
    let mut counts = [0; Knack::ALL.len()];
    for k in [Quickdraw, Medic, Bouncer, BorrowedEyes] {
        counts[k as usize] = k.threshold();
    }
    counts[WaterReader as usize] = WaterReader.threshold() - 1;
    let mut rookie = Knacks::checked(counts).unwrap();
    assert!(!rookie.one_away(WaterReader));
    rookie.record(WaterReader);
    assert!(!rookie.has(WaterReader));
    let mut veteran = Knacks::checked_for_service(counts, true).unwrap();
    assert!(veteran.one_away(WaterReader));
    veteran.record(WaterReader);
    veteran.record(HeatSense);
    veteran.record(Judo);
    assert!(veteran.has(WaterReader));
    assert_eq!((veteran.count(HeatSense), veteran.count(Judo)), (0, 0));
    counts[WaterReader as usize] += 1;
    assert!(Knacks::checked(counts).is_none());
    assert_eq!(Knacks::checked_for_service(counts, true), Some(veteran));
    counts[HeatSense as usize] = HeatSense.threshold();
    assert!(Knacks::checked_for_service(counts, true).is_none());
}

#[test]
fn borrowed_eyes_show_the_enemy_while_a_window_watches() {
    let run = |count, window_x| {
        let window = Unit::new(ENEMY, Side::Enemy, at(window_x, 2), 8, 5);
        field(
            (BorrowedEyes, count),
            hall().build(),
            vec![
                agent(LEAD, at(2, 2), 9),
                agent(FRIEND, at(0, 5), 2),
                window.with_kind(UnitKind::Window),
                Unit::new(UnitId(14), Side::Enemy, at(11, 5), 8, 1),
            ],
            vec![],
        )
    };
    let seen = |s: &SimState| s.battle().unwrap().borrowed_eyes(s.grid());
    let s = run(3, 6);
    assert_eq!(seen(&s), [at(6, 2), at(11, 5)]);
    // Out of the Window's sight, or untrained, there is nothing.
    assert!(seen(&run(3, 11)).is_empty());
    let mut s = run(1, 6);
    assert!(seen(&s).is_empty());
    // Being watched counts once a mission.
    for _ in 0..3 {
        give(&mut s, Command::EndTurn);
    }
    assert_eq!(deeds(&s, BorrowedEyes), 2);
    let mut far = run(1, 11);
    give(&mut far, Command::EndTurn);
    assert_eq!(deeds(&far, BorrowedEyes), 1);
}

#[test]
fn after_you_rejoins_the_queue_where_the_agent_likes() {
    let squad = |count| {
        field(
            (AfterYou, count),
            hall().build(),
            vec![
                agent(LEAD, at(2, 2), 9),
                agent(FRIEND, at(0, 5), 5),
                Unit::new(ENEMY, Side::Enemy, at(9, 2), 8, 3),
            ],
            vec![],
        )
    };
    let after = |id| Command::DelayAfter {
        unit: LEAD,
        after: id,
    };
    assert_eq!(check(&squad(2), after(FRIEND)), Err(BattleError::Untrained));
    let mut s = squad(3);
    assert_eq!(check(&s, after(LEAD)), Err(BattleError::CannotDelay));
    give(&mut s, after(FRIEND));
    let queue = |s: &SimState| s.battle().unwrap().queue_ids().collect::<Vec<_>>();
    assert_eq!(queue(&s), [FRIEND, LEAD, ENEMY]);
    give(&mut s, Command::EndTurn);
    assert_eq!(s.battle().unwrap().active(), Some(LEAD));
    assert_eq!(check(&s, after(ENEMY)), Err(BattleError::CannotDelay));
}

#[test]
fn after_you_is_earned_by_finishing_a_task_after_a_delay() {
    for (delay, earned) in [(false, 0), (true, 1)] {
        let mut s = start(AfterYou, 0, knife(), guard(3, Facing::East));
        if delay {
            give(&mut s, Command::Delay { unit: LEAD });
            while s.battle().unwrap().active() != Some(LEAD) {
                give(&mut s, Command::EndTurn);
            }
        }
        give(
            &mut s,
            Command::Attack {
                unit: LEAD,
                target: ENEMY,
            },
        );
        assert!(s.battle().unwrap().unit(ENEMY).is_none());
        assert_eq!(deeds(&s, AfterYou), earned);
    }
}

#[test]
fn a_guardian_changes_places_with_anyone_on_their_feet() {
    let near = |count| {
        field(
            (Guardian, count),
            hall().build(),
            vec![
                agent(LEAD, at(2, 2), 5),
                agent(FRIEND, at(3, 3), 9),
                Unit::new(ENEMY, Side::Enemy, at(11, 2), 8, 3),
            ],
            vec![],
        )
    };
    let swap = Command::Swap {
        unit: LEAD,
        target: FRIEND,
    };
    for count in [2, 3] {
        let mut s = near(count);
        give(&mut s, Command::Kneel { unit: FRIEND });
        // S2 has acted by the time S1 does.
        give(&mut s, Command::EndTurn);
        if count == 2 {
            assert_eq!(check(&s, swap), Err(BattleError::Untrained));
            continue;
        }
        let before = s.battle().unwrap().ap_units(LEAD);
        give(&mut s, swap);
        assert_eq!(before - s.battle().unwrap().ap_units(LEAD), 4);
        assert_eq!(
            (unit(&s, LEAD).pos(), unit(&s, FRIEND).pos()),
            (at(3, 3), at(2, 2))
        );
        assert!(!unit(&s, FRIEND).kneeling());
        // And back again, since the turn goes on.
        give(&mut s, swap);
        assert_eq!(unit(&s, LEAD).pos(), at(2, 2));
        let enemy = Command::Swap {
            unit: LEAD,
            target: ENEMY,
        };
        assert_eq!(check(&s, enemy), Err(BattleError::NotSquad));
    }
}

#[test]
fn saving_a_colleague_in_plain_view_earns_guardian() {
    for (facing, earned) in [(Facing::West, 1), (Facing::East, 0)] {
        let mut s = field(
            (Guardian, 0),
            hall().build(),
            vec![
                agent(LEAD, at(2, 2), 5),
                Unit::new(FRIEND, Side::Squad, at(3, 2), 1, 2),
                Unit::new(ENEMY, Side::Enemy, at(4, 2), 8, 9),
                Unit::with_facing(UnitId(14), Side::Enemy, at(9, 2), 8, 8, facing),
            ],
            vec![],
        );
        give(
            &mut s,
            Command::Attack {
                unit: ENEMY,
                target: FRIEND,
            },
        );
        // The attacker turns its back, so only the other one can be watching.
        give(
            &mut s,
            Command::Turn {
                unit: ENEMY,
                facing: Facing::East,
            },
        );
        give(&mut s, Command::EndTurn);
        give(&mut s, Command::EndTurn);
        give(
            &mut s,
            Command::Stabilise {
                unit: LEAD,
                target: FRIEND,
            },
        );
        assert_eq!(deeds(&s, Guardian), earned);
        assert_eq!(deeds(&s, Medic), 1);
    }
}

#[test]
fn judo_sends_an_enemy_to_either_side_but_never_back() {
    let to = |x, y| Command::Judo {
        unit: LEAD,
        at: at(3, 2),
        to: at(x, y),
    };
    assert_eq!(
        Battle::throws(at(2, 2), at(3, 2)),
        [at(3, 1), at(3, 3), at(4, 1), at(4, 3)]
    );
    // From a corner, too: every way but back and straight on.
    assert_eq!(
        Battle::throws(at(2, 2), at(3, 3)),
        [at(2, 4), at(3, 4), at(4, 2), at(4, 3)]
    );
    let trained = start(Judo, 3, knife(), guard(8, Facing::East));
    for (x, y) in [(3, 1), (3, 3), (4, 1), (4, 3)] {
        let mut s = trained.clone();
        give(&mut s, to(x, y));
        assert_eq!(unit(&s, ENEMY).pos(), at(x, y));
        assert_eq!(unit(&s, ENEMY).hp(), 8);
    }
    for (x, y) in [(2, 1), (4, 2), (3, 2), (5, 2)] {
        assert_eq!(check(&trained, to(x, y)), Err(BattleError::OutOfRange));
    }
    let green = start(Judo, 2, knife(), guard(8, Facing::East));
    assert_eq!(check(&green, to(3, 1)), Err(BattleError::Untrained));
}

#[test]
fn judo_is_earned_by_shoving_someone_into_something() {
    // The wall in the hall stands south-west of the enemy's cell.
    for (enemy, at_, earned) in [(at(2, 1), at(2, 1), 0), (at(3, 2), at(3, 2), 1)] {
        let mut s = field(
            (Judo, 0),
            {
                let mut g = hall();
                g.place(at(4, 2), part(PartKind::Wall, 20));
                g.build()
            },
            vec![
                agent(LEAD, at(2, 2), 9),
                agent(FRIEND, at(0, 5), 2),
                Unit::new(ENEMY, Side::Enemy, enemy, 8, 5),
            ],
            vec![],
        );
        give(
            &mut s,
            Command::Shove {
                unit: LEAD,
                at: at_,
            },
        );
        assert_eq!(deeds(&s, Judo), earned);
        // Bouncer counts every shove.
        assert_eq!(deeds(&s, Bouncer), 1);
    }
}

/// A ground floor with a ledge along the east side, held by one wall under (4, 0).
fn ledge() -> TileGrid {
    let mut g = TileGridBuilder::new(6, 3, 2);
    for (x, y) in (0..6).flat_map(|x| (0..3).map(move |y| (x, y))) {
        g.place(at(x, y), part(PartKind::Floor, 5));
    }
    for y in 0..3 {
        for x in 3..5 {
            g.place(GridPos { x, y, z: 1 }, part(PartKind::Floor, 5));
        }
    }
    g.place(at(4, 0), part(PartKind::Wall, 4));
    g.exit(at(0, 0));
    g.build()
}

fn upstairs(x: u16, y: u16) -> GridPos {
    GridPos { x, y, z: 1 }
}

#[test]
fn a_scrambler_climbs_onto_the_floor_above_from_open_ground() {
    let squad = |count, x| {
        field(
            (Scrambler, count),
            ledge(),
            vec![
                agent(LEAD, at(x, 1), 9),
                agent(FRIEND, at(0, 2), 5),
                Unit::new(ENEMY, Side::Enemy, at(5, 2), 8, 3),
            ],
            vec![],
        )
    };
    let climb = |x, y| Command::Climb {
        unit: LEAD,
        to: upstairs(x, y),
    };
    assert_eq!(
        check(&squad(4, 2), climb(3, 1)),
        Err(BattleError::Untrained)
    );
    let mut s = squad(5, 2);
    // Not to the ledge's far side, nor into thin air.
    assert_eq!(check(&s, climb(4, 1)), Err(BattleError::NotAdjacent));
    assert_eq!(check(&s, climb(1, 1)), Err(BattleError::Blocked));
    // Nor up through the ceiling.
    let under = squad(5, 3);
    assert_eq!(check(&under, climb(4, 1)), Err(BattleError::Blocked));
    let before = s.battle().unwrap().ap_units(LEAD);
    give(&mut s, climb(3, 1));
    assert_eq!(unit(&s, LEAD).pos(), upstairs(3, 1));
    assert_eq!(before - s.battle().unwrap().ap_units(LEAD), 8);
}

#[test]
fn deliberate_drops_earn_scrambler() {
    let mut g = TileGridBuilder::new(3, 1, 2);
    for x in 0..3 {
        g.place(at(x, 0), part(PartKind::Floor, 5));
    }
    g.place(upstairs(0, 0), part(PartKind::Floor, 5));
    let units = vec![
        agent(LEAD, upstairs(0, 0), 9),
        agent(FRIEND, at(0, 0), 5),
        Unit::new(ENEMY, Side::Enemy, at(2, 0), 8, 1),
    ];
    let mut s = field((Scrambler, 1), g.build(), units, vec![]);
    give(
        &mut s,
        Command::Drop {
            unit: LEAD,
            to: upstairs(1, 0),
        },
    );
    assert_eq!(deeds(&s, Scrambler), 2);
}

#[test]
fn a_support_is_vital_only_when_nothing_else_holds_the_floor() {
    let one = ledge();
    assert_eq!(one.supports(), [(at(4, 0), true)]);
    let mut g = TileGridBuilder::new(3, 1, 2);
    for x in 0..3 {
        let kind = if x == 1 {
            PartKind::Floor
        } else {
            PartKind::Wall
        };
        g.place(at(x, 0), part(kind, 5));
        g.place(upstairs(x, 0), part(PartKind::Floor, 5));
    }
    let two = g.build();
    assert_eq!(two.supports(), [(at(0, 0), false), (at(2, 0), false)]);
    // The list agrees with what actually falls.
    for grid in [one, two] {
        for (p, vital) in grid.supports() {
            let mut broken = grid.clone();
            broken.damage_chain(p, 99);
            assert_eq!(broken.loose().is_empty(), !vital);
        }
    }
}

#[test]
fn watching_a_floor_come_down_earns_load_bearer_once() {
    let blow = Command::AttackPart {
        unit: LEAD,
        at: at(4, 0),
    };
    let run = |facing| {
        let mut s = field(
            (LoadBearer, 0),
            ledge(),
            vec![
                Unit::with_facing(LEAD, Side::Squad, at(5, 0), 10, 9, facing),
                Unit::with_facing(FRIEND, Side::Squad, at(0, 1), 10, 5, Facing::West),
                Unit::new(ENEMY, Side::Enemy, at(0, 2), 8, 3),
            ],
            vec![],
        );
        give(&mut s, blow);
        assert!(s.grid().get(upstairs(3, 1)).is_none());
        s
    };
    let s = run(Facing::East);
    // The blow turned S1 to face it. S2 looked the other way.
    assert_eq!(deeds(&s, LoadBearer), 1);
    assert_eq!(unit(&s, FRIEND).pending_knacks().count(LoadBearer), 0);
}

/// Someone beside S1, and an enemy behind them that nobody has seen yet.
fn quiet_street(knack: Knack, count: u8) -> SimState {
    field(
        (knack, count),
        hall().build(),
        vec![
            agent(LEAD, at(3, 4), 9),
            Unit::with_facing(FRIEND, Side::Squad, at(0, 5), 10, 5, Facing::South),
            Unit::new(ENEMY, Side::Enemy, at(0, 4), 8, 3),
        ],
        vec![Civilian::new(PERSON, at(3, 5), Affiliation::Public)],
    )
}

#[test]
fn someone_told_to_shelter_goes_behind_the_wall_and_keeps_calm() {
    let order = Command::Shelter {
        unit: LEAD,
        civilian: PERSON,
    };
    let green = quiet_street(Discretion, 2);
    assert_eq!(check(&green, order), Err(BattleError::Untrained));
    let person = |s: &SimState| *s.battle().unwrap().crowd().get(PERSON).unwrap();

    let mut s = quiet_street(Discretion, 3);
    // Nobody in view yet: they keep still.
    give(&mut s, order);
    assert_eq!(person(&s).movement(), Movement::Sheltering);
    assert_eq!(person(&s).fear(), None);
    let before = person(&s).pos();
    next_round(&mut s);
    assert_eq!(person(&s).pos(), before);

    // With the enemy in view, they get out of its sight.
    while s.battle().unwrap().active() != Some(LEAD) {
        give(&mut s, Command::EndTurn);
    }
    give(
        &mut s,
        Command::Turn {
            unit: LEAD,
            facing: Facing::West,
        },
    );
    give(&mut s, order);
    let enemy = unit(&s, ENEMY).pos();
    assert_eq!(person(&s).fear(), Some(enemy));
    for _ in 0..2 {
        next_round(&mut s);
    }
    assert!(!crate::fog::sees(s.grid(), enemy, person(&s).pos()));
    assert_eq!(person(&s).awareness(), Awareness::Unaware);
    // A blow beside them would send anyone else running.
    let hidden = person(&s).pos();
    while s.battle().unwrap().active() != Some(LEAD) {
        give(&mut s, Command::EndTurn);
    }
    let look = Command::Turn {
        unit: LEAD,
        facing: Facing::North,
    };
    give(&mut s, look);
    let noise = Command::TerrainShot {
        unit: LEAD,
        at: at(2, 3),
    };
    give(&mut s, noise);
    next_round(&mut s);
    assert_eq!(person(&s).movement(), Movement::Sheltering);
    assert_eq!(person(&s).pos(), hidden);
}

#[test]
fn a_shelter_order_calms_someone_who_is_running() {
    let mut s = quiet_street(Discretion, 3);
    let person = |s: &SimState| *s.battle().unwrap().crowd().get(PERSON).unwrap();
    let look = Command::Turn {
        unit: LEAD,
        facing: Facing::North,
    };
    give(&mut s, look);
    let shot = Command::TerrainShot {
        unit: LEAD,
        at: at(2, 3),
    };
    give(&mut s, shot);
    assert_eq!(person(&s).movement(), Movement::Fleeing);
    while s.battle().unwrap().ap_units(LEAD) < 4 {
        give(&mut s, Command::EndTurn);
    }
    let order = Command::Shelter {
        unit: LEAD,
        civilian: PERSON,
    };
    give(&mut s, order);
    assert_eq!(person(&s).movement(), Movement::Sheltering);
    assert!(!person(&s).is_spreading_panic());
    // They can still be sent out afterwards.
    let out = Command::Evacuate {
        unit: LEAD,
        civilian: PERSON,
    };
    while s.battle().unwrap().ap_units(LEAD) < 4 {
        give(&mut s, Command::EndTurn);
    }
    give(&mut s, out);
    assert_eq!(person(&s).movement(), Movement::Evacuating);
}

#[test]
fn a_news_crew_follows_the_agent_for_one_round() {
    let crew = CivilianId(crate::civilians::PRESS_FIRST_ID);
    let ask = Command::LeadPress {
        unit: LEAD,
        civilian: crew,
    };
    let run = |count| {
        field(
            (PressLiaison, count),
            hall().build(),
            vec![
                agent(LEAD, at(4, 1), 9),
                agent(FRIEND, at(0, 5), 5),
                Unit::new(ENEMY, Side::Enemy, at(1, 1), 8, 3),
            ],
            vec![Civilian::press(crew, at(5, 1))],
        )
    };
    assert_eq!(check(&run(2), ask), Err(BattleError::Untrained));
    let mut s = run(3);
    let at_now = |s: &SimState| s.battle().unwrap().crowd().get(crew).unwrap().pos();
    give(&mut s, ask);
    assert_eq!(s.battle().unwrap().crowd().led_by(), Some(LEAD));
    assert_eq!(check(&s, ask), Err(BattleError::Unavailable));
    // S1 walks round them to the east, and they come along.
    for to in [at(5, 2), at(6, 2)] {
        give(&mut s, Command::Move { unit: LEAD, to });
    }
    give(&mut s, Command::EndTurn);
    next_round(&mut s);
    assert!(at_now(&s).x.abs_diff(6) + at_now(&s).y.abs_diff(2) <= 2);
    assert_eq!(s.battle().unwrap().crowd().led_by(), None);
}

#[test]
fn quiet_and_well_reported_missions_count_only_when_won() {
    let crew = CivilianId(crate::civilians::PRESS_FIRST_ID);
    let run = |kind, press: bool, watching: bool| {
        let mut people = vec![];
        if press {
            people.push(Civilian::press(crew, at(9, 5)));
        }
        if watching {
            people.push(Civilian::new(PERSON, at(5, 2), Affiliation::Public));
        }
        let enemy = guard(3, Facing::East).with_kind(kind);
        let mut b = Battle::with_civilians(vec![agent(LEAD, at(2, 2), 9), enemy], people);
        b.deploy(Lineup::checked([Some(Soldier::green(1))]).unwrap());
        let mut s = SimState::mission(hall().build(), 7, b, 0);
        assert!(crate::soldiers::report(s.battle().unwrap()).is_empty());
        give(
            &mut s,
            Command::Attack {
                unit: LEAD,
                target: ENEMY,
            },
        );
        let after = crate::soldiers::report(s.battle().unwrap())[0]
            .after()
            .unwrap();
        (
            after.knacks.count(Discretion),
            after.knacks.count(PressLiaison),
        )
    };
    let horror = UnitKind::Window;
    assert_eq!(run(horror, false, false), (1, 0));
    assert_eq!(run(horror, false, true), (0, 0));
    // Nothing to keep quiet about.
    assert_eq!(run(UnitKind::Standard, false, false), (0, 0));
    // A news crew elsewhere on the map is no longer enough.
    assert_eq!(run(UnitKind::Standard, true, false), (0, 0));
}

#[test]
fn attempts_from_before_the_third_set_never_credit_it() {
    let run = |legacy: bool| {
        let grid = hall().build();
        let lineup = Lineup::checked([Some(Soldier::green(1)), Some(Soldier::green(2))]).unwrap();
        let mut b = Battle::new(vec![
            agent(LEAD, at(2, 2), 9),
            agent(FRIEND, at(0, 5), 2),
            guard(8, Facing::East).with_kind(UnitKind::Window),
        ]);
        b.deploy(if legacy {
            lineup.pre_streetcraft().unwrap()
        } else {
            lineup
        });
        let mut s = SimState::mission(grid, 7, b, 0);
        give(&mut s, Command::EndTurn);
        s
    };
    let (old, new) = (run(true), run(false));
    assert_eq!(
        (deeds(&old, BorrowedEyes), deeds(&new, BorrowedEyes)),
        (0, 1)
    );
    assert_ne!(state_hash(&old), state_hash(&new));
    let (mut c, _) = Campaign::prototype();
    assert!(launch(&mut c).lineup.unwrap().tracks_streetcraft());
    let lineup = c
        .play_without(crate::city::Rule::Streetcraft)
        .unwrap()
        .lineup
        .unwrap();
    assert!(!lineup.tracks_streetcraft());
    assert!(lineup.tracks_fieldcraft());
    let lineup = c
        .play_without(crate::city::Rule::Fieldcraft)
        .unwrap()
        .lineup
        .unwrap();
    assert!(!lineup.tracks_fieldcraft() && lineup.tracks_specialists());
}
