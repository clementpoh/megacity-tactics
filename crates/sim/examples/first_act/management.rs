//! A player who checks the boards, invests in people early and acts on findings.
//! All actions go through the same campaign orders as the UI.
use super::*;
use sim::{
    boards::Board,
    city::{Fate, Goal, Link, Payment, StatementUse},
    equipment::{Armour, Item, MainWeapon, Secondary},
    headquarters::Order,
    outposts::Outpost,
    projects::Project,
    sites::Building,
    staff::Profession,
};

#[derive(Default)]
pub(super) struct Day {
    pub captures: usize,
    pub questions: usize,
    pub statements: usize,
    pub trades: usize,
    pub issued: usize,
    pub attacks: usize,
    pub defences: usize,
    pub yielded: usize,
    pub evictions: usize,
    pub upkeep: i32,
    case_net: i32,
    replacements: i32,
    signings: i32,
    construction: i32,
    studies: i32,
    projects_paid: i32,
    deposits: i32,
    pub payments: i32,
    pub grants: i32,
    pub other_income: i32,
    pub disclosure: i32,
    pub claims: i32,
    pub cuts: i32,
    therapy_unfunded: bool,
    pub switched: bool,
    pub standing: i32,
    // Available cash when the crew can start the original lab. Blank on other days.
    lab_budget: Option<i32>,
}

impl Day {
    // Morning orders can change the balance even on days without a mission.
    pub fn morning(&self) -> i32 {
        self.case_net
            - self.replacements
            - self.signings
            - self.construction
            - self.studies
            - self.projects_paid
            - self.deposits
    }

    pub fn settlement(&self) -> i64 {
        i64::from(self.payments) + i64::from(self.grants) + i64::from(self.other_income)
            - i64::from(self.disclosure)
            - i64::from(self.claims)
            - i64::from(self.cuts)
            - i64::from(self.upkeep)
    }

    pub fn columns(&self, c: &Campaign, mode: Mode) -> String {
        let boards = Board::ALL.into_iter().filter(|&b| c.revealed(b)).count();
        let projects = Project::ALL
            .into_iter()
            .filter(|&p| c.researched(p))
            .count();
        let ward = c.opening_file().and_then(|file| file.ward);
        let stable = c.linked_patient().is_some_and(|id| {
            c.patient_care(id)
                == Some(sim::city::PatientCare::Isolation(
                    sim::city::Suppression::Stable,
                ))
        });
        let cash = [
            self.case_net,
            self.replacements,
            self.signings,
            self.construction,
            self.studies,
            self.projects_paid,
            self.deposits,
            self.payments,
            self.grants,
            self.other_income,
            self.disclosure,
            self.claims,
            self.cuts,
            i32::from(self.therapy_unfunded),
            i32::from(mode == Mode::PublishIfShort),
            i32::from(self.switched),
        ]
        .map(|n| n.to_string())
        .join(",");
        format!(
            "{boards},{projects},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{cash}",
            c.staff().len(),
            c.leases().count(),
            self.trades,
            self.captures,
            self.questions,
            self.statements,
            self.issued,
            self.attacks,
            self.defences,
            self.yielded,
            self.evictions,
            self.upkeep,
            self.standing,
            usize::from(matches!(c.screening(), Research::Complete(_))),
            usize::from(ward.is_some()),
            usize::from(ward.is_some_and(|r| r.ward.checked)),
            usize::from(ward.is_some_and(|r| r.ward.transfer)),
            ward.map_or(0, |r| r.recovered()),
            usize::from(stable),
            usize::from(c.headquarters().status(Room::Laboratory, c.day()) == RoomStatus::Open),
            Room::Laboratory.price(),
            usize::from(mode == Mode::LabFirst),
            self.lab_budget
                .map_or_else(String::new, |cash| cash.to_string()),
        )
    }
}

pub(super) fn office(c: &mut Campaign, day: &mut Day, mode: Mode) -> Result<(), String> {
    let start = c.funding();
    if c.raid_today().is_some() {
        if c.roster().lineup(c.day()).is_some() {
            return Ok(());
        }
        accepted(c.stand_aside())?;
        day.yielded = 1;
    }
    // Hold a captive long enough for questioning if there is space.
    for held in c.captives().to_vec() {
        let (used, places) = c.containment();
        if used > places || c.day().saturating_sub(held.day) >= 5 {
            let fates = c.fates(held.id);
            let fate = if fates.contains(&Fate::Ransom) {
                Fate::Ransom
            } else {
                Fate::PutDown
            };
            accepted(c.settle_captive(held.id, fate))?;
        } else if c.can_question(held.id).is_ok() {
            accepted(c.question(held.id))?;
            day.questions += 1;
        }
    }
    for s in c.statements().to_vec() {
        let options = c.statement_uses(s.id);
        let preferred = if c.funding() < 0 {
            StatementUse::Silence
        } else {
            StatementUse::Share
        };
        if let Some(how) = options
            .iter()
            .copied()
            .find(|&u| u == preferred)
            .or_else(|| options.first().copied())
        {
            accepted(c.use_statement(s.id, how))?;
            day.statements += 1;
        }
    }
    // Perfect deductions measure availability, not player comprehension.
    if let Some(link) = c
        .evidence()
        .into_iter()
        .filter_map(|(clue, _)| {
            Some(Link {
                clue,
                thread: clue.answers()?,
            })
        })
        .find(|&l| c.can_test(l).is_ok())
    {
        accepted(c.test_link(link))?;
    }
    for finding in c.findings().collect::<Vec<_>>() {
        if c.traded(finding) {
            continue;
        }
        if let Some(buyer) = c.takers(finding).into_iter().max_by_key(|&f| c.standing(f)) {
            let price = if c.funding() >= RECRUIT_COST && finding.fee().is_some() {
                Payment::Licence
            } else {
                Payment::Funds
            };
            accepted(c.share(finding, buyer, price))?;
            day.trades += 1;
        }
    }
    day.case_net = c.funding() - start;
    let before = c.funding();
    super::recruit(c)?;
    day.replacements = before - c.funding();
    // Replacements still come first. Protect the lab price from optional
    // spending until construction starts, then release the reserve.
    let reserve = |c: &Campaign| {
        if mode == Mode::LabFirst
            && matches!(
                c.headquarters().status(Room::Laboratory, c.day()),
                RoomStatus::Available | RoomStatus::Sealed(_)
            )
        {
            RECRUIT_COST.max(Room::Laboratory.price())
        } else {
            RECRUIT_COST
        }
    };
    let before = c.funding();
    if c.staff().is_empty() {
        let p = Profession::Scientist;
        if c.can_employ(p).is_ok() && c.funding() >= reserve(c) + p.fee() {
            accepted(c.employ(p))?;
        }
    }
    day.signings = before - c.funding();
    let before = c.funding();
    if c.headquarters().project().is_none() {
        let rooms = [
            Room::Quarters,
            Room::Laboratory,
            Room::Workshop,
            Room::Containment,
        ];
        if let Some(room) = rooms.into_iter().find(|&r| {
            matches!(
                c.headquarters().status(r, c.day()),
                RoomStatus::Available | RoomStatus::Wrecked
            )
        }) {
            if room == Room::Laboratory && !c.headquarters().wrecked(room) {
                day.lab_budget = Some(c.funding());
            }
            if c.funding() >= c.headquarters().price(Order::Restore(room)) {
                accepted(c.restore(room))?;
            }
        }
    }
    day.construction = before - c.funding();
    let before = c.funding();
    let reserve = reserve(c);
    super::studies(c)?;
    if matches!(c.assessment(), Research::Complete(_))
        && matches!(c.screening(), Research::Recovered(_))
        && c.funding() >= STUDY_COST
        && c.headquarters().status(Room::Laboratory, c.day()) == RoomStatus::Open
    {
        accepted(c.screen_patients())?;
    }
    match c.can_suppress_link() {
        Ok(()) => accepted(c.suppress_link())?,
        Err(CityError::InsufficientFunds) => day.therapy_unfunded = true,
        Err(_) => {}
    }
    day.studies = before - c.funding();
    let before = c.funding();
    for p in [Project::Signals, Project::Composites]
        .into_iter()
        .chain(Project::ALL)
    {
        if c.can_research(p).is_ok() && c.funding() >= c.project_cost(p) + reserve {
            accepted(c.research(p))?;
        }
    }
    day.projects_paid = before - c.funding();
    let before = c.funding();
    for o in [Outpost::Clinic, Outpost::Workshop] {
        if c.staff().is_empty() || c.leases().next().is_some() {
            break;
        }
        if c.can_lease(o).is_ok() && c.funding() >= reserve + c.deposit(o) {
            accepted(c.lease(o))?;
        }
    }
    day.deposits = before - c.funding();
    let ids: Vec<_> = c
        .roster()
        .members()
        .iter()
        .map(|m| (m.soldier.id, m.loadout))
        .collect();
    for (id, loadout) in ids {
        if !loadout.carries(Item::Secondary(Secondary::Baton)) {
            accepted(c.equip(id, Item::Secondary(Secondary::Baton)))?;
        }
        for choices in [
            &[
                Item::Armour(Armour::BulwarkPlate),
                Item::Armour(Armour::SealedSuit),
                Item::Armour(Armour::Plate),
                Item::Armour(Armour::Composite),
            ][..],
            &[
                Item::Main(MainWeapon::CellCarbine),
                Item::Main(MainWeapon::MarksmanRifle),
            ][..],
        ] {
            for &item in choices {
                if loadout.carries(item) {
                    break;
                }
                if c.equip(id, item).is_ok() {
                    day.issued += 1;
                    break;
                }
            }
        }
    }
    Ok(())
}

pub(super) fn raid(c: &mut Campaign, day: &mut Day) -> Result<Option<MissionPlan>, String> {
    if c.raid_today().is_some() {
        day.defences = 1;
        return accepted(c.launch(sim::sites::Location::OFFICE.building().district())).map(Some);
    }
    if !c.day().is_multiple_of(14) {
        return Ok(None);
    }
    let goal = if c.day().is_multiple_of(28) {
        Goal::Evidence
    } else {
        Goal::Gear
    };
    if let Some(site) = Building::all().find(|&site| c.can_raid(site, goal).is_ok())
        && let Some(lineup) = c.roster().lineup(c.day())
    {
        day.attacks = 1;
        let ids: Vec<_> = lineup.members().map(|s| s.id).collect();
        return accepted(c.raid(site, goal, &ids)).map(Some);
    }
    Ok(None)
}
