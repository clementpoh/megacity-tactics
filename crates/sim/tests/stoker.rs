use sim::{
    battle::{Command, HeatOrgan, STOKER_HP, UnitKind, stoker_study},
    fog::Facing,
    grid::GridPos,
    replay::{self, SimState, apply_with_roll, state_hash},
    turn::UnitId,
};
const SECOND: UnitId = UnitId(2);
const MONSTER: UnitId = UnitId(10);
fn send(s: &mut SimState, c: Command, hit: bool) {
    let result = apply_with_roll(s, &replay::Command::Battle(c), Some(hit));
    assert!(result.is_ok(), "{c:?} failed with {result:?}");
}
fn inspect(s: &SimState) -> Option<(UnitKind, u16)> {
    let u = s.battle()?.unit(MONSTER)?;
    Some((u.kind(), u.hp()))
}
const TURN: Command = Command::Turn {
    unit: SECOND,
    facing: Facing::SouthEast,
};
const AIM: Command = Command::AimedShot {
    unit: SECOND,
    target: MONSTER,
};

#[test]
fn two_views_expose_the_organ_and_only_a_direct_aimed_hit_disables_it() {
    let mut s = stoker_study();
    assert_eq!(
        inspect(&s),
        Some((UnitKind::Stoker(HeatOrgan::Unknown), STOKER_HP))
    );
    send(&mut s, Command::EndTurn, true);
    assert!(s.battle().unwrap().check(s.grid(), AIM).is_err());
    send(&mut s, TURN, true);
    assert_eq!(
        inspect(&s).map(|u| u.0),
        Some(UnitKind::Stoker(HeatOrgan::Exposed))
    );
    let vent = GridPos { x: 8, y: 5, z: 0 };
    for (action, hit, disabled) in [
        (AIM, true, true),
        (AIM, false, false),
        (
            Command::Shoot {
                unit: SECOND,
                target: MONSTER,
            },
            true,
            false,
        ),
    ] {
        let mut branch = s.clone();
        send(&mut branch, action, hit);
        let organ = if disabled {
            HeatOrgan::Disabled
        } else {
            HeatOrgan::Exposed
        };
        assert_eq!(inspect(&branch).map(|u| u.0), Some(UnitKind::Stoker(organ)));
        for _ in 0..2 {
            send(&mut branch, Command::EndTurn, true);
        }
        assert_eq!(
            inspect(&branch).map(|u| u.1),
            Some(if disabled { STOKER_HP - 4 } else { STOKER_HP })
        );
        assert_eq!(branch.grid().cloud(vent).is_some(), !disabled);
    }
}

#[test]
fn stoker_replay_reproduces_discovery_and_shutdown() {
    let log = [
        Command::EndTurn,
        TURN,
        AIM,
        Command::EndTurn,
        Command::EndTurn,
    ]
    .map(replay::Command::Battle);
    let mut s = stoker_study();
    for c in &log {
        replay::apply(&mut s, c).unwrap();
    }
    assert_eq!(
        inspect(&s).map(|u| u.0),
        Some(UnitKind::Stoker(HeatOrgan::Disabled))
    );
    assert_eq!(
        state_hash(&s),
        state_hash(&replay::replay(stoker_study(), &log))
    );
}

#[test]
fn flooding_cools_the_stoker_and_steam_clears_between_pulses() {
    let vent = GridPos { x: 8, y: 5, z: 0 };
    for flood in [false, true] {
        let mut s = stoker_study();
        send(
            &mut s,
            Command::Shoot {
                unit: UnitId(1),
                target: MONSTER,
            },
            true,
        );
        if flood {
            send(
                &mut s,
                Command::TerrainShot {
                    unit: UnitId(1),
                    at: GridPos { x: 9, y: 3, z: 0 },
                },
                true,
            );
        }
        for _ in 0..3 {
            send(&mut s, Command::EndTurn, true);
        }
        assert_eq!(
            inspect(&s).map(|u| u.1),
            Some(if flood { STOKER_HP - 4 } else { STOKER_HP })
        );
        assert_eq!(s.grid().cloud(vent).is_some(), !flood);
        for _ in 0..3 {
            send(&mut s, Command::EndTurn, true);
        }
        assert!(s.grid().cloud(vent).is_none());
    }
}

#[test]
fn large_study_breaks_a_narrow_passage_and_replays_as_one_creature() {
    use sim::battle::{Footprint, large_stoker_study};
    use sim::ranged::{Stray, strays};
    let mut s = large_stoker_study();
    let at = |x, y| GridPos { x, y, z: 0 };
    let b = s.battle().unwrap();
    let monster = b.unit(MONSTER).unwrap();
    assert_eq!(monster.footprint(), Footprint::Square);
    assert_eq!(
        monster.cells().collect::<Vec<_>>(),
        [at(9, 5), at(10, 5), at(9, 6), at(10, 6)]
    );
    assert!(monster.cells().all(|p| !b.grid_free(p)));
    assert_eq!(inspect(&s).unwrap().0, UnitKind::Stoker(HeatOrgan::Unknown));
    assert!(
        !strays(s.grid(), b, at(3, 5), at(9, 5), |_| true)
            .iter()
            .any(|v| matches!(v, Stray::Combatant(_, MONSTER)))
    );
    let mut log = vec![];
    for c in [Command::EndTurn, TURN, AIM, Command::EndTurn] {
        let order = replay::Command::Battle(c);
        replay::apply(&mut s, &order).unwrap();
        log.push(order);
    }
    assert_eq!(
        inspect(&s),
        Some((UnitKind::Stoker(HeatOrgan::Disabled), 16))
    );
    let b = s.battle().unwrap();
    let step = Command::Move {
        unit: MONSTER,
        to: at(8, 5),
    };
    assert!(b.check(s.grid(), step).is_err());
    assert!(!b.reach(s.grid()).contains_key(&at(8, 5)));
    let plan = sim::enemy_ai::plan_turn(s.grid(), b);
    assert_eq!(
        plan.first(),
        Some(&Command::AttackPart {
            unit: MONSTER,
            at: at(8, 6)
        }),
        "{plan:?}"
    );
    assert!(plan.contains(&step), "{plan:?}");
    for c in plan {
        let order = replay::Command::Battle(c);
        replay::apply(&mut s, &order).unwrap();
        log.push(order);
        let b = s.battle().unwrap();
        assert!(
            b.unit(MONSTER)
                .unwrap()
                .cells()
                .all(|p| sim::path::is_standable(s.grid(), p))
        );
    }
    let b = s.battle().unwrap();
    assert!(b.grid_free(at(10, 5)) && b.grid_free(at(10, 6)));
    assert_eq!(
        state_hash(&s),
        state_hash(&replay::replay(large_stoker_study(), &log))
    );
}

#[test]
fn passing_both_turns_lets_the_stoker_breach_into_the_second_observers_view() {
    let mut s = sim::battle::large_stoker_study();
    for _ in 0..2 {
        send(&mut s, Command::EndTurn, true);
    }
    assert_eq!(inspect(&s).unwrap().0, UnitKind::Stoker(HeatOrgan::Unknown));
    for order in sim::enemy_ai::plan_turn(s.grid(), s.battle().unwrap()) {
        send(&mut s, order, true);
    }
    let opening = GridPos { x: 8, y: 6, z: 0 };
    assert!(sim::path::is_standable(s.grid(), opening));
    let monster = s.battle().unwrap().unit(MONSTER).unwrap();
    assert!(monster.pos().x <= opening.x);
    assert_eq!(monster.kind(), UnitKind::Stoker(HeatOrgan::Exposed));
}

#[test]
fn new_dispatches_fit_the_large_stoker_across_campaign_sections() {
    use sim::battle::Footprint;
    use sim::city::{Campaign, StokerIntel};
    let mut campaign = Campaign::prototype().0;
    let district = campaign
        .districts()
        .iter()
        .find(|d| campaign.incident(d.id).is_some())
        .unwrap()
        .id;
    let mut plan = campaign.launch(district).unwrap();
    plan.stoker = Some(StokerIntel::Catalogued);
    plan.large_stoker = true;
    use sim::sites::Building;
    plan.task = sim::objectives::Task::Combat;
    for location in Building::all().flat_map(Building::locations) {
        plan.location = location;
        let s = plan.start();
        let b = s.battle().unwrap();
        let large = b
            .units()
            .find(|u| matches!(u.kind(), UnitKind::Stoker(_)))
            .unwrap();
        assert_eq!(large.footprint(), Footprint::Square);
        for p in large.cells() {
            assert!(sim::path::is_standable(s.grid(), p));
            assert_eq!(b.units().filter(|other| other.occupies(p)).count(), 1);
            assert!(!b.crowd().present().iter().any(|c| c.pos() == p));
        }
    }
}
