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
        // Seed 12, day 22 at 26511ac. A visitor blocks the courier's way
        // out of the gallery. Today's campaign sends a different dispatch.
        (
            12,
            "Control-service",
            11776472358064577715,
            Infiltration,
            Some(FactionId(8)),
            FactionId(3),
            Requested,
            17,
            100,
            &[(2, 1, 10, 1), (3, 1, 10, 1), (4, 3, 10, 0), (6, 0, 10, 0)][..],
        ),
        // The scout chased the fleeing worker back and forth between floors.
        (
            183,
            "Treatment",
            10555726575973590371,
            Rescue,
            Some(FactionId(7)),
            FactionId(2),
            Uninvited,
            0,
            100,
            &[(1, 0, 3, 0), (2, 0, 3, 1), (3, 3, 3, 1), (4, 0, 3, 0)][..],
        ),
        // One scout repeatedly stepped off the landing and straight back.
        (
            109,
            "lot-9-69-Residence",
            13034172231949589396,
            Evacuation,
            None,
            FactionId(3),
            Requested,
            11,
            94,
            &[(2, 1, 6, 0), (3, 0, 6, 1)][..],
        ),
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
        let lineup = Lineup::checked::<4>(std::array::from_fn(|i| {
            slots.get(i).map(|&(id, aim, toughness, credit)| Soldier {
                id: SoldierId(id),
                reflex: 0,
                aim,
                toughness,
                credit,
                reflex_credit: 0,
                grafted: false,
                endurance: Default::default(),
                knacks: Default::default(),
                proficiency: Default::default(),
            })
        }))
        .unwrap();
        let plan = MissionPlan {
            response: sim::city::ResponseRules::CURRENT,
            early_ward: None,
            third_shift: None,
            two_taps: None,
            contact: None,
            graft: None,
            aid: Default::default(),
            raid: None,
            stoker: None,
            large_stoker: false,
            opening: None,
            changed: sim::city::Changed::Silva,
            issue: None,
            crew: None,
            salvage: false,
            spread: false,
            goods: false,
            breach: false,
            borer: false,
            husk: false,
            murmuration: false,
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
        let loud = matches!(city_seed, 7 | 16 | 23 | 28 | 36 | 80 | 88 | 183);
        let run = |start| {
            orders::run(
                plan,
                start,
                orders::Strategy {
                    loud,
                    ..Default::default()
                },
                site,
            )
            .unwrap()
            .and_then(|(r, _)| r.outcome)
        };
        // These routes were frozen against unarmed patrols that came straight on.
        let unarmed = run(plan.start().without_cover_seeking().without_lighter_blows());
        assert_eq!(unarmed, Some(Outcome::SquadWon), "{city_seed} {site}");
        // A gun can change who wins. It must not bring back the stall.
        assert!(run(plan.start()).is_some(), "{city_seed} {site}");
    }
}
