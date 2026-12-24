//! A reading room for existing evidence. Only the study buttons spend funds.
use super::*;
use sim::{
    catalogue::Card,
    city::{Graft, Research},
    headquarters::{Room, RoomStatus},
};

impl Layout {
    pub(in crate::city::hud) fn laboratory(&self, commands: &mut Commands, c: &Campaign) {
        self.sheet(commands, |p| {
            let heading = "LABORATORY    /    FIELD EVIDENCE";
            self.tally(p, Symbol::LaboratoryRoom, heading, 18., GREEN, true);
            p.spawn(self.label(
                format!(
                    "Day {}    ·    {} funds    ·    Lab exposure {}",
                    c.day(),
                    c.funding(),
                    c.researcher_exposure()
                ),
                15.,
                INK,
                true,
            ));
            if c.headquarters().status(Room::Laboratory, c.day()) != RoomStatus::Open {
                p.spawn(self.label(
                    "Samples stay here until Quarters and Laboratory are restored.",
                    14.,
                    SEAL,
                    false,
                ));
            }
            rule(p);
            if c.vatborn_research() == Research::Missing && c.heat_research() == Research::Missing {
                p.spawn(self.label(
                    "No Stoker or Vatborn tissue on file. Other samples are under Research.",
                    15.,
                    INK,
                    false,
                ));
            }
            if c.vatborn_research() != Research::Missing {
                p.spawn(self.label(
                    "Isolation Wing    /    Body retained by the Bureau",
                    15.,
                    GREEN,
                    true,
                ));
                self.vatborn_project(p, c);
            }
            self.heat_project(p, c);
            let cards = c.catalogue();
            p.spawn(Node {
                flex_wrap: FlexWrap::Wrap,
                ..row(6.)
            })
            .with_children(|p| {
                for (card, label) in [
                    (Card::Vatborn, "Vatborn"),
                    (Card::Stoker, "Stoker"),
                    (Card::Bulwark, "Bulwark"),
                ] {
                    if cards.iter().any(|entry| entry.card == card) {
                        self.button(p, Action::Catalogue(Topic::Card(card)), label);
                    }
                }
            });
            if matches!(c.vatborn_research(), Research::Complete(_)) {
                if let Some(incident) = c
                    .districts()
                    .iter()
                    .filter_map(|d| c.incident(d.id))
                    .find(|i| i.graft == Some(Graft::Bulwark))
                {
                    p.spawn(self.label(bulwark_brief(c), 14., SEAL, true));
                    self.button(
                        p,
                        Action::File(incident.location.building()),
                        "Open packing bay case",
                    );
                } else {
                    p.spawn(self.label(
                        "The tissue report is available to every team reviewing new graft cases.",
                        14.,
                        INK,
                        false,
                    ));
                }
            }
            if c.returnees().is_some() {
                self.button(p, Action::Returnees, "The Returnees · 06:42");
            }
            p.spawn(row(8.)).with_children(|p| {
                self.button(p, Action::Back, "Ledger");
                self.button(p, Action::ResearchDesk, "Research");
            });
        });
    }
}
