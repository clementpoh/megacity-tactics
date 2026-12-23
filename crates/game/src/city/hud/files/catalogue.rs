//! The Bureau's card catalogue (ADR 0050). The simulation decides which cards and lines
//! are earned. This file only words them: a card says how to deal with a thing, never
//! what it is.
use super::*;
use sim::{
    ap::UNITS_PER_AP,
    catalogue::{Card, Entry, Fact, Learned, Line, Subject},
    ranged::ShotMode,
};

const DRAWERS: [(Subject, &str); 3] = [
    (Subject::Creature, "CREATURES"),
    (Subject::Weapon, "ISSUED"),
    (Subject::Surface, "HAZARDS"),
];

fn name(card: Card) -> &'static str {
    match card {
        Card::Carbine => "Carbine",
        Card::Silt => "Silt",
        Card::Window => "Window",
        Card::Stoker => "Stoker",
        Card::Bulwark => "Bulwark",
        Card::Vatborn => "Vatborn",
        Card::Water => "Water",
        Card::LiveWater => "Live water",
        Card::Fire => "Fire",
        Card::Steam => "Steam",
    }
}

/// Shown as soon as the card is, so it may only describe a first sighting. No digits:
/// every number on a card comes from a fact.
fn description(card: Card) -> &'static str {
    match card {
        Card::Carbine => {
            "Standard Bureau issue. Take the extra moment to aim when the shot matters."
        }
        Card::Silt => {
            "It came at us through the flood water. On the dry floor it slowed to a crawl and kept turning back."
        }
        Card::Window => {
            "One of the bystanders turned on us. Nobody nearby had noticed anything wrong. It could be anyone."
        }
        Card::Stoker => {
            "Heat comes off it in waves. When it ran out of corridor, it came through the wall."
        }
        Card::Bulwark => {
            "It fills a corridor from side to side. The gold plates carry Amarant serial numbers."
        }
        Card::Vatborn => {
            "Broad shoulders and heavier arms. It came straight for us and did not hesitate."
        }
        Card::Water => "Burst mains and flooded floors. Keep it away from cut cables.",
        Card::LiveWater => "Water with a live cable in it. Do not send anyone in to check.",
        Card::Fire => "It takes hold of timber and anyone standing too close.",
        Card::Steam => "A white wall to hide behind. It hides them as well.",
    }
}

fn ap(units: u16) -> String {
    let whole = units / UNITS_PER_AP;
    match (units % UNITS_PER_AP) * 100 / UNITS_PER_AP {
        0 => format!("{whole} AP"),
        hundredths => {
            let text = format!("{whole}.{hundredths:02}");
            format!("{} AP", text.trim_end_matches('0'))
        }
    }
}

fn count(n: impl Into<u64>, unit: &str) -> String {
    let n = n.into();
    format!("{n} {unit}{}", if n == 1 { "" } else { "s" })
}

fn words(fact: Fact) -> (&'static str, String) {
    match fact {
        Fact::Hp(hp) => ("Hit points", hp.to_string()),
        Fact::Initiative(n) => ("Initiative", n.to_string()),
        Fact::Melee {
            damage,
            front,
            flank,
            ..
        } => (
            "Up close",
            format!("{damage} damage · hits {front}% from the front, {flank}% from a flank"),
        ),
        Fact::LargeBody => ("Size", "Takes up four tiles".into()),
        Fact::AmarantLoss(value) => (
            "Owner",
            format!("House Amarant, who bill {value} for its loss"),
        ),
        Fact::KilledByLiveWater => ("Live water", "Kills it".into()),
        Fact::ShotDamage(damage) => ("Damage", damage.to_string()),
        Fact::Range { optimal, max } => {
            ("Range", format!("Best within {optimal} tiles, up to {max}"))
        }
        Fact::Shot {
            mode,
            ap_units,
            accuracy,
        } => (
            match mode {
                ShotMode::Quick => "Quick shot",
                ShotMode::Standard => "Standard shot",
                ShotMode::Aimed => "Aimed shot",
            },
            format!("{} · {accuracy}% before range and cover", ap(ap_units)),
        ),
        Fact::DryStepFactor(n) => ("On dry ground", format!("Each step costs it {n}× AP")),
        Fact::DryTurnsToLive(n) => (
            "Out of water",
            format!("Dies after {} in a row", count(n, "dry turn")),
        ),
        Fact::TurnsOnWitnessingHorror => ("Turning", "Happens after it witnesses a horror".into()),
        Fact::SharesSight => (
            "What it sees",
            "Every enemy knows at once. Break its line of sight".into(),
        ),
        Fact::BreaksWalls => (
            "Walls",
            "Breaks through when there is no clear way round".into(),
        ),
        Fact::HealsOnDryGround(hp) => ("On dry ground", format!("Heals {hp} HP each round")),
        Fact::VentsSteam { every, rounds } => (
            "Steam",
            format!(
                "Vents every {} and it hangs for {}",
                count(every, "round"),
                count(rounds, "round")
            ),
        ),
        Fact::CooledByWater => (
            "Standing in water",
            "Stops its healing and its steam".into(),
        ),
        Fact::OrganNeedsObservers(n) => (
            "Heat organ",
            format!("Any agent can now point it out. It used to take {n} at once"),
        ),
        Fact::OrganStoppedByAimedHit => (
            "Aimed hit",
            "On the organ, ends its healing and steam for good".into(),
        ),
        Fact::FrontPlate => (
            "Front plates",
            "Stop every hit from the front. Get behind it".into(),
        ),
        Fact::PunchTiles(n) => ("Punch", format!("Throws an agent {}", count(n, "tile"))),
        Fact::HaymakerTiles(n) => (
            "Haymaker",
            format!("Marks a tile, then throws {} next turn", count(n, "tile")),
        ),
        Fact::WallSlamDamage(n) => (
            "Thrown into a wall",
            format!("{n} extra damage. Mind what is behind you"),
        ),
        Fact::ResistsDisplacement => ("Shoves and throws", "Move it one tile less".into()),
        Fact::CarriesCurrent => ("Electricity", "Makes the whole connected pool live".into()),
        Fact::BoilsToSteam => ("Fire", "Boils it to steam".into()),
        Fact::Lasts(rounds) => ("Lasts", count(rounds, "round")),
        Fact::KnocksDown { turns } => (
            "Anyone in it",
            format!("Is knocked down and loses {}", count(turns, "turn")),
        ),
        Fact::Burns { damage, turns } => (
            "Anyone in it",
            format!(
                "Burns for {damage} damage over each of {}",
                count(turns, "turn")
            ),
        ),
        Fact::DamagesFlammableParts(n) => {
            ("Timber and other fuel", format!("Loses {n} HP each round"))
        }
        Fact::BlocksSight => ("Sight", "Nobody sees through it".into()),
    }
}

/// Open on what the Bureau has met, or on issued equipment before it has met anything.
pub(in crate::city) fn first_card(c: &Campaign) -> Card {
    let known = c.catalogue();
    known
        .iter()
        .map(|e| e.card)
        .find(|card| card.subject() == Subject::Creature)
        .unwrap_or(Card::Carbine)
}

/// The next earned card in drawer order.
pub(in crate::city) fn adjacent_card(c: &Campaign, card: Card, next: bool) -> Card {
    let known = c.catalogue();
    let order: Vec<_> = DRAWERS
        .iter()
        .flat_map(|&(subject, _)| known.iter().filter(move |e| e.card.subject() == subject))
        .map(|e| e.card)
        .collect();
    let Some(i) = order.iter().position(|&other| other == card) else {
        return first_card(c);
    };
    order[(i + if next { 1 } else { order.len() - 1 }) % order.len()]
}

impl Layout {
    pub(in crate::city::hud) fn catalogue(
        &self,
        commands: &mut Commands,
        c: &Campaign,
        card: Card,
    ) {
        let known = c.catalogue();
        let Some(open) = known.iter().find(|e| e.card == card) else {
            return;
        };
        self.sheet(commands, |p| {
            p.spawn(self.label("BUREAU OF CIVIC ASSURANCE", 14., GREEN, true));
            p.spawn(self.label("Card catalogue", 25., INK, true));
            for (subject, title) in DRAWERS {
                let mut cards = known
                    .iter()
                    .filter(|e| e.card.subject() == subject)
                    .peekable();
                // An empty drawer would announce that there is something to find.
                if cards.peek().is_none() {
                    continue;
                }
                p.spawn(row(6.)).with_children(|p| {
                    p.spawn(Node {
                        width: px(if self.small { 74. } else { 92. }),
                        flex_shrink: 0.,
                        ..default()
                    })
                    .with_children(|p| {
                        p.spawn(self.label(title, 13., GREEN, true));
                    });
                    for e in cards {
                        if e.card == card {
                            p.spawn(self.label(name(e.card), 16., SEAL, true));
                        } else {
                            self.button(p, Action::Catalogue(e.card), name(e.card));
                        }
                    }
                });
            }
            rule(p);
            self.card(p, open);
            rule(p);
            p.spawn(row(6.)).with_children(|p| {
                self.button(p, Action::Previous, "‹ Prev");
                self.button(p, Action::Next, "Next ›");
                self.button(p, Action::Back, "Headquarters");
            });
        });
    }

    fn card(&self, p: &mut ChildSpawnerCommands, entry: &Entry) {
        p.spawn(self.label(name(entry.card), 22., INK, true));
        if let Some(file) = entry.file {
            p.spawn(self.label(
                format!(
                    "First seen day {}    ·    {} defeated",
                    file.first_seen, file.defeated
                ),
                15.,
                GREEN,
                true,
            ));
        }
        p.spawn(self.label(description(entry.card), 17., INK, false));
        let (findings, field): (Vec<Line>, Vec<Line>) = entry
            .lines
            .iter()
            .copied()
            .partition(|l| l.learned == Learned::Study);
        for line in field {
            self.fact(p, line.fact);
        }
        if !findings.is_empty() {
            rule(p);
            p.spawn(self.label("FROM THE LABORATORY", 13., SEAL, true));
            for line in findings {
                self.fact(p, line.fact);
            }
        }
    }

    fn fact(&self, p: &mut ChildSpawnerCommands, fact: Fact) {
        let (label, value) = words(fact);
        p.spawn(row(8.)).with_children(|p| {
            p.spawn(Node {
                width: px(if self.small { 130. } else { 165. }),
                flex_shrink: 0.,
                ..default()
            })
            .with_children(|p| {
                p.spawn(self.label(label, 15., GREEN, true));
            });
            p.spawn(self.label(value, 15., INK, false));
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_on_a_card_come_only_from_facts() {
        for &card in Card::ALL {
            for text in [name(card), description(card)] {
                assert!(!text.contains(|c: char| c.is_ascii_digit()), "{text}");
            }
            for line in card.lines() {
                let (label, value) = words(line.fact);
                assert!(!label.is_empty() && !value.is_empty());
                assert!(!label.contains(|c: char| c.is_ascii_digit()), "{label}");
            }
        }
    }

    #[test]
    fn paging_visits_only_earned_cards_and_returns() {
        let (c, _) = Campaign::prototype();
        let start = first_card(&c);
        assert_eq!(start, Card::Carbine);
        let mut seen = vec![start];
        loop {
            let next = adjacent_card(&c, seen[seen.len() - 1], true);
            assert_eq!(adjacent_card(&c, next, false), seen[seen.len() - 1]);
            if next == start {
                break;
            }
            seen.push(next);
        }
        assert_eq!(seen.len(), c.catalogue().len());
        assert!(seen.iter().all(|card| card.subject() != Subject::Creature));
    }
}
