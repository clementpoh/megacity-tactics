//! Bureau personnel files. Preview and service use one view of the campaign.
use super::*;
use crate::symbols::Ribbon;
use sim::battle::GRAFTED_SHOVE_TILES;
use sim::city::{Distinction, FIRST_RESPONDER_PATIENTS, Helped, VETERAN_RETURNS};
use sim::projects::Project;
use sim::soldiers::{GRAFT_COST, GRAFT_DAYS, RECRUIT_COST};

impl Layout {
    pub(super) fn commendations(&self, p: &mut ChildSpawnerCommands, c: &Campaign, id: SoldierId) {
        let awards = c.commendations(id);
        if awards.is_empty() {
            return;
        }
        p.spawn((
            Node {
                padding: UiRect::all(px(if self.small { 4. } else { 7. })),
                border: UiRect::vertical(px(1)),
                flex_wrap: FlexWrap::Wrap,
                row_gap: px(4),
                ..row(6.)
            },
            BorderColor::all(RULE),
            BackgroundColor(Color::srgb(0.93, 0.88, 0.74)),
        ))
        .with_children(|p| {
            for award in awards {
                let ribbon = Ribbon::from(award.distinction);
                let citation = match award.distinction {
                    Distinction::FirstResponder => {
                        format!("Stabilised {FIRST_RESPONDER_PATIENTS} colleagues")
                    }
                    Distinction::Lifesaver(Helped::Colleague(patient)) => {
                        format!("{} returned safely", patient.name())
                    }
                    Distinction::Lifesaver(Helped::Contact(person)) => {
                        format!("Guided {} out", person.name())
                    }
                    Distinction::Veteran => format!("{VETERAN_RETURNS} safe returns"),
                };
                p.spawn(Node {
                    flex_basis: px(164),
                    flex_grow: 1.,
                    ..row(5.)
                })
                .with_children(|p| {
                    p.spawn(
                        self.symbols
                            .ribbon(ribbon, if self.small { 32. } else { 40. }),
                    );
                    p.spawn(Node {
                        min_width: px(0),
                        ..column(1.)
                    })
                    .with_children(|p| {
                        p.spawn(self.label(ribbon.title(), 15., GREEN, true));
                        p.spawn(self.label(citation, 13., INK, false));
                        p.spawn(self.label(
                            format!("Day {} · {}", award.day, award.site.section()),
                            12.,
                            SEAL,
                            false,
                        ));
                    });
                });
            }
        });
    }

    pub(super) fn offer(
        &self,
        p: &mut ChildSpawnerCommands,
        c: &Campaign,
        applicant: sim::soldiers::Soldier,
        preview: bool,
    ) {
        let id = applicant.id;
        let skill = sim::soldiers::Knack::ALL
            .into_iter()
            .find(|&k| applicant.knacks.has(k));
        let hire = if c.aid_available() {
            p.spawn(self.label(
                format!(
                    "Senate standing {}. The Senate keeps the next victory payment.",
                    sim::pressure::AID_STANDING
                ),
                14.,
                SEAL,
                false,
            ));
            format!("Accept Senate aid · {}", id.name())
        } else {
            format!("Hire {}   /   {RECRUIT_COST}", id.name())
        };
        p.spawn(row(6.)).with_children(|p| {
            if preview {
                p.spawn(self.portraits.agent(id, if self.small { 28. } else { 36. }));
            }
            self.button(p, Action::Recruit, hire);
            if preview {
                self.button(p, Action::Personnel(id), "File");
            }
            if let Some(k) = skill {
                p.spawn(self.icons.icon(k, 20., GREEN));
                p.spawn(self.label(k.name(), 14., GREEN, true));
            }
        });
        if !preview && let Some(k) = skill {
            p.spawn(self.label(discovery::description(k).1, 14., INK, false));
        }
    }

    /// Muscle grafts (research H6): what they do, and the operation if this agent can have it.
    fn grafts(&self, p: &mut ChildSpawnerCommands, city: &CityLayer, id: SoldierId, has: bool) {
        let c = &city.campaign;
        if !has && !c.researched(Project::MuscleGrafts) {
            return;
        }
        let gives = format!(
            "Plate and a carried person do not slow them. Shoves push {GRAFTED_SHOVE_TILES} tiles."
        );
        rule(p);
        if has {
            let text = format!("Muscle grafts · {gives}");
            p.spawn(self.label(text, 15., GREEN, true));
            return;
        }
        p.spawn(self.label(format!("{gives} For good."), 14., INK, false));
        let quote = format!(
            "Muscle grafts · {GRAFT_COST} funds · off duty {}",
            days_text(GRAFT_DAYS)
        );
        match city.refusal.or(c.can_graft(id).err()) {
            None => self.button(p, Action::Graft(id), quote),
            Some(e) => {
                p.spawn(self.label(format!("{quote} · {}", explain(e)), 14., SEAL, true));
            }
        }
    }

    pub(in crate::city::hud) fn personnel(
        &self,
        commands: &mut Commands,
        city: &CityLayer,
        id: SoldierId,
    ) -> bool {
        let c = &city.campaign;
        let roster = c.roster();
        let member = roster.members().iter().find(|m| m.soldier.id == id);
        let Some(s) = member
            .map(|m| m.soldier)
            .or_else(|| roster.candidate(c.day()).filter(|s| s.id == id))
        else {
            return false;
        };
        let bio = roster.biography(id);
        let job = bio.career;
        let status = match member {
            None => "APPLICATION".to_owned(),
            Some(m) if m.ready_day > c.day() => format!("RECOVERY UNTIL DAY {}", m.ready_day),
            Some(_) => "FIELD STAFF".to_owned(),
        };
        let address = bio.home().map_or_else(
            || "Daymark".to_string(),
            |home| {
                let ward = c.district(home.district()).map_or("Daymark", |d| d.name);
                format!("{}    /    {ward}", home.name())
            },
        );
        let width = (self.size.x - self.margin * 2.).min(620.);
        commands
            .spawn((
                CityPanel,
                BlocksMap,
                GlobalZIndex(10),
                Node {
                    position_type: PositionType::Absolute,
                    top: px(self.margin),
                    left: px((self.size.x - width) * 0.5),
                    width: px(width),
                    padding: UiRect::all(px(if self.small { 12. } else { 22. })),
                    border: UiRect::top(px(6)),
                    ..column(if self.small { 5. } else { 9. })
                },
                BorderColor::all(GREEN),
                BackgroundColor(STOCK),
            ))
            .with_children(|p| {
                p.spawn(row(8.)).with_children(|p| {
                    self.button(p, Action::Roster, "Roster");
                    self.button(p, Action::Previous, "‹ Prev");
                    self.button(p, Action::Next, "Next ›");
                    if member.is_some() {
                        self.button(p, Action::History(id, 0), "Service record");
                        self.button(p, Action::Loadout(id), "Equipment");
                    }
                });
                p.spawn(row(14.)).with_children(|p| {
                    p.spawn(self.portraits.agent(id, if self.small { 68. } else { 88. }));
                    p.spawn(column(4.)).with_children(|p| {
                        let vigil = Some(Mark::Crest(Crest::Vigil));
                        self.noted(
                            p,
                            vigil,
                            format!(
                                "{status}    /    FILE {}    ·    Day {}",
                                id.file_number(),
                                c.day()
                            ),
                            14.,
                            GREEN,
                            true,
                        );
                        p.spawn(self.label(
                            format!("{} {}    ·    {}", id.given_name(), bio.surname, bio.age),
                            25.,
                            INK,
                            true,
                        ));
                        self.noted(
                            p,
                            Mark::employer(job.employer),
                            format!(
                                "{}    /    {} years at {}",
                                job.occupation,
                                bio.years,
                                job.employer.name()
                            ),
                            18.,
                            GREEN,
                            true,
                        );
                    });
                });
                if member.is_some() {
                    self.commendations(p, c, id);
                }
                p.spawn(self.label(
                    format!(
                        "{}    ·    {}    /    {}",
                        job.training,
                        bio.contact,
                        c.reference(id).name()
                    ),
                    15.,
                    INK,
                    false,
                ));
                p.spawn(self.label(
                    format!("“{} {}”", job.recollection, job.motive),
                    17.,
                    INK,
                    false,
                ));
                rule(p);
                p.spawn(self.label(address, 16., GREEN, true));
                p.spawn(self.label(
                    format!("{} {}", bio.household, bio.interest),
                    16.,
                    INK,
                    false,
                ));
                let friend = c.friend(id);
                self.noted(
                    p,
                    Mark::employer(friend.workplace),
                    format!(
                        "{}    /    {}    ·    {} at {}",
                        friend.relationship,
                        friend.name(),
                        friend.occupation,
                        friend.workplace.name()
                    ),
                    15.,
                    GREEN,
                    true,
                );
                let [first, second] = bio.values;
                p.spawn(self.label(
                    format!(
                        "{}    ·    Values {first} and {second}. {}",
                        bio.temperament,
                        bio.flaw.unwrap_or_default()
                    ),
                    15.,
                    INK,
                    false,
                ));
                rule(p);
                p.spawn(row(18.)).with_children(|p| {
                    for (symbol, name, value) in [
                        (Symbol::Aim, "Aim", s.aim),
                        (Symbol::Reflex, "Reflex", s.reflex),
                        (Symbol::Toughness, "Toughness", s.toughness),
                    ] {
                        self.tally(p, symbol, format!("{name} +{value}"), 17., GREEN, true);
                    }
                });
                p.spawn(row(18.)).with_children(|p| {
                    for (symbol, name, value) in [
                        (Symbol::Strength, "Strength", bio.strength),
                        (Symbol::Resolve, "Resolve", bio.resolve),
                    ] {
                        self.tally(p, symbol, format!("{name} +{value}"), 15., INK, false);
                    }
                    p.spawn(self.label("No field effect yet", 15., INK, false));
                });
                if member.is_some() {
                    if s.knacks.uncanny_cap() > sim::soldiers::UNCANNY_CAP {
                        let e = s.endurance;
                        let next = match e.training() {
                            Some((name, earned, goal)) => {
                                let cost = catalogue::ap(e.required_units());
                                format!("{name} {earned}/{goal} · Spend at least {cost} in one turn and return")
                            }
                            None => "Conditioning complete".to_owned(),
                        };
                        p.spawn(self.label(
                            format!("{} AP max · +{}/turn · {next}", e.cap(), e.recovery()),
                            14.,
                            GREEN,
                            true,
                        ));
                    }
                    self.grafts(p, city, id, s.grafted);
                }
                if member.is_none() {
                    let funding = format!("Funding {}    ·    Available immediately", c.funding());
                    self.tally(p, Symbol::Funds, funding, 15., SEAL, true);
                    self.offer(p, c, s, false);
                    if let Some(error) = city.refusal {
                        p.spawn(self.label(explain(error), 14., SEAL, true));
                    }
                }
            });
        true
    }
}
