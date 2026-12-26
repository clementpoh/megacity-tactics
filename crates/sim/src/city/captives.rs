//! Enemies brought home alive (ADR 0027): who they belong to, where they are held, and
//! what becomes of them. A captive is kept until the player decides otherwise.
use super::*;
use crate::battle::UnitKind;
use crate::factions::{Cooperation, TEAMS};
use crate::sites::{PANORAMA, SENATE, SKYWARD};

/// Places in the Containment room. A 2×2 body takes two.
pub const CONTAINMENT_PLACES: u32 = 4;
/// Standing with the owner for handing a captive back unasked.
pub const CAPTIVE_RETURN_STANDING: i32 = 4;
/// Standing with the owner when they had to pay. A named group pays for its own people,
/// so its client owes nothing.
pub const RANSOM_STANDING: i32 = 1;
/// Standing with the owner when someone else bought their captive.
pub const SOLD_AWAY_STANDING: i32 = -5;
/// Selling a horror tells the buyer part of the truth, like a selective filing.
pub const SALE_SECRECY: u8 = pressure::SELECTIVE_LOSS;
/// Spread in the buyer's home district once a horror is inside its walls.
pub const SALE_SPREAD: u8 = 5;
/// Skyward opens the door instead of locking it.
pub const SKYWARD_SPREAD: u8 = 10;
/// Daily spread, where it was caught, for each horror held.
pub const HELD_SPREAD: u8 = 1;
/// Laboratory exposure for each horror held.
pub const HELD_EXPOSURE: u8 = 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct CaptiveId(pub u32);

/// Someone or something held by the Bureau.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Held {
    pub id: CaptiveId,
    pub kind: UnitKind,
    pub large: bool,
    /// Whose employee or property it is. A wild horror has none. For a hired hand, ask
    /// `Campaign::client_known` before showing it.
    pub owner: Option<FactionId>,
    /// The group a hired hand belongs to. `None` for a creature, and for anyone caught
    /// before the groups had names, whose employer was no secret.
    pub crew: Option<Crew>,
    /// The owner of the address where it was caught.
    pub host: FactionId,
    pub district: DistrictId,
    /// The laboratory's only sample of its kind came from this captive.
    pub sample: bool,
    /// The day its mission was filed. Captives of one raid share it.
    pub day: u64,
    /// A person who has already told us who sent them.
    pub talked: bool,
}

impl Held {
    /// Taken from its own post in a raid, rather than sent out by a rival.
    pub fn is_guard(self) -> bool {
        self.owner == Some(self.host) && !self.kind.is_horror()
    }

    pub fn places(self) -> u32 {
        if self.large { 2 } else { 1 }
    }

    /// What its owner pays to have it back.
    pub fn ransom(self) -> i32 {
        ransom_of(self.kind)
    }

    /// What `buyer` pays. A person is worth double for what they know. Skyward pays
    /// double for a horror and the others half as much again.
    pub fn price(self, buyer: FactionId) -> i32 {
        let base = self.ransom();
        if !self.kind.is_horror() || buyer == SKYWARD {
            base.saturating_mul(2)
        } else {
            base.saturating_mul(3) / 2
        }
    }
}

pub(super) fn ransom_of(kind: UnitKind) -> i32 {
    match kind {
        UnitKind::Standard | UnitKind::Silt | UnitKind::Murmuration => 10,
        UnitKind::Window => 15,
        UnitKind::Stoker(_) | UnitKind::Vatborn | UnitKind::Borer | UnitKind::Husk(_) => 20,
        UnitKind::Bulwark => 30,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fate {
    /// Hand it back to its owner for goodwill.
    Return,
    /// Sell it back to its owner.
    Ransom,
    /// Sell it to somebody else.
    Sell(FactionId),
    /// Kill a horror. Its body still serves a study.
    PutDown,
}

/// The address a faction would take a horror to.
fn home(buyer: FactionId) -> Option<Building> {
    match buyer {
        BIOTECH_HOUSE => Some(Building::Amarant),
        PANORAMA => Some(Building::Panorama),
        SKYWARD => Some(Building::Skyward),
        _ => None,
    }
}

impl Campaign {
    pub fn captives(&self) -> &[Held] {
        &self.captives
    }

    /// Places in use, and places there are.
    pub fn containment(&self) -> (u32, u32) {
        let used = self.captives.iter().map(|c| c.places()).sum();
        // Each containment room, in the house or a bay below it, holds the same.
        let rooms = self.headquarters.count(Room::Containment);
        (used, rooms.saturating_mul(CONTAINMENT_PLACES))
    }

    /// Captives with nowhere to stay have to be settled before the day can go on.
    pub(super) fn cells_ready(&self) -> Result<(), CityError> {
        let (used, places) = self.containment();
        if used > places {
            return Err(CityError::NoCell);
        }
        Ok(())
    }

    /// Whether the Bureau knows who a captive answers to. A hired hand's client is unknown
    /// until somebody from the same raid has talked (ADR 0053).
    pub fn client_known(&self, held: Held) -> bool {
        held.crew.is_none() || self.raid_told(held.day)
    }

    /// Every choice open for a captive besides keeping it.
    pub fn fates(&self, id: CaptiveId) -> Vec<Fate> {
        let Some(held) = self.captives.iter().find(|c| c.id == id) else {
            return Vec::new();
        };
        let mut fates = Vec::new();
        if held.owner.is_some() {
            if self.client_known(*held) {
                fates.push(Fate::Return);
            }
            fates.push(Fate::Ransom);
        }
        let horror = held.kind.is_horror();
        let buyers = if horror {
            vec![BIOTECH_HOUSE, PANORAMA, SKYWARD]
        } else {
            vec![held.host]
        };
        fates.extend(
            buyers
                .into_iter()
                .filter(|&f| {
                    Some(f) != held.owner
                        && Cooperation::from_standing(self.standing(f)) == Cooperation::Open
                })
                .map(Fate::Sell),
        );
        if horror {
            fates.push(Fate::PutDown);
        }
        fates
    }

    /// Decide what becomes of a captive. It happens at once and cannot be undone.
    pub fn settle_captive(&mut self, id: CaptiveId, fate: Fate) -> Result<(), CityError> {
        self.office_available()?;
        if !self.fates(id).contains(&fate) {
            return Err(CityError::NoCaptive);
        }
        self.part_with(id, fate, true)
    }

    /// Give a captive to an ally that asked for it. It does what a sale would, for no money.
    pub(super) fn surrender(&mut self, id: CaptiveId, to: FactionId) -> Result<(), CityError> {
        self.part_with(id, Fate::Sell(to), false)
    }

    fn part_with(&mut self, id: CaptiveId, fate: Fate, paid: bool) -> Result<(), CityError> {
        let index = self
            .captives
            .iter()
            .position(|c| c.id == id)
            .ok_or(CityError::NoCaptive)?;
        let held = self.captives.remove(index);
        self.questions.release(id);
        let (owner_standing, payment) = match fate {
            Fate::Return if held.is_guard() => (0, 0),
            Fate::Ransom if held.is_guard() => (foray::GUARD_RANSOM_STANDING, held.ransom()),
            Fate::Return if held.talked => (TALKED_RETURN_STANDING, 0),
            Fate::Return => (CAPTIVE_RETURN_STANDING, 0),
            Fate::Ransom if held.crew.is_some() => (0, held.ransom()),
            Fate::Ransom => (RANSOM_STANDING, held.ransom()),
            Fate::Sell(buyer) => {
                if held.kind.is_horror() {
                    self.pressure.leak(SALE_SECRECY);
                    let spread = if buyer == SKYWARD {
                        SKYWARD_SPREAD
                    } else {
                        SALE_SPREAD
                    };
                    if let Some(site) = home(buyer) {
                        self.pressure.add_spread(site.district(), spread);
                    }
                }
                (SOLD_AWAY_STANDING, held.price(buyer))
            }
            Fate::PutDown => (0, 0),
        };
        if let Some(owner) = held.owner
            && owner_standing != 0
        {
            self.add_standing(owner, owner_standing);
        }
        if paid {
            self.funding = self.funding.saturating_add(payment);
        }
        if held.sample && fate != Fate::PutDown {
            // Another of its kind in the cells can take its place.
            let same = |c: &&mut Held| {
                std::mem::discriminant(&c.kind) == std::mem::discriminant(&held.kind)
            };
            match self.captives.iter_mut().find(same) {
                Some(other) => other.sample = true,
                None => self.lose_sample(held.kind),
            }
        }
        self.remember(&[]);
        Ok(())
    }

    /// An unfinished study leaves with the captive it was watching.
    fn lose_sample(&mut self, kind: UnitKind) {
        let study = match kind {
            UnitKind::Stoker(_) => &mut self.heat_research,
            UnitKind::Vatborn => &mut self.vatborn_research,
            _ => {
                if let Some(study) = Project::study_of(kind) {
                    self.lose_study(study);
                }
                return;
            }
        };
        if matches!(study, Research::Recovered(_) | Research::Studying { .. }) {
            *study = Research::Missing;
        }
    }

    /// Move a mission's captives to headquarters once its day has passed. A Vatborn
    /// already handed back in the report never arrives.
    pub(super) fn take_in(
        &mut self,
        plan: MissionPlan,
        report: &MissionReport,
        custody: Option<SpecimenChoice>,
        organ: bool,
        studies: &[Project],
        events: &mut Vec<CityEvent>,
    ) {
        // The gear in the field came from whoever hired them that day.
        let employer = plan
            .issue
            .map_or_else(|| self.employer(plan), |i| Some(i.employer));
        // Raiders caught in the office itself have no victim to be sold to but their client.
        let host = employer
            .filter(|_| plan.raid.is_some())
            .unwrap_or(plan.context.district_owner);
        let mut count = 0_u32;
        for captive in &report.captives {
            let vatborn = captive.kind == UnitKind::Vatborn;
            if vatborn && custody == Some(SpecimenChoice::Return) {
                continue;
            }
            let id = CaptiveId(self.next_captive);
            self.next_captive = self.next_captive.saturating_add(1);
            let stoker = |kind| matches!(kind, UnitKind::Stoker(_));
            let first = organ
                && stoker(captive.kind)
                && !self.captives.iter().any(|c| c.sample && stoker(c.kind));
            // A creature killed on the same mission leaves a body to study.
            let opened = Project::study_of(captive.kind).is_some_and(|study| {
                let taken = report.captives.iter().filter(|c| c.kind == captive.kind);
                studies.contains(&study)
                    && web::bodies(report, captive.kind) == taken.count()
                    && !self
                        .captives
                        .iter()
                        .any(|c| c.sample && c.kind == captive.kind)
            });
            self.captives.push(Held {
                id,
                kind: captive.kind,
                large: captive.large,
                owner: match captive.kind {
                    UnitKind::Standard => employer,
                    UnitKind::Vatborn | UnitKind::Bulwark => Some(BIOTECH_HOUSE),
                    UnitKind::Silt
                    | UnitKind::Window
                    | UnitKind::Stoker(_)
                    | UnitKind::Borer
                    | UnitKind::Husk(_)
                    | UnitKind::Murmuration => None,
                },
                crew: plan.crew.filter(|_| captive.kind == UnitKind::Standard),
                host,
                district: plan.district,
                sample: (vatborn && custody == Some(SpecimenChoice::Retain)) || first || opened,
                day: self.heat.hours() / HOURS_PER_DAY,
                talked: false,
            });
            count = count.saturating_add(1);
        }
        if count > 0 {
            events.push(CityEvent::CaptivesTaken { count });
        }
    }

    /// Hired hands work for whoever gets on worst with the people they were sent to.
    pub(super) fn employer(&self, plan: MissionPlan) -> Option<FactionId> {
        let host = plan.context.district_owner;
        TEAMS
            .into_iter()
            .filter(|&f| f != host && f != SENATE && Some(f) != plan.team)
            .min_by_key(|&f| {
                let turn = plan.seed.wrapping_add(u64::from(f.0)) % 10;
                (self.politics.relation(f, host), turn)
            })
    }

    /// The sleeper watches through every horror in the cells.
    pub(super) fn hold_captives(&mut self) {
        for held in &self.captives {
            if held.kind.is_horror() {
                self.pressure.add_spread(held.district, HELD_SPREAD);
            }
        }
    }

    pub(super) fn held_exposure(&self) -> u8 {
        self.captives
            .iter()
            .filter(|c| c.kind.is_horror())
            .fold(0, |sum: u8, _| sum.saturating_add(HELD_EXPOSURE))
    }
}
