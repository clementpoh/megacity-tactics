//! What a patrol was sent out with (ADR 0022). People escalate by gear: the campaign day
//! sets how well an employer equips its hired hands, and the employer sets which kit.
use crate::equipment::{Armour, Item};
use crate::grid::FactionId;
use crate::pressure::{self, Conditions};
use crate::projects::Project;
use crate::prototype_map::{BIOTECH_HOUSE, POWER_UTILITY, WATER_MONOPOLY};
use crate::ranged::{MARKSMAN_RIFLE, PISTOL, Weapon};
use crate::sites::{CAISSON, PANORAMA, PAX};

/// The campaign day on which employers start handing out their own kit.
pub const HOUSE_DAY: u64 = 6;
/// The day from which the whole patrol is dressed for the job.
pub const FULL_DAY: u64 = 14;

/// Declared weakest first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Grade {
    /// One pistol.
    Street,
    /// One person with the employer's kit, and one armed resident.
    House,
    /// Everyone on the patrol wears the employer's protection, and two residents are armed.
    Full,
}

impl Grade {
    pub const ALL: [Self; 3] = [Self::Street, Self::House, Self::Full];

    pub fn on(day: u64) -> Self {
        match day {
            FULL_DAY.. => Self::Full,
            HOUSE_DAY.. => Self::House,
            _ => Self::Street,
        }
    }

    /// Residents who carry a pistol of their own (ADR 0021).
    pub fn armed_residents(self) -> usize {
        match self {
            Self::Street => 0,
            Self::House => 1,
            Self::Full => 2,
        }
    }

    /// Patrol members who had already turned before the squad arrived (ADR 0021).
    pub fn turned(self, conditions: Conditions) -> usize {
        match self {
            Self::Full if conditions.spread >= pressure::FLOODED => 2,
            Self::House | Self::Full if conditions.spread >= pressure::INFILTRATED => 1,
            _ => 0,
        }
    }
}

/// An employer's own kit. Each one adds something to play around, never a number alone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kit {
    /// Keeps a shot back and goes on Guard with it.
    Drilled,
    /// Reaches as far as anyone can see.
    LongGun,
    /// Live water does not knock them down.
    Sealed,
    /// Slow, but hard to shove and hard to wear down.
    Plated,
}

impl Kit {
    pub fn of(employer: FactionId) -> Self {
        match employer {
            PAX | PANORAMA => Self::Drilled,
            POWER_UTILITY | WATER_MONOPOLY | BIOTECH_HOUSE => Self::Sealed,
            CAISSON => Self::Plated,
            _ => Self::LongGun,
        }
    }

    pub fn weapon(self) -> Weapon {
        match self {
            Self::LongGun => MARKSMAN_RIFLE,
            Self::Drilled | Self::Sealed | Self::Plated => PISTOL,
        }
    }

    pub fn armour(self, grade: Grade) -> Armour {
        match self {
            Self::Sealed => Armour::SealedSuit,
            Self::Plated => Armour::Plate,
            Self::Drilled | Self::LongGun if grade == Grade::Full => Armour::Vest,
            Self::Drilled | Self::LongGun => Armour::None,
        }
    }
}

/// Fixed when a mission is launched, so a retry meets the same patrol.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Issue {
    pub employer: FactionId,
    pub grade: Grade,
    /// What the Bureau's research has taught the employer.
    pub gifts: Gifts,
}

/// Finished projects that a faction got from the Bureau and its patrols can use (ADR 0016).
/// Only whoever carries the patrol's gun gets the benefit.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Gifts(u32);

impl Gifts {
    /// Keeps only the projects that a patrol can use.
    pub fn of(projects: impl IntoIterator<Item = Project>) -> Self {
        let bits = projects
            .into_iter()
            .filter(|&p| {
                matches!(p, Project::GunPattern | Project::Training) || Self::suit_of(p).is_some()
            })
            .fold(0, |bits, p| bits | 1 << p as u32);
        Self(bits)
    }

    pub fn has(self, project: Project) -> bool {
        self.0 & 1 << project as u32 != 0
    }

    pub fn projects(self) -> impl Iterator<Item = Project> {
        Project::ALL.into_iter().filter(move |&p| self.has(p))
    }

    pub fn is_empty(self) -> bool {
        self.0 == 0
    }

    fn suit_of(project: Project) -> Option<Armour> {
        Armour::ALL.into_iter().find(|&a| {
            let item = Item::Armour(a);
            item.invention() == Some(project) || item.pattern() == Some(project)
        })
    }

    /// The strongest suit among them.
    pub fn suit(self) -> Option<Armour> {
        self.projects()
            .filter_map(Self::suit_of)
            .max_by_key(|suit| suit.points())
    }
}

impl Issue {
    /// `None` while the patrol still has whatever the street sells.
    pub fn kit(self) -> Option<Kit> {
        (self.grade > Grade::Street).then(|| Kit::of(self.employer))
    }
}
