//! Premises cover (ADR 0042). The roster is fixed at launch. A contact who
//! leaves the crowd must not silently disappear from the contract.
use crate::{
    battle::Battle,
    civilians::{Affiliation, CivilianId, Crowd, Role},
    sites::{Area, Location},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tier {
    CivicMinimum,
    Bronze,
    Silver,
    Gold,
}

impl Tier {
    pub fn name(self) -> &'static str {
        match self {
            Self::CivicMinimum => "Civic Minimum",
            Self::Bronze => "Bronze",
            Self::Silver => "Silver",
            Self::Gold => "Gold",
        }
    }

    pub(crate) fn priority(self) -> i16 {
        match self {
            Self::CivicMinimum => 0,
            Self::Bronze => 2,
            Self::Silver => 5,
            Self::Gold => 9,
        }
    }
}

impl Area {
    pub fn protection(self) -> Tier {
        use Area::*;
        match self {
            Plaza | Tunnels | Excavation | Access | Aqueduct => Tier::CivicMinimum,
            Residence | Halls | Factory | Beds | Nave | Reservoir => Tier::Bronze,
            Market | Shop | Offices | Concourse | Substation | Transmission | Treatment
            | Glasshouse | Studio => Tier::Silver,
            Assembly | Archives | Banking | Control | Detention | Hospital | Laboratory
            | Observatory | Security | Vault => Tier::Gold,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Protection {
    pub tier: Tier,
    pub occupant: Option<CivilianId>,
}

impl Protection {
    pub(crate) fn for_site(site: Location, crowd: &Crowd, seed: u64) -> Self {
        let tier = site.area().protection();
        // One place on the premises list for this trial. Select from public
        // occupants without inspecting nature or consuming a tactical roll.
        let locals = crowd
            .present()
            .iter()
            .filter(|c| c.role() == Role::Bystander && c.affiliation() == Affiliation::Public);
        let occupant = if tier == Tier::CivicMinimum {
            None
        } else {
            let count = locals.clone().count();
            seed.checked_rem(count as u64)
                .and_then(|index| locals.into_iter().nth(index as usize))
                .map(|c| c.id())
        };
        Self { tier, occupant }
    }

    pub fn covers(self, id: CivilianId) -> bool {
        self.occupant == Some(id)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ContractResult {
    pub tier: Tier,
    pub fulfilled: bool,
}

impl Battle {
    pub fn protection(&self) -> Option<Protection> {
        self.protection
    }

    pub fn contract_result(&self) -> Option<ContractResult> {
        let protection = self.protection()?;
        let occupant = protection.occupant?;
        Some(ContractResult {
            tier: protection.tier,
            fulfilled: self.crowd().evacuated().iter().any(|c| c.id() == occupant),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sites::Building;

    #[test]
    fn every_section_has_a_service_and_only_paid_sites_list_an_occupant() {
        let mut counts = [0; 4];
        let crowd = Crowd::new(crate::prototype_map::prototype_civilians());
        for site in Building::all().flat_map(Building::locations) {
            let cover = Protection::for_site(site, &crowd, 17);
            counts[cover.tier as usize] += 1;
            assert_eq!(cover.occupant.is_some(), cover.tier != Tier::CivicMinimum);
            if let Some(id) = cover.occupant {
                assert!(
                    crowd
                        .get(id)
                        .is_some_and(|c| c.affiliation() == Affiliation::Public)
                );
            }
        }
        assert!(counts.iter().all(|&n| n > 0));
        assert_eq!(
            [Tier::CivicMinimum, Tier::Bronze, Tier::Silver, Tier::Gold].map(Tier::priority),
            [0, 2, 5, 9]
        );
    }
}
