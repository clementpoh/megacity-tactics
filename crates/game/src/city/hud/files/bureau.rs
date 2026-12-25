//! The Bureau's payroll (ADR 0048) and the rooms it leases (ADR 0017): two pages behind one
//! button on the ledger.
use super::*;
use sim::{
    city::HOSTILE,
    outposts::{LEASE_LIMIT, NEARBY_DAYS, Outpost, PATIENT_SECRECY},
    projects::Project,
    soldiers::SoldierId,
    staff::{CAREFUL_WORK, Employee, Profession},
};

/// People to a page, so that a full house still fits a small window.
pub(in crate::city) const STAFF_PAGE: usize = 3;

pub(in crate::city) fn job(profession: Profession) -> &'static str {
    match profession {
        Profession::Engineer => "Engineer",
        Profession::Scientist => "Scientist",
        Profession::Medic => "Medic",
    }
}

/// What one of them does for the Bureau.
fn work(profession: Profession) -> String {
    match profession {
        Profession::Engineer => {
            "Our own work and copied gear take a day less, but never under a day".into()
        }
        Profession::Scientist => format!(
            "Studies and new technology take a day less. Laboratory work spreads {CAREFUL_WORK} less"
        ),
        Profession::Medic => "One wounded agent from each case is back a day sooner".into(),
    }
}

pub(in crate::city) fn premises(outpost: Outpost) -> &'static str {
    match outpost {
        Outpost::Annex => "University annex",
        Outpost::Workshop => "Caisson workshop",
        Outpost::Clinic => "Amarant clinic",
    }
}

fn purpose(outpost: Outpost) -> &'static str {
    match outpost {
        Outpost::Annex => {
            "A second bench for our own work and new technology. No Laboratory needed"
        }
        Outpost::Workshop => "A second bench for our own work and copied gear. No Workshop needed",
        Outpost::Clinic => "Every wounded agent is back a day sooner",
    }
}

/// What the landlord gets out of it.
fn price_of_help(outpost: Outpost, names: &FactionNames) -> String {
    let landlord = names.name(outpost.landlord());
    match outpost {
        Outpost::Annex | Outpost::Workshop => {
            format!("{landlord} reads whatever we finish there")
        }
        Outpost::Clinic => {
            format!("{landlord} keeps notes: secrecy −{PATIENT_SECRECY} for each patient")
        }
    }
}

pub(in crate::city) fn full_name(c: &Campaign, id: SoldierId) -> String {
    format!("{} {}", id.name(), c.staff_file(id).surname)
}

impl Layout {
    /// The heading both pages share, with the way to the other one.
    fn bureau_heading(&self, p: &mut ChildSpawnerCommands, c: &Campaign, staff: bool) {
        p.spawn(row(8.)).with_children(|p| {
            p.spawn(Node {
                flex_grow: 1.,
                ..default()
            })
            .with_children(|p| {
                let (symbol, title) = if staff {
                    (Symbol::QuartersRoom, "STAFF")
                } else {
                    (Symbol::BriefingRoom, "OUTPOSTS")
                };
                self.tally(p, symbol, title, 18., GREEN, true);
            });
            self.control(p, Action::Wait, "Wait a day", None);
            if staff {
                self.button(p, Action::Outposts, "Outposts");
            } else {
                self.button(p, Action::Staff, "Staff");
            }
            self.button(p, Action::Back, "Ledger");
        });
        let (payday, bill) = c.payday();
        let bill = if bill == 0 {
            "Nothing due".into()
        } else {
            format!("Wages and rent on day {payday}: {bill}")
        };
        p.spawn(self.label(
            format!(
                "Day {}    ·    {} funds    ·    {bill}",
                c.day(),
                c.funding()
            ),
            15.,
            INK,
            true,
        ));
        rule(p);
    }

    /// A picture, words that take the space left, and a button or a reason at the end.
    fn entry(
        &self,
        p: &mut ChildSpawnerCommands,
        mark: Option<Mark>,
        words: impl FnOnce(&mut ChildSpawnerCommands),
        end: impl FnOnce(&mut ChildSpawnerCommands),
    ) {
        p.spawn(row(12.)).with_children(|p| {
            if let Some(mark) = mark {
                let tint = if matches!(mark, Mark::Crest(_)) {
                    WHITE
                } else {
                    GREEN
                };
                self.mark(p, mark, if self.small { 28. } else { 34. }, tint);
            }
            p.spawn(Node {
                flex_grow: 1.,
                flex_basis: px(0),
                ..column(1.)
            })
            .with_children(words);
            p.spawn(Node {
                flex_shrink: 0.,
                align_items: AlignItems::End,
                ..column(2.)
            })
            .with_children(end);
        });
    }

    pub(in crate::city::hud) fn staff(
        &self,
        commands: &mut Commands,
        city: &CityLayer,
        page: usize,
    ) {
        let c = &city.campaign;
        let all = c.staff();
        let pages = all.len().div_ceil(STAFF_PAGE).max(1);
        let page = page.min(pages - 1);
        self.wide_sheet(commands, 820., |p| {
            self.bureau_heading(p, c, true);
            let posts = match c.posts() {
                0 => "Restore Quarters to make room for staff.".into(),
                n => format!("{} of {n} posts filled", all.len()),
            };
            p.spawn(row(8.)).with_children(|p| {
                p.spawn(Node {
                    flex_grow: 1.,
                    ..default()
                })
                .with_children(|p| {
                    p.spawn(self.label(posts, 15., GREEN, true));
                });
                if pages > 1 {
                    self.button(p, Action::Previous, "‹");
                    p.spawn(self.label(format!("{} of {pages}", page + 1), 14., INK, true));
                    self.button(p, Action::Next, "›");
                }
            });
            for &employee in all.iter().skip(page * STAFF_PAGE).take(STAFF_PAGE) {
                self.person(p, c, employee, |p| {
                    let pay = format!("{} a week", employee.profession.weekly_pay());
                    p.spawn(self.label(pay, 14., INK, true));
                    self.button(p, Action::LetGo(employee.id), "Let go");
                });
            }
            if !c.fallen_staff().is_empty() {
                let names = c.fallen_staff().iter().map(|e| full_name(c, e.id));
                let names = names.collect::<Vec<_>>().join(", ");
                p.spawn(self.label(format!("Killed in the office: {names}"), 14., SEAL, true));
            }
            rule(p);
            let next = days_text(c.next_offers());
            let heading = format!("APPLICANTS    ·    Others apply in {next}");
            p.spawn(self.label(heading, 14., GREEN, true));
            for profession in Profession::ALL {
                let Some(offer) = c.staff_offer(profession) else {
                    let none = format!("{}    ·    Nobody else is applying yet", job(profession));
                    p.spawn(self.label(none, 14., INK, false));
                    continue;
                };
                self.person(p, c, offer, |p| {
                    let terms = format!(
                        "{} funds, then {} a week",
                        profession.fee(),
                        profession.weekly_pay()
                    );
                    p.spawn(self.label(terms, 14., INK, true));
                    match c.can_employ(profession) {
                        Ok(_) => self.button(p, Action::Employ(profession), "Hire"),
                        Err(refusal) => {
                            p.spawn(self.label(explain(refusal), 14., SEAL, false));
                        }
                    }
                });
            }
            rule(p);
            let note = city.refusal.map_or(
                "Field agents are not on this payroll. Work already under way keeps its date when someone joins or leaves.",
                explain,
            );
            p.spawn(self.label(note, 14., INK, false));
        });
    }

    fn person(
        &self,
        p: &mut ChildSpawnerCommands,
        c: &Campaign,
        employee: Employee,
        end: impl FnOnce(&mut ChildSpawnerCommands),
    ) {
        let bio = c.staff_file(employee.id);
        let symbol = match employee.profession {
            Profession::Engineer => Symbol::WorkshopRoom,
            Profession::Scientist => Symbol::LaboratoryRoom,
            Profession::Medic => Symbol::InfirmaryRoom,
        };
        self.entry(
            p,
            Some(Mark::Symbol(symbol)),
            |p| {
                let title = format!(
                    "{}, {}    ·    {}",
                    full_name(c, employee.id),
                    bio.age,
                    bio.career.occupation
                );
                p.spawn(self.label(title, 16., INK, true));
                match c.staff_rest(employee.id) {
                    Some(days) => {
                        let away = format!("Wounded in the raid. Back in {}", days_text(days));
                        p.spawn(self.label(away, 14., SEAL, true));
                    }
                    None => {
                        p.spawn(self.label(work(employee.profession), 14., INK, false));
                    }
                }
                if !self.small {
                    let quote = format!("“{}”", bio.career.motive);
                    p.spawn(self.label(quote, 13., GREEN, false));
                }
            },
            end,
        );
    }

    pub(in crate::city::hud) fn outposts(
        &self,
        commands: &mut Commands,
        city: &CityLayer,
        names: &FactionNames,
    ) {
        let c = &city.campaign;
        self.wide_sheet(commands, 820., |p| {
            self.bureau_heading(p, c, false);
            let used = c.leases().count();
            p.spawn(self.label(
                format!("{used} of {LEASE_LIMIT} leases signed"),
                15.,
                GREEN,
                true,
            ));
            for outpost in Outpost::ALL {
                rule(p);
                self.outpost(p, c, names, outpost);
            }
            rule(p);
            let note = city.refusal.map_or_else(
                || format!(
                    "A landlord takes the room back, and any work in it, when standing falls to {}. Rent that leaves us in debt costs standing.",
                    signed(HOSTILE)
                ),
                |e| explain(e).into(),
            );
            p.spawn(self.label(note, 14., INK, false));
        });
    }

    fn outpost(
        &self,
        p: &mut ChildSpawnerCommands,
        c: &Campaign,
        names: &FactionNames,
        outpost: Outpost,
    ) {
        let landlord = outpost.landlord();
        self.entry(
            p,
            Mark::of(landlord),
            |p| {
                let district = c
                    .district(outpost.district())
                    .map_or("the city", |d| d.name);
                p.spawn(self.label(
                    format!("{}    ·    {district}", premises(outpost)),
                    17.,
                    INK,
                    true,
                ));
                p.spawn(self.label(purpose(outpost), 14., INK, false));
                p.spawn(self.label(
                    format!(
                        "New cases in {district} wait {} longer",
                        days_text(NEARBY_DAYS)
                    ),
                    14.,
                    INK,
                    false,
                ));
                p.spawn(self.label(price_of_help(outpost, names), 14., SEAL, false));
                if let Some(project) = c.outpost_work(outpost)
                    && let sim::city::ProjectStatus::Working(days) = c.project(project)
                {
                    let line = format!("{} · {} left", research::name(project), days_text(days));
                    p.spawn(self.label(line, 14., GREEN, true));
                }
            },
            |p| {
                let standing = c.standing(landlord);
                let tone = if standing < 0 { SEAL } else { INK };
                let line = format!("Standing {}", signed(standing));
                self.tally(p, Symbol::Standing, line, 14., tone, true);
                if c.leased(outpost) {
                    let rent = format!("{} a week", c.weekly_rent(outpost));
                    p.spawn(self.label(rent, 14., INK, true));
                    if c.on_notice(outpost) {
                        p.spawn(self.label("The lease is in danger", 14., SEAL, true));
                    }
                    if c.outpost_work(outpost).is_none() {
                        self.button(p, Action::EndLease(outpost), "Give it up");
                    }
                    return;
                }
                let terms = format!(
                    "{} funds, then {} a week",
                    c.deposit(outpost),
                    c.weekly_rent(outpost)
                );
                p.spawn(self.label(terms, 14., INK, true));
                match c.can_lease(outpost) {
                    Ok(()) => self.button(p, Action::Lease(outpost), "Lease"),
                    Err(refusal) => {
                        p.spawn(self.label(explain(refusal), 14., SEAL, false));
                    }
                }
            },
        );
    }
}

/// Who reads the results if a project starts today, when it would be done in a leased room.
pub(super) fn reader(c: &Campaign, names: &FactionNames, project: Project) -> Option<String> {
    let Ok(sim::city::Bench::Leased(outpost)) = c.bench(project) else {
        return None;
    };
    let landlord = outpost.landlord();
    let minds = match sim::city::Knowledge::Project(project).owner() {
        Some(owner) if owner == landlord => " and sees its own design copied".into(),
        Some(owner) => format!(" and {} will mind", names.name(owner)),
        None => String::new(),
    };
    let cost = if minds.is_empty() {
        String::new()
    } else {
        format!(". Standing {}", signed(sim::city::EXPOSED_OWNER_STANDING))
    };
    Some(format!(
        "Done at the {}, so {} reads the result{minds}{cost}",
        premises(outpost),
        names.name(landlord)
    ))
}
