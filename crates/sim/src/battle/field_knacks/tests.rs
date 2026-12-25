use super::*;
use crate::civilians::Affiliation;
use crate::grid::{Material, TileGridBuilder};
use crate::prototype_map::part;
use crate::soldiers::{Down, Knacks, Lineup, Soldier};

const A: UnitId = UnitId(1);
const B: UnitId = UnitId(2);
const E: UnitId = UnitId(10);
const fn p(x: u16, y: u16) -> GridPos {
    GridPos { x, y, z: 0 }
}
const START: GridPos = p(1, 1);
const MATE: GridPos = p(1, 2);
const FOE: GridPos = p(2, 1);
const NEIGHBOUR: CivilianId = CivilianId(16);

fn scene(earned: &[Knack]) -> (Battle, TileGrid) {
    let mut builder = TileGridBuilder::new(6, 5, 1);
    for x in 0..6 {
        for y in 0..5 {
            builder.place(p(x, y), part(PartKind::Floor, Material::Concrete, None, 0));
        }
    }
    builder.exit(START);
    builder
        .place(p(0, 1), part(PartKind::Wall, Material::Wood, None, 0))
        .device(p(0, 1), Device::Door);
    builder.place(p(1, 0), part(PartKind::Wall, Material::Concrete, None, 0));
    let grid = builder.build();
    let mut a = Soldier::green(1);
    let mut counts = [0; Knack::ALL.len()];
    for &k in earned {
        counts[k as usize] = k.threshold();
    }
    a.knacks = Knacks::checked(counts).unwrap();
    let lineup = Lineup::checked([Some(a), Some(Soldier::green(2))]).unwrap();
    let mut b = Battle::with_civilians(
        vec![
            Unit::new(A, Side::Squad, START, 10, 10),
            Unit::new(B, Side::Squad, MATE, 10, 9),
            Unit::new(E, Side::Enemy, FOE, 10, 8),
        ],
        vec![Civilian::new(NEIGHBOUR, p(0, 2), Affiliation::Public)],
    )
    .with_lineup(lineup);
    b.enable_extraction(&grid, None);
    (b, grid)
}
fn order(knack: Knack, at: GridPos) -> Command {
    Command::Talent {
        unit: A,
        knack,
        at,
        choice: 0,
    }
}
fn pass(b: &mut Battle, g: &mut TileGrid, n: u8) {
    for _ in 0..n {
        b.apply(g, Command::EndTurn).unwrap();
    }
}
fn deed(b: &Battle, id: UnitId, k: Knack) -> u8 {
    b.unit(id)
        .or_else(|| b.safe_agent(id))
        .unwrap()
        .pending_knacks()
        .count(k)
}

#[test]
fn catfoot_charges_ordinary_steps_for_doors_and_rubble() {
    let (mut b, mut g) = scene(&[Knack::Catfoot]);
    g.damage(p(1, 0), 100);
    assert_eq!(g.get(p(1, 0)).unwrap().kind, PartKind::Rubble);
    assert_eq!(b.movement_cost(&g, A, START, p(1, 0)), Some(4));
    assert_eq!(b.movement_cost(&g, B, START, p(1, 0)), Some(8));
    b.apply(
        &mut g,
        Command::Move {
            unit: A,
            to: p(0, 1),
        },
    )
    .unwrap();
    assert_eq!(b.ap(A), 3);
    assert!(!g.walk_door(p(0, 1)));
}

#[test]
fn slipstream_follows_an_ally_once_for_free() {
    let (mut b, mut g) = scene(&[Knack::Slipstream]);
    pass(&mut b, &mut g, 1);
    b.apply(
        &mut g,
        Command::Move {
            unit: B,
            to: p(1, 3),
        },
    )
    .unwrap();
    pass(&mut b, &mut g, 2);
    b.apply(&mut g, order(Knack::Slipstream, MATE)).unwrap();
    assert_eq!(b.ap(A), 6);
    assert_eq!(b.unit(A).unwrap().pos, MATE);
    assert!(b.check(&g, order(Knack::Slipstream, START)).is_err());
}

#[test]
fn sidestep_only_opens_after_a_melee_miss() {
    let (mut b, mut g) = scene(&[Knack::Sidestep]);
    let dodge = order(Knack::Sidestep, p(2, 2));
    assert!(b.check(&g, dodge).is_err());
    pass(&mut b, &mut g, 2);
    b.apply_with_hit(&mut g, Command::Attack { unit: E, target: A }, false)
        .unwrap();
    pass(&mut b, &mut g, 1);
    b.apply(&mut g, dodge).unwrap();
    assert_eq!(b.ap(A), 6);
    assert!(b.check(&g, order(Knack::Sidestep, START)).is_err());
}

#[test]
fn firemans_lift_and_relay_move_patient_and_carrier_together() {
    let (mut b, mut g) = scene(&[Knack::FiremansLift, Knack::Relay]);
    b.crowd.injure(&[p(0, 2)], p(0, 2), 4);
    b.apply(&mut g, order(Knack::FiremansLift, p(0, 2)))
        .unwrap();
    assert_eq!(b.ap(A), 4);
    assert_eq!(b.unit(A).unwrap().pos, p(0, 2));
    assert_eq!(b.crowd.passenger(A).unwrap().id(), NEIGHBOUR);
    b.apply(&mut g, order(Knack::Relay, MATE)).unwrap();
    assert_eq!(b.ap(A), 3);
    assert!(!b.carrying(A));
    assert_eq!(b.crowd.passenger(B).unwrap().pos(), MATE);
    assert!(b.check(&g, order(Knack::Relay, MATE)).is_err());
}

#[test]
fn last_one_out_extracts_an_adjacent_agent_on_an_exit() {
    let (mut b, mut g) = scene(&[Knack::LastOneOut]);
    b.lethal(B, &mut ActionEffects::default());
    b.apply(&mut g, order(Knack::LastOneOut, MATE)).unwrap();
    assert_eq!(b.safe_count(), 2);
    assert!(b.safe_agent(B).unwrap().was_downed());
    assert_eq!(deed(&b, A, Knack::Bearer), 1);
    assert_eq!(deed(&b, A, Knack::FiremansLift), 1);
    assert_eq!(deed(&b, A, Knack::Relay), 0);
}

#[test]
fn a_civilian_handover_counts_for_relay_and_bearer_only() {
    let (mut b, mut g) = scene(&[]);
    b.crowd.injure(&[p(0, 2)], p(0, 2), 4);
    b.apply(
        &mut g,
        Command::CarryCivilian {
            unit: A,
            civilian: NEIGHBOUR,
        },
    )
    .unwrap();
    b.apply(&mut g, Command::Extract { unit: A }).unwrap();
    assert_eq!(deed(&b, A, Knack::Bearer), 1);
    assert_eq!(deed(&b, A, Knack::Relay), 1);
    assert_eq!(deed(&b, A, Knack::FiremansLift), 0);
}

#[test]
fn hands_transfers_one_point_and_cannot_repeat() {
    let (mut b, mut g) = scene(&[Knack::SecondPairOfHands]);
    let help = order(Knack::SecondPairOfHands, MATE);
    b.apply(&mut g, help).unwrap();
    assert_eq!((b.ap(A), b.ap(B)), (3, 1));
    assert!(b.apply(&mut g, help).is_err());
    assert_eq!((b.ap(A), b.ap(B)), (3, 1));
    pass(&mut b, &mut g, 1);
    assert_eq!(b.ap(B), 5);
}

#[test]
fn stay_with_me_pauses_adjacent_civilian_and_agent_bleeding() {
    let (mut b, mut g) = scene(&[Knack::StayWithMe]);
    b.lethal(B, &mut ActionEffects::default());
    b.crowd.injure(&[p(0, 2)], p(0, 2), 4);
    pass(&mut b, &mut g, 2);
    assert_eq!(b.unit(B).unwrap().down(), Some(Down::Bleeding(3)));
    assert_eq!(
        b.crowd.get(NEIGHBOUR).unwrap().down(),
        Some(Down::Bleeding(3))
    );
    b.apply(
        &mut g,
        Command::Move {
            unit: A,
            to: p(2, 0),
        },
    )
    .unwrap();
    pass(&mut b, &mut g, 2);
    assert_eq!(b.unit(B).unwrap().down(), Some(Down::Bleeding(2)));
    assert_eq!(
        b.crowd.get(NEIGHBOUR).unwrap().down(),
        Some(Down::Bleeding(2))
    );
}

#[test]
fn follow_through_is_optional_and_expires() {
    let (mut b, mut g) = scene(&[Knack::FollowThrough]);
    b.apply(&mut g, Command::Shove { unit: A, at: FOE })
        .unwrap();
    assert_eq!(b.unit(A).unwrap().pos, START);
    let advance = order(Knack::FollowThrough, FOE);
    let mut later = b.clone();
    pass(&mut later, &mut g.clone(), 3);
    assert!(later.check(&g, advance).is_err());
    b.apply(&mut g, advance).unwrap();
    assert_eq!(b.unit(A).unwrap().pos, FOE);
    assert_eq!(b.ap(A), 2);
}

#[test]
fn wrestler_holds_both_until_release() {
    let (mut b, mut g) = scene(&[Knack::Wrestler]);
    b.apply(&mut g, order(Knack::Wrestler, FOE)).unwrap();
    assert_eq!(b.ap(A), 2);
    let step = Command::Move {
        unit: A,
        to: p(2, 2),
    };
    assert!(b.check(&g, step).is_err());
    pass(&mut b, &mut g, 2);
    assert!(
        b.check(
            &g,
            Command::Move {
                unit: E,
                to: p(3, 1)
            }
        )
        .is_err()
    );
    pass(&mut b, &mut g, 1);
    b.apply(
        &mut g,
        Command::Talent {
            unit: A,
            knack: Knack::Wrestler,
            at: FOE,
            choice: 1,
        },
    )
    .unwrap();
    b.apply(&mut g, step).unwrap();
    assert_eq!(b.ap_of(A).units(), 6 * UNITS_PER_AP - DIAGONAL_STEP_UNITS);
}

#[test]
fn counterweight_only_works_next_to_walls() {
    let (mut b, mut g) = scene(&[Knack::Counterweight]);
    b.fling(&mut g, &mut ActionEffects::default(), p(0, 1), A, 1);
    assert_eq!(b.unit(A).unwrap().pos, START);
    g.damage(p(0, 1), 100);
    g.damage(p(1, 0), 100);
    b.fling(&mut g, &mut ActionEffects::default(), p(1, 2), A, 1);
    assert_eq!(b.unit(A).unwrap().pos, p(1, 0));
}

#[test]
fn opportunist_reacts_to_a_departure_once_and_can_miss() {
    let (mut b, mut g) = scene(&[Knack::Opportunist]);
    pass(&mut b, &mut g, 2);
    let leave = Command::Move {
        unit: E,
        to: p(3, 1),
    };
    let mut miss = b.clone();
    miss.apply_with_hit(&mut g.clone(), leave, false).unwrap();
    assert_eq!(miss.unit(E).unwrap().hp(), 10);
    b.apply(&mut g, leave).unwrap();
    let remaining = b.unit(E).unwrap().hp();
    assert!(remaining < 10);
    b.apply(&mut g, Command::Move { unit: E, to: FOE }).unwrap();
    b.apply(&mut g, leave).unwrap();
    assert_eq!(b.unit(E).unwrap().hp(), remaining);
}

#[test]
fn a_last_tick_rescue_credits_the_helper_and_the_rescuer() {
    let (mut b, mut g) = scene(&[]);
    b.crowd.injure(&[p(0, 2)], p(0, 2), 4);
    pass(&mut b, &mut g, 6);
    b.apply(
        &mut g,
        Command::StabiliseCivilian {
            unit: A,
            civilian: NEIGHBOUR,
        },
    )
    .unwrap();
    assert_eq!(deed(&b, A, Knack::StayWithMe), 1);
    assert_eq!(deed(&b, B, Knack::SecondPairOfHands), 1);
}

#[test]
fn field_deeds_go_to_the_courier_and_final_agent_on_success() {
    let (mut b, mut g) = scene(&[]);
    b.objective.task = crate::objectives::Task::Infiltration;
    b.objective.courier = Some(B);
    b.objective.progress = 1;
    b.lethal(B, &mut ActionEffects::default());
    b.apply(&mut g, Command::CarryAgent { unit: A, target: B })
        .unwrap();
    b.apply(&mut g, Command::Extract { unit: A }).unwrap();
    assert_eq!(b.outcome(), Some(Outcome::SquadWon));
    assert_eq!(deed(&b, A, Knack::LastOneOut), 1);
    assert_eq!(deed(&b, A, Knack::Catfoot), 0);
    assert_eq!(deed(&b, B, Knack::Catfoot), 1);
    assert_eq!(deed(&b, B, Knack::LastOneOut), 0);
}

#[test]
fn a_held_agent_is_free_when_forced_away() {
    let (mut b, mut g) = scene(&[Knack::Wrestler]);
    b.apply(&mut g, order(Knack::Wrestler, FOE)).unwrap();
    b.apply(&mut g, Command::Shove { unit: A, at: FOE })
        .unwrap();
    assert!(!b.grappled(A));
    assert!(!b.grappled(E));
}

#[test]
fn flanking_a_foe_and_dodging_it_advance_separate_deeds() {
    let (mut b, mut g) = scene(&[]);
    b.units
        .iter_mut()
        .find(|(u, _)| u.id == E)
        .unwrap()
        .0
        .facing = crate::fog::Facing::East;
    b.apply(&mut g, Command::Attack { unit: A, target: E })
        .unwrap();
    assert_eq!(deed(&b, A, Knack::Opportunist), 1);
    pass(&mut b, &mut g, 2);
    b.apply_with_hit(&mut g, Command::Attack { unit: E, target: A }, false)
        .unwrap();
    assert_eq!(deed(&b, A, Knack::Sidestep), 1);
}

#[test]
fn advancing_through_a_watched_door_teaches_only_the_follower() {
    let (mut b, mut g) = scene(&[]);
    b.apply(
        &mut g,
        Command::Move {
            unit: A,
            to: p(0, 1),
        },
    )
    .unwrap();
    b.apply(
        &mut g,
        Command::Move {
            unit: A,
            to: p(0, 0),
        },
    )
    .unwrap();
    pass(&mut b, &mut g, 1);
    b.apply(
        &mut g,
        Command::Move {
            unit: B,
            to: p(0, 1),
        },
    )
    .unwrap();
    assert_eq!(deed(&b, A, Knack::Slipstream), 0);
    assert_eq!(deed(&b, B, Knack::Slipstream), 1);
}
