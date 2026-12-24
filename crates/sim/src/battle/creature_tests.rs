//! Technology from the Stoker and the Vatborn in a fight (ADR 0016): cell carbines, field
//! stims and muscle grafts.
use super::*;
use crate::equipment::{Armour, Belt, Item, Loadout, MainWeapon, Pouch};
use crate::fog::Facing;
use crate::grid::{Material, TileGridBuilder};
use crate::projects::{Briefing, Project};
use crate::prototype_map::part;
use crate::ranged::{CELL_CARBINE, CELL_SHOTS, Stray};
use crate::soldiers::{Down, Lineup, Soldier, WAKE_HP};

const A: UnitId = UnitId(1);
const B: UnitId = UnitId(2);
const E: UnitId = UnitId(10);
const CELL: Item = Item::Main(MainWeapon::CellCarbine);

fn at(x: u16, y: u16) -> GridPos {
    GridPos { x, y, z: 0 }
}

/// A 9 x 3 floor with water on `wet`.
fn street(wet: &[GridPos]) -> TileGrid {
    let mut map = TileGridBuilder::new(9, 3, 1);
    for y in 0..3 {
        for x in 0..9 {
            map.place(at(x, y), part(PartKind::Floor, Material::Concrete, None, 0));
        }
    }
    let mut grid = map.build();
    for &p in wet {
        grid.hit(p, crate::grid::Element::Water);
    }
    grid
}

fn wielding(main: MainWeapon, known: &[Project]) -> Unit {
    Unit::with_facing(A, Side::Squad, at(1, 1), 10, 9, Facing::East)
        .with_briefing(Briefing::of(known.iter().copied()))
        .with_loadout(Loadout::default().with(Item::Main(main)))
}

fn foe(p: GridPos) -> Unit {
    Unit::new(E, Side::Enemy, p, 40, 1)
}

fn live(grid: &TileGrid) -> Vec<GridPos> {
    let cells = grid.iter().map(|(p, _)| p);
    cells.filter(|&p| crate::silt::is_live(grid, p)).collect()
}

const SHOOT: Command = Command::Shoot { unit: A, target: E };

#[test]
fn a_cell_shot_makes_the_water_under_its_target_live() {
    let pool = [at(4, 1), at(5, 1), at(5, 2)];
    let apart = at(8, 0);
    for (main, expected) in [
        (MainWeapon::CellCarbine, &pool[..]),
        (MainWeapon::Carbine, &[]),
    ] {
        let mut grid = street(&[pool[0], pool[1], pool[2], apart]);
        let mut b = Battle::new(vec![wielding(main, &[]), foe(at(4, 1))]);
        let mut forecast = b.live_water(&grid, A, ShotMode::Standard, [at(4, 1)]);
        forecast.sort_unstable();
        let effects = b
            .apply_recording_effects(&mut grid, SHOOT, AttackRoll::Hit, |_, _, _, _, _| {
                AttackRoll::Hit
            })
            .unwrap();
        let mut wet = live(&grid);
        wet.sort_unstable();
        assert_eq!(wet, expected, "{main:?}");
        assert_eq!(forecast, expected);
        let cue = Event::WaterLive {
            at: at(4, 1),
            cells: 3,
        };
        assert_eq!(effects.events.contains(&cue), !expected.is_empty());
    }
}

#[test]
fn a_cell_shot_kills_silt_in_the_same_pool_and_a_dry_or_lost_one_does_nothing() {
    let pool = [at(5, 1), at(6, 1), at(7, 1)];
    let silt = UnitId(11);
    let scene = |wet: &[GridPos]| {
        let units = vec![
            wielding(MainWeapon::CellCarbine, &[]),
            foe(at(5, 1)),
            crate::silt::silt(silt, at(7, 1), 2),
        ];
        (Battle::new(units), street(wet))
    };
    let shoot = |b: &mut Battle, g: &mut TileGrid, roll| {
        b.apply_recording_effects(g, SHOOT, roll, |_, _, _, _, _| AttackRoll::Hit)
            .unwrap();
    };
    let (mut b, mut g) = scene(&pool);
    shoot(&mut b, &mut g, AttackRoll::Hit);
    assert!(b.unit(silt).is_none(), "the whole pool is live");
    for (wet, roll) in [
        (&pool[..], AttackRoll::Stray(Stray::Lost)),
        (&pool[1..], AttackRoll::Hit),
    ] {
        let (mut b, mut g) = scene(wet);
        shoot(&mut b, &mut g, roll);
        assert!(b.unit(silt).is_some() && live(&g).is_empty());
    }
}

#[test]
fn a_cell_holds_four_shots_and_a_heat_cell_never_runs_out() {
    for known in [&[][..], &[Project::HeatCell]] {
        let mut grid = street(&[]);
        let mut b = Battle::new(vec![
            wielding(MainWeapon::CellCarbine, known),
            foe(at(4, 1)),
        ]);
        for _ in 0..CELL_SHOTS {
            b.set_ap(A, Ap::empty().begin_turn());
            b.apply_with_hit(&mut grid, SHOOT, false).unwrap();
        }
        b.set_ap(A, Ap::empty().begin_turn());
        let empty = known.is_empty();
        assert_eq!(b.unit(A).unwrap().charge(), empty.then_some(0));
        let watch = Command::Watch { unit: A };
        assert_eq!(b.check(&grid, SHOOT).is_err(), empty);
        assert_eq!(b.check(&grid, watch).is_err(), empty);
        assert_eq!(b.unit(A).unwrap().weapon(), Some(CELL_CARBINE));
    }
    assert_eq!(wielding(MainWeapon::Carbine, &[]).charge(), None);
}

/// A next to B, who is down, and an enemy far away.
fn ward(kits: [Loadout; 2], grafted: bool) -> (Battle, TileGrid) {
    let mut b = Battle::new(vec![
        Unit::new(A, Side::Squad, at(1, 1), 10, 10),
        Unit::new(B, Side::Squad, at(2, 1), 10, 9),
        foe(at(8, 1)),
    ])
    .with_salvage();
    let squad = [1, 2].map(|id| {
        Some(Soldier {
            grafted: grafted && id == 1,
            ..Soldier::green(id)
        })
    });
    let mut all = [Loadout::default(); crate::soldiers::FIELD_SIZE];
    all[..2].copy_from_slice(&kits);
    b.deploy(Lineup::checked(squad).unwrap().with_loadouts(all));
    (b, street(&[]))
}

const STIM: Command = Command::Stim { unit: A, target: B };

#[test]
fn a_field_stim_gets_a_downed_agent_up_at_once() {
    let stims = Loadout::default().with(Item::Belt(Pouch::Second, Belt::FieldStim));
    let (b, g) = ward([stims, Loadout::default()], false);
    assert_eq!(
        b.check(&g, STIM),
        Err(BattleError::Unavailable),
        "nobody is down"
    );
    for down in [Down::Bleeding(1), Down::Unconscious(3)] {
        let (mut b, mut g) = (b.clone(), g.clone());
        b.lethal(B, &mut ActionEffects::default());
        b.units[1].0.down = Some(down);
        let ap = b.ap(A);
        b.apply(&mut g, STIM).unwrap();
        assert_eq!(u16::from(ap - b.ap(A)), STIM_AP);
        let patient = b.unit(B).unwrap();
        assert_eq!((patient.down(), patient.hp()), (None, STIM_HP));
        const { assert!(STIM_HP > WAKE_HP) };
        assert!(patient.was_downed(), "they still need to recover");
        let saved = matches!(down, Down::Bleeding(_));
        assert_eq!(b.stabilisations.contains(&(A, B)), saved);
        assert!(!b.unit(A).unwrap().holds(Belt::FieldStim), "used up");
        b.apply(&mut g, Command::EndTurn).unwrap();
        assert_eq!(b.active(), Some(B), "and can act this round");
    }
    let (mut b, g) = ward([Loadout::default(); 2], false);
    b.lethal(B, &mut ActionEffects::default());
    assert_eq!(b.check(&g, STIM), Err(BattleError::Unavailable), "no stim");
}

#[test]
fn a_cell_carbine_on_the_floor_keeps_the_shots_it_had() {
    let cell = Loadout::default().with(CELL);
    let (mut b, mut g) = ward([Loadout::default(), cell], false);
    b.units[1].0.charge = Some(1);
    b.remove(B, &mut ActionEffects::default());
    let take = |item| Command::Take {
        unit: A,
        at: at(2, 1),
        item,
    };
    b.apply(&mut g, take(CELL)).unwrap();
    assert_eq!(b.unit(A).unwrap().charge(), Some(1));
    b.apply(&mut g, take(Item::Main(MainWeapon::Carbine)))
        .unwrap();
    assert_eq!(b.unit(A).unwrap().charge(), None);
    assert_eq!(b.dropped().last().unwrap().points, 1);
}

#[test]
fn grafts_carry_plate_and_people_at_an_ordinary_pace() {
    let plate = Loadout::default().with(Item::Armour(Armour::Plate));
    for grafted in [false, true] {
        let (mut b, mut g) = ward([plate, Loadout::default()], grafted);
        let step = |b: &Battle, g: &TileGrid| b.movement_cost(g, A, at(1, 1), at(1, 2)).unwrap();
        assert_eq!(step(&b, &g) == STRAIGHT_STEP_UNITS, grafted);
        b.enable_extraction(&g, None);
        b.lethal(B, &mut ActionEffects::default());
        b.apply(&mut g, Command::CarryAgent { unit: A, target: B })
            .unwrap();
        assert_eq!(step(&b, &g) == STRAIGHT_STEP_UNITS, grafted);
    }
}

#[test]
fn a_grafted_shove_goes_a_tile_further_and_moves_the_heavy() {
    for (grafted, heavy, end) in [
        (false, false, 3),
        (true, false, 4),
        (false, true, 2),
        (true, true, 3),
    ] {
        let (mut b, mut g) = ward([Loadout::default(); 2], grafted);
        b.units.remove(1);
        b.units[1].0.pos = at(2, 1);
        b.units[1].0.heavy_armour = heavy;
        let shove = Command::Shove {
            unit: A,
            at: at(2, 1),
        };
        let done = b.apply(&mut g, shove);
        assert_eq!(done.is_err(), end == 2);
        assert_eq!(b.unit(E).unwrap().pos(), at(end, 1), "{grafted} {heavy}");
    }
    // The second tile is a wall: the slam stops the push there.
    let (mut b, _) = ward([Loadout::default(); 2], true);
    b.units.remove(1);
    b.units[1].0.pos = at(7, 1);
    b.units[0].0.pos = at(6, 1);
    let mut g = street(&[]);
    let hp = b.unit(E).unwrap().hp();
    let shove = Command::Shove {
        unit: A,
        at: at(7, 1),
    };
    b.apply(&mut g, shove).unwrap();
    let e = b.unit(E).unwrap();
    assert_eq!((e.pos(), e.hp()), (at(8, 1), hp));
}
