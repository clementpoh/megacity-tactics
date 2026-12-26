//! Review is presentation state. Dispatch resolves the chosen IDs in Campaign.
use super::*;
use sim::{
    city::{Disposition, Helped, ServiceEvent},
    soldiers::FIELD_SIZE,
};

fn recognition(helper: SoldierId, helped: Helped) -> String {
    match helped {
        Helped::Colleague(patient) => format!("{} stabilised {}", helper.name(), patient.name()),
        Helped::Contact(person) => {
            format!("{} directed {} to safety", helper.name(), person.name())
        }
    }
}

impl Layout {
    pub(super) fn sheet(
        &self,
        commands: &mut Commands,
        build: impl FnOnce(&mut ChildSpawnerCommands),
    ) {
        self.wide_sheet(commands, 630., build);
    }

    pub(super) fn wide_sheet(
        &self,
        commands: &mut Commands,
        width: f32,
        build: impl FnOnce(&mut ChildSpawnerCommands),
    ) {
        let width = (self.size.x - self.margin * 2.).min(width);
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
                    padding: UiRect::all(px(if self.small { 12. } else { 20. })),
                    border: UiRect::top(px(6)),
                    ..column(if self.small { 4. } else { 8. })
                },
                BorderColor::all(GREEN),
                BackgroundColor(STOCK),
            ))
            .with_children(build);
    }

    pub(in crate::city::hud) fn squad(
        &self,
        commands: &mut Commands,
        city: &CityLayer,
        names: &FactionNames,
        errand: Errand,
        squad: &[SoldierId],
    ) {
        let c = &city.campaign;
        let index = match errand {
            Errand::Case(index) => index,
            Errand::Raid(site, goal) => {
                self.sheet(commands, |p| {
                    self.raid_brief(p, c, names, site, goal);
                    self.field_team(p, c, squad, None);
                });
                return;
            }
        };
        let Some(case) = c.districts().get(index).and_then(|d| c.incident(d.id)) else {
            return;
        };
        self.sheet(commands, |p| {
            self.tally(
                p,
                match case.graft {
                    Some(sim::city::Graft::Bulwark) => Symbol::Bulwark,
                    Some(sim::city::Graft::Vatborn) => Symbol::Vatborn,
                    None => Symbol::contract(case.task),
                },
                format!(
                    "DISPATCH    /    {}    ·    {} left",
                    if case.early_ward.is_some() {
                        "The Early Ward"
                    } else if case.third_shift.is_some() {
                        "Below · The Third Shift"
                    } else if case.two_taps.is_some() {
                        "Two Taps"
                    } else if case.graft == Some(sim::city::Graft::Bulwark) {
                        "Bulwark breach"
                    } else {
                        case.task.name()
                    },
                    days_text(case.days_left)
                ),
                15.,
                GREEN,
                true,
            );
            p.spawn(self.label(case.location.title(), 22., INK, true));
            self.case_politics(p, c, names, case.location);
            let bonus = c.board_standing(case.task,case.stance,Outcome::SquadWon);
            if bonus > 0 {
                p.spawn(self.label(format!("Requested {} · Win for +{bonus} extra host standing",case.task.name()),15.,GREEN,true));
            }
            if let Some(person) = case.early_ward {
                p.spawn(self.label(crate::battle_view::early_ward::briefing(person),16.,SEAL,true));
                p.spawn(self.label("Check the door log for a faster screening. The gold desk hands patients to the hospital.",15.,INK,false));
            } else if let Some(brief) = case.third_shift {
                p.spawn(self.label(
                    "Rescue P. Das at B42. Preserve the master roll if you can.",
                    16.,
                    SEAL,
                    true,
                ));
                p.spawn(self.label(crate::battle_view::shift::briefing(c.changed(), brief), 15., INK, false));
            } else if let Some(lead) = case.two_taps {
                p.spawn(self.label(passage_brief(c.changed(), lead), 15., GREEN, true));
                p.spawn(self.label(
                    "Evacuate three. Check the north lift, follow the signal or secure the ledger.",
                    15.,
                    INK,
                    false,
                ));
            } else if case.graft == Some(sim::city::Graft::Bulwark) {
                p.spawn(self.label(
                    "Clear the packing bay. Amarant listed the Bulwark as guard equipment.",
                    16.,
                    SEAL,
                    true,
                ));
                p.spawn(self.label(bulwark_brief(c), 15., GREEN, true));
            } else if let Some(contact) = case.contact {
                let name = contact.agent.name();
                p.spawn(self.label(
                    format!(
                        "Get {} out. Listed as {}’s {}.",
                        contact.name(),
                        name,
                        contact.relationship.to_lowercase()
                    ),
                    17.,
                    SEAL,
                    true,
                ));
                if contact.connection == sim::city::Connection::InspectionCrew {
                    p.spawn(self.label(
                        if c.changed() == sim::city::Changed::Tomas {
                            "The meal slip puts Okoro here after sign-out. Tomas is still missing."
                        } else {
                            "The meal slip puts Okoro here after sign-out. Four more are missing."
                        },
                        15.,
                        GREEN,
                        true,
                    ));
                } else if case.location.area() == Area::Tunnels {
                    let hint = if squad.contains(&contact.agent) {
                        format!("{name}  /  “I know the service lift. I’ll mark it on your map.”")
                    } else {
                        format!("{name} knows the service lift. Any squad can take the stairs.")
                    };
                    p.spawn(self.label(hint, 15., GREEN, true));
                } else {
                    p.spawn(self.label(
                        format!(
                            "{} · {}. Any squad can answer the call.",
                            contact.name(),
                            contact.occupation
                        ),
                        15.,
                        GREEN,
                        false,
                    ));
                }
                if let Some(offer) = c.volunteer(contact) {
                    let site = offer.site.building().name();
                    let reason = match offer.helped {
                        Helped::Colleague(_) => format!("patched me up at {site}"),
                        Helped::Contact(person) => {
                            format!("helped {} get out of {site}", person.name())
                        }
                    };
                    p.spawn(row(8.)).with_children(|p| {
                        p.spawn(
                            self.portraits
                                .agent(offer.agent, if self.small { 24. } else { 32. }),
                        );
                        p.spawn(self.label(
                            format!(
                                "{}  /  “{name} {reason}. I’d like to go.”",
                                offer.agent.name()
                            ),
                            15.,
                            GREEN,
                            true,
                        ));
                    });
                }
            } else {
                p.spawn(self.label(
                    if case.graft == Some(sim::city::Graft::Vatborn) {
                        "Vatborn escape · Clear the wing to recover the body."
                    } else {
                        case.task.brief()
                    },
                    16.,
                    SEAL,
                    true,
                ));
            }
            self.field_team(p, c, squad, case.contact.map(|contact| contact.agent));
        });
    }

    /// Who goes, in deployment order, and the buttons below. `friend` knows the person to
    /// be rescued.
    fn field_team(
        &self,
        p: &mut ChildSpawnerCommands,
        c: &Campaign,
        squad: &[SoldierId],
        friend: Option<SoldierId>,
    ) {
        rule(p);
        let hint = if squad.len() == FIELD_SIZE {
            "Remove an agent to keep them in reserve."
        } else {
            "Add ready agents in deployment order."
        };
        p.spawn(self.label(
            format!("FIELD TEAM    {}/{FIELD_SIZE}    ·    {hint}", squad.len()),
            14.,
            GREEN,
            true,
        ));
        let face = if self.small { 30. } else { 42. };
        // Share tracks across the roster so changing a slot or button never
        // shifts one agent's stats relative to the rest of the team.
        p.spawn(Node {
            display: Display::Grid,
            grid_template_columns: vec![
                GridTrack::px(if self.small { 18. } else { 21. }),
                GridTrack::px(face),
                GridTrack::fr(1.7),
                RepeatedGridTrack::minmax(
                    3,
                    MinTrackSizingFunction::MaxContent,
                    MaxTrackSizingFunction::Fraction(1.),
                ),
                GridTrack::minmax(
                    MinTrackSizingFunction::Px(if self.small { 86. } else { 112. }),
                    MaxTrackSizingFunction::MaxContent,
                ),
            ],
            grid_auto_rows: vec![GridTrack::fr(1.)],
            row_gap: px(if self.small { 4. } else { 8. }),
            ..row(if self.small { 6. } else { 14. })
        })
        .with_children(|p| {
            for (i, member) in c.roster().members().iter().enumerate() {
                let s = member.soldier;
                let slot = squad.iter().position(|id| *id == s.id);
                let selected = slot.map_or_else(|| "—".to_string(), |n| format!("S{}", n + 1));
                let accent = friend == Some(s.id);
                let color = if accent { SEAL } else { INK };
                p.spawn(self.label(selected, 17., color, true));
                p.spawn(self.portraits.agent(s.id, face));
                p.spawn(self.label(s.id.name(), 17., color, true));
                for (symbol, name, value) in [
                    (Symbol::Aim, "Aim", s.aim),
                    (Symbol::Reflex, "Reflex", s.reflex),
                    (Symbol::Toughness, "HP", s.toughness),
                ] {
                    self.tally(p, symbol, format!("{name} +{value}"), 15., GREEN, false);
                }
                let recovering = member.ready_day > c.day();
                if recovering || (slot.is_none() && squad.len() == FIELD_SIZE) {
                    let (status, color) = if recovering {
                        (format!("Back day {}", member.ready_day), SEAL)
                    } else {
                        ("Reserve".to_string(), INK)
                    };
                    p.spawn((
                        self.label(status, 15., color, true),
                        Node {
                            justify_self: JustifySelf::Center,
                            ..default()
                        },
                    ));
                } else {
                    let key = DISTRICTS.get(i).map(|&action| self.keys.key(action).into());
                    let label = if slot.is_some() { "Remove" } else { "Add" };
                    self.control(p, Action::Toggle(s.id), label, key);
                }
            }
        });
        rule(p);
        p.spawn(row(8.)).with_children(|p| {
            self.button(p, Action::Back, "Cancel");
            let first = c.roster().members().first().map(|m| m.soldier.id);
            if let Some(id) = squad.first().copied().or(first) {
                self.button(p, Action::Loadout(id), "Equipment");
            }
            if !squad.is_empty() {
                self.button(p, Action::Deploy, format!("Deploy {}", squad.len()));
            } else {
                p.spawn(self.label("Choose at least one ready agent.", 15., SEAL, true));
            }
        });
    }

    pub(in crate::city::hud) fn memorial(
        &self,
        commands: &mut Commands,
        c: &Campaign,
        page: usize,
    ) {
        let pages = c.memorial().count().div_ceil(MEMORIAL_PAGE);
        self.sheet(commands, |p| {
            self.noted(
                p,
                Some(Mark::Crest(Crest::Bureau)),
                format!("BUREAU OF CIVIC ASSURANCE    /    {} of {pages}", page + 1),
                14.,
                GREEN,
                true,
            );
            p.spawn(self.label("In memoriam", 25., INK, true));
            for loss in c.memorial().skip(page * MEMORIAL_PAGE).take(MEMORIAL_PAGE) {
                let id = loss.agent;
                let bio = c.roster().biography(id);
                let Some(joined) = c.history(id).next() else {
                    continue;
                };
                let (ServiceEvent::Mission { site, .. } | ServiceEvent::Recovery { site, .. }) =
                    loss.event
                else {
                    continue;
                };
                rule(p);
                p.spawn(Node {
                    justify_content: JustifyContent::SpaceBetween,
                    ..row(8.)
                })
                .with_children(|p| {
                    p.spawn(self.portraits.agent(id, if self.small { 34. } else { 44. }));
                    p.spawn(Node {
                        flex_grow: 1.,
                        ..column(2.)
                    })
                    .with_children(|p| {
                        p.spawn(self.label(
                            format!(
                                "{} {}    ·    {}",
                                id.given_name(),
                                bio.surname,
                                bio.career.occupation
                            ),
                            18.,
                            INK,
                            true,
                        ));
                        let dates = if joined.day == loss.day {
                            format!("Day {}", loss.day)
                        } else {
                            format!("Days {}–{}", joined.day, loss.day)
                        };
                        p.spawn(self.label(
                            format!("{dates}    /    Lost at {}", site.section()),
                            15.,
                            GREEN,
                            false,
                        ));
                    });
                    self.button(
                        p,
                        Action::History(id, 0),
                        format!("File {}", id.file_number()),
                    );
                });
                if let Some(deed) = c.history(id).rev().find_map(|entry| match entry.event {
                    ServiceEvent::Help { helped, .. } if entry.agent == id => Some(format!(
                        "Day {}    /    {}",
                        entry.day,
                        recognition(id, helped)
                    )),
                    _ => None,
                }) {
                    p.spawn(self.label(deed, 15., INK, false));
                }
            }
            rule(p);
            p.spawn(row(6.)).with_children(|p| {
                self.button(p, Action::Roster, "Roster");
                if page > 0 {
                    self.button(p, Action::Previous, "‹ Newer");
                }
                if page + 1 < pages {
                    self.button(p, Action::Next, "Older ›");
                }
            });
        });
    }

    pub(in crate::city::hud) fn history(
        &self,
        commands: &mut Commands,
        c: &Campaign,
        id: SoldierId,
        page: usize,
    ) {
        let bio = c.roster().biography(id);
        let pages = c.history(id).count().div_ceil(HISTORY_PAGE).max(1);
        self.sheet(commands, |p| {
            p.spawn(row(12.)).with_children(|p| {
                p.spawn(self.portraits.agent(id, if self.small { 42. } else { 56. }));
                p.spawn(column(3.)).with_children(|p| {
                    self.noted(
                        p,
                        Some(Mark::Crest(Crest::Vigil)),
                        format!(
                            "SERVICE RECORD    /    FILE {}    ·    {} of {pages}",
                            id.file_number(),
                            page + 1
                        ),
                        15.,
                        GREEN,
                        true,
                    );
                    p.spawn(self.label(
                        format!("{} {}", id.given_name(), bio.surname),
                        23.,
                        INK,
                        true,
                    ));
                });
            });
            self.commendations(p, c, id);
            if id == sim::soldiers::TOMAS && c.changed() == sim::city::Changed::Tomas {
                self.inspection(p, c);
            }
            for entry in c
                .history(id)
                .rev()
                .skip(page * HISTORY_PAGE)
                .take(HISTORY_PAGE)
            {
                rule(p);
                let mark = match entry.event {
                    ServiceEvent::Joined => Some(Mark::Crest(Crest::Bureau)),
                    ServiceEvent::Mission { task, .. } => {
                        Some(Mark::Symbol(Symbol::contract(task)))
                    }
                    ServiceEvent::Help { helped, .. } => Some(Mark::Order(match helped {
                        Helped::Colleague(_) => Icon::Stabilise,
                        Helped::Contact(_) => Icon::DirectCivilians,
                    })),
                    ServiceEvent::MissingAtLift
                    | ServiceEvent::Recovery { .. }
                    | ServiceEvent::Contact { .. } => None,
                };
                let (heading, note) = match entry.event {
                    ServiceEvent::Help {
                        site,
                        helped,
                        earned_trust,
                    } => {
                        let mut note = site.title();
                        if earned_trust {
                            note.push_str(&format!(
                                " · {} trusts {}",
                                helped.beneficiary().name(),
                                entry.agent.name()
                            ));
                        }
                        (recognition(entry.agent, helped), note)
                    }
                    ServiceEvent::MissingAtLift => (
                        "Missing · Orchard Row".into(),
                        "Last seen entering the inspection lift. The car arrived empty.".into(),
                    ),
                    ServiceEvent::Joined => (
                        "Joined the Bureau".to_string(),
                        format!(
                            "{} at {}",
                            bio.career.occupation,
                            bio.career.employer.name()
                        ),
                    ),
                    ServiceEvent::Mission {
                        site,
                        task,
                        outcome,
                        service,
                        fate,
                    } => {
                        let result = if outcome == Outcome::SquadWon {
                            "Completed"
                        } else {
                            "Failed"
                        };
                        let health = if fate == Some(sim::battle::withdrawal::Fate::Missing) {
                            "Missing"
                        } else if service.after().is_none() {
                            "Lost"
                        } else if service.wounded() {
                            "Wounded"
                        } else {
                            "Returned"
                        };
                        let mut note = format!("{result} · {health}");
                        for knack in entry.earned() {
                            note.push_str(&format!(" · Earned {}", knack.name()));
                        }
                        (format!("{} · {}", task.name(), site.title()), note)
                    }
                    ServiceEvent::Recovery { site, fate } => {
                        (format!("Recovery · {}", site.title()), format!("{fate:?}"))
                    }
                    ServiceEvent::Contact {
                        site,
                        contact,
                        disposition,
                        deployed,
                    } => {
                        let status = match disposition {
                            Disposition::Rescued if deployed => {
                                "Rescued · Served on the rescue team"
                            }
                            Disposition::Rescued => "Rescued by colleagues · Did not deploy",
                            Disposition::Unconfirmed => "Rescue failed · Whereabouts unconfirmed",
                            Disposition::HandledLocally => {
                                "Handled locally · No Bureau confirmation"
                            }
                        };
                        (
                            format!("{} · {}", contact.name(), site.section()),
                            status.into(),
                        )
                    }
                };
                let heading = format!("Day {}    /    {heading}", entry.day);
                self.noted(p, mark, heading, 16., INK, true);
                p.spawn(self.label(note, 15., GREEN, false));
            }
            rule(p);
            p.spawn(row(6.)).with_children(|p| {
                let back = if c.memorial().any(|entry| entry.agent == id) {
                    "Back to memorial"
                } else if (id == sim::soldiers::TOMAS && c.changed() == sim::city::Changed::Tomas)
                    || c.roster().missing().iter().any(|(s, _)| s.id == id)
                {
                    "Back to roster"
                } else {
                    "Back to file"
                };
                self.button(p, Action::Back, back);
                if page > 0 {
                    self.button(p, Action::Previous, "‹ Newer");
                }
                if page + 1 < pages {
                    self.button(p, Action::Next, "Older ›");
                }
            });
        });
    }

    /// The five names from the Orchard Row register, which stay open in one place.
    pub(in crate::city::hud) fn inspectors(&self, commands: &mut Commands, c: &Campaign) {
        self.sheet(commands, |p| {
            self.noted(
                p,
                Some(Mark::Crest(Crest::Vigil)),
                "BUREAU CASE FILE    /    ORCHARD ROW    ·    INCIDENT 001",
                15.,
                GREEN,
                true,
            );
            p.spawn(self.label("The Morning Shift", 23., INK, true));
            self.inspection(p, c);
            rule(p);
            p.spawn(row(6.)).with_children(|p| {
                self.button(p, Action::Back, "Back to roster");
            });
        });
    }

    fn inspection(&self, p: &mut ChildSpawnerCommands, c: &Campaign) {
        let Some(file) = c.opening_file() else { return };
        use sim::city::{Finding, INSPECTORS};
        if let Some(t) = file.encounter {
            p.spawn(self.label(crate::battle_view::passage::outcome(t), 15., SEAL, true));
            p.spawn(self.label(
                crate::battle_view::passage::identification(t),
                14.,
                INK,
                false,
            ));
            p.spawn(self.label(crate::battle_view::passage::evidence(t), 14., INK, false));
        }
        if let Some(r) = file.below {
            p.spawn(self.label(
                format!("B42 · {}", crate::battle_view::shift::outcome(r)),
                14.,
                SEAL,
                true,
            ));
            p.spawn(self.label(crate::battle_view::shift::record(r.shift), 14., INK, false));
            if r.shift.read && c.inspector_file(sim::city::Inspector::Okoro) == Some(Finding::Safe)
            {
                p.spawn(self.label(
                    "Okoro’s badge kept clocking in after the rescue.",
                    14.,
                    GREEN,
                    true,
                ));
            }
        }
        rule(p);
        p.spawn(self.label("INSPECTION CREW   /   06:42:17", 14., GREEN, true));
        for who in INSPECTORS {
            let status = match c.inspector_file(who) {
                Some(Finding::Safe) if who == sim::city::Inspector::Das => {
                    "Safe · Returned from B42"
                }
                Some(Finding::Deceased) => "Confirmed dead",
                Some(Finding::Safe) if c.changed() != sim::city::Changed::Tomas => {
                    "Safe · “Someone held the door. I didn’t look back.”"
                }
                Some(Finding::InCustody) => "In custody · Taps twice · Holds doors",
                Some(Finding::Sighted) => "Seen walking · Taps twice · Holds doors",
                Some(Finding::Safe) => "Safe · “He went back for the other four.”",
                Some(Finding::LowerRegister) => "Missing · Signed in below after departure",
                Some(Finding::MealSlip) => "Missing · Meal signature after sign-out",
                Some(Finding::LocalSearch) => "Missing · Local search, no confirmation",
                Some(Finding::Unconfirmed) => "Missing · Rescue unconfirmed",
                _ => "Missing · Orchard Row register",
            };
            p.spawn(self.label(format!("{}    {status}", who.name()), 14., INK, false));
        }
    }
}
