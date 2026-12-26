//! Where Borers turn up in a campaign (ADR 0059).
use sim::{
    battle::{BORER_HP, UnitKind},
    city::{BORER_DAY, BORER_ODDS, Campaign},
};

#[test]
fn borers_join_ordinary_patrols_from_day_eight() {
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
                let borers: Vec<_> = start
                    .battle()
                    .unwrap()
                    .units()
                    .filter(|u| u.kind() == UnitKind::Borer)
                    .collect();
                assert_eq!(borers.len(), usize::from(plan.borer));
                assert!(borers.iter().all(|u| u.hp() == BORER_HP));
                if city.day() < BORER_DAY || plan.issue.is_none() || plan.stoker.is_some() {
                    assert!(!plan.borer, "seed {seed} day {}", city.day());
                } else {
                    cases += 1;
                    met += u64::from(plan.borer);
                }
                // The rest of the patrol is the one the case would have had.
                if plan.borer {
                    let without = trial.start_operation(
                        trial.clone().play_without(sim::city::Rule::Borer).unwrap(),
                    );
                    let count = |s: &sim::replay::SimState| s.battle().unwrap().units().count();
                    assert_eq!(count(&start), count(&without));
                }
            }
            city.wait().unwrap();
        }
    }
    // One in `BORER_ODDS`, within a third either way.
    let share = met * BORER_ODDS;
    assert!(
        share * 3 > cases * 2 && share * 3 < cases * 4,
        "{met} in {cases}"
    );
}
