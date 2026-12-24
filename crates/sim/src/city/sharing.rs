//! Which faction knows which finding, and trading one away (ADR 0016, "Sharing"). The Bureau
//! is paid once for each finding, in funds, favour or gear. Whoever learns it may sell it on.
use super::*;
use crate::equipment::Pouch;
use crate::factions::{Cooperation, TEAMS};
use crate::issue::Gifts;
use crate::makers;
use crate::projects::Track;

/// Days before a faction makes up its mind about selling a finding on.
pub const RESALE_DAYS: u64 = 3;
/// Percent chance that a faction sells a finding on, and that a friend does.
pub const RESALE_CHANCE: u8 = 50;
pub const FRIEND_RESALE_CHANCE: u8 = 20;
/// Spread in the second buyer's home district when the finding is about horror matter.
pub const RESALE_SPREAD: u8 = 10;
/// Standing with whoever the finding belongs to, once another faction has it.
pub const EXPOSED_OWNER_STANDING: i32 = -5;

/// A finished finding that a faction would want.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Knowledge {
    Project(Project),
    /// U3.
    VatbornTissue,
    /// U8.
    HeatOrgan,
}

impl Knowledge {
    pub fn all() -> impl Iterator<Item = Self> {
        Project::ALL
            .into_iter()
            .map(Self::Project)
            .chain([Self::VatbornTissue, Self::HeatOrgan])
    }

    /// The number in `docs/design/research.md`, used in campaign journals. Never change one.
    pub fn code(self) -> &'static str {
        match self {
            Self::Project(project) => project.code(),
            Self::VatbornTissue => "U3",
            Self::HeatOrgan => "U8",
        }
    }

    pub fn from_code(code: &str) -> Option<Self> {
        Self::all().find(|k| k.code() == code)
    }

    pub fn track(self) -> Track {
        match self {
            Self::Project(project) => project.track(),
            Self::VatbornTissue | Self::HeatOrgan => Track::Unknown,
        }
    }

    /// Whether it tells part of the truth about the horror.
    pub fn is_horror(self) -> bool {
        self.track().is_exposed()
    }

    /// Whose gear it copies, or whose creature it takes apart. The owner already knows what
    /// is in it, and minds anyone else knowing.
    pub fn owner(self) -> Option<FactionId> {
        match self {
            // Amarant grows both.
            Self::VatbornTissue | Self::Project(Project::PlateGraft) => Some(BIOTECH_HOUSE),
            Self::Project(project) => Item::all()
                .find(|item| item.pattern() == Some(project))
                .and_then(makers::maker)
                .and_then(makers::Maker::faction),
            Self::HeatOrgan => None,
        }
    }

    /// What it teaches the patrols of whoever has it.
    pub fn gifts(self) -> Gifts {
        match self {
            Self::Project(project) => Gifts::of([project]),
            Self::VatbornTissue | Self::HeatOrgan => Gifts::default(),
        }
    }

    /// Whether it would hurt anyone to have it passed on.
    pub fn is_risky(self) -> bool {
        self.is_horror() || !self.gifts().is_empty()
    }

    pub fn price(self) -> i32 {
        match self.track() {
            Track::Starting => 10,
            Track::Conventional | Track::Unknown => 20,
            Track::Hybrid => 30,
        }
    }

    pub fn favour(self) -> i32 {
        match self.track() {
            Track::Starting => 2,
            Track::Conventional | Track::Unknown => 4,
            Track::Hybrid => 6,
        }
    }

    /// Pieces of gear it is worth.
    pub fn pieces(self) -> u32 {
        if self.track() == Track::Hybrid { 2 } else { 1 }
    }
}

/// What the Bureau takes for a finding.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Payment {
    Funds,
    Favour,
    /// The faction's own make (`Campaign::spare`).
    Gear,
}

impl Payment {
    pub const ALL: [Self; 3] = [Self::Funds, Self::Favour, Self::Gear];
}

/// Who has a finding besides the Bureau and its owner.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Audience {
    traded: bool,
    known: BTreeMap<FactionId, Learned>,
}

/// How a faction came by a finding.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Learned {
    /// Who sold it to them. `None` if it came from the Bureau.
    pub from: Option<FactionId>,
    /// The day they decide whether to sell it on. `None` once they have decided, or if they
    /// never will.
    pub decides: Option<u64>,
}

/// Where a faction has its headquarters.
pub fn home_district(faction: FactionId) -> Option<DistrictId> {
    Building::LANDMARKS
        .into_iter()
        .find(|b| b.owner(faction) == faction)
        .map(Building::district)
}

impl Campaign {
    /// Every finished finding, shared or not.
    pub fn findings(&self) -> impl Iterator<Item = Knowledge> + '_ {
        Knowledge::all().filter(|&k| self.finished(k))
    }

    fn finished(&self, finding: Knowledge) -> bool {
        match finding {
            Knowledge::Project(project) => self.researched(project),
            Knowledge::VatbornTissue => matches!(self.vatborn_research, Research::Complete(_)),
            Knowledge::HeatOrgan => matches!(self.heat_research, Research::Complete(_)),
        }
    }

    /// Whether `faction` has a finding, whoever it came from. Its owner always did.
    pub fn knows(&self, faction: FactionId, finding: Knowledge) -> bool {
        finding.owner() == Some(faction)
            || self
                .audiences
                .get(&finding)
                .is_some_and(|a| a.known.contains_key(&faction))
    }

    /// Everyone who got a finding from the Bureau or from each other, in id order.
    pub fn audience(&self, finding: Knowledge) -> impl Iterator<Item = (FactionId, Learned)> + '_ {
        let audience = self.audiences.get(&finding).into_iter();
        audience.flat_map(|a| a.known.iter().map(|(&f, &how)| (f, how)))
    }

    /// Whether the Bureau has already been paid for a finding.
    pub fn traded(&self, finding: Knowledge) -> bool {
        self.audiences.get(&finding).is_some_and(|a| a.traded)
    }

    /// `faction` gets a finding from the Bureau, paid for or not. Whoever owns it takes
    /// offence once, a finding about the horror costs secrecy, and the faction may sell it on.
    pub(super) fn learns(&mut self, faction: FactionId, finding: Knowledge) {
        if self.knows(faction, finding) {
            return;
        }
        let first = self.audience(finding).next().is_none();
        if let Some(owner) = finding.owner().filter(|_| first) {
            self.add_standing(owner, EXPOSED_OWNER_STANDING);
        }
        let decides = self.day().saturating_add(RESALE_DAYS);
        let how = Learned {
            from: None,
            decides: finding.is_risky().then_some(decides),
        };
        self.tell(faction, finding, how);
    }

    fn tell(&mut self, faction: FactionId, finding: Knowledge, how: Learned) {
        let audience = self.audiences.entry(finding).or_default();
        audience.known.insert(faction, how);
        if finding.is_horror() {
            self.pressure.leak(SALE_SECRECY);
        }
    }

    /// Who would pay for a finding: anyone who deals with the Bureau and lacks it.
    pub fn takers(&self, finding: Knowledge) -> Vec<FactionId> {
        if matches!(finding, Knowledge::Project(p) if self.papers_stolen(p)) {
            return Vec::new();
        }
        let deals = |f| Cooperation::from_standing(self.standing(f)) == Cooperation::Open;
        TEAMS
            .into_iter()
            .filter(|&f| deals(f) && !self.knows(f, finding))
            .collect()
    }

    /// The gear a faction makes and would part with: the first kind the Bureau can run out of.
    pub fn spare(&self, faction: FactionId) -> Option<Item> {
        Item::all().find(|&item| {
            let first = !matches!(item, Item::Belt(Pouch::Second, _));
            let maker = makers::patrol_maker(item).and_then(makers::Maker::faction);
            first
                && maker == Some(faction)
                && item.stock().is_some()
                && self.supply(item) != Supply::Unlimited
        })
    }

    /// The chance in percent that `faction` sells a finding on. Friends keep a confidence
    /// more often.
    pub fn resale_chance(&self, faction: FactionId) -> u8 {
        if self.standing(faction) >= FRIENDLY {
            FRIEND_RESALE_CHANCE
        } else {
            RESALE_CHANCE
        }
    }

    /// Who `holder` would sell a finding to: whoever it gets on with best that lacks it.
    pub fn resale_buyer(&self, finding: Knowledge, holder: FactionId) -> Option<FactionId> {
        TEAMS
            .into_iter()
            .filter(|&f| f != holder && !self.knows(f, finding))
            .max_by_key(|&f| {
                let turn = self.city_seed.wrapping_add(u64::from(f.0)) % 10;
                (self.politics.relation(holder, f), turn)
            })
    }

    /// Whether a finding can go to `faction` for `payment` today. The error is the first
    /// thing in the way.
    pub fn can_share(
        &self,
        finding: Knowledge,
        faction: FactionId,
        payment: Payment,
    ) -> Result<(), CityError> {
        if self.mission.is_some() {
            return Err(CityError::MissionUnderway);
        }
        if !self.finished(finding) {
            return Err(CityError::NoProject);
        }
        if self.traded(finding) {
            return Err(CityError::AlreadyShared);
        }
        let no_gear = payment == Payment::Gear && self.spare(faction).is_none();
        if !self.takers(finding).contains(&faction) || no_gear {
            return Err(CityError::NoTrade);
        }
        Ok(())
    }

    /// Trade a finding. It happens at once and cannot be undone. The Bureau keeps everything
    /// the finding gave it.
    pub fn share(
        &mut self,
        finding: Knowledge,
        faction: FactionId,
        payment: Payment,
    ) -> Result<(), CityError> {
        self.can_share(finding, faction, payment)?;
        match payment {
            Payment::Funds => self.funding = self.funding.saturating_add(finding.price()),
            Payment::Favour => self.add_standing(faction, finding.favour()),
            Payment::Gear => {
                let item = self.spare(faction).ok_or(CityError::NoTrade)?;
                self.web.receive(item, finding.pieces());
            }
        }
        self.learns(faction, finding);
        self.audiences.entry(finding).or_default().traded = true;
        self.remember(&[]);
        Ok(())
    }

    /// Each faction decides once. The roll has its own stream, so sharing never changes
    /// which cases open.
    pub(super) fn advance_sharing(&mut self, events: &mut Vec<CityEvent>) {
        let day = self.day();
        let mut due = Vec::new();
        for (&finding, audience) in &mut self.audiences {
            for (&seller, how) in &mut audience.known {
                if how.decides.is_some_and(|ready| day >= ready) {
                    how.decides = None;
                    due.push((finding, seller));
                }
            }
        }
        for (finding, seller) in due {
            if self.resale_roll(finding, seller) >= u64::from(self.resale_chance(seller)) {
                continue;
            }
            let Some(buyer) = self.resale_buyer(finding, seller) else {
                continue;
            };
            let how = Learned {
                from: Some(seller),
                decides: None,
            };
            self.tell(buyer, finding, how);
            if finding.is_horror()
                && let Some(district) = home_district(buyer)
            {
                self.pressure.add_spread(district, RESALE_SPREAD);
            }
            events.push(CityEvent::FindingSoldOn {
                finding,
                seller,
                buyer,
            });
        }
    }

    fn resale_roll(&self, finding: Knowledge, seller: FactionId) -> u64 {
        let name = finding.code().bytes().chain([seller.0]);
        let key = name.fold(0_u64, |key, b| key << 8 | u64::from(b));
        Rng::new(self.city_seed ^ key << 24).next_u64() % 100
    }

    /// What `faction` has learned that its patrols can use.
    pub fn gifts_to(&self, faction: FactionId) -> Gifts {
        let known = self.audiences.iter();
        let known = known.filter(|(_, a)| a.known.contains_key(&faction));
        Gifts::of(known.filter_map(|(&finding, _)| match finding {
            Knowledge::Project(project) => Some(project),
            Knowledge::VatbornTissue | Knowledge::HeatOrgan => None,
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sites::{CAISSON, PAX, SENATE};

    const AUTOPSY: Knowledge = Knowledge::Project(Project::WindowAutopsy);

    fn studied(seed: u64) -> Campaign {
        let (mut c, _) = Campaign::new(prototype_districts(), seed);
        c.web.complete(Project::WindowAutopsy);
        c.web.complete(Project::PlatePattern);
        c.heat_research = Research::Complete(DistrictId(0));
        c
    }

    #[test]
    fn news_of_the_horror_costs_secrecy_and_spreads_when_it_is_sold_on() {
        let mut sold = 0;
        for seed in 1..=30 {
            let mut c = studied(seed);
            let secrecy = c.secrecy();
            c.share(AUTOPSY, SENATE, Payment::Funds).unwrap();
            assert_eq!(c.secrecy(), secrecy - SALE_SECRECY);
            for _ in 1..RESALE_DAYS {
                c.wait().unwrap();
            }
            // The day is due: read the decision without the rest of the day.
            c.heat.advance(HOURS_PER_DAY);
            let mut news = Vec::new();
            let before = c.clone();
            c.advance_sharing(&mut news);
            let [CityEvent::FindingSoldOn { buyer, .. }] = news[..] else {
                assert_eq!(c.secrecy(), before.secrecy());
                continue;
            };
            sold += 1;
            assert_eq!(c.secrecy(), before.secrecy() - SALE_SECRECY);
            let district = home_district(buyer).unwrap();
            let spread = |c: &Campaign| c.conditions(district).spread;
            assert_eq!(spread(&c), spread(&before) + RESALE_SPREAD);
        }
        assert!(sold > 0 && sold < 30, "{sold}");
    }

    #[test]
    fn a_faction_that_learns_for_nothing_never_pays_but_another_still_can() {
        let mut c = studied(1);
        let secrecy = c.secrecy();
        c.learns(PAX, AUTOPSY);
        assert_eq!(c.secrecy(), secrecy - SALE_SECRECY);
        assert!(c.knows(PAX, AUTOPSY) && !c.traded(AUTOPSY));
        assert!(!c.takers(AUTOPSY).contains(&PAX));
        let again = c.clone();
        c.learns(PAX, AUTOPSY);
        assert_eq!(c, again, "nobody learns a thing twice");
        c.share(AUTOPSY, SENATE, Payment::Funds).unwrap();

        // The owner is offended once, however many people hear.
        let plate = Knowledge::Project(Project::PlatePattern);
        let before = c.standing(CAISSON);
        c.learns(PAX, plate);
        c.share(plate, SENATE, Payment::Funds).unwrap();
        assert_eq!(c.standing(CAISSON), before + EXPOSED_OWNER_STANDING);
    }

    #[test]
    fn every_faction_has_a_home_and_every_finding_its_own_code() {
        for faction in TEAMS {
            assert!(home_district(faction).is_some(), "{faction:?}");
        }
        for finding in Knowledge::all() {
            assert_eq!(Knowledge::from_code(finding.code()), Some(finding));
        }
        assert!(Knowledge::HeatOrgan.is_risky());
    }
}
