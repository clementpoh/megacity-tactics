//! Running the research web (ADR 0016): the engineers' one project at a time, creature
//! studies beside it, and the stores that finished work fills.
use super::*;
use crate::battle::{GearReport, UnitKind};
use crate::equipment::{Belt, Item, Pouch, Slot};
use crate::makers;
use crate::projects::{Briefing, CaseStudy, GRAFT_STANDING, Project, SIGNALS_DAYS, Track};
use crate::prototype_map::BIOTECH_HOUSE;
use crate::soldiers::{GRAFT_COST, SoldierId};
use crate::staff::WEEK;
use std::collections::BTreeSet;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Web {
    /// Where the first sample for each study was recovered.
    samples: BTreeMap<Project, DistrictId>,
    /// Projects under way, with the day each is ready.
    working: BTreeMap<Project, u64>,
    done: BTreeSet<Project>,
    /// Items bought from their makers, on top of the first stock.
    bought: BTreeMap<Item, usize>,
    /// What missions and trades added to the stores, less what missions lost. Only items
    /// with a fixed stock are counted.
    moved: BTreeMap<Item, i32>,
    /// The last week in which the Ferrymen's restricted item was bought.
    smuggled: Option<u64>,
    no_smuggled_helmets: bool,
}

impl Web {
    pub(super) fn sell_one(&mut self, item: Item) {
        let n = self.moved.entry(item.stored()).or_default();
        *n = n.saturating_sub(1);
    }
    /// Gear that came in without being bought.
    pub(super) fn receive(&mut self, item: Item, count: u32) {
        let moved = self.moved.entry(item.stored()).or_default();
        *moved = moved.saturating_add_unsigned(count);
    }

    #[cfg(test)]
    pub(super) fn complete(&mut self, project: Project) {
        self.done.insert(project);
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProjectStatus {
    /// Nothing has opened it yet, so the player is not told about it.
    Hidden,
    Open,
    /// Days left.
    Working(u64),
    Complete,
}

/// What the stores can issue of one item.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Supply {
    /// Not invented yet. This project makes it.
    Locked(Project),
    Limited {
        /// Not held by anyone on the roster.
        free: usize,
        owned: usize,
    },
    /// Never runs short.
    Unlimited,
}

/// Creatures of `kind` that the squad brought down, dead or alive.
pub(super) fn bodies(report: &MissionReport, kind: UnitKind) -> usize {
    let taken = report.captives.iter().filter(|c| c.kind == kind).count();
    let defeated = usize::try_from(report.encounters.defeated(kind)).unwrap_or(usize::MAX);
    defeated.max(taken)
}

impl Campaign {
    pub fn project(&self, project: Project) -> ProjectStatus {
        let web = &self.web;
        if web.done.contains(&project) {
            return ProjectStatus::Complete;
        }
        if let Some(ready) = web.working.get(&project) {
            return ProjectStatus::Working(ready.saturating_sub(self.day()));
        }
        let sampled = project.track() != Track::Unknown || web.samples.contains_key(&project);
        let studied = project
            .case_study()
            .is_none_or(|s| matches!(self.case_study(s), Research::Complete(_)));
        // Having had one is enough, even if it was lost since.
        let seen = project
            .opened_by()
            .is_none_or(|item| web.bought.contains_key(&item) || web.moved.contains_key(&item));
        if sampled && studied && seen && project.parents().iter().all(|p| web.done.contains(p)) {
            ProjectStatus::Open
        } else {
            ProjectStatus::Hidden
        }
    }

    pub fn case_study(&self, study: CaseStudy) -> Research {
        match study {
            CaseStudy::HeatOrgan => self.heat_research(),
            CaseStudy::VatbornTissue => self.vatborn_research(),
        }
    }

    pub fn researched(&self, project: Project) -> bool {
        self.web.done.contains(&project)
    }

    /// The one project other than a study that is under way at headquarters.
    pub fn workbench(&self) -> Option<Project> {
        self.web
            .working
            .keys()
            .copied()
            .find(|&p| p.track() != Track::Unknown && !self.is_placed(p))
    }

    /// The district that horror matter in this project came from. Its spread rises when
    /// the work starts.
    pub fn project_source(&self, project: Project) -> Option<DistrictId> {
        let studies = std::iter::once(&project).chain(project.parents());
        let case = project.case_study().map(|s| self.case_study(s));
        studies
            .filter_map(|p| self.web.samples.get(p).copied())
            .next()
            .or(match case {
                Some(Research::Complete(source)) => Some(source),
                _ => None,
            })
    }

    /// Whether `project` can start today. The error is the first thing in the way.
    pub fn can_research(&self, project: Project) -> Result<(), CityError> {
        self.office_available()?;
        if self.project(project) != ProjectStatus::Open {
            return Err(CityError::NoProject);
        }
        self.bench(project)?;
        if self.funding < self.project_cost(project) {
            return Err(CityError::InsufficientFunds);
        }
        Ok(())
    }

    /// Pay for a project and start it. A refused order changes nothing.
    pub fn research(&mut self, project: Project) -> Result<(), CityError> {
        self.can_research(project)?;
        let bench = self.bench(project)?;
        self.funding -= self.project_cost(project);
        if project.track() == Track::Unknown {
            self.take_notes(Knowledge::Project(project));
        }
        if project.track().is_exposed()
            && let Some(source) = self.project_source(project)
        {
            self.pressure.add_spread(source, self.study_spread());
        }
        let ready = self.day().saturating_add(self.project_days(project));
        self.web.working.insert(project, ready);
        self.place(project, bench);
        Ok(())
    }

    pub(super) fn advance_web(&mut self, events: &mut Vec<CityEvent>) {
        let day = self.day();
        let grafts = self.researched(Project::MuscleGrafts);
        let working = self.web.working.iter();
        let ready: Vec<_> = working
            .filter(|&(_, &ready)| day >= ready)
            .map(|(&project, _)| project)
            .collect();
        for project in ready {
            self.web.working.remove(&project);
            self.web.done.insert(project);
            events.push(CityEvent::ResearchFiled(project));
            self.leak(project, events);
        }
        if !grafts && self.researched(Project::MuscleGrafts) {
            self.add_standing(BIOTECH_HOUSE, GRAFT_STANDING);
            events.push(CityEvent::GraftsKnown {
                standing: GRAFT_STANDING,
            });
        }
    }

    /// Work in a wrecked room waits for the repair and is not lost.
    pub(super) fn hold_up_work(&mut self) {
        for room in Room::ALL
            .into_iter()
            .filter(|&r| self.headquarters.wrecked(r))
        {
            let bureau = &self.bureau;
            for (project, ready) in &mut self.web.working {
                if project.track().room() == Some(room) && !bureau.has_placed(*project) {
                    *ready = ready.saturating_add(1);
                }
            }
        }
    }

    /// Stop unfinished work. What it cost is gone, and it can be started again.
    pub(super) fn abandon(&mut self, project: Project) {
        self.web.working.remove(&project);
    }

    /// The first body of each kind, won or taken alive on ground the squad held.
    /// Returns the studies that this mission opened.
    pub(super) fn collect_samples(
        &mut self,
        district: DistrictId,
        report: &MissionReport,
        events: &mut Vec<CityEvent>,
    ) -> Vec<Project> {
        let mut opened = Vec::new();
        for kind in [
            UnitKind::Window,
            UnitKind::Silt,
            UnitKind::Bulwark,
            UnitKind::Borer,
            UnitKind::Husk(crate::battle::HuskState::Living),
            UnitKind::Murmuration,
        ] {
            if let Some(study) = Project::study_of(kind)
                && bodies(report, kind) > 0
                && !self.web.samples.contains_key(&study)
            {
                self.web.samples.insert(study, district);
                opened.push(study);
                events.push(CityEvent::SampleRecovered { study, district });
            }
        }
        opened
    }

    /// The only sample left the building. A finished study keeps its findings and the
    /// notes that its technology is built from.
    pub(super) fn lose_study(&mut self, study: Project) {
        if !self.web.done.contains(&study) {
            self.web.samples.remove(&study);
            self.web.working.remove(&study);
        }
    }

    pub(super) fn web_exposure(&self) -> u8 {
        let begun = self.web.working.keys().chain(&self.web.done);
        begun
            .filter(|&&p| p.track().is_exposed() && !self.has_notes(Knowledge::Project(p)))
            .fold(0, |sum: u8, _| sum.saturating_add(STUDY_EXPOSURE))
    }

    /// What a squad sent out today has been taught.
    pub(super) fn briefing(&self) -> Briefing {
        Briefing::of(self.web.done.iter().copied())
    }

    /// Days a new case waits for the Bureau.
    pub fn case_days(&self) -> u32 {
        let warning = if self.researched(Project::Signals) {
            SIGNALS_DAYS
        } else {
            0
        };
        INCIDENT_DAYS + warning
    }

    /// How many of `item` the Bureau owns, or `None` for ordinary issue.
    fn owned(&self, item: Item) -> Option<usize> {
        let moved = self.web.moved.get(&item.stored()).copied();
        let moved = moved.unwrap_or_default();
        if item.pattern().is_some_and(|p| self.can_make(p)) {
            return None;
        }
        let bought = self.web.bought.get(&item.stored()).copied();
        let bought = bought.unwrap_or_default();
        let first = match item {
            Item::Belt(_, Belt::SteamCanister) => self.roster.members().len(),
            // Someone else's, bought or taken before the Bureau can make its own.
            _ if item.invention().is_some_and(|p| !self.researched(p)) => bought,
            _ => item.stock()?.saturating_add(bought),
        };
        let change = usize::try_from(moved.unsigned_abs()).unwrap_or(usize::MAX);
        Some(if moved < 0 {
            first.saturating_sub(change)
        } else {
            first.saturating_add(change)
        })
    }

    /// How many agents on the roster carry `item`. Either belt slot counts.
    fn held(&self, item: Item) -> usize {
        let members = self.roster.members().iter();
        members
            .flat_map(|m| m.loadout.items())
            .filter(|held| held.stored() == item.stored())
            .count()
    }

    /// What the stores can issue of `item` today.
    pub fn supply(&self, item: Item) -> Supply {
        let owned = self.owned(item);
        if let Some(project) = item.invention()
            && !self.researched(project)
            && owned == Some(0)
        {
            return Supply::Locked(project);
        }
        owned.map_or(Supply::Unlimited, |owned| Supply::Limited {
            free: owned.saturating_sub(self.held(item)),
            owned,
        })
    }

    /// Settle the stores after a mission. The dead have already left the roster. If an agent
    /// still lists something the stores no longer own, they go back to ordinary issue: first
    /// whoever came home without it.
    pub(super) fn restock(&mut self, gear: &GearReport, events: &mut Vec<CityEvent>) {
        for (&item, &change) in &gear.changes {
            // Ordinary issue never runs short, and canisters follow the roster.
            if item.stock().is_none() || self.owned(item).is_none() {
                continue;
            }
            if item.is_secret() {
                self.lose_loan(item, &gear.parted, events);
                continue;
            }
            *self.web.moved.entry(item).or_default() += change;
            let count = change.unsigned_abs();
            events.push(if change < 0 {
                CityEvent::GearLost { item, count }
            } else {
                CityEvent::GearRecovered { item, count }
            });
            self.recall(item, &gear.parted, events);
        }
    }

    /// Whether the Bureau has this piece of secret technology now.
    pub fn on_loan(&self, item: Item) -> bool {
        item.is_secret() && self.owned(item).is_some_and(|n| n > 0)
    }

    /// Whether the Bureau has heard of `item`. An ally's secret technology is not mentioned to
    /// anybody else.
    pub fn knows_of(&self, item: Item) -> bool {
        !item.is_secret()
            || self.on_loan(item)
            || makers::maker(item)
                .and_then(makers::Maker::faction)
                .is_some_and(|owner| self.is_ally(owner))
    }

    /// Strike `item` off the books. It can be borrowed again.
    fn give_up_loan(&mut self, item: Item) {
        self.web.bought.remove(&item.stored());
    }

    /// A piece on loan did not come back from a mission.
    fn lose_loan(&mut self, item: Item, parted: &[(SoldierId, Item)], events: &mut Vec<CityEvent>) {
        let owner = makers::maker(item).and_then(makers::Maker::faction);
        let Some(owner) = owner.filter(|_| self.on_loan(item)) else {
            return;
        };
        self.give_up_loan(item);
        self.add_standing(owner, LOST_LOAN_STANDING);
        events.push(CityEvent::LoanLost {
            item,
            standing: LOST_LOAN_STANDING,
        });
        self.recall(item, parted, events);
    }

    /// Hand back whatever `owner` lent.
    pub(super) fn return_loans(&mut self, owner: FactionId) -> Vec<CityEvent> {
        let lent: Vec<Item> = Item::all()
            .filter(|&item| item == item.stored() && self.on_loan(item))
            .filter(|&item| makers::maker(item).and_then(makers::Maker::faction) == Some(owner))
            .collect();
        let mut events = Vec::new();
        for item in lent {
            self.give_up_loan(item);
            events.push(CityEvent::LoanReturned(item));
            self.recall(item, &[], &mut events);
        }
        events
    }

    /// Take `item` back from agents until the stores cover everyone who lists it: first from
    /// whoever parted with theirs.
    pub(super) fn recall(
        &mut self,
        item: Item,
        parted: &[(SoldierId, Item)],
        events: &mut Vec<CityEvent>,
    ) {
        while self
            .owned(item)
            .is_some_and(|owned| owned < self.held(item))
        {
            let gone = |id| {
                parted
                    .iter()
                    .any(|&(who, i)| who == id && i.stored() == item)
            };
            let holder = self
                .roster
                .members()
                .iter()
                .filter_map(|m| {
                    let mut slots = Slot::ALL.into_iter();
                    let slot = slots.find(|&s| m.loadout.item(s).stored() == item)?;
                    Some((!gone(m.soldier.id), m.soldier.id, slot))
                })
                .min_by_key(|&(kept, ..)| kept);
            let Some((_, agent, slot)) = holder else {
                break;
            };
            if !self.roster.equip(agent, Item::plain(slot)) {
                break;
            }
            events.push(CityEvent::Reissued { agent, lost: item });
        }
    }

    /// Who made the `item` in the stores. Until the Bureau has invented its own, any it holds
    /// were taken from a patrol.
    pub fn maker(&self, item: Item) -> Option<makers::Maker> {
        if item.invention().is_some_and(|p| !self.researched(p)) {
            makers::patrol_maker(item)
        } else {
            makers::maker(item)
        }
    }

    /// Whether the Bureau can buy one more `item` today, and what it costs. The error is the
    /// first thing in the way.
    pub fn can_buy(&self, item: Item) -> Result<i32, CityError> {
        let (seller, price) = self.quote(item)?;
        if seller
            .faction()
            .is_some_and(|f| self.standing(f) <= HOSTILE)
        {
            return Err(CityError::SupplierRefuses);
        }
        self.afford(price)
    }

    fn quote(&self, item: Item) -> Result<(makers::Maker, i32), CityError> {
        self.on_sale(item, self.price(item))
    }

    /// A seller's `terms` for one more `item`, if the Bureau can order today and could run
    /// short of it. `None` is a seller who has none.
    fn on_sale<T>(&self, item: Item, terms: Option<T>) -> Result<T, CityError> {
        self.office_available()?;
        terms
            .filter(|_| self.supply(item) != Supply::Unlimited)
            .ok_or(CityError::NotForSale)
    }

    fn afford(&self, price: i32) -> Result<i32, CityError> {
        if self.funding < price {
            return Err(CityError::InsufficientFunds);
        }
        Ok(price)
    }

    /// Buy one more from its maker for the stores, where it can be lost like the rest. Used
    /// belt items come back free between missions. That refill is a stopgap (ADR 0024,
    /// amended 2026-12-24).
    pub fn buy(&mut self, item: Item) -> Result<(), CityError> {
        let price = self.can_buy(item)?;
        self.deliver(item, price);
        Ok(())
    }

    /// Weeks since the Ferrymen first had restricted goods. `None` before that.
    fn smuggling_week(&self) -> Option<u64> {
        let days = self.day().checked_sub(makers::RESTRICTED_DAY)?;
        Some(days / WEEK)
    }

    /// Replay a campaign from before helmets.
    pub fn preserve_pre_helmets(&mut self) {
        self.web.no_smuggled_helmets = true;
    }

    /// The one restricted item that the Ferrymen have this week, as the stores count it.
    /// `None` once it is sold. Each campaign starts at its own place in the list.
    pub fn restricted_goods(&self) -> Option<Item> {
        let week = self.smuggling_week()?;
        let count = if self.web.no_smuggled_helmets {
            makers::RESTRICTED_BEFORE_HELMETS
        } else {
            makers::RESTRICTED.len()
        } as u64;
        let place = (self.city_seed % count + week) % count;
        makers::RESTRICTED
            .get(usize::try_from(place).ok()?)
            .copied()
            .filter(|_| self.web.smuggled != Some(week))
    }

    /// What the Ferrymen ask for one more `item` today, or `None` if they have none.
    pub fn smuggled_price(&self, item: Item) -> Option<i32> {
        if self.supply(item) == Supply::Unlimited {
            return None;
        }
        let restricted = self.restricted_goods() == Some(item.stored());
        makers::market_price(item).or(restricted.then_some(makers::RESTRICTED_PRICE))
    }

    /// Whether the Ferrymen can supply one more `item` today, and what it costs. They ask
    /// nothing about standing, and give nobody a friend's price.
    pub fn can_smuggle(&self, item: Item) -> Result<i32, CityError> {
        self.afford(self.on_sale(item, self.smuggled_price(item))?)
    }

    /// Buy one more from the Ferrymen, the way round a maker who refuses (ADR 0053).
    pub fn smuggle(&mut self, item: Item) -> Result<(), CityError> {
        let price = self.can_smuggle(item)?;
        if makers::market_price(item).is_none() {
            self.web.smuggled = self.smuggling_week();
        }
        self.deliver(item, price);
        self.mark(Milestone::Met(Crew::Ferrymen));
        Ok(())
    }

    /// Replay a belt item bought before makers could refuse.
    pub fn buy_pre_makers(&mut self, kind: Belt) -> Result<(), CityError> {
        let item = Item::Belt(Pouch::First, kind);
        let price = self.quote(item).and_then(|(_, price)| self.afford(price))?;
        self.deliver(item, price);
        Ok(())
    }

    fn deliver(&mut self, item: Item, price: i32) {
        self.funding -= price;
        *self.web.bought.entry(item.stored()).or_default() += 1;
    }

    /// Whether `id` can have muscle grafts today (research H6).
    pub fn can_graft(&self, id: SoldierId) -> Result<(), CityError> {
        self.clone().graft(id)
    }

    /// Operate on one agent. They keep the grafts for good.
    pub fn graft(&mut self, id: SoldierId) -> Result<(), CityError> {
        self.office_available()?;
        if !self.researched(Project::MuscleGrafts) {
            return Err(CityError::NotInvented);
        }
        self.afford(GRAFT_COST)?;
        if !self.roster.graft(id, self.day()) {
            return Err(CityError::NotFit);
        }
        self.funding -= GRAFT_COST;
        Ok(())
    }

    /// Give an agent an item from the stores. Loadouts are fixed during a mission.
    pub fn equip(&mut self, id: SoldierId, item: Item) -> Result<(), CityError> {
        self.office_available()?;
        let mut members = self.roster.members().iter();
        let worn = members.find(|m| m.soldier.id == id).map(|m| m.loadout);
        let carried = worn.is_some_and(|l| l.carries(item));
        match self.supply(item) {
            Supply::Locked(_) => return Err(CityError::NotInvented),
            Supply::Limited { free: 0, .. } if !carried => return Err(CityError::OutOfStock),
            Supply::Limited { .. } | Supply::Unlimited => {}
        }
        if worn.is_some_and(|l| !l.has_room(item)) {
            return Err(CityError::NoRoom);
        }
        if self.roster.equip(id, item) {
            Ok(())
        } else {
            Err(CityError::WrongSquad)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::equipment::{Armour, MainWeapon, Pouch};

    const RIFLE: Item = Item::Main(MainWeapon::MarksmanRifle);
    const PLATE: Item = Item::Armour(Armour::Plate);
    const SEALED: Item = Item::Armour(Armour::SealedSuit);

    fn settle(c: &mut Campaign, changes: &[(Item, i32)], parted: &[(u64, Item)]) -> Vec<CityEvent> {
        let mut events = Vec::new();
        let gear = GearReport {
            regarded: vec![],
            breaches: vec![],
            repairs: 0,
            replacements: 0,
            changes: changes.iter().copied().collect(),
            parted: parted.iter().map(|&(id, i)| (SoldierId(id), i)).collect(),
        };
        c.restock(&gear, &mut events);
        events
    }

    #[test]
    fn lost_gear_leaves_the_stores_and_captured_gear_joins_them() {
        let (mut c, _) = Campaign::prototype();
        let limited = |free, owned| Supply::Limited { free, owned };
        let carbine = Item::Main(MainWeapon::Carbine);
        let canister = Item::Belt(Pouch::First, Belt::SteamCanister);
        let news = settle(
            &mut c,
            &[(carbine, -2), (canister, -1), (RIFLE, -1), (PLATE, 2)],
            &[],
        );
        let lost = CityEvent::GearLost {
            item: RIFLE,
            count: 1,
        };
        let found = CityEvent::GearRecovered {
            item: PLATE,
            count: 2,
        };
        assert_eq!(news, [lost, found], "ordinary issue is not news");
        assert_eq!(c.supply(RIFLE), limited(1, 1));
        assert_eq!(c.supply(PLATE), limited(3, 3));
        // Buying replaces what was lost.
        c.buy(RIFLE).unwrap();
        assert_eq!(c.supply(RIFLE), limited(2, 2));
        assert_eq!(c.supply(carbine), Supply::Unlimited);
        // Bought charges and lost ones share one count.
        let charge = Item::Belt(Pouch::Second, Belt::BreachingCharge);
        c.buy(charge).unwrap();
        settle(&mut c, &[(charge.stored(), -2)], &[]);
        assert_eq!(c.supply(charge), limited(1, 1));
    }

    #[test]
    fn a_captured_suit_can_be_worn_before_the_bureau_knows_how_to_make_one() {
        let (mut c, _) = Campaign::prototype();
        assert_eq!(c.supply(SEALED), Supply::Locked(Project::SealedSuit));
        settle(&mut c, &[(SEALED, 1)], &[]);
        assert_eq!(c.supply(SEALED), Supply::Limited { free: 1, owned: 1 });
        c.equip(SoldierId(1), SEALED).unwrap();
        assert_eq!(c.maker(SEALED), Some(makers::Maker::Conservancy));
        c.web.done.insert(Project::SealedSuit);
        assert_eq!(c.maker(SEALED), Some(makers::Maker::Bureau));
        assert_eq!(c.supply(SEALED), Supply::Limited { free: 2, owned: 3 });
    }

    /// A campaign with the case files closed on a Stoker and a Vatborn, and funds to spend.
    fn studied() -> Campaign {
        let (mut c, _) = Campaign::prototype();
        c.heat_research = Research::Complete(DistrictId(1));
        c.vatborn_research = Research::Complete(DistrictId(2));
        for room in [Room::Quarters, Room::Workshop, Room::Laboratory] {
            c.funding = 1_000;
            c.restore(room).unwrap();
            for _ in 0..room.days() {
                c.wait().unwrap();
            }
        }
        c.funding = 1_000;
        // Cases nobody answered while the rooms were restored are not what this is about.
        c.standing.clear();
        c
    }

    fn finish(c: &mut Campaign, project: Project) -> Vec<CityEvent> {
        c.research(project).unwrap();
        c.funding = 1_000;
        let days = (0..project.days()).flat_map(|_| c.wait().unwrap());
        days.collect()
    }

    #[test]
    fn a_first_purchase_and_a_case_file_open_the_heat_cell_and_the_grafts() {
        let cell = Item::Main(MainWeapon::CellCarbine);
        let stim = Item::Belt(Pouch::First, Belt::FieldStim);
        for (item, human, hybrid, source) in [
            (cell, Project::CellCarbine, Project::HeatCell, 1),
            (stim, Project::FieldStims, Project::MuscleGrafts, 2),
        ] {
            let mut c = studied();
            assert_eq!(c.supply(item), Supply::Limited { free: 0, owned: 0 });
            assert_eq!(c.equip(SoldierId(1), item), Err(CityError::OutOfStock));
            assert_eq!(c.project(human), ProjectStatus::Hidden);
            c.buy(item).unwrap();
            c.equip(SoldierId(1), item).unwrap();
            assert_eq!(c.project(human), ProjectStatus::Open);
            // Losing the only one does not make the engineers forget it.
            settle(&mut c, &[(item, -1)], &[]);
            assert_eq!(c.project(human), ProjectStatus::Open);
            assert_eq!(c.project(hybrid), ProjectStatus::Hidden);
            finish(&mut c, human);
            assert_eq!(c.supply(item), Supply::Unlimited);
            assert_eq!(c.project(hybrid), ProjectStatus::Open);
            assert_eq!(c.project_source(hybrid), Some(DistrictId(source)));
            let mut unstudied = c.clone();
            unstudied.heat_research = Research::Missing;
            unstudied.vatborn_research = Research::Missing;
            assert_eq!(unstudied.project(hybrid), ProjectStatus::Hidden);
        }
    }

    #[test]
    fn grafts_cost_an_agent_days_and_the_bureau_a_friend() {
        let mut c = studied();
        let id = SoldierId(1);
        assert_eq!(c.graft(id), Err(CityError::NotInvented));
        c.web.done.insert(Project::FieldStims);
        let mut without = c.clone();
        for _ in 0..Project::MuscleGrafts.days() {
            without.wait().unwrap();
        }
        let news = finish(&mut c, Project::MuscleGrafts);
        let known = CityEvent::GraftsKnown {
            standing: GRAFT_STANDING,
        };
        assert_eq!(news.iter().filter(|e| **e == known).count(), 1);
        assert_eq!(
            c.standing(BIOTECH_HOUSE),
            without.standing(BIOTECH_HOUSE) + GRAFT_STANDING
        );

        c.funding = GRAFT_COST - 1;
        assert_eq!(c.graft(id), Err(CityError::InsufficientFunds));
        c.funding = 1_000;
        c.graft(id).unwrap();
        assert_eq!(c.funding, 1_000 - GRAFT_COST);
        let member = |c: &Campaign| {
            *c.roster()
                .members()
                .iter()
                .find(|m| m.soldier.id == id)
                .unwrap()
        };
        assert!(member(&c).soldier.grafted);
        assert_eq!(member(&c).ready_day, c.day() + crate::soldiers::GRAFT_DAYS);
        assert_eq!(c.graft(id), Err(CityError::NotFit), "once only");
        for _ in 0..crate::soldiers::GRAFT_DAYS {
            // House Amarant may send for its method.
            if c.raid_today().is_some() {
                c.stand_aside().unwrap();
            }
            c.wait().unwrap();
        }
        let day = c.day();
        assert!(c.roster.lineup(day).unwrap().members().any(|s| s.grafted));
    }

    #[test]
    fn whoever_came_home_without_the_last_one_goes_back_to_ordinary_issue() {
        let (mut c, _) = Campaign::prototype();
        let [a, b] = [1, 2].map(SoldierId);
        c.equip(a, RIFLE).unwrap();
        c.equip(b, RIFLE).unwrap();
        let news = settle(&mut c, &[(RIFLE, -1)], &[(2, RIFLE)]);
        assert!(news.contains(&CityEvent::Reissued {
            agent: b,
            lost: RIFLE
        }));
        let main = |c: &Campaign, id| {
            let m = c.roster().members().iter().find(|m| m.soldier.id == id);
            m.unwrap().loadout.main
        };
        assert_eq!(main(&c, a), MainWeapon::MarksmanRifle);
        assert_eq!(main(&c, b), MainWeapon::Carbine);
        assert_eq!(c.supply(RIFLE), Supply::Limited { free: 0, owned: 1 });
    }
}
