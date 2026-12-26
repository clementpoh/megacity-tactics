//! What a patrol was sent out with (ADR 0022). People escalate by gear: the campaign day
//! sets how well an employer equips its hired hands, and the employer sets which kit.
use crate::equipment::{Armour, Item};
use crate::grid::FactionId;
use crate::pressure::{self, Conditions};
use crate::projects::Project;
use crate::prototype_map::{BIOTECH_HOUSE, POWER_UTILITY, WATER_MONOPOLY};
use crate::ranged::{MARKSMAN_RIFLE, PISTOL, SHOTGUN, Weapon};
use crate::sites::{CAISSON, PANORAMA, PAX, RESERVE};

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

/// One patrol in this many carries another employer's item, so an item is a clue to the
/// client and never proof.
pub const BORROWED_ODDS: u64 = 4;

/// The one item a patrol brings on top of its kit, from `FULL_DAY`
/// (`docs/design/patrol-gear.md`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Signature {
    /// In place of the gunman's gun. Hits hard up close and pushes.
    Shotgun,
    /// Goes through a wall or prop when that is the shorter way.
    Hammer,
    /// Two more AP when that brings an agent within reach.
    Tonic,
}

impl Signature {
    pub const ALL: [Self; 3] = [Self::Shotgun, Self::Hammer, Self::Tonic];

    /// The employer's own. `None` for those whose item is not built yet.
    pub fn of(employer: FactionId) -> Option<Self> {
        match employer {
            RESERVE => Some(Self::Shotgun),
            CAISSON => Some(Self::Hammer),
            BIOTECH_HOUSE => Some(Self::Tonic),
            _ => None,
        }
    }

    /// Its name in recordings.
    pub fn key(self) -> &'static str {
        match self {
            Self::Shotgun => "shotgun",
            Self::Hammer => "hammer",
            Self::Tonic => "tonic",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|s| s.key() == key)
    }

    /// The gun that replaces the gunman's own, if it is one.
    pub fn gun(self) -> Option<Weapon> {
        match self {
            Self::Shotgun => Some(SHOTGUN),
            Self::Hammer | Self::Tonic => None,
        }
    }

    /// What a hired patrol brings. The seed decides whether it is somebody else's.
    fn hired(employer: FactionId, seed: u64) -> Option<Self> {
        // The bits below these pick the client, the creatures and the crew.
        let own = Self::of(employer);
        if !(seed >> 40).is_multiple_of(BORROWED_ODDS) {
            return own;
        }
        let others: Vec<Self> = Self::ALL.into_iter().filter(|&s| Some(s) != own).collect();
        let pick = (seed >> 48).checked_rem(others.len() as u64)?;
        others.get(usize::try_from(pick).ok()?).copied()
    }
}

/// Fixed when a mission is launched, so a retry meets the same patrol.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Issue {
    pub employer: FactionId,
    pub grade: Grade,
    /// What the Bureau's research has taught the employer.
    pub gifts: Gifts,
    pub signature: Option<Signature>,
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
    /// The issue of a hired patrol, with whatever `seed` has it bring.
    pub(crate) fn hired(employer: FactionId, day: u64, gifts: Gifts, seed: u64) -> Self {
        let grade = Grade::on(day);
        let full = grade == Grade::Full;
        Self {
            employer,
            grade,
            gifts,
            signature: full.then(|| Signature::hired(employer, seed)).flatten(),
        }
    }

    /// The issue of an owner's own guards, who are never sent out with one pistol and always
    /// carry their own item.
    pub(crate) fn guards(owner: FactionId, day: u64, gifts: Gifts) -> Self {
        let grade = Grade::on(day).max(Grade::House);
        let full = grade == Grade::Full;
        Self {
            employer: owner,
            grade,
            gifts,
            signature: full.then(|| Signature::of(owner)).flatten(),
        }
    }

    /// `None` while the patrol still has whatever the street sells.
    pub fn kit(self) -> Option<Kit> {
        (self.grade > Grade::Street).then(|| Kit::of(self.employer))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::factions::TEAMS;

    fn brought(employer: FactionId, day: u64) -> Vec<Option<Signature>> {
        (0..u64::from(u16::MAX))
            .step_by(7)
            .map(|n| Issue::hired(employer, day, Gifts::default(), n << 40).signature)
            .collect()
    }

    #[test]
    fn employers_send_their_own_item_from_day_fourteen_three_times_in_four() {
        for employer in TEAMS {
            assert!(brought(employer, FULL_DAY - 1).iter().all(Option::is_none));
            let items = brought(employer, FULL_DAY);
            let own = Signature::of(employer);
            let borrowed = items.iter().filter(|&&s| s != own).count();
            let share = borrowed * 100 / items.len();
            assert!((24..=26).contains(&share), "{employer:?}: {share}%");
            for other in Signature::ALL.into_iter().filter(|&s| Some(s) != own) {
                assert!(items.contains(&Some(other)), "{employer:?} {other:?}");
            }
        }
    }

    #[test]
    fn an_owners_own_guards_always_carry_their_own_item() {
        for owner in TEAMS {
            let on = |day| Issue::guards(owner, day, Gifts::default());
            assert_eq!(on(1).signature, None);
            assert_eq!(on(FULL_DAY).signature, Signature::of(owner));
        }
    }
}
