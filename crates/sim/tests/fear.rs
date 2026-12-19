//! Civilians flee violence they see and noise they hear (ADR 0025). Fear only changes how
//! they move: it never makes a witness. An unturned Window ignores it, and the press never
//! flee. Each test hides the enemy from every civilian, so no one flees a horror instead.

use proptest::prelude::*;
use sim::battle::{Battle, Command, Side, Unit};
use sim::civilians::{
    Affiliation, Awareness, CRASH_RADIUS, Civilian, CivilianId, LEVEL_NOISE, Movement, Nature,
    PANIC_RADIUS,
};
use sim::grid::{
    Embedded, EmbeddedSystem, GridPos, MapPart, Material, PartKind, TileGrid, TileGridBuilder,
};
use sim::turn::UnitId;

fn at(x: u16, y: u16) -> GridPos {
    GridPos { x, y, z: 0 }
}

fn part(kind: PartKind, hp: u16, embedded: Option<EmbeddedSystem>) -> MapPart {
    MapPart {
        kind,
        material: Material::Concrete,
        owner: None,
        value: 10,
        hp,
        embedded: embedded.map(|system| Embedded {
            system,
            owner: None,
            value: 0,
        }),
    }
}

/// A `w` x `d` floor on every level, with `walls`, `props` (each broken by one attack),
/// and `exits`.
fn map(
    w: u16,
    d: u16,
    levels: u8,
    walls: &[GridPos],
    props: &[(GridPos, Option<EmbeddedSystem>)],
    exits: &[GridPos],
) -> TileGrid {
    let mut b = TileGridBuilder::new(w, d, levels);
    for z in 0..levels {
        for y in 0..d {
            for x in 0..w {
                b.place(GridPos { x, y, z }, part(PartKind::Floor, 5, None));
            }
        }
    }
    for p in walls {
        b.place(*p, part(PartKind::Wall, 50, None));
    }
    for (p, system) in props {
        let kind = if system.is_some() {
            PartKind::Wall
        } else {
            PartKind::Prop
        };
        b.place(*p, part(kind, 4, *system));
    }
    for p in exits {
        b.exit(*p);
    }
    b.build()
}

fn citizen(id: u16, pos: GridPos) -> Civilian {
    Civilian::new(CivilianId(id), pos, Affiliation::Public)
}

/// A squad unit at `squad` that acts first, an enemy at `enemy`, and `civilians`.
fn battle(squad: GridPos, enemy: GridPos, civilians: Vec<Civilian>) -> Battle {
    Battle::with_civilians(
        vec![
            Unit::new(UnitId(1), Side::Squad, squad, 10, 9),
            Unit::new(UnitId(2), Side::Enemy, enemy, 10, 5),
        ],
        civilians,
    )
}

fn break_part(b: &mut Battle, g: &mut TileGrid, at: GridPos) {
    let r = b.apply(
        g,
        Command::AttackPart {
            unit: UnitId(1),
            at,
        },
    );
    assert!(r.is_ok(), "{r:?}");
}

fn round(b: &mut Battle, g: &mut TileGrid) {
    let start = b.round_number();
    while b.round_number() == start {
        assert!(b.apply(g, Command::EndTurn).is_ok());
    }
}

fn civ(b: &Battle, id: u16) -> Option<Civilian> {
    b.crowd()
        .present()
        .iter()
        .chain(b.crowd().evacuated())
        .find(|c| c.id() == CivilianId(id))
        .copied()
}

#[test]
fn a_crash_is_heard_within_its_radius_and_a_level_counts_four_more() {
    // A water main at (2, 2) is broken from (1, 2). A wall at x = 5 hides it from the
    // civilians east of it; the enemy waits west of the wall, out of their sight.
    let walls: Vec<GridPos> = (0..5).map(|y| at(5, y)).collect();
    let main = at(2, 2);
    let mut g = map(
        16,
        5,
        2,
        &walls,
        &[(main, Some(EmbeddedSystem::WaterMain))],
        &[],
    );
    let up = |x, y| GridPos { x, y, z: 1 };
    let mut b = battle(
        at(1, 2),
        at(0, 0),
        vec![
            citizen(1, at(2 + CRASH_RADIUS, 2)),
            citizen(2, at(2 + CRASH_RADIUS + 1, 4)),
            citizen(3, up(2 + CRASH_RADIUS - LEVEL_NOISE, 2)),
            citizen(4, up(2 + CRASH_RADIUS - LEVEL_NOISE + 1, 4)),
        ],
    );
    break_part(&mut b, &mut g, main);
    let moving = |id| civ(&b, id).unwrap().movement();
    assert_eq!(moving(1), Movement::Fleeing, "6 tiles away hears it");
    assert_eq!(
        civ(&b, 1).unwrap().fear(),
        Some(main),
        "and fears where it happened"
    );
    assert_eq!(moving(2), Movement::Staying, "7 tiles away does not");
    assert_eq!(moving(3), Movement::Fleeing, "2 tiles and a level up is 6");
    assert_eq!(moving(4), Movement::Staying, "3 tiles and a level up is 7");
    for id in 1..=4 {
        assert_eq!(
            civ(&b, id).unwrap().awareness(),
            Awareness::Unaware,
            "fear is no witness"
        );
    }
}

#[test]
fn violence_in_sight_frightens_beyond_hearing_but_not_behind_a_wall() {
    // A prop broken at (1, 1) is a crash, heard 6 tiles away. Civilian 1, 8 tiles east in
    // the open row, sees it; civilian 2, 9 tiles away behind a wall, neither sees nor hears
    // it. The enemy waits behind the wall at x = 12.
    let mut walls = vec![at(5, 3), at(6, 3), at(7, 3), at(8, 3)];
    walls.extend((0..5).map(|y| at(12, y)));
    let mut g = map(14, 5, 1, &walls, &[(at(1, 1), None)], &[]);
    let mut b = battle(
        at(0, 1),
        at(13, 0),
        vec![citizen(1, at(9, 1)), citizen(2, at(7, 4))],
    );
    break_part(&mut b, &mut g, at(1, 1));
    assert_eq!(civ(&b, 1).unwrap().awareness(), Awareness::Unaware);
    assert_eq!(
        civ(&b, 1).unwrap().movement(),
        Movement::Fleeing,
        "saw the violence"
    );
    assert_eq!(
        civ(&b, 2).unwrap().movement(),
        Movement::Staying,
        "heard nothing, saw nothing"
    );
}

#[test]
fn a_shot_is_heard_eight_tiles_from_the_shooter() {
    // A wall along y = 2 hides the duel in rows 0 and 1 from the civilians below it.
    let walls: Vec<GridPos> = (0..20).map(|x| at(x, 2)).collect();
    let mut g = map(20, 5, 1, &walls, &[], &[]);
    let shooter = at(2, 0);
    let mut b = Battle::with_civilians(
        vec![
            Unit::new(UnitId(1), Side::Squad, shooter, 10, 9).with_weapon(sim::ranged::CARBINE),
            Unit::new(UnitId(2), Side::Enemy, at(6, 0), 10, 5),
        ],
        // 5 + 3 = 8 tiles from the shooter, and 6 + 3 = 9.
        vec![citizen(1, at(7, 3)), citizen(2, at(8, 3))],
    );
    let shot = Command::Shoot {
        unit: UnitId(1),
        target: UnitId(2),
    };
    assert!(b.apply_with_hit(&mut g, shot, false).is_ok());
    assert_eq!(civ(&b, 1).unwrap().movement(), Movement::Fleeing);
    assert_eq!(
        civ(&b, 1).unwrap().fear(),
        Some(shooter),
        "afraid of where the shot came from"
    );
    assert_eq!(civ(&b, 2).unwrap().movement(), Movement::Staying);
    assert_eq!(civ(&b, 1).unwrap().awareness(), Awareness::Unaware);
}

#[test]
fn a_part_damaged_but_not_broken_frightens_who_sees_it() {
    // ADR 0025, as amended 2026-12-19: a hit that damages a part in full view startles the
    // civilians who see it, even though nothing breaks. A tough wall at (1, 1) takes the
    // hit and stands; the civilian at (3, 1) sees it and flees from it.
    let walls = [at(1, 1), at(10, 0), at(10, 1), at(10, 2)];
    let mut g = map(12, 3, 1, &walls, &[], &[]);
    let mut b = battle(at(0, 1), at(11, 2), vec![citizen(1, at(3, 1))]);
    break_part(&mut b, &mut g, at(1, 1));
    assert_eq!(g.get(at(1, 1)).map(|p| p.kind), Some(PartKind::Wall));
    assert_eq!(civ(&b, 1).unwrap().movement(), Movement::Fleeing);
    // The fear points at the act's place: the part that was hit, not the attacker.
    assert_eq!(civ(&b, 1).unwrap().fear(), Some(at(1, 1)));
}

#[test]
fn a_part_damaged_but_not_broken_does_not_frighten_one_behind_a_wall() {
    // The same hit, but a wall stands between the civilian and the hit: a civilian who
    // cannot see it is not frightened, so the damage is seen only where it can be seen.
    let walls = [
        at(1, 1),
        at(2, 0),
        at(2, 1),
        at(2, 2),
        at(10, 0),
        at(10, 1),
        at(10, 2),
    ];
    let mut g = map(12, 3, 1, &walls, &[], &[]);
    let mut b = battle(at(0, 1), at(11, 2), vec![citizen(1, at(5, 1))]);
    break_part(&mut b, &mut g, at(1, 1));
    assert_eq!(civ(&b, 1).unwrap().movement(), Movement::Staying);
}

/// A 12 x 5 street with a prop at (2, 1) broken from (2, 0), and a wall along y = 3 that
/// hides the enemy at (0, 4).
fn street(exits: &[GridPos], civilian: GridPos) -> (TileGrid, Battle) {
    let walls: Vec<GridPos> = (0..12).map(|x| at(x, 3)).collect();
    let g = map(12, 5, 1, &walls, &[(at(2, 1), None)], exits);
    let b = battle(at(2, 0), at(0, 4), vec![citizen(1, civilian)]);
    (g, b)
}

#[test]
fn a_frightened_civilian_runs_for_the_exit_away_from_the_danger() {
    // The west exit is nearer (5 steps) but lies past the crash; the east one is 6 away.
    let (mut g, mut b) = street(&[at(0, 1), at(11, 1)], at(5, 1));
    break_part(&mut b, &mut g, at(2, 1));
    round(&mut b, &mut g);
    assert_eq!(
        civ(&b, 1).unwrap().pos(),
        at(7, 1),
        "two steps east, away from the crash"
    );
}

#[test]
fn with_every_exit_closer_to_the_danger_it_takes_the_nearest() {
    let (mut g, mut b) = street(&[at(0, 1)], at(5, 1));
    break_part(&mut b, &mut g, at(2, 1));
    round(&mut b, &mut g);
    assert!(
        civ(&b, 1).unwrap().pos().x < 5,
        "moved to {:?}",
        civ(&b, 1).unwrap().pos()
    );
}

#[test]
fn panic_spreads_one_ring_per_round_within_its_radius() {
    // A wall at x = 3 hides the crash at (1, 1) from everyone east of it. Civilian 1, 5
    // tiles away, hears it. Civilian 2 is out of hearing but 3 tiles (2 + 1) from
    // civilian 1; civilian 3 is 4 tiles (3 + 1) from it.
    let walls: Vec<GridPos> = (0..3).map(|y| at(3, y)).collect();
    let mut g = map(14, 3, 1, &walls, &[(at(1, 1), None)], &[at(13, 1)]);
    let a = at(6, 1);
    let mut b = battle(
        at(0, 1),
        at(0, 0),
        vec![
            citizen(1, a),
            citizen(2, at(5 + PANIC_RADIUS, 0)),
            citizen(3, at(6 + PANIC_RADIUS, 2)),
        ],
    );
    break_part(&mut b, &mut g, at(1, 1));
    assert_eq!(civ(&b, 1).unwrap().movement(), Movement::Fleeing);
    assert_eq!(
        civ(&b, 2).unwrap().movement(),
        Movement::Staying,
        "out of hearing"
    );
    round(&mut b, &mut g);
    let second = civ(&b, 2).unwrap();
    assert_eq!(second.movement(), Movement::Fleeing, "saw civilian 1 run");
    assert_eq!(second.fear(), Some(at(1, 1)), "afraid of the same cell");
    assert_eq!(
        second.pos(),
        at(5 + PANIC_RADIUS, 0),
        "but starts next phase"
    );
    assert_eq!(
        civ(&b, 3).unwrap().movement(),
        Movement::Staying,
        "4 tiles is too far"
    );
    round(&mut b, &mut g);
    assert_ne!(
        civ(&b, 2).unwrap().pos(),
        at(5 + PANIC_RADIUS, 0),
        "now it runs"
    );
}

#[test]
fn windows_and_the_press_stand_firm() {
    // The same crash as above, heard by a Window and a press civilian 2 tiles away.
    let walls: Vec<GridPos> = (0..3).map(|y| at(3, y)).collect();
    let mut g = map(14, 3, 1, &walls, &[(at(1, 1), None)], &[at(13, 1)]);
    let mut b = battle(
        at(0, 1),
        at(0, 0),
        vec![
            citizen(1, at(5, 1)),
            citizen(2, at(5, 0)).with_nature(Nature::Window),
            Civilian::press(CivilianId(3), at(5, 2)),
        ],
    );
    break_part(&mut b, &mut g, at(1, 1));
    round(&mut b, &mut g);
    assert_eq!(civ(&b, 1).unwrap().movement(), Movement::Fleeing);
    assert_eq!(
        civ(&b, 2).unwrap().movement(),
        Movement::Staying,
        "an unturned Window stays"
    );
    assert_eq!(civ(&b, 2).unwrap().fear(), None);
    assert_eq!(
        civ(&b, 3).unwrap().movement(),
        Movement::Staying,
        "the press never flee"
    );
}

proptest! {
    /// Fear never makes a witness: with the enemy out of every civilian's sight, breaking
    /// any of the props in reach leaves the witness count at zero, however many civilians
    /// heard it.
    #[test]
    fn noise_never_makes_a_witness(
        props in proptest::collection::btree_set(3u16..6, 1..4),
        people in proptest::collection::btree_set((0u16..10, 0u16..3), 1..8),
    ) {
        let walls: Vec<GridPos> = (0..10).map(|x| at(x, 3)).collect();
        let parts: Vec<(GridPos, Option<EmbeddedSystem>)> =
            props.iter().map(|x| (at(*x, 1), None)).collect();
        let mut g = map(10, 5, 1, &walls, &parts, &[at(0, 0)]);
        let squad = at(4, 0);
        let civilians = people
            .iter()
            .map(|(x, y)| at(*x, *y))
            .filter(|p| *p != squad && !parts.iter().any(|(q, _)| q == p))
            .enumerate()
            .map(|(i, p)| citizen(u16::try_from(i).unwrap_or(0) + 1, p))
            .collect();
        let mut b = battle(squad, at(0, 4), civilians);
        for x in &props {
            let order = Command::AttackPart { unit: UnitId(1), at: at(*x, 1) };
            if b.apply(&mut g, order).is_err() {
                round(&mut b, &mut g);
                prop_assert!(b.apply(&mut g, order).is_ok());
            }
        }
        round(&mut b, &mut g);
        prop_assert_eq!(b.crowd().witnesses().count(), 0);
    }
}
