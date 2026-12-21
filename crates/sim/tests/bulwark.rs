use sim::{
    battle::{BULWARK_HP, BULWARK_VALUE, Command, Footprint, Outcome, UnitKind, bulwark_study},
    events::{Event, apply_with_events_decided},
    grid::{GridPos, Surface},
    prototype_map::BIOTECH_HOUSE,
    replay::{self, Command::Battle, apply, state_hash},
    turn::UnitId,
};

const FIRST: UnitId = UnitId(1);
const SECOND: UnitId = UnitId(2);
const GRAFT: UnitId = UnitId(10);

fn at(x: u16, y: u16) -> GridPos {
    GridPos { x, y, z: 0 }
}

#[test]
fn bulwark_plate_stops_melee_before_damage_and_flank_bypasses_it() {
    for (who, step, expected) in [(FIRST, at(6, 5), 0), (SECOND, at(9, 6), 4)] {
        let mut s = bulwark_study();
        let monster = s.battle().unwrap().unit(GRAFT).unwrap();
        assert_eq!(monster.kind(), UnitKind::Bulwark);
        assert_eq!(monster.footprint(), Footprint::Square);
        if who == SECOND {
            apply(&mut s, &Battle(Command::EndTurn)).unwrap();
        }
        for to in s.battle().unwrap().route(s.grid(), step).unwrap() {
            apply(&mut s, &Battle(Command::Move { unit: who, to })).unwrap();
        }
        let events = apply_with_events_decided(
            &mut s,
            &Battle(Command::Attack {
                unit: who,
                target: GRAFT,
            }),
            true,
        )
        .unwrap();
        assert!(events.contains(&Event::Hit {
            attacker: who,
            target: GRAFT,
            damage: expected
        }));
        assert_eq!(
            s.battle().unwrap().unit(GRAFT).unwrap().hp(),
            BULWARK_HP - expected
        );
        assert!(s.collateral().is_empty());
    }
}

#[test]
fn flooding_then_charging_a_bulwark_corner_costs_amarant_once_and_replays() {
    let mut s = bulwark_study();
    let log = [at(7, 3), at(5, 3)].map(|at| Battle(Command::TerrainShot { unit: FIRST, at }));
    apply(&mut s, &log[0]).unwrap();
    let u = s.battle().unwrap().unit(GRAFT).unwrap();
    assert!(
        u.cells()
            .any(|p| s.grid().surface(p) == Some(Surface::Water))
    );
    assert_eq!(u.hp(), BULWARK_HP);
    assert!(s.collateral().is_empty());
    apply(&mut s, &log[1]).unwrap();
    assert_eq!(s.battle().unwrap().outcome(), Some(Outcome::SquadWon));
    assert_eq!(s.collateral().get(&BIOTECH_HOUSE), Some(&BULWARK_VALUE));
    assert_eq!(
        state_hash(&s),
        state_hash(&replay::replay(bulwark_study(), &log))
    );
}

#[test]
fn a_dry_conduit_does_not_disable_a_bulwark() {
    let mut s = bulwark_study();
    for p in [at(5, 3), at(7, 3)] {
        apply_with_events_decided(
            &mut s,
            &Battle(Command::TerrainShot { unit: FIRST, at: p }),
            true,
        )
        .unwrap();
    }
    assert_eq!(s.battle().unwrap().unit(GRAFT).unwrap().hp(), BULWARK_HP);
    assert!(s.collateral().is_empty());
}

#[test]
fn bulwark_plate_turns_with_the_body_and_has_no_seam() {
    use sim::fog::Facing;
    let mut s = bulwark_study();
    for _ in 0..2 {
        apply(&mut s, &Battle(Command::EndTurn)).unwrap();
    }
    for (facing, front, rear) in [
        (Facing::West, at(7, 4), at(8, 4)),
        (Facing::South, at(6, 6), at(6, 5)),
        (Facing::SouthEast, at(6, 7), at(6, 6)),
    ] {
        apply(
            &mut s,
            &Battle(Command::Turn {
                unit: GRAFT,
                facing,
            }),
        )
        .unwrap();
        let u = s.battle().unwrap().unit(GRAFT).unwrap();
        assert!(u.plated_from(front));
        assert!(!u.plated_from(rear));
        for p in u.cells() {
            assert_eq!(u.melee_chance(front, p), 80);
            assert_eq!(u.melee_chance(rear, p), 100);
        }
    }
}

#[test]
fn ordinary_hits_on_a_bulwark_use_one_pool_and_one_property_charge() {
    let mut s = bulwark_study();
    apply(&mut s, &Battle(Command::EndTurn)).unwrap();
    for remaining in [4, 0] {
        let cmd = Battle(Command::Shoot {
            unit: SECOND,
            target: GRAFT,
        });
        apply_with_events_decided(&mut s, &cmd, true).unwrap();
        assert_eq!(
            s.battle().unwrap().unit(GRAFT).map_or(0, |u| u.hp()),
            remaining
        );
        assert_eq!(s.collateral().contains_key(&BIOTECH_HOUSE), remaining == 0);
    }
    assert_eq!(s.collateral()[&BIOTECH_HOUSE], BULWARK_VALUE);
    assert_eq!(s.battle().unwrap().outcome(), Some(Outcome::SquadWon));
}

#[test]
fn all_bulwark_shot_previews_match_damage_on_both_sides() {
    use sim::ranged::{ShotMode, shot_details};
    for (unit, expected) in [(FIRST, 0), (SECOND, 4)] {
        for mode in [ShotMode::Quick, ShotMode::Standard, ShotMode::Aimed] {
            let mut s = bulwark_study();
            if unit == SECOND {
                apply(&mut s, &Battle(Command::EndTurn)).unwrap();
            }
            let b = s.battle().unwrap();
            let actor = b.unit(unit).unwrap();
            let (preview, _) = shot_details(s.grid(), actor, b.unit(GRAFT).unwrap(), mode).unwrap();
            assert_eq!(preview.damage, expected);
            assert!(preview.chance > 0);
            let ap = b.ap_units(unit);
            let events =
                apply_with_events_decided(&mut s, &Battle(mode.command(unit, GRAFT)), true)
                    .unwrap();
            assert!(events.contains(&Event::Hit {
                attacker: unit,
                target: GRAFT,
                damage: expected
            }));
            let b = s.battle().unwrap();
            assert_eq!(b.ap_units(unit), ap - preview.ap_units);
            assert_eq!(b.unit(GRAFT).unwrap().hp(), BULWARK_HP - expected);
        }
    }
}

#[test]
fn bulwark_guard_uses_the_facing_after_the_step() {
    for (x, damage) in [(6, 0), (8, 4)] {
        let mut s = bulwark_study();
        apply(&mut s, &Battle(Command::Watch { unit: FIRST })).unwrap();
        apply(&mut s, &Battle(Command::EndTurn)).unwrap();
        let events = apply_with_events_decided(
            &mut s,
            &Battle(Command::Move {
                unit: GRAFT,
                to: at(x, 5),
            }),
            true,
        )
        .unwrap();
        assert!(
            events.contains(&Event::Hit {
                attacker: FIRST,
                target: GRAFT,
                damage
            }),
            "{events:?}"
        );
        let b = s.battle().unwrap();
        assert!(!b.unit(FIRST).unwrap().watching());
        assert_eq!(b.unit(GRAFT).unwrap().hp(), BULWARK_HP - damage);
    }
}
