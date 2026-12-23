//! The Bureau's card catalogue (ADR 0050). The simulation decides which cards and lines
//! are earned. This file only words them: a card says how to deal with a thing, never
//! what it is. `articles` holds the pages about the city, which nobody has to earn.
use super::*;
use sim::{
    ap::UNITS_PER_AP,
    catalogue::{Card, Entry, Fact, Learned, Line, Subject},
    ranged::ShotMode,
};

mod articles;
use articles::Article;

/// A page of the catalogue. Cards are earned. Articles hold what anyone in Daymark
/// could look up, so all of them are there from the first day.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::city) enum Topic {
    Card(Card),
    Article(Article),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Drawer {
    Creatures,
    Field,
    Bureau,
    Factions,
    City,
}

impl Drawer {
    const ALL: [Self; 5] = [
        Self::Creatures,
        Self::Field,
        Self::Bureau,
        Self::Factions,
        Self::City,
    ];

    fn title(self) -> &'static str {
        match self {
            Self::Creatures => "Creatures",
            Self::Field => "Field manual",
            Self::Bureau => "The Bureau",
            Self::Factions => "Factions",
            Self::City => "The city",
        }
    }

    fn topics(self, known: &[Entry]) -> Vec<Topic> {
        Article::ALL
            .iter()
            .map(|&a| Topic::Article(a))
            .chain(known.iter().map(|e| Topic::Card(e.card)))
            .filter(|t| t.drawer() == self)
            .collect()
    }
}

/// Something said by a named person. Accounts can be wrong, and they disagree. The page
/// never says which to believe, and none of them is about a rule.
struct Account {
    words: &'static str,
    speaker: &'static str,
}

const fn said(speaker: &'static str, words: &'static str) -> Account {
    Account { words, speaker }
}

impl Topic {
    fn drawer(self) -> Drawer {
        match self {
            Self::Article(article) => article.drawer(),
            Self::Card(card) => match card.subject() {
                Subject::Creature => Drawer::Creatures,
                Subject::Weapon | Subject::Surface => Drawer::Field,
            },
        }
    }

    fn name(self) -> &'static str {
        match self {
            Self::Article(article) => article.name(),
            Self::Card(card) => name(card),
        }
    }

    /// The file in `assets/catalogue`, cut by `scripts/crop_catalogue.py`.
    fn picture(self) -> &'static str {
        match self {
            Self::Article(article) => article.picture(),
            Self::Card(card) => picture(card),
        }
    }

    fn accounts(self) -> Option<[Account; 2]> {
        match self {
            Self::Article(article) => article.accounts(),
            Self::Card(card) => accounts(card),
        }
    }
}

fn picture(card: Card) -> &'static str {
    match card {
        Card::Carbine => "carbine",
        Card::Silt => "silt",
        Card::Window => "window",
        Card::Stoker => "stoker",
        Card::Bulwark => "bulwark",
        Card::Vatborn => "vatborn",
        Card::Water => "water",
        Card::LiveWater => "live-water",
        Card::Fire => "fire",
        Card::Steam => "steam",
    }
}

fn accounts(card: Card) -> Option<[Account; 2]> {
    match card {
        Card::Silt => Some([
            said(
                "Watershed Conservancy",
                "Contamination from an unlicensed connection. The supply is safe.",
            ),
            said(
                "Sabine Oduya, Caisson Syndicate",
                "They came up. Nobody has ever laid a pipe that far down.",
            ),
        ]),
        Card::Window => Some([
            said("House Amarant", "An infection, and so treatable."),
            said("Skyward", "They looked up and were answered."),
        ]),
        Card::Stoker => Some([
            said(
                "Wellspring Authority",
                "A ruptured heat exchanger and a frightened crew.",
            ),
            said(
                "Bureau field report",
                "Heat exchangers do not turn to face you.",
            ),
        ]),
        Card::Bulwark => Some([
            said(
                "House Amarant",
                "Our serial numbers have been copied by a competitor.",
            ),
            said(
                "Night porter, the Glasshouse",
                "I signed for the crate. It was breathing then.",
            ),
        ]),
        Card::Vatborn => Some([
            said("House Amarant", "A specimen under medical supervision."),
            said(
                "Lift attendant, isolation wing",
                "Nobody was supervising it when it took the lift.",
            ),
        ]),
        Card::Carbine | Card::Water | Card::LiveWater | Card::Fire | Card::Steam => None,
    }
}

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

/// Open on what the Bureau has met, or on the Bureau itself before it has met anything.
pub(in crate::city) fn first_topic(c: &Campaign) -> Topic {
    Drawer::Creatures
        .topics(&c.catalogue())
        .first()
        .copied()
        .unwrap_or(Topic::Article(Article::Bureau))
}

/// The next page the campaign can open, in drawer order.
pub(in crate::city) fn adjacent_topic(c: &Campaign, topic: Topic, next: bool) -> Topic {
    let known = c.catalogue();
    let order: Vec<_> = Drawer::ALL
        .iter()
        .flat_map(|drawer| drawer.topics(&known))
        .collect();
    let Some(i) = order.iter().position(|&other| other == topic) else {
        return first_topic(c);
    };
    order[(i + if next { 1 } else { order.len() - 1 }) % order.len()]
}

impl Layout {
    pub(in crate::city::hud) fn catalogue(
        &self,
        commands: &mut Commands,
        c: &Campaign,
        topic: Topic,
    ) {
        let known = c.catalogue();
        let wrapped = || Node {
            flex_wrap: FlexWrap::Wrap,
            row_gap: px(if self.small { 2. } else { 5. }),
            ..row(6.)
        };
        self.wide_sheet(commands, 900., |p| {
            p.spawn(Node {
                justify_content: JustifyContent::SpaceBetween,
                ..row(6.)
            })
            .with_children(|p| {
                p.spawn(self.label("Card catalogue", 25., INK, true));
                p.spawn(row(6.)).with_children(|p| {
                    self.button(p, Action::Previous, "‹ Prev");
                    self.button(p, Action::Next, "Next ›");
                    self.button(p, Action::Back, "Headquarters");
                });
            });
            p.spawn(wrapped()).with_children(|p| {
                for drawer in Drawer::ALL {
                    // An empty drawer would announce that there is something to find.
                    let Some(&first) = drawer.topics(&known).first() else {
                        continue;
                    };
                    self.tab(p, drawer == topic.drawer(), first, drawer.title());
                }
            });
            rule(p);
            p.spawn(wrapped()).with_children(|p| {
                for other in topic.drawer().topics(&known) {
                    self.tab(p, other == topic, other, other.name());
                }
            });
            rule(p);
            p.spawn(Node {
                align_items: AlignItems::FlexStart,
                ..row(if self.small { 12. } else { 20. })
            })
            .with_children(|p| {
                p.spawn(Node {
                    flex_grow: 1.,
                    flex_basis: px(0),
                    min_width: px(0),
                    ..column(if self.small { 4. } else { 8. })
                })
                .with_children(|p| {
                    p.spawn(row(8.)).with_children(|p| {
                        if let Topic::Article(article) = topic
                            && let Some(crest) = article.faction().and_then(|(f, _)| Crest::of(f))
                        {
                            let size = if self.small { 28. } else { 40. };
                            p.spawn(self.symbols.crest(crest, size));
                        }
                        p.spawn(self.label(topic.name(), 22., INK, true));
                    });
                    match topic {
                        Topic::Article(article) => {
                            p.spawn(self.label(article.text(), 17., INK, false));
                            for (label, value) in article.facts(c) {
                                self.fact(p, label, value);
                            }
                        }
                        Topic::Card(card) => {
                            if let Some(entry) = known.iter().find(|e| e.card == card) {
                                self.card(p, entry);
                            }
                        }
                    }
                    self.accounts(p, topic.accounts());
                });
                if let Some(server) = &self.pictures {
                    let side = px(if self.small { 200. } else { 320. });
                    p.spawn((
                        ImageNode::new(server.load(format!("catalogue/{}.png", topic.picture()))),
                        Node {
                            width: side,
                            height: side,
                            flex_shrink: 0.,
                            border: UiRect::all(px(2)),
                            ..default()
                        },
                        BorderColor::all(RULE),
                    ));
                }
            });
        });
    }

    fn tab(&self, p: &mut ChildSpawnerCommands, open: bool, topic: Topic, text: &str) {
        if open {
            p.spawn((
                Node {
                    padding: UiRect::axes(px(6), px(2)),
                    ..default()
                },
                children![self.label(text, 16., SEAL, true)],
            ));
        } else {
            self.button(p, Action::Catalogue(topic), text);
        }
    }

    fn accounts(&self, p: &mut ChildSpawnerCommands, accounts: Option<[Account; 2]>) {
        let Some(accounts) = accounts else {
            return;
        };
        rule(p);
        p.spawn(self.label("WHAT PEOPLE SAY", 13., SEAL, true));
        for account in accounts {
            p.spawn(Node {
                flex_wrap: FlexWrap::Wrap,
                ..row(8.)
            })
            .with_children(|p| {
                p.spawn(self.label(format!("“{}”", account.words), 16., INK, false));
                p.spawn(self.label(account.speaker, 13., GREEN, true));
            });
        }
    }

    fn card(&self, p: &mut ChildSpawnerCommands, entry: &Entry) {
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
            let (label, value) = words(line.fact);
            self.fact(p, label, value);
        }
        if !findings.is_empty() {
            rule(p);
            p.spawn(self.label("FROM THE LABORATORY", 13., SEAL, true));
            for line in findings {
                let (label, value) = words(line.fact);
                self.fact(p, label, value);
            }
        }
    }

    fn fact(&self, p: &mut ChildSpawnerCommands, label: &'static str, value: String) {
        p.spawn(row(8.)).with_children(|p| {
            p.spawn(Node {
                width: px(if self.small { 120. } else { 150. }),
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

    fn every_topic() -> impl Iterator<Item = Topic> {
        let cards = Card::ALL.iter().map(|&c| Topic::Card(c));
        cards.chain(Article::ALL.iter().map(|&a| Topic::Article(a)))
    }

    #[test]
    fn every_page_has_its_own_square_picture_and_no_picture_is_left_over() {
        let dir = crate::asset_root().join("catalogue");
        let mut used = std::collections::BTreeSet::new();
        for topic in every_topic() {
            let file = format!("{}.png", topic.picture());
            let bytes = std::fs::read(dir.join(&file)).expect(&file);
            assert_eq!(&bytes[..8], b"\x89PNG\r\n\x1a\n", "{file}");
            assert_eq!(bytes[16..20], bytes[20..24], "{file} is not square");
            assert!(used.insert(file.clone()), "{file} is on two pages");
        }
        for file in std::fs::read_dir(dir).unwrap() {
            let file = file.unwrap().file_name().into_string().unwrap();
            assert!(used.contains(&file), "{file} is on no page");
        }
    }

    #[test]
    fn every_stand_in_picture_is_listed_as_still_to_paint() {
        let art = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../art/catalogue");
        let list = std::fs::read_to_string(art.join("README.md")).unwrap();
        let (_, table) = list.split_once("## No painting").unwrap();
        let (table, _) = table.split_once("\n## ").unwrap();
        let mut files: Vec<_> = std::fs::read_dir(&art)
            .unwrap()
            .map(|file| file.unwrap().file_name().into_string().unwrap())
            .filter(|name| name.ends_with(".jpg"))
            .collect();
        files.sort();
        let mut listed: Vec<_> = table
            .split('`')
            .filter(|name| name.ends_with(".jpg"))
            .collect();
        listed.sort();
        assert_eq!(files, listed);
    }

    #[test]
    fn article_numbers_come_only_from_facts_and_secrets_stay_out() {
        // Act two and three material. An article may only say what the city already knows.
        const SECRET: [&str; 9] = [
            "veil",
            "sleeper",
            "sunset",
            "calyx",
            "continuity",
            "station zero",
            "the tap",
            "archive",
            "cover-up",
        ];
        let (c, _) = Campaign::prototype();
        for topic in every_topic() {
            let mut texts = vec![topic.name().to_string()];
            for account in topic.accounts().into_iter().flatten() {
                texts.extend([account.words.into(), account.speaker.into()]);
            }
            if let Topic::Article(article) = topic {
                texts.push(article.text().into());
            }
            for text in &texts {
                assert!(!text.contains(|c: char| c.is_ascii_digit()), "{text}");
            }
            if let Topic::Article(article) = topic {
                texts.extend(
                    article
                        .facts(&c)
                        .into_iter()
                        .map(|(l, v)| format!("{l} {v}")),
                );
            }
            for text in texts {
                let lower = text.to_lowercase();
                for secret in SECRET {
                    assert!(!lower.contains(secret), "{secret} in {text}");
                }
            }
        }
    }

    #[test]
    fn accounts_come_from_different_people_and_every_faction_has_them() {
        for topic in every_topic() {
            if let Some([a, b]) = topic.accounts() {
                assert_ne!(a.speaker, b.speaker, "{}", topic.name());
            }
        }
        let factions = Drawer::Factions.topics(&[]);
        assert_eq!(factions.len(), sim::factions::TEAMS.len());
        assert!(factions.iter().all(|t| t.accounts().is_some()));
    }

    #[test]
    fn paging_visits_every_article_and_only_earned_cards() {
        let (c, _) = Campaign::prototype();
        let start = first_topic(&c);
        assert_eq!(start, Topic::Article(Article::Bureau));
        let mut seen = vec![start];
        loop {
            let next = adjacent_topic(&c, seen[seen.len() - 1], true);
            assert_eq!(adjacent_topic(&c, next, false), seen[seen.len() - 1]);
            if next == start {
                break;
            }
            seen.push(next);
        }
        assert_eq!(seen.len(), c.catalogue().len() + Article::ALL.len());
        assert!(seen.iter().all(|t| t.drawer() != Drawer::Creatures));
    }
}
