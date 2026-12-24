//! Rooms leased from a faction (ADR 0017): what each one is for, who owns it and what it
//! costs. `city/bureau.rs` runs the leases in a campaign.
use crate::{
    grid::FactionId,
    heat::DistrictId,
    projects::Track,
    prototype_map::BIOTECH_HOUSE,
    sites::{Building, CAISSON, SENATE},
};

/// How many outposts the Bureau can lease at once.
pub const LEASE_LIMIT: usize = 2;
/// Extra days a new case waits in a district with an outpost.
pub const NEARBY_DAYS: u32 = 1;
/// How many days sooner the clinic has a wounded agent back.
pub const CLINIC_DAYS: u64 = 1;
/// Secrecy lost when a landlord sees finished work on horror matter.
pub const LEAK_SECRECY: u8 = 3;
/// Secrecy lost for each agent the clinic treats. The House reads its own files.
pub const PATIENT_SECRECY: u8 = 1;
/// Standing lost with each landlord when rent leaves the Bureau in debt.
pub const LATE_RENT: i32 = -1;
/// Standing at which a landlord warns that the lease is in danger.
pub const NOTICE: i32 = -3;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Outpost {
    /// Desks and a cold room at the University, which answers to the Senate.
    Annex,
    /// A Caisson shop floor after the day shift.
    Workshop,
    /// A closed ward at an Amarant clinic.
    Clinic,
}

impl Outpost {
    pub const ALL: [Self; 3] = [Self::Annex, Self::Workshop, Self::Clinic];

    /// Used in campaign journals. Never change one.
    pub fn code(self) -> &'static str {
        match self {
            Self::Annex => "annex",
            Self::Workshop => "workshop",
            Self::Clinic => "clinic",
        }
    }

    pub fn from_code(code: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|o| o.code() == code)
    }

    pub fn landlord(self) -> FactionId {
        match self {
            Self::Annex => SENATE,
            Self::Workshop => CAISSON,
            Self::Clinic => BIOTECH_HOUSE,
        }
    }

    /// The landlord's own district.
    pub fn district(self) -> DistrictId {
        match self {
            Self::Annex => Building::Senate,
            Self::Workshop => Building::Caisson,
            Self::Clinic => Building::Amarant,
        }
        .district()
    }

    /// Paid once to move in.
    pub fn deposit(self) -> i32 {
        match self {
            Self::Annex => 40,
            Self::Workshop | Self::Clinic => 30,
        }
    }

    pub fn weekly_rent(self) -> i32 {
        match self {
            Self::Annex => 12,
            Self::Workshop => 10,
            Self::Clinic => 8,
        }
    }

    /// Whether a project on this track can be done here. Creature studies stay in the
    /// Bureau's own laboratory.
    pub fn takes(self, track: Track) -> bool {
        match self {
            Self::Annex => matches!(track, Track::Starting | Track::Hybrid),
            Self::Workshop => matches!(track, Track::Starting | Track::Conventional),
            Self::Clinic => false,
        }
    }
}
