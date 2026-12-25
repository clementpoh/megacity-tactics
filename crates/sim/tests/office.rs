//! The office as a battlefield (ADR 0017): the map follows the restored rooms, and raiders
//! left alone get what they came for.
#![allow(clippy::unwrap_used)]

use sim::{
    battle::{
        Outcome, Side,
        raid::{Custody, Prize},
    },
    enemy_ai::plan_turn,
    grid::{GridPos, PartKind},
    headquarters::Room,
    office::{SEED, WAY_OUT, house, mission, shelf},
    path::reachable,
    replay::{Command, SimState, apply, state_hash},
};

#[test]
fn every_room_can_be_reached_from_the_street_whatever_is_restored() {
    for open in 0..=Room::ALL.len() {
        let grid = house(&Room::ALL[..open]);
        let reach = reachable(&grid, WAY_OUT, u32::MAX, |_| false);
        for (p, part) in grid.iter() {
            let free = part.is_some_and(|part| !part.blocks());
            assert_eq!(free, reach.contains_key(&p) || p == WAY_OUT, "{open} {p:?}");
        }
        for prize in [Prize::Captive, Prize::Papers] {
            assert!(reach.contains_key(&shelf(prize)));
        }
    }
}

#[test]
fn restoring_a_room_changes_only_that_room() {
    let bare = house(&[]);
    let restored = house(&[Room::Workshop]);
    let changed: Vec<GridPos> = bare
        .iter()
        .filter(|(p, part)| *part != restored.get(*p))
        .map(|(p, _)| p)
        .collect();
    assert!(!changed.is_empty());
    assert!(changed.iter().all(|p| p.z == 1 && p.x > 16 && p.y > 5));
    let workshop = GridPos { x: 20, y: 8, z: 1 };
    let quarters = GridPos { x: 4, ..workshop };
    assert!(sim::office::restored(&restored, workshop));
    assert!(!sim::office::restored(&restored, quarters));
    let whole = house(&Room::ALL);
    for x in [4, 12, 20] {
        for z in 0..3 {
            assert!(sim::office::restored(&whole, GridPos { x, y: 8, z }));
        }
    }
    assert!(bare.iter().all(|(_, part)| {
        part.is_none_or(|part| part.owner.is_none() && part.kind != PartKind::Rubble)
    }));
}

/// The squad never acts.
fn unopposed() -> SimState {
    let mut state = mission(SEED);
    for _ in 0..400 {
        let battle = state.battle().unwrap();
        if battle.outcome().is_some() {
            break;
        }
        let id = battle.active().unwrap();
        let orders = if battle.unit(id).unwrap().side() == Side::Enemy {
            plan_turn(state.grid(), battle)
        } else {
            vec![sim::battle::Command::EndTurn]
        };
        for order in orders {
            apply(&mut state, &Command::Battle(order)).unwrap();
        }
    }
    state
}

#[test]
fn raiders_win_against_a_squad_that_does_nothing_and_it_replays() {
    let state = unopposed();
    let battle = state.battle().unwrap();
    assert_eq!(battle.outcome(), Some(Outcome::EnemyWon));
    assert!(battle.living(Side::Squad) == 0 || battle.raid().unwrap().custody() == Custody::Lost);
    assert_eq!(state_hash(&state), state_hash(&unopposed()));
}

#[test]
fn breaking_the_captive_out_wrecks_containment() {
    let context = sim::results::MissionContext {
        district_owner: sim::sites::PAX,
        stance: sim::results::Stance::Requested,
    };
    let after = |state: &SimState| {
        let report = sim::results::mission_report(state, context);
        report.raid.unwrap()
    };
    let state = unopposed();
    assert!(matches!(
        after(&state).custody,
        Some(Custody::Lost | Custody::Taken { .. })
    ));
    assert_eq!(after(&state).wrecked, [Room::Containment]);
}

#[test]
fn a_room_counts_as_wrecked_once_a_third_of_its_fittings_are_gone() {
    let mut state = mission(SEED);
    let context = sim::results::MissionContext {
        district_owner: sim::sites::PAX,
        stance: sim::results::Stance::Requested,
    };
    let wrecked = |state: &SimState| {
        let report = sim::results::mission_report(state, context);
        report.raid.unwrap().wrecked
    };
    assert!(wrecked(&state).is_empty());
    let workshop = |p: GridPos| p.z == 1 && p.x > 16 && p.x < 23 && p.y > 5 && p.y < 11;
    let fittings: Vec<GridPos> = state
        .grid()
        .iter()
        .filter(|(p, part)| workshop(*p) && part.is_some_and(|part| part.blocks()))
        .map(|(p, _)| p)
        .collect();
    let third = fittings.len().div_ceil(3);
    for (i, &at) in fittings.iter().take(third).enumerate() {
        assert!(wrecked(&state).is_empty(), "{i} of {third}");
        apply(&mut state, &Command::Damage { at, amount: 999 }).unwrap();
    }
    assert_eq!(wrecked(&state), [Room::Workshop]);
    assert_eq!(state.collateral().values().sum::<u32>(), 0);
}
