//! The Bureau's professionals (ADR 0048): what each one does and costs. They are people
//! with a file, like the agents. `city/bureau.rs` employs them.
use crate::{projects::Track, soldiers::SoldierId};

/// Days between paydays.
pub const WEEK: u64 = 7;
/// Days before the applicants change.
pub const OFFER_DAYS: u64 = 3;
/// Professionals each Quarters has room for. The field team keeps its own beds.
pub const POSTS_PER_QUARTERS: u32 = 3;
/// How much less spread each scientist lets laboratory work cause.
pub const CAREFUL_WORK: u8 = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Profession {
    /// The Bureau's own ideas and copied gear take a day less.
    Engineer,
    /// Laboratory work takes a day less and spreads less.
    Scientist,
    /// Has one wounded agent from each case back a day sooner.
    Medic,
}

impl Profession {
    pub const ALL: [Self; 3] = [Self::Engineer, Self::Scientist, Self::Medic];

    /// Paid once to sign.
    pub fn fee(self) -> i32 {
        match self {
            Self::Engineer | Self::Medic => 45,
            Self::Scientist => 60,
        }
    }

    pub fn weekly_pay(self) -> i32 {
        match self {
            Self::Engineer | Self::Medic => 3,
            Self::Scientist => 4,
        }
    }

    /// Whether they work on projects of this kind.
    pub fn works_on(self, track: Track) -> bool {
        match self {
            Self::Engineer => matches!(track, Track::Starting | Track::Conventional),
            Self::Scientist => matches!(track, Track::Unknown | Track::Hybrid),
            Self::Medic => false,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Employee {
    pub id: SoldierId,
    pub profession: Profession,
}

/// The applicant for a profession on `day`. The file number fixes who they are, so looking
/// at one, reloading or waiting never changes it.
pub(crate) fn applicant(profession: Profession, day: u64) -> Employee {
    let round = day.saturating_sub(1) / OFFER_DAYS;
    Employee {
        id: SoldierId::professional(round, profession),
        profession,
    }
}
