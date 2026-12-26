use super::*;
use crate::{
    battle::{Command, PERSON_DAMAGE, Side, Unit},
    city::{Campaign, CityError, MissionPlan, Supply},
    grid::{GridPos, MapPart, Material, PartKind, TileGridBuilder},
    ranged::{self, CARBINE},
    replay::{self, SimState, apply_with_roll, state_hash},
    results::mission_report,
};

const LEAD: UnitId = UnitId(1);
const MEDIC: UnitId = UnitId(2);
const ENEMY: UnitId = UnitId(10);
const PLATE: crate::equipment::Item =
    crate::equipment::Item::Armour(crate::equipment::Armour::Plate);
fn at(x: u16, y: u16) -> GridPos {
    GridPos { x, y, z: 0 }
}
fn launch(c: &mut Campaign) -> MissionPlan {
    let d = c
        .districts()
        .iter()
        .find(|d| c.incident(d.id).is_some())
        .unwrap()
        .id;
    c.launch(d).unwrap()
}

#[test]
fn regular_names_are_distinct_until_repeats_get_service_numbers() {
    let mut names = std::collections::BTreeSet::from(FOUNDERS);
    for n in 1..=48 {
        let id = SoldierId(n);
        assert!(names.insert(id.given_name()), "duplicate name at file {n}");
        assert_eq!(id.name(), id.given_name());
        let repeated = SoldierId(n + 48);
        assert_eq!(repeated.given_name(), id.given_name());
        assert_eq!(repeated.name(), format!("{} {}", id.given_name(), n + 48));
    }
    assert_eq!(SoldierId(13).name(), "Anja");
    assert_eq!(SoldierId(49).name(), "Mara 49");
}

#[test]
fn ordinary_dispatch_grows_from_four_to_six_without_changing_old_assignments() {
    let (mut c, _) = Campaign::prototype();
    let four = launch(&mut c.clone());
    assert_eq!(four.lineup.unwrap().members().count(), 4);
    let fifth = c.recruit().unwrap();
    assert_eq!(fifth.id, SoldierId(5));
    let five = launch(&mut c.clone());
    assert_eq!(five.lineup.unwrap().members().count(), 5);
    let state = five.start();
    let battle = state.battle().unwrap();
    assert_eq!(battle.unit(UnitId(5)).unwrap().soldier(), Some(fifth));
    assert!(battle.unit(UnitId(6)).is_none());
    let sixth = c.recruit().unwrap();
    assert_eq!(sixth.id, SoldierId(6));
    let six = launch(&mut c.clone());
    assert_eq!(six.lineup.unwrap().at(UnitId(6)), Some(sixth));
    let mut old = four;
    old.lineup = (four.lineup.map(Lineup::pre_loadouts)).and_then(Lineup::pre_fieldcraft);
    old.issue = None;
    old.crew = None;
    old.salvage = false;
    old.spread = false;
    old.goods = false;
    old.breach = false;
    old.borer = false;
    old.husk = false;
    assert_eq!(c.clone().launch_pre_selection(four.district).unwrap(), old);
    assert_eq!(
        c.clone()
            .launch_pre_proficiency(four.district)
            .unwrap()
            .lineup
            .unwrap()
            .members()
            .count(),
        4
    );
    let before = c.clone();
    assert_eq!(
        c.launch_with_squad(four.district, &[1, 2, 3, 4, 5, 6, 1].map(SoldierId)),
        Err(CityError::WrongSquad)
    );
    assert_eq!(c, before);
    let small = c
        .launch_with_squad(four.district, &[1, 2, 3, 4].map(SoldierId))
        .unwrap();
    assert_eq!(state_hash(&small.start()), state_hash(&four.start()));
}

// The same deployment and report path as a campaign, on a tiny deterministic floor.
fn field(plan: MissionPlan) -> SimState {
    field_against(plan, Unit::new(ENEMY, Side::Enemy, at(2, 1), 8, 10))
}
fn field_against(plan: MissionPlan, enemy: Unit) -> SimState {
    let mut grid = TileGridBuilder::new(6, 6, 1);
    for x in 0..6 {
        for y in 0..6 {
            grid.place(
                at(x, y),
                MapPart {
                    kind: PartKind::Floor,
                    material: Material::Concrete,
                    owner: None,
                    value: 0,
                    hp: 1,
                    embedded: None,
                },
            );
        }
    }
    let mut b = Battle::new(vec![
        Unit::new(LEAD, Side::Squad, at(1, 1), PERSON_DAMAGE, 8).with_weapon(CARBINE),
        Unit::new(MEDIC, Side::Squad, at(1, 2), 10, 9).with_weapon(CARBINE),
        Unit::new(UnitId(3), Side::Squad, at(4, 4), 10, 6),
        Unit::new(UnitId(4), Side::Squad, at(5, 4), 10, 5),
        enemy,
    ]);
    // Keep the old issue, so a hit and a kill cost the same as before armour.
    b.deploy(plan.lineup.unwrap().pre_loadouts());
    SimState::mission(grid.build(), 42, b, 0)
}
fn send(s: &mut SimState, c: Command) {
    apply_with_roll(s, &replay::Command::Battle(c), Some(true)).unwrap();
}
fn fall(s: &mut SimState) {
    send(
        s,
        Command::Attack {
            unit: ENEMY,
            target: LEAD,
        },
    )
}
fn pass_to_round(s: &mut SimState, round: u32) {
    for _ in 0..50 {
        if s.battle().unwrap().round_number() >= round {
            return;
        }
        send(s, Command::EndTurn);
    }
    assert_eq!(s.battle().unwrap().round_number(), round);
}
#[test]
fn adjacent_rescue_costs_two_and_wakes_after_three_skips() {
    let (mut c, _) = Campaign::prototype();
    let mut s = field(launch(&mut c));
    fall(&mut s);
    assert!(!s.battle().unwrap().grid_free(at(1, 1)));
    assert_eq!(s.battle().unwrap().living(Side::Squad), 3);
    send(&mut s, Command::EndTurn);
    let save = Command::Stabilise {
        unit: MEDIC,
        target: LEAD,
    };
    send(&mut s, save);
    let b = s.battle().unwrap();
    assert_eq!(b.ap(MEDIC), 2);
    assert_eq!(b.unit(LEAD).unwrap().down(), Some(Down::Unconscious(3)));
    assert!(b.check(s.grid(), save).is_err());
    for round in 2..=4 {
        pass_to_round(&mut s, round);
        let b = s.battle().unwrap();
        let u = b.unit(LEAD).unwrap();
        assert_eq!(b.ap(LEAD), 0);
        assert_eq!(u.hp(), u16::from(round == 4));
        assert_eq!(
            u.down(),
            (round < 4).then_some(Down::Unconscious((4 - round) as u8))
        );
        assert!(u.was_downed());
    }
}
#[test]
fn bleeding_expires_and_a_second_hit_is_fatal() {
    let (mut c, _) = Campaign::prototype();
    let mut s = field(launch(&mut c));
    fall(&mut s);
    let mut again = s.clone();
    fall(&mut again);
    assert!(again.battle().unwrap().unit(LEAD).is_none());
    pass_to_round(&mut s, 3);
    assert_eq!(
        s.battle().unwrap().unit(LEAD).unwrap().down(),
        Some(Down::Bleeding(1))
    );
    pass_to_round(&mut s, 4);
    assert!(s.battle().unwrap().unit(LEAD).is_none());
}
#[test]
fn debrief_recovers_agents_promotes_reserves_and_applies_real_hits_once() {
    let (mut c, _) = Campaign::prototype();
    let reserve = c.recruit().unwrap();
    let district = launch(&mut c.clone()).district;
    let plan = c
        .launch_with_squad(district, &[1, 2, 3, 4].map(SoldierId))
        .unwrap();
    let mut s = field(plan);
    fall(&mut s);
    send(&mut s, Command::EndTurn);
    for _ in 0..2 {
        send(
            &mut s,
            Command::Shoot {
                unit: MEDIC,
                target: ENEMY,
            },
        )
    }
    let b = s.battle().unwrap();
    assert_eq!(b.outcome(), Some(Outcome::SquadWon));
    assert_eq!(b.unit(MEDIC).unwrap().soldier().unwrap().aim, 0);
    let report = mission_report(&s, plan.context);
    // Victory alone recovered the patient. The adjacent agent didn't intervene.
    assert!(report.assistance.is_empty());
    let mut wrong = report.clone();
    wrong.soldiers.swap(0, 1);
    assert_eq!(c.debrief(&wrong), Err(CityError::WrongSquad));
    c.debrief(&report).unwrap();
    assert_eq!(c.debrief(&report), Err(CityError::NoMission));
    let next = launch(&mut c.clone());
    let lineup = next.lineup.unwrap();
    assert_eq!(lineup.at(UnitId(4)), Some(reserve));
    let veteran = lineup.at(LEAD).unwrap();
    assert_eq!(
        (veteran.id, veteran.aim, veteran.toughness),
        (SoldierId(2), 1, 1)
    );
    let state = next.start();
    let b = state.battle().unwrap();
    let agent = b.unit(LEAD).unwrap();
    let target = b.units().find(|u| u.side() == Side::Enemy).unwrap();
    assert_eq!(agent.hp(), 11);
    let (_, mods) =
        ranged::shot_details(state.grid(), agent, target, ranged::ShotMode::Standard).unwrap();
    assert_eq!(mods.aim, 1);
    assert_eq!(state_hash(&state), state_hash(&next.start()));
    assert_ne!(
        state_hash(&state),
        state_hash(
            &MissionPlan {
                lineup: None,
                ..next
            }
            .start()
        )
    );
    c.wait().unwrap();
    assert_eq!(c.roster().lineup(c.day()).unwrap().at(LEAD), Some(veteran));
    c.wait().unwrap();
    let back = c.roster().lineup(c.day()).unwrap().at(LEAD).unwrap();
    assert_eq!((back.id, back.toughness), (SoldierId(1), 1));
}

#[test]
fn losing_the_squad_requires_new_people_and_never_reuses_an_identity() {
    let (mut c, _) = Campaign::prototype();
    c.equip(SoldierId(1), PLATE).unwrap();
    assert_eq!(c.supply(PLATE), Supply::Limited { free: 0, owned: 1 });
    let plan = launch(&mut c);
    assert_eq!(c.recruit(), Err(CityError::MissionUnderway));
    let mut s = plan.start();
    for _ in 0..150 {
        let b = s.battle().unwrap();
        if b.outcome().is_some() {
            break;
        }
        let id = b.active().unwrap();
        if b.unit(id).unwrap().side() == Side::Squad {
            send(&mut s, Command::Ignite { unit: id });
        }
        send(&mut s, Command::EndTurn);
    }
    let r = mission_report(&s, plan.context);
    assert_eq!(r.outcome, Some(Outcome::EnemyWon));
    c.debrief(&r).unwrap();
    assert_eq!(c.roster().losses(), 4);
    assert_eq!(c.memorial().count(), 4);
    assert_eq!(
        c.supply(PLATE),
        Supply::Limited { free: 1, owned: 1 },
        "the dead leave their gear"
    );
    let d = c
        .districts()
        .iter()
        .find(|d| c.incident(d.id).is_some())
        .unwrap()
        .id;
    let before = c.clone();
    assert_eq!(c.launch(d), Err(CityError::NoReadySoldiers));
    assert_eq!(c, before);
    let hire = c.recruit().unwrap();
    assert!(hire.id.0 > 4);
    assert!(c.memorial().all(|loss| loss.agent != hire.id));
    assert_eq!(c.funding(), before.funding() - 40);
    let start = launch(&mut c).start();
    let b = start.battle().unwrap();
    assert_eq!(b.living(Side::Squad), 1);
    assert_eq!(b.unit(LEAD).unwrap().soldier(), Some(hire));
    assert!(b.queue_ids().all(|id| b.unit(id).is_some()));
}

#[test]
fn aim_credit_and_stat_caps_hold_across_missions() {
    let s = Soldier::green(1).veteran(1, false);
    assert_eq!((s.aim, s.credit), (0, 1));
    let s = s.veteran(1, false);
    assert_eq!((s.aim, s.credit), (1, 0));
    assert_eq!(s.veteran(42, false).aim, 5);
    let s = (0..40).fold(s, |s, _| s.veteran(8, false));
    assert_eq!((s.aim, s.toughness), (30, 10));
    let (mut c, _) = Campaign::prototype();
    c.recruit().unwrap();
    c.recruit().unwrap();
    let full = c.clone();
    assert_eq!(c.recruit(), Err(CityError::RosterFull));
    assert_eq!(c, full);
}

#[test]
fn missed_shots_and_melee_give_no_aim_credit() {
    let (mut c, _) = Campaign::prototype();
    let plan = launch(&mut c);
    let mut s = field(plan);
    send(&mut s, Command::EndTurn);
    apply_with_roll(
        &mut s,
        &replay::Command::Battle(Command::Shoot {
            unit: MEDIC,
            target: ENEMY,
        }),
        Some(false),
    )
    .unwrap();
    send(
        &mut s,
        Command::Attack {
            unit: MEDIC,
            target: ENEMY,
        },
    );
    assert_eq!(s.battle().unwrap().unit(MEDIC).unwrap().hits(), 0);
    assert!(mission_report(&s, plan.context).soldiers.is_empty());
}

#[test]
fn a_shot_that_armour_stops_still_gives_aim_credit() {
    use crate::equipment::{Armour, Loadout, PLATE_POINTS};
    let (mut c, _) = Campaign::prototype();
    let plan = launch(&mut c);
    let plated = Loadout {
        armour: Armour::Plate,
        ..Loadout::default()
    };
    let enemy = Unit::new(ENEMY, Side::Enemy, at(2, 1), 8, 10).with_loadout(plated);
    let mut s = field_against(plan, enemy);
    send(&mut s, Command::EndTurn);
    send(
        &mut s,
        Command::Shoot {
            unit: MEDIC,
            target: ENEMY,
        },
    );
    let b = s.battle().unwrap();
    let enemy = b.unit(ENEMY).unwrap();
    assert_eq!(
        (enemy.hp(), enemy.armour()),
        (8, PLATE_POINTS - CARBINE.damage)
    );
    assert_eq!(b.unit(MEDIC).unwrap().hits(), 1);
}

#[test]
fn losing_every_standing_agent_ends_combat_before_the_timer_expires() {
    let (mut c, _) = Campaign::prototype();
    let mut plan = launch(&mut c);
    let first = plan.lineup.unwrap().at(LEAD);
    plan.lineup = Lineup::checked([first, None, None, None]);
    let mut s = field(plan);
    fall(&mut s);
    assert_eq!(s.battle().unwrap().outcome(), Some(Outcome::EnemyWon));
    assert!(crate::fog::squad_view(s.grid(), s.battle().unwrap()).is_empty());
    assert_eq!(mission_report(&s, plan.context).soldiers[0].after(), None);
}

#[test]
fn quick_and_guard_train_independently_at_debrief_and_follow_the_person() {
    use ranged::ShotMode;
    let (mut c, _) = Campaign::prototype();
    let plan = launch(&mut c);
    let mut s = field(plan);
    fall(&mut s);
    send(&mut s, Command::EndTurn);
    send(
        &mut s,
        Command::QuickShot {
            unit: MEDIC,
            target: ENEMY,
        },
    );
    send(&mut s, Command::Watch { unit: MEDIC });
    pass_to_round(&mut s, 2);
    send(
        &mut s,
        Command::Move {
            unit: ENEMY,
            to: at(3, 1),
        },
    );
    let person = s.battle().unwrap().unit(MEDIC).unwrap().soldier().unwrap();
    assert_eq!(person.proficiency, Proficiency::default());
    let report = mission_report(&s, plan.context);
    let gains = Proficiency {
        quick: 1,
        aimed: 0,
        guard: 1,
    };
    assert_eq!(report.soldiers[1].after().unwrap().proficiency, gains);
    assert_eq!(c.roster().members()[1].soldier, person);
    c.debrief(&report).unwrap();
    assert_eq!(c.debrief(&report), Err(CityError::NoMission));
    let next = launch(&mut c);
    let veteran = next.lineup.unwrap().at(LEAD).unwrap();
    assert_eq!(
        (veteran.id, veteran.aim, veteran.proficiency),
        (person.id, 1, gains)
    );
    assert_eq!(person.knacks, Knacks::default());
    assert_eq!(
        veteran.knacks,
        Knacks::checked([1, 1, 0, 0, 0, 0, 0]).unwrap()
    );
    let mut next = field(next);
    send(&mut next, Command::EndTurn);
    send(&mut next, Command::EndTurn);
    send(&mut next, Command::Watch { unit: LEAD });
    pass_to_round(&mut next, 2);
    let b = next.battle().unwrap();
    let actor = b.unit(LEAD).unwrap();
    let target = b.unit(ENEMY).unwrap();
    for (mode, chance) in [
        (ShotMode::Quick, 57),
        (ShotMode::Standard, 76),
        (ShotMode::Aimed, 91),
    ] {
        let (p, _) = ranged::shot_details(next.grid(), actor, target, mode).unwrap();
        assert_eq!(p.chance, chance);
    }
    assert_eq!(
        ranged::reaction(next.grid(), actor, target).unwrap().chance,
        62
    );
}

#[test]
fn aimed_improves_only_its_own_mode_and_respects_both_caps() {
    let (mut c, _) = Campaign::prototype();
    let plan = launch(&mut c);
    let mut s = field(plan);
    for round in 1..=2 {
        pass_to_round(&mut s, round);
        send(&mut s, Command::EndTurn);
        send(
            &mut s,
            Command::AimedShot {
                unit: MEDIC,
                target: ENEMY,
            },
        );
    }
    let report = mission_report(&s, plan.context);
    let mut veteran = report.soldiers[1].after().unwrap();
    assert_eq!(
        veteran.proficiency,
        Proficiency {
            aimed: 2,
            ..Default::default()
        }
    );
    let many = Proficiency {
        aimed: 50,
        quick: 50,
        guard: 50,
    };
    veteran = Service::returned_with_practice(veteran, 8, false, many)
        .after()
        .unwrap();
    assert_eq!(
        veteran.proficiency,
        Proficiency {
            aimed: 4,
            quick: 2,
            guard: 2
        }
    );
    for _ in 0..10 {
        veteran = Service::returned_with_practice(veteran, 8, false, many)
            .after()
            .unwrap();
    }
    assert_eq!(
        veteran.proficiency,
        Proficiency {
            quick: 10,
            aimed: 10,
            guard: 10
        }
    );
    veteran.proficiency.quick += 1;
    assert!(Lineup::checked([Some(veteran), None, None, None]).is_none());
}

#[test]
fn a_stray_enemy_hit_only_trains_general_aim() {
    let (mut c, _) = Campaign::prototype();
    let plan = launch(&mut c);
    let mut b = Battle::new(vec![
        Unit::new(LEAD, Side::Squad, at(1, 5), 10, 10).with_weapon(CARBINE),
        Unit::new(ENEMY, Side::Enemy, at(5, 5), 12, 5),
        Unit::new(UnitId(11), Side::Enemy, at(6, 5), 12, 4),
    ]);
    b.deploy(Lineup::checked([plan.lineup.unwrap().at(LEAD)]).unwrap());
    let mut s = SimState::mission(crate::prototype_map::prototype_map(), 4, b, 0);
    let order = replay::Command::Battle(Command::QuickShot {
        unit: LEAD,
        target: ENEMY,
    });
    let events = crate::events::apply_with_events(&mut s, &order).unwrap();
    assert!(matches!(
        events.last(),
        Some(crate::events::Event::StrayUnit {
            target: UnitId(11),
            ..
        })
    ));
    let actor = s.battle().unwrap().unit(LEAD).unwrap();
    assert_eq!(actor.hits(), 1);
    assert_eq!(actor.practice(), Proficiency::default());
    assert_eq!(actor.pending_knacks(), Knacks::default());
}

#[test]
fn old_staffed_missions_do_not_grant_retroactive_practice() {
    let (mut c, _) = Campaign::prototype();
    let plan = launch(&mut c.clone());
    let old = c.launch_pre_proficiency(plan.district).unwrap();
    assert_ne!(state_hash(&old.start()), state_hash(&plan.start()));
    let mut s = field(old);
    send(&mut s, Command::EndTurn);
    for _ in 0..2 {
        send(
            &mut s,
            Command::QuickShot {
                unit: MEDIC,
                target: ENEMY,
            },
        );
    }
    c.debrief(&mission_report(&s, old.context)).unwrap();
    let agent = c.roster().members()[1].soldier;
    assert_eq!(agent.aim, 1);
    assert_eq!(agent.proficiency, Proficiency::default());
    assert!(launch(&mut c).lineup.unwrap().tracks_proficiency());
}

#[test]
fn a_single_mode_point_changes_the_matching_seeded_roll() {
    use crate::events::{Event, apply_with_events};
    // Each seed's first draw is exactly the untrained chance. Equality misses.
    for (seed, roll, shot) in [
        (
            60,
            55,
            Command::QuickShot {
                unit: LEAD,
                target: ENEMY,
            },
        ),
        (
            68,
            90,
            Command::AimedShot {
                unit: LEAD,
                target: ENEMY,
            },
        ),
        (43, 60, Command::Watch { unit: LEAD }),
    ] {
        assert_eq!(replay::Rng::new(seed).next_u64() % 100, roll);
        for points in [0, 1] {
            let mut soldier = Soldier::green(1);
            soldier.proficiency = Proficiency {
                quick: points,
                aimed: points,
                guard: points,
            };
            let mut b = Battle::new(vec![
                Unit::new(LEAD, Side::Squad, at(1, 5), 10, 10).with_weapon(CARBINE),
                Unit::new(ENEMY, Side::Enemy, at(5, 5), 12, 5),
            ]);
            b.deploy(Lineup::checked([Some(soldier), None, None, None]).unwrap());
            let mut state = SimState::mission(crate::prototype_map::prototype_map(), seed, b, 0);
            let mut events = apply_with_events(&mut state, &replay::Command::Battle(shot)).unwrap();
            if matches!(shot, Command::Watch { .. }) {
                let step = replay::Command::Battle(Command::Move {
                    unit: ENEMY,
                    to: at(4, 5),
                });
                events = apply_with_events(&mut state, &step).unwrap();
                assert!(
                    events.iter().any(
                        |e| matches!(e, Event::Reaction {chance, ..} if *chance == 60 + points)
                    )
                );
            }
            assert_eq!(
                events
                    .iter()
                    .any(|e| matches!(e, Event::Hit { target: ENEMY, .. })),
                points == 1
            );
        }
    }
}

#[test]
fn senate_aid_after_a_wipe_costs_standing_and_the_next_win() {
    use crate::{city::CityEvent, sites::SENATE};
    let (mut c, _) = Campaign::prototype();
    let plan = launch(&mut c);
    let mut r = mission_report(&plan.start(), plan.context);
    r.outcome = Some(Outcome::EnemyWon);
    r.cover_up_cost = 250;
    r.soldiers = plan
        .lineup
        .unwrap()
        .members()
        .map(|before| Service {
            joint: None,
            before,
            after: None,
            wounded: false,
        })
        .collect();
    c.debrief(&r).unwrap();
    assert!(c.aid_available());
    let before = (c.standing(SENATE), c.funding());
    let rookie = c.recruit().unwrap();
    assert_eq!((c.standing(SENATE), c.funding()), (before.0 - 3, before.1));
    assert!(!c.aid_available() && c.aid_due());
    assert_eq!(c.recruit(), Err(CityError::InsufficientFunds));
    for (outcome, paid, due) in [
        (Outcome::EnemyWon, 0, true),
        (Outcome::SquadWon, 0, false),
        (Outcome::SquadWon, 20, false),
    ] {
        let p = launch(&mut c);
        assert_eq!(p.lineup.unwrap().at(LEAD).unwrap().id, rookie.id);
        let mut report = mission_report(&p.start(), p.context);
        report.outcome = Some(outcome);
        report.soldiers = p
            .lineup
            .unwrap()
            .members()
            .map(|s| Service::returned(s, 0, false))
            .collect();
        let events = c.debrief(&report).unwrap();
        assert!(
            events
                .iter()
                .any(|e| matches!(e,CityEvent::MissionDebriefed{payment,..} if *payment==paid))
        );
        assert_eq!(c.aid_due(), due);
    }
}

#[test]
fn endurance_uses_one_turn_and_one_credit_per_return() {
    use crate::{ap::Endurance, fog::Facing};
    let mut veteran = Soldier::green(1);
    veteran.knacks.veteran = true;
    let mut grid = TileGridBuilder::new(4, 4, 1).build();
    let turn = Command::Turn {
        unit: LEAD,
        facing: Facing::East,
    };
    let start = |agent: Soldier, legacy: bool| {
        let lineup = Lineup::checked([Some(agent)]).unwrap();
        let mut b = Battle::new(vec![
            Unit::new(LEAD, Side::Squad, at(1, 1), 10, 9),
            Unit::new(ENEMY, Side::Enemy, at(2, 1), 1, 2),
        ]);
        b.deploy(if legacy {
            lineup.pre_veterans().unwrap()
        } else {
            lineup
        });
        b
    };
    let done = |b: &Battle| b.unit(LEAD).unwrap().trained_endurance();
    for (agent, legacy) in [(Soldier::green(1), false), (veteran, true)] {
        let mut b = start(agent, legacy);
        for _ in 0..2 {
            b.apply(&mut grid, Command::EndTurn).unwrap();
        }
        for _ in 0..12 {
            b.apply(&mut grid, turn).unwrap();
        }
        assert!(!done(&b));
    }
    for n in 0..=Endurance::COMPLETE {
        let mut b = start(veteran, false);
        assert_eq!(b.ap(LEAD), if n == 11 { 5 } else { 4 });
        // Exactly four is insufficient. Spending on a later turn starts at zero.
        for _ in 0..8 {
            b.apply(&mut grid, turn).unwrap();
        }
        assert!(!done(&b));
        if n < 11 {
            assert!(b.apply(&mut grid, turn).is_err());
        }
        for _ in 0..4 {
            b.apply(&mut grid, Command::EndTurn).unwrap();
        }
        assert_eq!(b.ap(LEAD), veteran.endurance.cap());
        for attempt in 0..2 {
            for _ in 0..8 {
                b.apply(&mut grid, turn).unwrap();
            }
            assert_eq!(done(&b), attempt == 1 && n < 11);
            b.apply(&mut grid, Command::Delay { unit: LEAD }).unwrap();
            b.apply(&mut grid, Command::EndTurn).unwrap();
            b.apply(&mut grid, turn).unwrap();
            assert_eq!(done(&b), n < 3 || (attempt == 1 && n < 11));
            for _ in 0..2 {
                b.apply(&mut grid, turn).unwrap();
            }
            assert_eq!(done(&b), n < 3 || (attempt == 1 && n < 11));
            b.apply(&mut grid, turn).unwrap();
            assert_eq!(done(&b), n < 11);
            assert_eq!(b.unit(LEAD).unwrap().endurance(), veteran.endurance);
            // The delayed agent is last, then acts first on each fresh round.
            for _ in 0..3 {
                b.apply(&mut grid, Command::EndTurn).unwrap();
            }
        }
        assert!(report(&b).is_empty());
        b.apply(
            &mut grid,
            Command::Attack {
                unit: LEAD,
                target: ENEMY,
            },
        )
        .unwrap();
        veteran = report(&b)[0].after().unwrap();
        assert_eq!(veteran.endurance.returns(), (n + 1).min(11));
    }
    let mut rookie = Soldier::green(1);
    rookie.endurance = veteran.endurance;
    assert!(Lineup::checked([Some(rookie)]).is_none());
}

mod fieldcraft;
mod knack_cases;
mod streetcraft;

#[test]
fn reflex_can_change_the_opening_actor_without_creating_extra_ap() {
    let roster = Roster::default();
    let recruit = (1..=128)
        .filter_map(|day| roster.candidate(day))
        .find(|s| s.reflex == 1)
        .unwrap();
    let mut battle = Battle::new(vec![
        Unit::new(LEAD, Side::Squad, at(1, 1), 10, 9),
        Unit::new(ENEMY, Side::Enemy, at(2, 1), 8, 10),
    ]);
    let opening_ap = battle.ap(ENEMY);
    assert!(opening_ap > 0);
    battle.deploy(Lineup::checked([Some(recruit), None, None, None]).unwrap());
    assert_eq!(battle.unit(LEAD).unwrap().initiative(), 10);
    assert_eq!(battle.active(), Some(LEAD));
    assert_eq!((battle.ap(LEAD), battle.ap(ENEMY)), (opening_ap, 0));
    let invalid = Soldier {
        reflex: REFLEX_CAP + 1,
        ..recruit
    };
    assert!(Lineup::checked([Some(invalid), None, None, None]).is_none());
}

#[test]
fn guard_hits_and_melee_misses_train_reflex_and_other_deeds_do_not() {
    let (mut c, _) = Campaign::prototype();
    let plan = launch(&mut c);
    let count = |s: &SimState, id| s.battle().unwrap().unit(id).unwrap().reflexes();
    let miss = |s: &mut SimState| {
        let order = Command::Attack {
            unit: ENEMY,
            target: LEAD,
        };
        apply_with_roll(s, &replay::Command::Battle(order), Some(false)).unwrap();
    };
    // An enemy that swings and misses teaches its target, and nobody else.
    let mut s = field(plan);
    miss(&mut s);
    assert_eq!((count(&s, LEAD), count(&s, MEDIC)), (1, 0));

    // A shot on the agent's own turn teaches nothing. A Guard hit does.
    let mut s = field(plan);
    send(&mut s, Command::EndTurn);
    send(
        &mut s,
        Command::QuickShot {
            unit: MEDIC,
            target: ENEMY,
        },
    );
    assert_eq!(count(&s, MEDIC), 0);
    send(&mut s, Command::Watch { unit: MEDIC });
    pass_to_round(&mut s, 2);
    send(
        &mut s,
        Command::Move {
            unit: ENEMY,
            to: at(3, 1),
        },
    );
    assert_eq!(count(&s, MEDIC), 1);

    // The credit waits for the next mission. Attempts from before this rule count nothing.
    c.debrief(&mission_report(&s, plan.context)).unwrap();
    let kept = c.roster().members()[1].soldier;
    assert_eq!((kept.reflex, kept.reflex_credit), (0, 1));
    let old = MissionPlan {
        lineup: plan.lineup.and_then(Lineup::pre_reflexes),
        ..plan
    };
    let mut s = field(old);
    miss(&mut s);
    assert_eq!(count(&s, LEAD), 0);
}

#[test]
fn reflex_takes_three_deeds_a_point_one_point_a_mission_and_three_in_all() {
    let stat = |s: Soldier| (s.reflex, s.reflex_credit);
    let green = Soldier::green(1);
    assert_eq!(stat(green.quickened(2, false)), (0, 2));
    assert_eq!(stat(green.quickened(2, false).quickened(0, false)), (0, 2));
    assert_eq!(stat(green.quickened(2, false).quickened(1, false)), (1, 0));
    assert_eq!(stat(green.quickened(50, false)), (REFLEX_PER_MISSION, 0));
    // Training doctrine doubles deeds below half the cap, so up to 1.
    assert_eq!(stat(green.quickened(1, true)), (0, 2));
    assert_eq!(stat(green.quickened(2, true)), (1, 0));
    let mut veteran = green;
    for _ in 0..2 {
        veteran = veteran.quickened(3, false);
    }
    assert_eq!(stat(veteran.quickened(2, true)), (2, 2));
    for _ in 0..5 {
        veteran = veteran.quickened(50, true);
    }
    assert_eq!(stat(veteran), (REFLEX_CAP, 0));
    veteran.reflex_credit = REFLEXES_PER_POINT;
    assert!(Lineup::checked([Some(veteran)]).is_none());
}

/// Ties go to the squad, so 5 + 3 = 8 is enough and 4 + 3 = 7 is not (ADR 0029).
#[test]
fn a_sixth_agent_at_the_reflex_cap_still_acts_after_the_fastest_enemy() {
    let (mut c, _) = Campaign::prototype();
    c.recruit().unwrap();
    c.recruit().unwrap();
    let mut plan = launch(&mut c);
    let quick = |s: Soldier| Soldier {
        reflex: REFLEX_CAP,
        ..s
    };
    plan.lineup = Lineup::checked(plan.lineup.unwrap().slots.map(|s| s.map(quick)));
    let state = plan.start();
    let b = state.battle().unwrap();
    let fastest = b.units().filter(|u| u.side() == Side::Enemy);
    let fastest = fastest.map(Unit::initiative).max().unwrap();
    let seats = (1..=6).map(|n| b.unit(UnitId(n)).unwrap().initiative());
    assert_eq!(fastest, 8);
    assert_eq!(seats.collect::<Vec<_>>(), [12, 11, 10, 9, 8, 7]);
}

#[test]
fn shared_rescue_uses_permanent_ids_and_a_volunteer_waits_for_recovery() {
    use crate::{
        city::{Helped, ServiceEvent},
        results::Assistance,
    };
    let (mut c, _) = Campaign::prototype();
    let rin = c.recruit().unwrap().id;
    let district = launch(&mut c.clone()).district;
    let (sol, mara) = (SoldierId(4), SoldierId(1));
    // Slot one is Sol. Slot two is a new hire, already able to earn trust.
    let plan = c.launch_with_squad(district, &[sol, rin, mara]).unwrap();
    let mut s = field(plan);
    fall(&mut s);
    send(&mut s, Command::EndTurn);
    let order = Command::Stabilise {
        unit: MEDIC,
        target: LEAD,
    };
    let mut declined = s.clone();
    assert!(
        replay::apply(
            &mut declined,
            &replay::Command::Battle(Command::Stabilise {
                unit: MEDIC,
                target: UnitId(3)
            })
        )
        .is_err()
    );
    assert!(declined.battle().unwrap().stabilisations.is_empty());
    send(&mut s, order);
    assert_ne!(state_hash(&s), replay::pre_assistance_state_hash(&s));
    assert!(replay::apply(&mut s, &replay::Command::Battle(order)).is_err());
    assert!(mission_report(&s, plan.context).assistance.is_empty());
    assert!(c.volunteer(c.reference(rin)).is_none());
    for round in 2..=3 {
        send(
            &mut s,
            Command::Shoot {
                unit: MEDIC,
                target: ENEMY,
            },
        );
        if s.battle().unwrap().outcome().is_some() {
            break;
        }
        pass_to_round(&mut s, round);
        send(&mut s, Command::EndTurn);
    }
    let report = mission_report(&s, plan.context);
    assert_eq!(
        report.assistance,
        [Assistance::Stabilised {
            helper: rin,
            patient: sol
        }]
    );
    let before = c.clone();
    for action in [
        Assistance::Stabilised {
            helper: SoldierId(2),
            patient: sol,
        },
        Assistance::Stabilised {
            helper: rin,
            patient: rin,
        },
        report.assistance[0],
    ] {
        let mut invalid = report.clone();
        invalid.assistance.push(action);
        assert_eq!(c.debrief(&invalid), Err(CityError::WrongSquad));
        assert_eq!(c, before);
    }
    c.debrief(&report).unwrap();
    assert_eq!(c.debrief(&report), Err(CityError::NoMission));
    assert_eq!(
        c.commendations(rin),
        [crate::city::Commendation {
            distinction: crate::city::Distinction::Lifesaver(Helped::Colleague(sol)),
            day: before.day(),
            site: plan.location,
        }]
    );
    assert!(c.commendations(sol).is_empty());
    let memory = c.history(sol).next_back().unwrap();
    assert_eq!(Some(memory), c.history(rin).next_back());
    assert!(matches!(memory.event, ServiceEvent::Help {
        helped: Helped::Colleague(id), earned_trust: true, ..
    } if id == sol));
    assert_eq!(c.history(mara).count(), 2);
    assert_eq!(
        report.soldiers[1]
            .after()
            .unwrap()
            .knacks
            .count(Knack::Medic),
        1
    );
    for _ in 0..RECOVERY_DAYS {
        assert!(c.volunteer(c.reference(rin)).is_none());
        c.wait().unwrap();
    }
    assert_eq!(c.volunteer(c.reference(rin)).unwrap().agent, sol);
    assert!(c.volunteer(c.reference(sol)).is_none());
}

#[test]
fn later_death_preserves_the_intervention_without_creating_trust() {
    use crate::city::ServiceEvent;
    let (mut c, _) = Campaign::prototype();
    let plan = launch(&mut c);
    let mut s = field(plan);
    fall(&mut s);
    send(&mut s, Command::EndTurn);
    send(
        &mut s,
        Command::Stabilise {
            unit: MEDIC,
            target: LEAD,
        },
    );
    pass_to_round(&mut s, 2);
    fall(&mut s);
    send(&mut s, Command::EndTurn);
    for _ in 0..2 {
        send(
            &mut s,
            Command::Shoot {
                unit: MEDIC,
                target: ENEMY,
            },
        );
    }
    c.debrief(&mission_report(&s, plan.context)).unwrap();
    let patient = SoldierId(1);
    assert_eq!(c.memorial().next().unwrap().agent, patient);
    assert!(matches!(
        c.history(patient).next_back().unwrap().event,
        ServiceEvent::Help {
            earned_trust: false,
            ..
        }
    ));
    assert!(c.volunteer(c.reference(SoldierId(2))).is_none());
    assert!(c.commendations(SoldierId(2)).is_empty());
}

#[test]
fn missing_agent_can_be_carried_home_in_the_same_district_with_their_original_identity() {
    use crate::battle::withdrawal::{Fate, SURVIVOR};
    let (mut c, _) = Campaign::prototype();
    c.equip(SoldierId(1), PLATE).unwrap();
    let first = launch(&mut c);
    let lost = first.lineup.unwrap().at(LEAD).unwrap();
    let mut s = c.start_operation(first);
    send(&mut s, Command::Abandon { unit: LEAD });
    let report = mission_report(&s, first.context);
    c.debrief(&report).unwrap();
    assert_eq!(c.roster().losses(), 0);
    assert_eq!(c.roster().missing().len(), STARTING_AGENTS);
    // Nobody carried the plate out, so the stores lost it (ADR 0024).
    assert_eq!(c.supply(PLATE), Supply::Limited { free: 0, owned: 0 });
    assert_eq!(c.memorial().count(), 0);
    assert_eq!(c.roster().recovery_target(first.district), Some(lost.id));
    assert_eq!(
        c.roster()
            .recovery_target(DistrictId((first.district.0 + 1) % 4)),
        None
    );
    let hire = c.recruit().unwrap();
    for _ in 0..60 {
        if c.incident(first.district).is_some() {
            break;
        }
        c.wait().unwrap();
    }
    let plan = c.launch(first.district).unwrap();
    let mut s = c.start_operation(plan);
    let b = s.battle().unwrap();
    assert_eq!(b.survivor(), Some(lost.id));
    assert_eq!(b.unit(LEAD).unwrap().soldier(), Some(hire));
    assert!(!b.queue_ids().any(|id| id == SURVIVOR));
    let start = s.clone();
    let mut log = vec![];
    for _ in 0..400 {
        let b = s.battle().unwrap();
        if b.outcome().is_some() {
            break;
        }
        let g = s.grid();
        let from = b.unit(LEAD).unwrap().pos();
        let pick = Command::CarryAgent {
            unit: LEAD,
            target: SURVIVOR,
        };
        let order = if b.active() != Some(LEAD) {
            Command::EndTurn
        } else if b.check(g, pick).is_ok() {
            pick
        } else if b.carrying(LEAD) && g.is_exit(from) {
            Command::Extract { unit: LEAD }
        } else {
            let target = b.unit(SURVIVOR).unwrap().pos();
            let route = if !b.carrying(LEAD) {
                crate::path::find_path(g, from, target, |p| p != target && !b.grid_free(p))
            } else {
                g.exits()
                    .iter()
                    .filter_map(|&exit| crate::path::find_path(g, from, exit, |p| !b.grid_free(p)))
                    .min_by_key(|p| p.cost)
            }
            .unwrap();
            let step = Command::Move {
                unit: LEAD,
                to: route.steps[0],
            };
            if b.check(g, step).is_ok() {
                step
            } else {
                Command::EndTurn
            }
        };
        let cmd = replay::Command::Battle(order);
        replay::apply(&mut s, &cmd).unwrap();
        log.push(cmd);
    }
    assert_eq!(state_hash(&s), state_hash(&replay::replay(start, &log)));
    let report = mission_report(&s, plan.context);
    assert_eq!(
        report.field.as_ref().unwrap().survivor,
        Some((lost.id, Fate::Extracted))
    );
    let mut fake = report.clone();
    fake.field.as_mut().unwrap().survivor = Some((hire.id, Fate::Extracted));
    let old = c.clone();
    assert_eq!(c.debrief(&fake), Err(CityError::WrongSquad));
    assert_eq!(c, old);
    let day = c.day();
    c.debrief(&report).unwrap();
    assert_eq!(c.roster().missing().len(), STARTING_AGENTS - 1);
    assert_eq!(c.memorial().count(), 0);
    let event = c.history(lost.id).next_back().unwrap();
    assert_eq!(event.day, day);
    assert_eq!(
        event.event,
        crate::city::ServiceEvent::Recovery {
            site: plan.location,
            fate: Fate::Extracted
        }
    );
    assert_eq!(c.roster().members().len(), 2);
    assert!(c.roster().members().iter().any(|m| m.soldier == lost
        && m.ready_day == day + 1 + RECOVERY_DAYS
        && m.loadout == Loadout::default()));
    assert_eq!(c.debrief(&report), Err(CityError::NoMission));
}

#[test]
fn a_missing_case_stays_open_until_death_or_return_even_with_a_full_roster() {
    let mut roster = Roster::default();
    let person = Soldier::green(42);
    let district = DistrictId(2);
    roster.missing.push((person, district));
    while let Some(candidate) = roster.candidate(1) {
        roster.enlist(candidate, 1);
    }
    let field = |fate| FieldReport {
        early_ward: None,
        shift: None,
        taps: None,
        search: None,
        primary_complete: false,
        agents: vec![],
        survivor: Some((person.id, fate)),
    };
    assert!(roster.settle(&[], 1, district, Some(&field(Fate::Missing))));
    assert_eq!(roster.missing(), [(person, district)]);
    let mut death = roster.clone();
    assert!(death.settle(&[], 2, district, Some(&field(Fate::Dead))));
    assert_eq!(death.losses(), 1);
    assert!(death.missing().is_empty());
    assert!(!death.settle(&[], 3, district, Some(&field(Fate::Extracted))));
    assert!(roster.settle(&[], 2, district, Some(&field(Fate::Recovered))));
    assert_eq!(roster.members().len(), ROSTER_LIMIT + 1);
    assert!(roster.candidate(3).is_none());
    assert!(roster.missing().is_empty());
    assert_eq!(roster.losses(), 0);
}

#[test]
fn drills_double_growth_below_half_the_cap_and_keep_the_mission_limits() {
    let green = Soldier::green(1);
    let taught = green.veteran(2, true);
    assert_eq!((taught.aim, taught.toughness), (2, 2));
    let slow = green.veteran(2, false);
    assert_eq!((slow.aim, slow.toughness), (1, 1));
    assert_eq!(green.veteran(42, true).aim, AIM_PER_MISSION);

    // Fourteen is still below half of thirty. The next hit earns one point as usual.
    let mut s = green;
    s.aim = AIM_CAP / 2 - 1;
    s.toughness = TOUGHNESS_CAP / 2;
    let s = s.veteran(2, true);
    assert_eq!((s.aim, s.credit), (AIM_CAP / 2, 1));
    assert_eq!(s.toughness, TOUGHNESS_CAP / 2 + 1);
}

#[test]
fn grafts_wait_for_an_agent_who_is_ready_for_duty() {
    let mut roster = Roster::default();
    let id = roster.members[0].soldier.id;
    roster.members[0].ready_day = 5;
    let before = roster.clone();
    assert!(!roster.graft(id, 4) && !roster.graft(SoldierId(99), 4));
    assert_eq!(roster, before);
    assert!(roster.graft(id, 5));
    assert_eq!(roster.members[0].ready_day, 5 + GRAFT_DAYS);
    assert!(!roster.graft(id, 5 + GRAFT_DAYS), "once only");
    // Growth keeps them.
    assert!(roster.members[0].soldier.veteran(4, false).grafted);
}

/// The lead falls with their clothes alight, then the medic's turn starts.
fn fall_burning(old: bool) -> SimState {
    let (mut c, _) = Campaign::prototype();
    let mut s = field(launch(&mut c));
    if old {
        s = s.without_even_rescue();
    }
    fall(&mut s);
    send(&mut s, Command::Ignite { unit: LEAD });
    send(&mut s, Command::EndTurn);
    s
}
fn lead_down(s: &SimState) -> Option<Down> {
    s.battle().unwrap().unit(LEAD).and_then(Unit::down)
}
const SAVE_LEAD: Command = Command::Stabilise {
    unit: MEDIC,
    target: LEAD,
};

#[test]
fn a_burn_costs_a_downed_agent_an_extra_turn_and_first_aid_puts_it_out() {
    let mut s = fall_burning(false);
    let b = s.battle().unwrap();
    // Two turns' warning, counting the fire: the same as a civilian.
    assert_eq!(b.care_deadline(s.grid(), LEAD), Some(Down::Bleeding(2)));
    let mut saved = s.clone();
    send(&mut s, Command::EndTurn);
    assert_eq!(lead_down(&s), Some(Down::Bleeding(1)));
    pass_to_round(&mut s, 3);
    assert!(s.battle().unwrap().unit(LEAD).is_none());

    send(&mut saved, SAVE_LEAD);
    assert!(
        !saved
            .battle()
            .unwrap()
            .threatened_by_fire(saved.grid(), LEAD)
    );
    pass_to_round(&mut saved, 4);
    assert_eq!(lead_down(&saved), None);
    assert_eq!(saved.battle().unwrap().unit(LEAD).unwrap().hp(), WAKE_HP);
}

#[test]
fn a_fire_restarts_the_bleeding_of_a_stable_agent() {
    let mut s = fall_burning(false);
    send(&mut s, SAVE_LEAD);
    send(&mut s, Command::Ignite { unit: LEAD });
    send(&mut s, Command::EndTurn);
    assert_eq!(lead_down(&s), Some(Down::Bleeding(BLEED_OUT_TURNS)));
}

#[test]
fn a_burning_agent_still_dies_at_once_under_the_earlier_rules() {
    let mut s = fall_burning(true);
    let b = s.battle().unwrap();
    assert_eq!(b.care_deadline(s.grid(), LEAD), Some(Down::Bleeding(1)));
    send(&mut s, SAVE_LEAD);
    send(&mut s, Command::EndTurn);
    assert!(s.battle().unwrap().unit(LEAD).is_none());
}
