//! End-to-end checks for exposure, direct map shots and seeded open misses.
use sim::{
    battle::{Battle, Command, Side, Unit},
    civilians::{Affiliation, Civilian, CivilianId},
    events::{Event, apply_with_events},
    fog::Facing,
    grid::{
        Embedded, EmbeddedSystem, FactionId, GridPos, MapPart, Material, PartKind, Surface,
        TileGridBuilder,
    },
    ranged::{self, CARBINE, Stray},
    replay::{Command as Order, Rng, SimState, replay, state_hash},
    scrutiny,
    turn::UnitId,
};

const fn p(x: u16, y: u16) -> GridPos {
    GridPos { x, y, z: 0 }
}
const FROM: GridPos = p(1, 3);
const TO: GridPos = p(6, 3);
const SHOT: Order = Order::Battle(Command::Shoot {
    unit: UnitId(1),
    target: UnitId(2),
});
fn part(at: GridPos) -> Order {
    Order::Battle(Command::ShootPart {
        unit: UnitId(1),
        at,
    })
}

fn scene(seed: u64, extra: Option<Unit>, person: Option<GridPos>, wall: GridPos) -> SimState {
    let mut grid = TileGridBuilder::new(12, 8, 1);
    for x in 0..12 {
        for y in 0..8 {
            let pos = p(x, y);
            let mut cell = MapPart {
                kind: PartKind::Floor,
                material: Material::Concrete,
                hp: 4,
                owner: None,
                value: 0,
                embedded: None,
            };
            if pos == wall {
                cell.kind = PartKind::Wall;
                cell.owner = Some(FactionId(8));
                cell.value = 15;
                cell.embedded = Some(Embedded {
                    system: EmbeddedSystem::WaterMain,
                    owner: Some(FactionId(9)),
                    value: 40,
                });
            }
            grid.place(pos, cell);
        }
    }
    let mut units = vec![
        Unit::with_facing(UnitId(1), Side::Squad, FROM, 10, 10, Facing::East).with_weapon(CARBINE),
        Unit::new(UnitId(2), Side::Enemy, TO, 8, 2),
    ];
    units.extend(extra);
    let civilians = person
        .map(|at| Civilian::new(CivilianId(1), at, Affiliation::Public))
        .into_iter()
        .collect();
    SimState::mission(
        grid.build(),
        seed,
        Battle::with_civilians(units, civilians),
        0,
    )
}

#[test]
fn direct_map_shot_is_certain_and_charges_both_owners_without_rng() {
    let wall = p(5, 2);
    let start = scene(0, None, None, wall);
    let mut s = start.clone();
    let events = apply_with_events(&mut s, &part(wall)).unwrap();
    assert!(
        matches!(&events[..],[Event::ShotPart(hit)] if hit.at==wall && hit.destroyed && hit.damage==4)
    );
    assert_eq!(s.rng_position(), start.rng_position());
    assert_eq!(s.battle().unwrap().ap(UnitId(1)), 2);
    assert_eq!(
        s.collateral(),
        &[(FactionId(8), 15), (FactionId(9), 40)].into()
    );
    assert_eq!(
        s.event_scrutiny(),
        scrutiny::GUNFIRE_ROUND + scrutiny::BURST
    );
    assert_eq!(s.grid().surface(wall), Some(Surface::Water));
    assert_eq!(state_hash(&s), state_hash(&replay(start, &[part(wall)])));
    assert!(apply_with_events(&mut s, &part(wall)).is_err());
    assert_eq!(s.battle().unwrap().ap(UnitId(1)), 2);
}

#[test]
fn direct_shots_require_a_visible_in_range_part_and_ap() {
    for wall in [p(0, 3), p(11, 3), p(4, 3)] {
        let mut s = scene(1, None, None, wall);
        if wall == p(4, 3) {
            assert!(apply_with_events(&mut s, &SHOT).is_err());
            for _ in 0..5 {
                let turn = Order::Battle(Command::Turn {
                    unit: UnitId(1),
                    facing: Facing::East,
                });
                apply_with_events(&mut s, &turn).unwrap();
            }
        }
        let ap = s.battle().unwrap().ap_units(UnitId(1));
        for cell in [wall, TO, p(55, 55)] {
            assert!(apply_with_events(&mut s, &part(cell)).is_err());
        }
        assert_eq!(s.event_scrutiny(), 0);
        assert_eq!(s.rng_position(), 1);
        assert_eq!(s.battle().unwrap().ap_units(UnitId(1)), ap);
        assert_eq!(s.grid().get(wall).unwrap().hp, 4);
    }
}

// SplitMix64 draws (hit roll, direction index) for these fixtures.
const MISS_EAST: u64 = 4; // (78, 0)
const MISS_SOUTH: u64 = 35; // (95, 2)

#[test]
fn open_miss_traces_the_first_contact_and_can_hit_either_side() {
    for side in [Side::Squad, Side::Enemy] {
        let other = Unit::new(UnitId(3), side, p(3, 3), 4, 1);
        let start = scene(MISS_EAST, Some(other), Some(p(7, 3)), p(6, 4));
        let b = start.battle().unwrap();
        let contacts = ranged::strays(start.grid(), b, FROM, TO, |_| true);
        assert_eq!(contacts[0], Stray::Combatant(p(3, 3), UnitId(3)));
        assert_eq!(
            ranged::strays(start.grid(), b, FROM, TO, |at| at != p(3, 3))[0],
            Stray::Lost
        );
        let mut s = start.clone();
        let events = apply_with_events(&mut s, &SHOT).unwrap();
        assert!(
            matches!(&events[..],[Event::Missed{..},Event::StrayUnit{friendly,damage:4,..},Event::Killed{unit:UnitId(3)}] if *friendly==(side==Side::Squad))
        );
        assert_eq!(s.battle().unwrap().unit(UnitId(2)).unwrap().hp(), 8);
        assert_eq!(s.battle().unwrap().crowd().hurt(), 0);
        let mut rng = Rng::new(MISS_EAST);
        rng.next_u64();
        rng.next_u64();
        assert_eq!(s.rng_position(), rng.position());
        assert_eq!(state_hash(&s), state_hash(&replay(start, &[SHOT])));
    }
}

#[test]
fn a_stray_can_injure_a_civilian_or_burst_the_previewed_main() {
    let wall = p(6, 4);
    let civilian = p(7, 3);
    for seed in [MISS_EAST, MISS_SOUTH] {
        let mut s = scene(seed, None, Some(civilian), wall);
        let paths = ranged::strays(s.grid(), s.battle().unwrap(), FROM, TO, |_| true);
        assert_eq!(paths[0], Stray::Civilian(civilian));
        assert_eq!(paths[2], Stray::Part(wall));
        let events = apply_with_events(&mut s, &SHOT).unwrap();
        if seed == MISS_EAST {
            assert!(matches!(events[1],Event::StrayCivilian{at} if at==civilian));
            assert_eq!(s.battle().unwrap().crowd().hurt(), 1);
            let person = &s.battle().unwrap().crowd().present()[0];
            assert_eq!(person.hp(), 0);
            assert_eq!(person.down(), Some(sim::soldiers::Down::Bleeding(3)));
            assert_eq!(
                s.event_scrutiny(),
                scrutiny::INJURY + scrutiny::GUNFIRE_ROUND
            );
            assert!(s.collateral().is_empty());
        } else {
            assert!(matches!(events[1],Event::StrayPart(hit) if hit.at==wall && hit.destroyed));
            assert_eq!(s.battle().unwrap().crowd().hurt(), 0);
            assert_eq!(s.collateral().len(), 2);
        }
    }
}

#[test]
fn legacy_shots_keep_their_old_cover_and_single_draw() {
    let wall = p(5, 4);
    let mut s = scene(MISS_EAST, None, None, wall);
    let b = s.battle().unwrap();
    assert_eq!(
        ranged::shot_preview(
            s.grid(),
            b.unit(UnitId(1)).unwrap(),
            b.unit(UnitId(2)).unwrap()
        )
        .unwrap()
        .cover,
        None
    );
    let events = apply_with_events(
        &mut s,
        &Order::Battle(Command::LegacyShoot {
            unit: UnitId(1),
            target: UnitId(2),
        }),
    )
    .unwrap();
    assert!(matches!(events[1],Event::HitCover(hit) if hit.at==wall));
    let mut rng = Rng::new(MISS_EAST);
    rng.next_u64();
    assert_eq!(s.rng_position(), rng.position());
}
