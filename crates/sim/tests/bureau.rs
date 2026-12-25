//! Professionals on the payroll (ADR 0048) and rooms leased from factions (ADR 0017).
#![allow(clippy::unwrap_used, clippy::panic)]

use proptest::prelude::*;
use sim::{
    battle::Outcome,
    city::*,
    equipment::Item,
    headquarters::Room,
    outposts::{LATE_RENT, LEASE_LIMIT, NEARBY_DAYS, Outpost, PATIENT_SECRECY},
    projects::{Project, Track},
    results::{MissionReport, mission_report},
    sites::{CAISSON, SENATE},
    soldiers::{RECOVERY_DAYS, Service},
    staff::{CAREFUL_WORK, OFFER_DAYS, POSTS_PER_QUARTERS, Profession, WEEK},
};

fn start() -> Campaign {
    let (mut c, _) = Campaign::prototype();
    // Keep the authored Amarant cases out of these ordinary ones.
    c.preserve_escape_from(10_000);
    c
}

/// Win cases until there is enough in the bank. Every win keeps its host friendly.
fn earn(c: &mut Campaign, price: i32) {
    for _ in 0..200 {
        if c.funding() >= price {
            return;
        }
        play(c, Outcome::SquadWon, 0);
    }
    panic!("the Bureau never earned {price}");
}

/// Send everyone to the first open case, and bring `wounded` of them home hurt.
fn play(c: &mut Campaign, outcome: Outcome, wounded: usize) -> Vec<CityEvent> {
    let mut districts = c.districts().iter().map(|d| d.id);
    let Some(district) = districts.find(|&d| c.incident(d).is_some()) else {
        return c.wait().unwrap();
    };
    if c.roster().lineup(c.day()).is_none() {
        return c.wait().unwrap();
    }
    let plan = c.launch(district).unwrap();
    let mut report: MissionReport = mission_report(&c.start_operation(plan), plan.context);
    report.outcome = Some(outcome);
    report.field = None;
    report.soldiers = plan
        .lineup
        .into_iter()
        .flat_map(|l| l.members())
        .enumerate()
        .map(|(i, before)| Service::returned(before, 0, i < wounded))
        .collect();
    c.debrief(&report).unwrap()
}

fn open_room(c: &mut Campaign, room: Room) {
    earn(c, room.price());
    c.restore(room).unwrap();
    while c.headquarters().status(room, c.day()) != sim::headquarters::RoomStatus::Open {
        c.wait().unwrap();
    }
}

/// A Bureau with Quarters and these people.
fn staffed(professions: &[Profession]) -> Campaign {
    let mut c = start();
    open_room(&mut c, Room::Quarters);
    for &p in professions {
        earn(&mut c, p.fee());
        while c.staff_offer(p).is_none() {
            c.wait().unwrap();
        }
        earn(&mut c, p.fee());
        c.employ(p).unwrap();
    }
    c
}

#[test]
fn professionals_need_a_post_and_keep_one_identity() {
    let mut c = start();
    let before = c.clone();
    assert_eq!(c.employ(Profession::Engineer), Err(CityError::NoPost));
    assert_eq!(c, before);
    open_room(&mut c, Room::Quarters);
    assert_eq!(c.posts(), POSTS_PER_QUARTERS as usize);

    let offer = c.staff_offer(Profession::Engineer).unwrap();
    let funds = c.funding();
    assert_eq!(c.employ(Profession::Engineer), Ok(offer));
    assert_eq!(c.funding(), funds - Profession::Engineer.fee());
    assert_eq!(c.staff(), [offer]);
    // Taken on, so nobody else applies until the next round.
    assert_eq!(c.staff_offer(Profession::Engineer), None);
    assert_eq!(c.employ(Profession::Engineer), Err(CityError::NoApplicant));
    for _ in 0..c.next_offers() {
        c.wait().unwrap();
    }
    let next = c.staff_offer(Profession::Engineer).unwrap();
    assert_ne!(next.id, offer.id);
    assert_ne!(next.id.name(), offer.id.name());

    // A file is a person with a past, and no agent shares it.
    let file = c.staff_file(offer.id);
    assert_eq!(file, c.staff_file(offer.id));
    assert!(file.age >= 21 + file.years);
    assert_eq!(offer.id.founder(), None);
    assert!(offer.id.file_number().starts_with('P'));
    assert!(
        c.roster()
            .members()
            .iter()
            .all(|m| m.soldier.id != offer.id)
    );

    c.let_go(offer.id).unwrap();
    assert!(c.staff().is_empty());
    assert_eq!(c.let_go(offer.id), Err(CityError::NoApplicant));
}

#[test]
fn posts_run_out() {
    let mut c = staffed(&Profession::ALL);
    while c.staff_offer(Profession::Medic).is_none() {
        c.wait().unwrap();
    }
    earn(&mut c, Profession::Medic.fee());
    assert_eq!(c.employ(Profession::Medic), Err(CityError::NoPost));
}

#[test]
fn the_same_applicants_wait_for_every_player_of_a_seed() {
    let c = start();
    let mut waited = c.clone();
    for _ in 1..OFFER_DAYS {
        waited.wait().unwrap();
    }
    for p in Profession::ALL {
        assert_eq!(c.staff_offer(p), waited.staff_offer(p));
    }
    waited.wait().unwrap();
    assert_ne!(
        c.staff_offer(Profession::Medic),
        waited.staff_offer(Profession::Medic)
    );
}

#[test]
fn engineers_shorten_their_own_projects_and_scientists_theirs() {
    let c = staffed(&[Profession::Engineer, Profession::Scientist]);
    for project in Project::ALL {
        let expected = project.days().saturating_sub(1).max(1);
        assert_eq!(c.project_days(project), expected, "{project:?}");
    }
    assert_eq!(c.study_spread(), STUDY_SPREAD - CAREFUL_WORK);
    let c = staffed(&[Profession::Medic]);
    for project in Project::ALL {
        assert_eq!(c.project_days(project), project.days());
    }
    assert_eq!(c.study_spread(), STUDY_SPREAD);
}

#[test]
fn an_engineer_finishes_early_and_leaving_does_not_move_the_date() {
    let mut c = staffed(&[Profession::Engineer]);
    earn(&mut c, Project::Composites.cost());
    c.research(Project::Composites).unwrap();
    let engineer = c.staff()[0].id;
    c.let_go(engineer).unwrap();
    assert_eq!(
        c.project(Project::Composites),
        ProjectStatus::Working(Project::Composites.days() - 1)
    );
}

#[test]
fn wages_and_rent_build_up_by_the_day_and_are_paid_weekly() {
    let mut c = start();
    c.lease(Outpost::Workshop).unwrap();
    let rent = Outpost::Workshop.weekly_rent();
    assert_eq!(c.weekly_bill(), rent);
    assert_eq!(c.payday(), (1 + WEEK, rent));
    let mut paid = Vec::new();
    for _ in 0..WEEK {
        paid.extend(c.wait().unwrap());
    }
    assert_eq!(c.day(), 1 + WEEK);
    let due = CityEvent::Payday {
        wages: 0,
        rent,
        late: false,
    };
    assert_eq!(
        paid.iter()
            .filter(|e| matches!(e, CityEvent::Payday { .. }))
            .collect::<Vec<_>>(),
        [&due]
    );
    // Six more days, then the lease ends. The rent for them is still due.
    for _ in 1..WEEK {
        c.wait().unwrap();
    }
    c.end_lease(Outpost::Workshop).unwrap();
    let owed = rent * (WEEK as i32 - 1) / WEEK as i32;
    assert_eq!(c.payday().1, owed);
    let funds = c.funding();
    c.wait().unwrap();
    assert_eq!(c.funding(), funds + DAILY_GRANT - owed);
}

#[test]
fn a_lease_needs_a_willing_landlord_and_there_is_a_limit() {
    let mut c = start();
    for outpost in &Outpost::ALL[..LEASE_LIMIT] {
        c.lease(*outpost).unwrap();
    }
    assert_eq!(c.lease(Outpost::ALL[LEASE_LIMIT]), Err(CityError::NoLease));
    assert_eq!(c.lease(Outpost::Annex), Err(CityError::NoLease));
    // Unanswered calls offend their hosts.
    let mut c = start();
    while Outpost::ALL.iter().all(|o| c.standing(o.landlord()) >= 0) {
        c.wait().unwrap();
    }
    let cross = Outpost::ALL
        .into_iter()
        .find(|o| c.standing(o.landlord()) < 0)
        .unwrap();
    assert_eq!(c.lease(cross), Err(CityError::LandlordRefuses));
}

#[test]
fn a_leased_room_is_a_second_bench_and_its_landlord_reads_the_result() {
    let mut c = start();
    c.lease(Outpost::Workshop).unwrap();
    // Caisson has a workshop, so the Bureau does not need its own.
    assert_eq!(
        c.bench(Project::GunPattern),
        Ok(Bench::Leased(Outpost::Workshop))
    );
    assert_eq!(c.bench(Project::Signals), Ok(Bench::House));
    c.research(Project::Signals).unwrap();
    assert_eq!(c.workbench(), Some(Project::Signals));
    assert_eq!(
        c.bench(Project::Training),
        Ok(Bench::Leased(Outpost::Workshop))
    );
    c.research(Project::Training).unwrap();
    assert_eq!(c.workbench(), Some(Project::Signals));
    assert_eq!(c.outpost_work(Outpost::Workshop), Some(Project::Training));
    assert_eq!(c.bench(Project::Composites), Err(CityError::EngineersBusy));
    assert_eq!(c.end_lease(Outpost::Workshop), Err(CityError::OutpostBusy));

    let secrecy = c.secrecy();
    let mut news = Vec::new();
    for _ in 0..Project::Training.days() {
        news.extend(c.wait().unwrap());
    }
    assert!(c.researched(Project::Signals) && c.researched(Project::Training));
    assert!(c.knows(CAISSON, Knowledge::Project(Project::Training)));
    assert!(
        !c.knows(CAISSON, Knowledge::Project(Project::Signals)),
        "done at home"
    );
    assert!(!c.knows(SENATE, Knowledge::Project(Project::Training)));
    assert!(news.contains(&CityEvent::FindingLeaked {
        project: Project::Training,
        outpost: Outpost::Workshop,
        secrecy: 0,
    }));
    assert_eq!(c.secrecy(), secrecy, "human work is no secret");
    c.end_lease(Outpost::Workshop).unwrap();
}

#[test]
fn creature_studies_never_leave_the_building() {
    for outpost in Outpost::ALL {
        assert!(!outpost.takes(Track::Unknown));
    }
    assert!(Outpost::Annex.takes(Track::Hybrid));
}

#[test]
fn an_angry_landlord_evicts_the_bureau_and_the_work_is_lost() {
    // Nobody answers a call, so standing falls everywhere.
    let mut c = start();
    c.lease(Outpost::Workshop).unwrap();
    let mut warned = false;
    for _ in 0..200 {
        if c.leased(Outpost::Workshop) && c.outpost_work(Outpost::Workshop).is_none() {
            let mut projects = Project::ALL
                .into_iter()
                .filter(|p| c.can_research(*p).is_ok());
            if let Some(project) = projects.next() {
                c.research(project).unwrap();
            }
        }
        warned |= c.on_notice(Outpost::Workshop);
        if c.raid_today().is_some() {
            c.stand_aside().unwrap();
        }
        let before = c.clone();
        let news = c.wait().unwrap();
        let Some(CityEvent::Evicted { work, .. }) =
            news.iter().find(|e| matches!(e, CityEvent::Evicted { .. }))
        else {
            continue;
        };
        assert!(c.standing(CAISSON) <= HOSTILE);
        assert!(!c.leased(Outpost::Workshop));
        assert_eq!(c.outpost_work(Outpost::Workshop), None);
        if let Some(project) = *work {
            assert_eq!(before.outpost_work(Outpost::Workshop), Some(project));
            assert_ne!(c.project(project), ProjectStatus::Complete);
            assert!(!matches!(c.project(project), ProjectStatus::Working(_)));
        }
        assert!(warned, "there was a warning first");
        return;
    }
    panic!("Caisson never evicted the Bureau");
}

#[test]
fn a_medic_and_the_clinic_each_save_a_day() {
    let days = |c: &Campaign| {
        let mut left: Vec<_> = c
            .roster()
            .members()
            .iter()
            .map(|m| m.ready_day.saturating_sub(c.day()))
            .filter(|&d| d > 0)
            .collect();
        left.sort_unstable();
        left
    };
    let ready = |c: &mut Campaign| {
        while !days(c).is_empty() || c.districts().iter().all(|d| c.incident(d.id).is_none()) {
            c.wait().unwrap();
        }
    };
    // Amarant is friendliest on the first morning.
    let mut c = start();
    c.lease(Outpost::Clinic).unwrap();
    let mut medic = start();
    for c in [&mut c, &mut medic] {
        c.restore(Room::Quarters).unwrap();
        c.wait().unwrap();
        c.employ(Profession::Medic).unwrap();
        ready(c);
    }
    play(&mut medic, Outcome::SquadWon, 2);
    assert_eq!(days(&medic), [RECOVERY_DAYS - 1, RECOVERY_DAYS]);

    let news = play(&mut c, Outcome::SquadWon, 2);
    assert_eq!(days(&c), [RECOVERY_DAYS - 1], "the other is ready at once");
    assert!(news.contains(&CityEvent::ClinicTreated {
        count: 2,
        secrecy: 2 * PATIENT_SECRECY,
    }));
}

#[test]
fn new_cases_wait_longer_near_an_outpost() {
    let mut c = start();
    c.lease(Outpost::Workshop).unwrap();
    let near = Outpost::Workshop.district();
    assert_eq!(c.case_days_in(near), INCIDENT_DAYS + NEARBY_DAYS);
    let mut seen = [false; 2];
    for _ in 0..12 {
        for event in c.wait().unwrap() {
            if let CityEvent::IncidentOpened { district, .. } = event {
                let days = c.incident(district).unwrap().days_left;
                let extra = if c.leased(Outpost::Workshop) && district == near {
                    NEARBY_DAYS
                } else {
                    0
                };
                assert_eq!(days, INCIDENT_DAYS + extra);
                seen[usize::from(district == near)] = true;
            }
        }
    }
    assert_eq!(seen, [true; 2]);
}

#[test]
fn rent_paid_out_of_debt_counts_as_late() {
    let mut c = start();
    c.lease(Outpost::Annex).unwrap();
    c.lease(Outpost::Workshop).unwrap();
    for _ in 1..WEEK {
        c.wait().unwrap();
    }
    // Spend everything on gear the day before payday.
    while let Some(item) = Item::all().find(|&i| c.can_buy(i).is_ok()) {
        c.buy(item).unwrap();
    }
    let rent = c.weekly_bill();
    assert!(c.funding() + DAILY_GRANT < rent);
    let before = c.clone();
    let news = c.wait().unwrap();
    assert!(news.contains(&CityEvent::Payday {
        wages: 0,
        rent,
        late: true
    }));
    for landlord in [SENATE, CAISSON] {
        let ignored: i32 = news
            .iter()
            .map(|e| match e {
                CityEvent::IncidentIgnored {
                    owner, standing, ..
                } if *owner == landlord => *standing,
                _ => 0,
            })
            .sum();
        let expected = before.standing(landlord) + ignored + LATE_RENT;
        assert_eq!(c.standing(landlord), expected);
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(24))]
    /// Whatever the player orders, every fund is accounted for and the limits hold.
    #[test]
    fn the_books_balance_whatever_is_signed(orders in proptest::collection::vec(0usize..14, 1..80)) {
        let mut c = start();
        for order in orders {
            let funds = c.funding();
            let mut news = Vec::new();
            let mut spent = 0;
            match order {
                0..=2 => if c.employ(Profession::ALL[order]).is_ok() { spent = Profession::ALL[order].fee() },
                3..=5 => if c.lease(Outpost::ALL[order - 3]).is_ok() { spent = Outpost::ALL[order - 3].deposit() },
                6 => if let Some(e) = c.staff().first().copied() { c.let_go(e.id).unwrap() },
                7 => { let _ = c.end_lease(Outpost::Workshop); }
                8 => if c.restore(Room::Quarters).is_ok() { spent = Room::Quarters.price() },
                9 => if c.research(Project::Signals).is_ok() { spent = Project::Signals.cost() },
                _ => news = c.wait().unwrap(),
            }
            let earned: i32 = news.iter().map(|e| match *e {
                CityEvent::GrantPaid { amount } => amount,
                CityEvent::Payday { wages, rent, .. } => -(wages + rent),
                _ => 0,
            }).sum();
            prop_assert_eq!(c.funding(), funds - spent + earned);
            prop_assert!(c.staff().len() <= c.posts());
            prop_assert!(c.leases().count() <= LEASE_LIMIT);
        }
    }
}
