//! Where Murmurations turn up in a campaign (ADR 0061).
use sim::{
    battle::{FLOCK_BIRDS, UnitKind},
    city::{Campaign, MURMURATION_DAY, MURMURATION_ODDS},
};

#[test]
fn flocks_join_ordinary_patrols_from_day_five() {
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
                let flocks: Vec<_> = start
                    .battle()
                    .unwrap()
                    .units()
                    .filter(|u| u.kind() == UnitKind::Murmuration)
                    .collect();
                assert_eq!(flocks.len(), usize::from(plan.murmuration));
                assert!(flocks.iter().all(|u| u.hp() == FLOCK_BIRDS));
                if city.day() < MURMURATION_DAY
                    || plan.issue.is_none()
                    || plan.stoker.is_some()
                    || plan.borer
                    || plan.husk
                {
                    assert!(!plan.murmuration, "seed {seed} day {}", city.day());
                } else {
                    cases += 1;
                    met += u64::from(plan.murmuration);
                }
                // The rest of the patrol is the one the case would have had.
                if plan.murmuration {
                    let without = trial.start_operation(
                        trial
                            .clone()
                            .play_without(sim::city::Rule::Murmuration)
                            .unwrap(),
                    );
                    let count = |s: &sim::replay::SimState| s.battle().unwrap().units().count();
                    assert_eq!(count(&start), count(&without));
                }
            }
            city.wait().unwrap();
        }
    }
    // One in `MURMURATION_ODDS`, within a third either way.
    let share = met * MURMURATION_ODDS;
    assert!(
        share * 3 > cases * 2 && share * 3 < cases * 4,
        "{met} in {cases}"
    );
}
