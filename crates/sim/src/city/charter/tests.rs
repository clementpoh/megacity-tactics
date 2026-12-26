use super::*;
use crate::{replay::state_hash, results::mission_report, soldiers::Service};

fn signed() -> Campaign {
    let (mut c, _) = Campaign::prototype();
    c.charter_order("sign", 0).unwrap();
    c
}
fn deploy(c: &mut Campaign, key: &str) -> MissionPlan {
    c.charter_order(key, 0).unwrap();
    let d = c.expedition().unwrap().0;
    c.launch(d).unwrap()
}
fn report(c: &Campaign, p: MissionPlan, won: bool) -> MissionReport {
    let start = c.start_operation(p);
    assert_eq!(state_hash(&start), state_hash(&c.start_operation(p)));
    assert!(start.battle().is_some());
    let mut r = mission_report(&start, p.context);
    r.outcome = Some(if won {
        Outcome::SquadWon
    } else {
        Outcome::EnemyWon
    });
    r.field = None;
    r.soldiers = p
        .lineup
        .unwrap()
        .members()
        .map(|s| Service::returned(s, 0, false))
        .collect();
    r
}
fn finish(c: &mut Campaign, key: &str, won: bool) {
    let p = deploy(c, key);
    let r = report(c, p, won);
    c.debrief(&r).unwrap();
}
fn solve(c: &mut Campaign, b: Board) {
    for t in b.threads() {
        let clue = Clue::Record(t);
        c.file_clue(clue, DistrictId(0), &mut vec![]);
        c.test_link(Link { clue, thread: t }).unwrap();
        c.wait().unwrap();
    }
    assert!(c.revealed(b));
}
#[test]
fn the_charter_opens_operations_in_order_and_four_endings_freeze_time() {
    let mut c = signed();
    assert!(c.charter_order("depths", 0).is_err());
    solve(&mut c, Board::Source);
    while c.day() < 30 {
        c.wait().unwrap();
    }
    finish(&mut c, "hush", true);
    assert_eq!(c.charter.festival, Some(true));
    finish(&mut c, "depths", true);
    assert!(c.charter_order("mine", 0).is_err());
    solve(&mut c, Board::Wellspring);
    finish(&mut c, "mine", true);
    solve(&mut c, Board::Outside);
    finish(&mut c, "defend", true);
    assert!(c.charter_order("blind", 0).is_err());
    assert!(c.charter_order("sever", 0).is_err());
    for f in [PAX, SENATE, CAISSON, PANORAMA, RESERVE] {
        c.standing.insert(f, FRIENDLY);
    }
    c.charter.studies.extend(["A4", "H1"]);
    for (key, ending) in [
        ("sever", Ending::Sever),
        ("draw", Ending::Draw),
        ("blind", Ending::Blind),
        ("wake", Ending::Wake),
    ] {
        let mut path = c.clone();
        finish(&mut path, key, true);
        assert_eq!(path.ending(), Some(ending));
        let last = path.clone();
        assert!(path.wait().is_err());
        assert!(path.launch(DistrictId(0)).is_err());
        assert_eq!(path, last);
    }
}
#[test]
fn emergency_has_three_playable_days_and_a_repair_route() {
    let mut c = signed();
    c.charter.depths = true;
    c.charter.mine = true;
    c.charter.defended = true;
    finish(&mut c, "wake", false);
    c.wait().unwrap();
    c.wait().unwrap();
    assert_eq!(c.ending(), None);
    let mut saved = c.clone();
    finish(&mut saved, "repair", true);
    assert!(saved.charter.defended);
    assert_eq!(saved.ending(), None);
    c.wait().unwrap();
    assert_eq!(c.ending(), Some(Ending::Wake));
}
#[test]
fn a_booking_does_not_consume_the_case_underneath() {
    let mut c = signed();
    while c.day() < 30 {
        c.wait().unwrap();
    }
    let calls = c.incidents.clone();
    c.charter_order("hush", 0).unwrap();
    c.charter_order("cancel", 0).unwrap();
    assert_eq!(c.incidents, calls);
    let p = deploy(&mut c, "clinic");
    assert_eq!(p.task, Task::Rescue);
    assert_eq!(c.incidents, calls);
}
#[test]
fn exposure_is_treated_without_replacing_the_agent_and_courses_teach_once() {
    let mut c = signed();
    let s = c.roster.ready(c.day()).next().unwrap();
    c.charter_order("train", s.id.0).unwrap();
    assert!(!c.roster.ready(c.day()).any(|a| a.id == s.id));
    for _ in 0..4 {
        c.wait().unwrap();
    }
    let trained = c.roster.ready(c.day()).find(|a| a.id == s.id).unwrap();
    assert_eq!(trained.aim, s.aim + 2);
    let id = s.id;
    let p = c
        .launch(c.incidents.keys().copied().next().unwrap())
        .unwrap();
    let mut r = report(&c, p, true);
    r.encounters = [(crate::catalogue::Card::Borer, 1)].into_iter().collect();
    c.returned_agents(&r);
    c.returned_agents(&r);
    c.debrief(&r).unwrap();
    let after = c
        .roster
        .members()
        .iter()
        .find(|m| m.soldier.id == id)
        .unwrap()
        .soldier;
    assert_eq!(after.aim, trained.aim);
    c.charter_order("screen", id.0).unwrap();
    assert!(c.on_medical_hold(id));
    c.charter_order("treat", id.0).unwrap();
    c.wait().unwrap();
    assert!(c.on_medical_hold(id));
    c.wait().unwrap();
    assert!(!c.on_medical_hold(id));
    assert!(c.roster.ready(c.day()).any(|s| s == after));
}
#[test]
fn samples_expire_unless_preserved_and_orders_are_revalidated() {
    let mut c = signed();
    c.sample("U2");
    c.sample("U6");
    let seal = c
        .study_orders()
        .into_iter()
        .find(|o| o.title.contains("Seep sample") && o.key == "seal")
        .unwrap();
    c.charter_order("seal", seal.subject).unwrap();
    let before = c.clone();
    assert!(c.charter_order("seal", seal.subject).is_err());
    assert_eq!(before, c);
    for _ in 0..8 {
        c.wait().unwrap();
    }
    assert!(c.charter.lab.evidence.contains_key("U6"));
    assert!(!c.charter.lab.evidence.contains_key("U2"));
}
#[test]
fn only_recovered_breaches_change_the_next_deployment() {
    let mut c = signed();
    let p = c
        .launch(c.incidents.keys().copied().next().unwrap())
        .unwrap();
    let state = c.start_operation(p);
    let (pos, _) = state
        .grid()
        .iter()
        .find(|(pos, m)| state.grid().fixture(*pos).is_none() && m.is_some_and(|p| p.blocks()))
        .unwrap();
    let mut r = report(&c, p, true);
    r.gear = Some(crate::battle::GearReport {
        breaches: vec![pos],
        repairs: 4,
        replacements: 2,
        ..Default::default()
    });
    c.debrief(&r).unwrap();
    assert_eq!(c.charter.streets.costs, 10);
    let changed = c.start_operation(p);
    assert!(changed.breaches().contains(&pos));
    assert_ne!(state_hash(&state), state_hash(&changed));
    let job = c
        .district_orders()
        .into_iter()
        .find(|o| o.key == "rebuild")
        .unwrap();
    c.charter_order("rebuild", job.subject).unwrap();
    assert!(!c.start_operation(p).breaches().contains(&pos));
}

#[test]
fn independent_questions_can_be_checked_together_but_cannot_share_a_clue() {
    let mut c = signed();
    let threads = Board::Source.threads();
    let mut links = vec![];
    for t in threads {
        let clue = Clue::Record(t);
        c.file_clue(clue, DistrictId(0), &mut vec![]);
        links.push(Link { clue, thread: t });
    }
    c.test_link(links[0]).unwrap();
    assert!(
        c.test_link(Link {
            clue: links[0].clue,
            thread: threads[1]
        })
        .is_err()
    );
    for &l in &links[1..] {
        c.test_link(l).unwrap();
    }
    assert_eq!(c.link_tests().count(), 5);
    c.wait().unwrap();
    assert!(c.revealed(Board::Source));
    assert_eq!(c.link_tests().count(), 0);
}

#[test]
fn field_certification_removes_hq_bonuses_and_preserves_the_badge() {
    use crate::staff::Profession;
    let mut c = signed();
    c.restore(Room::Quarters).unwrap();
    c.wait().unwrap();
    let employee = c.employ(Profession::Scientist).unwrap();
    assert_eq!(c.employed(employee.profession), 1);
    c.charter_order("transfer", employee.id.0).unwrap();
    assert_eq!(c.employed(employee.profession), 0);
    assert!(c.staff_offer(employee.profession).is_none());
    assert!(c.roster.ready(c.day()).any(|s| s.id == employee.id));
    c.charter_order("recall", employee.id.0).unwrap();
    assert_eq!(c.staff(), [employee]);
    assert!(!c.roster.ready(c.day()).any(|s| s.id == employee.id));
}
#[test]
fn studies_and_workshop_jobs_spend_once_and_sell_only_spares() {
    use crate::equipment::{Belt, Pouch};
    let mut c = signed();
    let item = Item::Belt(Pouch::First, Belt::BreachingCharge);
    c.restore(Room::Workshop).unwrap();
    c.research(Project::HomeCharges).unwrap();
    assert!(c.charter_order("S5", 0).is_err());
    for _ in 0..2 {
        c.wait().unwrap();
    }
    let before = c.supply(item);
    c.charter_order("make", item.code()).unwrap();
    c.wait().unwrap();
    assert_eq!(c.supply(item), before);
    c.wait().unwrap();
    assert_ne!(c.supply(item), before);
    let funds = c.funding();
    c.charter_order("sell", item.code()).unwrap();
    assert_eq!(c.funding(), funds + 12);
    assert_eq!(c.supply(item), before);
}
#[test]
fn register_custody_pays_for_exactly_one_warrant() {
    let mut c = signed();
    assert!(c.charter_order("warrant", 0).is_err());
    finish(&mut c, "ward", true);
    c.charter_order("retain", 0).unwrap();
    finish(&mut c, "warrant", true);
    assert!(c.captives().iter().any(|h| h.owner == Some(PAX)));
    assert!(c.charter_order("warrant", 0).is_err());
}
#[test]
fn all_six_anomaly_paths_feed_the_lab() {
    let mut c = signed();
    c.funding = 5000;
    for room in [Room::Quarters, Room::Laboratory] {
        c.restore(room).unwrap();
        while c.headquarters.busy() {
            c.wait().unwrap();
        }
    }
    for board in Board::ALL {
        solve(&mut c, board);
    }
    for (index, code) in ["U2", "U6", "U13", "U9", "U14", "U15"]
        .into_iter()
        .enumerate()
    {
        c.charter_order("trace", index as u64).unwrap();
        let d = c
            .incidents
            .keys()
            .copied()
            .find(|&d| {
                c.incident(d)
                    .is_some_and(|i| i.graft.is_none() && i.contact.is_none())
            })
            .unwrap();
        let p = c.launch(d).unwrap();
        let state = c.start_operation(p);
        assert_eq!(state.charter_rules() >> 8, index as u16 + 1);
        let r = report(&c, p, true);
        c.debrief(&r).unwrap();
        c.charter_order(code, 0).unwrap();
        c.wait().unwrap();
        c.wait().unwrap();
        assert!(c.has_study(code));
    }
}

#[test]
fn charter_projects_never_duplicate_hq_research() {
    let mut c = signed();
    let orders = c.study_orders();
    assert_eq!(orders.len(), 26);
    for order in orders {
        assert!(Project::from_code(order.key).is_none(), "{}", order.key);
    }
    assert!(!c.has_study("S5"));
    c.research(Project::HomeCharges).unwrap();
    c.wait().unwrap();
    c.wait().unwrap();
    assert!(c.has_study("S5"));
    assert!(c.charter_order("S5", 0).is_err());
}

#[test]
fn overlapping_requests_expire_and_employer_privacy_changes_the_brief() {
    let mut c = signed();
    for f in [PAX, PANORAMA, WATER_MONOPOLY] {
        c.standing.insert(f, FRIENDLY);
    }
    let d = *c.incidents.keys().next().unwrap();
    let base = c.clone().launch(d).unwrap();
    c.charter_order("employer", 0).unwrap();
    assert!(c.charter_order("policy", 0).is_err());
    let exposed = c.clone().launch(d).unwrap();
    assert_eq!(exposed.heat, base.heat + 2);
    c.charter_order("privacy", 0).unwrap();
    for key in ["officers", "records", "mains"] {
        c.charter_order(key, 0).unwrap();
        assert!(c.charter_order(key, 0).is_err());
    }
    let p = c.clone().launch(d).unwrap();
    assert_eq!(p.heat, base.heat);
    assert!(p.aid.officers && p.aid.marked && p.aid.dry);
    c.wait().unwrap();
    assert!(c.charter_order("mains", 0).is_err());
    c.wait().unwrap();
    c.wait().unwrap();
    c.charter_order("mains", 0).unwrap();
}

#[test]
fn infection_outages_and_missing_people_follow_the_report_address() {
    let mut c = signed();
    let p = c.launch(*c.incidents.keys().next().unwrap()).unwrap();
    let mut r = report(&c, p, false);
    r.civilians_taken = 2;
    r.collateral.insert(POWER_UTILITY, 1);
    c.debrief(&r).unwrap();
    let d = p.district;
    let o = c
        .district_orders()
        .into_iter()
        .find(|o| o.key == "respond" && o.subject == u64::from(d.0))
        .unwrap();
    assert!(o.note.contains("2 missing") && o.note.contains("Outage"));
    c.charter_order("respond", o.subject).unwrap();
    let order = c
        .district_orders()
        .into_iter()
        .find(|o| o.key == "cordon")
        .unwrap();
    c.charter_order("cordon", order.subject).unwrap();
    assert!(c.charter_order("cordon", order.subject).is_err());
    assert!(c.district_orders().iter().any(|a| a.key == "respond"
        && a.subject == o.subject
        && a.note.contains("Service normal")));
}

#[test]
fn referrals_and_mentoring_keep_the_instructor_on_record() {
    let mut c = signed();
    let old = c.roster.candidate(c.day()).unwrap();
    c.charter_order("refer", old.id.0).unwrap();
    let tutor = c.roster.ready(c.day()).find(|s| s.id == old.id).unwrap();
    assert!(tutor.aim >= 4);
    let pupil = c.roster.ready(c.day()).next().unwrap().id;
    c.charter_order("train", pupil.0).unwrap();
    c.wait().unwrap();
    assert!(!c.roster.ready(c.day()).any(|s| s.id == pupil));
    c.wait().unwrap();
    assert!(c.roster.ready(c.day()).any(|s| s.id == pupil));
    assert!(
        c.career_orders()
            .iter()
            .any(|a| a.subject == pupil.0 && a.note.contains("taught by"))
    );
}

#[test]
fn only_an_identified_free_worker_is_named_in_the_final_report() {
    use crate::battle::taps::{Encounter, Identification, Lead, Ledger, Passage};
    let mut sighting = Encounter {
        who: Changed::Silva,
        lead: Lead::Okoro,
        identified: None,
        passage: Passage::Departed,
        ledger: Ledger::Archive,
        traced: false,
    };
    assert_eq!(Campaign::free_worker(None), None);
    assert_eq!(Campaign::free_worker(Some(sighting)), None);
    sighting.identified = Some(Identification::Ren);
    assert_eq!(
        Campaign::free_worker(Some(sighting)),
        Some(Changed::Silva.name())
    );
    sighting.passage = Passage::Custody;
    assert_eq!(Campaign::free_worker(Some(sighting)), None);
}
