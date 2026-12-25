//! Replay tests (AGENTS.md, "Testing"): a mission is a seed plus a command log, and
//! replaying it must reproduce the same final state.

use proptest::prelude::*;
use sim::grid::{
    Embedded, EmbeddedSystem, FactionId, GridPos, MapPart, Material, PartKind, TileGridBuilder,
};
use sim::replay::{Command, Rng, SimState, replay, state_hash};

const W: u16 = 8;
const D: u16 = 8;
const L: u8 = 2;

/// The same prototype-sized starting map every time, with a few parts placed.
fn start(seed: u64) -> SimState {
    let mut b = TileGridBuilder::new(W, D, L);
    for (i, (x, y)) in [(1u16, 1u16), (3, 2), (5, 5), (6, 1)]
        .into_iter()
        .enumerate()
    {
        b.place(
            GridPos { x, y, z: 0 },
            MapPart {
                kind: PartKind::Wall,
                material: Material::Concrete,
                owner: Some(FactionId(i as u8)),
                value: 100 + i as u32,
                hp: 20,
                // The water main belongs to a faction with no wall on this map, so the
                // golden tally shows the two owners of one destroyed part separately.
                embedded: (i == 0).then_some(Embedded {
                    system: EmbeddedSystem::WaterMain,
                    owner: Some(FactionId(9)),
                    value: 50,
                }),
            },
        );
    }
    let grid = b.build();
    SimState::new(grid, seed)
}

fn command_strategy() -> impl Strategy<Value = Command> {
    (0..W, 0..D, 0..L, 0u16..40).prop_map(|(x, y, z, amount)| Command::Damage {
        at: GridPos { x, y, z },
        amount,
    })
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(256))]

    /// Same seed and same command log give the same final hash, every time.
    #[test]
    fn same_seed_and_log_reproduce_the_same_state(
        seed in any::<u64>(),
        log in prop::collection::vec(command_strategy(), 0..120),
    ) {
        let a = replay(start(seed), &log);
        let b = replay(start(seed), &log);
        prop_assert_eq!(state_hash(&a), state_hash(&b));
    }

    /// Replaying a prefix and then the rest gives the same state as one full replay,
    /// so a log can be resumed from a saved state.
    #[test]
    fn replay_can_resume_from_a_midpoint(
        seed in any::<u64>(),
        log in prop::collection::vec(command_strategy(), 0..120),
        split in 0usize..120,
    ) {
        let split = split.min(log.len());
        let (head, tail) = log.split_at(split);
        let whole = replay(start(seed), &log);
        let resumed = replay(replay(start(seed), head), tail);
        prop_assert_eq!(state_hash(&whole), state_hash(&resumed));
    }

    /// Every command advances the tick by exactly one, whatever it does.
    #[test]
    fn each_command_advances_the_tick_by_one(
        seed in any::<u64>(),
        log in prop::collection::vec(command_strategy(), 0..120),
    ) {
        let end = replay(start(seed), &log);
        prop_assert_eq!(end.tick(), log.len() as u64);
    }

    /// The hash changes when the seed changes. Without the RNG position in the hash
    /// this would not hold for states that never draw from it.
    #[test]
    fn different_seeds_give_different_hashes(a in any::<u64>(), b in any::<u64>()) {
        prop_assume!(a != b);
        prop_assert_ne!(state_hash(&start(a)), state_hash(&start(b)));
    }

    /// Changing one cell's hit points changes the hash.
    #[test]
    fn hash_sees_a_single_cell_change(seed in any::<u64>(), x in 0..W, y in 0..D) {
        let base = start(seed);
        let p = GridPos { x, y, z: 0 };
        // Build the changed map through the builder: one extra cell, the rest identical.
        let mut b = TileGridBuilder::new(W, D, L);
        for (q, part) in base.grid().iter().filter_map(|(q, part)| part.map(|x| (q, x.clone()))) {
            b.place(q, part);
        }
        b.place(p, MapPart {
            kind: PartKind::Prop,
            material: Material::Wood,
            owner: None,
            value: 1,
            hp: 1,
            embedded: None,
        });
        let changed = SimState::new(b.build(), seed);
        prop_assume!(base.grid().get(p) != changed.grid().get(p));
        prop_assert_ne!(state_hash(&base), state_hash(&changed));
    }

    /// The RNG generator is deterministic: same seed, same sequence.
    #[test]
    fn rng_is_deterministic(seed in any::<u64>()) {
        let mut a = Rng::new(seed);
        let mut b = Rng::new(seed);
        for _ in 0..32 {
            prop_assert_eq!(a.next_u64(), b.next_u64());
        }
    }
}

/// Golden test: one fixed seed and one fixed log. The final state is snapshotted, so
/// any change to the simulation's behaviour or to the hash encoding shows up as a diff
/// that must be reviewed. Update with `cargo insta review` only when the change is
/// intended.
#[test]
fn golden_replay_of_a_fixed_mission() {
    let log = [
        Command::Damage {
            at: GridPos { x: 1, y: 1, z: 0 },
            amount: 25,
        },
        Command::Damage {
            at: GridPos { x: 3, y: 2, z: 0 },
            amount: 5,
        },
        Command::Damage {
            at: GridPos { x: 3, y: 2, z: 0 },
            amount: 30,
        },
        Command::Damage {
            at: GridPos { x: 9, y: 9, z: 0 },
            amount: 1,
        },
        Command::Damage {
            at: GridPos { x: 6, y: 1, z: 0 },
            amount: 99,
        },
    ];
    // Recorded before ADR 0055. Old recordings must keep reaching this hash.
    let end = replay(start(42).without_collapse(), &log);
    insta::assert_debug_snapshot!("golden_fixed_mission_collateral", end.collateral());
    insta::assert_snapshot!(
        "golden_fixed_mission_hash",
        format!("{:016x}", state_hash(&end))
    );
}
