#![allow(clippy::expect_used, clippy::unwrap_used)]
use super::*;
use crate::civilians::Affiliation;
use crate::equipment::Item;
use crate::grid::{
    CHARGE_BLAST, DECK_HP, Embedded, GAS_TANK_BLAST, MapPart, Material, TileGridBuilder,
};
use crate::prototype_map::part;
use crate::replay::SimState;
use crate::sites::{Building, Location};
use crate::soldiers::Down;

const AGENT: UnitId = UnitId(1);
const GUARD: UnitId = UnitId(10);
const OWNER: crate::grid::FactionId = crate::grid::FactionId(4);

fn at(x: u16, y: u16, z: u8) -> GridPos {
    GridPos { x, y, z }
}

/// Open ground 9 by 5 with a metal walkway one floor up along y = 2, held by a wall under
/// its west end only.
fn hall(levels: u8) -> TileGridBuilder {
    let mut map = TileGridBuilder::new(9, 5, levels);
    for x in 0..9 {
        for y in 0..5 {
            let kind = if (x, y) == (0, 2) {
                PartKind::Wall
            } else {
                PartKind::Floor
            };
            map.place(at(x, y, 0), part(kind, Material::Concrete, None, 0));
        }
        map.place(
            at(x, 2, 1),
            part(PartKind::Floor, Material::Metal, Some(OWNER), 8),
        );
    }
    map.exit(at(0, 0, 0));
    map.soften(|_| false);
    map
}

fn fight(guard: GridPos) -> Battle {
    Battle::with_civilians(
        vec![
            Unit::new(AGENT, Side::Squad, at(1, 4, 0), 10, 10),
            Unit::new(GUARD, Side::Enemy, guard, 8, 4),
        ],
        Vec::new(),
    )
}

/// Resolve `damage` the way a command does.
fn settle(b: &mut Battle, g: &mut TileGrid, damage: Damage) -> ActionEffects {
    let mut e = ActionEffects::default();
    e.record(1, None, damage);
    b.resolve_hazards(g, &mut e);
    e
}

fn collapsed(e: &ActionEffects) -> usize {
    e.events
        .iter()
        .filter(|e| matches!(e, Event::Collapsed { .. }))
        .count()
}

#[test]
fn a_hole_drops_whoever_stands_on_it_and_hurts_whoever_is_below() {
    let mut g = hall(2).build();
    let mut b = fight(at(8, 2, 1));
    b.units[0].0.pos = at(8, 2, 0);
    let blast = g.explode(at(8, 2, 1), CHARGE_BLAST);
    let mut e = ActionEffects::default();
    // Judge the fall alone, without the charge's own blast.
    e.record(
        1,
        None,
        Damage {
            blasts: Vec::new(),
            ..blast
        },
    );
    b.resolve_hazards(&mut g, &mut e);
    assert_eq!(g.get(at(8, 2, 1)), None);
    let guard = b.unit(GUARD).unwrap();
    assert_eq!((guard.pos().z, guard.hp()), (0, 6));
    assert!(b.has_status(GUARD, Status::Prone));
    // The slab, then the guard, land on the agent.
    assert_eq!(b.unit(AGENT).unwrap().hp(), 10 - 2 - 2);
    assert_eq!(g.get(at(8, 2, 0)).unwrap().kind, PartKind::Rubble);
    assert_eq!(collapsed(&e), 1);
}

#[test]
fn cutting_a_walkway_drops_everything_beyond_the_cut() {
    let mut g = hall(2).build();
    let mut b = fight(at(7, 2, 1));
    let cut = g.damage_chain(at(3, 2, 1), DECK_HP);
    let e = settle(&mut b, &mut g, cut);
    assert_eq!(collapsed(&e), 6);
    for x in 0..9 {
        assert_eq!(g.get(at(x, 2, 1)).is_some(), x < 3, "{x}");
    }
    assert_eq!(b.unit(GUARD).unwrap().pos(), at(7, 2, 0));
    let owed = e.damage.iter().map(|d| match d {
        DamageOutcome::Destroyed { value, .. } => *value,
        _ => 0,
    });
    assert_eq!(owed.sum::<u32>(), 6 * 8, "each lost cell is paid for once");
}

#[test]
fn breaking_the_only_wall_below_brings_the_walkway_down() {
    let mut g = hall(2).build();
    let mut b = fight(at(7, 2, 1));
    let wall = g.damage_chain(at(0, 2, 0), 20);
    let e = settle(&mut b, &mut g, wall);
    assert_eq!(collapsed(&e), 9);
    assert!(g.iter().all(|(p, c)| p.z == 0 || c.is_none()));
}

#[test]
fn a_crate_survives_one_floor_and_smashes_from_two() {
    for (levels, whole) in [(2, true), (3, false)] {
        let top = levels - 1;
        let mut map = hall(levels);
        if top == 2 {
            // One lone cell two floors up, with the walkway below it already gone.
            map.place(
                at(8, 4, 1),
                part(PartKind::Wall, Material::Concrete, None, 0),
            );
        }
        let spot = if top == 2 { at(7, 4, 2) } else { at(8, 2, 1) };
        if top == 2 {
            map.place(at(8, 4, 2), part(PartKind::Floor, Material::Metal, None, 8));
        }
        map.place(spot, part(PartKind::Prop, Material::Wood, Some(OWNER), 30));
        map.soften(|_| false);
        let mut g = map.build();
        let mut b = fight(at(1, 0, 0));
        let cut = if top == 2 { at(8, 4, 2) } else { at(7, 2, 1) };
        // Two floors up nothing else holds the crate, so cut the cell beside it.
        let damage = g.damage_chain(cut, DECK_HP);
        settle(&mut b, &mut g, damage);
        assert_eq!(g.get(spot), None);
        let below = g.get(at(spot.x, spot.y, 0)).unwrap();
        if whole {
            assert_eq!((below.kind, below.hp), (PartKind::Prop, 4));
        } else {
            assert_eq!(below.kind, PartKind::Rubble);
        }
    }
}

#[test]
fn a_gas_tank_blows_through_a_walkway_and_a_falling_one_goes_off_below() {
    let mut g = hall(2).build();
    let mut b = fight(at(7, 2, 1));
    let blast = g.explode(at(8, 2, 1), GAS_TANK_BLAST);
    settle(&mut b, &mut g, blast);
    assert!((6..=8).all(|x| g.get(at(x, 2, 1)).is_none()));
    assert_eq!(b.living(Side::Enemy), 0, "the blast, then the fall");

    let mut map = hall(2);
    map.place(
        at(8, 2, 1),
        MapPart {
            hp: 2,
            embedded: Some(Embedded {
                system: EmbeddedSystem::GasTank,
                owner: Some(OWNER),
                value: 40,
            }),
            ..part(PartKind::Prop, Material::Metal, Some(OWNER), 30)
        },
    );
    let mut g = map.build();
    let mut b = fight(at(1, 0, 0));
    let cut = g.damage_chain(at(7, 2, 1), DECK_HP);
    let e = settle(&mut b, &mut g, cut);
    assert_eq!(e.blasts.len(), 1);
    assert_eq!(e.blasts[0].source, at(8, 2, 0));
}

#[test]
fn an_unconscious_body_dies_and_a_civilian_is_hurt() {
    let mut g = hall(2).build();
    let mut b = Battle::with_civilians(
        vec![
            Unit::new(AGENT, Side::Squad, at(1, 4, 0), 10, 10),
            Unit::new(GUARD, Side::Enemy, at(8, 2, 1), 8, 4),
        ],
        vec![Civilian::new(
            CivilianId(5),
            at(7, 2, 1),
            Affiliation::Public,
        )],
    )
    .with_salvage();
    b.units[1].0.down = Some(Down::Unconscious(3));
    let cut = g.damage_chain(at(6, 2, 1), DECK_HP);
    settle(&mut b, &mut g, cut);
    assert!(b.unit(GUARD).is_none());
    let person = b.crowd().get(CivilianId(5)).unwrap();
    assert_eq!((person.pos(), person.hp()), (at(7, 2, 0), 1));
    assert!(b.dropped().iter().all(|d: &Dropped| d.at.z == 0));
    let _: Option<Item> = b.dropped().first().map(|d| d.item);
}

#[test]
fn evidence_falls_with_the_floor() {
    let mut g = hall(2).build();
    let mut b = fight(at(1, 0, 0));
    b.objective.points = [Some(at(8, 2, 1)), None];
    let cut = g.damage_chain(at(7, 2, 1), DECK_HP);
    settle(&mut b, &mut g, cut);
    assert_eq!(b.objective.points[0], Some(at(8, 2, 0)));
}

#[test]
fn a_charge_can_be_set_on_a_raised_floor_but_not_on_the_ground() {
    use crate::equipment::{Belt, Loadout};
    let g = hall(2).build();
    let mut b = fight(at(1, 0, 0));
    let kit = Loadout::default();
    b.units[0].0.loadout = Some(kit);
    b.units[0].0.belt = [Belt::BreachingCharge, Belt::None];
    let place = |at| Command::PlaceCharge { unit: AGENT, at };
    assert_eq!(
        b.check(&g, place(at(1, 3, 0))),
        Err(BattleError::NotTargetable)
    );
    b.units[0].0.pos = at(4, 2, 1);
    assert_eq!(b.check(&g, place(at(5, 2, 1))), Ok(()));
    assert_eq!(b.check(&g, place(at(4, 2, 1))), Ok(()), "underfoot");
}

fn sections() -> impl Iterator<Item = Location> {
    Building::all().flat_map(Building::locations)
}

/// Nothing may come down before the first order, and no generated floor needs the exception
/// for cells that hang from above.
#[test]
fn every_section_stands_on_its_own_walls_and_stairs() {
    for site in sections() {
        let state = site.mission(site.building().owner(OWNER), 0, 4);
        assert!(state.grid().collapses());
        assert!(state.grid().loose().is_empty(), "{}", site.key());
        assert_eq!(state.grid().hanging(), 0, "{}", site.key());
    }
}

/// The starting states of every section and authored mission before ADR 0055, as one number.
/// Older recordings and saves depend on it.
#[test]
fn without_collapse_restores_the_old_maps_exactly() {
    use crate::{
        objectives::Task,
        orchard::{self, Party},
        replay::state_hash,
    };
    let mut h = crate::replay::Fnv1a::new();
    let mut add = |state: SimState| {
        h.write_u64(state_hash(
            &state
                .without_exit_queues()
                .without_even_rescue()
                .without_deliberate_area()
                .without_collapse(),
        ))
    };
    for site in sections() {
        let owner = site.building().owner(crate::grid::FactionId(1));
        add(site.operation(owner, 0, 4, Task::Investigation, None));
    }
    // Orchard Row had crowd rules of its own at the time.
    let old_crowd = |state: SimState| {
        state
            .without_persistent_exits()
            .without_cover_seeking()
            .without_unrest()
    };
    for party in [Party::Four, Party::Six] {
        add(old_crowd(orchard::mission(party)));
        add(old_crowd(orchard::search(party)));
        add(old_crowd(orchard::campaign_search(party)));
    }
    add(crate::prototype_map::prototype_mission(
        crate::prototype_map::DISTRICT_OWNER,
        0,
        1,
    ));
    for kind in [
        trial::TrialKind::EastWard,
        trial::TrialKind::LastTram,
        trial::TrialKind::DryLedger,
    ] {
        add(SimState::trial(kind).unwrap().1);
    }
    assert_eq!(h.finish(), 16_921_511_415_179_352_722);
}
