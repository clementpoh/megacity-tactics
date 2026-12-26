//! Patrols that are better equipped as the campaign goes on, and Windows that keep the
//! gun they carried (ADR 0021, 0022).
#![allow(clippy::unwrap_used, clippy::panic)]

mod support;
use sim::{
    battle::{Battle, Command, Side, Unit, UnitKind},
    city::{Campaign, CityEvent, MissionPlan},
    civilians::{Affiliation, Civilian, CivilianId, Nature},
    enemy_ai::plan_turn,
    equipment::Armour,
    fog::Facing,
    grid::{FactionId, MapPart, Material, PartKind, TileGrid, TileGridBuilder},
    issue::{FULL_DAY, Gifts, Grade, HOUSE_DAY, Issue, Kit},
    pressure::{Conditions, FLOODED, INFILTRATED, MAX_LEVEL},
    prototype_map::{BIOTECH_HOUSE, POWER_UTILITY},
    ranged::{MARKSMAN_RIFLE, PISTOL, shot_preview},
    replay::{SimState, state_hash},
    sites::{CAISSON, PAX, RESERVE},
    turn::UnitId,
    windows::{WINDOW_AIM_PENALTY, WINDOW_HP},
};
use support::at;

const FOE: UnitId = UnitId(1);
const AGENT: UnitId = UnitId(2);

/// An open floor with one crate at (4, 4), the only cover on it.
fn crated() -> TileGrid {
    let mut b = TileGridBuilder::new(14, 9, 1);
    for y in 0..9 {
        for x in 0..14 {
            let kind = if (x, y) == (4, 4) {
                PartKind::Prop
            } else {
                PartKind::Floor
            };
            b.place(
                at(x, y),
                MapPart {
                    kind,
                    material: Material::Concrete,
                    owner: None,
                    value: 0,
                    hp: 5,
                    embedded: None,
                },
            );
        }
    }
    b.build()
}

fn foe(x: u16, y: u16) -> Unit {
    Unit::with_facing(FOE, Side::Enemy, at(x, y), 8, 9, Facing::East)
}

fn agent(x: u16, y: u16) -> Unit {
    Unit::new(AGENT, Side::Squad, at(x, y), 10, 5)
}

/// An ordinary section, with a patrol from `employer` in a district this far gone.
fn section(employer: FactionId, grade: Grade, spread: u8) -> SimState {
    let mut plan = ordinary();
    plan.issue = Some(Issue {
        employer,
        grade,
        gifts: Gifts::default(),
        signature: None,
    });
    plan.conditions = Some(Conditions {
        secrecy: MAX_LEVEL,
        spread,
    });
    plan.start()
}

fn ordinary() -> MissionPlan {
    let (mut c, _) = Campaign::prototype();
    let district = c
        .districts()
        .iter()
        .map(|d| d.id)
        .find(|&d| c.incident(d).is_some())
        .unwrap();
    c.launch(district).unwrap()
}

fn patrol(state: &SimState) -> Vec<Unit> {
    let mut patrol: Vec<_> = state
        .battle()
        .unwrap()
        .units()
        .filter(|u| u.side() == Side::Enemy && (10..13).contains(&u.id().0))
        .cloned()
        .collect();
    patrol.sort_by_key(Unit::id);
    patrol
}

#[test]
fn employers_equip_their_patrols_from_day_six_and_again_from_day_fourteen() {
    let (mut c, _) = Campaign::prototype();
    let mut news = Vec::new();
    while c.day() <= FULL_DAY {
        let day = c.day();
        let open: Vec<_> = c.districts().iter().map(|d| d.id).collect();
        for district in open {
            let mut attempt = c.clone();
            let Ok(plan) = attempt.launch(district) else {
                continue;
            };
            match plan.issue {
                Some(issue) => {
                    assert_eq!(issue.grade, Grade::on(day));
                    assert_ne!(issue.employer, plan.context.district_owner);
                }
                None => assert!(plan.graft.is_some(), "only a scripted case has none"),
            }
        }
        news.extend(
            c.wait()
                .unwrap()
                .into_iter()
                .filter(|e| matches!(e, CityEvent::PatrolsEquipped(_)))
                .map(|e| (c.day(), e)),
        );
    }
    assert_eq!(
        news,
        [
            (HOUSE_DAY, CityEvent::PatrolsEquipped(Grade::House)),
            (FULL_DAY, CityEvent::PatrolsEquipped(Grade::Full)),
        ]
    );
}

#[test]
fn a_patrol_carries_its_employers_kit() {
    for (employer, kit) in [
        (PAX, Kit::Drilled),
        (RESERVE, Kit::LongGun),
        (POWER_UTILITY, Kit::Sealed),
        (BIOTECH_HOUSE, Kit::Sealed),
        (CAISSON, Kit::Plated),
    ] {
        for grade in Grade::ALL {
            let state = section(employer, grade, 0);
            let patrol = patrol(&state);
            assert!(patrol.iter().all(|u| u.kind() == UnitKind::Standard));
            let (armed, rest): (Vec<_>, Vec<_>) = patrol.iter().partition(|u| u.weapon().is_some());
            let [gunman] = armed[..] else {
                panic!("one gun on every patrol, not {}", armed.len());
            };
            if grade == Grade::Street {
                assert_eq!(gunman.weapon(), Some(PISTOL));
                assert!(!gunman.is_drilled());
            } else {
                assert_eq!(gunman.weapon(), Some(kit.weapon()));
                assert_eq!(gunman.is_drilled(), kit == Kit::Drilled);
            }
            // The others get the employer's protection last.
            let worn = |given: bool| {
                if given {
                    kit.armour(grade)
                } else {
                    Armour::None
                }
            };
            let suits = |u: &Unit| (u.suit(), u.armour());
            let suit = worn(grade > Grade::Street);
            assert_eq!(suits(gunman), (suit, suit.points()));
            let suit = worn(grade == Grade::Full);
            assert!(rest.iter().all(|u| suits(u) == (suit, suit.points())));
            assert!(rest.iter().all(|u| !u.is_drilled()));
        }
    }
}

#[test]
fn a_dispatch_without_an_issue_keeps_the_old_patrol() {
    let mut old = ordinary();
    old.issue = None;
    let mut street = old;
    street.issue = Some(Issue {
        employer: PAX,
        grade: Grade::Street,
        gifts: Gifts::default(),
        signature: None,
    });
    assert_eq!(state_hash(&old.start()), state_hash(&street.start()));

    let (mut c, _) = Campaign::prototype();
    while c.day() < HOUSE_DAY {
        c.wait().unwrap();
    }
    let district = c
        .districts()
        .iter()
        .map(|d| d.id)
        .find(|&d| c.incident(d).is_some_and(|i| i.graft.is_none()))
        .unwrap();
    let current = c.launch(district).unwrap();
    let recalled = c.play_without(sim::city::Rule::Issue).unwrap();
    assert!(current.issue.is_some());
    assert_eq!(recalled.issue, None);
    assert_eq!(c.mission(), Some(recalled));
    assert_ne!(
        state_hash(&current.start()),
        state_hash(&recalled.start()),
        "the hash covers the kit"
    );
}

#[test]
fn some_of_the_patrol_has_already_turned_where_the_sleeper_has_spread() {
    let count = |grade, spread| {
        let state = section(RESERVE, grade, spread);
        let patrol = patrol(&state);
        assert_eq!(patrol.len(), 3, "a turned member replaces a person");
        let turned: Vec<_> = patrol
            .iter()
            .filter(|u| u.kind() == UnitKind::Window)
            .collect();
        assert!(turned.iter().all(|u| u.hp() == WINDOW_HP));
        // The first round follows the initiative they have now.
        let b = state.battle().unwrap();
        let next = b.active().and_then(|id| b.unit(id)).unwrap();
        assert!(b.units().all(|u| u.initiative() <= next.initiative()));
        turned.len()
    };
    for spread in [0, INFILTRATED, FLOODED] {
        assert_eq!(
            count(Grade::Street, spread),
            0,
            "none in the first missions"
        );
    }
    assert_eq!(count(Grade::House, INFILTRATED - 1), 0);
    assert_eq!(count(Grade::House, FLOODED), 1);
    assert_eq!(count(Grade::Full, INFILTRATED), 1);
    assert_eq!(count(Grade::Full, FLOODED), 2);
}

#[test]
fn a_turned_patrol_member_keeps_the_kit() {
    let mut armed = 0;
    for seed in 0..6 {
        let mut plan = ordinary();
        plan.seed = seed;
        plan.issue = Some(Issue {
            employer: RESERVE,
            grade: Grade::Full,
            gifts: Gifts::default(),
            signature: None,
        });
        plan.conditions = Some(Conditions {
            secrecy: MAX_LEVEL,
            spread: INFILTRATED,
        });
        for unit in patrol(&plan.start()) {
            assert_eq!(unit.suit(), Armour::Vest);
            if unit.kind() == UnitKind::Window && unit.weapon().is_some() {
                assert_eq!(unit.weapon(), Some(MARKSMAN_RIFLE));
                armed += 1;
            }
        }
    }
    assert!(
        (1..6).contains(&armed),
        "sometimes it is the one with the gun"
    );
}

#[test]
fn a_drilled_gunman_keeps_a_shot_for_whoever_moves_next() {
    let mut grid = crated();
    let drilled = foe(3, 4).with_kit(Kit::Drilled, Grade::House);
    let mut b = Battle::new(vec![drilled, agent(8, 4)]);
    let plan = plan_turn(&grid, &b);
    assert_eq!(
        plan,
        [
            Command::Shoot {
                unit: FOE,
                target: AGENT
            },
            Command::Watch { unit: FOE },
        ]
    );
    // The game plans again once a shot has landed.
    b.apply(&mut grid, plan[0]).unwrap();
    assert_eq!(plan_turn(&grid, &b), plan[1..]);
    b.apply(&mut grid, plan[1]).unwrap();
    assert!(b.unit(FOE).unwrap().watching());
    assert_eq!(b.active(), Some(AGENT));
    b.apply(
        &mut grid,
        Command::Move {
            unit: AGENT,
            to: at(8, 5),
        },
    )
    .unwrap();
    assert!(
        !b.unit(FOE).unwrap().watching(),
        "the step drew the kept shot"
    );
}

#[test]
fn an_undrilled_gunman_fires_everything() {
    let grid = crated();
    for kit in [Kit::Sealed, Kit::Plated] {
        let b = Battle::new(vec![foe(3, 4).with_kit(kit, Grade::Full), agent(8, 4)]);
        assert!(
            !plan_turn(&grid, &b)
                .iter()
                .any(|c| matches!(c, Command::Watch { .. }))
        );
    }
}

#[test]
fn a_window_with_a_gun_stands_in_the_open_and_shoots_badly() {
    let grid = crated();
    // The crate is two steps away. A person walks to it.
    let person = foe(3, 6).with_weapon(PISTOL);
    let window = person.clone().with_kind(UnitKind::Window);
    let target = agent(8, 4);
    let chance = |shooter: &Unit| shot_preview(&grid, shooter, &target).unwrap().chance;
    assert_eq!(chance(&person) - chance(&window), WINDOW_AIM_PENALTY);

    let plan = |shooter: Unit| plan_turn(&grid, &Battle::new(vec![shooter, target.clone()]));
    assert!(matches!(plan(person)[0], Command::Move { .. }));
    let shot = Command::Shoot {
        unit: FOE,
        target: AGENT,
    };
    assert_eq!(plan(window), [shot, shot, Command::EndTurn]);

    // It never goes on Guard, however well the person was trained.
    let drilled = foe(3, 4)
        .with_kit(Kit::Drilled, Grade::Full)
        .with_kind(UnitKind::Window);
    assert!(!drilled.is_drilled());
    assert!(
        !plan(drilled)
            .iter()
            .any(|c| matches!(c, Command::Watch { .. }))
    );
}

#[test]
fn a_window_too_far_away_to_hit_anything_walks_on() {
    let grid = crated();
    let window = foe(1, 6)
        .with_kit(Kit::Sealed, Grade::House)
        .with_kind(UnitKind::Window);
    let b = Battle::new(vec![window, agent(8, 6)]);
    let plan = plan_turn(&grid, &b);
    assert!(matches!(plan[0], Command::Move { .. }), "{plan:?}");
}

#[test]
fn a_resident_who_turns_still_holds_the_pistol() {
    for armed in [false, true] {
        let mut grid = crated();
        let person = Civilian::new(CivilianId(1), at(10, 7), Affiliation::Public)
            .with_nature(Nature::Window);
        let person = if armed { person.with_pistol() } else { person };
        // A horror in plain sight.
        let horror = foe(12, 7).with_kind(UnitKind::Vatborn);
        let mut b = Battle::with_civilians(vec![horror, agent(0, 0)], vec![person]);
        for _ in 0..2 {
            b.apply(&mut grid, Command::EndTurn).unwrap();
        }
        let turned = b.units().find(|u| u.kind() == UnitKind::Window).unwrap();
        assert_eq!(turned.weapon(), armed.then_some(PISTOL));
        assert_eq!(turned.hp(), WINDOW_HP);
    }
}

#[test]
fn a_gun_never_gives_a_window_away() {
    let mut armed_window = false;
    let mut armed_person = false;
    let mut unarmed_window = false;
    for seed in 0..12 {
        let mut plan = ordinary();
        plan.seed = seed;
        plan.conditions = Some(Conditions {
            secrecy: MAX_LEVEL,
            spread: INFILTRATED,
        });
        plan.issue = Some(Issue {
            employer: PAX,
            grade: Grade::House,
            gifts: Gifts::default(),
            signature: None,
        });
        let state = plan.start();
        let crowd = state.battle().unwrap().crowd().present();
        let armed: Vec<_> = crowd.iter().filter(|c| c.weapon().is_some()).collect();
        assert_eq!(armed.len(), Grade::House.armed_residents());
        armed_window |= armed.iter().any(|c| c.nature() == Nature::Window);
        armed_person |= armed.iter().any(|c| c.nature() == Nature::Human);
        unarmed_window |= crowd
            .iter()
            .any(|c| c.nature() == Nature::Window && c.weapon().is_none());
    }
    assert!(armed_window && armed_person && unarmed_window);
}

#[test]
fn a_plated_patrol_resists_a_shove_and_walks_slowly() {
    let mut grid = crated();
    let plated = foe(3, 6).with_kit(Kit::Plated, Grade::House);
    assert_eq!(foe(3, 6).knockback_distance(1), 1);
    assert_eq!(plated.knockback_distance(1), 0);
    // Its price is a slower walk.
    let step = |unit: Unit| {
        Battle::new(vec![unit, agent(13, 6)])
            .movement_cost(&grid, FOE, at(3, 6), at(4, 6))
            .unwrap()
    };
    assert!(step(plated.clone()) > step(foe(3, 6)));
    let mut b = Battle::new(vec![plated, agent(4, 6)]);
    b.apply(&mut grid, Command::EndTurn).unwrap();
    b.apply(
        &mut grid,
        Command::Attack {
            unit: AGENT,
            target: FOE,
        },
    )
    .unwrap();
    assert_eq!(b.unit(FOE).unwrap().hp(), 8, "the plate took the blow");
}
