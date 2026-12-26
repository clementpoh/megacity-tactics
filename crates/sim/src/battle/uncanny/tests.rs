use super::*;
use crate::civilians::Affiliation;
use crate::fog::Facing;
use crate::grid::{Element, Material, TileGridBuilder};
use crate::projects::Briefing;
use crate::prototype_map::part;
use crate::soldiers::{Knacks, Lineup, Soldier};
use Knack::*;

const A: UnitId = UnitId(1);
const E: UnitId = UnitId(10);
const fn at(x: u16, y: u16) -> GridPos {
    GridPos { x, y, z: 0 }
}
const START: GridPos = at(5, 2);

fn hall() -> TileGridBuilder {
    let mut g = TileGridBuilder::new(12, 5, 1);
    for x in 0..12 {
        for y in 0..5 {
            g.place(at(x, y), part(PartKind::Floor, Material::Concrete, None, 0));
        }
    }
    g
}

fn scene(
    skill: Option<Knack>,
    enemy: UnitKind,
    p: GridPos,
    people: Vec<Civilian>,
    autopsy: bool,
) -> Battle {
    let mut agent = Soldier::green(1);
    agent.knacks =
        Knacks::checked(Knack::ALL.map(|k| if Some(k) == skill { k.threshold() } else { 0 }))
            .unwrap();
    let mut lineup = Lineup::checked([Some(agent)]).unwrap();
    if autopsy {
        lineup = lineup.briefed(Briefing::of([Project::WindowAutopsy]));
    }
    Battle::with_civilians(
        vec![
            Unit::with_facing(A, Side::Squad, START, 10, 10, Facing::East),
            Unit::new(E, Side::Enemy, p, 20, 5).with_kind(enemy),
        ],
        people,
    )
    .with_lineup(lineup)
}
fn rounds(b: &mut Battle, g: &mut TileGrid) {
    let start = b.round_number();
    for _ in 0..8 {
        if b.round_number() != start {
            return;
        }
        b.apply(g, Command::EndTurn).unwrap();
    }
    panic!("The test encounter did not reach the next round");
}
fn count(b: &Battle, k: Knack) -> u8 {
    b.unit(A).unwrap().pending_knacks().count(k)
}

#[test]
fn water_reader_remembers_only_last_rounds_hidden_steps() {
    let mut g = hall().build();
    for x in 0..7 {
        g.hit(at(x, 2), Element::Water);
    }
    let mut b = scene(Some(WaterReader), UnitKind::Silt, at(1, 2), vec![], false);
    b.apply(&mut g, Command::EndTurn).unwrap();
    b.apply(
        &mut g,
        Command::Move {
            unit: E,
            to: at(2, 2),
        },
    )
    .unwrap();
    assert!(b.uncanny_marks(&g, A).is_empty());
    rounds(&mut b, &mut g);
    assert_eq!(b.uncanny_marks(&g, A), [(WaterReader, at(2, 2))]);
    rounds(&mut b, &mut g);
    assert!(b.uncanny_marks(&g, A).is_empty());
    let mut learner = scene(None, UnitKind::Silt, at(6, 2), vec![], false);
    rounds(&mut learner, &mut g);
    assert_eq!(count(&learner, WaterReader), 1);
}

#[test]
fn cold_reader_needs_the_autopsy_and_a_real_turn() {
    for autopsy in [true, false] {
        for skill in [None, Some(ColdReader)] {
            let mut g = hall().build();
            let site = at(7, 2);
            let person =
                Civilian::new(CivilianId(3), site, Affiliation::Public).with_nature(Nature::Window);
            let mut b = scene(skill, UnitKind::Silt, at(8, 2), vec![person], autopsy);
            assert!(b.uncanny_marks(&g, A).is_empty());
            b.notice_horrors(&g);
            assert_eq!(
                b.uncanny_marks(&g, A).contains(&(ColdReader, site)),
                skill.is_some() && autopsy
            );
            rounds(&mut b, &mut g);
            assert_eq!(b.occupant(site).unwrap().kind(), UnitKind::Window);
            if skill.is_none() {
                assert_eq!(count(&b, ColdReader), 1);
            }
        }
    }
}

#[test]
fn heat_sense_sees_through_the_creatures_own_vent_only() {
    let mut g = hall().build();
    let site = at(10, 2);
    let stoker = UnitKind::Stoker(HeatOrgan::Unknown);
    let mut b = scene(Some(HeatSense), stoker, site, vec![], false);
    rounds(&mut b, &mut g);
    assert!(!b.unit(A).unwrap().sees_unit(&g, b.unit(E).unwrap()));
    assert_eq!(b.uncanny_marks(&g, A), [(HeatSense, site)]);
    g.release_steam(at(7, 2), 0);
    assert!(b.uncanny_marks(&g, A).is_empty());
    let mut learner = scene(None, stoker, site, vec![], false);
    rounds(&mut learner, &mut hall().build());
    assert_eq!(count(&learner, HeatSense), 1);
}

#[test]
fn a_dodged_haymaker_grants_matador_one_free_step() {
    for skill in [None, Some(Matador)] {
        let mut g = hall().build();
        let mut b = scene(skill, UnitKind::Vatborn, at(6, 2), vec![], false);
        rounds(&mut b, &mut g);
        assert_eq!(b.unit(E).unwrap().haymaker_target(), Some(START));
        b.apply(
            &mut g,
            Command::Move {
                unit: A,
                to: at(4, 2),
            },
        )
        .unwrap();
        rounds(&mut b, &mut g);
        let step = Command::Talent {
            unit: A,
            knack: Matador,
            at: START,
            choice: 0,
        };
        if skill.is_none() {
            assert_eq!(count(&b, Matador), 1);
            assert_eq!(b.check(&g, step), Err(BattleError::Untrained));
        } else {
            let ap = b.ap_units(A);
            b.apply(&mut g, step).unwrap();
            assert_eq!(b.unit(A).unwrap().pos(), START);
            assert_eq!(b.ap_units(A), ap);
            assert!(b.uncanny.dodges.is_empty());
        }
    }
}

#[test]
fn undertow_credits_a_drain_and_follows_the_safe_route() {
    for skill in [None, Some(Undertow)] {
        let mut map = hall();
        let drain = at(6, 2);
        map.device(drain, Device::Drain);
        let mut g = map.build();
        for x in [7, 9] {
            g.hit(at(x, 2), Element::Water);
        }
        let mut b = scene(skill, UnitKind::Silt, at(7, 2), vec![], false);
        assert!(b.uncanny_marks(&g, A).is_empty());
        b.apply(&mut g, Command::Interact { unit: A, at: drain })
            .unwrap();
        if skill.is_none() {
            assert_eq!(count(&b, Undertow), 1);
        } else {
            assert_eq!(
                b.uncanny_marks(&g, A),
                [(Undertow, at(8, 2)), (Undertow, at(9, 2))]
            );
        }
    }
}

#[test]
fn bad_feeling_marks_the_agent_and_respects_walls() {
    let mut g = hall().build();
    let b = scene(Some(BadFeeling), UnitKind::Silt, at(2, 2), vec![], false);
    assert_eq!(b.uncanny_marks(&g, A), [(BadFeeling, START)]);
    let mut wall = hall();
    wall.place(at(3, 2), part(PartKind::Wall, Material::Concrete, None, 0));
    assert!(b.uncanny_marks(&wall.build(), A).is_empty());
    g.hit(at(6, 2), Element::Water);
    let mut learner = scene(None, UnitKind::Silt, at(6, 2), vec![], false);
    rounds(&mut learner, &mut g);
    rounds(&mut learner, &mut g);
    assert_eq!(count(&learner, BadFeeling), 1);
}

#[test]
fn deja_vu_remembers_the_first_witness_site_then_fades() {
    for skill in [None, Some(DejaVu)] {
        let mut g = hall().build();
        let site = at(7, 2);
        let witness = Civilian::new(CivilianId(7), site, Affiliation::Public);
        let mut b = scene(skill, UnitKind::Window, at(10, 2), vec![witness], false);
        b.notice_horrors(&g);
        if skill.is_none() {
            assert_eq!(count(&b, DejaVu), 1);
        } else {
            assert_eq!(b.uncanny_marks(&g, A), [(DejaVu, site)]);
            rounds(&mut b, &mut g);
            rounds(&mut b, &mut g);
            assert!(b.uncanny_marks(&g, A).is_empty());
        }
    }
}

#[test]
fn extra_uncanny_deeds_need_a_personal_encounter_and_current_rules() {
    for current in [false, true] {
        let encounter = |kind, x| {
            let mut b = scene(None, kind, at(x, 2), vec![], false);
            if !current {
                b.lineup = b.lineup.map(Lineup::pre_uncanny_deeds);
            }
            b
        };
        let mut g = hall().build();
        let mut window = encounter(UnitKind::Window, 8);
        rounds(&mut window, &mut g);
        rounds(&mut window, &mut g);
        assert_eq!(count(&window, ColdReader), u8::from(current));
        let mut hidden = encounter(UnitKind::Window, 1);
        rounds(&mut hidden, &mut g);
        assert_eq!(count(&hidden, ColdReader), 0);

        for kind in [UnitKind::Standard, UnitKind::Vatborn] {
            let mut b = encounter(kind, 6);
            b.apply(&mut g, Command::EndTurn).unwrap();
            b.apply_with_hit(&mut g, Command::Attack { unit: E, target: A }, false)
                .unwrap();
            assert_eq!(
                count(&b, Matador),
                u8::from(current && kind == UnitKind::Vatborn)
            );
            assert_eq!(count(&b, Sidestep), 1);
        }

        for (start, step, wet) in [(9, -1, false), (1, 1, false), (9, -1, true)] {
            let mut g = hall().build();
            let mut b = encounter(UnitKind::Silt, start);
            b.apply(&mut g, Command::EndTurn).unwrap();
            assert_eq!(count(&b, Undertow), 0);
            for n in 1..=2 {
                let to = at(start.checked_add_signed(n * step).unwrap(), 2);
                if wet {
                    g.hit(to, Element::Water);
                }
                b.apply(&mut g, Command::Move { unit: E, to }).unwrap();
                assert_eq!(count(&b, Undertow), u8::from(current && !wet && start == 9));
            }
        }
    }
}
