//! The three revelation case boards (ADR 0016): the questions that each act turns on and
//! the evidence that answers them. `city/casework.rs` runs them in a campaign.
use crate::projects::Project;

/// Days the evidence office needs to test one link.
pub const LINK_DAYS: u64 = 1;
/// Laboratory exposure from each false lead.
pub const FALSE_LEAD_EXPOSURE: u8 = 1;
/// Spread that a false lead adds where its evidence came from.
pub const FALSE_LEAD_SPREAD: u8 = 5;
/// Extra spread that an Investigation or Containment win clears for each finished board.
pub const REVELATION_RELIEF: u8 = 3;
/// Every this many days, the post brings a record that the current board still lacks.
pub const POST_INTERVAL: u64 = 30;

/// One board for each act. A board opens when the one before it is finished.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Board {
    /// Act 1: every case leads back to one place.
    Source,
    /// Act 2: what the city's power is drawn from.
    Wellspring,
    /// Act 3: what happened beyond the dome.
    Outside,
}

/// A question on a board. It stays a loose thread until evidence answers it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Thread {
    /// How it passes between people.
    Contagion,
    /// How it moves between districts.
    Route,
    /// Where it started.
    Origin,
    /// What the creatures have in common.
    Hunger,
    /// Who knew before the Bureau did.
    Foreknowledge,
    /// What the Wellspring burns.
    Fuel,
    /// What the crews below can hear.
    Sound,
    /// How long the Wellspring was meant to run.
    Term,
    /// What happens when the city draws more power.
    Demand,
    /// Who kept it quiet.
    Silence,
    /// What the old world built.
    Shaft,
    /// The order in which the old world went quiet.
    Sequence,
    /// Why anyone survived.
    Survivors,
    /// Why the silent enclave stopped answering.
    LostRoute,
    /// Who chose the history taught in schools.
    Lesson,
}

/// Extra host standing for a requested win covered by a finished board.
pub const BOARD_STANDING: i32 = 2;

impl Board {
    pub fn contract(self) -> crate::objectives::Task {
        use crate::objectives::Task;
        match self {
            Self::Source => Task::Rescue,
            Self::Wellspring => Task::Containment,
            Self::Outside => Task::Investigation,
        }
    }

    pub const ALL: [Self; 3] = [Self::Source, Self::Wellspring, Self::Outside];

    pub fn threads(self) -> [Thread; 5] {
        use Thread::*;
        match self {
            Self::Source => [Contagion, Route, Origin, Hunger, Foreknowledge],
            Self::Wellspring => [Fuel, Sound, Term, Demand, Silence],
            Self::Outside => [Shaft, Sequence, Survivors, LostRoute, Lesson],
        }
    }
}

impl Thread {
    pub fn all() -> impl Iterator<Item = Self> {
        Board::ALL.into_iter().flat_map(Board::threads)
    }

    /// The name used in campaign journals. Never change one.
    pub fn code(self) -> &'static str {
        match self {
            Self::Contagion => "contagion",
            Self::Route => "route",
            Self::Origin => "origin",
            Self::Hunger => "hunger",
            Self::Foreknowledge => "foreknowledge",
            Self::Fuel => "fuel",
            Self::Sound => "sound",
            Self::Term => "term",
            Self::Demand => "demand",
            Self::Silence => "silence",
            Self::Shaft => "shaft",
            Self::Sequence => "sequence",
            Self::Survivors => "survivors",
            Self::LostRoute => "lost-route",
            Self::Lesson => "lesson",
        }
    }

    pub fn from_code(code: &str) -> Option<Self> {
        Self::all().find(|t| t.code() == code)
    }
}

/// A piece of evidence. Each one answers exactly one question.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Clue {
    /// A document from a successful Investigation, or from the post.
    Record(Thread),
    /// What somebody said after a successful Rescue.
    Account(Thread),
    /// A finished creature study in the research web.
    Study(Project),
    HeatOrgan,
    /// What watching a live Stoker showed (ADR 0027).
    LiveStoker,
    VatbornTissue,
    /// The Early Ward's patients.
    Screening,
    /// A patient describes the sound beyond the sealed door.
    WardAccount,
    /// The founding-era records stack below the house.
    RecordsStack,
}

impl Clue {
    pub fn all() -> impl Iterator<Item = Self> {
        let found = Thread::all().flat_map(|t| [Self::Record(t), Self::Account(t)]);
        found.chain(Self::FILED)
    }

    /// Evidence that the campaign's other files already hold. Nothing here is stored twice.
    pub const FILED: [Self; 11] = [
        Self::Study(Project::WindowAutopsy),
        Self::Study(Project::SiltSample),
        Self::Study(Project::PlateGraft),
        Self::Study(Project::GutStone),
        Self::Study(Project::HuskTissue),
        Self::HeatOrgan,
        Self::LiveStoker,
        Self::VatbornTissue,
        Self::Screening,
        Self::WardAccount,
        Self::RecordsStack,
    ];

    /// The question it answers, or `None` for a study with no bearing on any board.
    pub fn answers(self) -> Option<Thread> {
        Some(match self {
            Self::Record(thread) | Self::Account(thread) => thread,
            Self::Study(Project::WindowAutopsy) | Self::Screening => Thread::Contagion,
            Self::Study(Project::SiltSample) => Thread::Route,
            Self::Study(Project::PlateGraft) | Self::HeatOrgan | Self::VatbornTissue => {
                Thread::Hunger
            }
            Self::Study(Project::GutStone) => Thread::Shaft,
            Self::Study(Project::HuskTissue) => Thread::Sequence,
            Self::LiveStoker => Thread::Demand,
            Self::WardAccount => Thread::Sound,
            Self::RecordsStack => Thread::Term,
            Self::Study(_) => return None,
        })
    }

    /// The name used in campaign journals. Never change one.
    pub fn code(self) -> String {
        match self {
            Self::Record(thread) => format!("record:{}", thread.code()),
            Self::Account(thread) => format!("account:{}", thread.code()),
            Self::Study(project) => format!("study:{}", project.code()),
            Self::HeatOrgan => "heat-organ".into(),
            Self::LiveStoker => "live-stoker".into(),
            Self::VatbornTissue => "vatborn-tissue".into(),
            Self::Screening => "screening".into(),
            Self::WardAccount => "ward-account".into(),
            Self::RecordsStack => "records-stack".into(),
        }
    }

    pub fn from_code(code: &str) -> Option<Self> {
        Self::all().find(|c| c.code() == code)
    }
}
