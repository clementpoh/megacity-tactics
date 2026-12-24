//! Running the research web (ADR 0016): the engineers' one project at a time, creature
//! studies beside it, and the stores that finished work fills.
use super::*;
use crate::battle::UnitKind;
use crate::equipment::{Belt, Item, Pouch};
use crate::makers;
use crate::projects::{Briefing, Project, SIGNALS_DAYS, Track};
use crate::soldiers::SoldierId;
use std::collections::BTreeSet;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Web {
    /// Where the first sample for each study was recovered.
    samples: BTreeMap<Project, DistrictId>,
    /// Projects under way, with the day each is ready.
    working: BTreeMap<Project, u64>,
    done: BTreeSet<Project>,
    /// Items bought from their makers, on top of `Item::stock`.
    bought: Vec<Item>,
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

/// An item as the stores count it, whichever belt slot it fills.
fn shelf(item: Item) -> Item {
    match item {
        Item::Belt(_, kind) => Item::Belt(Pouch::First, kind),
        _ => item,
    }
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
        if sampled && project.parents().iter().all(|p| web.done.contains(p)) {
            ProjectStatus::Open
        } else {
            ProjectStatus::Hidden
        }
    }

    pub fn researched(&self, project: Project) -> bool {
        self.web.done.contains(&project)
    }

    /// The one project other than a study that is under way.
    pub fn workbench(&self) -> Option<Project> {
        self.web
            .working
            .keys()
            .copied()
            .find(|p| p.track() != Track::Unknown)
    }

    /// The district that horror matter in this project came from. Its spread rises when
    /// the work starts.
    pub fn project_source(&self, project: Project) -> Option<DistrictId> {
        let studies = std::iter::once(&project).chain(project.parents());
        studies
            .filter_map(|p| self.web.samples.get(p).copied())
            .next()
    }

    /// Whether `project` can start today. The error is the first thing in the way.
    pub fn can_research(&self, project: Project) -> Result<(), CityError> {
        if self.mission.is_some() {
            return Err(CityError::MissionUnderway);
        }
        if self.project(project) != ProjectStatus::Open {
            return Err(CityError::NoProject);
        }
        if let Some(room) = project.track().room()
            && self.headquarters.status(room, self.day()) != RoomStatus::Open
        {
            return Err(if room == Room::Workshop {
                CityError::WorkshopClosed
            } else {
                CityError::LabClosed
            });
        }
        if project.track() != Track::Unknown && self.workbench().is_some() {
            return Err(CityError::EngineersBusy);
        }
        if self.funding < project.cost() {
            return Err(CityError::InsufficientFunds);
        }
        Ok(())
    }

    /// Pay for a project and start it. A refused order changes nothing.
    pub fn research(&mut self, project: Project) -> Result<(), CityError> {
        self.can_research(project)?;
        self.funding -= project.cost();
        if project.track().is_exposed()
            && let Some(source) = self.project_source(project)
        {
            self.pressure.add_spread(source, STUDY_SPREAD);
        }
        let ready = self.day().saturating_add(project.days());
        self.web.working.insert(project, ready);
        Ok(())
    }

    pub(super) fn advance_web(&mut self, events: &mut Vec<CityEvent>) {
        let day = self.day();
        let done = &mut self.web.done;
        self.web.working.retain(|&project, &mut ready| {
            if day < ready {
                return true;
            }
            done.insert(project);
            events.push(CityEvent::ResearchFiled(project));
            false
        });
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
        for kind in [UnitKind::Window, UnitKind::Silt, UnitKind::Bulwark] {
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
            .filter(|p| p.track().is_exposed())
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

    /// What the stores can issue of `item` today.
    pub fn supply(&self, item: Item) -> Supply {
        if let Some(project) = item.invention()
            && !self.researched(project)
        {
            return Supply::Locked(project);
        }
        if item.pattern().is_some_and(|p| self.researched(p)) {
            return Supply::Unlimited;
        }
        // Either belt slot draws on the same stock.
        let item = shelf(item);
        let members = self.roster.members();
        let carried = members.iter().flat_map(|m| m.loadout.items());
        let held = carried.filter(|&i| shelf(i) == item).count();
        let issued = match item {
            Item::Belt(_, Belt::SteamCanister) => Some(members.len()),
            _ => item.stock(),
        };
        issued.map_or(Supply::Unlimited, |issued| {
            let bought = self.web.bought.iter().filter(|&&i| i == item).count();
            let owned = issued.saturating_add(bought);
            Supply::Limited {
                free: owned.saturating_sub(held),
                owned,
            }
        })
    }

    /// Whether the Bureau can buy one more `item` today, and what it costs. The error is the
    /// first thing in the way.
    pub fn can_buy(&self, item: Item) -> Result<i32, CityError> {
        let price = self.quote(item)?;
        let seller = makers::maker(item).and_then(|m| m.faction());
        if seller.is_some_and(|f| self.standing(f) <= HOSTILE) {
            return Err(CityError::SupplierRefuses);
        }
        if self.funding < price {
            return Err(CityError::InsufficientFunds);
        }
        Ok(price)
    }

    fn quote(&self, item: Item) -> Result<i32, CityError> {
        if self.mission.is_some() {
            return Err(CityError::MissionUnderway);
        }
        let price = makers::price(item).ok_or(CityError::NotForSale)?;
        if self.supply(item) == Supply::Unlimited {
            return Err(CityError::NotForSale);
        }
        Ok(price)
    }

    /// Buy one more from its maker for the stores. It is kept for good: used belt items come
    /// back free between missions. That refill is a stopgap (ADR 0024, amended 2026-12-24).
    pub fn buy(&mut self, item: Item) -> Result<(), CityError> {
        let price = self.can_buy(item)?;
        self.deliver(item, price);
        Ok(())
    }

    /// Replay a belt item bought before makers could refuse.
    pub fn buy_pre_makers(&mut self, kind: Belt) -> Result<(), CityError> {
        let item = Item::Belt(Pouch::First, kind);
        let price = self.quote(item)?;
        if self.funding < price {
            return Err(CityError::InsufficientFunds);
        }
        self.deliver(item, price);
        Ok(())
    }

    fn deliver(&mut self, item: Item, price: i32) {
        self.funding -= price;
        self.web.bought.push(shelf(item));
    }

    /// Give an agent an item from the stores. Loadouts are fixed during a mission.
    pub fn equip(&mut self, id: SoldierId, item: Item) -> Result<(), CityError> {
        if self.mission.is_some() {
            return Err(CityError::MissionUnderway);
        }
        let carried = self
            .roster
            .members()
            .iter()
            .any(|m| m.soldier.id == id && m.loadout.carries(item));
        match self.supply(item) {
            Supply::Locked(_) => return Err(CityError::NotInvented),
            Supply::Limited { free: 0, .. } if !carried => return Err(CityError::OutOfStock),
            Supply::Limited { .. } | Supply::Unlimited => {}
        }
        if self.roster.equip(id, item) {
            Ok(())
        } else {
            Err(CityError::WrongSquad)
        }
    }
}
