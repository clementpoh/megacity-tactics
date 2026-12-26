//! The home-made charge, the cutting rig, Last stand and the flight harness (ADR 0016).
use super::*;
use crate::equipment::{HARNESS_USES, Item, Loadout, PACK_USES, Pouch};
use crate::events::Scatter;
use crate::fog::Facing;
use crate::grid::{CHARGE_BLAST, HOME_CHARGE_BLAST, Material, TileGridBuilder};
use crate::projects::{Briefing, Project};
use crate::prototype_map::part;
use crate::ranged::{CARBINE, ShotMode};
use crate::replay::{SimState, state_hash};
use crate::soldiers::{BLEED_OUT_TURNS, Down, Lineup, Soldier};

const A: UnitId = UnitId(1);
const B: UnitId = UnitId(2);
const FOE: UnitId = UnitId(10);

fn at(x: u16, y: u16, z: u8) -> GridPos {
    GridPos { x, y, z }
}

/// Bare floors, with some cells turned into walls and some taken away.
fn map(levels: u8, walls: &[GridPos], gaps: &[GridPos]) -> TileGrid {
    let mut map = TileGridBuilder::new(12, 5, levels);
    for z in 0..levels {
        for x in 0..12 {
            for y in 0..5 {
                let p = at(x, y, z);
                let kind = if walls.contains(&p) {
                    PartKind::Wall
                } else {
                    PartKind::Floor
                };
                if !gaps.contains(&p) {
                    map.place(p, part(kind, Material::Concrete, None, 5));
                }
            }
        }
    }
    map.build()
}

/// Two agents side by side with the same kit, and an enemy at the far end.
fn squad(kit: Item, foe: GridPos) -> Battle {
    let mut b = Battle::new(vec![
        Unit::new(A, Side::Squad, at(1, 1, 0), 10, 10),
        Unit::new(B, Side::Squad, at(1, 2, 0), 10, 9),
        Unit::new(FOE, Side::Enemy, foe, 10, 1),
    ])
    .with_salvage();
    let agents = [1, 2].map(|id| Some(Soldier::green(id)));
    let mut kits = [Loadout::default().without_belt(); crate::soldiers::FIELD_SIZE];
    kits[0] = kits[0].with(kit);
    kits[1] = kits[1].with(Item::Backpack(Backpack::MedicalPack));
    b.deploy(Lineup::checked(agents).unwrap().with_loadouts(kits));
    b
}

fn hash(b: &Battle, g: &TileGrid) -> u64 {
    state_hash(&SimState::mission(g.clone(), 0, b.clone(), 0))
}

const HARNESS: Item = Item::Backpack(Backpack::FlightHarness);
const RIG: Item = Item::Backpack(Backpack::CuttingRig);
const STAND: Item = Item::Belt(Pouch::First, Belt::LastStand);

fn leap(to: GridPos) -> Command {
    Command::Leap { unit: A, to }
}

#[test]
fn a_harness_crosses_gaps_and_changes_level_but_never_passes_a_wall() {
    // A hole in the upper floor over (1, 1), and a wall across the ground at x = 3.
    let wall: Vec<_> = (0..5).map(|y| at(3, y, 0)).collect();
    let g = map(2, &wall, &[at(1, 1, 1), at(2, 1, 1), at(1, 0, 1)]);
    let mut b = squad(HARNESS, at(11, 4, 0));
    let refused = |b: &Battle, to| b.check(&g, leap(to));
    assert_eq!(refused(&b, at(2, 3, 0)), Ok(()));
    assert_eq!(refused(&b, at(4, 1, 0)), Err(BattleError::Blocked));
    assert_eq!(refused(&b, at(1, 2, 0)), Err(BattleError::Occupied));
    assert_eq!(refused(&b, at(7, 1, 0)), Err(BattleError::OutOfRange));
    // Up through the hole, over the edge of it and past the wall below.
    assert_eq!(refused(&b, at(5, 1, 1)), Ok(()));
    let mut g2 = g.clone();
    let before = hash(&b, &g2);
    let effects = b
        .apply_recording_effects(
            &mut g2,
            leap(at(5, 1, 1)),
            AttackRoll::Hit,
            |_, _, _, _, _| AttackRoll::Hit,
        )
        .unwrap();
    let to = at(5, 1, 1);
    assert!(effects.events.contains(&Event::Leapt { unit: A, to }));
    let me = b.unit(A).unwrap();
    assert_eq!((me.pos(), me.hp()), (to, 10));
    assert_eq!(me.pack_uses(), HARNESS_USES - 1);
    assert_eq!(me.facing(), Facing::East);
    assert_ne!(hash(&b, &g2), before);

    // Back down needs open air: the hole, not the floor.
    b.set_ap(A, Ap::empty().begin_turn());
    assert_eq!(b.check(&g, leap(at(5, 1, 0))), Err(BattleError::Blocked));
    b.apply(&mut g2, leap(at(2, 1, 0))).unwrap();
    assert_eq!(b.unit(A).unwrap().hp(), 10, "no fall");
}

#[test]
fn a_harness_has_three_leaps_and_needs_free_hands_and_feet() {
    let mut g = map(1, &[], &[]);
    let mut b = squad(HARNESS, at(11, 4, 0));
    let mut kneeling = b.clone();
    kneeling.apply(&mut g, Command::Kneel { unit: A }).unwrap();
    let there = leap(at(3, 1, 0));
    assert_eq!(kneeling.check(&g, there), Err(BattleError::Kneeling));
    for to in [at(3, 1, 0), at(1, 1, 0), at(3, 1, 0)] {
        b.set_ap(A, Ap::empty().begin_turn());
        b.apply(&mut g, leap(to)).unwrap();
    }
    b.set_ap(A, Ap::empty().begin_turn());
    assert!(b.leap_reach(&g, A).is_empty());
    assert_eq!(
        b.check(&g, leap(at(1, 1, 0))),
        Err(BattleError::Unavailable)
    );
}

#[test]
fn a_landing_draws_a_shot_from_whoever_is_watching() {
    let mut g = map(1, &[], &[]);
    let mut b = squad(HARNESS, at(8, 1, 0));
    let foe = &mut b.units[2].0;
    foe.weapon = Some(CARBINE);
    foe.facing = Facing::West;
    foe.reactions = 1;
    let effects = b
        .apply_recording_effects(
            &mut g,
            leap(at(4, 1, 0)),
            AttackRoll::Hit,
            |_, _, _, _, _| AttackRoll::Hit,
        )
        .unwrap();
    assert!(
        effects
            .events
            .iter()
            .any(|e| matches!(e, Event::Reaction { unit: FOE, .. }))
    );
}

#[test]
fn a_rig_cuts_any_wall_at_once_and_only_a_short_way_off_hears_it() {
    let wall = at(2, 1, 0);
    let mut g = map(1, &[wall], &[]);
    let mut b = squad(RIG, at(11, 4, 0));
    let cut = |at| Command::Cut { unit: A, at };
    assert_eq!(
        b.check(&g, cut(at(1, 0, 0))),
        Err(BattleError::NotTargetable)
    );
    assert_eq!(b.check(&g, cut(at(5, 1, 0))), Err(BattleError::OutOfRange));
    let mut bare = b.clone();
    bare.units[0].0.equip(Loadout::default());
    assert_eq!(bare.check(&g, cut(wall)), Err(BattleError::Unavailable));
    let ap = b.ap_units(A);
    let effects = b
        .apply_recording_effects(&mut g, cut(wall), AttackRoll::Hit, |_, _, _, _, _| {
            AttackRoll::Hit
        })
        .unwrap();
    assert_eq!(ap - b.ap_units(A), CUT_AP * UNITS_PER_AP);
    assert_eq!(g.get(wall).unwrap().kind, PartKind::Rubble);
    assert!(effects.blasts.is_empty() && effects.explosion_rounds.is_empty());
    assert_eq!(effects.damage.len(), 1, "the owner is still billed");
    // The enemy at the other end of the room heard nothing.
    assert_eq!(b.lead(FOE), None);
}

#[test]
fn a_rig_cuts_the_floor_from_under_its_owner() {
    let mut g = map(2, &[], &[]);
    let mut b = squad(RIG, at(11, 4, 0));
    b.units[0].0.pos = at(5, 2, 1);
    let below = Command::Cut {
        unit: A,
        at: at(5, 2, 1),
    };
    b.apply(&mut g, below).unwrap();
    assert!(g.get(at(5, 2, 1)).is_none());
    let me = b.unit(A).unwrap();
    assert_eq!(
        (me.pos().z, me.hp()),
        (0, 10 - fall_damage(1, false, false))
    );
}

#[test]
fn people_in_sight_that_our_own_gear_hurts_were_hurt_on_purpose() {
    use crate::civilians::Affiliation;
    let harmed = |kit, levels, me, them, order, turns| {
        let mut g = map(levels, &[at(4, 1, 0)], &[]);
        let mut b = squad(kit, at(11, 4, 0));
        b.crowd = Crowd::new(vec![Civilian::new(
            CivilianId(1),
            them,
            Affiliation::Public,
        )]);
        b.units[0].0.pos = me;
        b.units[0].0.facing = Facing::East;
        b.apply(&mut g, order).unwrap();
        for _ in 0..turns {
            b.apply(&mut g, Command::EndTurn).unwrap();
        }
        (b.crowd().hurt(), b.crowd().harmed_on_purpose())
    };
    // Two tiles from the charge, where only the wider blast reaches.
    let charge = Command::PlaceHomeCharge {
        unit: A,
        at: at(4, 1, 0),
    };
    let kit = Item::Belt(Pouch::First, Belt::HomeCharge);
    let (me, them) = (at(3, 1, 0), at(4, 3, 0));
    assert_eq!(harmed(kit, 1, me, them, charge, 3), (1, 1));
    // The floor that the rig cuts from under somebody.
    let cut = Command::Cut {
        unit: A,
        at: at(6, 2, 1),
    };
    let (me, them) = (at(5, 2, 1), at(6, 2, 1));
    assert_eq!(harmed(RIG, 2, me, them, cut, 0), (1, 1));
}

/// Hurt `id` past their last hit point.
fn kill(b: &mut Battle, id: UnitId) -> Vec<Event> {
    let mut e = ActionEffects::default();
    b.hurt_unit(&mut e, id, 50);
    e.events
}

fn next_turn(b: &mut Battle, g: &mut TileGrid, id: UnitId) {
    loop {
        b.apply(g, Command::EndTurn).unwrap();
        if b.active() == Some(id) || b.unit(id).unwrap().down().is_some() {
            return;
        }
    }
}

#[test]
fn a_last_stand_gives_two_whole_turns_and_nothing_cuts_it_short() {
    let mut g = map(1, &[], &[]);
    let mut b = squad(STAND, at(11, 4, 0));
    let whole = hash(&b, &g);
    let events = kill(&mut b, A);
    assert_eq!(events, [Event::Stands { unit: A }]);
    let me = b.unit(A).unwrap();
    assert_eq!((me.hp(), me.down()), (0, None));
    assert!(!me.holds(Belt::LastStand) && me.was_downed());
    assert_ne!(hash(&b, &g), whole);
    // It happened in their own turn, which does not count.
    for left in [STAND_TURNS, STAND_TURNS - 1] {
        next_turn(&mut b, &mut g, A);
        assert_eq!(b.unit(A).unwrap().last_stand(), Some(left));
        assert!(kill(&mut b, A).is_empty(), "already on their last legs");
        assert!(b.ap_units(A) > 0);
    }
    b.apply(&mut g, Command::EndTurn).unwrap();
    let me = b.unit(A).unwrap();
    assert_eq!(me.down(), Some(Down::Bleeding(BLEED_OUT_TURNS)));
    assert_eq!(me.last_stand(), None);

    // Hit in somebody else's turn, they still get two.
    let mut b = squad(STAND, at(11, 4, 0));
    b.apply(&mut g, Command::EndTurn).unwrap();
    kill(&mut b, A);
    assert_eq!(b.unit(A).unwrap().last_stand(), Some(STAND_TURNS));
}

#[test]
fn an_agent_treated_during_their_last_stand_stays_up() {
    let mut g = map(1, &[], &[]);
    let mut b = squad(STAND, at(11, 4, 0));
    kill(&mut b, A);
    b.apply(&mut g, Command::EndTurn).unwrap();
    b.apply(&mut g, Command::Heal { unit: B, target: A })
        .unwrap();
    let me = b.unit(A).unwrap();
    assert_eq!((me.hp(), me.last_stand()), (HEAL_HP, None));
    assert_eq!(b.unit(B).unwrap().pack_uses(), PACK_USES - 1);
    for _ in 0..3 {
        next_turn(&mut b, &mut g, A);
    }
    assert_eq!(b.unit(A).unwrap().down(), None);
    kill(&mut b, A);
    assert!(b.unit(A).unwrap().down().is_some(), "one dose, one stand");
}

#[test]
fn a_second_dose_does_not_follow_straight_on_from_the_first() {
    let mut g = map(1, &[], &[]);
    let mut b = squad(STAND, at(11, 4, 0));
    b.units[0].0.belt = [Belt::LastStand; 2];
    kill(&mut b, A);
    for _ in 0..3 {
        next_turn(&mut b, &mut g, A);
    }
    let me = b.unit(A).unwrap();
    assert!(me.down().is_some() && me.holds(Belt::LastStand));
}

#[test]
fn a_home_made_charge_shakes_what_a_breaching_charge_leaves_alone() {
    const { assert!(HOME_CHARGE_BLAST.radius > CHARGE_BLAST.radius) };
    let (wall, beside, far) = (at(2, 1, 0), at(2, 2, 0), at(0, 2, 0));
    let run = |item, order: fn(UnitId, GridPos) -> Command| {
        let mut g = map(1, &[wall, beside, far], &[]);
        let mut b = squad(Item::Belt(Pouch::First, item), at(11, 4, 0));
        b.apply(&mut g, order(A, wall)).unwrap();
        assert!(!b.unit(A).unwrap().holds(item));
        let placed = hash(&b, &g);
        for _ in 0..4 {
            b.apply(&mut g, Command::EndTurn).unwrap();
        }
        assert_ne!(g.get(wall).unwrap().kind, PartKind::Wall);
        (g.get(beside).unwrap().hp, placed)
    };
    let bought = run(Belt::BreachingCharge, |unit, at| Command::PlaceCharge {
        unit,
        at,
    });
    let ours = run(Belt::HomeCharge, |unit, at| Command::PlaceHomeCharge {
        unit,
        at,
    });
    assert_eq!(bought.0 - ours.0, HOME_CHARGE_BLAST.area_damage);
    assert_ne!(bought.1, ours.1);
}

/// One agent who knows `project`, and one creature.
fn study(project: Option<Project>, creature: Unit) -> Battle {
    Battle::new(vec![
        Unit::with_facing(A, Side::Squad, at(1, 1, 0), 10, 9, Facing::East)
            .with_weapon(CARBINE)
            .with_briefing(Briefing::of(project)),
        creature,
        Unit::new(UnitId(11), Side::Enemy, at(11, 4, 0), 10, 0),
    ])
}

#[test]
fn a_studied_flock_loses_its_lead_bird_to_an_aimed_shot() {
    let mut g = map(1, &[], &[]);
    let flock = Unit::with_facing(FOE, Side::Enemy, at(4, 1, 0), FLOCK_BIRDS, 1, Facing::All)
        .with_kind(UnitKind::Murmuration);
    let shot = |mode| match mode {
        ShotMode::Aimed => Command::AimedShot {
            unit: A,
            target: FOE,
        },
        _ => Command::Shoot {
            unit: A,
            target: FOE,
        },
    };
    let lead = Event::Scattered {
        unit: FOE,
        cause: Scatter::Lead,
    };
    for (known, mode, gone) in [
        (Some(Project::FlockDissection), ShotMode::Aimed, true),
        (Some(Project::FlockDissection), ShotMode::Standard, false),
        (None, ShotMode::Aimed, false),
    ] {
        let mut b = study(known, flock.clone());
        let effects = b
            .apply_recording_effects(&mut g, shot(mode), AttackRoll::Hit, |_, _, _, _, _| {
                AttackRoll::Hit
            })
            .unwrap();
        assert_eq!(b.unit(FOE).is_none(), gone, "{known:?} {mode:?}");
        assert_eq!(effects.events.contains(&lead), gone);
    }
}

#[test]
fn a_studied_borer_is_marked_behind_a_wall_until_it_is_down() {
    let borer = Unit::new(FOE, Side::Enemy, at(8, 1, 0), BORER_HP, 1).with_kind(UnitKind::Borer);
    assert!(study(None, borer.clone()).borer_digs().is_empty());
    let mut b = study(Some(Project::GutStone), borer);
    assert_eq!(b.borer_digs(), [at(8, 1, 0)]);
    b.units[1].0.down = Some(Down::Unconscious(2));
    assert!(b.borer_digs().is_empty());
}

#[test]
fn a_studied_shell_shows_the_steps_it_then_takes() {
    let shell = |x| {
        let shell = Unit::with_facing(FOE, Side::Enemy, at(x, 1, 0), 1, 1, Facing::All)
            .with_kind(UnitKind::Husk(HuskState::Shell));
        study(Some(Project::HuskTissue), shell)
    };
    let mut g = map(1, &[], &[]);
    let mut b = shell(6);
    let marked = b.shell_steps(&g);
    assert_eq!(marked, [at(5, 1, 0), at(4, 1, 0)]);
    b.apply(&mut g, Command::EndTurn).unwrap();
    assert_eq!(b.active(), Some(FOE));
    assert_eq!(b.shell_steps(&g), marked);
    for order in crate::enemy_ai::plan_turn(&g, &b) {
        b.apply(&mut g, order).unwrap();
    }
    assert_eq!(b.unit(FOE).unwrap().pos(), marked[1]);
    // Not one the squad cannot see, and nothing without the study.
    let wall: Vec<_> = (0..5).map(|y| at(3, y, 0)).collect();
    assert!(shell(6).shell_steps(&map(1, &wall, &[])).is_empty());
    let untaught = study(None, shell(6).units[1].0.clone());
    assert!(untaught.shell_steps(&g).is_empty());
}
