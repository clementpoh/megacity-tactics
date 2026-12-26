//! The Bureau's card catalogue (ADR 0050), which the player knows as the Daybook. The simulation decides which cards and lines
//! are earned. This file only words them: a card says how to deal with a thing, never
//! what it is. `articles` holds the pages about the city and the Bureau's work.
use super::loadout::branded;
use super::*;
use sim::{
    ap::UNITS_PER_AP,
    catalogue::{Card, Entry, Fact, Learned, Line, Subject},
    city::Milestone,
    crews::Crew,
    equipment::{Item, MainWeapon},
    ranged::ShotMode,
};

mod articles;
mod gear;
mod hired;
use articles::Article;

/// A page of the catalogue. Creature cards are earned, a hired group's page waits until
/// the Bureau meets it, and a few articles wait for the event they describe. The rest are there from the first day.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::city) enum Topic {
    Card(Card),
    Article(Article),
    Crew(Crew),
    /// An item, from the first pouch if it goes on the belt.
    Item(Item),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Drawer {
    Creatures,
    Field,
    Weapons,
    Armour,
    Belt,
    Bureau,
    Factions,
    Hired,
    City,
}

impl Drawer {
    const ALL: [Self; 9] = [
        Self::Creatures,
        Self::Field,
        Self::Weapons,
        Self::Armour,
        Self::Belt,
        Self::Bureau,
        Self::Factions,
        Self::Hired,
        Self::City,
    ];

    fn title(self) -> &'static str {
        match self {
            Self::Creatures => "Creatures",
            Self::Field => "Field manual",
            Self::Weapons => "Weapons",
            Self::Armour => "Armour and packs",
            Self::Belt => "Belt",
            Self::Bureau => "The Bureau",
            Self::Factions => "Factions",
            Self::Hired => "Hired hands",
            Self::City => "The city",
        }
    }

    fn topics(self, pages: &[Page]) -> impl Iterator<Item = Topic> {
        let topics = pages.iter().map(|page| page.topic);
        topics.filter(move |t| t.drawer() == self)
    }
}

/// A page the campaign has, and how much is on it.
#[derive(Clone, Copy)]
struct Page {
    topic: Topic,
    revision: usize,
    /// What was on it on day one. Nothing, for a page that arrived later.
    issued: usize,
}

/// The pages the campaign has, in drawer order.
fn pages(c: &Campaign) -> Vec<Page> {
    let articles = Article::ALL.iter().map(|&a| Topic::Article(a));
    let crews = Crew::ALL.into_iter().map(Topic::Crew);
    let articles = articles.chain(crews).filter_map(|topic| {
        let waits = topic.waits_for();
        let open = waits.is_none_or(|m| c.reached(m).is_some());
        open.then_some((topic, 1, waits.is_none()))
    });
    let cards = c.catalogue().into_iter().map(|entry| {
        let text = 1 + entry.lines.len();
        (Topic::Card(entry.card), text, entry.file.is_none())
    });
    let gear = gear::listed(c).map(|item| (Topic::Item(item), 1, item.invention().is_none()));
    let mut pages: Vec<_> = articles
        .chain(cards)
        .chain(gear)
        .map(|(topic, text, issued)| Page {
            topic,
            revision: text + usize::from(topic.heard(c).is_some()),
            issued: if issued { text } else { 0 },
        })
        .collect();
    pages.sort_by_key(|page| page.topic.drawer() as usize);
    pages
}

/// How much of each page the player has read, by the name of its picture, and which new
/// equipment they have looked at. Pages only ever
/// gain text, so more of it than last time is news. Saved beside the journal's history,
/// because reading is not a campaign command.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Bookmarks(std::collections::BTreeMap<String, usize>);

/// Beside the names of catalogue pages, which have no slash.
fn gear_page(item: Item) -> String {
    format!("gear/{}", item.key())
}

impl Bookmarks {
    pub(in crate::city) fn read(&mut self, c: &Campaign, topic: Topic) {
        if let Some(page) = pages(c).iter().find(|page| page.topic == topic) {
            self.0.insert(topic.key(), page.revision);
        }
    }

    /// An item that research or a recovery added and nobody has looked at yet.
    pub(in crate::city) fn new_gear(&self, c: &Campaign, item: Item) -> bool {
        item.invention().is_some()
            && !matches!(c.supply(item), sim::city::Supply::Locked(_))
            && !self.0.contains_key(&gear_page(item))
    }

    pub(in crate::city) fn look_at(&mut self, item: Item) {
        self.0.insert(gear_page(item), 1);
    }

    fn is_news(&self, page: &Page) -> bool {
        let read = self.0.get(&page.topic.key()).copied();
        page.revision > read.unwrap_or(page.issued)
    }

    /// New and changed pages, in drawer order.
    pub(super) fn news(&self, c: &Campaign) -> Vec<Topic> {
        let pages = pages(c).into_iter();
        pages.filter(|p| self.is_news(p)).map(|p| p.topic).collect()
    }

    /// Where the book falls open: at the first new page, if there is one.
    pub(in crate::city) fn opening(&self, c: &Campaign) -> Topic {
        let news = self.news(c).first().copied();
        news.unwrap_or_else(|| first_topic(c))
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
            Self::Crew(_) => Drawer::Hired,
            Self::Card(card) => match card.subject() {
                Subject::Creature => Drawer::Creatures,
                Subject::Weapon => Drawer::Weapons,
                Subject::Surface => Drawer::Field,
            },
            Self::Item(item) => gear::drawer(item),
        }
    }

    fn name(self) -> &'static str {
        match self {
            Self::Article(article) => article.name(),
            Self::Crew(crew) => hired::name(crew),
            Self::Card(card) => name(card),
            Self::Item(item) => super::loadout::name(item),
        }
    }

    /// The item on the page, which lends it the picture from the equipment screen if it has
    /// no painting of its own.
    fn item(self) -> Option<Item> {
        match self {
            Self::Card(Card::Carbine) => Some(Item::Main(MainWeapon::Carbine)),
            Self::Item(item) => Some(item),
            Self::Card(_) | Self::Article(_) | Self::Crew(_) => None,
        }
    }

    /// The file in `assets/catalogue`, cut by `scripts/crop_catalogue.py`.
    fn picture(self) -> Option<&'static str> {
        match self {
            Self::Article(article) => Some(article.picture()),
            Self::Crew(crew) => Some(crew.key()),
            Self::Card(card) => Some(picture(card)),
            Self::Item(item) => gear::picture(item),
        }
    }

    /// The page's name in the save. It must never change. An item shares its mark with its
    /// card on the equipment screen, so it is new in both places or in neither.
    fn key(self) -> String {
        match self {
            Self::Article(article) => article.picture().into(),
            Self::Crew(crew) => crew.key().into(),
            Self::Card(card) => picture(card).into(),
            Self::Item(item) => gear_page(item),
        }
    }

    fn accounts(self) -> Option<[Account; 2]> {
        match self {
            Self::Article(article) => article.accounts(),
            Self::Crew(crew) => Some(hired::accounts(crew)),
            Self::Card(card) => accounts(card),
            Self::Item(_) => None,
        }
    }

    fn later(self) -> Option<(Milestone, Account)> {
        match self {
            Self::Article(article) => article.later(),
            Self::Crew(crew) => Some((Milestone::Talked(crew), hired::noticed(crew))),
            Self::Card(card) => later(card),
            Self::Item(_) => None,
        }
    }

    /// What has to happen before the page exists. A card is earned by its own rules.
    fn waits_for(self) -> Option<Milestone> {
        match self {
            Self::Article(article) => article.waits_for(),
            Self::Crew(crew) => Some(Milestone::Met(crew)),
            Self::Card(_) | Self::Item(_) => None,
        }
    }

    /// The words of a page that is not a card.
    fn text(self) -> Option<&'static str> {
        match self {
            Self::Article(article) => Some(article.text()),
            Self::Crew(crew) => Some(hired::text(crew)),
            Self::Item(item) => Some(gear::description(item)),
            Self::Card(_) => None,
        }
    }

    fn facts(self, c: &Campaign) -> Vec<(&'static str, String)> {
        match self {
            Self::Article(article) => article.facts(c),
            Self::Crew(crew) => hired::facts(crew, c),
            Self::Card(_) => self.item().map(|i| gear::stock(c, i)).unwrap_or_default(),
            Self::Item(item) => gear::lines(c, item),
        }
    }

    /// The later quote, once the campaign has reached its event, and the day it came.
    fn heard(self, c: &Campaign) -> Option<(u64, Account)> {
        let (milestone, account) = self.later()?;
        Some((c.reached(milestone)?, account))
    }
}

fn later(card: Card) -> Option<(Milestone, Account)> {
    match card {
        Card::Silt => Some((
            Milestone::Published,
            said(
                "Conservancy meter reader",
                "The meter ran backwards that night. I wrote it down as a fault.",
            ),
        )),
        Card::Window => Some((
            Milestone::Testimony,
            said(
                "Neighbour of the deceased",
                "Same voice, same jokes. For a month nobody noticed.",
            ),
        )),
        Card::Stoker => Some((
            Milestone::HeatOrganStudied,
            said(
                "Bureau laboratory",
                "No fuel and no furnace. The sample is still warm.",
            ),
        )),
        Card::Vatborn => Some((
            Milestone::BodyClaimed,
            said(
                "Lio Ferrant, House Amarant",
                "We have never made such a thing, and it belongs to us.",
            ),
        )),
        Card::Bulwark
        | Card::Borer
        | Card::Husk
        | Card::Murmuration
        | Card::Carbine
        | Card::Water
        | Card::LiveWater
        | Card::Fire
        | Card::Steam
        | Card::Oil
        | Card::Foam
        | Card::Gas => None,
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
        Card::Borer => "borer",
        Card::Husk => "husk",
        Card::Murmuration => "murmuration",
        Card::Water => "water",
        Card::LiveWater => "live-water",
        Card::Fire => "fire",
        Card::Steam => "steam",
        Card::Oil => "oil",
        Card::Foam => "foam",
        Card::Gas => "gas",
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
        Card::Murmuration => Some([
            said(
                "Parks and Terraces notice",
                "The ornamental flock is being retrained. Visitors are asked not to carry seed.",
            ),
            said(
                "Gardener, upper terrace",
                "I have fed those birds for nine years. They all turned their heads at the same moment.",
            ),
        ]),
        Card::Husk => Some([
            said(
                "Skyward Combine",
                "Livestock, imported under licence. The licence is being located.",
            ),
            said(
                "Night porter, ship gates",
                "I signed for a crate with nothing alive in it. It let itself out.",
            ),
        ]),
        Card::Borer => Some([
            said(
                "Caisson Syndicate",
                "Subsidence. The ground settles, and so will the claim.",
            ),
            said(
                "Tunnel foreman, Caisson works",
                "Subsidence goes down. This came sideways, and it stopped when we did.",
            ),
        ]),
        Card::Carbine
        | Card::Water
        | Card::LiveWater
        | Card::Fire
        | Card::Steam
        | Card::Oil
        | Card::Foam
        | Card::Gas => None,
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
        Card::Borer => "Borer",
        Card::Husk => "Husk",
        Card::Murmuration => "Murmuration",
        Card::Water => "Water",
        Card::LiveWater => "Live water",
        Card::Fire => "Fire",
        Card::Steam => "Steam",
        Card::Oil => "Oil",
        Card::Foam => "Foam",
        Card::Gas => "Leaking gas",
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
        Card::Murmuration => {
            "The garden city's own birds, crested and well fed. They came over the wall as if one thing had thrown them."
        }
        Card::Husk => {
            "Some kind of grazing animal, long starved. We shot it, and it fell, and then it got up lighter than before."
        }
        Card::Borer => {
            "We heard it before we saw it, grinding behind the plaster. Then there was a hole where the wall had been."
        }
        Card::Water => "Burst mains and flooded floors. Keep it away from cut cables.",
        Card::LiveWater => "Water with a live cable in it. Do not send anyone in to check.",
        Card::Fire => "It takes hold of timber and anyone standing too close.",
        Card::Steam => "A white wall to hide behind. It hides them as well.",
        Card::Oil => {
            "Slow going underfoot. Nobody should be standing in it when the shooting starts."
        }
        Card::Foam => "Watershed's answer to a fire. It ruins the carpet and saves the building.",
        Card::Gas => "A yellow haze from a cracked line. Shut the valve, or be elsewhere.",
    }
}

pub(super) fn ap(units: u16) -> String {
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
                ShotMode::Sidearm => "Sidearm shot",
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
        Fact::Digs { ap_units, damage } => (
            "Digging",
            format!(
                "{damage} damage a bite to a wall or the floor under it, for {}. You can hear it",
                ap(ap_units)
            ),
        ),
        Fact::HideStops(n) => ("Hide", format!("Takes {n} off each hit")),
        Fact::HideFailsOffItsFeet => (
            "Off its feet",
            "Every hit lands in full. Live water or a fall puts it down".into(),
        ),
        Fact::FliesOverWalls {
            ap_units,
            tiles,
            level,
        } => (
            "Flight",
            format!(
                "{} to any clear tile within {tiles}, over walls and between floors. A level counts as {level} tiles",
                ap(ap_units)
            ),
        ),
        Fact::OneBirdPerHit => (
            "Each hit",
            "Takes one bird, however hard it is. A shotgun or a blast takes more".into(),
        ),
        Fact::WeakensWithLosses => (
            "Fewer birds",
            "Do less. Half the birds left, rounded up, is its damage".into(),
        ),
        Fact::ScatteredByFire => ("Fire", "Scatters the whole flock".into()),
        Fact::KeepsFromFire(tiles) => (
            "Near a fire",
            format!(
                "It never lands within {tiles} tiles of one. Standing beside a fire keeps it off"
            ),
        ),
        Fact::OffTheGround => (
            "In the air",
            "Water, live water, shoves and falls do nothing to it".into(),
        ),
        Fact::WalksOn => (
            "Killed",
            "Gets up as a shell. No hit hurts it after that".into(),
        ),
        Fact::ShellPace(times) => (
            "Its shell",
            format!("Pays {times} times the AP for each step, and strikes as before"),
        ),
        Fact::ShellNotCounted => (
            "The mission",
            "Does not wait for a shell. Kill the Husk last".into(),
        ),
        Fact::ShellBreaks => ("What stops a shell", "Fire or live water".into()),
        Fact::ShellWalksIntoHazards => (
            "Its way",
            "The shortest. A shell walks into fire and live water".into(),
        ),
        Fact::DoesNotBurn => ("Fire", "Does nothing to it".into()),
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
        Fact::StepFactor(n) => ("Steps onto it", format!("Cost {n}× AP")),
        Fact::LightsAllAtOnce => ("Fire or a spark", "Lights every joined cell at once".into()),
        Fact::BurnsFor(rounds) => ("Once lit", format!("Burns for {}", count(rounds, "round"))),
        Fact::WaterLeavesItBurning => ("Water", "Does not put it out. Foam does".into()),
        Fact::PutsOutFire => ("Fire and oil", "Smothers both, and raises no steam".into()),
        Fact::CoversLiveWater => ("Live water", "Safe to cross where foam covers it".into()),
        Fact::FlashDamage(n) => ("When lit", format!("{n} damage to everyone in the cloud")),
        Fact::HangsAfterLeak(rounds) => (
            "After the leak stops",
            format!("Hangs for {}", count(rounds, "round")),
        ),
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
        Fact::AimedShotFindsGap => (
            "Aimed shots",
            "Find the gap in the plates and do full damage from the front".into(),
        ),
        Fact::MarkedInACrowd => (
            "In a crowd",
            "Marked before it turns, once an agent can see it".into(),
        ),
        Fact::MarkedUnderWater => ("In the water", "The cell where it waits is marked".into()),
        Fact::MarkedThroughWalls => ("Behind walls", "Marked wherever it is".into()),
        Fact::ShellStepsMarked => (
            "The shell",
            "The tiles it will walk next are marked while an agent can see it".into(),
        ),
        Fact::AimedShotFindsLead => (
            "Aimed shots",
            "Pick out the lead bird. A hit scatters the whole flock".into(),
        ),
        Fact::BlocksSight => ("Sight", "Nobody sees through it".into()),
        Fact::SmokeBlocksSight => ("While it burns", "Nobody sees through the smoke".into()),
    }
}

/// Open on what the Bureau has met, or on the Bureau itself before it has met anything.
fn first_topic(c: &Campaign) -> Topic {
    let first = Drawer::Creatures.topics(&pages(c)).next();
    first.unwrap_or(Topic::Article(Article::Bureau))
}

/// The next page the campaign can open, in drawer order.
pub(in crate::city) fn adjacent_topic(c: &Campaign, topic: Topic, next: bool) -> Topic {
    let order = pages(c);
    let Some(i) = order.iter().position(|page| page.topic == topic) else {
        return first_topic(c);
    };
    order[(i + if next { 1 } else { order.len() - 1 }) % order.len()].topic
}

fn marked(name: &str, news: bool) -> String {
    let mark = if news { "• " } else { "" };
    format!("{mark}{name}")
}

impl Layout {
    pub(in crate::city::hud) fn catalogue(
        &self,
        commands: &mut Commands,
        city: &CityLayer,
        topic: Topic,
    ) {
        let c = &city.campaign;
        let (pages, unread) = (pages(c), city.bookmarks.news(c));
        let wrapped = || Node {
            flex_wrap: FlexWrap::Wrap,
            row_gap: px(if self.small { 2. } else { 5. }),
            ..row(6.)
        };
        self.wide_sheet(commands, 1040., |p| {
            p.spawn(Node {
                justify_content: JustifyContent::SpaceBetween,
                ..row(6.)
            })
            .with_children(|p| {
                p.spawn(self.label("The Daybook", 25., INK, true));
                p.spawn(row(6.)).with_children(|p| {
                    self.button(p, Action::Previous, "‹ Prev");
                    self.button(p, Action::Next, "Next ›");
                    self.button(p, Action::Back, "Headquarters");
                });
            });
            p.spawn(wrapped()).with_children(|p| {
                for drawer in Drawer::ALL {
                    // An empty drawer would announce that there is something to find.
                    let Some(first) = drawer.topics(&pages).next() else {
                        continue;
                    };
                    let news = unread.iter().copied().find(|t| t.drawer() == drawer);
                    let title = marked(drawer.title(), news.is_some());
                    let target = news.unwrap_or(first);
                    self.tab(p, drawer == topic.drawer(), target, title);
                }
            });
            rule(p);
            p.spawn(wrapped()).with_children(|p| {
                for other in topic.drawer().topics(&pages) {
                    let name = marked(other.name(), unread.contains(&other));
                    self.tab(p, other == topic, other, name);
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
                        let faction = match topic {
                            Topic::Article(article) => article.faction().map(|(f, _)| f),
                            _ => topic.item().and_then(|i| c.maker(i)?.faction()),
                        };
                        if let Some(crest) = faction.and_then(Crest::of) {
                            let size = if self.small { 28. } else { 40. };
                            p.spawn(self.symbols.crest(crest, size));
                        }
                        if let Topic::Crew(crew) = topic {
                            let size = if self.small { 28. } else { 40. };
                            self.mark(p, Mark::Patch(crew), size, WHITE);
                        }
                        p.spawn(self.label(topic.name(), 22., INK, true));
                    });
                    if let Some(day) = topic.waits_for().and_then(|m| c.reached(m)) {
                        p.spawn(self.label(format!("Added day {day}"), 15., GREEN, true));
                    }
                    if let Some(text) = topic.text() {
                        p.spawn(self.label(text, 17., INK, false));
                    }
                    if let Topic::Card(card) = topic
                        && let Some(entry) = c.catalogue().iter().find(|e| e.card == card)
                    {
                        self.card(p, entry);
                    }
                    for (label, value) in topic.facts(c) {
                        self.fact(p, label, value);
                    }
                    self.accounts(p, topic, c);
                });
                let side = if self.small { 200. } else { 320. };
                let square = Node {
                    width: px(side),
                    height: px(side),
                    flex_shrink: 0.,
                    border: UiRect::all(px(2)),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    ..default()
                };
                if let Some(picture) = topic.picture() {
                    if let Some(server) = &self.pictures {
                        p.spawn((
                            ImageNode::new(server.load(format!("catalogue/{picture}.png"))),
                            square,
                            BorderColor::all(RULE),
                        ));
                    }
                } else if let Some(item) = topic.item() {
                    p.spawn((square, BorderColor::all(RULE), BackgroundColor(CARD)))
                        .with_child(self.symbols.gear(item, side * 0.85));
                }
            });
        });
    }

    fn tab(&self, p: &mut ChildSpawnerCommands, open: bool, topic: Topic, text: String) {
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

    fn accounts(&self, p: &mut ChildSpawnerCommands, topic: Topic, c: &Campaign) {
        let first = topic.accounts().into_iter().flatten().map(|a| (None, a));
        let later = topic.heard(c).map(|(day, a)| (Some(day), a));
        let accounts: Vec<_> = first.chain(later).collect();
        if accounts.is_empty() {
            return;
        }
        rule(p);
        p.spawn(self.label("WHAT PEOPLE SAY", 13., SEAL, true));
        for (day, account) in accounts {
            let speaker = match day {
                Some(day) => format!("{} · Day {day}", account.speaker),
                None => account.speaker.into(),
            };
            p.spawn(Node {
                flex_wrap: FlexWrap::Wrap,
                ..row(8.)
            })
            .with_children(|p| {
                p.spawn(self.label(format!("“{}”", account.words), 16., INK, false));
                p.spawn(self.label(speaker, 13., GREEN, true));
            });
        }
    }

    /// The headquarters button. It opens the first new page when there is one.
    pub(super) fn catalogue_button(&self, p: &mut ChildSpawnerCommands, city: &CityLayer) {
        let news = city.bookmarks.news(&city.campaign);
        self.button(
            p,
            Action::Catalogue(city.bookmarks.opening(&city.campaign)),
            match news.len() {
                0 => "Daybook".into(),
                n => format!("Daybook · {n} new"),
            },
        );
    }

    /// The morning mail's note about pages that are new or have changed.
    pub(super) fn catalogue_note(&self, p: &mut ChildSpawnerCommands, city: &CityLayer) {
        const NAMED: usize = 3;
        let news = city.bookmarks.news(&city.campaign);
        let Some(&first) = news.first() else {
            return;
        };
        let names: Vec<_> = news.iter().take(NAMED).map(|t| t.name()).collect();
        let more = match news.len().saturating_sub(NAMED) {
            0 => String::new(),
            n => format!(" and {n} more"),
        };
        rule(p);
        p.spawn(Node {
            justify_content: JustifyContent::SpaceBetween,
            ..row(8.)
        })
        .with_children(|p| {
            let note = format!("New in the Daybook: {}{more}", names.join(", "));
            p.spawn(self.label(note, 15., GREEN, true));
            self.button(p, Action::Catalogue(first), "Read");
        });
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
            .partition(|l| matches!(l.learned, Learned::Study | Learned::Finding(_)));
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
        cards
            .chain(Article::ALL.iter().map(|&a| Topic::Article(a)))
            .chain(Crew::ALL.into_iter().map(Topic::Crew))
            .chain(gear::all().map(Topic::Item))
    }

    #[test]
    fn every_page_has_its_own_square_picture_and_no_picture_is_left_over() {
        let dir = crate::asset_root().join("catalogue");
        let mut used = std::collections::BTreeSet::new();
        for topic in every_topic() {
            let Some(picture) = topic.picture() else {
                // The equipment sheet has its own test.
                assert!(topic.item().is_some(), "{}", topic.name());
                continue;
            };
            let file = format!("{picture}.png");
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
            let later = topic.later().map(|(_, account)| account);
            for account in topic.accounts().into_iter().flatten().chain(later) {
                texts.extend([account.words.into(), account.speaker.into()]);
            }
            texts.extend(topic.text().map(String::from));
            for text in &texts {
                assert!(!text.contains(|c: char| c.is_ascii_digit()), "{text}");
            }
            let facts = topic.facts(&c).into_iter();
            texts.extend(facts.map(|(l, v)| format!("{l} {v}")));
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
            let name = topic.name();
            if let Some([a, b]) = topic.accounts() {
                assert_ne!(a.speaker, b.speaker, "{name}");
                if let Some((_, later)) = topic.later() {
                    assert!(![a.speaker, b.speaker].contains(&later.speaker), "{name}");
                }
            } else {
                // A later quote has to have something to disagree with.
                assert!(topic.later().is_none(), "{name}");
            }
        }
        let factions: Vec<_> = every_topic()
            .filter(|t| t.drawer() == Drawer::Factions)
            .collect();
        assert_eq!(factions.len(), sim::factions::TEAMS.len());
        assert!(factions.iter().all(|t| t.accounts().is_some()));
    }

    #[test]
    fn paging_visits_only_issued_articles_and_earned_cards() {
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
        let waiting = Article::ALL.iter().filter(|a| a.waits_for().is_some());
        let issued = Article::ALL.len() - waiting.count();
        assert_eq!(
            seen.len(),
            c.catalogue().len() + issued + gear::listed(&c).count()
        );
        assert!(seen.iter().all(|t| t.drawer() != Drawer::Creatures));
    }

    /// A win whose team saw `crew`, in whichever case is open.
    fn meet(c: &mut Campaign, crew: Crew) {
        use sim::{
            battle::{Battle, Outcome, Side, Unit},
            grid::GridPos,
            replay::SimState,
            results::mission_report,
            turn::UnitId,
        };
        let at = |x| GridPos { x, y: 13, z: 0 };
        let units = vec![
            Unit::new(UnitId(1), Side::Squad, at(9), 8, 9),
            Unit::new(UnitId(2), Side::Enemy, at(11), 8, 1),
        ];
        let map = sim::prototype_map::prototype_map();
        let state = SimState::mission(map, 1, Battle::new(units).with_crew(crew), 0);
        let mut wards = c.districts().iter();
        let open = wards.find(|d| c.incident(d.id).is_some()).unwrap().id;
        let plan = c.launch(open).unwrap();
        let mut report = mission_report(&c.start_operation(plan), plan.context);
        report.outcome = Some(Outcome::SquadWon);
        report.field = None;
        report.encounters = mission_report(&state, plan.context).encounters;
        let squad = plan.lineup.into_iter().flat_map(|l| l.members());
        report.soldiers = squad
            .map(|s| sim::soldiers::Service::returned(s, 0, false))
            .collect();
        c.debrief(&report).unwrap();
    }

    #[test]
    fn a_hired_group_has_a_page_once_a_team_has_met_it() {
        let (mut c, _) = Campaign::prototype();
        let hired = |c: &Campaign| Drawer::Hired.topics(&pages(c)).collect::<Vec<_>>();
        assert!(hired(&c).is_empty(), "nothing hints that they exist");
        meet(&mut c, Crew::Sumpers);
        assert_eq!(hired(&c), [Topic::Crew(Crew::Sumpers)]);
        let news = Bookmarks::default().news(&c);
        assert!(news.contains(&Topic::Crew(Crew::Sumpers)));
        assert!(Topic::Crew(Crew::Sumpers).heard(&c).is_none(), "not yet");
    }

    #[test]
    fn a_hired_groups_page_never_says_who_pays_and_evenhands_keeps_its_secret() {
        let (c, _) = Campaign::prototype();
        let words = |topic: Topic| {
            let mut all: Vec<String> = topic.text().map(String::from).into_iter().collect();
            all.extend(topic.facts(&c).into_iter().map(|(_, value)| value));
            for a in topic.accounts().into_iter().flatten() {
                all.push(a.words.into());
            }
            all.join(" ").to_lowercase()
        };
        let clients = ["reserve", "wellspring", "skyward", "amarant"];
        for crew in Crew::ALL {
            let page = words(Topic::Crew(crew));
            for client in clients.into_iter().chain(["evenhand"]) {
                assert!(!page.contains(client), "{client} on {crew:?}");
            }
        }
        let lender = Topic::Article(Article::Evenhand);
        assert!(!words(lender).contains("tally"));
        assert_ne!(lender.drawer(), Drawer::Hired);
        let (needs, _) = lender.later().unwrap();
        assert_eq!(needs, Milestone::LenderProven);
    }

    #[test]
    fn an_event_adds_its_page_and_a_quote_and_both_are_news_until_read() {
        use sim::{battle::Outcome, heat::EXPOSE_AT, results::mission_report};
        let (mut c, _) = Campaign::prototype();
        let mut bookmarks = Bookmarks::default();
        assert!(bookmarks.news(&c).is_empty(), "day one is not news");

        let mut wards = c.districts().iter();
        let open = wards.find(|d| c.incident(d.id).is_some()).unwrap().id;
        let plan = c.launch(open).unwrap();
        let mut report = mission_report(&c.start_operation(plan), plan.context);
        report.outcome = Some(Outcome::SquadWon);
        report.heat_added = EXPOSE_AT;
        report.field = None;
        let squad = plan.lineup.into_iter().flat_map(|l| l.members());
        report.soldiers = squad
            .map(|s| sim::soldiers::Service::returned(s, 0, false))
            .collect();
        c.debrief(&report).unwrap();

        let expected = [Article::Expose, Article::Panorama].map(Topic::Article);
        assert_eq!(bookmarks.news(&c), expected);
        bookmarks.read(&c, expected[0]);
        assert_eq!(bookmarks.news(&c), expected[1..]);
        bookmarks.read(&c, expected[1]);
        assert!(bookmarks.news(&c).is_empty());
    }
}
