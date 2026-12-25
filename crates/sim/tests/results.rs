//! Results scenarios (AGENTS.md, "Current milestone", item 5): the per-faction
//! collateral tally, witness counts and the one standing change.

use proptest::prelude::*;
use sim::battle::{Battle, Command as BattleCommand, Outcome, Side, Unit};
use sim::civilians::{Affiliation, Civilian, CivilianId};
use sim::grid::{FactionId, GridPos, MapPart, Material, PartKind, TileGrid, TileGridBuilder};
use sim::replay::{Command, SimState, replay, state_hash};
use sim::results::{
    DEFEAT_STANDING, MissionContext, REQUESTED_TOLERANCE, Stance, UNINVITED_TOLERANCE,
    VICTORY_STANDING, mission_report, standing_change,
};
use sim::turn::UnitId;

const DISTRICT: FactionId = FactionId(1);
const WATER: FactionId = FactionId(2);

fn at(x: u16, y: u16) -> GridPos {
    GridPos { x, y, z: 0 }
}

fn part(kind: PartKind, owner: Option<FactionId>, value: u32) -> MapPart {
    MapPart {
        kind,
        material: Material::Concrete,
        owner,
        value,
        hp: 5,
        embedded: None,
    }
}

/// A 7 x 3 street: floor everywhere, two district-owned props and one water-owned wall
/// on the back row, out of everyone's way.
fn street() -> TileGrid {
    let mut g = TileGridBuilder::new(7, 3, 1);
    for y in 0..3 {
        for x in 0..7 {
            g.place(at(x, y), part(PartKind::Floor, None, 0));
        }
    }
    g.place(at(0, 2), part(PartKind::Prop, Some(DISTRICT), 120));
    g.place(at(1, 2), part(PartKind::Prop, Some(DISTRICT), 80));
    g.place(at(6, 2), part(PartKind::Wall, Some(WATER), 300));
    g.build()
}

fn mission(stance: Stance) -> MissionContext {
    MissionContext {
        district_owner: DISTRICT,
        stance,
    }
}

/// The squad kills a weak enemy in plain view of one citizen and one water monopoly
/// worker, and three map parts are destroyed along the way.
fn fought_mission() -> SimState {
    let state = SimState::mission(
        street(),
        7,
        Battle::with_civilians(
            vec![
                Unit::new(UnitId(1), Side::Squad, at(2, 1), 10, 9),
                Unit::with_facing(
                    UnitId(2),
                    Side::Enemy,
                    at(3, 1),
                    sim::battle::ATTACK_DAMAGE,
                    5,
                    sim::fog::Facing::East,
                )
                .with_kind(sim::battle::UnitKind::Window),
            ],
            vec![
                Civilian::new(CivilianId(10), at(5, 0), Affiliation::Public),
                Civilian::new(CivilianId(11), at(5, 1), Affiliation::Faction(WATER)),
            ],
        ),
        0,
    )
    // Recorded before oil, foam and gas leaks. Old recordings must keep reaching this hash.
    .without_spills();
    let log = [
        Command::Damage {
            at: at(0, 2),
            amount: 9,
        },
        Command::Damage {
            at: at(1, 2),
            amount: 9,
        },
        Command::Damage {
            at: at(6, 2),
            amount: 9,
        },
        Command::Battle(BattleCommand::Attack {
            unit: UnitId(1),
            target: UnitId(2),
        }),
    ];
    replay(state, &log)
}

#[test]
fn the_report_tallies_collateral_per_faction() {
    let report = mission_report(&fought_mission(), mission(Stance::Uninvited));
    assert_eq!(report.collateral.get(&DISTRICT), Some(&200));
    assert_eq!(report.collateral.get(&WATER), Some(&300));
    assert_eq!(report.collateral.len(), 2);
}

#[test]
fn the_report_splits_witnesses_by_who_they_report_to() {
    let report = mission_report(&fought_mission(), mission(Stance::Uninvited));
    assert_eq!(report.outcome, Some(Outcome::SquadWon));
    // The enemy died on the attack, but both civilians saw it before the attack landed.
    assert_eq!(report.public_witnesses, 1);
    assert_eq!(report.faction_witnesses.get(&WATER), Some(&1));
    assert_eq!(report.evacuated, 0);
}

#[test]
fn the_standing_change_is_for_the_district_owner_and_shows_its_parts() {
    let report = mission_report(&fought_mission(), mission(Stance::Uninvited));
    let s = report.standing;
    assert_eq!(s.faction, DISTRICT);
    assert_eq!(s.from_outcome, VICTORY_STANDING);
    // 200 district damage / 20 per point = 10 points lost. Water damage is not counted
    // against the district's owner.
    assert_eq!(s.from_collateral, -10);
    assert_eq!(s.total(), VICTORY_STANDING - 10);
}

#[test]
fn a_faction_that_asked_for_the_mission_tolerates_more_damage() {
    let requested = standing_change(mission(Stance::Requested), Some(Outcome::SquadWon), 200);
    let uninvited = standing_change(mission(Stance::Uninvited), Some(Outcome::SquadWon), 200);
    assert_eq!(
        requested.from_collateral,
        -(200 / REQUESTED_TOLERANCE as i32)
    );
    assert_eq!(
        uninvited.from_collateral,
        -(200 / UNINVITED_TOLERANCE as i32)
    );
    assert!(requested.total() > uninvited.total());
}

#[test]
fn losing_costs_standing_and_an_unfinished_battle_gives_no_outcome_bonus() {
    assert_eq!(
        standing_change(mission(Stance::Requested), Some(Outcome::EnemyWon), 0).total(),
        DEFEAT_STANDING
    );
    assert_eq!(
        standing_change(mission(Stance::Requested), None, 0).total(),
        0
    );
}

#[test]
fn a_replayed_mission_gives_the_same_report_and_hash() {
    let a = fought_mission();
    let b = fought_mission();
    assert_eq!(state_hash(&a), state_hash(&b));
    assert_eq!(
        mission_report(&a, mission(Stance::Requested)),
        mission_report(&b, mission(Stance::Requested))
    );
}

/// Golden report for the fixed mission. Values are pinned, not independently verified:
/// review any change.
#[test]
fn golden_report_of_a_fixed_mission() {
    let end = fought_mission();
    insta::assert_debug_snapshot!(
        "golden_fixed_mission_report",
        mission_report(&end, mission(Stance::Uninvited))
    );
    // Legacy recordings must still validate against their original encoding.
    assert_eq!(sim::replay::legacy_state_hash(&end), 0xb96ea88d648bea57);
    insta::assert_snapshot!(
        "golden_fixed_mission_with_civilians_hash",
        format!("{:016x}", state_hash(&end))
    );
}

proptest! {
    /// More damage never improves standing, whatever the stance or outcome.
    #[test]
    fn more_collateral_never_raises_standing(
        a in 0u32..1_000_000,
        extra in 0u32..1_000_000,
        requested in any::<bool>(),
        outcome in prop_oneof![
            Just(None),
            Just(Some(Outcome::SquadWon)),
            Just(Some(Outcome::EnemyWon)),
        ],
    ) {
        let stance = if requested { Stance::Requested } else { Stance::Uninvited };
        let less = standing_change(mission(stance), outcome, a);
        let more = standing_change(mission(stance), outcome, a + extra);
        prop_assert!(more.total() <= less.total());
        prop_assert!(more.from_collateral <= 0);
    }

    /// Requested missions never cost more standing than uninvited ones for the same
    /// damage.
    #[test]
    fn requested_never_costs_more_than_uninvited(damage in any::<u32>()) {
        let r = standing_change(mission(Stance::Requested), None, damage);
        let u = standing_change(mission(Stance::Uninvited), None, damage);
        prop_assert!(r.total() >= u.total());
    }
}

#[test]
fn the_state_hash_covers_civilians() {
    let units = || {
        vec![
            Unit::new(UnitId(1), Side::Squad, at(0, 0), 10, 9),
            Unit::new(UnitId(2), Side::Enemy, at(6, 0), 10, 5),
        ]
    };
    let without = SimState::mission(street(), 7, Battle::new(units()), 0);
    let with = SimState::mission(
        street(),
        7,
        Battle::with_civilians(
            units(),
            vec![Civilian::new(CivilianId(10), at(3, 1), Affiliation::Public)],
        ),
        0,
    );
    assert_ne!(state_hash(&without), state_hash(&with));
    // The difference persists after the same order to both battles.
    let before = state_hash(&with);
    let looked = replay(
        with,
        &[Command::Battle(BattleCommand::Delay { unit: UnitId(1) })],
    );
    let not_looked = SimState::mission(street(), 7, Battle::new(units()), 0);
    let not_looked = replay(
        not_looked,
        &[Command::Battle(BattleCommand::Delay { unit: UnitId(1) })],
    );
    assert_ne!(before, state_hash(&looked));
    assert_ne!(state_hash(&looked), state_hash(&not_looked));
}
