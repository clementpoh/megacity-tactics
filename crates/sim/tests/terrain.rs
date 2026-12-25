//! Scenarios run through the actual command journal, including refused orders.
use proptest::prelude::*;
use sim::{
    battle::{Battle, Command, Side, Status, Unit, fall_damage},
    civilians::{Affiliation, Civilian, CivilianId, Movement},
    events::{Event, apply_with_events_decided},
    grid::{
        Device, Embedded, EmbeddedSystem, FactionId, GridPos, MapPart, Material, PartKind, Surface,
        TileGridBuilder,
    },
    los::has_line_of_sight,
    path::is_standable,
    replay::{Command as Order, SimState, apply, replay, state_hash},
    turn::UnitId,
};
const A: UnitId = UnitId(1);
const B: UnitId = UnitId(2);
fn p(x: u16, z: u8) -> GridPos {
    GridPos { x, y: 1, z }
}
fn part(kind: PartKind, hp: u16) -> MapPart {
    MapPart {
        kind,
        hp,
        material: Material::Metal,
        owner: Some(FactionId(1)),
        value: 5,
        embedded: None,
    }
}
fn system(kind: PartKind, which: EmbeddedSystem) -> MapPart {
    MapPart {
        embedded: Some(Embedded {
            system: which,
            owner: Some(FactionId(2)),
            value: 7,
        }),
        ..part(kind, 4)
    }
}
fn base() -> TileGridBuilder {
    let mut b = TileGridBuilder::new(9, 4, 4);
    for x in 0..9 {
        for y in 0..4 {
            b.place(GridPos { x, y, z: 0 }, part(PartKind::Floor, 12));
        }
    }
    b
}
fn actor(at: GridPos) -> Unit {
    Unit::new(A, Side::Squad, at, 10, 10).with_weapon(sim::ranged::CARBINE)
}
fn enemy(at: GridPos) -> Unit {
    Unit::new(B, Side::Enemy, at, 10, 4)
}
fn scene(b: TileGridBuilder, a: GridPos, target: GridPos) -> SimState {
    SimState::mission(b.build(), 4, Battle::new(vec![actor(a), enemy(target)]), 0)
}
#[expect(clippy::unwrap_used, reason = "A missing actor fails the scenario")]
fn unit(s: &SimState, id: UnitId) -> &Unit {
    s.battle().unwrap().unit(id).unwrap()
}
fn use_at(at: GridPos) -> Command {
    Command::Interact { unit: A, at }
}
fn shove(at: GridPos) -> Command {
    Command::Shove { unit: A, at }
}
#[expect(clippy::unwrap_used, reason = "Unexpected refusal fails the scenario")]
fn run(s: &mut SimState, c: Command) -> Vec<Event> {
    apply_with_events_decided(s, &Order::Battle(c), true).unwrap()
}
fn deck(b: &mut TileGridBuilder, z: u8) {
    for x in 1..=2 {
        b.place(p(x, z), part(PartKind::Floor, 12));
    }
}
#[test]
fn direct_terrain_roll_is_recorded_and_legacy_shots_remain_certain() {
    let mut b = base();
    let at = p(5, 0);
    b.place(at, part(PartKind::Wall, 4));
    let start = scene(b, p(1, 0), p(8, 0));
    let mut s = start.clone();
    let shot = Order::Battle(Command::TerrainShot { unit: A, at });
    assert_eq!(sim::ranged::terrain_chance(unit(&s, A), at), Some(75));
    apply(&mut s, &shot).unwrap();
    assert_eq!(s.grid().get(at).unwrap().hp, 4);
    let mut rng = sim::replay::Rng::new(4);
    rng.next_u64();
    assert_eq!(s.rng_position(), rng.position());
    assert_eq!(s.battle().unwrap().ap_units(A), 8);
    assert_eq!(
        state_hash(&s),
        state_hash(&replay(start.clone(), std::slice::from_ref(&shot)))
    );
    let mut old = start;
    apply(&mut old, &Order::Battle(Command::ShootPart { unit: A, at })).unwrap();
    assert_eq!(old.rng_position(), 4);
    assert_eq!(old.grid().get(at).unwrap().kind, PartKind::Rubble);
    apply(&mut old, &shot).unwrap_err();
    assert_eq!(old.rng_position(), 4);
}

#[test]
fn doors_curtains_and_locks_control_sight_and_routes() {
    let at = p(2, 0);
    for d in [Device::Door, Device::Locked, Device::Curtain] {
        let mut b = base();
        if d != Device::Curtain {
            b.place(at, part(PartKind::Wall, 4));
        }
        b.device(at, d).device(p(1, 0), Device::Keypad(at));
        let mut s = scene(b, p(1, 0), p(5, 0));
        if d == Device::Curtain {
            run(&mut s, use_at(at));
        }
        assert!(!has_line_of_sight(s.grid(), p(1, 0), p(5, 0)));
        if d == Device::Door {
            run(&mut s, Command::Move { unit: A, to: at });
            assert_eq!(s.battle().unwrap().ap_units(A), 10);
            apply(&mut s, &Order::Battle(use_at(at))).unwrap_err();
        } else if d == Device::Locked {
            apply(&mut s, &Order::Battle(use_at(at))).unwrap_err();
            apply(&mut s, &Order::Battle(Command::Move { unit: A, to: at })).unwrap_err();
            run(&mut s, use_at(p(1, 0)));
        } else {
            assert!(is_standable(s.grid(), at));
            run(&mut s, use_at(at));
        }
        assert!(has_line_of_sight(s.grid(), p(1, 0), p(5, 0)));
        assert!(s.collateral().is_empty());
    }
}

#[test]
fn a_second_slam_breaks_the_rail_and_the_fall_costs_two_levels() {
    let mut b = base();
    deck(&mut b, 2);
    b.railings();
    let mut s = scene(b, p(1, 2), p(2, 2));
    run(&mut s, shove(p(2, 2)));
    assert_eq!(s.grid().rail_hp(p(2, 2), p(3, 2)), 2);
    assert_eq!(unit(&s, B).hp(), 8);
    run(&mut s, shove(p(2, 2)));
    assert_eq!(s.grid().rail_hp(p(2, 2), p(3, 2)), 0);
    // Two slams (4) and a two-storey fall (6) are lethal.
    assert!(s.battle().unwrap().unit(B).is_none());
}

#[test]
fn one_level_drop_and_permanent_water_each_absorb_one_storey() {
    for (z, pool, loss) in [(1, false, 0), (2, false, 2), (2, true, 0), (3, true, 2)] {
        let mut b = base();
        deck(&mut b, z);
        b.railings();
        if pool {
            b.pool(p(3, 0));
        } else {
            b.water(p(3, 0));
        }
        let mut s = scene(b, p(2, z), p(7, 0));
        let drop = Command::Drop {
            unit: A,
            to: p(3, z),
        };
        apply(&mut s, &Order::Battle(drop)).unwrap_err();
        run(
            &mut s,
            Command::BreakRail {
                unit: A,
                deck: p(2, z),
                to: p(3, z),
            },
        );
        run(&mut s, drop);
        assert_eq!((unit(&s, A).pos(), unit(&s, A).hp()), (p(3, 0), 10 - loss));
        if loss == 0 {
            assert_eq!(s.battle().unwrap().ap_units(A), 4);
        }
    }
    assert_eq!(fall_damage(3, false, false), 12);
}

#[test]
fn folding_deck_refuses_an_occupant_and_recovers_the_same_slab() {
    for d in [Device::Hatch(p(2, 1)), Device::Bridge(p(2, 1))] {
        let mut b = base();
        deck(&mut b, 1);
        b.device(p(1, 1), d);
        let mut blocked = scene(b.clone(), p(1, 1), p(2, 1));
        apply(&mut blocked, &Order::Battle(use_at(p(1, 1)))).unwrap_err();
        assert_eq!(blocked.battle().unwrap().ap_units(A), 16);
        let mut s = scene(b, p(1, 1), p(6, 0));
        let slab = s.grid().get(p(2, 1)).cloned();
        run(&mut s, use_at(p(1, 1)));
        assert!(s.grid().get(p(2, 1)).is_none());
        run(&mut s, use_at(p(1, 1)));
        assert_eq!(s.grid().get(p(2, 1)), slab.as_ref());
    }
}

#[test]
fn a_falling_barrel_bursts_below_without_knockback() {
    let mut b = base();
    deck(&mut b, 2);
    b.place(p(2, 2), system(PartKind::Prop, EmbeddedSystem::GasTank))
        .device(p(2, 2), Device::Barrel);
    let mut s = scene(b, p(1, 2), p(4, 0));
    run(
        &mut s,
        Command::BreakRail {
            unit: A,
            deck: p(2, 2),
            to: p(3, 2),
        },
    );
    apply(&mut s, &Order::Battle(shove(p(2, 2)))).unwrap();
    assert_eq!(s.rng_position(), 4);
    assert!(is_standable(s.grid(), p(2, 2)));
    assert_eq!(s.grid().get(p(3, 0)).unwrap().kind, PartKind::Rubble);
    assert_eq!((unit(&s, B).hp(), unit(&s, B).pos()), (6, p(4, 0)));
    assert_eq!(s.collateral().len(), 2);
}

#[test]
fn breaker_clears_charge_and_only_the_first_outage_counts() {
    let mut b = base();
    let line = p(2, 0);
    b.place(line, system(PartKind::Wall, EmbeddedSystem::PowerConduit))
        .water(p(3, 0))
        .device(p(1, 0), Device::Shutoff(line));
    let mut s = scene(b.clone(), p(1, 0), p(6, 0));
    run(&mut s, Command::AttackPart { unit: A, at: line });
    assert!(matches!(
        s.grid().surface(p(3, 0)),
        Some(Surface::ElectrifiedWater { .. })
    ));
    run(&mut s, use_at(p(1, 0)));
    assert_eq!(s.grid().surface(p(3, 0)), Some(Surface::Water));
    let mut s = scene(b, p(1, 0), p(6, 0));
    for _ in 0..3 {
        run(&mut s, use_at(p(1, 0)));
    }
    assert_eq!(s.event_scrutiny(), 1);
    assert!(s.collateral().is_empty());
    let mut g = s.grid().clone();
    g.damage_chain(line, 4);
    assert_eq!(g.surface(p(3, 0)), Some(Surface::Water));
}
#[test]
fn a_drain_clears_the_spill_but_preserves_the_basin() {
    let mut b = base();
    b.pool(p(3, 0))
        .device(p(2, 0), Device::Hydrant)
        .device(p(1, 0), Device::Drain);
    let mut s = scene(b, p(1, 0), p(7, 0));
    run(&mut s, use_at(p(2, 0)));
    assert_eq!(s.grid().surface(p(1, 0)), Some(Surface::Water));
    run(&mut s, use_at(p(1, 0)));
    assert_eq!(s.grid().surface(p(1, 0)), None);
    assert_eq!(s.grid().surface(p(3, 0)), Some(Surface::Water));
}
#[test]
fn rolling_shelves_and_address_terminals_open_an_evacuation_route() {
    let mut b = base();
    b.place(p(2, 0), part(PartKind::Prop, 4))
        .device(p(2, 0), Device::Shelf(p(3, 0)))
        .device(p(1, 0), Device::Address);
    let mut s = SimState::mission(
        b.build(),
        3,
        Battle::with_civilians(
            vec![actor(p(1, 0)), enemy(p(8, 0))],
            vec![
                Civilian::new(CivilianId(1), p(5, 0), Affiliation::Public),
                Civilian::press(CivilianId(2), p(6, 0)),
            ],
        ),
        0,
    );
    run(&mut s, use_at(p(2, 0)));
    assert!(is_standable(s.grid(), p(2, 0)));
    assert_eq!(s.grid().device(p(3, 0)), Some(Device::Shelf(p(2, 0))));
    run(&mut s, use_at(p(1, 0)));
    let people = s.battle().unwrap().crowd().present();
    assert_eq!(people[0].movement(), Movement::Evacuating);
    assert_ne!(people[1].movement(), Movement::Evacuating);
}
#[test]
fn a_guard_fires_once_at_the_shoved_unit() {
    let guard = UnitId(3);
    let mut s = SimState::mission(
        base().build(),
        7,
        Battle::new(vec![
            actor(p(1, 0)),
            enemy(p(2, 0)),
            Unit::new(guard, Side::Squad, p(5, 0), 10, 12).with_weapon(sim::ranged::CARBINE),
        ]),
        0,
    );
    run(&mut s, Command::Watch { unit: guard });
    let events = run(&mut s, shove(p(2, 0)));
    assert!(
        events
            .iter()
            .any(|e| matches!(e,Event::Reaction{target:B,at,..} if *at==p(3,0)))
    );
    assert!(!unit(&s, guard).watching());
}
#[test]
fn slams_break_glass_and_stop_at_a_solid_wall() {
    for hp in [2, 4] {
        let mut b = base();
        b.place(p(3, 0), part(PartKind::Wall, hp));
        let mut s = scene(b, p(1, 0), p(2, 0));
        run(&mut s, shove(p(2, 0)));
        assert_eq!(unit(&s, B).hp(), 8);
        assert_eq!(unit(&s, B).pos(), p(if hp == 2 { 3 } else { 2 }, 0));
    }
}
#[test]
fn a_mount_releases_once_whether_operated_or_broken() {
    for cmd in [
        use_at(p(2, 0)),
        Command::AttackPart {
            unit: A,
            at: p(2, 0),
        },
    ] {
        let mut b = base();
        b.place(p(2, 0), part(PartKind::Prop, 4))
            .device(p(2, 0), Device::Load(p(3, 0)));
        let mut s = scene(b, p(1, 0), p(3, 0));
        run(&mut s, cmd);
        assert!(s.battle().unwrap().unit(B).is_none());
        assert_eq!(s.grid().get(p(3, 0)).unwrap().kind, PartKind::Rubble);
        assert!(!s.collateral().is_empty());
    }
}

proptest! {
    #[test]
    fn falls_never_overlap_or_land_in_walls(level in 1u8..=3,wall_hp in 1u16..20,occupied in any::<bool>()){
        let mut b=base();deck(&mut b,level);
        if !occupied{b.place(p(3,0),part(PartKind::Wall,wall_hp));}
        let mut s=scene(b,p(2,level),if occupied{p(3,0)}else{p(7,0)});
        run(&mut s,Command::Drop{unit:A,to:p(3,level)});
        prop_assert_ne!(unit(&s,A).pos(),unit(&s,B).pos());
        prop_assert!(is_standable(s.grid(),unit(&s,A).pos()));
    }
    #[test]
    fn blast_order_is_spatial_for_every_roster_order(permutation in 0usize..6, hp in 7u16..20){
        let mut b=base();b.place(p(3,0),system(PartKind::Prop,EmbeddedSystem::GasTank));
        let mut units=vec![actor(p(2,0)),enemy(p(4,0)),Unit::new(UnitId(3),Side::Enemy,p(5,0),hp,3)];
        units.rotate_left(permutation%3);
        if permutation>=3 {units.reverse();}
        let mut s=SimState::mission(b.build(),7,Battle::new(units),0);
        run(&mut s,Command::AttackPart{unit:A,at:p(3,0)});
        prop_assert_eq!(unit(&s,UnitId(3)).pos(),p(6,0));
        prop_assert_eq!(unit(&s,B).pos(),p(5,0));
        prop_assert!(s.battle().unwrap().has_status(B,Status::Burning));
    }
}

#[test]
fn railed_shot_has_a_roll_but_an_adjacent_strike_does_not() {
    let mut b = base();
    deck(&mut b, 1);
    b.railings();
    let mut s = scene(b, p(1, 1), p(2, 1));
    let deck = p(2, 1);
    let to = p(3, 1);
    let shot = Command::ShootRail { unit: A, deck, to };
    apply_with_events_decided(&mut s, &Order::Battle(shot), false).unwrap();
    assert_eq!(s.grid().rail_hp(deck, to), 4);
    run(&mut s, Command::BreakRail { unit: A, deck, to });
    assert_eq!(s.grid().rail_hp(deck, to), 0);
    assert_eq!(unit(&s, B).hp(), 10);
}

#[test]
fn a_shove_miss_spends_ap_silt_refuses_and_a_collision_hurts_both() {
    let target = p(2, 0);
    let mut s = SimState::mission(
        base().build(),
        2,
        Battle::new(vec![
            actor(p(1, 0)),
            enemy(target),
            Unit::new(UnitId(3), Side::Enemy, p(3, 0), 8, 2),
        ]),
        0,
    );
    apply_with_events_decided(&mut s, &Order::Battle(shove(target)), false).unwrap();
    assert_eq!(s.battle().unwrap().ap_units(A), 8);
    assert_eq!(unit(&s, B).hp(), 10);
    run(&mut s, shove(target));
    assert_eq!((unit(&s, B).hp(), unit(&s, UnitId(3)).hp()), (8, 6));
    let mut b = base();
    b.water(target);
    let mut s = SimState::mission(
        b.build(),
        2,
        Battle::new(vec![actor(p(1, 0)), sim::silt::silt(B, target, 1)]),
        0,
    );
    apply(&mut s, &Order::Battle(shove(target))).unwrap_err();
    assert_eq!((s.battle().unwrap().ap_units(A), s.rng_position()), (16, 2));
}

#[test]
fn a_diagonal_push_stops_in_a_sealed_corner() {
    let mut b = base();
    let at = p(2, 0);
    let from = GridPos { y: 0, ..p(1, 0) };
    for q in [p(3, 0), GridPos { y: 2, ..at }] {
        b.place(q, part(PartKind::Wall, 4));
    }
    let mut s = scene(b, from, at);
    run(&mut s, shove(at));
    assert_eq!((unit(&s, B).pos(), unit(&s, B).hp()), (at, 8));
    assert_eq!(s.grid().get(p(3, 0)).unwrap().hp, 2);
}

#[test]
fn civilian_shove_alone_is_harmless_and_a_slam_counts_once() {
    for wall in [false, true] {
        let mut b = base();
        if wall {
            b.place(p(3, 0), part(PartKind::Wall, 8));
        }
        let mut s = SimState::mission(
            b.build(),
            4,
            Battle::with_civilians(
                vec![actor(p(1, 0)), enemy(p(7, 0))],
                vec![Civilian::new(CivilianId(1), p(2, 0), Affiliation::Public)],
            ),
            0,
        );
        run(&mut s, shove(p(2, 0)));
        let c = s.battle().unwrap().crowd();
        assert_eq!(c.hurt(), usize::from(wall));
        assert_eq!(c.present()[0].hp(), if wall { 1 } else { 3 });
        assert_eq!(c.present()[0].pos(), p(if wall { 2 } else { 3 }, 0));
        assert_eq!(
            s.event_scrutiny(),
            u32::from(wall) * 2 * sim::scrutiny::INJURY
        );
    }
}

#[test]
fn no_burst_for_an_isolated_line_but_both_owners_are_paid() {
    for which in [
        EmbeddedSystem::GasLine,
        EmbeddedSystem::WaterMain,
        EmbeddedSystem::PowerConduit,
    ] {
        let mut b = base();
        b.place(p(2, 0), system(PartKind::Wall, which))
            .device(p(1, 0), Device::Shutoff(p(2, 0)));
        let mut s = scene(b, p(1, 0), p(7, 0));
        run(&mut s, use_at(p(1, 0)));
        run(
            &mut s,
            Command::AttackPart {
                unit: A,
                at: p(2, 0),
            },
        );
        assert_eq!(s.event_scrutiny(), 1);
        assert_eq!(s.grid().surface(p(2, 0)), None);
        assert_eq!(s.collateral().values().sum::<u32>(), 12);
    }
}

#[test]
fn every_device_is_present_in_the_playable_catalogue() {
    use sim::sites::Building;
    let mut counts = std::collections::BTreeMap::new();
    let mut total = 0;
    for site in Building::all().flat_map(Building::locations) {
        let s = site.mission(FactionId(1), 0, 123);
        let g = s.grid();
        total += 1;
        let mut cells = std::collections::BTreeSet::new();
        for &(at, _) in g.fixtures() {
            assert!(cells.insert(at));
            if let Some(device) = g.device(at) {
                *counts
                    .entry(format!("{device:?}").split('(').next().unwrap().to_owned())
                    .or_insert(0) += 1;
                if let Some(q) = device.link() {
                    assert!(g.get(q).is_some());
                }
                if matches!(device, Device::Bridge(_) | Device::Hatch(_)) {
                    let q = device.link().unwrap();
                    assert!(!sim::path::stairs_link(g, q, GridPos { z: q.z - 1, ..q }));
                }
            }
        }
    }
    println!("{total} sections {counts:?}");
    assert_eq!(counts["Address"], total);
    assert_eq!(counts.len(), 15);
}

#[test]
fn a_falling_cart_breaks_a_fragile_obstacle_or_leaves_an_invalid_landing_untouched() {
    for flooded in [false, true] {
        let mut b = base();
        deck(&mut b, 2);
        let cart = p(2, 2);
        let below = p(3, 0);
        let obstacle = if flooded {
            system(PartKind::Wall, EmbeddedSystem::WaterMain)
        } else {
            part(PartKind::Wall, 4)
        };
        b.place(cart, part(PartKind::Prop, 10))
            .device(cart, Device::Cart)
            .place(below, obstacle);
        let mut s = scene(b, p(1, 2), p(8, 0));
        run(
            &mut s,
            Command::BreakRail {
                unit: A,
                deck: cart,
                to: p(3, 2),
            },
        );
        let mut control = s.clone();
        let result = apply(&mut s, &Order::Battle(shove(cart)));
        if flooded {
            assert!(result.is_err());
            // A refused order still advances the journal by one tick.
            apply(&mut control, &Order::Battle(use_at(p(8, 0)))).unwrap_err();
            assert_eq!(state_hash(&s), state_hash(&control));
        } else {
            result.unwrap();
            assert_eq!(s.grid().device(below), Some(Device::Cart));
            assert_eq!(s.grid().get(below).unwrap().hp, 4);
            assert_eq!(s.collateral().values().sum::<u32>(), 10);
        }
    }
}

#[test]
fn district_flooding_changes_neither_masonry_nor_installed_controls() {
    use sim::{
        city::Campaign,
        pressure::{Conditions, FLOODED},
        sites::{Area, Building},
    };
    let (mut city, _) = Campaign::prototype();
    let district = city
        .districts()
        .iter()
        .map(|d| d.id)
        .find(|&d| city.incident(d).is_some())
        .unwrap();
    let mut plan = city.launch(district).unwrap();
    plan.location = Building::all()
        .flat_map(Building::locations)
        .find(|s| s.area() == Area::Aqueduct)
        .unwrap();
    plan.conditions = Some(Conditions::default());
    let ordinary = plan.start();
    plan.conditions = Some(Conditions {
        spread: FLOODED,
        ..Conditions::default()
    });
    let flooded = plan.start();
    assert_eq!(ordinary.grid().fixtures(), flooded.grid().fixtures());
    let mut spills = 0;
    for (at, _) in ordinary.grid().iter() {
        assert_eq!(
            ordinary.grid().permanent_pool(at),
            flooded.grid().permanent_pool(at)
        );
        if ordinary.grid().surface(at).is_none()
            && flooded.grid().surface(at) == Some(Surface::Water)
        {
            assert!(!flooded.grid().permanent_pool(at));
            spills += 1;
        }
    }
    assert!(spills > 0);
}

#[test]
fn water_forecast_stops_at_hidden_connections_and_matches_visible_commands() {
    let mut b = base();
    let drain = p(1, 0);
    let hydrant = p(3, 0);
    b.device(drain, Device::Drain)
        .device(hydrant, Device::Hydrant)
        .pool(p(0, 0));
    for x in 1..=4 {
        b.water(p(x, 0));
    }
    let mut s = scene(b, p(2, 0), p(8, 0));
    let partial = [p(0, 0), drain, p(3, 0), p(4, 0)].into_iter().collect();
    assert_eq!(s.grid().affected_surfaces(drain, &partial), [drain]);
    let visible: std::collections::BTreeSet<_> = s.grid().iter().map(|(q, _)| q).collect();
    for at in [drain, hydrant] {
        let old = s.clone();
        let projected = old.grid().affected_surfaces(at, &visible);
        run(&mut s, use_at(at));
        let changed: Vec<_> = visible
            .iter()
            .copied()
            .filter(|&q| s.grid().surface(q) != old.grid().surface(q))
            .collect();
        assert!(!changed.is_empty());
        assert_eq!(changed, projected);
        assert_eq!(s.grid().surface(p(0, 0)), Some(Surface::Water));
    }
}

fn graft(z: u8) -> Unit {
    Unit::new(B, Side::Enemy, p(1, z), 12, 15).with_kind(sim::battle::UnitKind::Vatborn)
}

fn punch() -> Command {
    Command::Attack { unit: B, target: A }
}

#[test]
fn a_vatborn_punch_flings_one_cell_and_charges_one_ap_once() {
    let start = SimState::mission(
        base().build(),
        4,
        Battle::new(vec![actor(p(2, 0)), graft(0)]),
        0,
    );
    let mut miss = start.clone();
    apply_with_events_decided(&mut miss, &Order::Battle(punch()), false).unwrap();
    assert_eq!(unit(&miss, A).pos(), p(2, 0));
    assert!(!miss.battle().unwrap().has_status(A, Status::Prone));
    let mut legacy = start
        .clone()
        .with_impact_rules(sim::battle::ImpactRules::Original);
    run(&mut legacy, punch());
    assert_eq!(
        (unit(&legacy, A).hp(), unit(&legacy, A).pos()),
        (6, p(2, 0))
    );
    let mut s = start.clone();
    let preview = s.battle().unwrap().vatborn_impact(s.grid(), B, A).unwrap();
    assert_eq!(state_hash(&s), state_hash(&start));
    let events = run(&mut s, punch());
    assert_eq!(events, preview);
    assert_eq!((unit(&s, A).pos(), unit(&s, A).hp()), (p(3, 0), 6));
    assert!(s.battle().unwrap().has_status(A, Status::Prone));
    assert!(run(&mut s, Command::EndTurn).contains(&Event::Stood { unit: A }));
    assert_eq!(s.battle().unwrap().ap_units(A), 12);
    assert!(!s.battle().unwrap().has_status(A, Status::Prone));
    run(
        &mut s,
        Command::Move {
            unit: A,
            to: p(4, 0),
        },
    );
    assert_eq!(s.battle().unwrap().ap_units(A), 8);
}

#[test]
fn a_vatborn_slam_stops_at_the_wall_and_costs_a_turn() {
    for wall in [3, 4] {
        let mut b = base();
        b.place(p(wall, 0), part(PartKind::Wall, 8));
        let mut s = SimState::mission(b.build(), 4, Battle::new(vec![actor(p(2, 0)), graft(0)]), 0);
        if wall == 4 {
            run(&mut s, Command::EndTurn);
            run(&mut s, Command::EndTurn);
        }
        run(&mut s, punch());
        assert_eq!(unit(&s, A).pos(), p(wall - 1, 0));
        assert_eq!(unit(&s, A).hp(), 4);
        assert_eq!(s.grid().get(p(wall, 0)).unwrap().hp, 6);
        let battle = s.battle().unwrap();
        assert!(battle.has_status(A, Status::KnockedDown));
        assert!(!battle.has_status(A, Status::Prone));
        run(&mut s, Command::EndTurn);
        assert_eq!(s.battle().unwrap().active(), Some(B));
        run(&mut s, Command::EndTurn);
        assert_eq!(
            s.battle().unwrap().ap_units(A),
            if wall == 4 { 24 } else { 16 }
        );
    }
}

#[test]
fn a_body_collision_hurts_both_and_leaves_them_prone() {
    let c = UnitId(3);
    let mut s = SimState::mission(
        base().build(),
        4,
        Battle::new(vec![
            actor(p(2, 0)),
            graft(0),
            Unit::new(c, Side::Squad, p(4, 0), 10, 7),
        ]),
        0,
    );
    for _ in 0..3 {
        run(&mut s, Command::EndTurn);
    }
    assert_eq!(unit(&s, B).haymaker_target(), Some(p(2, 0)));
    run(&mut s, punch());
    for (id, x, hp) in [(A, 3, 4), (c, 4, 8)] {
        assert_eq!((unit(&s, id).pos(), unit(&s, id).hp()), (p(x, 0), hp));
        assert!(s.battle().unwrap().has_status(id, Status::Prone));
    }
}

#[test]
fn a_fling_over_the_edge_stops_at_the_landing_and_uses_effective_height() {
    for (z, pool, hp, status) in [
        (1, true, 16, None),
        (1, false, 14, Some(Status::Prone)),
        (2, true, 14, Some(Status::Prone)),
        (2, false, 10, Some(Status::KnockedDown)),
        (3, false, 4, Some(Status::KnockedDown)),
    ] {
        let mut b = base();
        deck(&mut b, z);
        if pool {
            b.pool(p(3, 0));
        }
        let mut s = SimState::mission(
            b.build(),
            4,
            Battle::new(vec![Unit::new(A, Side::Squad, p(2, z), 20, 10), graft(z)]),
            0,
        );
        run(&mut s, punch());
        assert_eq!((unit(&s, A).pos(), unit(&s, A).hp()), (p(3, 0), hp));
        for kind in [Status::Prone, Status::KnockedDown] {
            assert_eq!(
                s.battle().unwrap().has_status(A, kind),
                status == Some(kind)
            );
        }
    }
}

#[test]
fn a_short_drop_pays_to_stand_and_keeps_the_turn_while_a_long_drop_ends_it() {
    for (height, pool, expected) in [
        (1, false, 12),
        (2, true, 12),
        (2, false, 8),
        (3, true, 8),
        (3, false, 0),
    ] {
        let mut b = base();
        deck(&mut b, height);
        if pool {
            b.pool(p(3, 0));
        }
        let mut s = scene(b, p(2, height), p(8, 0));
        let drop = Command::Drop {
            unit: A,
            to: p(3, height),
        };
        let mut old = s
            .clone()
            .with_impact_rules(sim::battle::ImpactRules::Original);
        let events = run(&mut s, drop);
        let battle = s.battle().unwrap();
        assert_eq!(battle.active(), Some(if expected == 0 { B } else { A }));
        if expected != 0 {
            assert_eq!(battle.ap_units(A), expected);
        }
        if expected == 8 {
            assert!(events.contains(&Event::Stood { unit: A }));
            run(&mut old, drop);
            assert_eq!(old.battle().unwrap().active(), Some(B));
        }
    }
}

#[test]
fn an_unaffordable_stand_waits_for_fresh_ap_and_preserves_the_half_point() {
    let mut b = base();
    deck(&mut b, 2);
    let mut s = scene(b, p(2, 2), p(8, 0));
    for facing in [
        sim::fog::Facing::North,
        sim::fog::Facing::East,
        sim::fog::Facing::South,
        sim::fog::Facing::West,
        sim::fog::Facing::North,
    ] {
        run(&mut s, Command::Turn { unit: A, facing });
    }
    run(
        &mut s,
        Command::Drop {
            unit: A,
            to: p(3, 2),
        },
    );
    let battle = s.battle().unwrap();
    assert_eq!(battle.ap_units(A), 2);
    assert!(battle.has_status(A, Status::Prone));
    assert!(
        apply(
            &mut s,
            &Order::Battle(Command::Turn {
                unit: A,
                facing: sim::fog::Facing::East
            })
        )
        .is_err()
    );
    run(&mut s, Command::EndTurn);
    assert!(run(&mut s, Command::EndTurn).contains(&Event::Stood { unit: A }));
    assert_eq!(s.battle().unwrap().ap_units(A), 14);
}

#[test]
fn heavy_armour_and_natural_weight_resist_punches_without_stacking() {
    use sim::battle::UnitKind;
    let normal = || actor(p(2, 0));
    for (target, distances) in [
        (normal(), [1, 2]),
        (normal().with_heavy_armour(), [0, 1]),
        (normal().with_kind(UnitKind::Vatborn), [0, 1]),
        (
            normal().with_kind(UnitKind::Vatborn).with_heavy_armour(),
            [0, 1],
        ),
        (normal().with_kind(UnitKind::Bulwark), [0, 0]),
    ] {
        for (charged, tiles) in [false, true].into_iter().zip(distances) {
            let mut s = SimState::mission(
                base().build(),
                4,
                Battle::new(vec![target.clone(), graft(0)]),
                0,
            );
            if charged {
                run(&mut s, Command::EndTurn);
                assert_eq!(unit(&s, B).haymaker_target(), Some(p(2, 0)));
                run(&mut s, Command::EndTurn);
            }
            let preview = s.battle().unwrap().vatborn_impact(s.grid(), B, A).unwrap();
            assert_eq!(run(&mut s, punch()), preview);
            assert_eq!(unit(&s, A).hp(), 6);
            assert_eq!(unit(&s, A).pos(), p(2 + tiles, 0));
            assert_eq!(s.battle().unwrap().has_status(A, Status::Prone), tiles > 0);
            assert_eq!(unit(&s, B).haymaker_target(), None);
        }
    }
}

#[test]
fn resistance_refuses_a_shove_and_absorbs_blast_movement_but_not_damage() {
    for target in [
        enemy(p(2, 0)).with_heavy_armour(),
        enemy(p(2, 0)).with_kind(sim::battle::UnitKind::Vatborn),
    ] {
        let mut s = SimState::mission(
            base().build(),
            4,
            Battle::new(vec![actor(p(1, 0)), target.clone()]),
            0,
        );
        let ap = s.battle().unwrap().ap_units(A);
        assert!(apply(&mut s, &Order::Battle(shove(p(2, 0)))).is_err());
        assert_eq!(s.battle().unwrap().ap_units(A), ap);
        assert_eq!(unit(&s, B).pos(), p(2, 0));
        let mut b = base();
        b.place(p(3, 0), system(PartKind::Prop, EmbeddedSystem::GasTank));
        let mut s = SimState::mission(b.build(), 4, Battle::new(vec![actor(p(4, 0)), target]), 0);
        let mut old = s
            .clone()
            .with_impact_rules(sim::battle::ImpactRules::TwoTileFling);
        for state in [&mut s, &mut old] {
            run(
                state,
                Command::AttackPart {
                    unit: A,
                    at: p(3, 0),
                },
            );
        }
        assert_eq!(unit(&s, A).pos(), p(5, 0));
        assert_eq!(unit(&s, B).pos(), p(2, 0));
        assert_eq!(unit(&old, B).pos(), p(1, 0));
        assert_eq!(unit(&s, B).hp(), unit(&old, B).hp());
        assert!(unit(&s, B).hp() < 10);
    }
}

#[test]
fn a_haymaker_cannot_follow_a_dodge_or_survive_knockdown() {
    let mut s = SimState::mission(
        base().build(),
        4,
        Battle::new(vec![actor(p(2, 0)), graft(0)]),
        0,
    );
    run(&mut s, Command::EndTurn);
    let mut interrupted = s.clone();
    run(&mut interrupted, Command::KnockDown { unit: B });
    assert_eq!(unit(&interrupted, B).haymaker_target(), None);
    let mut miss = s.clone();
    run(&mut miss, Command::EndTurn);
    apply_with_events_decided(&mut miss, &Order::Battle(punch()), false).unwrap();
    assert_eq!(unit(&miss, B).haymaker_target(), None);
    assert_eq!(unit(&miss, A).pos(), p(2, 0));
    let dodge = GridPos { y: 2, ..p(2, 0) };
    run(&mut s, Command::Move { unit: A, to: dodge });
    assert_eq!(unit(&s, B).haymaker_target(), Some(p(2, 0)));
    assert!(s.battle().unwrap().vatborn_impact(s.grid(), B, A).is_none());
    run(&mut s, Command::EndTurn);
    assert!(apply(&mut s, &Order::Battle(punch())).is_err());
    assert_eq!(
        sim::enemy_ai::plan_turn(s.grid(), s.battle().unwrap()),
        vec![Command::EndTurn]
    );
    assert!(run(&mut s, Command::EndTurn).contains(&Event::HaymakerMiss { unit: B }));
    assert_eq!(unit(&s, B).haymaker_target(), None);
    assert_eq!(unit(&s, A).hp(), 10);
}
