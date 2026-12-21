//! Deterministic campaign comparison. One CSV row per seed and policy.
mod orders;
use sim::{
    battle::Outcome,
    city::{Campaign, CityEvent, Pacing, prototype_districts},
    headquarters::{Room, RoomStatus},
    heat::DistrictId,
    prototype_map::WATER_MONOPOLY,
    results::Disclosure,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Policy {
    Passive,
    Aggressive,
    Discreet,
    Transparent,
    Political,
}
impl Policy {
    fn district(self, city: &Campaign) -> Option<DistrictId> {
        if self == Self::Passive {
            return None;
        }
        city.districts()
            .iter()
            .filter_map(|d| {
                let i = city.incident(d.id)?;
                let host = i.location.building().owner(d.owner);
                Some((
                    self == Self::Political && host != WATER_MONOPOLY,
                    i.days_left,
                    d.id,
                ))
            })
            .min()
            .map(|(_, _, id)| id)
    }
    fn disclosure(self) -> Disclosure {
        match self {
            Self::Transparent => Disclosure::Publish,
            Self::Political => Disclosure::Selective,
            _ => Disclosure::Suppress,
        }
    }
}

#[derive(Default, Debug, PartialEq, Eq)]
struct Metrics {
    conflicts: u32,
    alarm_wins: u32,
    peak_spread: u8,
    payments: i64,
    aid: u32,
    suppressed: i64,
    claims: i64,
    cuts: i64,
    stalled_by_task: [u32; sim::objectives::Task::ALL.len()],
    recruits: u32,
    wounded: u32,
    grounded: u32,
    wins: u32,
    losses: u32,
    stalls: u32,
    ignored: u32,
    inquiries: u32,
    exposes: u32,
    rooms: u32,
    finished: u32,
    debt_days: u32,
    peak_heat: u32,
    damage: u64,
    witnesses: u64,
}

fn trial(
    seed: u64,
    days: u32,
    policy: Policy,
    pacing: Pacing,
) -> Result<(Campaign, Metrics), String> {
    let (mut city, _) = Campaign::with_pacing(prototype_districts(), seed, pacing);
    let mut m = Metrics::default();
    for day in 1..=days {
        while policy != Policy::Passive
            && city.roster().members().len() < sim::soldiers::STARTING_AGENTS
            && (city.funding() >= sim::soldiers::RECRUIT_COST || city.aid_available())
        {
            m.aid += u32::from(city.aid_available());
            city.recruit().map_err(|e| format!("{e:?}"))?;
            m.recruits += 1;
        }
        if city.headquarters().project().is_none()
            && let Some(room) = [
                Room::Workshop,
                Room::Quarters,
                Room::Laboratory,
                Room::Containment,
            ]
            .into_iter()
            .find(|&r| city.headquarters().status(r, city.day()) == RoomStatus::Available)
            && city.funding() >= room.price()
        {
            city.restore(room).map_err(|e| format!("{e:?}"))?;
        }
        if city
            .districts()
            .iter()
            .filter_map(|d| city.incident(d.id))
            .filter(|case| case.days_left == 1)
            .count()
            > 1
        {
            m.conflicts += 1;
        }
        let mut settled = None;
        if city.roster().lineup(city.day()).is_none() {
            m.grounded += 1
        } else if let Some(d) = policy.district(&city) {
            let mut attempt = city.clone();
            let plan = attempt.launch(d).map_err(|e| format!("{e:?}"))?;
            if let Some(report) = orders::run(
                plan,
                policy == Policy::Aggressive,
                format_args!("policy={policy:?} day={day} pacing={pacing:?}"),
            )? {
                if report.outcome == Some(Outcome::SquadWon) {
                    m.alarm_wins += u32::from(city.secrecy() <= sim::pressure::PANIC_LEVEL);
                    m.wins += 1
                } else {
                    m.losses += 1
                }
                m.wounded += report.soldiers.iter().filter(|r| r.wounded()).count() as u32;
                m.damage += report
                    .collateral
                    .values()
                    .copied()
                    .map(u64::from)
                    .sum::<u64>();
                m.witnesses += u64::from(report.public_witnesses + report.press_witnesses)
                    + report
                        .faction_witnesses
                        .values()
                        .copied()
                        .map(u64::from)
                        .sum::<u64>();
                settled = Some(
                    attempt
                        .debrief_with(&report, policy.disclosure())
                        .map_err(|e| format!("{e:?}"))?,
                );
                city = attempt;
            } else {
                m.stalled_by_task[plan.task as usize] += 1;
                m.stalls += 1
            }
        }
        let events = match settled {
            Some(events) => events,
            None => city.wait().map_err(|e| format!("{e:?}"))?,
        };
        for e in events {
            match e {
                CityEvent::IncidentIgnored { .. } => m.ignored += 1,
                CityEvent::InquiryOpened { .. } => m.inquiries += 1,
                CityEvent::Expose { funding_cut, .. } => {
                    m.exposes += 1;
                    m.cuts += i64::from(funding_cut)
                }
                CityEvent::MissionDebriefed {
                    cover_up_paid,
                    compensation,
                    payment,
                    ..
                } => {
                    m.payments += i64::from(payment);
                    m.suppressed += i64::from(cover_up_paid);
                    m.claims += i64::from(compensation)
                }
                CityEvent::RoomOpened(_) => {
                    m.rooms += 1;
                    if m.rooms as usize == Room::ALL.len() {
                        m.finished = day
                    }
                }
                _ => {}
            }
        }
        m.debt_days += u32::from(city.funding() < 0);
        for d in city.districts() {
            m.peak_spread = m.peak_spread.max(city.conditions(d.id).spread);
            m.peak_heat = m.peak_heat.max(city.heat(d.id))
        }
    }
    Ok((city, m))
}

fn main() -> Result<(), String> {
    let mut args = std::env::args().skip(1);
    let usage = "usage: campaign_balance [positive seed count] [positive days] [first seed] [original|overlap|current]";
    let count = args
        .next()
        .map_or(Ok(100), |s| s.parse::<u64>())
        .map_err(|_| usage)?;
    let days = args
        .next()
        .map_or(Ok(25), |s| s.parse::<u32>())
        .map_err(|_| usage)?;
    let start = args
        .next()
        .map_or(Ok(1), |s| s.parse::<u64>())
        .map_err(|_| usage)?;
    let cohort = args.next().unwrap_or_else(|| "current".into());
    let pacing = match cohort.as_str() {
        "original" => Pacing::Original,
        "overlap" => Pacing::OverlapOnly,
        "current" => Pacing::CurrentFrom(1),
        _ => return Err(usage.into()),
    };
    if count == 0 || days == 0 || args.next().is_some() {
        return Err(usage.into());
    }
    println!(
        "seed,policy,days,funding,debt_days,standing,water,heat,peak_heat,inquiries,exposes,wins,losses,stalls,ignored,rooms,hq_day,damage,witnesses,dead,wounded,recruits,grounded,suppression,claims,cuts,stall_combat,stall_rescue,stall_investigation,stall_containment,stall_infiltration,stall_evacuation,secrecy,spread,worst_spread,payments,aid,hire_cost,peak_spread,cohort,conflicts,alarm_wins"
    );
    for seed in start..=start.checked_add(count - 1).ok_or(usage)? {
        for policy in [
            Policy::Passive,
            Policy::Aggressive,
            Policy::Discreet,
            Policy::Transparent,
            Policy::Political,
        ] {
            let (c, m) = trial(seed, days, policy, pacing)?;
            let standing = c.standings().map(|(_, s)| i64::from(s)).sum::<i64>();
            let heat = c
                .districts()
                .iter()
                .map(|d| u64::from(c.heat(d.id)))
                .sum::<u64>();
            let levels = || {
                c.districts()
                    .iter()
                    .map(|d| u32::from(c.conditions(d.id).spread))
            };
            let spread = levels().sum::<u32>();
            let worst = levels().max().unwrap_or_default();
            let tasks = m.stalled_by_task.map(|n| n.to_string()).join(",");
            println!(
                "{seed},{policy:?},{days},{},{},{standing},{},{heat},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{tasks},{},{spread},{worst},{},{},{},{},{cohort},{},{}",
                c.funding(),
                m.debt_days,
                c.standing(WATER_MONOPOLY),
                m.peak_heat,
                m.inquiries,
                m.exposes,
                m.wins,
                m.losses,
                m.stalls,
                m.ignored,
                m.rooms,
                m.finished,
                m.damage,
                m.witnesses,
                c.roster().losses(),
                m.wounded,
                m.recruits,
                m.grounded,
                m.suppressed,
                m.claims,
                m.cuts,
                c.secrecy(),
                m.payments,
                m.aid,
                i64::from(m.recruits - m.aid) * i64::from(sim::soldiers::RECRUIT_COST),
                m.peak_spread,
                m.conflicts,
                m.alarm_wins
            );
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn passive_grants_pay_for_every_room() -> Result<(), String> {
        let (c, m) = trial(1, 25, Policy::Passive, Pacing::CurrentFrom(1))?;
        assert_eq!((m.rooms, m.wins, m.losses, m.stalls), (4, 0, 0, 0));
        assert_eq!(
            c.funding(),
            sim::city::START_FUNDING + 25 * sim::city::DAILY_GRANT
                - Room::ALL.map(Room::price).into_iter().sum::<i32>()
        );
        assert!(m.ignored > 0);
        Ok(())
    }
    #[test]
    fn same_seed_replays_the_campaign() -> Result<(), String> {
        let first = trial(1, 3, Policy::Discreet, Pacing::CurrentFrom(1))?;
        assert!(first.1.wins + first.1.losses > 0);
        assert_eq!(first.0.day(), 4);
        assert_eq!(
            first,
            trial(1, 3, Policy::Discreet, Pacing::CurrentFrom(1))?
        );
        Ok(())
    }

    #[test]
    fn previously_stuck_courier_seal_and_escort_finish_under_fog() -> Result<(), String> {
        // Historical schedule isolates routing. The original driver stalled
        // on infiltration, containment and rescue respectively.
        for (seed, policy) in [
            (1, Policy::Discreet),
            (3, Policy::Discreet),
            (4, Policy::Political),
        ] {
            let (_, m) = trial(seed, 25, policy, Pacing::Original)?;
            assert_eq!((m.stalls, m.wins + m.losses), (0, 25), "seed {seed}");
        }
        Ok(())
    }

    #[test]
    fn courier_can_clear_the_control_gallery_on_return() -> Result<(), String> {
        // Day 22. A visiting crew member stands on the only return route.
        let (_, m) = trial(12, 22, Policy::Discreet, Pacing::CurrentFrom(1))?;
        assert_eq!((m.wins, m.losses, m.stalls), (22, 0, 0));
        Ok(())
    }

    #[test]
    fn a_stall_replays_and_scores_as_a_wait_even_if_the_continuation_wins() -> Result<(), String> {
        let (city, m) = trial(10, 4, Policy::Aggressive, Pacing::Original)?;
        assert_eq!((m.wins + m.losses, m.stalls, city.day()), (3, 1, 5));
        assert_eq!(
            m.stalled_by_task[sim::objectives::Task::Infiltration as usize],
            1
        );
        Ok(())
    }
}
