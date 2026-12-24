//! The playable part of the research web (ADR 0016, `docs/design/research.md`): what each
//! project costs, what opens it and what it unlocks. `city/web.rs` runs them in a campaign.
use crate::battle::UnitKind;
use crate::headquarters::Room;

/// Extra days a new case waits once Signals is finished.
pub const SIGNALS_DAYS: u32 = 1;
/// How much faster a stat grows below half its cap once Training doctrine is finished.
pub const GREEN_MULTIPLIER: u8 = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Project {
    Composites,
    Signals,
    Training,
    GunPattern,
    QuietRounds,
    PlatePattern,
    WindowAutopsy,
    SiltSample,
    PlateGraft,
    LinkedSights,
    SealedSuit,
    BulwarkPlate,
}

/// The tracks of the web that can be played.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Track {
    /// The Bureau's own human technology. Open on the first day.
    Starting,
    /// Making a faction's gear at home.
    Conventional,
    /// The study of one creature.
    Unknown,
    /// Gear from one human project and one study.
    Hybrid,
}

impl Track {
    pub const ALL: [Self; 4] = [
        Self::Starting,
        Self::Conventional,
        Self::Unknown,
        Self::Hybrid,
    ];

    /// The room the work needs. The Bureau's own ideas need only a desk.
    pub fn room(self) -> Option<Room> {
        match self {
            Self::Starting => None,
            Self::Conventional => Some(Room::Workshop),
            Self::Unknown | Self::Hybrid => Some(Room::Laboratory),
        }
    }

    /// Work on horror matter exposes the laboratory and draws the sleeper's attention.
    pub fn is_exposed(self) -> bool {
        matches!(self, Self::Unknown | Self::Hybrid)
    }
}

impl Project {
    pub const ALL: [Self; 12] = [
        Self::Composites,
        Self::Signals,
        Self::Training,
        Self::GunPattern,
        Self::QuietRounds,
        Self::PlatePattern,
        Self::WindowAutopsy,
        Self::SiltSample,
        Self::PlateGraft,
        Self::LinkedSights,
        Self::SealedSuit,
        Self::BulwarkPlate,
    ];

    /// The number in `docs/design/research.md`. Also the name used in campaign journals
    /// and recordings. Never change one.
    pub fn code(self) -> &'static str {
        match self {
            Self::Composites => "S3",
            Self::Signals => "S4",
            Self::Training => "S6",
            Self::GunPattern => "C1",
            Self::QuietRounds => "C2",
            Self::PlatePattern => "C3",
            Self::WindowAutopsy => "U1",
            Self::SiltSample => "U5",
            Self::PlateGraft => "U12",
            Self::LinkedSights => "H2",
            Self::SealedSuit => "H9",
            Self::BulwarkPlate => "H11",
        }
    }

    pub fn from_code(code: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|p| p.code() == code)
    }

    pub fn track(self) -> Track {
        match self {
            Self::Composites | Self::Signals | Self::Training => Track::Starting,
            Self::GunPattern | Self::QuietRounds | Self::PlatePattern => Track::Conventional,
            Self::WindowAutopsy | Self::SiltSample | Self::PlateGraft => Track::Unknown,
            Self::LinkedSights | Self::SealedSuit | Self::BulwarkPlate => Track::Hybrid,
        }
    }

    /// The projects that must be finished before this one appears.
    pub fn parents(self) -> &'static [Self] {
        match self {
            Self::QuietRounds => &[Self::GunPattern],
            Self::LinkedSights => &[Self::Signals, Self::WindowAutopsy],
            Self::SealedSuit => &[Self::Composites, Self::SiltSample],
            Self::BulwarkPlate => &[Self::PlatePattern, Self::PlateGraft],
            _ => &[],
        }
    }

    /// The study that a creature's body opens. The Stoker and the Vatborn have their own
    /// case files (`city::Research`).
    pub fn study_of(kind: UnitKind) -> Option<Self> {
        match kind {
            UnitKind::Window => Some(Self::WindowAutopsy),
            UnitKind::Silt => Some(Self::SiltSample),
            UnitKind::Bulwark => Some(Self::PlateGraft),
            UnitKind::Standard | UnitKind::Stoker(_) | UnitKind::Vatborn => None,
        }
    }

    pub fn cost(self) -> i32 {
        match self {
            Self::Signals | Self::Training => 20,
            Self::Composites => 30,
            Self::GunPattern | Self::QuietRounds => 40,
            Self::PlatePattern => 50,
            Self::WindowAutopsy | Self::SiltSample | Self::PlateGraft => crate::city::STUDY_COST,
            Self::LinkedSights | Self::SealedSuit | Self::BulwarkPlate => 60,
        }
    }

    pub fn days(self) -> u64 {
        match self.track() {
            Track::Starting => 2,
            Track::Conventional => 3,
            Track::Unknown => crate::city::STUDY_DAYS,
            Track::Hybrid => 4,
        }
    }

    /// Whether finishing it changes what a squad can do in the field.
    fn in_field(self) -> bool {
        matches!(
            self,
            Self::Training
                | Self::WindowAutopsy
                | Self::SiltSample
                | Self::PlateGraft
                | Self::LinkedSights
        )
    }
}

/// Finished research that a squad takes into a mission, fixed at dispatch.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Briefing(u16);

impl Briefing {
    /// Keeps only the projects that matter in the field.
    pub fn of(projects: impl IntoIterator<Item = Project>) -> Self {
        let bits = projects
            .into_iter()
            .filter(|p| p.in_field())
            .fold(0, |bits, p| bits | 1 << p as u16);
        Self(bits)
    }

    pub fn has(self, project: Project) -> bool {
        self.0 & 1 << project as u16 != 0
    }

    pub fn projects(self) -> impl Iterator<Item = Project> {
        Project::ALL.into_iter().filter(move |&p| self.has(p))
    }

    pub fn is_empty(self) -> bool {
        self.0 == 0
    }

    /// Fixed for the replay hash. Append new projects to keep existing codes stable.
    pub(crate) fn code(self) -> u64 {
        u64::from(self.0)
    }
}
