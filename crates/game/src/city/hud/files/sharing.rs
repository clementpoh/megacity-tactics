//! Trading a finished finding to a faction (ADR 0016, "Sharing"): who would take it, what
//! they would do with it and what each payment would change.
use super::captives::{changes, paired};
use super::*;
use sim::{
    city::{
        Knowledge, LICENCE_DAYS, Payment, RESALE_DAYS, RESALE_SPREAD, SALE_SECRECY, home_district,
    },
    equipment::{Armour, Item},
    grid::FactionId,
    projects::Project,
};

pub(in crate::city) fn name(finding: Knowledge) -> &'static str {
    match finding {
        Knowledge::Project(project) => research::name(project),
        Knowledge::VatbornTissue => "Vatborn tissue",
        Knowledge::HeatOrgan => "Heat organ",
    }
}

/// The page for `finding`, open at the first faction that would take it.
pub(in crate::city) fn opening(c: &Campaign, finding: Knowledge) -> OfficePage {
    OfficePage::Sharing(finding, c.takers(finding).first().copied())
}

/// Who has a finding already, and how they came by it.
fn holders(c: &Campaign, names: &FactionNames, finding: Knowledge) -> Vec<String> {
    c.audience(finding)
        .map(|(faction, how)| match how.from {
            Some(seller) => format!(
                "{} bought it from {}",
                names.name(faction),
                names.name(seller)
            ),
            None => format!("{} has it", names.name(faction)),
        })
        .collect()
}

/// What a faction's patrols could do with it.
fn use_of(finding: Knowledge) -> Option<String> {
    let gifts = finding.gifts();
    let use_ = if let Some(suit) = gifts.suit() {
        let name = crate::symbols::item_name(Item::Armour(suit));
        match suit {
            Armour::BulwarkPlate => format!("wear {name}"),
            Armour::Plate => format!("wear {}", name.to_lowercase()),
            _ => format!("wear a {}", name.to_lowercase()),
        }
    } else if gifts.has(Project::GunPattern) {
        "carry a marksman rifle".into()
    } else if gifts.has(Project::Training) {
        "hold a lane on Guard".into()
    } else {
        return None;
    };
    Some(format!("The gunman on their patrols can {use_}."))
}

/// What the faction may do next, and what that would cost.
fn risk(c: &Campaign, names: &FactionNames, finding: Knowledge, holder: FactionId) -> String {
    let buyer = c
        .resale_buyer(finding, holder)
        .filter(|_| finding.is_risky());
    let Some(buyer) = buyer else {
        return "Nothing in it can be used against us.".into();
    };
    let mut line = format!(
        "{}% chance they sell it on after {}, most likely to {}.",
        c.resale_chance(holder),
        days_text(RESALE_DAYS),
        names.name(buyer)
    );
    let place = home_district(buyer).and_then(|id| c.district(id));
    if let Some(place) = place.filter(|_| finding.is_horror()) {
        line += &format!(
            " That costs {SALE_SECRECY} more secrecy and adds {RESALE_SPREAD} spread in {}.",
            place.name
        );
    }
    line
}

impl Layout {
    /// Opens the trade for a finding. Once it is done, the page lists who has it.
    pub(super) fn share_button(
        &self,
        p: &mut ChildSpawnerCommands,
        c: &Campaign,
        finding: Knowledge,
    ) {
        let text = if c.traded(finding) { "Shared" } else { "Share" };
        self.button(p, Action::Sharing(finding), text);
    }

    pub(in crate::city::hud) fn sharing(
        &self,
        commands: &mut Commands,
        city: &CityLayer,
        names: &FactionNames,
        finding: Knowledge,
        with: Option<FactionId>,
    ) {
        let c = &city.campaign;
        self.wide_sheet(commands, 760., |p| {
            self.tally(p, Symbol::Selective, "SHARE A FINDING", 18., GREEN, true);
            p.spawn(self.label(
                format!("Day {}    ·    {} funds", c.day(), c.funding()),
                15.,
                INK,
                true,
            ));
            rule(p);
            p.spawn(self.label(name(finding), 22., INK, true));
            let holders = holders(c, names, finding);
            if !holders.is_empty() {
                p.spawn(self.label(format!("{}.", holders.join(". ")), 14., SEAL, true));
            }
            if c.traded(finding) {
                let paid = match (c.licence(finding), finding.fee()) {
                    (Some(licence), Some(fee)) => format!(
                        "{} holds the licence. Next fee of {fee} funds in {}.",
                        names.name(licence.holder),
                        days_text(licence.due.saturating_sub(c.day()))
                    ),
                    _ => "We have had our price for this one.".into(),
                };
                p.spawn(self.label(paid, 15., INK, false));
            } else {
                self.takers(p, c, names, finding, with);
            }
            rule(p);
            let note = city.refusal.map_or(
                "Only one faction pays for each finding, and we keep everything it gave us. A trade is final.",
                explain,
            );
            p.spawn(self.label(note, 14., INK, false));
            p.spawn(row(6.)).with_children(|p| {
                self.button(p, Action::ResearchDesk, "Research");
                self.button(p, Action::Back, "Ledger");
            });
        });
    }

    fn takers(
        &self,
        p: &mut ChildSpawnerCommands,
        c: &Campaign,
        names: &FactionNames,
        finding: Knowledge,
        with: Option<FactionId>,
    ) {
        let takers = c.takers(finding);
        if takers.is_empty() {
            let line = "Nobody who lacks it is on good enough terms with us to trade.";
            p.spawn(self.label(line, 15., INK, false));
            return;
        }
        p.spawn(self.label("Who gets it?", 15., GREEN, true));
        p.spawn(Node {
            flex_wrap: FlexWrap::Wrap,
            row_gap: px(6),
            ..row(6.)
        })
        .with_children(|p| {
            for &faction in &takers {
                let action = Action::Recipients(finding, faction);
                self.choice(p, action, names.name(faction), Mark::of(faction));
            }
        });
        if let Some(owner) = finding.owner() {
            let owner = names.name(owner);
            let line = format!("{owner} knows this already, and will mind us telling anyone.");
            p.spawn(self.label(line, 14., SEAL, false));
        }
        let Some(faction) = with.filter(|f| takers.contains(f)) else {
            return;
        };
        rule(p);
        p.spawn(row(10.)).with_children(|p| {
            if let Some(mark) = Mark::of(faction) {
                self.mark(p, mark, 40., WHITE);
            }
            p.spawn(column(2.)).with_children(|p| {
                p.spawn(self.label(names.name(faction), 22., INK, true));
                let standing = format!("Standing {}", signed(c.standing(faction)));
                p.spawn(self.label(standing, 14., INK, false));
            });
        });
        if let Some(line) = use_of(finding) {
            p.spawn(self.label(line, 14., SEAL, true));
        }
        let risk = risk(c, names, finding, faction);
        p.spawn(self.label(
            risk,
            14.,
            if finding.is_risky() { SEAL } else { INK },
            false,
        ));
        for payment in Payment::ALL {
            let mut after = c.clone();
            if after.share(finding, faction, payment).is_err() {
                continue;
            }
            let mut effects = Vec::new();
            let label = match payment {
                Payment::Funds => "Ask for funds",
                Payment::Favour => "Ask for favour",
                Payment::Gear => {
                    let gear = c
                        .spare(faction)
                        .map(|i| crate::results::counted(i, finding.pieces()));
                    effects.extend(gear.map(|gear| format!("+ {gear}")));
                    "Ask for gear"
                }
                Payment::Licence => {
                    let fee = finding.fee().unwrap_or_default();
                    effects.push(format!("+{fee} funds every {LICENCE_DAYS} days"));
                    effects.push("ends if they sell it on or turn on us".into());
                    "License it"
                }
            };
            let mut parties = vec![faction];
            parties.extend(finding.owner());
            effects.extend(changes(c, &after, names, &parties));
            let action = Action::Share(finding, faction, payment);
            self.alternative(p, action, label.into(), None, &paired(&effects), &[]);
        }
    }
}
