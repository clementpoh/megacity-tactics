//! Loadouts (ADR 0024): the three slots, armour that wears down, and the Bureau's stores.
#![allow(clippy::unwrap_used)]

use proptest::prelude::*;
use sim::{
    battle::{
        ATTACK_DAMAGE, Battle, BattleError, Command, PERSON_DAMAGE, SUBDUE_DAMAGE, Side, Unit,
        UnitKind,
    },
    city::{Campaign, CityError, Supply},
    civilians::{Affiliation, Civilian, CivilianId, Movement},
    equipment::{
        Armour, BULK_STEP, Item, Loadout, MainWeapon, PLATE_POINTS, Secondary, UNARMED_DAMAGE,
        VEST_POINTS,
    },
    events::{Event, apply_with_events_decided},
    fog::Facing,
    grid::{
        Embedded, EmbeddedSystem, GAS_TANK_BLAST, GridPos, MapPart, Material, PartKind, TileGrid,
        TileGridBuilder,
    },
    ranged::{CARBINE, MARKSMAN_RIFLE, PISTOL, SUPPRESSED_PISTOL, ShotMode},
    replay::{Command::Battle as Order, SimState, StepError, state_hash},
    scrutiny::GUNFIRE_ROUND,
    soldiers::SoldierId,
    turn::UnitId,
};

const AGENT: UnitId = UnitId(1);
const ENEMY: UnitId = UnitId(2);

fn at(x: u16, y: u16) -> GridPos {
    GridPos { x, y, z: 0 }
}

fn part(kind: PartKind) -> MapPart {
    MapPart {
        kind,
        material: Material::Concrete,
        owner: None,
        value: 0,
        hp: 20,
        embedded: None,
    }
}

fn floor(extra: &[(GridPos, MapPart)]) -> TileGrid {
    let mut b = TileGridBuilder::new(16, 5, 1);
    for y in 0..5 {
        for x in 0..16 {
            b.place(at(x, y), part(PartKind::Floor));
        }
    }
    for (p, part) in extra {
        b.place(*p, part.clone());
    }
    b.build()
}

fn agent(loadout: Loadout) -> Unit {
    Unit::with_facing(AGENT, Side::Squad, at(2, 2), 10, 9, Facing::East).with_loadout(loadout)
}

fn enemy(x: u16) -> Unit {
    Unit::with_facing(ENEMY, Side::Enemy, at(x, 2), 30, 5, Facing::West).with_weapon(CARBINE)
}

fn scene(loadout: Loadout, x: u16) -> SimState {
    let battle = Battle::new(vec![agent(loadout), enemy(x)]);
    SimState::mission(floor(&[]), 7, battle, 0)
}

fn give(s: &mut SimState, command: Command) -> Result<Vec<Event>, StepError> {
    apply_with_events_decided(s, &Order(command), true)
}

fn unit(s: &SimState, id: UnitId) -> &Unit {
    s.battle().unwrap().unit(id).unwrap()
}

fn with(item: Item) -> Loadout {
    Loadout::default().with(item)
}

const STRIKE: Command = Command::Attack {
    unit: AGENT,
    target: ENEMY,
};
const SIDEARM: Command = Command::SidearmShot {
    unit: AGENT,
    target: ENEMY,
};

#[test]
fn the_secondary_slot_sets_melee_damage_and_only_a_baton_subdues() {
    for (secondary, damage) in [
        (Secondary::Knife, ATTACK_DAMAGE),
        (Secondary::Baton, UNARMED_DAMAGE),
        (Secondary::Pistol, UNARMED_DAMAGE),
        (Secondary::SuppressedPistol, UNARMED_DAMAGE),
    ] {
        let mut s = scene(with(Item::Secondary(secondary)), 3);
        let subdue = Command::Subdue {
            unit: AGENT,
            target: ENEMY,
        };
        assert_eq!(
            s.battle().unwrap().check(s.grid(), subdue).is_ok(),
            secondary == Secondary::Baton,
            "{secondary:?}"
        );
        give(&mut s, STRIKE).unwrap();
        assert_eq!(unit(&s, ENEMY).hp(), 30 - damage, "{secondary:?}");
    }
}

#[test]
fn an_unarmed_strike_knocks_out_where_a_knife_kills() {
    use sim::soldiers::Down;
    for secondary in Secondary::ALL {
        let weak = Unit::with_facing(ENEMY, Side::Enemy, at(3, 2), 2, 5, Facing::West);
        // Someone else still stands, so the fight goes on.
        let other = Unit::new(UnitId(9), Side::Enemy, at(14, 2), 9, 1);
        let battle = Battle::new(vec![agent(with(Item::Secondary(secondary))), weak, other]);
        let mut s = SimState::mission(floor(&[]), 7, battle, 0);
        give(&mut s, STRIKE).unwrap();
        let down = |s: &SimState| s.battle().unwrap().unit(ENEMY).map(Unit::down);
        if matches!(secondary, Secondary::Knife | Secondary::Hammer) {
            assert_eq!(down(&s), None);
            continue;
        }
        assert!(matches!(down(&s), Some(Some(Down::Unconscious(_)))));
        // Another blow keeps them out, and nothing hits a restrained captive.
        let rest = |s: &mut SimState| {
            give(s, Command::EndTurn).unwrap();
            while s.battle().unwrap().active() != Some(AGENT) {
                give(s, Command::EndTurn).unwrap();
            }
        };
        rest(&mut s);
        let events = give(&mut s, STRIKE).unwrap();
        assert_eq!(events, [Event::KnockedOut { unit: ENEMY }]);
        assert!(matches!(down(&s), Some(Some(Down::Unconscious(_)))));
        give(
            &mut s,
            Command::Restrain {
                unit: AGENT,
                target: ENEMY,
            },
        )
        .unwrap();
        rest(&mut s);
        assert_eq!(
            give(&mut s, STRIKE),
            Err(StepError::Battle(BattleError::Unavailable))
        );
        assert_eq!(down(&s), Some(Some(Down::Restrained)));
    }
}

#[test]
fn a_knife_breaks_a_part_faster_than_bare_hands() {
    for (secondary, left) in [(Secondary::Knife, 16), (Secondary::Pistol, 18)] {
        let grid = floor(&[(at(3, 2), part(PartKind::Prop))]);
        let battle = Battle::new(vec![agent(with(Item::Secondary(secondary))), enemy(12)]);
        let mut s = SimState::mission(grid, 7, battle, 0);
        give(
            &mut s,
            Command::AttackPart {
                unit: AGENT,
                at: at(3, 2),
            },
        )
        .unwrap();
        assert_eq!(s.grid().get(at(3, 2)).unwrap().hp, left);
    }
}

#[test]
fn each_shot_uses_the_gun_in_the_slot_it_names() {
    let loadout =
        with(Item::Main(MainWeapon::MarksmanRifle)).with(Item::Secondary(Secondary::Pistol));
    let mut s = scene(loadout, 5);
    let ap = s.battle().unwrap().ap_units(AGENT);
    let (preview, _) = sim::ranged::shot_details(
        s.grid(),
        unit(&s, AGENT),
        unit(&s, ENEMY),
        ShotMode::Sidearm,
    )
    .unwrap();
    assert_eq!(
        (preview.damage, preview.chance),
        (PISTOL.damage, PISTOL.accuracy)
    );
    give(&mut s, SIDEARM).unwrap();
    assert_eq!(unit(&s, ENEMY).hp(), 30 - PISTOL.damage);
    assert_eq!(
        ap - s.battle().unwrap().ap_units(AGENT),
        ShotMode::Sidearm.ap_units(PISTOL)
    );
    // The rifle costs more than the AP left, so the sidearm is still worth having.
    let main = Command::Shoot {
        unit: AGENT,
        target: ENEMY,
    };
    assert_eq!(
        give(&mut s, main),
        Err(StepError::Battle(BattleError::NotEnoughAp))
    );
    let mut fresh = scene(loadout, 5);
    give(&mut fresh, main).unwrap();
    assert_eq!(unit(&fresh, ENEMY).hp(), 30 - MARKSMAN_RIFLE.damage);
}

#[test]
fn a_sidearm_shot_needs_a_sidearm_and_keeps_its_own_range() {
    let mut knife = scene(Loadout::default(), 5);
    assert_eq!(
        knife.battle().unwrap().check(knife.grid(), SIDEARM),
        Err(BattleError::OutOfRange)
    );
    assert!(give(&mut knife, SIDEARM).is_err());
    assert_eq!(unit(&knife, ENEMY).hp(), 30);
    let pistol = with(Item::Secondary(Secondary::Pistol));
    let reach = 2 + PISTOL.max_range;
    assert!(give(&mut scene(pistol, reach), SIDEARM).is_ok());
    assert!(give(&mut scene(pistol, reach + 1), SIDEARM).is_err());
}

#[test]
fn a_suppressed_shot_draws_no_scrutiny_and_carries_three_cells() {
    // Nobody can see the shot: walls stand between it and both listeners.
    let run = |secondary, distance: u16| {
        let walls: Vec<_> = (0..16).map(|x| (at(x, 3), part(PartKind::Wall))).collect();
        let mut b = TileGridBuilder::new(16, 10, 1);
        for y in 0..10 {
            for x in 0..16 {
                b.place(at(x, y), part(PartKind::Floor));
            }
        }
        for (p, wall) in walls {
            b.place(p, wall);
        }
        let person = Civilian::new(CivilianId(1), at(2, 2 + distance), Affiliation::Public);
        let battle = Battle::with_civilians(
            vec![agent(with(Item::Secondary(secondary))), enemy(5)],
            vec![person],
        );
        let mut s = SimState::mission(b.build(), 7, battle, 0);
        give(&mut s, SIDEARM).unwrap();
        let fled = s
            .battle()
            .unwrap()
            .crowd()
            .get(CivilianId(1))
            .unwrap()
            .movement()
            != Movement::Staying;
        (s.event_scrutiny(), fled)
    };
    assert_eq!(run(Secondary::Pistol, 4), (GUNFIRE_ROUND, true));
    assert_eq!(run(Secondary::SuppressedPistol, 3), (0, true));
    assert_eq!(run(Secondary::SuppressedPistol, 4), (0, false));
    let s = scene(Loadout::default(), 5);
    assert_eq!(s.shot_scrutiny_of(SUPPRESSED_PISTOL), 0);
    assert_eq!(s.shot_scrutiny_of(CARBINE), GUNFIRE_ROUND);
}

#[test]
fn a_vest_takes_the_first_points_and_does_not_come_back() {
    let mut s = scene(Loadout::default(), 5);
    give(&mut s, Command::EndTurn).unwrap();
    let shot = Command::Shoot {
        unit: ENEMY,
        target: AGENT,
    };
    let events = give(&mut s, shot).unwrap();
    assert!(events.contains(&Event::ArmourHit {
        unit: AGENT,
        soaked: VEST_POINTS,
        left: 0
    }));
    assert!(events.contains(&Event::Hit {
        attacker: ENEMY,
        target: AGENT,
        damage: CARBINE.damage - VEST_POINTS
    }));
    let events = give(&mut s, shot).unwrap();
    assert!(!events.iter().any(|e| matches!(e, Event::ArmourHit { .. })));
    let me = unit(&s, AGENT);
    assert_eq!(me.armour(), 0);
    assert_eq!(me.hp(), 10 - (2 * CARBINE.damage - VEST_POINTS));
    give(&mut s, Command::EndTurn).unwrap();
    assert_eq!(unit(&s, AGENT).armour(), 0);
}

#[test]
fn armour_soaks_melee_and_a_baton() {
    // Enemy blow, unarmed strike and baton, each against a vest.
    let vested = |u: Unit| u.with_loadout(Loadout::default());
    let mut s = scene(Loadout::default(), 3);
    give(&mut s, Command::EndTurn).unwrap();
    let blow = Command::Attack {
        unit: ENEMY,
        target: AGENT,
    };
    give(&mut s, blow).unwrap();
    let me = unit(&s, AGENT);
    assert_eq!((me.hp(), me.armour()), (10, VEST_POINTS - PERSON_DAMAGE));
    let subdue = Command::Subdue {
        unit: AGENT,
        target: ENEMY,
    };
    for (command, damage) in [(STRIKE, UNARMED_DAMAGE), (subdue, SUBDUE_DAMAGE)] {
        let baton = agent(with(Item::Secondary(Secondary::Baton)));
        let battle = Battle::new(vec![baton, vested(enemy(3))]);
        let mut s = SimState::mission(floor(&[]), 7, battle, 0);
        give(&mut s, command).unwrap();
        give(&mut s, command).unwrap();
        let them = unit(&s, ENEMY);
        assert_eq!(them.armour(), 0, "{command:?}");
        assert_eq!(them.hp(), 30 - (2 * damage - VEST_POINTS), "{command:?}");
    }
}

/// A Vatborn beside an agent in `armour`, with a wall three cells along.
fn brute(armour: Armour) -> SimState {
    let wall = MapPart {
        hp: 8,
        ..part(PartKind::Wall)
    };
    let brute = Unit::with_facing(ENEMY, Side::Enemy, at(1, 2), 12, 15, Facing::East)
        .with_kind(UnitKind::Vatborn);
    let battle = Battle::new(vec![agent(with(Item::Armour(armour))), brute]);
    SimState::mission(floor(&[(at(3, 2), wall)]), 7, battle, 0)
}

const PUNCH: Command = Command::Attack {
    unit: ENEMY,
    target: AGENT,
};

#[test]
fn a_slam_goes_past_armour() {
    let mut s = brute(Armour::Vest);
    let events = give(&mut s, PUNCH).unwrap();
    let slam = events
        .iter()
        .find_map(|e| match e {
            Event::Slam { damage, .. } => Some(*damage),
            _ => None,
        })
        .unwrap();
    assert!(slam > 0);
    let me = unit(&s, AGENT);
    assert_eq!(me.armour(), 0);
    assert_eq!(me.hp(), 10 - (ATTACK_DAMAGE - VEST_POINTS) - slam);
}

#[test]
fn a_slam_or_a_fall_leaves_armour_on_the_target() {
    use sim::battle::{SLAM_DAMAGE, fall_damage};
    // A shove does no damage of its own, so whatever is lost came from the landing.
    let shove = |grid, z| {
        let on = |x| GridPos { x, y: 2, z };
        let me = Unit::with_facing(AGENT, Side::Squad, on(2), 10, 9, Facing::East);
        let them = Unit::with_facing(ENEMY, Side::Enemy, on(3), 30, 5, Facing::West)
            .with_loadout(Loadout::default());
        let mut s = SimState::mission(grid, 7, Battle::new(vec![me, them]), 0);
        let order = Command::Shove {
            unit: AGENT,
            at: on(3),
        };
        let events = give(&mut s, order).unwrap();
        assert!(!events.iter().any(|e| matches!(e, Event::ArmourHit { .. })));
        let them = unit(&s, ENEMY);
        assert_eq!(them.armour(), VEST_POINTS);
        (them.pos(), 30 - them.hp())
    };
    let wall = floor(&[(at(4, 2), part(PartKind::Wall))]);
    assert_eq!(shove(wall, 0), (at(3, 2), SLAM_DAMAGE));

    // A deck that ends beside the target, one storey up.
    let mut deck = TileGridBuilder::new(6, 5, 2);
    for x in 0..6 {
        deck.place(at(x, 2), part(PartKind::Floor));
        if x < 4 {
            deck.place(GridPos { z: 1, ..at(x, 2) }, part(PartKind::Floor));
        }
    }
    assert_eq!(
        shove(deck.build(), 1),
        (at(4, 2), fall_damage(1, false, false))
    );
}

#[test]
fn a_haymaker_that_plate_stops_still_throws_its_target() {
    let brute = Unit::with_facing(ENEMY, Side::Enemy, at(1, 2), 12, 15, Facing::East)
        .with_kind(UnitKind::Vatborn);
    let battle = Battle::new(vec![agent(with(Item::Armour(Armour::Plate))), brute]);
    let mut s = SimState::mission(floor(&[]), 7, battle, 0);
    // Wind up, let the agent stand still, then land it.
    give(&mut s, Command::EndTurn).unwrap();
    assert_eq!(unit(&s, ENEMY).haymaker_target(), Some(at(2, 2)));
    give(&mut s, Command::EndTurn).unwrap();
    give(&mut s, PUNCH).unwrap();
    let me = unit(&s, AGENT);
    assert_eq!((me.hp(), me.armour()), (10, PLATE_POINTS - ATTACK_DAMAGE));
    assert_eq!(me.pos(), at(3, 2));
}

#[test]
fn armour_soaks_a_blast_but_not_a_burn() {
    let tank = MapPart {
        hp: 1,
        embedded: Some(Embedded {
            system: EmbeddedSystem::GasTank,
            owner: None,
            value: 0,
        }),
        ..part(PartKind::Prop)
    };
    let battle = Battle::new(vec![agent(with(Item::Armour(Armour::Plate))), enemy(14)]);
    let mut s = SimState::mission(floor(&[(at(3, 2), tank)]), 7, battle, 0);
    give(
        &mut s,
        Command::AttackPart {
            unit: AGENT,
            at: at(3, 2),
        },
    )
    .unwrap();
    let blast = GAS_TANK_BLAST.unit_damage;
    assert_eq!(unit(&s, AGENT).armour(), PLATE_POINTS.saturating_sub(blast));
    assert_eq!(
        unit(&s, AGENT).hp(),
        10 - blast.saturating_sub(PLATE_POINTS)
    );

    let mut s = scene(Loadout::default(), 14);
    give(&mut s, Command::Ignite { unit: AGENT }).unwrap();
    give(&mut s, Command::EndTurn).unwrap();
    give(&mut s, Command::EndTurn).unwrap();
    assert_eq!(unit(&s, AGENT).armour(), VEST_POINTS);
    assert!(unit(&s, AGENT).hp() < 10);
}

#[test]
fn plate_slows_every_step_and_stands_firm() {
    let wall = MapPart {
        hp: 1,
        ..part(PartKind::Prop)
    };
    let mut grid = floor(&[(at(3, 3), wall)]);
    let _ = grid.damage(at(3, 3), 1);
    let cost = |armour, to| {
        let battle = Battle::new(vec![agent(with(Item::Armour(armour))), enemy(14)]);
        battle.movement_cost(&grid, AGENT, at(2, 2), to).unwrap()
    };
    for (to, factor) in [(at(3, 2), 1), (at(3, 1), 1), (at(3, 3), 2)] {
        assert_eq!(
            cost(Armour::Plate, to),
            cost(Armour::None, to) + BULK_STEP * factor
        );
        assert_eq!(cost(Armour::Vest, to), cost(Armour::None, to));
    }
    // Three straight steps fit a fresh turn, not four, and the preview agrees.
    let mut s = scene(with(Item::Armour(Armour::Plate)), 14);
    let reach = s.battle().unwrap().reach(s.grid());
    assert!(reach.contains_key(&at(5, 2)) && !reach.contains_key(&at(6, 2)));
    for x in 3..=5 {
        give(
            &mut s,
            Command::Move {
                unit: AGENT,
                to: at(x, 2),
            },
        )
        .unwrap();
    }
    assert_eq!(s.battle().unwrap().ap_units(AGENT), 1);
    assert_eq!(
        agent(with(Item::Armour(Armour::Plate))).knockback_distance(1),
        0
    );
    assert_eq!(
        agent(with(Item::Armour(Armour::Vest))).knockback_distance(1),
        1
    );
}

#[test]
fn the_stores_run_out_and_a_swap_returns_the_old_item() {
    let (mut c, _) = Campaign::prototype();
    let [a, b, d] = [1, 2, 3].map(SoldierId);
    let rifle = Item::Main(MainWeapon::MarksmanRifle);
    assert_eq!(c.supply(rifle), Supply::Limited { free: 2, owned: 2 });
    c.equip(a, rifle).unwrap();
    c.equip(b, rifle).unwrap();
    assert_eq!(c.supply(rifle), Supply::Limited { free: 0, owned: 2 });
    assert_eq!(c.equip(d, rifle), Err(CityError::OutOfStock));
    // Choosing what you already hold changes nothing.
    c.equip(a, rifle).unwrap();
    c.equip(a, Item::Main(MainWeapon::Carbine)).unwrap();
    c.equip(d, rifle).unwrap();
    assert_eq!(
        c.supply(Item::Secondary(Secondary::Knife)),
        Supply::Unlimited
    );
}

#[test]
fn a_loadout_persists_and_deploys_with_its_owner() {
    let (mut c, _) = Campaign::prototype();
    let [mara, nell] = [1, 3].map(SoldierId);
    c.equip(nell, Item::Armour(Armour::Plate)).unwrap();
    c.equip(nell, Item::Secondary(Secondary::Baton)).unwrap();
    let kept = c.roster().members()[2].loadout;
    let district = c
        .districts()
        .iter()
        .map(|d| d.id)
        .find(|&d| c.incident(d).is_some())
        .unwrap();
    let mut old = c.clone();
    let plan = c.launch_with_squad(district, &[nell, mara]).unwrap();
    assert_eq!(
        c.equip(nell, Item::Armour(Armour::None)),
        Err(CityError::MissionUnderway)
    );
    let start = plan.start();
    // The first seat belongs to Nell, whatever her place on the roster.
    assert_eq!(unit(&start, UnitId(1)).loadout(), Some(kept));
    assert_eq!(unit(&start, UnitId(1)).armour(), PLATE_POINTS);
    assert_eq!(unit(&start, UnitId(2)).loadout(), Some(Loadout::default()));
    assert_eq!(c.roster().members()[2].loadout, kept);

    // A journal from before loadouts replays with the issue everyone had.
    let before = old
        .launch_pre_loadouts(district, &[nell, mara])
        .unwrap()
        .start();
    let agent = unit(&before, UnitId(1));
    assert_eq!((agent.loadout(), agent.armour()), (None, 0));
    assert!(agent.has_baton() && agent.melee_damage() == ATTACK_DAMAGE);
    assert_ne!(state_hash(&start), state_hash(&before));
}

proptest! {
    /// Armour and hit points together lose exactly the damage dealt, and armour goes first.
    #[test]
    fn armour_goes_before_hit_points(armour in 0..Armour::ALL.len(), hits in 1usize..4) {
        let armour = Armour::ALL[armour];
        let mut s = scene(with(Item::Armour(armour)), 5);
        let mut dealt = 0;
        for _ in 0..hits {
            if s.battle().unwrap().active() == Some(AGENT) {
                give(&mut s, Command::EndTurn).unwrap();
            }
            if s.battle().unwrap().ap_units(ENEMY) < ShotMode::Standard.ap_units(CARBINE) {
                give(&mut s, Command::EndTurn).unwrap();
                continue;
            }
            give(&mut s, Command::Shoot { unit: ENEMY, target: AGENT }).unwrap();
            dealt += CARBINE.damage;
            let Some(me) = s.battle().unwrap().unit(AGENT) else { break };
            prop_assert_eq!(me.armour(), armour.points().saturating_sub(dealt));
            prop_assert_eq!(me.hp(), 10 - dealt.saturating_sub(armour.points()));
        }
    }
}
