//! New Campaign through the first fifteen days. Each CSV row is a settled day.
//! Long missions continue to the extended deadline and then withdraw.
mod knacks;
mod management;
#[path = "../campaign_balance/orders.rs"]
mod orders;
use sim::{
    battle::Outcome,
    city::{
        Campaign, CityError, CityEvent, MissionPlan, Research, STUDY_COST, SpecimenChoice,
        invitation,
    },
    disclosure::{Filing, Route},
    headquarters::{Room, RoomStatus},
    prototype_map::BIOTECH_HOUSE,
    results::{Disclosure, MissionReport, Stance},
    sites::{CAISSON, PANORAMA, PAX, SENATE},
    soldiers::{FIELD_SIZE, RECRUIT_COST, STARTING_AGENTS},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Policy {
    Fixed(Route),
    Allies,
}

fn accepted<T>(result: Result<T, CityError>) -> Result<T, String> {
    result.map_err(|e| format!("campaign refused {e:?}"))
}

fn recruit(c: &mut Campaign) -> Result<(), String> {
    while c.roster().members().len() < STARTING_AGENTS
        && (c.aid_available() || c.funding() >= RECRUIT_COST)
        && c.roster().candidate(c.day()).is_some()
    {
        accepted(c.recruit())?;
    }
    Ok(())
}

fn studies(c: &mut Campaign) -> Result<(), String> {
    if c.headquarters().status(Room::Laboratory, c.day()) == RoomStatus::Open {
        for (sample, price, commission) in [
            (
                c.vatborn_research(),
                c.study_cost(),
                Campaign::study_vatborn as fn(&mut Campaign) -> Result<(), CityError>,
            ),
            (c.assessment(), STUDY_COST, Campaign::assess_exposure),
            (
                c.heat_research(),
                c.study_cost(),
                Campaign::study_heat_organ,
            ),
        ] {
            if matches!(sample, Research::Recovered(_)) && c.funding() >= price {
                accepted(commission(c))?;
            }
        }
    }
    Ok(())
}

fn prepare(c: &mut Campaign) -> Result<(), String> {
    recruit(c)?;
    studies(c)?;
    if c.headquarters().project().is_none()
        && let Some(room) = [
            Room::Quarters,
            Room::Laboratory,
            Room::Workshop,
            Room::Containment,
        ]
        .into_iter()
        .find(|&r| c.headquarters().status(r, c.day()) == RoomStatus::Available)
        && c.funding() >= room.price()
    {
        accepted(c.restore(room))?;
    }
    Ok(())
}

fn dispatch(c: &mut Campaign) -> Result<Option<MissionPlan>, String> {
    let case = c
        .districts()
        .iter()
        .filter_map(|d| {
            let i = c.incident(d.id)?;
            Some((
                i.two_taps.is_none() && i.third_shift.is_none() && i.early_ward.is_none(),
                i.graft.is_none(),
                i.contact.is_none(),
                i.days_left,
                d.id,
            ))
        })
        .min();
    let Some((_, _, _, _, district)) = case else {
        return Ok(None);
    };
    let contact = c.incident(district).and_then(|i| i.contact);
    let volunteer = contact.and_then(|p| c.volunteer(p)).map(|v| v.agent);
    let mut team: Vec<_> = c
        .roster()
        .members()
        .iter()
        .filter(|m| m.ready_day <= c.day())
        .map(|m| m.soldier.id)
        .collect();
    team.sort_by_key(|id| {
        (
            Some(*id) != contact.map(|p| p.agent),
            Some(*id) != volunteer,
        )
    });
    team.truncate(FIELD_SIZE);
    if team.is_empty() {
        return Ok(None);
    }
    accepted(c.launch_with_squad(district, &team)).map(Some)
}

fn choose(
    c: &Campaign,
    report: &MissionReport,
    choice: Option<SpecimenChoice>,
    policy: Policy,
) -> Result<Filing, String> {
    if !report.has_testimony() {
        let price = match policy {
            Policy::Fixed(route) => route.disclosure(),
            Policy::Allies => Disclosure::Selective,
        };
        return Ok(
            Filing::from_policy(report, price).unwrap_or(Filing::Account(Disclosure::Suppress))
        );
    }
    if let Policy::Fixed(route) = policy {
        return Ok(Filing::Testimony(route));
    }
    // Preserve cooperation first, then invitations, then cash. Count each
    // faction once even when the host is also a recipient.
    let mut best = None;
    for route in Route::ALL {
        let mut after = c.clone();
        accepted(after.file_report(report, Filing::Testimony(route), choice))?;
        let count = |stance| {
            after
                .standings()
                .filter(|&(_, s)| invitation(s) == Some(stance))
                .count()
        };
        let score = (
            std::cmp::Reverse(count(Stance::Uninvited)),
            count(Stance::Requested),
            after.funding(),
        );
        if best.is_none_or(|(high, _)| score > high) {
            best = Some((score, route));
        }
    }
    best.map(|(_, route)| Filing::Testimony(route))
        .ok_or_else(|| "no route".into())
}

// Compare the complete settlements, including any exposé. Previewing on
// copies leaves the real campaign and its next-mission support untouched.
fn publication_improves_deficit(
    c: &Campaign,
    report: &MissionReport,
    choice: Option<SpecimenChoice>,
    filing: Filing,
) -> Result<bool, String> {
    if !matches!(filing, Filing::Testimony(route) if route != Route::Publish) {
        return Ok(false);
    }
    let balance = |candidate| -> Result<i32, String> {
        let mut forecast = c.clone();
        accepted(forecast.file_report(report, candidate, choice))?;
        Ok(forecast.funding())
    };
    let usual = balance(filing)?;
    Ok(usual < 0 && balance(Filing::Testimony(Route::Publish))? > usual)
}

fn complete(r: Research) -> bool {
    matches!(r, Research::Complete(_))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Mode {
    Cases,
    City,
    LabFirst,
    PublishIfShort,
    Knacks { loud: bool },
}

fn trial(
    seed: u64,
    days: u32,
    policy: Policy,
    custody: SpecimenChoice,
    mode: Mode,
    mut emit: impl FnMut(String),
) -> Result<Campaign, String> {
    let integrated = mode != Mode::Cases;
    let mut c = Campaign::opening(seed);
    let name = match policy {
        Policy::Fixed(r) => format!("{r:?}"),
        Policy::Allies => "Allies".into(),
    };
    for day in 0..=days {
        let start_funds = c.funding();
        let mut activity = management::Day::default();
        if day > 0 {
            if integrated {
                management::office(&mut c, &mut activity, mode)?;
            } else {
                prepare(&mut c)?;
            }
        }
        if integrated && start_funds + activity.morning() != c.funding() {
            return Err(format!("morning balance mismatch day {day}"));
        }
        let mut next = c.clone();
        let mission = if day == 0 {
            Some(next.mission().ok_or("missing opening")?)
        } else if integrated && let Some(plan) = management::raid(&mut next, &mut activity)? {
            Some(plan)
        } else {
            dispatch(&mut next)?
        };
        let mut site = "wait".into();
        let mut action = "wait".into();
        let mut result = "wait";
        let mut advance = false;
        let mut contacts = 0;
        let mut volunteers = 0;
        let mut offers = 0;
        let mut inspection = 0;
        let mut breach = 0;
        let mut returns = Vec::new();
        let events = if let Some(plan) = mission {
            site = plan.location.key();
            breach = i32::from(plan.graft == Some(sim::city::Graft::Bulwark));
            advance =
                plan.graft == Some(sim::city::Graft::Bulwark) && complete(c.vatborn_research());
            if let Some(person) = plan.contact {
                contacts = 1;
                inspection = i32::from(person.connection == sim::city::Connection::InspectionCrew);
                offers = i32::from(c.volunteer(person).is_some());
                volunteers = u8::from(c.volunteer(person).is_some_and(|v| {
                    plan.lineup
                        .is_some_and(|l| l.members().any(|s| s.id == v.agent))
                }));
            }
            let report = orders::run(
                plan,
                next.start_operation(plan),
                orders::Strategy {
                    loud: mode == Mode::Knacks { loud: true },
                    first_out: false,
                    continuous: true,
                    capture: integrated && plan.raid.is_none(),
                },
                format_args!("{name} {custody:?} day={day}"),
            )?;
            let Some((report, withdrew)) = report else {
                return Err(format!(
                    "stall seed={seed} policy={name} custody={custody:?} day={day} site={site}"
                ));
            };
            activity.captures = report.captives.len();
            if let Some(outcome) = report.outcome {
                activity.standing = c.board_standing(plan.task, plan.context.stance, outcome);
            }
            let choice = plan.recovers_vatborn(&report).then_some(custody);
            let filing = if plan.raid.is_some() {
                Filing::Account(Disclosure::Suppress)
            } else {
                choose(&next, &report, choice, policy)?
            };
            let filing = if mode == Mode::PublishIfShort
                && publication_improves_deficit(&next, &report, choice, filing)?
            {
                activity.switched = true;
                Filing::Testimony(Route::Publish)
            } else {
                filing
            };
            action = match filing {
                Filing::Testimony(r) => format!("{r:?}"),
                Filing::Account(a) => format!("Bill{a:?}"),
            };
            result = match (withdrew, report.outcome == Some(Outcome::SquadWon)) {
                (true, true) => "withdraw_win",
                (true, false) => "withdraw_loss",
                (false, true) => "win",
                (false, false) => "loss",
            };
            let events = accepted(next.file_report(&report, filing, choice))?;
            if matches!(mode, Mode::Knacks { .. }) {
                returns = report.soldiers;
            }
            events
        } else {
            accepted(next.wait())?
        };
        let mut ignored = 0;
        for e in events {
            match e {
                CityEvent::MissionDebriefed {
                    payment,
                    cover_up_paid,
                    compensation,
                    ..
                } => {
                    activity.payments += payment;
                    activity.disclosure += cover_up_paid;
                    activity.claims += compensation;
                }
                CityEvent::Evicted { .. } => activity.evictions += 1,
                CityEvent::Payday { wages, rent, .. } => activity.upkeep += wages + rent,
                CityEvent::LicencePaid { amount, .. } | CityEvent::GoodsSold(amount) => {
                    activity.other_income += amount
                }
                CityEvent::GrantPaid { amount } => activity.grants += amount,
                CityEvent::Expose { funding_cut, .. } => activity.cuts += funding_cut,
                CityEvent::IncidentIgnored { .. } => ignored += 1,
                _ => {}
            }
        }
        if next.day() != u64::from(day) + 1
            || i64::from(next.funding()) != i64::from(c.funding()) + activity.settlement()
        {
            return Err(format!("settlement mismatch day {day}"));
        }
        c = next;
        if let Mode::Knacks { loud } = mode {
            let style = if loud { "loud" } else { "discreet" };
            let prefix = format!("{seed},{style},{day},{result}");
            knacks::record(&prefix, c.roster(), &returns, &mut emit);
            continue;
        }
        let stances = |s| {
            c.standings()
                .filter(|&(_, n)| invitation(n) == Some(s))
                .count()
        };
        let file = c.opening_file().ok_or("missing opening file")?;
        let metrics = [
            c.funding(),
            i32::from(c.secrecy()),
            c.standing(PAX),
            c.standing(PANORAMA),
            c.standing(SENATE),
            c.standing(BIOTECH_HOUSE),
            c.standing(CAISSON),
            stances(Stance::Requested) as i32,
            stances(Stance::Uninvited) as i32,
            i32::from(file.encounter.is_some()),
            i32::from(file.below.is_some()),
            i32::from(c.returnees().is_some()),
            i32::from(complete(c.assessment())),
            i32::from(complete(c.vatborn_research())),
            i32::from(complete(c.heat_research())),
            i32::from(advance),
            contacts,
            i32::from(volunteers),
            ignored,
            c.roster().members().len() as i32,
            c.roster().missing().len() as i32,
            c.districts()
                .iter()
                .map(|d| i32::from(c.conditions(d.id).spread))
                .sum(),
            Room::ALL
                .into_iter()
                .filter(|&r| c.headquarters().status(r, c.day()) == RoomStatus::Open)
                .count() as i32,
            c.service_entries()
                .filter(|e| {
                    matches!(
                        e.event,
                        sim::city::ServiceEvent::Help {
                            earned_trust: true,
                            ..
                        }
                    )
                })
                .count() as i32,
            inspection,
            offers,
            breach,
            i32::from(
                c.inspector_file(sim::city::Inspector::Okoro) == Some(sim::city::Finding::Safe),
            ),
            i32::from(
                c.inspector_file(sim::city::Inspector::Das) == Some(sim::city::Finding::Safe),
            ),
        ];
        let values = metrics.map(|n| n.to_string()).join(",");
        let extra = if integrated {
            format!(",{}", activity.columns(&c, mode))
        } else {
            String::new()
        };
        emit(format!(
            "{seed},{name},{custody:?},{day},{site},{result},{action},{values}{extra}"
        ));
    }
    Ok(c)
}

fn header(integrated: bool) -> String {
    let extra = if integrated {
        ",boards,projects,staff,leases,trades,captures,questions,statements,issued,attacks,defences,yielded,evictions,upkeep,board_standing,screened,ward,door,transferred,patients,stabilised,lab_open,lab_price,lab_first,lab_budget,case_net,replacements,signings,construction,studies,projects_paid,deposits,payments,grants,other_income,disclosure,claims,cuts,therapy_unfunded,publish_if_short,switched"
    } else {
        ""
    };
    format!(
        "seed,policy,custody,day,site,result,filing,funds,secrecy,pax,panorama,senate,amarant,caisson,friendly,hostile,taps,b42,returnees,assessment,u3,u8,warned,contact,volunteer,ignored,roster,missing,spread,rooms,trust,inspector,offers,breach,okoro,das{extra}"
    )
}

fn main() -> Result<(), String> {
    let mut args = std::env::args().skip(1);
    let usage = "first_act [seed count] [days] [first seed] [--knacks|--city|--lab-first|--publish-if-short]";
    let count = args
        .next()
        .map_or(Ok(1), |n| n.parse::<u64>())
        .map_err(|_| usage)?;
    let days = args
        .next()
        .map_or(Ok(15), |n| n.parse::<u32>())
        .map_err(|_| usage)?;
    let start = args
        .next()
        .map_or(Ok(1), |n| n.parse::<u64>())
        .map_err(|_| usage)?;
    let mode = match args.next().as_deref() {
        Some("--knacks") => Mode::Knacks { loud: false },
        Some("--city") => Mode::City,
        Some("--lab-first") => Mode::LabFirst,
        Some("--publish-if-short") => Mode::PublishIfShort,
        None => Mode::Cases,
        _ => return Err(usage.into()),
    };
    let integrated = mode != Mode::Cases;
    if count == 0 || days == 0 || args.next().is_some() {
        return Err(usage.into());
    }
    let seeds = start..=start.checked_add(count - 1).ok_or(usage)?;
    if matches!(mode, Mode::Knacks { .. }) {
        println!("{}", knacks::header());
        for seed in seeds {
            for loud in [false, true] {
                trial(
                    seed,
                    days,
                    Policy::Allies,
                    SpecimenChoice::Retain,
                    Mode::Knacks { loud },
                    |row| println!("{row}"),
                )
                .map_err(|e| format!("seed {seed} loud={loud}: {e}"))?;
            }
        }
        return Ok(());
    }
    println!("{}", header(integrated));
    for seed in seeds {
        for (policy, custody) in Route::ALL
            .into_iter()
            .map(Policy::Fixed)
            .chain([Policy::Allies])
            .map(|p| (p, SpecimenChoice::Retain))
            .chain([(Policy::Allies, SpecimenChoice::Return)])
        {
            if integrated
                && (custody == SpecimenChoice::Return
                    || !matches!(
                        policy,
                        Policy::Allies | Policy::Fixed(Route::Pax | Route::Senate)
                    ))
            {
                continue;
            }
            trial(seed, days, policy, custody, mode, |row| println!("{row}"))
                .map_err(|e| format!("seed {seed} {policy:?}: {e}"))?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ward_team_checks_the_door_and_evacuates_without_a_forced_close() -> Result<(), String> {
        // This seed also sells a Ferrymen crate before reaching the ward.
        let header = header(true);
        let column = |key| header.split(',').position(|name| name == key);
        let ward = column("ward").ok_or("missing ward column")?;
        let outcome = column("result").ok_or("missing result column")?;
        let mut result = None;
        let c = trial(
            1,
            20,
            Policy::Allies,
            SpecimenChoice::Retain,
            Mode::City,
            |row| {
                let mut fields = row.split(',');
                if result.is_none() && fields.clone().nth(ward) == Some("1") {
                    result = fields.nth(outcome).map(str::to_owned);
                }
            },
        )?;
        let r = c
            .opening_file()
            .and_then(|f| f.ward)
            .ok_or("missing ward report")?;
        assert!(r.ward.checked && !r.ward.transfer);
        assert_eq!(r.recovered(), 3);
        assert_eq!(result.as_deref(), Some("win"));
        Ok(())
    }

    #[test]
    fn city_mode_runs_management_after_filing_and_keeps_daily_rows() -> Result<(), String> {
        let mut rows = Vec::new();
        let c = trial(
            1,
            2,
            Policy::Fixed(Route::Pax),
            SpecimenChoice::Retain,
            Mode::City,
            |row| rows.push(row),
        )?;
        assert_eq!(c.day(), 3);
        assert_eq!(rows.len(), 3);
        for (day, row) in rows.iter().enumerate() {
            assert_eq!(row.split(',').count(), header(true).split(',').count());
            assert!(row.starts_with(&format!("1,Pax,Retain,{day},")));
        }
        assert_eq!(
            c.headquarters().status(Room::Quarters, c.day()),
            RoomStatus::Open
        );
        Ok(())
    }

    #[test]
    fn scouts_resume_search_after_a_capture() -> Result<(), String> {
        // The Glasshouse service case used to alternate two turns until
        // the forced close. The factory patrol also revisits searched rooms.
        for (seed, day) in [(1, 12), (37, 5)] {
            let mut outcomes = Vec::new();
            trial(
                seed,
                day,
                Policy::Allies,
                SpecimenChoice::Retain,
                Mode::Knacks { loud: true },
                |row| {
                    let mut fields = row.split(',');
                    if fields.nth(2).and_then(|d| d.parse().ok()) == Some(day) {
                        outcomes.push(fields.next().unwrap_or_default().to_owned());
                    }
                },
            )?;
            assert!(!outcomes.is_empty());
            assert!(
                outcomes
                    .iter()
                    .all(|result| matches!(result.as_str(), "win" | "loss")),
                "{seed}: {outcomes:?}"
            );
        }
        Ok(())
    }

    #[test]
    fn knack_snapshots_follow_service_numbers_through_settlement() -> Result<(), String> {
        use sim::soldiers::Knack;
        let mut rows = Vec::new();
        trial(
            1,
            5,
            Policy::Allies,
            SpecimenChoice::Retain,
            Mode::Knacks { loud: false },
            |row| rows.push(row),
        )?;
        let header = knacks::header();
        let columns: Vec<_> = header.split(',').collect();
        assert_eq!(columns.len(), 9 + Knack::ALL.len());
        let routine = columns
            .iter()
            .position(|&c| c == "pair/Old Routine/5")
            .unwrap();
        let mut seen = std::collections::BTreeSet::new();
        for row in &rows {
            let cells: Vec<_> = row.split(',').collect();
            assert_eq!(cells.len(), columns.len());
            let day = cells[2].parse::<u32>().unwrap();
            let id = cells[4].parse::<u64>().unwrap();
            let other = cells[5].parse::<u64>().unwrap();
            assert!(seen.insert((day, id, other)));
            if other != 0 {
                assert!(id < other);
                assert_eq!(cells[6], "1");
            }
        }
        assert!((0..=5).all(|d| seen.iter().any(|&(day, _, _)| day == d)));
        assert!(rows.iter().any(|r| r.split(',').nth(routine) == Some("5")));
        Ok(())
    }

    #[test]
    fn lab_trial_reports_the_budget_before_construction_and_opening_afterwards()
    -> Result<(), String> {
        for mode in [Mode::City, Mode::LabFirst] {
            let mut rows = Vec::new();
            trial(
                1,
                3,
                Policy::Fixed(Route::Pax),
                SpecimenChoice::Retain,
                mode,
                |row| rows.push(row),
            )?;
            let header = header(true);
            let field = |day: usize, key: &str| {
                let index = header.split(',').position(|name| name == key)?;
                rows.get(day)?.split(',').nth(index)
            };
            assert_eq!(field(1, "lab_budget"), Some(""));
            assert_eq!(field(2, "lab_budget"), Some("82"));
            assert_eq!(field(2, "lab_price"), Some("60"));
            assert_eq!(
                field(2, "lab_first"),
                Some(if mode == Mode::LabFirst { "1" } else { "0" })
            );
            assert_eq!(field(2, "lab_open"), Some("0"));
            assert_eq!(field(3, "lab_budget"), Some(""));
            assert_eq!(field(3, "lab_open"), Some("1"));
        }
        Ok(())
    }

    #[test]
    fn publishing_to_avoid_a_deficit_keeps_the_expose_cut() -> Result<(), String> {
        for (mode, route, bill, funds) in [
            (Mode::City, "Pax", "30", "-18"),
            (Mode::PublishIfShort, "Publish", "0", "12"),
        ] {
            let mut rows = Vec::new();
            trial(
                1,
                5,
                Policy::Fixed(Route::Pax),
                SpecimenChoice::Retain,
                mode,
                |row| rows.push(row),
            )?;
            let header = header(true);
            let field = |day: usize, key: &str| {
                let index = header.split(',').position(|name| name == key)?;
                rows.get(day)?.split(',').nth(index)
            };
            assert_eq!(field(4, "funds"), Some("42"));
            assert_eq!(field(4, "switched"), Some("0"));
            assert_eq!(field(5, "filing"), Some(route));
            assert_eq!(field(5, "payments"), Some("20"));
            assert_eq!(field(5, "grants"), Some("10"));
            assert_eq!(field(5, "disclosure"), Some(bill));
            assert_eq!(field(5, "cuts"), Some("60"));
            assert_eq!(field(5, "funds"), Some(funds));
            assert_eq!(
                field(5, "switched"),
                Some(if mode == Mode::PublishIfShort {
                    "1"
                } else {
                    "0"
                })
            );
        }
        Ok(())
    }

    #[test]
    fn connected_opening_settles_before_the_first_city_day() -> Result<(), String> {
        let mut rows = Vec::new();
        let city = trial(
            1,
            1,
            Policy::Allies,
            SpecimenChoice::Retain,
            Mode::Cases,
            |row| rows.push(row),
        )?;
        assert_eq!(city.day(), 2);
        assert!(city.opening_file().is_some());
        assert_eq!(rows.len(), 2);
        assert!(rows[0].starts_with("1,Allies,Retain,0,Glasshouse,win,"));
        assert_eq!(
            city.inspector_file(sim::city::Inspector::Okoro),
            Some(sim::city::Finding::Safe)
        );
        Ok(())
    }
}
