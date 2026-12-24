//! Taking enemies alive (ADR 0027): the baton knocks out, Restrain holds, and whoever is
//! still down when the squad holds the field comes home as a captive.

// The helpers below fail the test loudly, like the tests that call them.
#![allow(clippy::unwrap_used)]

use proptest::prelude::*;
use sim::{
    battle::{
        BULWARK_HP, Battle, BattleError, Captive, Command, HeatOrgan, Outcome, STOKER_HP,
        SUBDUE_AP, SUBDUE_DAMAGE, Side, Unit, UnitKind, VATBORN_HP,
    },
    catalogue::Card,
    civilians::{Affiliation, Awareness, Civilian, CivilianId, Movement, Nature},
    events::{Event, apply_with_events_decided},
    fog::Facing,
    grid::{
        Embedded, EmbeddedSystem, FactionId, GridPos, MapPart, Material, PartKind, TileGrid,
        TileGridBuilder,
    },
    replay::{self, Command::Battle as Order, SimState, StepError, state_hash},
    results::{MissionContext, Stance, mission_report},
    silt::SILT_HP,
    soldiers::{Down, RESTRAIN_AP, WAKE_HP, WAKE_TURNS},
    turn::UnitId,
    windows::{WINDOW_HP, window_sees},
};

const AGENT: UnitId = UnitId(1);
const TARGET: UnitId = UnitId(2);
const OTHER: UnitId = UnitId(3);
const SUBDUE: Command = Command::Subdue {
    unit: AGENT,
    target: TARGET,
};
const RESTRAIN: Command = Command::Restrain {
    unit: AGENT,
    target: TARGET,
};
const KILL: Command = Command::Attack {
    unit: AGENT,
    target: TARGET,
};

const CONTEXT: MissionContext = MissionContext {
    district_owner: FactionId(1),
    stance: Stance::Requested,
};

fn at(x: u16, y: u16) -> GridPos {
    GridPos { x, y, z: 0 }
}

/// Open floor with a gas tank beside the target, to put a blast over a body.
fn floor() -> TileGrid {
    let mut b = TileGridBuilder::new(16, 3, 1);
    for y in 0..3 {
        for x in 0..16 {
            let tank = (x, y) == (2, 0);
            b.place(
                at(x, y),
                MapPart {
                    kind: if tank {
                        PartKind::Prop
                    } else {
                        PartKind::Floor
                    },
                    material: Material::Concrete,
                    owner: None,
                    value: 0,
                    hp: if tank { 1 } else { 50 },
                    embedded: tank.then_some(Embedded {
                        system: EmbeddedSystem::GasTank,
                        owner: None,
                        value: 0,
                    }),
                },
            );
        }
    }
    b.build()
}

/// The agent at (1, 1), the target beside it, and a second enemy far enough away to keep
/// the battle open without reaching anyone.
fn scene(target: Unit) -> SimState {
    let units = vec![
        Unit::with_facing(AGENT, Side::Squad, at(1, 1), 40, 9, Facing::East),
        target,
        Unit::with_facing(OTHER, Side::Enemy, at(15, 2), 10, 1, Facing::East),
    ];
    SimState::mission(floor(), 7, Battle::new(units), 0)
}

fn thug(hp: u16) -> Unit {
    Unit::with_facing(TARGET, Side::Enemy, at(2, 1), hp, 5, Facing::East)
}

fn give(s: &mut SimState, command: Command) -> Result<Vec<Event>, StepError> {
    apply_with_events_decided(s, &Order(command), true)
}

fn unit(s: &SimState, id: UnitId) -> &Unit {
    s.battle().unwrap().unit(id).unwrap()
}

/// End turns until it is the agent's again, returning everything that happened.
fn next_turn(s: &mut SimState) -> Vec<Event> {
    let mut events = give(s, Command::EndTurn).unwrap();
    while s.battle().unwrap().outcome().is_none() && s.battle().unwrap().active() != Some(AGENT) {
        events.extend(give(s, Command::EndTurn).unwrap());
    }
    events
}

fn captives(s: &SimState) -> Vec<Captive> {
    mission_report(s, CONTEXT).captives
}

#[test]
fn a_baton_knocks_an_enemy_out_where_a_knife_would_kill() {
    let mut s = scene(thug(SUBDUE_DAMAGE + 1));
    let ap = s.battle().unwrap().ap(AGENT);
    let events = give(&mut s, SUBDUE).unwrap();
    assert_eq!(
        events,
        [Event::Hit {
            attacker: AGENT,
            target: TARGET,
            damage: SUBDUE_DAMAGE
        }]
    );
    assert_eq!(unit(&s, TARGET).hp(), 1);
    assert_eq!(s.battle().unwrap().ap(AGENT), ap - SUBDUE_AP as u8);

    let mut killed = s.clone();
    give(&mut killed, KILL).unwrap();
    assert!(killed.battle().unwrap().unit(TARGET).is_none());

    let events = give(&mut s, SUBDUE).unwrap();
    assert!(events.contains(&Event::KnockedOut { unit: TARGET }));
    assert!(!events.iter().any(|e| matches!(e, Event::Killed { .. })));
    assert_eq!(unit(&s, TARGET).hp(), 0);
    assert_eq!(unit(&s, TARGET).down(), Some(Down::Unconscious(WAKE_TURNS)));
    assert_eq!(s.battle().unwrap().living(Side::Enemy), 1);
}

#[test]
fn a_missed_baton_spends_ap_and_changes_nothing_else() {
    let mut s = scene(thug(1));
    let events = apply_with_events_decided(&mut s, &Order(SUBDUE), false).unwrap();
    assert_eq!(
        events,
        [Event::Missed {
            attacker: AGENT,
            target: TARGET
        }]
    );
    assert_eq!(unit(&s, TARGET).hp(), 1);
    assert!(s.battle().unwrap().ap(AGENT) < 4);
}

#[test]
fn an_unrestrained_enemy_wakes_after_three_skipped_turns_at_one_hp() {
    let mut s = scene(thug(1));
    give(&mut s, SUBDUE).unwrap();
    for left in (1..WAKE_TURNS).rev() {
        next_turn(&mut s);
        assert_eq!(unit(&s, TARGET).down(), Some(Down::Unconscious(left)));
        assert_eq!(s.battle().unwrap().ap_units(TARGET), 0);
    }
    assert!(next_turn(&mut s).contains(&Event::Woke { unit: TARGET }));
    assert_eq!(unit(&s, TARGET).down(), None);
    assert_eq!(unit(&s, TARGET).hp(), WAKE_HP);
    // Awake, it acts on its next turn.
    give(&mut s, Command::EndTurn).unwrap();
    assert_eq!(s.battle().unwrap().active(), Some(TARGET));
}

#[test]
fn a_second_knockout_restarts_the_wake_count() {
    let mut s = scene(thug(1));
    give(&mut s, SUBDUE).unwrap();
    next_turn(&mut s);
    assert_eq!(
        give(&mut s, SUBDUE).unwrap(),
        [Event::KnockedOut { unit: TARGET }]
    );
    assert_eq!(unit(&s, TARGET).down(), Some(Down::Unconscious(WAKE_TURNS)));
}

#[test]
fn a_restrained_enemy_never_wakes() {
    let mut s = scene(thug(1));
    assert_eq!(
        give(&mut s, RESTRAIN),
        Err(StepError::Battle(BattleError::Unavailable)),
        "a standing enemy cannot be restrained"
    );
    give(&mut s, SUBDUE).unwrap();
    let ap = s.battle().unwrap().ap(AGENT);
    assert_eq!(
        give(&mut s, RESTRAIN).unwrap(),
        [Event::Restrained {
            unit: AGENT,
            target: TARGET
        }]
    );
    assert_eq!(s.battle().unwrap().ap(AGENT), ap - RESTRAIN_AP as u8);
    for _ in 0..2 * WAKE_TURNS {
        next_turn(&mut s);
        assert_eq!(unit(&s, TARGET).down(), Some(Down::Restrained));
    }
    for again in [SUBDUE, RESTRAIN] {
        assert_eq!(
            give(&mut s, again),
            Err(StepError::Battle(BattleError::Unavailable))
        );
    }
}

#[test]
fn restraining_needs_to_be_next_to_the_enemy() {
    let mut s = scene(thug(1));
    give(&mut s, SUBDUE).unwrap();
    give(
        &mut s,
        Command::Move {
            unit: AGENT,
            to: at(0, 1),
        },
    )
    .unwrap();
    assert_eq!(
        give(&mut s, RESTRAIN),
        Err(StepError::Battle(BattleError::OutOfRange))
    );
}

#[test]
fn any_lethal_damage_kills_an_enemy_that_is_down() {
    for restrained in [false, true] {
        let mut out = scene(thug(1));
        give(&mut out, SUBDUE).unwrap();
        if restrained {
            give(&mut out, RESTRAIN).unwrap();
        }
        next_turn(&mut out);

        let mut stabbed = out.clone();
        assert!(
            give(&mut stabbed, KILL)
                .unwrap()
                .contains(&Event::Killed { unit: TARGET })
        );

        let mut burnt = out.clone();
        give(&mut burnt, Command::Ignite { unit: TARGET }).unwrap();
        assert!(next_turn(&mut burnt).contains(&Event::Killed { unit: TARGET }));

        let mut blown = out.clone();
        let events = give(
            &mut blown,
            Command::AttackPart {
                unit: AGENT,
                at: at(2, 0),
            },
        )
        .unwrap();
        assert!(
            events.contains(&Event::Killed { unit: TARGET }),
            "{events:?}"
        );
    }
}

/// Clement, 2026-12-22: "you should be able to capture all of the enemies".
#[test]
fn every_kind_with_hit_points_can_be_taken_alive() {
    for (kind, hp) in [
        (UnitKind::Standard, 8),
        (UnitKind::Silt, SILT_HP),
        (UnitKind::Window, WINDOW_HP),
        (UnitKind::Stoker(HeatOrgan::Unknown), STOKER_HP),
        (UnitKind::Bulwark, BULWARK_HP),
        (UnitKind::Vatborn, VATBORN_HP),
    ] {
        // The agent stands behind it, clear of a Bulwark's plate.
        let mut s = scene(
            Unit::with_facing(TARGET, Side::Enemy, at(2, 1), hp, 5, Facing::East).with_kind(kind),
        );
        let mut blows = 0;
        while unit(&s, TARGET).down().is_none() {
            // Setup only: the target spends its turns idle, and may recover.
            if s.battle().unwrap().ap(AGENT) < SUBDUE_AP as u8 {
                next_turn(&mut s);
            }
            give(&mut s, SUBDUE).unwrap();
            blows += 1;
            assert!(blows < 40, "{kind:?} could not be knocked out");
        }
        if s.battle().unwrap().ap(AGENT) < RESTRAIN_AP as u8 {
            next_turn(&mut s);
        }
        give(&mut s, RESTRAIN).unwrap();
        assert_eq!(unit(&s, TARGET).down(), Some(Down::Restrained), "{kind:?}");
    }
}

#[test]
fn a_bulwark_plate_stops_the_baton_too() {
    let mut s = scene(
        Unit::with_facing(TARGET, Side::Enemy, at(2, 1), BULWARK_HP, 5, Facing::West)
            .with_kind(UnitKind::Bulwark),
    );
    give(&mut s, SUBDUE).unwrap();
    assert_eq!(unit(&s, TARGET).hp(), BULWARK_HP);
}

/// A stranded Silt still dries out while unconscious. Restraining it is what saves it.
#[test]
fn only_a_restrained_silt_stops_drying() {
    let silt = || sim::silt::silt(TARGET, at(2, 1), 5);
    let stunned = |restrained| {
        let mut s = scene(silt());
        for _ in 0..SILT_HP.div_ceil(SUBDUE_DAMAGE) {
            give(&mut s, SUBDUE).unwrap();
        }
        next_turn(&mut s);
        if restrained {
            give(&mut s, RESTRAIN).unwrap();
        }
        next_turn(&mut s);
        s
    };
    assert!(stunned(false).battle().unwrap().unit(TARGET).is_none());
    let mut held = stunned(true);
    next_turn(&mut held);
    assert_eq!(unit(&held, TARGET).down(), Some(Down::Restrained));
}

#[test]
fn an_unconscious_stoker_neither_heals_nor_vents() {
    let kind = UnitKind::Stoker(HeatOrgan::Unknown);
    let mut s = scene(thug(1).with_kind(kind));
    give(&mut s, SUBDUE).unwrap();
    for _ in 0..2 {
        let events = next_turn(&mut s);
        assert!(!events.iter().any(|e| matches!(e, Event::Vented { .. })));
        assert_eq!(unit(&s, TARGET).hp(), 0);
    }
}

#[test]
fn a_window_that_is_out_shares_no_sight() {
    let mut s = scene(
        Unit::with_facing(TARGET, Side::Enemy, at(2, 1), 1, 5, Facing::West)
            .with_kind(UnitKind::Window),
    );
    let sees = |s: &SimState| window_sees(s.grid(), s.battle().unwrap(), at(1, 1));
    assert!(sees(&s));
    give(&mut s, SUBDUE).unwrap();
    assert!(!sees(&s));
}

#[test]
fn everyone_down_when_the_field_is_held_comes_home_alive() {
    let units = vec![
        Unit::with_facing(AGENT, Side::Squad, at(1, 1), 40, 9, Facing::East),
        thug(1),
    ];
    let start = SimState::mission(floor(), 7, Battle::new(units), 0);
    let mut s = start.clone();
    assert!(captives(&s).is_empty());
    let log = [Order(SUBDUE)];
    // The flank makes the seeded roll certain, so the plain replay path lands it too.
    replay::apply(&mut s, &log[0]).unwrap();
    assert_eq!(s.battle().unwrap().outcome(), Some(Outcome::SquadWon));
    assert_eq!(
        captives(&s),
        [Captive {
            unit: TARGET,
            kind: UnitKind::Standard,
            large: false,
        }],
        "an unconscious enemy needs no restraint once nobody is left standing"
    );
    assert_eq!(state_hash(&s), state_hash(&replay::replay(start, &log)));
}

#[test]
fn a_squad_that_falls_brings_nobody_home() {
    let units = vec![
        Unit::with_facing(AGENT, Side::Squad, at(1, 1), 1, 9, Facing::East),
        thug(1),
        Unit::with_facing(OTHER, Side::Enemy, at(0, 1), 10, 1, Facing::East),
    ];
    let mut s = SimState::mission(floor(), 7, Battle::new(units), 0);
    give(&mut s, SUBDUE).unwrap();
    give(&mut s, RESTRAIN).unwrap();
    give(&mut s, Command::EndTurn).unwrap();
    give(
        &mut s,
        Command::Attack {
            unit: OTHER,
            target: AGENT,
        },
    )
    .unwrap();
    assert_eq!(s.battle().unwrap().outcome(), Some(Outcome::EnemyWon));
    assert!(captives(&s).is_empty());
}

/// Being out changes the replay hash, or two different futures would look the same.
#[test]
fn restraint_is_part_of_the_state_hash() {
    let mut s = scene(thug(1));
    give(&mut s, SUBDUE).unwrap();
    let mut held = s.clone();
    give(&mut held, RESTRAIN).unwrap();
    // The same AP and tick, without the restraint.
    give(
        &mut s,
        Command::Turn {
            unit: AGENT,
            facing: Facing::East,
        },
    )
    .unwrap();
    assert_ne!(state_hash(&s), state_hash(&held));
}

/// A capture teaches the Catalogue what a kill would, and House Amarant is only charged
/// for a body.
#[test]
fn a_captured_creature_is_a_defeat_and_costs_its_owner_nothing() {
    for kind in [
        UnitKind::Stoker(HeatOrgan::Unknown),
        UnitKind::Bulwark,
        UnitKind::Vatborn,
    ] {
        let units = vec![
            Unit::with_facing(AGENT, Side::Squad, at(1, 1), 40, 9, Facing::East),
            thug(1).with_kind(kind),
        ];
        let mut s = SimState::mission(floor(), 7, Battle::new(units), 0);
        give(&mut s, SUBDUE).unwrap();
        let report = mission_report(&s, CONTEXT);
        assert_eq!(report.captives.len(), 1, "{kind:?}");
        assert!(report.collateral.is_empty(), "{kind:?}");
        let card = Card::of_unit(kind).unwrap();
        let seen: Vec<_> = report.encounters.iter().collect();
        assert_eq!(seen, [(card, 1)], "{kind:?}");
    }
}

proptest! {
    /// Whatever order the blows, restraints and turns come in, a unit that is down has no
    /// hit points and no AP, and a restrained one is never seen standing again.
    #[test]
    fn a_unit_that_is_down_never_has_ap(hp in 1u16..10, picks in prop::collection::vec(0u8..4, 1..40)) {
        let mut s = scene(thug(hp));
        let mut held = false;
        for pick in picks {
            let command = match pick {
                0 | 1 => SUBDUE,
                2 => RESTRAIN,
                _ => Command::EndTurn,
            };
            let _ = replay::apply(&mut s, &Order(command));
            let b = s.battle().unwrap();
            let target = b.unit(TARGET).unwrap();
            held |= target.down() == Some(Down::Restrained);
            if target.down().is_some() {
                prop_assert_eq!(target.hp(), 0);
                prop_assert_eq!(b.ap_units(TARGET), 0);
            }
            prop_assert!(!held || target.down() == Some(Down::Restrained));
        }
    }
}

const PERSON: CivilianId = CivilianId(4);
const KNOCK: Command = Command::SubdueCivilian {
    unit: AGENT,
    civilian: PERSON,
};
const HOLD: Command = Command::RestrainCivilian {
    unit: AGENT,
    civilian: PERSON,
};

/// The agent next to one member of the public, with an enemy far away.
fn street(person: Civilian, others: Vec<Civilian>) -> SimState {
    let units = vec![
        Unit::with_facing(AGENT, Side::Squad, at(1, 1), 40, 9, Facing::East),
        Unit::with_facing(OTHER, Side::Enemy, at(15, 2), 10, 1, Facing::East),
    ];
    let people = std::iter::once(person).chain(others);
    SimState::mission(
        floor(),
        7,
        Battle::with_civilians(units, people.collect()),
        0,
    )
}

fn bystander() -> Civilian {
    Civilian::new(PERSON, at(2, 1), Affiliation::Public)
}

fn person(s: &SimState) -> Civilian {
    *s.battle().unwrap().crowd().get(PERSON).unwrap()
}

#[test]
fn knocking_out_a_civilian_is_deliberate_harm_charged_once() {
    let mut s = street(bystander(), vec![]);
    let ap = s.battle().unwrap().ap(AGENT);
    assert_eq!(
        give(&mut s, KNOCK).unwrap(),
        [Event::CivilianKnockedOut { at: at(2, 1) }]
    );
    assert_eq!(person(&s).down(), Some(Down::Unconscious(WAKE_TURNS)));
    assert_eq!(s.battle().unwrap().ap(AGENT), ap - SUBDUE_AP as u8);
    let deliberate = 2 * sim::scrutiny::INJURY;
    assert_eq!(s.event_scrutiny(), deliberate);

    // Again, and then the restraints: the same assault.
    give(&mut s, KNOCK).unwrap();
    next_turn(&mut s);
    assert_eq!(
        give(&mut s, HOLD).unwrap(),
        [Event::CivilianRestrained {
            unit: AGENT,
            at: at(2, 1)
        }]
    );
    assert_eq!(s.event_scrutiny(), deliberate);
    let report = mission_report(&s, CONTEXT);
    assert_eq!(report.civilians_hurt, 1);
    assert_eq!(report.injury_cost, 2 * sim::scrutiny::INJURY_COVER_UP);
}

#[test]
fn a_missed_baton_harms_no_civilian() {
    let mut s = street(bystander(), vec![]);
    let events = apply_with_events_decided(&mut s, &Order(KNOCK), false).unwrap();
    assert_eq!(
        events,
        [Event::CivilianMissed {
            unit: AGENT,
            at: at(2, 1)
        }]
    );
    assert!(!person(&s).is_hurt());
    assert_eq!(s.event_scrutiny(), 0);
}

#[test]
fn a_civilian_wakes_after_three_phases_unless_restrained() {
    let mut s = street(bystander(), vec![]);
    give(&mut s, KNOCK).unwrap();
    let mut held = s.clone();
    give(&mut held, HOLD).unwrap();
    for _ in 0..WAKE_TURNS {
        next_turn(&mut s);
        next_turn(&mut held);
    }
    // They wake frightened and run, so they may have left already.
    let crowd = s.battle().unwrap().crowd();
    let mut awake = crowd.present().iter().chain(crowd.evacuated());
    assert!(awake.any(|c| c.id() == PERSON && c.down().is_none()));
    assert_eq!(person(&held).down(), Some(Down::Restrained));
    for again in [KNOCK, HOLD] {
        assert_eq!(
            give(&mut held, again),
            Err(StepError::Battle(BattleError::Unavailable))
        );
    }
}

#[test]
fn someone_knocked_out_witnesses_nothing() {
    // The Silt starts one step out of sight and walks into it.
    let from = 2 + sim::fog::SIGHT_RADIUS + 1;
    let units = vec![
        Unit::with_facing(AGENT, Side::Squad, at(1, 1), 40, 9, Facing::East),
        sim::silt::silt(OTHER, at(from, 1), 1),
    ];
    let start = SimState::mission(
        floor(),
        7,
        Battle::with_civilians(units, vec![bystander()]),
        0,
    );
    let mut seen = Vec::new();
    for knock in [false, true] {
        let mut s = start.clone();
        if knock {
            give(&mut s, KNOCK).unwrap();
        }
        give(&mut s, Command::EndTurn).unwrap();
        give(
            &mut s,
            Command::Move {
                unit: OTHER,
                to: at(from - 1, 1),
            },
        )
        .unwrap();
        seen.push(person(&s).awareness());
    }
    assert_eq!(seen, [Awareness::Witness, Awareness::Unaware]);
}

#[test]
fn a_civilian_is_released_and_never_becomes_a_captive() {
    // A Window that has not turned is still a member of the public.
    for nature in [Nature::Human, Nature::Window] {
        let units = vec![
            Unit::with_facing(AGENT, Side::Squad, at(1, 1), 40, 9, Facing::East),
            thug(1),
        ];
        let civilian = Civilian::new(PERSON, at(1, 2), Affiliation::Public).with_nature(nature);
        let mut s = SimState::mission(floor(), 7, Battle::with_civilians(units, vec![civilian]), 0);
        give(&mut s, KNOCK).unwrap();
        give(&mut s, HOLD).unwrap();
        next_turn(&mut s);
        give(&mut s, SUBDUE).unwrap();
        assert_eq!(s.battle().unwrap().outcome(), Some(Outcome::SquadWon));
        assert_eq!(person(&s).down(), Some(Down::Restrained));
        let taken: Vec<_> = captives(&s).into_iter().map(|c| c.unit).collect();
        assert_eq!(taken, [TARGET]);
    }
}

#[test]
fn onlookers_flee_a_takedown() {
    let onlooker = Civilian::new(CivilianId(5), at(5, 1), Affiliation::Public);
    let mut s = street(bystander(), vec![onlooker]);
    give(&mut s, KNOCK).unwrap();
    let seen = *s.battle().unwrap().crowd().get(CivilianId(5)).unwrap();
    assert_eq!(seen.movement(), Movement::Fleeing);
    assert_eq!(seen.awareness(), Awareness::Unaware, "it is no horror");
}
