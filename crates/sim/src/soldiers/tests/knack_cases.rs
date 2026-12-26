use super::*;
use crate::civilians::{Affiliation, Civilian, CivilianId, Movement};
use crate::events::{Event, apply_with_events_decided};
use crate::replay::Command::Battle as Order;
use crate::soldiers::Knack::*;

fn trained(progress: [u8; 4]) -> MissionPlan {
    let mut plan = launch(&mut Campaign::prototype().0);
    let mut lineup = plan.lineup.unwrap();
    lineup.slots[1].as_mut().unwrap().knacks =
        Knacks::checked([progress[0], progress[1], progress[2], progress[3], 0, 0, 0]).unwrap();
    plan.lineup = Some(lineup);
    plan
}

#[test]
fn last_slot_follows_the_first_completed_deed_and_unlocks_only_on_return() {
    // Two earned, two one deed away. An earlier rescue beats a later Quick hit.
    let plan = trained([5, 4, 2, 6]);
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
    let b = s.battle().unwrap();
    assert_eq!(
        b.unit(LEAD).unwrap().down(),
        Some(Down::Unconscious(WAKE_TURNS))
    );
    assert!(!b.unit(MEDIC).unwrap().has_knack(Medic));
    send(
        &mut s,
        Command::QuickShot {
            unit: MEDIC,
            target: ENEMY,
        },
    );
    pass_to_round(&mut s, 2);
    send(&mut s, Command::EndTurn);
    send(
        &mut s,
        Command::Shoot {
            unit: MEDIC,
            target: ENEMY,
        },
    );
    let service = mission_report(&s, plan.context).soldiers[1];
    let earned = service.after().unwrap().knacks;
    assert_eq!(earned.earned(), KNACK_CAP);
    assert!(earned.has(Medic));
    assert_eq!(earned.count(Quickdraw), 5);
    assert!(Knacks::checked([6, 4, 3, 6, 0, 0, 0]).is_none());
    assert!(Knacks::checked([7, 0, 0, 0, 0, 0, 0]).is_none());
}

#[test]
fn quickdraw_accumulates_over_missions_and_ignores_pre_knack_attempts() {
    let (mut campaign, _) = Campaign::prototype();
    for mission in 0..=3 {
        let plan = if mission == 0 {
            let district = launch(&mut campaign.clone()).district;
            campaign.launch_pre_knacks(district).unwrap()
        } else {
            launch(&mut campaign)
        };
        let mut state = field(plan);
        send(&mut state, Command::EndTurn);
        for _ in 0..2 {
            send(
                &mut state,
                Command::QuickShot {
                    unit: MEDIC,
                    target: ENEMY,
                },
            );
        }
        assert!(
            !state
                .battle()
                .unwrap()
                .unit(MEDIC)
                .unwrap()
                .has_knack(Quickdraw)
        );
        let report = mission_report(&state, plan.context);
        campaign.debrief(&report).unwrap();
        let agent = campaign.roster().members()[1].soldier;
        assert_eq!(agent.proficiency.quick, 2 * (mission + 1));
        assert_eq!(agent.knacks.count(Quickdraw), 2 * mission);
    }
    let next = launch(&mut campaign).start();
    let agent = next.battle().unwrap().unit(MEDIC).unwrap();
    assert!(agent.quickdraw_ready());
}

#[test]
fn quickdraw_is_once_per_activation_even_after_delay_and_a_miss() {
    let mut s = field(trained([6, 0, 0, 0]));
    send(&mut s, Command::EndTurn);
    let cost = |s: &SimState| {
        let b = s.battle().unwrap();
        ranged::shot_details(
            s.grid(),
            b.unit(MEDIC).unwrap(),
            b.unit(ENEMY).unwrap(),
            ranged::ShotMode::Quick,
        )
        .unwrap()
        .0
        .ap_units
    };
    let shot = Command::QuickShot {
        unit: MEDIC,
        target: ENEMY,
    };
    let rejected = Command::QuickShot {
        unit: MEDIC,
        target: LEAD,
    };
    assert!(apply_with_roll(&mut s, &Order(rejected), Some(true)).is_err());
    assert_eq!(cost(&s), 4);
    apply_with_roll(&mut s, &Order(shot), Some(false)).unwrap();
    assert_eq!(s.battle().unwrap().ap_units(MEDIC), 12);
    send(&mut s, Command::Delay { unit: MEDIC });
    // The miss can down another agent, skipping their turn.
    for _ in 0..3 {
        if s.battle().unwrap().active() == Some(MEDIC) {
            break;
        }
        send(&mut s, Command::EndTurn);
    }
    assert_eq!(s.battle().unwrap().round_number(), 1);
    assert_eq!(s.battle().unwrap().active(), Some(MEDIC));
    assert_eq!(cost(&s), 6);
    send(&mut s, shot);
    assert_eq!(s.battle().unwrap().ap_units(MEDIC), 6);
    pass_to_round(&mut s, 2);
    send(&mut s, Command::EndTurn);
    assert_eq!(cost(&s), 4);
}

#[test]
fn sentinel_charges_once_and_reacts_on_two_distinct_steps() {
    let mut s = field(trained([0, 4, 0, 0]));
    send(&mut s, Command::EndTurn);
    send(&mut s, Command::Watch { unit: MEDIC });
    pass_to_round(&mut s, 2);
    for (x, expected) in [(3, 1), (4, 0), (5, 0)] {
        let step = Order(Command::Move {
            unit: ENEMY,
            to: at(x, 1),
        });
        let events = apply_with_events_decided(&mut s, &step, x == 4).unwrap();
        assert_eq!(
            events
                .iter()
                .filter(|e| matches!(e, Event::Reaction { .. }))
                .count(),
            usize::from(x != 5)
        );
        let b = s.battle().unwrap();
        assert_eq!(b.unit(MEDIC).unwrap().reactions_left(), expected);
        assert_eq!(b.ap_units(MEDIC), 8);
    }
}

#[test]
fn medic_revives_immediately_without_erasing_recovery() {
    let mut s = field(trained([0, 0, 3, 0]));
    fall(&mut s);
    send(&mut s, Command::EndTurn);
    let save = Command::Stabilise {
        unit: MEDIC,
        target: LEAD,
    };
    send(&mut s, save);
    let b = s.battle().unwrap();
    let patient = b.unit(LEAD).unwrap();
    assert_eq!(
        (patient.down(), patient.hp(), patient.was_downed()),
        (None, WAKE_HP, true)
    );
    assert_eq!(b.ap(MEDIC), 2);
    assert!(b.check(s.grid(), save).is_err());
}

fn street(progress: u8) -> SimState {
    let mut grid = TileGridBuilder::new(8, 7, 1);
    for x in 0..8 {
        for y in 0..7 {
            grid.place(
                at(x, y),
                MapPart {
                    kind: if (x, y) == (3, 4) {
                        PartKind::Wall
                    } else {
                        PartKind::Floor
                    },
                    material: Material::Concrete,
                    hp: 10,
                    value: 0,
                    owner: None,
                    embedded: None,
                },
            );
        }
    }
    grid.exit(at(4, 3));
    let citizen = |id, x, y| Civilian::new(CivilianId(id), at(x, y), Affiliation::Public);
    let mut b = Battle::with_civilians(
        vec![
            Unit::new(LEAD, Side::Squad, at(3, 3), 10, 10),
            Unit::new(ENEMY, Side::Enemy, at(7, 6), 8, 5),
        ],
        vec![
            citizen(1, 4, 3),
            citizen(2, 3, 1),
            citizen(3, 3, 5),
            citizen(4, 6, 3),
            Civilian::press(CivilianId(5), at(2, 3)),
        ],
    );
    let mut agent = Soldier::green(1);
    agent.knacks = Knacks::checked([0, 0, 0, progress, 0, 0, 0]).unwrap();
    b.deploy(Lineup::checked([Some(agent), None, None, None]).unwrap());
    SimState::mission(grid.build(), 42, b, 0)
}

#[test]
fn usher_needs_real_exits_and_groups_only_visible_neighbours_for_one_ap() {
    let order = Command::Evacuate {
        unit: LEAD,
        civilian: CivilianId(1),
    };
    let mut s = street(5);
    send(&mut s, order);
    assert_eq!(
        s.battle()
            .unwrap()
            .unit(LEAD)
            .unwrap()
            .pending_knacks()
            .count(Usher),
        5
    );
    assert!(s.battle().unwrap().check(s.grid(), order).is_err());
    pass_to_round(&mut s, 2);
    let b = s.battle().unwrap();
    assert_eq!(b.crowd().evacuated()[0].id(), CivilianId(1));
    assert!(b.unit(LEAD).unwrap().pending_knacks().has(Usher));
    assert!(!b.unit(LEAD).unwrap().has_knack(Usher));
    let mut s = street(6);
    send(&mut s, order);
    let b = s.battle().unwrap();
    assert_eq!(b.ap(LEAD), 3);
    for id in 1..=5 {
        assert_eq!(
            b.crowd().get(CivilianId(id)).unwrap().movement() == Movement::Evacuating,
            id <= 2
        );
    }
}

#[test]
fn spotting_assist_requires_a_teammate_and_counts_each_enemy_once() {
    // Both see the same enemy at deployment. First seat takes the tie.
    let mut s = field(trained([0; 4]));
    let assists = |s: &SimState| {
        s.battle()
            .unwrap()
            .unit(LEAD)
            .unwrap()
            .pending_knacks()
            .count(Spotter)
    };
    send(&mut s, Command::EndTurn);
    send(&mut s, Command::EndTurn);
    send(
        &mut s,
        Command::Shoot {
            unit: LEAD,
            target: ENEMY,
        },
    );
    assert_eq!(assists(&s), 0);
    pass_to_round(&mut s, 2);
    send(&mut s, Command::EndTurn);
    send(
        &mut s,
        Command::Shoot {
            unit: MEDIC,
            target: ENEMY,
        },
    );
    assert_eq!(assists(&s), 1);
    let mut s = field(trained([0; 4]));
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
    assert_eq!(assists(&s), 1);
    let mut s = field(trained([0; 4]));
    pass_to_round(&mut s, 3);
    send(&mut s, Command::EndTurn);
    send(
        &mut s,
        Command::Shoot {
            unit: MEDIC,
            target: ENEMY,
        },
    );
    assert_eq!(assists(&s), 0);
}

#[test]
fn sixth_assist_unlocks_at_debrief_and_a_legacy_lineup_cannot_earn_it() {
    for legacy in [false, true] {
        let mut plan = trained([0; 4]);
        let mut lineup = plan.lineup.unwrap();
        if legacy {
            lineup = lineup.pre_spotting().unwrap();
        } else {
            lineup.slots[0].as_mut().unwrap().knacks =
                Knacks::checked([0, 0, 0, 0, 5, 0, 0]).unwrap();
        }
        plan.lineup = Some(lineup);
        let mut s = field(plan);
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
        assert!(!s.battle().unwrap().unit(LEAD).unwrap().has_knack(Spotter));
        let veteran = mission_report(&s, plan.context).soldiers[0]
            .after()
            .unwrap();
        assert_eq!(veteran.knacks.has(Spotter), !legacy);
    }
}

#[test]
fn mark_helps_only_allies_and_never_tracks_hidden_movement() {
    use crate::fog::Facing;
    let mut plan = trained([0; 4]);
    plan.lineup.as_mut().unwrap().slots[2..].fill(None);
    plan.lineup.as_mut().unwrap().slots[0]
        .as_mut()
        .unwrap()
        .knacks = Knacks::checked([0, 0, 0, 0, 6, 0, 0]).unwrap();
    let mut b = Battle::new(vec![
        Unit::with_facing(LEAD, Side::Squad, at(1, 5), 10, 10, Facing::East).with_weapon(CARBINE),
        Unit::with_facing(MEDIC, Side::Squad, at(2, 5), 10, 9, Facing::West).with_weapon(CARBINE),
        Unit::new(ENEMY, Side::Enemy, at(4, 5), 10, 8),
    ]);
    b.deploy(plan.lineup.unwrap());
    let mut s = SimState::mission(field(plan).grid().clone(), 0, b, 0);
    let b = s.battle().unwrap();
    let enemy = b.unit(ENEMY).unwrap();
    for (id, bonus) in [(LEAD, 0), (MEDIC, 10)] {
        let (preview, mods) = ranged::shot_details(
            s.grid(),
            b.unit(id).unwrap(),
            enemy,
            ranged::ShotMode::Standard,
        )
        .unwrap();
        assert_eq!((mods.spotting, preview.chance), (bonus, 75 + bonus));
    }
    send(
        &mut s,
        Command::Turn {
            unit: LEAD,
            facing: Facing::West,
        },
    );
    send(&mut s, Command::EndTurn);
    assert!(
        s.battle()
            .unwrap()
            .check(
                s.grid(),
                Command::Shoot {
                    unit: MEDIC,
                    target: ENEMY
                }
            )
            .is_err()
    );
    send(&mut s, Command::EndTurn);
    send(
        &mut s,
        Command::Move {
            unit: ENEMY,
            to: at(5, 5),
        },
    );
    assert!(!crate::fog::squad_view(s.grid(), s.battle().unwrap()).contains(&at(5, 5)));
    assert_eq!(
        s.battle().unwrap().unit(ENEMY).unwrap().mark(),
        Some(at(4, 5))
    );
    send(&mut s, Command::EndTurn);
    assert_eq!(s.battle().unwrap().unit(ENEMY).unwrap().mark(), None);
    send(
        &mut s,
        Command::Turn {
            unit: LEAD,
            facing: Facing::East,
        },
    );
    assert_eq!(s.battle().unwrap().unit(ENEMY).unwrap().mark(), None);
}

#[test]
fn campaign_deployment_marks_before_the_first_order_and_changes_the_roll() {
    // Equality misses at 75%, and the same draw hits with the ally bonus.
    let seed = (0..1000)
        .find(|&seed| replay::Rng::new(seed).next_u64() % 100 == 75)
        .unwrap();
    for trained_scout in [true, false] {
        let mut plan = trained([0; 4]);
        plan.lineup.as_mut().unwrap().slots[2..].fill(None);
        if trained_scout {
            plan.lineup.as_mut().unwrap().slots[0]
                .as_mut()
                .unwrap()
                .knacks = Knacks::checked([0, 0, 0, 0, 6, 0, 0]).unwrap();
        }
        let b = Battle::new(vec![
            Unit::new(LEAD, Side::Squad, at(1, 1), 10, 8),
            Unit::new(MEDIC, Side::Squad, at(1, 2), 10, 9).with_weapon(CARBINE),
            Unit::new(ENEMY, Side::Enemy, at(3, 2), 10, 5),
        ]);
        let mut s = SimState::mission(field(plan).grid().clone(), seed, b, 0);
        s.deploy(plan.lineup.unwrap());
        s.prepare(
            plan.conditions,
            plan.stoker.map(|intel| (intel, plan.large_stoker)),
        );
        let enemy = s.battle().unwrap().unit(ENEMY).unwrap();
        assert_eq!(enemy.mark().is_some(), trained_scout);
        let action = Order(Command::Shoot {
            unit: MEDIC,
            target: ENEMY,
        });
        let events = crate::events::apply_with_events(&mut s, &action).unwrap();
        assert_eq!(
            events
                .iter()
                .any(|e| matches!(e, Event::Hit { target: ENEMY, .. })),
            trained_scout
        );
    }
}

use crate::battle::{HeatOrgan, UnitKind};
use crate::ranged::ShotMode;

fn specialist_duel(counts: [u8; 7], organ: HeatOrgan, hp: u16, legacy: bool) -> SimState {
    let mut agent = Soldier::green(1);
    agent.knacks = Knacks::checked(counts).unwrap();
    let lineup = Lineup::checked([Some(agent), None, None, None]).unwrap();
    let mut battle = Battle::new(vec![
        Unit::new(LEAD, Side::Squad, at(7, 6), 10, 9).with_weapon(CARBINE),
        Unit::new(ENEMY, Side::Enemy, at(12, 11), hp, 5).with_kind(UnitKind::Stoker(organ)),
    ]);
    battle.deploy(if legacy {
        lineup.pre_specialists().unwrap()
    } else {
        lineup
    });
    SimState::mission(crate::prototype_map::pump_street_gap(12), 3, battle, 0)
}

#[test]
fn deadeye_changes_only_aimed_cover_and_replays_the_forecast() {
    use crate::prototype_map::WATER_MAIN_AT;
    for trained in [false, true] {
        let start = specialist_duel(
            [0, 0, 0, 0, 0, if trained { 6 } else { 0 }, 0],
            HeatOrgan::Exposed,
            20,
            false,
        );
        let b = start.battle().unwrap();
        for mode in [ShotMode::Quick, ShotMode::Standard, ShotMode::Aimed] {
            let (preview, parts) = ranged::shot_details(
                start.grid(),
                b.unit(LEAD).unwrap(),
                b.unit(ENEMY).unwrap(),
                mode,
            )
            .unwrap();
            let bonus = if trained && mode == ShotMode::Aimed {
                20
            } else {
                0
            };
            assert_eq!(parts.deadeye, bonus);
            assert_eq!(preview.cover, Some(WATER_MAIN_AT));
            assert_eq!(preview.chance, mode.base_accuracy(CARBINE) - 40 + bonus);
        }
        // The same draw of 53 misses at 50 and hits at 70.
        let shot = Order(ShotMode::Aimed.command(LEAD, ENEMY));
        let mut s = start.clone();
        let events = crate::events::apply_with_events(&mut s, &shot).unwrap();
        assert_eq!(
            events
                .iter()
                .any(|e| matches!(e, Event::HitCover(c) if c.at == WATER_MAIN_AT)),
            !trained
        );
        let b = s.battle().unwrap();
        assert_eq!(b.ap(LEAD), 1);
        assert_eq!(b.unit(ENEMY).unwrap().hp(), if trained { 16 } else { 20 });
        assert_eq!(
            b.unit(LEAD).unwrap().pending_knacks().count(Anatomist),
            u8::from(trained)
        );
        assert_eq!(state_hash(&s), state_hash(&replay::replay(start, &[shot])));
    }
}

#[test]
fn specialist_deeds_unlock_on_return_and_anatomist_wins_a_simultaneous_last_slot() {
    let context = launch(&mut Campaign::prototype().0).context;
    for hp in [4, 8] {
        for last_slot in [false, true] {
            let mut s = specialist_duel(
                [6, if last_slot { 4 } else { 0 }, 0, 0, 0, 5, 1],
                HeatOrgan::Exposed,
                hp,
                false,
            );
            send(&mut s, ShotMode::Aimed.command(LEAD, ENEMY));
            let actor = s.battle().unwrap().unit(LEAD).unwrap();
            assert!(!actor.has_knack(Deadeye) && !actor.has_knack(Anatomist));
            if hp == 8 {
                pass_to_round(&mut s, 2);
                send(&mut s, ShotMode::Standard.command(LEAD, ENEMY));
            }
            let earned = mission_report(&s, context).soldiers[0]
                .after()
                .unwrap()
                .knacks;
            assert!(earned.has(Anatomist));
            assert_eq!(earned.has(Deadeye), !last_slot);
            assert_eq!(earned.earned(), KNACK_CAP);
        }
    }
}

#[test]
fn anatomist_needs_a_functioning_exposed_organ_and_legacy_attempts_keep_old_deeds() {
    use HeatOrgan::*;
    use ShotMode::*;
    for (organ, mode, trained, legacy, after, deeds) in [
        (Unknown, Standard, true, false, Unknown, [0, 2]),
        (Exposed, Quick, true, false, Exposed, [0, 2]),
        (Exposed, Standard, false, false, Exposed, [0, 0]),
        (Exposed, Standard, true, false, Disabled, [0, 2]),
        (Exposed, Aimed, false, true, Disabled, [0, 0]),
        (Exposed, Aimed, false, false, Disabled, [1, 1]),
        (Unknown, Aimed, false, false, Unknown, [1, 0]),
        (Disabled, Aimed, false, false, Disabled, [1, 0]),
    ] {
        let mut s = specialist_duel(
            [0, 0, 0, 0, 0, 0, if trained { 2 } else { 0 }],
            organ,
            20,
            legacy,
        );
        send(&mut s, mode.command(LEAD, ENEMY));
        let b = s.battle().unwrap();
        assert_eq!(b.unit(ENEMY).unwrap().kind(), UnitKind::Stoker(after));
        let progress = b.unit(LEAD).unwrap().pending_knacks();
        assert_eq!([progress.count(Deadeye), progress.count(Anatomist)], deeds);
    }
}

#[test]
fn one_away_checks_each_slot_pool_independently() {
    let mut progress = Knacks::default();
    for k in [Medic, WaterReader, HeatSense] {
        for _ in 1..k.threshold() {
            progress.record(k);
        }
        assert!(progress.one_away(k));
    }
    for k in [Usher, Sentinel, PressLiaison] {
        for _ in 0..k.threshold() {
            progress.record(k);
        }
    }
    assert!(!progress.one_away(Medic));
    assert!(progress.one_away(WaterReader));
    progress.record(HeatSense);
    assert!(!progress.one_away(HeatSense));
    assert!(!progress.one_away(WaterReader));
    assert!(Knack::PAIRS.iter().all(|&k| !progress.one_away(k)));
}
