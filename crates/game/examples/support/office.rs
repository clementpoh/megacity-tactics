//! Campaign fixture shared by the ledger and cutaway captures.
use sim::{
    battle::Outcome,
    city::{Campaign, CityEvent},
    headquarters::Room,
    heat::DistrictId,
    results::mission_report,
    soldiers::{Lineup, Service},
    turn::UnitId,
};

/// A Bureau with a gunman in the cells and three people on the payroll: the evening of the
/// letter, the morning they come, or the day after a costly defence.
pub fn raided(stage: usize, wrecked: Vec<Room>) -> (Campaign, Vec<CityEvent>) {
    use sim::{battle::Captive, battle::UnitKind, office::Aftermath, staff::Profession};
    let (mut c, _) = Campaign::prototype();
    let mut news = Vec::new();
    while c.raid_today().is_none() && c.day() < 60 {
        if c.raid_expected().is_some() && stage == 0 {
            return (c, news);
        }
        for room in Room::ALL {
            let _ = c.restore(room);
        }
        for profession in Profession::ALL {
            if c.employed(profession) == 0 {
                let _ = c.employ(profession);
            }
        }
        let case = c.districts().iter().find(|d| c.incident(d.id).is_some());
        let Some(district) = case.map(|d| d.id) else {
            news = c.wait().expect("no mission");
            continue;
        };
        let plan = c.launch(district).expect("an open case");
        let mut report = mission_report(&c.start_operation(plan), plan.context);
        report.outcome = Some(Outcome::SquadWon);
        report.field = None;
        report.soldiers = (plan.lineup.into_iter().flat_map(Lineup::members))
            .map(|agent| Service::returned(agent, 0, false))
            .collect();
        // Everyone is hired before anyone is locked up.
        if c.staff().len() == Profession::ALL.len()
            && c.captives().is_empty()
            && c.containment().1 > 0
        {
            report.captives.push(Captive {
                unit: UnitId(10),
                kind: UnitKind::Standard,
                large: false,
            });
        }
        news = c.debrief(&report).expect("a finished case");
    }
    if stage == 2 {
        let plan = c.launch(DistrictId(0)).expect("raiders at the door");
        let mut report = mission_report(&c.start_operation(plan), plan.context);
        report.outcome = Some(Outcome::SquadWon);
        report.field = None;
        report.soldiers = (plan.lineup.into_iter().flat_map(Lineup::members))
            .map(|agent| Service::returned(agent, 0, false))
            .collect();
        report.raid = Some(Aftermath {
            custody: None,
            dead: vec![0],
            hurt: vec![1],
            wrecked,
        });
        news = c.debrief(&report).expect("a finished raid");
    }
    (c, news)
}
