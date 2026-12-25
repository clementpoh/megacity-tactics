use super::*;
use crate::civilians::Affiliation;
use crate::grid::{Embedded, MapPart, Material, TileGridBuilder};
use crate::soldiers::{Knacks, Lineup, Soldier};
use Knack::*;

const LEAD: UnitId = UnitId(1);
const PERSON: CivilianId = CivilianId(1);
const FROM: GridPos = at(3, 2);
const TARGET: GridPos = at(4, 2);
const CONTROL: GridPos = at(3, 1);
const fn at(x: u16, y: u16) -> GridPos {
    GridPos { x, y, z: 0 }
}
fn part(kind: PartKind) -> MapPart {
    MapPart {
        kind,
        material: Material::Concrete,
        hp: 1,
        value: 0,
        embedded: None,
        owner: None,
    }
}
fn hall() -> TileGridBuilder {
    let mut g = TileGridBuilder::new(12, 5, 1);
    for x in 0..12 {
        for y in 0..5 {
            g.place(at(x, y), part(PartKind::Floor));
        }
    }
    g.exit(at(0, 2)).exit(at(11, 2));
    g
}
fn line(system: EmbeddedSystem) -> MapPart {
    MapPart {
        embedded: Some(Embedded {
            system,
            owner: None,
            value: 0,
        }),
        ..part(PartKind::Wall)
    }
}
fn scene(g: &TileGrid, knacks: &[Knack], people: Vec<Civilian>) -> Battle {
    let mut soldier = Soldier::green(1);
    soldier.knacks = Knacks::checked(Knack::ALL.map(|k| {
        if knacks.contains(&k) {
            k.threshold()
        } else {
            0
        }
    }))
    .unwrap();
    let lineup = Lineup::checked([Some(soldier), Some(Soldier::green(2))]).unwrap();
    let mut b = Battle::with_civilians(
        vec![
            Unit::new(LEAD, Side::Squad, FROM, 10, 9),
            Unit::new(UnitId(2), Side::Squad, at(2, 2), 10, 8),
            Unit::with_facing(
                UnitId(10),
                Side::Enemy,
                at(7, 2),
                4,
                5,
                crate::fog::Facing::West,
            ),
        ],
        people,
    )
    .with_lineup(lineup);
    b.enable_extraction(g, None);
    b
}
fn next(b: &mut Battle, g: &mut TileGrid) {
    let round = b.round_number();
    while b.round_number() == round {
        b.apply(g, Command::EndTurn).unwrap();
    }
}
fn use_knack(knack: Knack) -> Command {
    Command::Talent {
        unit: LEAD,
        knack,
        at: TARGET,
        choice: 0,
    }
}
fn control() -> Command {
    Command::Interact {
        unit: LEAD,
        at: CONTROL,
    }
}
fn count(b: &Battle, k: Knack) -> u8 {
    b.unit(LEAD).unwrap().pending_knacks().count(k)
}
fn crowd(g: &TileGrid, knacks: &[Knack], people: usize) -> Battle {
    let mut b = scene(
        g,
        knacks,
        [TARGET, at(4, 1), at(6, 2)]
            .into_iter()
            .zip(1..)
            .take(people)
            .map(|(p, n)| Civilian::new(CivilianId(n), p, Affiliation::Public))
            .collect(),
    );
    b.crowd.alarm(
        g,
        &[Act {
            at: at(0, 0),
            noise: Noise::Crash,
            seen: vec![],
        }],
    );
    b
}

#[test]
fn plumber_drains_a_rupture_for_two_phases() {
    let mut map = hall();
    map.place(TARGET, line(EmbeddedSystem::WaterMain));
    let mut g = map.build();
    let mut b = scene(&g, &[Plumber], vec![]);
    assert!(b.check(&g, use_knack(Plumber)).is_err());
    b.apply(
        &mut g,
        Command::AttackPart {
            unit: LEAD,
            at: TARGET,
        },
    )
    .unwrap();
    assert_eq!(g.surface(TARGET), Some(Surface::Water));
    b.apply(&mut g, use_knack(Plumber)).unwrap();
    assert_eq!(g.surface(TARGET), None);
    next(&mut b, &mut g);
    assert_eq!(g.surface(TARGET), None);
    next(&mut b, &mut g);
    assert_eq!(g.surface(TARGET), Some(Surface::Water));
}

#[test]
fn live_wire_restores_a_local_circuit() {
    let mut map = hall();
    map.place(TARGET, line(EmbeddedSystem::PowerConduit))
        .device(CONTROL, Device::Shutoff(TARGET));
    let mut g = map.build();
    let mut b = scene(&g, &[LiveWire], vec![]);
    assert!(b.check(&g, use_knack(LiveWire)).is_err());
    b.apply(&mut g, control()).unwrap();
    assert!(g.switched(TARGET));
    b.apply(&mut g, use_knack(LiveWire)).unwrap();
    assert!(!g.switched(TARGET));
    assert!(g.outage_recorded(TARGET));
}

#[test]
fn doorman_closes_only_the_door_just_left() {
    let mut map = hall();
    map.place(TARGET, part(PartKind::Wall))
        .device(TARGET, Device::Door);
    let mut g = map.build();
    let mut b = scene(&g, &[Doorman], vec![]);
    b.apply(
        &mut g,
        Command::Move {
            unit: LEAD,
            to: TARGET,
        },
    )
    .unwrap();
    b.apply(
        &mut g,
        Command::Move {
            unit: LEAD,
            to: at(5, 2),
        },
    )
    .unwrap();
    let ap = b.ap_units(LEAD);
    b.apply(&mut g, use_knack(Doorman)).unwrap();
    assert!(g.walk_door(TARGET));
    assert_eq!(b.ap_units(LEAD), ap);
    assert!(b.check(&g, use_knack(Doorman)).is_err());
}

#[test]
fn furniture_mover_retreats_with_the_cart() {
    let mut map = hall();
    map.place(CONTROL, part(PartKind::Prop))
        .device(CONTROL, Device::Cart);
    let mut g = map.build();
    let mut b = scene(&g, &[FurnitureMover], vec![]);
    b.apply(
        &mut g,
        Command::Talent {
            unit: LEAD,
            knack: FurnitureMover,
            at: CONTROL,
            choice: 0,
        },
    )
    .unwrap();
    assert_eq!(g.device(FROM), Some(Device::Cart));
    assert_eq!(b.unit(LEAD).unwrap().pos(), at(3, 3));
    assert_eq!(b.ap(LEAD), 2);
}

#[test]
fn locksmith_needs_consecutive_uninterrupted_turns() {
    for moved in [false, true] {
        let mut map = hall();
        map.place(TARGET, part(PartKind::Wall))
            .device(TARGET, Device::Locked);
        let mut g = map.build();
        let mut b = scene(&g, &[Locksmith], vec![]);
        b.apply(&mut g, use_knack(Locksmith)).unwrap();
        assert!(b.check(&g, use_knack(Locksmith)).is_err());
        if moved {
            b.apply(
                &mut g,
                Command::Move {
                    unit: LEAD,
                    to: CONTROL,
                },
            )
            .unwrap();
        }
        next(&mut b, &mut g);
        b.apply(&mut g, use_knack(Locksmith)).unwrap();
        assert_eq!(g.get(TARGET).unwrap().blocks(), moved);
        assert_eq!(g.get(TARGET).unwrap().hp, 1);
    }
}

#[test]
fn improviser_gets_one_use_of_a_ruined_control() {
    let mut map = hall();
    map.device(TARGET, Device::Hydrant);
    let mut g = map.build();
    let mut b = scene(&g, &[Improviser], vec![]);
    assert!(b.check(&g, use_knack(Improviser)).is_err());
    b.apply(
        &mut g,
        Command::AttackPart {
            unit: LEAD,
            at: TARGET,
        },
    )
    .unwrap();
    assert!(g.fixture(TARGET).is_none());
    b.apply(&mut g, use_knack(Improviser)).unwrap();
    assert_eq!(g.surface(FROM), Some(Surface::Water));
    assert!(b.check(&g, use_knack(Improviser)).is_err());
}

#[test]
fn familiar_face_is_followed_and_can_redirect_to_an_exit() {
    let mut g = hall().build();
    let mut b = crowd(&g, &[FamiliarFace, TrafficWarden], 1);
    b.apply(&mut g, use_knack(FamiliarFace)).unwrap();
    b.apply(
        &mut g,
        Command::Move {
            unit: LEAD,
            to: CONTROL,
        },
    )
    .unwrap();
    b.apply(
        &mut g,
        Command::Move {
            unit: LEAD,
            to: at(2, 1),
        },
    )
    .unwrap();
    next(&mut b, &mut g);
    let p = b.crowd.get(PERSON).unwrap().pos();
    assert_ne!(p, TARGET);
    assert!(in_melee_reach(&g, at(2, 1), p));
    let direct = |choice| Command::Talent {
        unit: LEAD,
        knack: TrafficWarden,
        at: p,
        choice,
    };
    assert!(b.check(&g, direct(2)).is_err());
    b.apply(&mut g, direct(1)).unwrap();
    next(&mut b, &mut g);
    assert!(b.crowd.get(PERSON).unwrap().pos().x > p.x);
}

#[test]
fn steady_voice_calms_the_group_before_panic_spreads() {
    let mut g = hall().build();
    let mut b = crowd(&g, &[SteadyVoice], 3);
    assert!(b.crowd.get(PERSON).unwrap().is_spreading_panic());
    b.apply(&mut g, use_knack(SteadyVoice)).unwrap();
    next(&mut b, &mut g);
    assert!(
        b.crowd
            .present()
            .iter()
            .all(|c| c.movement() == Movement::Staying)
    );
}

#[test]
fn civic_deeds_count_results_and_ignore_repeated_operations() {
    for (device, k) in [
        (Device::Shutoff(TARGET), LiveWire),
        (Device::Keypad(TARGET), Locksmith),
        (Device::Drain, Plumber),
    ] {
        let mut map = hall();
        if k == Locksmith {
            map.place(TARGET, part(PartKind::Wall))
                .device(TARGET, Device::Locked);
        } else if k == LiveWire {
            map.place(TARGET, line(EmbeddedSystem::PowerConduit));
        } else {
            map.water(CONTROL);
        }
        map.device(CONTROL, device);
        let mut g = map.build();
        let mut b = scene(&g, &[], vec![]);
        for _ in 0..3 {
            b.apply(&mut g, control()).unwrap();
        }
        assert_eq!(count(&b, k), 1);
    }
    let mut g = hall().build();
    let mut b = crowd(&g, &[], 1);
    b.apply(
        &mut g,
        Command::Evacuate {
            unit: LEAD,
            civilian: PERSON,
        },
    )
    .unwrap();
    for _ in 0..5 {
        next(&mut b, &mut g);
    }
    for k in [SteadyVoice, FamiliarFace, TrafficWarden] {
        assert_eq!(count(&b, k), 1);
    }
}

#[test]
fn controls_reward_cover_and_sight_then_contract_completion() {
    let mut map = hall();
    map.device(TARGET, Device::Door);
    map.place(CONTROL, part(PartKind::Prop))
        .device(CONTROL, Device::Cart);
    let mut g = map.build();
    let mut b = scene(&g, &[], vec![]);
    b.apply(
        &mut g,
        Command::Interact {
            unit: LEAD,
            at: TARGET,
        },
    )
    .unwrap();
    assert_eq!(count(&b, Doorman), 1);
    b.apply(
        &mut g,
        Command::Shove {
            unit: LEAD,
            at: CONTROL,
        },
    )
    .unwrap();
    assert_eq!(count(&b, FurnitureMover), 1);
    assert_eq!(count(&b, Improviser), 0);
    b.apply(
        &mut g,
        Command::Interact {
            unit: LEAD,
            at: TARGET,
        },
    )
    .unwrap();
    next(&mut b, &mut g);
    for x in 4..=6 {
        b.apply(
            &mut g,
            Command::Move {
                unit: LEAD,
                to: at(x, 2),
            },
        )
        .unwrap();
    }
    next(&mut b, &mut g);
    b.apply(
        &mut g,
        Command::Attack {
            unit: LEAD,
            target: UnitId(10),
        },
    )
    .unwrap();
    assert_eq!(count(&b, Improviser), 1);
}
