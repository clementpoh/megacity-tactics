//! Matched field trials and post-loss campaigns. See docs/design/playtests/replacements.md.
#[path = "../campaign_balance/orders.rs"]
mod orders;
mod recovery;

use sim::{
    battle::{Outcome, withdrawal::Fate},
    city::{Campaign, CityError, MissionPlan, prototype_districts},
    equipment::Loadout,
    heat::DistrictId,
    objectives::Task,
    projects::Project,
    results::MissionReport,
    soldiers::{FIELD_SIZE, Lineup, Service, Soldier},
};

fn accepted<T>(result: Result<T, CityError>) -> Result<T, String> {
    result.map_err(|e| format!("campaign refused {e:?}"))
}

fn incident(city: &Campaign, task: Option<Task>) -> Option<DistrictId> {
    city.districts()
        .iter()
        .filter_map(|d| {
            let case = city.incident(d.id)?;
            (city.closed_for(d.id).is_none() && task.is_none_or(|t| case.task == t))
                .then_some((case.days_left, d.id))
        })
        .min()
        .map(|(_, id)| id)
}

fn play(
    city: &Campaign,
    plan: MissionPlan,
    loud: bool,
) -> Result<(MissionReport, bool, u32), String> {
    orders::run_with_rounds(
        plan,
        city.start_operation(plan),
        orders::Strategy {
            continuous: true,
            loud,
            ..Default::default()
        },
        "replacement trial",
    )?
    .ok_or_else(|| "no report after withdrawal".to_string())
}

// Hold starting aptitudes and Reflex fixed. Give the same applicants ten
// previous returns with two qualifying hits each, or no prior service.
fn lineup(city: &Campaign, veterans: [bool; 4]) -> Result<Lineup, String> {
    let mut seats: [Option<Soldier>; 4] = [None; 4];
    for (i, veteran) in veterans.into_iter().enumerate() {
        let mut agent = city
            .roster()
            .candidate(city.day() + i as u64)
            .ok_or("no applicant")?;
        if veteran {
            for _ in 0..sim::city::VETERAN_RETURNS {
                agent = Service::returned(agent, 2, false)
                    .after()
                    .ok_or("no return")?;
            }
        }
        seats[i] = Some(agent);
    }
    Lineup::checked(seats)
        .map(|l| l.with_loadouts([Loadout::default(); FIELD_SIZE]))
        .ok_or_else(|| "invalid seats".to_string())
}

// Each arm has the same veteran stats, jobs and equipment. Only AP training differs.
fn trained(city: &Campaign, returns: u8) -> Result<Lineup, String> {
    use sim::{
        ap::Endurance,
        soldiers::{Knack, Knacks},
    };
    let mut seats = [None; 4];
    for (slot, mut s) in seats.iter_mut().zip(lineup(city, [true; 4])?.members()) {
        s.knacks = Knacks::checked_for_service(Knack::ALL.map(|k| s.knacks.count(k)), true)
            .ok_or("invalid veteran")?;
        s.endurance = Endurance::checked(returns).ok_or("invalid endurance")?;
        *slot = Some(s);
    }
    Lineup::checked(seats)
        .map(|l| l.with_loadouts([Loadout::default(); FIELD_SIZE]))
        .ok_or_else(|| "invalid veteran lineup".to_string())
}

fn field(seed: u64, endurance: bool) -> Result<(), String> {
    let (mut city, _) = Campaign::new(prototype_districts(), seed);
    accepted(city.research(Project::Training))?;
    let mut needed = vec![Task::Rescue, Task::Investigation];
    while city.day() <= 60 {
        if city.raid_today().is_some() {
            accepted(city.stand_aside())?;
        }
        if city.day() >= 15 {
            for task in needed.clone() {
                let Some(district) = incident(&city, Some(task)) else {
                    continue;
                };
                let mut dispatch = city.clone();
                let plan = accepted(dispatch.launch(district))?;
                let briefing = plan.lineup.ok_or("empty dispatch")?.briefing();
                if !briefing.has(Project::Training) {
                    return Err("missing doctrine".into());
                }
                let mixed = std::array::from_fn(|i| (i as u64 + seed % 2).is_multiple_of(2));
                let teams = if endurance {
                    [
                        ("base", trained(&city, 0)?),
                        ("endurance_i", trained(&city, 3)?),
                        ("endurance_ii", trained(&city, 6)?),
                        ("conditioned", trained(&city, 11)?),
                    ]
                } else {
                    let new = lineup(&city, [false; 4])?;
                    [
                        ("veteran", lineup(&city, [true; 4])?),
                        ("mixed", lineup(&city, mixed)?),
                        ("new", new),
                        ("no_training", new),
                    ]
                };
                for (policy, loud) in [("quiet", false), ("loud", true)] {
                    for (team, agents) in teams {
                        let agents = if team == "no_training" {
                            agents
                        } else {
                            agents.briefed(briefing)
                        };
                        let matched = MissionPlan {
                            lineup: Some(agents),
                            ..plan
                        };
                        let (r, withdrawn, rounds) = play(&dispatch, matched, loud)?;
                        let field = r.field.as_ref().ok_or("missing outcomes")?;
                        let count = |fate| field.agents.iter().filter(|(_, f)| *f == fate).count();
                        let mut aim = 0;
                        let mut toughness = 0;
                        for service in &r.soldiers {
                            if let Some(after) = service.after() {
                                aim += after.aim - service.before().aim;
                                toughness += after.toughness - service.before().toughness;
                            }
                        }
                        println!(
                            "{seed},{policy},{task:?},{},{},{},{team},{},{},{rounds},{},{},{},{aim},{toughness}",
                            city.day(),
                            plan.location.key(),
                            plan.seed,
                            u8::from(r.primary_complete()),
                            u8::from(r.outcome == Some(Outcome::SquadWon)),
                            count(Fate::Dead),
                            count(Fate::Missing),
                            u8::from(withdrawn)
                        );
                    }
                }
                needed.retain(|t| *t != task);
            }
            if needed.is_empty() {
                return Ok(());
            }
        }
        accepted(city.wait())?;
    }
    Err(format!("no late case for {needed:?}"))
}

fn main() -> Result<(), String> {
    let mut args = std::env::args().skip(1);
    let trial: fn(u64) -> Result<(), String> = match args.next().as_deref() {
        Some(mode @ ("field" | "endurance")) => {
            println!(
                "seed,policy,task,day,site,mission_seed,team,objective,win,rounds,dead,missing,withdrawn,aim,toughness"
            );
            if mode == "endurance" {
                |seed| field(seed, true)
            } else {
                |seed| field(seed, false)
            }
        }
        Some("recovery") => {
            println!("{}", recovery::HEADER);
            recovery::trial
        }
        _ => {
            return Err(
                "usage: replacements <field|endurance|recovery> [seed count] [first seed]".into(),
            );
        }
    };
    let count = args
        .next()
        .map_or(Ok(48), |n| n.parse::<u64>())
        .map_err(|_| "bad count")?;
    let start = args
        .next()
        .map_or(Ok(1), |n| n.parse::<u64>())
        .map_err(|_| "bad first seed")?;
    if count == 0 || args.next().is_some() {
        return Err("expected positive count and optional first seed".into());
    }
    for seed in start..start.checked_add(count).ok_or("invalid seed range")? {
        trial(seed).map_err(|e| format!("seed {seed}: {e}"))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn simulated_experience_changes_only_the_selected_applicants() -> Result<(), String> {
        let (city, _) = Campaign::prototype();
        let fresh = lineup(&city, [false; 4])?;
        let mixed = lineup(&city, [true, false, true, false])?;
        for (i, (a, b)) in fresh.members().zip(mixed.members()).enumerate() {
            assert_eq!(a.id, b.id);
            assert_eq!(a.reflex, b.reflex);
            assert_eq!(a.knacks, b.knacks);
            if i % 2 == 0 {
                assert_eq!(b.aim - a.aim, 10);
                assert_eq!(b.toughness, sim::soldiers::TOUGHNESS_CAP);
            } else {
                assert_eq!(a, b);
            }
        }
        Ok(())
    }
}
