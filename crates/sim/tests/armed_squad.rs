//! ADR 0023 phase 3a: the squad in the prototype battle is armed with the carbine. The
//! water-main scout is a separate scenario and stays unarmed, so the Silt tests are unchanged.

use sim::battle::Side;
use sim::prototype_map::{prototype_battle, prototype_units};
use sim::ranged::CARBINE;

#[test]
fn every_squad_unit_in_the_prototype_battle_carries_the_carbine() {
    let units = prototype_units();
    let squad: Vec<_> = units.iter().filter(|u| u.side() == Side::Squad).collect();
    assert_eq!(squad.len(), 4, "the prototype squad is four units");
    for u in squad {
        assert_eq!(
            u.weapon(),
            Some(CARBINE),
            "squad unit {:?} is armed",
            u.id()
        );
    }
}

#[test]
fn enemies_stay_melee_only() {
    let battle = prototype_battle();
    for id in battle.unit_ids() {
        let u = battle.unit(id).expect("a unit listed by the battle exists");
        if u.side() == Side::Enemy {
            assert_eq!(u.weapon(), None, "enemy {:?} has no gun yet", id);
        }
    }
}

/// Pins the armed prototype battle. Arming the squad changed this state (the two hashes
/// differ), and nothing recorded it before, so a later change to play would pass unseen.
/// Re-pin only on a deliberate rule change, and say which rule in the commit.
#[test]
fn golden_armed_prototype_battle_hash() {
    let state = sim::replay::SimState::mission(
        sim::prototype_map::prototype_map(),
        2026,
        sim::prototype_map::prototype_battle(),
        0,
    )
    // Recorded before ADR 0055. Old recordings must keep reaching these hashes.
    .without_collapse();
    // The version 9 rules have their own fingerprint, even before the first injury.
    assert_eq!(
        sim::replay::state_hash(&state.clone().with_legacy_injuries()),
        0x26ef8cec998d5497
    );
    // Legacy recordings must still validate against their original encoding.
    assert_eq!(sim::replay::legacy_state_hash(&state), 0xe9d2cd7f0084e63c);
    insta::assert_snapshot!(
        "golden_armed_prototype_battle_hash",
        format!("{:016x}", sim::replay::state_hash(&state))
    );
}
