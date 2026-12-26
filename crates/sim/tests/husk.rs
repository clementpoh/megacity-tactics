//! Where Husks turn up in a campaign (ADR 0060).
use sim::{
    battle::{HUSK_HP, HuskState, UnitKind},
    city::{Campaign, HUSK_DAY, HUSK_ODDS},
};

#[test]
fn husks_join_ordinary_patrols_from_day_twelve() {
    let (mut met, mut cases) = (0, 0);
    for seed in 1..=8 {
        let (mut city, _) = Campaign::new(sim::city::prototype_districts(), seed);
        for _ in 0..24 {
            let districts: Vec<_> = city.districts().iter().map(|d| d.id).collect();
            for district in districts {
                let mut trial = city.clone();
                let Ok(plan) = trial.launch(district) else {
                    continue;
                };
                let start = trial.start_operation(plan);
                let husks: Vec<_> = start
                    .battle()
                    .unwrap()
                    .units()
                    .filter(|u| u.kind() == UnitKind::Husk(HuskState::Living))
                    .collect();
                assert_eq!(husks.len(), usize::from(plan.husk));
                assert!(husks.iter().all(|u| u.hp() == HUSK_HP));
                if city.day() < HUSK_DAY
                    || plan.issue.is_none()
                    || plan.stoker.is_some()
                    || plan.borer
                {
                    assert!(!plan.husk, "seed {seed} day {}", city.day());
                } else {
                    cases += 1;
                    met += u64::from(plan.husk);
                }
                // The rest of the patrol is the one the case would have had.
                if plan.husk {
                    let without = trial.start_operation(
                        trial.clone().play_without(sim::city::Rule::Husk).unwrap(),
                    );
                    let count = |s: &sim::replay::SimState| s.battle().unwrap().units().count();
                    assert_eq!(count(&start), count(&without));
                }
            }
            city.wait().unwrap();
        }
    }
    // One in `HUSK_ODDS`, within a third either way.
    let share = met * HUSK_ODDS;
    assert!(
        share * 3 > cases * 2 && share * 3 < cases * 4,
        "{met} in {cases}"
    );
}
