//! One captive to a page, with every choice open for it and what each would change.
use super::*;
use crate::results::kind_name;
use sim::{
    city::{Fate, HELD_EXPOSURE, HELD_SPREAD, Held, Research},
    heat::DistrictId,
};

impl Layout {
    pub(in crate::city::hud) fn captives(
        &self,
        commands: &mut Commands,
        c: &Campaign,
        names: &FactionNames,
        index: usize,
    ) {
        let all = c.captives();
        let index = index.min(all.len().saturating_sub(1));
        let (used, places) = c.containment();
        self.sheet(commands, |p| {
            let heading = format!("CAPTIVES    /    {} of {}", index + 1, all.len());
            self.tally(p, Symbol::Restrained, heading, 18., GREEN, true);
            p.spawn(self.label(
                format!(
                    "Day {}    ·    {} funds    ·    Places: {used} needed, {places} available",
                    c.day(),
                    c.funding()
                ),
                15.,
                INK,
                true,
            ));
            if used > places {
                let warning = if places == 0 {
                    "There is nowhere to hold captives until Containment is restored. Decide before the day can go on."
                } else {
                    "There are not enough places. Decide on someone before the day can go on."
                };
                p.spawn(self.label(warning, 14., SEAL, true));
            }
            rule(p);
            if let Some(&held) = all.get(index) {
                self.captive(p, c, names, held);
            }
            p.spawn(row(6.)).with_children(|p| {
                if all.len() > 1 {
                    self.button(p, Action::Previous, "Previous");
                    self.button(p, Action::Next, "Next");
                }
                self.button(p, Action::Back, "Ledger");
            });
        });
    }

    fn captive(
        &self,
        p: &mut ChildSpawnerCommands,
        c: &Campaign,
        names: &FactionNames,
        held: Held,
    ) {
        let horror = held.kind.is_horror();
        p.spawn(row(10.)).with_children(|p| {
            if let Some(mark) = held.owner.and_then(Mark::of) {
                self.mark(p, mark, 40., WHITE);
            }
            p.spawn(column(2.)).with_children(|p| {
                p.spawn(self.label(kind_name(held.kind), 22., INK, true));
                p.spawn(self.label(origin(c, names, held), 15., INK, false));
            });
        });
        let keeping = match (horror, used_places(held)) {
            (true, places) => format!(
                "If kept: {places}. Each day +{HELD_SPREAD} spread in {}. Lab exposure +{HELD_EXPOSURE}.",
                ward(c, held.district)
            ),
            (false, places) => format!("If kept: {places}. No other cost."),
        };
        p.spawn(self.label(keeping, 15., GREEN, true));
        rule(p);
        for fate in c.fates(held.id) {
            let mark = match fate {
                Fate::Return | Fate::Ransom => held.owner.and_then(Mark::of),
                Fate::Sell(buyer) => Mark::of(buyer),
                Fate::PutDown => None,
            };
            p.spawn(row(12.)).with_children(|p| {
                p.spawn(Node {
                    width: percent(42),
                    flex_shrink: 0.,
                    ..row(0.)
                })
                .with_children(|p| {
                    let label = choice(names, held, fate);
                    self.choice(p, Action::Settle(held.id, fate), label, mark);
                });
                p.spawn(Node {
                    flex_shrink: 1.,
                    ..column(1.)
                })
                .with_children(|p| {
                    for line in outcome(c, names, held, fate) {
                        p.spawn(self.label(line, 14., INK, false));
                    }
                    if loses_study(c, held, fate) {
                        p.spawn(self.label("Ends the unfinished study", 14., SEAL, true));
                    }
                });
            });
        }
        rule(p);
        let (used, places) = c.containment();
        p.spawn(self.label(
            if used > places {
                "Every choice is final."
            } else {
                "Do nothing to keep them. Any other choice is final."
            },
            14.,
            INK,
            false,
        ));
    }
}

fn used_places(held: Held) -> &'static str {
    if held.places() > 1 {
        "takes two places"
    } else {
        "takes one place"
    }
}

fn ward(c: &Campaign, id: DistrictId) -> &str {
    c.district(id).map_or("an unknown district", |d| d.name)
}

fn origin(c: &Campaign, names: &FactionNames, held: Held) -> String {
    let place = ward(c, held.district);
    match held.owner {
        Some(owner) if held.kind.is_horror() => {
            format!("Taken in {place}. {} claims it.", names.name(owner))
        }
        Some(owner) => format!(
            "Taken in {place}. Hired by {} to work against {}.",
            names.name(owner),
            names.name(held.host)
        ),
        None => format!("Taken in {place}. It belongs to nobody."),
    }
}

fn choice(names: &FactionNames, held: Held, fate: Fate) -> String {
    let owner = || held.owner.map_or_else(String::new, |f| names.name(f));
    match fate {
        Fate::Return => format!("Return to {}", owner()),
        Fate::Ransom => format!("Ransom to {}", owner()),
        Fate::Sell(buyer) => format!("Sell to {}", names.name(buyer)),
        Fate::PutDown => "Put it down".into(),
    }
}

/// What changes, read from a copy of the campaign that has already made the choice.
fn outcome(c: &Campaign, names: &FactionNames, held: Held, fate: Fate) -> Vec<String> {
    let mut after = c.clone();
    if after.settle_captive(held.id, fate).is_err() {
        return Vec::new();
    }
    let mut parts = Vec::new();
    let funds = after.funding() - c.funding();
    if funds != 0 {
        parts.push(format!("+{funds} funds"));
    }
    if let Some(owner) = held.owner {
        let (old, new) = (c.standing(owner), after.standing(owner));
        if old != new {
            parts.push(format!(
                "{} standing {} → {}",
                names.name(owner),
                signed(old),
                signed(new)
            ));
        }
    }
    if after.secrecy() != c.secrecy() {
        parts.push(format!("Secrecy {} → {}", c.secrecy(), after.secrecy()));
    }
    for d in c.districts() {
        let (old, new) = (c.conditions(d.id).spread, after.conditions(d.id).spread);
        if old != new {
            parts.push(format!("{} spread {old} → {new}", d.name));
        }
    }
    if fate == Fate::PutDown {
        let body = if held.sample {
            "Frees its place. The body stays for the study"
        } else {
            "Frees its place"
        };
        parts.push(body.into());
    }
    // Two effects to a line keep the choices readable side by side.
    parts.chunks(2).map(|pair| pair.join("  ·  ")).collect()
}

fn loses_study(c: &Campaign, held: Held, fate: Fate) -> bool {
    use sim::{city::ProjectStatus, projects::Project};
    let mut after = c.clone();
    let studies = |c: &Campaign| {
        let files = [c.vatborn_research(), c.heat_research()];
        let unopened = files.iter().filter(|r| **r == Research::Missing).count();
        let hidden = Project::ALL.into_iter().filter(|&p| {
            p.track() == sim::projects::Track::Unknown && c.project(p) == ProjectStatus::Hidden
        });
        unopened + hidden.count()
    };
    after.settle_captive(held.id, fate).is_ok() && studies(&after) > studies(c)
}
