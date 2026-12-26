//! The playable part of the research web (ADR 0016, `docs/design/research.md`): what each
//! project costs, what opens it and what it unlocks. `city/web.rs` runs them in a campaign.
use crate::battle::UnitKind;
use crate::equipment::{Backpack, Belt, Item, MainWeapon, Pouch};
use crate::headquarters::Room;

/// Extra days a new case waits once Signals is finished.
pub const SIGNALS_DAYS: u32 = 1;
/// How much faster a stat grows below half its cap once Training doctrine is finished.
pub const GREEN_MULTIPLIER: u8 = 2;
/// Standing with House Amarant once the Bureau grafts its own agents (H6).
pub const GRAFT_STANDING: i32 = -3;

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
    CellCarbine,
    FieldStims,
    HeatCell,
    MuscleGrafts,
    HomeCharges,
    SedativeDarts,
    SpotterDrone,
    GutStone,
    HuskTissue,
    FlockDissection,
    CuttingRig,
    LastStand,
    FlightHarness,
}

/// A creature study with its own case file (`city::Research`), outside the web's list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CaseStudy {
    /// U8, from a Stoker.
    HeatOrgan,
    /// U3.
    VatbornTissue,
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
    pub const ALL: [Self; 25] = [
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
        Self::CellCarbine,
        Self::FieldStims,
        Self::HeatCell,
        Self::MuscleGrafts,
        Self::HomeCharges,
        Self::SedativeDarts,
        Self::SpotterDrone,
        Self::GutStone,
        Self::HuskTissue,
        Self::FlockDissection,
        Self::CuttingRig,
        Self::LastStand,
        Self::FlightHarness,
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
            Self::CellCarbine => "C4",
            Self::FieldStims => "C8",
            Self::HeatCell => "H4",
            Self::MuscleGrafts => "H6",
            Self::HomeCharges => "S5",
            Self::SedativeDarts => "C9",
            Self::SpotterDrone => "C10",
            Self::GutStone => "U7",
            Self::HuskTissue => "U10",
            Self::FlockDissection => "U11",
            Self::CuttingRig => "H5",
            Self::LastStand => "H8",
            Self::FlightHarness => "H10",
        }
    }

    pub fn from_code(code: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|p| p.code() == code)
    }

    pub fn track(self) -> Track {
        match self {
            Self::Composites | Self::Signals | Self::Training | Self::HomeCharges => {
                Track::Starting
            }
            Self::GunPattern
            | Self::QuietRounds
            | Self::PlatePattern
            | Self::CellCarbine
            | Self::FieldStims
            | Self::SedativeDarts
            | Self::SpotterDrone => Track::Conventional,
            Self::WindowAutopsy
            | Self::SiltSample
            | Self::PlateGraft
            | Self::GutStone
            | Self::HuskTissue
            | Self::FlockDissection => Track::Unknown,
            Self::LinkedSights
            | Self::SealedSuit
            | Self::BulwarkPlate
            | Self::HeatCell
            | Self::MuscleGrafts
            | Self::CuttingRig
            | Self::LastStand
            | Self::FlightHarness => Track::Hybrid,
        }
    }

    /// The projects that must be finished before this one appears.
    pub fn parents(self) -> &'static [Self] {
        match self {
            Self::QuietRounds => &[Self::GunPattern],
            Self::LinkedSights => &[Self::Signals, Self::WindowAutopsy],
            Self::SealedSuit => &[Self::Composites, Self::SiltSample],
            Self::BulwarkPlate => &[Self::PlatePattern, Self::PlateGraft],
            Self::HeatCell => &[Self::CellCarbine],
            Self::MuscleGrafts | Self::SedativeDarts => &[Self::FieldStims],
            Self::CuttingRig => &[Self::HomeCharges, Self::GutStone],
            Self::LastStand => &[Self::SedativeDarts, Self::HuskTissue],
            Self::FlightHarness => &[Self::SpotterDrone, Self::FlockDissection],
            _ => &[],
        }
    }

    /// The case file that must also be finished before this one appears.
    pub fn case_study(self) -> Option<CaseStudy> {
        match self {
            Self::HeatCell => Some(CaseStudy::HeatOrgan),
            Self::MuscleGrafts => Some(CaseStudy::VatbornTissue),
            _ => None,
        }
    }

    /// The item the Bureau has to get hold of before this project appears. It owns a rifle
    /// and a suit of plate from the start, so their patterns need nothing.
    pub fn opened_by(self) -> Option<Item> {
        match self {
            Self::CellCarbine => Some(Item::Main(MainWeapon::CellCarbine)),
            Self::FieldStims => Some(Item::Belt(Pouch::First, Belt::FieldStim)),
            Self::SpotterDrone => Some(Item::Backpack(Backpack::SpotterDrone)),
            _ => None,
        }
    }

    /// The study that a creature's body opens. The Stoker and the Vatborn have their own
    /// case files (`city::Research`).
    pub fn study_of(kind: UnitKind) -> Option<Self> {
        match kind {
            UnitKind::Window => Some(Self::WindowAutopsy),
            UnitKind::Silt => Some(Self::SiltSample),
            UnitKind::Bulwark => Some(Self::PlateGraft),
            UnitKind::Borer => Some(Self::GutStone),
            UnitKind::Husk(_) => Some(Self::HuskTissue),
            UnitKind::Murmuration => Some(Self::FlockDissection),
            UnitKind::Standard | UnitKind::Stoker(_) | UnitKind::Vatborn => None,
        }
    }

    pub fn cost(self) -> i32 {
        match self {
            Self::Signals | Self::Training => 20,
            Self::Composites | Self::HomeCharges => 30,
            Self::GunPattern
            | Self::QuietRounds
            | Self::CellCarbine
            | Self::FieldStims
            | Self::SedativeDarts
            | Self::SpotterDrone => 40,
            Self::PlatePattern => 50,
            Self::WindowAutopsy
            | Self::SiltSample
            | Self::PlateGraft
            | Self::GutStone
            | Self::HuskTissue
            | Self::FlockDissection => crate::city::STUDY_COST,
            Self::LinkedSights
            | Self::SealedSuit
            | Self::BulwarkPlate
            | Self::HeatCell
            | Self::MuscleGrafts
            | Self::CuttingRig
            | Self::LastStand
            | Self::FlightHarness => 60,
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
                | Self::HeatCell
                | Self::GutStone
                | Self::HuskTissue
                | Self::FlockDissection
        )
    }
}

/// Finished research that a squad takes into a mission, fixed at dispatch.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Briefing(u32);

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
