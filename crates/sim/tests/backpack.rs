//! Backpacks (ADR 0024): the field medical pack, the jammer, and stocking them.
#![allow(clippy::unwrap_used)]

use sim::{
    battle::{Battle, BattleError, Command, HEAL_AP, HEAL_HP, JAM_RADIUS, Side, Unit, UnitKind},
    city::{Campaign, CityError, START_FUNDING, Supply},
    civilians::{Affiliation, Awareness, Civilian, CivilianId},
    equipment::{Backpack, Belt, Item, Loadout, PACK_USES, Pouch},
    events::{Event, apply_with_events_decided},
    grid::{GridPos, MapPart, Material, PartKind, TileGridBuilder},
    makers::{Maker, PACK_PRICE, maker},
    prototype_map::BIOTECH_HOUSE,
    replay::{Command::Battle as Order, SimState, StepError, state_hash},
    sites::PANORAMA,
    soldiers::SoldierId,
    turn::UnitId,
};

const MEDIC: UnitId = UnitId(1);
const FRIEND: UnitId = UnitId(2);
const ENEMY: UnitId = UnitId(3);
const TREAT: Command = Command::Heal {
    unit: MEDIC,
    target: FRIEND,
};

fn at(x: u16, y: u16) -> GridPos {
    GridPos { x, y, z: 0 }
}

fn wearing(backpack: Backpack) -> Loadout {
    Loadout {
        backpack,
        ..Loadout::default()
    }
}

/// An open 16 x 5 floor. The medic acts first with a friend beside them. The enemy
/// can reach both.
fn scene(kit: Loadout) -> SimState {
    let mut b = TileGridBuilder::new(16, 5, 1);
    for y in 0..5 {
        for x in 0..16 {
            let floor = MapPart {
                kind: PartKind::Floor,
                material: Material::Concrete,
                owner: None,
                value: 0,
                hp: 20,
                embedded: None,
            };
            b.place(at(x, y), floor);
        }
    }
    let unit = |id, side, p, initiative| Unit::new(id, side, p, 10, initiative);
    let battle = Battle::new(vec![
        unit(MEDIC, Side::Squad, at(2, 2), 9).with_loadout(kit),
        unit(FRIEND, Side::Squad, at(3, 2), 2).with_loadout(Loadout::default()),
        unit(ENEMY, Side::Enemy, at(3, 3), 5),
    ]);
    SimState::mission(b.build(), 1, battle, 0)
}

fn give(s: &mut SimState, command: Command) -> Result<Vec<Event>, StepError> {
    apply_with_events_decided(s, &Order(command), true)
}

fn refused(s: &SimState, command: Command) -> BattleError {
    s.battle().unwrap().check(s.grid(), command).unwrap_err()
}

fn hp(s: &SimState, id: UnitId) -> u16 {
    s.battle().unwrap().unit(id).unwrap().hp()
}

/// The enemy knifes the friend this many times over as many rounds, and it is the medic's
/// turn again.
fn wound(s: &mut SimState, times: usize) {
    for _ in 0..times {
        give(s, Command::EndTurn).unwrap();
        let blow = Command::Attack {
            unit: ENEMY,
            target: FRIEND,
        };
        give(s, blow).unwrap();
        while s.battle().unwrap().active() != Some(MEDIC) {
            give(s, Command::EndTurn).unwrap();
        }
    }
}

#[test]
fn a_medical_pack_heals_a_neighbour_twice_a_mission_and_never_past_full() {
    let mut s = scene(wearing(Backpack::MedicalPack));
    assert_eq!(refused(&s, TREAT), BattleError::Unavailable, "unhurt");
    wound(&mut s, 2);
    let hurt = hp(&s, FRIEND);
    assert!(hurt > 0 && hurt + HEAL_HP < 10, "{hurt}");
    let before = s.battle().unwrap().ap(MEDIC);
    let healed = |hp| Event::Healed {
        unit: MEDIC,
        target: FRIEND,
        hp,
    };
    assert_eq!(give(&mut s, TREAT).unwrap(), [healed(HEAL_HP)]);
    assert_eq!(hp(&s, FRIEND), hurt + HEAL_HP);
    let spent = u16::from(before - s.battle().unwrap().ap(MEDIC));
    assert_eq!(spent, HEAL_AP);

    let missing = 10 - hp(&s, FRIEND);
    assert!((1..HEAL_HP).contains(&missing));
    assert_eq!(give(&mut s, TREAT).unwrap(), [healed(missing)]);
    assert_eq!(hp(&s, FRIEND), 10);
    let unit = |s: &SimState| s.battle().unwrap().unit(MEDIC).unwrap().pack_uses();
    assert_eq!((PACK_USES, unit(&s)), (2, 0));
    wound(&mut s, 1);
    assert_eq!(refused(&s, TREAT), BattleError::Unavailable, "used up");
}

#[test]
fn a_medical_pack_needs_a_standing_patient_in_reach() {
    let mut s = scene(wearing(Backpack::MedicalPack));
    wound(&mut s, 1);
    let own = Command::Heal {
        unit: MEDIC,
        target: MEDIC,
    };
    let foe = Command::Heal {
        unit: MEDIC,
        target: ENEMY,
    };
    assert_eq!(refused(&s, own), BattleError::Unavailable);
    assert_eq!(refused(&s, foe), BattleError::NotSquad);
    let step = Command::Move {
        unit: MEDIC,
        to: at(1, 2),
    };
    give(&mut s, step).unwrap();
    assert_eq!(refused(&s, TREAT), BattleError::NotAdjacent);

    let mut bare = scene(Loadout::default());
    wound(&mut bare, 1);
    assert_eq!(refused(&bare, TREAT), BattleError::Unavailable, "no pack");
}

/// A camera `gap` tiles from an agent wearing `backpack`, both looking at a turned Window.
fn filmed(gap: u16, backpack: Backpack) -> SimState {
    let grid = scene(Loadout::default()).grid().clone();
    let battle = Battle::with_civilians(
        vec![
            Unit::new(MEDIC, Side::Squad, at(2, 2), 10, 9).with_loadout(wearing(backpack)),
            Unit::new(ENEMY, Side::Enemy, at(2 + gap, 4), 10, 5).with_kind(UnitKind::Window),
        ],
        vec![
            Civilian::press(CivilianId(1), at(2 + gap, 2)),
            Civilian::new(CivilianId(2), at(2 + gap, 1), Affiliation::Public),
        ],
    );
    SimState::mission(grid, 1, battle, 0)
}

fn witnesses(s: &SimState) -> Vec<CivilianId> {
    let crowd = s.battle().unwrap().crowd();
    crowd.witnesses().map(Civilian::id).collect()
}

#[test]
fn a_jammer_stops_the_cameras_near_it_and_nobody_elses_eyes() {
    let [press, bystander] = [1, 2].map(CivilianId);
    let seen = |gap, pack| witnesses(&filmed(gap, pack));
    assert_eq!(seen(JAM_RADIUS, Backpack::None), [press, bystander]);
    assert_eq!(seen(JAM_RADIUS, Backpack::Jammer), [bystander]);
    assert_eq!(seen(JAM_RADIUS + 1, Backpack::Jammer), [press, bystander]);

    // It works only while it is close. Walk away and the camera has its pictures.
    let mut s = filmed(JAM_RADIUS, Backpack::Jammer);
    assert!(s.battle().unwrap().camera_jammed(at(2 + JAM_RADIUS, 2)));
    let away = Command::Move {
        unit: MEDIC,
        to: at(1, 2),
    };
    give(&mut s, away).unwrap();
    let crowd = s.battle().unwrap().crowd();
    assert_eq!(crowd.get(press).unwrap().awareness(), Awareness::Witness);
}

#[test]
fn what_is_on_the_back_is_part_of_the_state() {
    let mut all = Backpack::ALL
        .map(|pack| state_hash(&scene(wearing(pack))))
        .to_vec();
    let mut s = scene(wearing(Backpack::MedicalPack));
    wound(&mut s, 1);
    all.push(state_hash(&s));
    give(&mut s, TREAT).unwrap();
    all.push(state_hash(&s));
    all.sort_unstable();
    all.dedup();
    assert_eq!(all.len(), 6);
}

#[test]
fn two_of_each_backpack_are_shared_until_their_makers_sell_more() {
    for (kind, seller, faction) in [
        (Backpack::MedicalPack, Maker::Amarant, BIOTECH_HOUSE),
        (Backpack::Jammer, Maker::Panorama, PANORAMA),
    ] {
        let (mut c, _) = Campaign::prototype();
        let pack = Item::Backpack(kind);
        assert_eq!(maker(pack), Some(seller));
        assert_eq!(seller.faction(), Some(faction));
        let limited = |free, owned| Supply::Limited { free, owned };
        assert_eq!(c.supply(pack), limited(2, 2));
        let [a, b, d] = [1, 2, 3].map(SoldierId);
        c.equip(a, pack).unwrap();
        c.equip(b, pack).unwrap();
        assert_eq!(c.equip(d, pack), Err(CityError::OutOfStock));
        c.buy(pack).unwrap();
        assert_eq!(c.funding(), START_FUNDING - PACK_PRICE);
        c.equip(d, pack).unwrap();
        assert_eq!(c.supply(pack), limited(0, 3));
    }
}

/// Earlier saves can hold a trade for a stim, and must still get one.
#[test]
fn house_amarant_still_trades_a_stim_before_a_backpack() {
    let (c, _) = Campaign::prototype();
    let stim = Item::Belt(Pouch::First, Belt::FieldStim);
    assert_eq!(c.spare(BIOTECH_HOUSE), Some(stim));
}
