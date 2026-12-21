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
    b.crowd.notice(&g, &[cell(3, 1)]);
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
    b.crowd.notice(&g, &[cell(3, 1)]);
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
