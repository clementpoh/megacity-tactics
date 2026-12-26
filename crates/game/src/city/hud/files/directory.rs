//! Jump to an existing desk without issuing an order or advancing the clock.
use super::*;

impl Layout {
    pub(in crate::city::hud) fn directory(&self, commands: &mut Commands, city: &CityLayer) {
        let c = &city.campaign;
        let (payday, bill) = c.payday();
        let due = c
            .districts()
            .iter()
            .filter_map(|d| c.incident(d.id))
            .filter(|case| case.days_left <= 1)
            .count();
        let priority = if c.raid_today().is_some() {
            "Raiders at the door · Resolve the raid on the map first".to_string()
        } else if let Some(r) = c.raid_expected() {
            let when = if r.arrives > c.day() + 1 {
                "in two days"
            } else {
                "tomorrow"
            };
            format!(
                "Raid expected {when} · Protect {}",
                raid::wanted(c, r.target)
            )
        } else {
            format!("Cases expiring today · {due}")
        };
        self.wide_sheet(commands, 780., |p| {
            p.spawn(row(10.)).with_children(|p| {
                p.spawn(self.label(
                    format!("VIGIL   /   Day {}   ·   {} funds", c.day(), c.funding()),
                    18.,
                    GREEN,
                    true,
                ));
                self.button(p, Action::Back, "Ledger");
            });
            let section = |p: &mut ChildSpawnerCommands,
                           title: &str,
                           note: String,
                           links: &[(Action, &str)]| {
                rule(p);
                p.spawn(row(10.)).with_children(|p| {
                    p.spawn(self.label(title, 17., INK, true));
                    p.spawn(self.label(note, 14., SEAL, false));
                });
                p.spawn(Node {
                    flex_wrap: FlexWrap::Wrap,
                    ..row(6.)
                })
                .with_children(|p| {
                    for &(action, label) in links {
                        self.button(p, action, label);
                    }
                });
            };
            section(
                p,
                "Operations",
                priority,
                &[
                    (Action::Office, "City map"),
                    (Action::Charter(0, 0), "Charter"),
                    (Action::Mail, "Mail"),
                ],
            );
            let mut personnel = vec![(Action::Roster, "Roster")];
            if let Some(candidate) = c.roster().candidate(c.day()) {
                personnel.push((Action::Personnel(candidate.id), "Applicant"));
            }
            personnel.push((Action::Staff, "Staff"));
            if c.roster().losses() > 0 {
                personnel.push((Action::Memorial, "Memorial"));
            }
            section(
                p,
                "Personnel",
                format!(
                    "{} agents · {} staff",
                    c.roster().members().len(),
                    c.staff().len()
                ),
                &personnel,
            );
            section(
                p,
                "Research",
                format!("{} findings", c.findings().count()),
                &[
                    (Action::ResearchDesk, "Projects"),
                    (Action::Laboratory, "Laboratory"),
                    (Action::Catalogue(city.bookmarks.opening(c)), "Catalogue"),
                ],
            );
            let mut links = vec![
                (Action::CaseBoard, "Case board"),
                (Action::Factions, "Factions"),
            ];
            if !c.captives().is_empty() {
                links.push((Action::Captives, "Captives"));
            }
            if !c.statements().is_empty() {
                links.push((Action::Statements, "Statements"));
            }
            if c.returnees().is_some() {
                links.push((Action::Returnees, "The Returnees"));
            }
            section(
                p,
                "Intelligence",
                c.board().map_or("All boards solved", board::title).into(),
                &links,
            );
            section(
                p,
                "Facilities",
                format!("Wages and rent · {bill} due on day {payday}"),
                &[
                    (Action::Roster, "Restoration"),
                    (Action::Outposts, "Outposts"),
                    (Action::Rooms, "Tour"),
                ],
            );
        });
    }
}
