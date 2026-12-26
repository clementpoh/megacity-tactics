//! Raids the Bureau starts itself (ADR 0056): which buildings it can raid, what it can go
//! for, and what the owner makes of it. The mission is an ordinary section with an ordinary
//! objective. The owner's own guards stand where a hired patrol would.
use super::*;
use crate::equipment::{Armour, Belt, Item, MainWeapon, Pouch, Secondary};
use crate::factions::{Cooperation, TEAMS};
use crate::prototype_map::BIOTECH_HOUSE;
use crate::results::Raid;
use crate::sites::{Area, PANORAMA, PAX, Wing};
use crate::soldiers::SoldierId;

/// Funds' worth of gear that a raid brings home. A case pays about this much and earns
/// standing as well.
pub const HAUL: i32 = 30;
/// Days for which a faction that was raided cannot be raided again.
pub const ALERT_DAYS: u64 = 7;
/// Standing with the owner for selling back a guard we took from them. Handing one back
/// for nothing earns nothing.
pub const GUARD_RANSOM_STANDING: i32 = -2;

/// What a raid goes in for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Goal {
    /// Reach the strongroom and carry its contents out.
    Gear,
    /// Search two places for papers against the owner.
    Evidence,
}

impl Goal {
    pub const ALL: [Self; 2] = [Self::Gear, Self::Evidence];

    pub fn name(self) -> &'static str {
        match self {
            Self::Gear => "Take gear",
            Self::Evidence => "Find evidence",
        }
    }

    pub fn brief(self) -> &'static str {
        match self {
            Self::Gear => "Reach the strongroom. Bring that agent to the marked exit.",
            Self::Evidence => "Search both marked places for papers, then get out.",
        }
    }

    /// A fixed name for saves.
    pub fn key(self) -> &'static str {
        match self {
            Self::Gear => "gear",
            Self::Evidence => "evidence",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|g| g.key() == key)
    }

    /// The contract whose rules the mission follows.
    pub fn task(self) -> Task {
        match self {
            Self::Gear => Task::Infiltration,
            Self::Evidence => Task::Investigation,
        }
    }

    /// Where in a building it is kept. The squad always takes the service way in.
    pub fn location(self, site: Building) -> Option<Location> {
        use Area::*;
        let likely: &[Area] = match self {
            Self::Gear => &[
                Vault, Security, Substation, Treatment, Laboratory, Excavation,
            ],
            Self::Evidence => &[Archives, Offices, Control, Studio, Detention, Halls],
        };
        let area = likely
            .iter()
            .find(|a| site.areas().contains(a))
            .or_else(|| site.areas().first())?;
        site.locations()
            .find(|l| l.area() == *area && l.wing() == Wing::Service)
    }
}

/// Why a raid costs less standing than it would otherwise.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cause {
    /// The owner is hostile already.
    Hostile,
    /// The Bureau has a statement against the owner. The raid uses it up.
    Proof(StatementId),
}

/// What an owner keeps in its strongroom: the kind of thing its own people carry.
fn kept_by(owner: FactionId) -> Item {
    match owner {
        PAX => Item::Main(MainWeapon::CellCarbine),
        PANORAMA => Item::Secondary(Secondary::SuppressedPistol),
        BIOTECH_HOUSE => Item::Belt(Pouch::First, Belt::FieldStim),
        POWER_UTILITY | WATER_MONOPOLY => Item::Armour(Armour::SealedSuit),
        crate::sites::CAISSON => Item::Armour(Armour::Plate),
        _ => Item::Main(MainWeapon::MarksmanRifle),
    }
}

impl Campaign {
    fn owner_of(&self, site: Building) -> Option<FactionId> {
        Some(site.owner(self.district(site.district())?.owner))
    }

    /// Days before `faction` lets its guard down after a raid.
    pub fn on_alert(&self, faction: FactionId) -> Option<u64> {
        let until = *self.alerts.get(&faction)?;
        until.checked_sub(self.day()).filter(|&days| days > 0)
    }

    /// What makes a raid on `owner` cheaper. A hostile owner costs no evidence.
    pub fn raid_cause(&self, owner: FactionId) -> Option<Cause> {
        if self.standing(owner) <= HOSTILE {
            return Some(Cause::Hostile);
        }
        // Proof of a horror is worth more elsewhere, so it goes last.
        let against = self.statements().iter().filter(|s| s.accused == owner);
        let proof = against.min_by_key(|s| s.horror)?;
        Some(Cause::Proof(proof.id))
    }

    /// What is in `owner`'s strongroom, or `None` if the Bureau can already make it.
    pub fn raid_haul(&self, owner: FactionId) -> Option<(Item, u32)> {
        let item = kept_by(owner);
        if self.supply(item) == web::Supply::Unlimited {
            return None;
        }
        let price = crate::makers::price(item).unwrap_or(crate::makers::PRICE);
        let count = u32::try_from(HAUL.checked_div(price)?).ok()?;
        Some((item, count.max(1)))
    }

    /// Whether the Bureau can raid `site` today. The error is the first thing in the way.
    pub fn can_raid(&self, site: Building, goal: Goal) -> Result<(), CityError> {
        self.office_available()?;
        self.cells_ready()?;
        if site == Building::Office {
            return Err(CityError::UnknownDistrict);
        }
        let district = site.district();
        let owner = self.owner_of(site).ok_or(CityError::UnknownDistrict)?;
        if self.closed.contains_key(&district) {
            return Err(CityError::DistrictClosed);
        }
        if self
            .incident(district)
            .is_some_and(|a| a.location.building() == site)
        {
            return Err(CityError::CaseOpen);
        }
        if self.on_alert(owner).is_some() {
            return Err(CityError::OnAlert);
        }
        if goal == Goal::Gear && self.raid_haul(owner).is_none() {
            return Err(CityError::NothingToTake);
        }
        if self.roster.lineup(self.day()).is_none() {
            return Err(CityError::NoReadySoldiers);
        }
        Ok(())
    }

    /// Send `ids` to raid `site`. Any proof against its owner is used up now, and the owner
    /// is on alert however the raid goes.
    pub fn raid(
        &mut self,
        site: Building,
        goal: Goal,
        ids: &[SoldierId],
    ) -> Result<MissionPlan, CityError> {
        self.can_raid(site, goal)?;
        let district = site.district();
        let owner = self.owner_of(site).ok_or(CityError::UnknownDistrict)?;
        let location = goal.location(site).ok_or(CityError::UnknownDistrict)?;
        let lineup = self
            .roster
            .selected(self.day(), ids)
            .ok_or(CityError::WrongSquad)?
            .briefed(self.briefing());
        let cause = self.raid_cause(owner);
        let errand = Incident {
            early_ward: None,
            third_shift: None,
            two_taps: None,
            graft: None,
            contact: None,
            task: goal.task(),
            team: None,
            location,
            stance: Stance::Raid(Raid {
                goal,
                justified: cause.is_some(),
            }),
            days_left: 1,
        };
        let seed = self.rng.next_u64();
        let mut plan = self
            .plan(district, errand, Some(lineup), true, None, seed)
            .ok_or(CityError::UnknownDistrict)?;
        // Nobody on the premises helps a raid.
        plan.response = ResponseRules::Teams {
            visitor: Cooperation::Reserved,
            host: Cooperation::Reserved,
        };
        plan.issue = Some(Issue {
            employer: owner,
            // People guarding their own building are never sent out with one pistol.
            grade: Grade::on(self.day()).max(Grade::House),
            gifts: self.gifts_to(owner),
        });
        plan.salvage = true;
        plan.spread = true;
        if let Some(Cause::Proof(id)) = cause {
            self.questions.spend(id);
        }
        self.alerts
            .insert(owner, self.day().saturating_add(ALERT_DAYS));
        let loans = Item::all().any(|i| self.on_loan(i));
        self.betray(owner);
        // Nobody walks in with the owner's own secret technology.
        if loans {
            plan.lineup = self
                .roster
                .selected(self.day(), ids)
                .map(|lineup| lineup.briefed(self.briefing()));
        }
        self.dispatched_to(location);
        self.mission = Some(plan);
        Ok(plan)
    }

    /// Put what a raid took on the shelves and on file.
    pub(super) fn collect_haul(
        &mut self,
        plan: MissionPlan,
        raid: Raid,
        events: &mut Vec<CityEvent>,
    ) {
        let owner = plan.context.district_owner;
        match raid.goal {
            Goal::Gear => {
                if let Some((item, count)) = self.raid_haul(owner) {
                    self.web.receive(item, count);
                    events.push(CityEvent::GearRecovered { item, count });
                }
            }
            Goal::Evidence => {
                let Some(recipient) = self.wronged_by(owner, plan.seed) else {
                    return;
                };
                self.questions.file_papers(owner, recipient, plan.district);
                events.push(CityEvent::PapersSeized {
                    accused: owner,
                    recipient,
                });
            }
        }
    }

    /// Whoever `owner` gets on worst with, and so has been working against.
    fn wronged_by(&self, owner: FactionId, seed: u64) -> Option<FactionId> {
        TEAMS.into_iter().filter(|&f| f != owner).min_by_key(|&f| {
            let turn = seed.wrapping_add(u64::from(f.0)) % 10;
            (self.politics.relation(f, owner), turn)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_raid_uses_up_the_proof_that_justifies_it() {
        let (mut c, _) = Campaign::prototype();
        let mut landmarks = Building::LANDMARKS.into_iter();
        let site = landmarks
            .find(|&b| c.can_raid(b, Goal::Evidence).is_ok())
            .unwrap();
        let owner = c.owner_of(site).unwrap();
        let district = site.district();
        assert_eq!(c.raid_cause(owner), None);
        for horror in [true, false] {
            c.questions
                .file_papers(owner, crate::sites::SKYWARD, district);
            c.questions.mark_last(horror);
        }
        let [horror, plain] = [c.statements()[0].id, c.statements()[1].id];
        assert_eq!(c.raid_cause(owner), Some(Cause::Proof(plain)));
        let ids = [1, 2, 3, 4].map(SoldierId);
        let plan = c.raid(site, Goal::Evidence, &ids).unwrap();
        assert!(plan.context.stance.raid().unwrap().justified);
        let left: Vec<_> = c.statements().iter().map(|s| s.id).collect();
        assert_eq!(left, [horror]);
    }

    #[test]
    fn nobody_goes_raiding_while_raiders_are_at_the_office() {
        let (mut c, _) = Campaign::prototype();
        let mut sites = Building::all().filter(|&b| c.can_raid(b, Goal::Evidence).is_ok());
        let site = sites.next().unwrap();
        assert_eq!(
            c.can_raid(Building::Office, Goal::Evidence),
            Err(CityError::UnknownDistrict)
        );
        c.raids.coming = Some(Raiders {
            target: Target::Captive(CaptiveId(1)),
            crew: crate::crews::Crew::Tallymen,
            client: PAX,
            arrives: c.day(),
        });
        let before = c.clone();
        let ids = [1, 2, 3, 4].map(SoldierId);
        assert_eq!(
            c.raid(site, Goal::Evidence, &ids),
            Err(CityError::RaidersAtDoor)
        );
        assert_eq!(c, before);
    }
}
