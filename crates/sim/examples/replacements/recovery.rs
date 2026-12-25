//! Stress a fixed budget with a guaranteed loss, then settle real deployments.
use super::{accepted, incident, orders};
use sim::{
    battle::{Command, Outcome, Side},
    city::{Campaign, CityEvent, prototype_districts},
    headquarters::Room,
    projects::Project,
    replay::{self, apply},
    results::{Disclosure, mission_report},
    soldiers::{RECRUIT_COST, STARTING_AGENTS},
    staff::Profession,
};

pub const HEADER: &str = "seed,policy,office,day,elapsed,start,paid,aid,ready,task,win,withdrawn,wages,ignored,standing,funds,dead,missing,next_ready,net_payment,cuts";
const DAYS: u64 = 14;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Setup {
    Staffed,
    NoHire,
    DeferWorkshop,
    Reserve,
    Missing,
}

// Permanent losses use the same controlled fixture as the roster tests.
// The alternative is a live withdrawal with the original four missing.
fn loss(city: &mut Campaign, setup: Setup) -> Result<(), String> {
    let district = incident(city, None).ok_or("no case for loss")?;
    let plan = accepted(city.launch(district))?;
    let missing = setup == Setup::Missing;
    let initial = if missing {
        city.start_operation(plan)
    } else {
        plan.start()
    };
    let mut state = initial.clone();
    let mut log = Vec::new();
    for _ in 0..180 {
        let battle = state.battle().ok_or("no battle")?;
        if battle.outcome().is_some() {
            break;
        }
        let id = battle.active().ok_or("no active unit")?;
        let squad = battle.unit(id).is_some_and(|u| u.side() == Side::Squad);
        let orders = match (squad, missing) {
            (true, true) => [Some(Command::Abandon { unit: id }), None],
            (true, false) => [Some(Command::Ignite { unit: id }), Some(Command::EndTurn)],
            (false, _) => [Some(Command::EndTurn), None],
        };
        for order in orders.into_iter().flatten() {
            let command = replay::Command::Battle(order);
            apply(&mut state, &command).map_err(|e| format!("loss fixture refused {e:?}"))?;
            log.push(command);
        }
    }
    let report = mission_report(&state, plan.context);
    let rebuilt = replay::replay(initial, &log);
    if replay::state_hash(&rebuilt) != replay::state_hash(&state)
        || mission_report(&rebuilt, plan.context) != report
    {
        return Err("loss replay diverged".into());
    }
    accepted(city.debrief_with(&report, Disclosure::Publish))?;
    let lost = if missing {
        city.roster().missing().len()
    } else {
        city.memorial().count()
    };
    if report.outcome != Some(Outcome::EnemyWon)
        || lost != STARTING_AGENTS
        || !city.roster().members().is_empty()
    {
        return Err(format!(
            "incomplete loss at {}: {:?}",
            plan.location.key(),
            report.field
        ));
    }
    Ok(())
}

fn checkpoint(seed: u64, setup: Setup) -> Result<Campaign, String> {
    let (mut city, _) = Campaign::new(prototype_districts(), seed);
    if setup != Setup::Reserve {
        accepted(city.restore(Room::Quarters))?;
    }
    accepted(city.research(Project::Training))?;
    accepted(city.wait())?;
    if !matches!(setup, Setup::DeferWorkshop | Setup::Reserve) {
        accepted(city.restore(Room::Workshop))?;
    }
    if !matches!(setup, Setup::NoHire | Setup::Reserve) {
        accepted(city.employ(Profession::Engineer))?;
    }
    accepted(city.wait())?;
    if !city.researched(Project::Training) {
        return Err("training not ready".into());
    }
    loss(&mut city, setup)?;
    Ok(city)
}

fn recover(city: Campaign, seed: u64, office: &str) -> Result<(), String> {
    follow(city.clone(), seed, office, false)?;
    follow(city, seed, office, true)
}

fn follow(mut city: Campaign, seed: u64, office: &str, loud: bool) -> Result<(), String> {
    let policy = if loud { "loud" } else { "quiet" };
    let first = city.day();
    for elapsed in 0..DAYS {
        let day = city.day();
        if day != first + elapsed {
            return Err("unexpected clock".into());
        }
        if city.raid_today().is_some() {
            accepted(city.stand_aside())?;
        }
        let start = city.funding();
        let (mut paid, mut aid) = (0, 0);
        while city.roster().members().len() < STARTING_AGENTS
            && (city.funding() >= RECRUIT_COST || city.aid_available())
        {
            if city.aid_available() {
                aid += 1;
            } else {
                paid += 1;
            }
            accepted(city.recruit())?;
        }
        let ready = city.roster().ready(day).count();
        let (mut task, mut win, mut withdrawn) = (String::from("wait"), false, false);
        let events = if ready > 0
            && let Some(district) = incident(&city, None)
        {
            let plan = accepted(city.launch(district))?;
            task = format!("{:?}", plan.task);
            let (report, late) = orders::run(
                plan,
                city.start_operation(plan),
                orders::Strategy {
                    loud,
                    continuous: true,
                    ..Default::default()
                },
                "replacement campaign",
            )?
            .ok_or("no report after withdrawal")?;
            withdrawn = late;
            win = report.outcome == Some(Outcome::SquadWon);
            let filing = if report.cover_up_cost == 0 {
                Disclosure::Suppress
            } else {
                Disclosure::Publish
            };
            accepted(city.debrief_with(&report, filing))?
        } else {
            accepted(city.wait())?
        };
        let (mut wages, mut ignored, mut standing) = (0, 0, 0);
        let (mut net_payment, mut cuts, mut grants) = (0, 0, 0);
        for event in events {
            match event {
                CityEvent::GrantPaid { amount } => grants += amount,
                CityEvent::GoodsSold(funds) => net_payment += funds,
                CityEvent::MissionDebriefed {
                    payment,
                    cover_up_paid,
                    compensation,
                    ..
                } => net_payment += payment - cover_up_paid - compensation,
                CityEvent::Expose { funding_cut, .. } => cuts += funding_cut,
                CityEvent::Payday { wages: bill, .. } => {
                    wages += bill;
                }
                CityEvent::IncidentIgnored { standing: cost, .. } => {
                    ignored += 1;
                    standing += cost;
                }
                _ => {}
            }
        }
        let balance = start - paid * RECRUIT_COST + grants + net_payment - cuts - wages;
        if balance != city.funding() {
            return Err(format!(
                "unreconciled funds on day {day}: {balance} vs {}",
                city.funding()
            ));
        }
        println!(
            "{seed},{policy},{office},{day},{elapsed},{start},{paid},{aid},{ready},{task},{},{},{wages},{ignored},{standing},{},{},{},{},{net_payment},{cuts}",
            u8::from(win),
            u8::from(withdrawn),
            city.funding(),
            city.roster().losses(),
            city.roster().missing().len(),
            city.roster().ready(city.day()).count()
        );
    }
    Ok(())
}

pub fn trial(seed: u64) -> Result<(), String> {
    let staffed = checkpoint(seed, Setup::Staffed)?;
    let mut dismissed = staffed.clone();
    let id = dismissed.staff().first().ok_or("no engineer")?.id;
    accepted(dismissed.let_go(id))?;
    recover(staffed, seed, "keep")?;
    recover(dismissed, seed, "dismiss")?;
    for (setup, name) in [
        (Setup::NoHire, "no_hire"),
        (Setup::DeferWorkshop, "defer_workshop"),
        (Setup::Reserve, "reserve"),
        (Setup::Missing, "missing"),
    ] {
        recover(checkpoint(seed, setup)?, seed, name)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_deadline_with_the_field_held_can_be_filed_and_replayed() -> Result<(), String> {
        // Seed 1, day 7. The script has cleared the site but missed the objective.
        follow(checkpoint(1, Setup::Reserve)?, 1, "reserve", true)
    }

    #[test]
    fn loss_keeps_research_and_distinguishes_missing_from_dead() -> Result<(), String> {
        for setup in [Setup::Staffed, Setup::Missing] {
            let mut city = checkpoint(1, setup)?;
            assert_eq!(city.day(), 4);
            assert_eq!(city.staff().len(), 1);
            assert!(city.researched(Project::Training));
            assert_eq!(city.roster().missing().is_empty(), setup == Setup::Staffed);
            assert_eq!(city.memorial().count() == 4, setup == Setup::Staffed);
            // Three grants now leave enough for one paid hire. Starting
            // another study first puts the same empty roster below the cutoff.
            let mut short = city.clone();
            accepted(short.research(Project::Signals))?;
            assert!(short.funding() < RECRUIT_COST && short.aid_available());
            let balance = short.funding();
            accepted(short.recruit())?;
            assert_eq!(short.funding(), balance);
            assert!(short.aid_due() && !short.aid_available());

            let funds = city.funding();
            assert!(funds >= RECRUIT_COST && !city.aid_available());
            accepted(city.recruit())?;
            assert_eq!(city.funding(), funds - RECRUIT_COST);
            assert!(!city.aid_due());
            assert_eq!(city.roster().ready(city.day()).count(), 1);
            assert!(!city.aid_available());
        }
        Ok(())
    }
}
