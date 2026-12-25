use super::*;
use crate::{
    civilians::{Affiliation, Awareness, CIVILIAN_HP, Nature},
    grid::{Element, FactionId, Material, TileGridBuilder},
    objectives::{STAFF, Task},
    replay::{SimState, state_hash},
    results::{MissionContext, Stance, mission_report},
};

const AGENT: UnitId = UnitId(1);
const PATIENT: GridPos = GridPos { x: 2, y: 1, z: 0 };
const SAVE: Command = Command::StabiliseCivilian {
    unit: AGENT,
    civilian: STAFF,
};
fn cell(x: u16, y: u16) -> GridPos {
    GridPos { x, y, z: 0 }
}

fn scene(task: Task) -> (Battle, TileGrid) {
    let mut grid = TileGridBuilder::new(8, 5, 1);
    for x in 0..8 {
        for y in 0..5 {
            grid.place(
                cell(x, y),
                crate::prototype_map::part(PartKind::Floor, Material::Wood, None, 0),
            );
        }
    }
    grid.exit(cell(2, 0));
    let grid = grid.build();
    let mut battle = Battle::with_civilians(
        vec![
            Unit::new(AGENT, Side::Squad, cell(1, 1), 10, 9),
            Unit::new(UnitId(2), Side::Enemy, cell(7, 4), 10, 4),
        ],
        (0..3)
            .map(|i| Civilian::new(CivilianId(20 + i), cell(2 + i, 1), Affiliation::Public))
            .collect(),
    );
    battle.set_objective(&grid, task, None);
    (battle, grid)
}
fn phase(b: &mut Battle, g: &mut TileGrid) {
    for _ in 0..2 {
        assert!(b.apply(g, Command::EndTurn).is_ok());
    }
}
fn patient(b: &Battle) -> &Civilian {
    b.crowd().get(STAFF).unwrap()
}

#[test]
fn first_aid_costs_two_and_the_nurse_can_escape_only_after_waking() {
    let (mut b, mut g) = scene(Task::Rescue);
    let evacuate = Command::Evacuate {
        unit: AGENT,
        civilian: STAFF,
    };
    assert!(b.apply(&mut g, evacuate).is_ok());
    b.crowd.injure(&[PATIENT], cell(3, 1), CIVILIAN_HP);
    phase(&mut b, &mut g);
    assert_eq!(patient(&b).pos(), PATIENT);
    assert_eq!(patient(&b).down(), Some(Down::Bleeding(2)));
    assert!(b.apply(&mut g, evacuate).is_err());
    let before = b.ap_units(AGENT);
    assert!(b.apply(&mut g, SAVE).is_ok());
    assert_eq!(before - b.ap_units(AGENT), STABILISE_AP * UNITS_PER_AP);
    assert!(b.apply(&mut g, SAVE).is_err());
    assert_eq!(before - b.ap_units(AGENT), STABILISE_AP * UNITS_PER_AP);
    for n in (1..=WAKE_TURNS).rev() {
        assert_eq!(patient(&b).down(), Some(Down::Unconscious(n)));
        assert_eq!(b.outcome(), None);
        phase(&mut b, &mut g);
    }
    assert_eq!(b.outcome(), Some(Outcome::SquadWon));
    assert_eq!(
        b.crowd()
            .evacuated()
            .iter()
            .find(|c| c.id() == STAFF)
            .unwrap()
            .hp(),
        WAKE_HP
    );
    assert_eq!(b.crowd().hurt(), 1);
}

#[test]
fn lost_staff_or_too_few_survivors_ends_the_contract() {
    for task in [Task::Rescue, Task::Evacuation] {
        let (mut b, mut g) = scene(task);
        b.crowd.injure(&[PATIENT], cell(3, 1), CIVILIAN_HP);
        for n in (1..=BLEED_OUT_TURNS).rev() {
            assert_eq!(patient(&b).down(), Some(Down::Bleeding(n)));
            assert_eq!(b.outcome(), None);
            phase(&mut b, &mut g);
        }
        assert_eq!(b.outcome(), Some(Outcome::EnemyWon));
        assert!(b.crowd().get(STAFF).is_none());
        assert_eq!(b.crowd().dead()[0].id(), STAFF);
        assert!(b.crowd().evacuated().iter().all(|c| c.id() != STAFF));
        if task == Task::Rescue {
            assert!(!b.objective().status(&b).contains("safe"));
        }
    }
}

#[test]
fn fatal_impact_replaces_injury_and_press_deaths_cost_double() {
    let (mut b, g) = scene(Task::Combat);
    b.crowd = Crowd::new([Civilian::press(STAFF, PATIENT)]);
    b.crowd.impact(PATIENT, cell(1, 1), Some(STAFF), 1);
    assert_eq!(patient(&b).hp(), 2);
    assert_eq!(b.crowd.harm_scrutiny(), 4);
    b.crowd.injure(&[PATIENT], PATIENT, 2);
    assert_eq!(patient(&b).down(), Some(Down::Bleeding(3)));
    b.crowd.injure(&[PATIENT], PATIENT, 1);
    assert_eq!(b.crowd.harm_scrutiny(), 6);
    assert!(b.crowd.has_press());
    let state = SimState::mission(g, 1, b, 0);
    let report = mission_report(
        &state,
        MissionContext {
            district_owner: FactionId(1),
            stance: Stance::Requested,
        },
    );
    assert_eq!((report.civilians_hurt, report.civilians_dead), (0, 1));
    assert_eq!(report.injury_cost, 80);
    assert_eq!(report.standing.from_deaths, -1);
}

#[test]
fn down_window_cannot_witness_or_turn_while_unconscious() {
    let (mut b, mut g) = scene(Task::Combat);
    b.crowd =
        Crowd::new(
            [Civilian::new(STAFF, PATIENT, Affiliation::Public).with_nature(Nature::Window)],
        );
    b.crowd.injure(&[PATIENT], PATIENT, 4);
    b.crowd.notice(&g, &[cell(3, 1)], &[]);
    assert_eq!(patient(&b).awareness(), Awareness::Unaware);
    assert!(b.apply(&mut g, SAVE).is_ok());
    for _ in 0..WAKE_TURNS {
        phase(&mut b, &mut g);
    }
    assert!(b.crowd.evacuated().iter().any(|c| c.id() == STAFF));
    // A witness already down at the start of the phase must wait to turn.
    let (mut b, mut g) = scene(Task::Combat);
    b.crowd =
        Crowd::new(
            [Civilian::new(STAFF, PATIENT, Affiliation::Public).with_nature(Nature::Window)],
        );
    b.crowd.notice(&g, &[cell(3, 1)], &[]);
    assert_eq!(patient(&b).awareness(), Awareness::Witness);
    b.crowd.injure(&[PATIENT], PATIENT, 4);
    assert!(b.apply(&mut g, SAVE).is_ok());
    for _ in 0..WAKE_TURNS {
        assert!(b.crowd.get(STAFF).is_some());
        phase(&mut b, &mut g);
    }
    assert!(b.crowd.get(STAFF).is_none());
    assert!(b.units().any(|u| u.kind() == UnitKind::Window));
    assert_eq!(b.crowd.hurt(), 1);
}

#[test]
fn fire_shortens_the_displayed_rescue_deadline_and_first_aid_puts_out_burning() {
    let (mut b, mut g) = scene(Task::Combat);
    b.crowd.injure(&[PATIENT], PATIENT, CIVILIAN_HP);
    g.hit(PATIENT, Element::Fire);
    assert_eq!(patient(&b).care_deadline(&g), Some(Down::Bleeding(2)));
    phase(&mut b, &mut g);
    assert_eq!(patient(&b).care_deadline(&g), Some(Down::Bleeding(1)));
    assert!(patient(&b).burning() > 0);
    g.hit(PATIENT, Element::Water);
    assert!(b.apply(&mut g, SAVE).is_ok());
    assert_eq!(patient(&b).burning(), 0);
    assert_eq!(
        patient(&b).care_deadline(&g),
        Some(Down::Unconscious(WAKE_TURNS))
    );
}

#[test]
fn fire_and_live_water_affect_only_current_dispatches() {
    for effect in [Element::Fire, Element::Electricity] {
        let (mut b, mut g) = scene(Task::Combat);
        b.crowd = Crowd::new([Civilian::new(STAFF, PATIENT, Affiliation::Public)]);
        if effect == Element::Electricity {
            g.hit(PATIENT, Element::Water);
        }
        g.hit(PATIENT, effect);
        let mut old = b.clone();
        old.use_legacy_injuries();
        phase(&mut old, &mut g.clone());
        assert_eq!(old.crowd.hurt(), 0);
        assert!(old.crowd.get(STAFF).is_none());
        phase(&mut b, &mut g);
        if effect == Element::Fire {
            assert_eq!(b.crowd.hurt(), 1);
        } else {
            assert_eq!(patient(&b).pos(), PATIENT);
            phase(&mut b, &mut g);
            assert!(b.crowd.get(STAFF).is_none());
        }
    }
}

#[test]
fn equal_ticks_with_different_civilian_health_have_distinct_hashes() {
    let (mut b, g) = scene(Task::Combat);
    let hash = |b: &Battle| state_hash(&SimState::mission(g.clone(), 4, b.clone(), 0));
    let mut hashes = std::collections::BTreeSet::new();
    for _ in 0..=CIVILIAN_HP {
        assert!(hashes.insert(hash(&b)));
        b.crowd.injure(&[PATIENT], PATIENT, 1);
    }
    assert!(hashes.insert(hash(&b)));
    assert_eq!(b.crowd.dead().len(), 1);
}

const PULL: Command = Command::PullCivilian {
    unit: AGENT,
    civilian: STAFF,
};
const CARRY: Command = Command::CarryCivilian {
    unit: AGENT,
    civilian: STAFF,
};

#[test]
fn pull_and_treat_prevents_the_relapse_on_a_burning_tile() {
    let (mut b, mut g) = scene(Task::Combat);
    b.crowd.injure(&[PATIENT], PATIENT, CIVILIAN_HP);
    g.hit(PATIENT, Element::Fire);
    let mut stays = b.clone();
    let mut fire = g.clone();
    stays.apply(&mut fire, SAVE).unwrap();
    assert!(patient(&stays).threatened_by_fire(&fire));
    phase(&mut stays, &mut fire);
    assert_eq!(
        patient(&stays).down(),
        Some(Down::Bleeding(BLEED_OUT_TURNS))
    );
    b.apply(&mut g, PULL).unwrap();
    assert_eq!(patient(&b).pos(), cell(1, 1));
    assert_eq!(b.unit(AGENT).unwrap().pos(), cell(0, 1));
    assert_eq!(b.ap(AGENT), 2);
    assert_eq!(patient(&b).down(), Some(Down::Bleeding(BLEED_OUT_TURNS)));
    b.apply(&mut g, SAVE).unwrap();
    phase(&mut b, &mut g);
    assert_eq!(patient(&b).down(), Some(Down::Unconscious(WAKE_TURNS - 1)));
    // The adjacent wooden floor ignites after the health tick.
    assert!(patient(&b).threatened_by_fire(&g));
    phase(&mut b, &mut g);
    assert_eq!(patient(&b).down(), Some(Down::Bleeding(BLEED_OUT_TURNS)));
}

#[test]
fn blocked_pull_and_unsafe_set_down_leave_positions_and_ap_intact() {
    let (mut b, mut g) = scene(Task::Combat);
    assert!(b.apply(&mut g, CARRY).is_err());
    b.crowd.injure(&[PATIENT], PATIENT, CIVILIAN_HP);
    g.hit(cell(0, 1), Element::Fire);
    assert!(b.apply(&mut g, PULL).is_err());
    assert_eq!(b.ap(AGENT), 4);
    assert_eq!(patient(&b).pos(), PATIENT);
    b.apply(&mut g, CARRY).unwrap();
    for to in [cell(0, 1), cell(1, 1), cell(3, 1), cell(7, 4)] {
        assert!(
            b.apply(&mut g, Command::SetDownCivilian { unit: AGENT, to })
                .is_err()
        );
        assert_eq!(patient(&b).carrier(), Some(AGENT));
        assert_eq!(b.ap(AGENT), 3);
    }
    assert_eq!(
        b.apply(&mut g, Command::Watch { unit: AGENT }),
        Err(BattleError::HandsFull)
    );
    g.hit(cell(0, 1), Element::Water);
    b.apply(&mut g, SAVE).unwrap();
    for _ in 0..WAKE_TURNS {
        phase(&mut b, &mut g);
    }
    assert_eq!(patient(&b).down(), Some(Down::Unconscious(1)));
    b.apply(
        &mut g,
        Command::SetDownCivilian {
            unit: AGENT,
            to: cell(2, 2),
        },
    )
    .unwrap();
    assert_eq!(patient(&b).carrier(), None);
    assert_eq!(patient(&b).pos(), cell(2, 2));
    assert_eq!(b.ap(AGENT), 5);
    phase(&mut b, &mut g);
    assert!(b.crowd.get(STAFF).is_none_or(|c| c.hp() == WAKE_HP));
}

#[test]
fn carrying_prices_routes_and_delivers_the_patient_once_in_replay() {
    use crate::replay::{Command::Battle as Order, apply, replay};
    let (mut b, g) = scene(Task::Rescue);
    b.crowd.injure(&[PATIENT], PATIENT, CIVILIAN_HP);
    let start = SimState::mission(g, 17, b, 0);
    let mut state = start.clone();
    let exit = cell(2, 0);
    let log = [
        Order(CARRY),
        Order(Command::Move {
            unit: AGENT,
            to: exit,
        }),
        Order(Command::SetDownCivilian {
            unit: AGENT,
            to: exit,
        }),
    ];
    apply(&mut state, &log[0]).unwrap();
    let b = state.battle().unwrap();
    assert!(b.grid_free(PATIENT));
    assert_eq!(b.reach(state.grid()).get(&exit), Some(&0));
    assert_eq!(b.route(state.grid(), cell(1, 3)), None);
    apply(&mut state, &log[1]).unwrap();
    let b = state.battle().unwrap();
    assert_eq!(patient(b).pos(), exit);
    assert_eq!(b.ap(AGENT), 0);
    assert_eq!(b.outcome(), None);
    apply(&mut state, &log[2]).unwrap();
    let b = state.battle().unwrap();
    assert_eq!(b.crowd.evacuated().len(), 1);
    assert_eq!(b.crowd.evacuated()[0].carrier(), None);
    assert_eq!(b.outcome(), Some(Outcome::SquadWon));
    assert_eq!(state_hash(&replay(start, &log)), state_hash(&state));
}

#[test]
fn passengers_keep_bleeding_and_are_released_if_the_carrier_dies() {
    let (mut b, mut g) = scene(Task::Combat);
    b.crowd.injure(&[PATIENT], PATIENT, CIVILIAN_HP);
    b.apply(&mut g, CARRY).unwrap();
    phase(&mut b, &mut g);
    assert_eq!(patient(&b).down(), Some(Down::Bleeding(2)));
    let mut lost = b.clone();
    lost.remove(AGENT, &mut ActionEffects::default());
    assert_eq!(patient(&lost).carrier(), None);
    assert_eq!(patient(&lost).pos(), cell(1, 1));
    for _ in 0..2 {
        phase(&mut b, &mut g);
    }
    assert!(b.crowd.passenger(AGENT).is_none());
    assert_eq!(b.crowd.dead().len(), 1);
    assert!(b.crowd.evacuated().is_empty());
}

#[test]
fn orchard_pull_keeps_the_patient_in_view_for_first_aid() {
    use crate::replay::{Command::Battle as Order, apply, replay};
    let orchard = crate::orchard::mission(crate::orchard::Party::Six);
    let mut b = orchard.battle().unwrap().clone();
    let civilian = CivilianId(4);
    let at = b.crowd.get(civilian).unwrap().pos();
    b.crowd.injure(&[at], at, CIVILIAN_HP);
    let start = SimState::mission(orchard.grid().clone(), crate::orchard::SEED, b, 0);
    let mut state = start.clone();
    let commands = [
        Order(Command::PullCivilian {
            unit: AGENT,
            civilian,
        }),
        Order(Command::StabiliseCivilian {
            unit: AGENT,
            civilian,
        }),
    ];
    apply(&mut state, &commands[0]).unwrap();
    let b = state.battle().unwrap();
    let actor = b.unit(AGENT).unwrap();
    let patient = b.crowd.get(civilian).unwrap();
    assert_eq!(
        patient.pos(),
        start.battle().unwrap().unit(AGENT).unwrap().pos()
    );
    assert!(crate::fog::sees_from_facing(
        state.grid(),
        actor.pos(),
        patient.pos(),
        actor.facing()
    ));
    // A diagonal pull costs 1.5 + 1, leaving only 1.5 AP this turn.
    assert_eq!(b.ap_units(AGENT), 6);
    assert!(apply(&mut state, &commands[1]).is_err());
    assert_eq!(state_hash(&state), state_hash(&replay(start, &commands)));
}

#[test]
fn an_east_ward_carrier_can_take_the_lift_and_leave_with_the_nurse() {
    use crate::{
        battle::trial::{TrialKind, TrialOrder},
        grid::Fixture,
    };
    let (_, ward) = SimState::trial(TrialKind::EastWard).unwrap();
    let mut b = ward.battle().unwrap().clone();
    let mut g = ward.grid().clone();
    let pad = g
        .fixtures()
        .iter()
        .find(|(p, f)| *f == Fixture::Lift && p.z == 1)
        .unwrap()
        .0;
    let beside = crate::path::neighbours(&g, pad)
        .into_iter()
        .find(|&p| p.z == pad.z && b.grid_free(p) && in_melee_reach(&g, pad, p))
        .unwrap();
    // Stage the final rescue at the upper lift, with one agent left.
    for id in [UnitId(2), UnitId(3), UnitId(4)] {
        b.remove(id, &mut ActionEffects::default());
    }
    b.units
        .iter_mut()
        .find(|(u, _)| u.id() == AGENT)
        .unwrap()
        .0
        .pos = pad;
    b.crowd.place_patient(STAFF, None, beside);
    b.crowd.injure(&[beside], beside, CIVILIAN_HP);
    b.apply(&mut g, CARRY).unwrap();
    b.apply(
        &mut g,
        Command::Interact {
            unit: AGENT,
            at: pad,
        },
    )
    .unwrap();
    assert_eq!(b.ap(AGENT), 1);
    assert_eq!(patient(&b).pos(), GridPos { z: 0, ..pad });
    // End other turns so the test measures transport, independent of AI.
    for _ in 0..80 {
        let from = b.unit(AGENT).unwrap().pos();
        if b.active() == Some(AGENT) && g.is_exit(from) {
            break;
        }
        let order = if b.active() != Some(AGENT) {
            Command::EndTurn
        } else if matches!(patient(&b).down(), Some(Down::Bleeding(_))) {
            if b.ap(AGENT) >= 2 {
                SAVE
            } else {
                Command::EndTurn
            }
        } else {
            let route = g
                .exits()
                .iter()
                .filter_map(|&p| crate::path::find_path(&g, from, p, |p| !b.grid_free(p)))
                .min_by_key(|path| path.cost)
                .unwrap();
            let step = Command::Move {
                unit: AGENT,
                to: route.steps[0],
            };
            if b.check(&g, step).is_ok() {
                step
            } else {
                Command::EndTurn
            }
        };
        b.apply(&mut g, order).unwrap();
        assert_eq!(b.unit(AGENT).unwrap().pos(), patient(&b).pos());
    }
    assert!(g.is_exit(patient(&b).pos()));
    b.apply(
        &mut g,
        Command::Trial {
            unit: AGENT,
            order: TrialOrder::Extract,
        },
    )
    .unwrap();
    assert!(crate::battle::ward::Ward::nurse_safe(&b));
    assert_eq!(b.outcome(), Some(Outcome::SquadWon));
}

#[test]
fn rescuing_press_does_not_replace_the_crew_or_count_as_a_bystander() {
    let (mut b, mut g) = scene(Task::Combat);
    b.crowd = Crowd::new([Civilian::press(STAFF, PATIENT)]);
    b.crowd.injure(&[PATIENT], PATIENT, CIVILIAN_HP);
    let to = cell(2, 0);
    for cmd in [
        CARRY,
        Command::Move { unit: AGENT, to },
        Command::SetDownCivilian { unit: AGENT, to },
    ] {
        b.apply(&mut g, cmd).unwrap();
    }
    assert!(b.crowd.has_press());
    assert_eq!(b.crowd.bystanders_safe(), 0);
    assert!(!b.admit_press(&g));
}

#[test]
fn usher_group_excludes_patients_who_cannot_follow_the_order() {
    let (mut battle, grid) = scene(Task::Rescue);
    let mut agent = Lineup::study().at(AGENT).unwrap();
    for _ in 0..Knack::Usher.threshold() {
        agent.knacks.record(Knack::Usher);
    }
    battle.deploy(Lineup::checked([Some(agent), None, None, None]).unwrap());
    let neighbour = CivilianId(21);
    assert_eq!(battle.usher_group(&grid, AGENT, STAFF), [neighbour]);
    battle.crowd.injure(&[cell(3, 1)], PATIENT, CIVILIAN_HP);
    assert!(battle.crowd.get(neighbour).unwrap().down().is_some());
    assert!(battle.usher_group(&grid, AGENT, STAFF).is_empty());
}

/// Health, then Windows, then movement, then surfaces (ADR 0028, section 10).
#[test]
fn the_end_of_a_round_runs_in_one_fixed_order() {
    const WINDOW: CivilianId = CivilianId(21);
    let (mut b, mut g) = scene(Task::Combat);
    b.crowd = Crowd::new([
        Civilian::new(STAFF, PATIENT, Affiliation::Public),
        Civilian::new(WINDOW, cell(3, 1), Affiliation::Public).with_nature(Nature::Window),
    ]);
    let evacuate = Command::Evacuate {
        unit: AGENT,
        civilian: STAFF,
    };
    assert!(b.apply(&mut g, evacuate).is_ok());
    b.crowd.injure(&[PATIENT], PATIENT, CIVILIAN_HP);
    assert!(b.apply(&mut g, SAVE).is_ok());
    for _ in 1..WAKE_TURNS {
        phase(&mut b, &mut g);
    }
    // The next round end holds one event for each step. Both people are a step or two from
    // the exit, and a fire beside it is about to spread.
    let exit = cell(2, 0);
    b.crowd.notice(&g, &[cell(4, 1)], &[]);
    g.hit(cell(1, 0), Element::Fire);
    assert_eq!(patient(&b).down(), Some(Down::Unconscious(1)));
    assert_eq!(b.crowd.get(WINDOW).unwrap().awareness(), Awareness::Witness);
    assert_eq!(g.surface(exit), None);
    phase(&mut b, &mut g);
    // Health came first, so the patient woke in time to walk out.
    assert!(b.crowd.evacuated().iter().any(|c| c.id() == STAFF));
    // The Window turned before it could flee through the same exit.
    assert!(b.crowd.evacuated().iter().all(|c| c.id() != WINDOW));
    assert!(b.units().any(|u| u.kind() == UnitKind::Window));
    // The fire reached the exit only after they had moved.
    assert!(matches!(g.surface(exit), Some(Surface::Fire { .. })));
}
