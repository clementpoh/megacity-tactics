//! Frozen dispatches from the original 25-day campaign audit. Re-run the exact
//! missions even if earlier victories change the next incident or roster.
#[path = "../examples/campaign_balance/orders.rs"]
mod orders;
use sim::{
    battle::Outcome,
    city::MissionPlan,
    grid::FactionId,
    objectives::Task::*,
    pressure::Conditions,
    results::{MissionContext, Stance::*},
    sites::Location,
    soldiers::{Lineup, Soldier, SoldierId},
};
#[test]
fn stalled_dispatches_finish_with_fog_and_real_enemy_turns() {
    let cases = [
        // The search for this upper terminal exceeded even 60 rounds
        // when the scout only considered a lift on the return trip.
        (
            189,
            "lot-2-43-Hospital-service",
            14263317527427902949,
            Infiltration,
            Some(FactionId(7)),
            FactionId(4),
            Requested,
            38,
            79,
            &[(1, 2, 10, 1), (2, 2, 10, 1), (3, 1, 10, 1), (4, 2, 10, 1)][..],
        ),
        // On the long return from the gallery, the courier passes the lift.
        // Neither dispatch finished in 30 rounds using only stairs.
        (
            13,
            "Assembly-service",
            15080027998780055037,
            Infiltration,
            Some(FactionId(8)),
            FactionId(5),
            Requested,
            10,
            100,
            &[(1, 0, 7, 0), (2, 1, 7, 0), (3, 1, 7, 0), (4, 1, 7, 0)][..],
        ),
        (
            5,
            "Nave-service",
            8262079123043837679,
            Infiltration,
            Some(FactionId(7)),
            FactionId(9),
            Uninvited,
            14,
            46,
            &[(4, 5, 10, 1), (15, 2, 6, 0), (17, 0, 4, 0), (21, 0, 0, 0)][..],
        ),
        (
            4,
            "Plaza",
            16938966339529334328,
            Rescue,
            Some(FactionId(4)),
            FactionId(3),
            Requested,
            9,
            19,
            &[(2, 4, 10, 0), (3, 0, 10, 1), (4, 2, 10, 0)][..],
        ),
        (
            5,
            "Aqueduct-service",
            5233465955765427657,
            Evacuation,
            None,
            FactionId(2),
            Requested,
            23,
            70,
            &[(8, 5, 10, 0)][..],
        ),
        (
            7,
            "Plaza-service",
            6192541766920947367,
            Rescue,
            Some(FactionId(4)),
            FactionId(3),
            Requested,
            25,
            100,
            &[(1, 18, 10, 0), (2, 6, 10, 0), (3, 11, 10, 1), (4, 5, 10, 1)][..],
        ),
        (
            16,
            "Plaza",
            6111937191122716561,
            Rescue,
            Some(FactionId(4)),
            FactionId(3),
            Requested,
            9,
            100,
            &[(1, 16, 10, 1), (3, 7, 10, 0), (4, 6, 10, 0)][..],
        ),
        (
            23,
            "Plaza",
            15895354995351231660,
            Rescue,
            Some(FactionId(7)),
            FactionId(3),
            Requested,
            21,
            100,
            &[(2, 22, 10, 0), (3, 4, 10, 1), (4, 9, 10, 1)][..],
        ),
        (
            28,
            "Treatment",
            15771654075516301009,
            Rescue,
            Some(FactionId(4)),
            FactionId(2),
            Requested,
            4,
            100,
            &[(1, 8, 10, 1), (2, 4, 10, 0), (3, 5, 10, 1), (4, 6, 10, 1)][..],
        ),
        (
            36,
            "lot-4-40-Factory",
            1554126641483966816,
            Rescue,
            Some(FactionId(7)),
            FactionId(10),
            Requested,
            10,
            100,
            &[(1, 4, 10, 1), (2, 1, 10, 1), (3, 2, 10, 1), (4, 1, 10, 1)][..],
        ),
        (
            66,
            "lot-5-51-Hospital-service",
            16263412233045175588,
            Infiltration,
            Some(FactionId(7)),
            FactionId(4),
            Requested,
            30,
            70,
            &[(2, 3, 10, 1), (3, 3, 10, 1), (4, 3, 10, 1), (10, 4, 10, 1)][..],
        ),
        (
            80,
            "Plaza-service",
            12002651641389055200,
            Rescue,
            Some(FactionId(4)),
            FactionId(3),
            Requested,
            6,
            100,
            &[(1, 10, 10, 0), (2, 4, 10, 0), (3, 3, 10, 1), (4, 3, 10, 1)][..],
        ),
        (
            88,
            "Plaza-service",
            14318687053114171920,
            Rescue,
            Some(FactionId(7)),
            FactionId(3),
            Requested,
            55,
            100,
            &[(1, 21, 10, 0), (2, 7, 10, 0), (3, 12, 10, 0), (4, 5, 10, 1)][..],
        ),
        (
            96,
            "lot-5-64-Hospital-service",
            11164201603616173251,
            Infiltration,
            Some(FactionId(7)),
            FactionId(4),
            Requested,
            27,
            70,
            &[(1, 1, 10, 1), (2, 2, 10, 0), (3, 3, 10, 1), (4, 2, 10, 0)][..],
        ),
    ];
    for (city_seed, site, seed, task, team, district_owner, stance, heat, secrecy, slots) in cases {
        let location = Location::from_key(site).unwrap();
        let lineup = Lineup::checked(std::array::from_fn(|i| {
            slots.get(i).map(|&(id, aim, toughness, credit)| Soldier {
                id: SoldierId(id),
                aim,
                toughness,
                credit,
                proficiency: Default::default(),
            })
        }))
        .unwrap();
        let plan = MissionPlan {
            city_seed,
            seed,
            location,
            task,
            team,
            heat,
            district: location.building().district(),
            lineup: Some(lineup),
            conditions: Some(Conditions { secrecy, spread: 0 }),
            context: MissionContext {
                district_owner,
                stance,
            },
        };
        let loud = matches!(city_seed, 7 | 16 | 23 | 28 | 36 | 80 | 88);
        let result = orders::run(plan, loud, site)
            .unwrap()
            .and_then(|r| r.outcome);
        assert_eq!(result, Some(Outcome::SquadWon), "{city_seed} {site}");
    }
}
