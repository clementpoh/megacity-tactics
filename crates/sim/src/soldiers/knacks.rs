//! Persistent deed counts. Thresholds also encode ownership, so there is
//! no second list of unlocked abilities to get out of sync.
/// Ordinary knacks an agent keeps. They are never swapped.
pub const KNACK_CAP: usize = 3;
/// Starting uncanny capacity. Veterans gain one more slot.
pub const UNCANNY_CAP: usize = 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Knack {
    Quickdraw,
    Sentinel,
    Medic,
    Usher,
    Spotter,
    Deadeye,
    Anatomist,
    Breacher,
    QuietHands,
    Knifework,
    Bouncer,
    Steady,
    Bearer,
    Breakfall,
    BorrowedEyes,
    AfterYou,
    Guardian,
    Judo,
    LoadBearer,
    Discretion,
    Scrambler,
    PressLiaison,
    Catfoot,
    Slipstream,
    Sidestep,
    FiremansLift,
    Relay,
    SecondPairOfHands,
    LastOneOut,
    StayWithMe,
    Plumber,
    LiveWire,
    Doorman,
    FurnitureMover,
    Locksmith,
    Improviser,
    FamiliarFace,
    TrafficWarden,
    SteadyVoice,
    FollowThrough,
    Wrestler,
    Counterweight,
    Opportunist,
    WaterReader,
    ColdReader,
    HeatSense,
    Matador,
    Undertow,
    BadFeeling,
    DejaVu,
    Leapfrog,
    OldRoutine,
    IOweYou,
    DoubleAct,
    WithoutAWord,
}

impl Knack {
    /// Stable order in tactical recordings and hashes.
    pub const ALL: [Self; 55] = [
        Self::Quickdraw,
        Self::Sentinel,
        Self::Medic,
        Self::Usher,
        Self::Spotter,
        Self::Deadeye,
        Self::Anatomist,
        Self::Breacher,
        Self::QuietHands,
        Self::Knifework,
        Self::Bouncer,
        Self::Steady,
        Self::Bearer,
        Self::Breakfall,
        Self::BorrowedEyes,
        Self::AfterYou,
        Self::Guardian,
        Self::Judo,
        Self::LoadBearer,
        Self::Discretion,
        Self::Scrambler,
        Self::PressLiaison,
        Self::Catfoot,
        Self::Slipstream,
        Self::Sidestep,
        Self::FiremansLift,
        Self::Relay,
        Self::SecondPairOfHands,
        Self::LastOneOut,
        Self::StayWithMe,
        Self::Plumber,
        Self::LiveWire,
        Self::Doorman,
        Self::FurnitureMover,
        Self::Locksmith,
        Self::Improviser,
        Self::FamiliarFace,
        Self::TrafficWarden,
        Self::SteadyVoice,
        Self::FollowThrough,
        Self::Wrestler,
        Self::Counterweight,
        Self::Opportunist,
        Self::WaterReader,
        Self::ColdReader,
        Self::HeatSense,
        Self::Matador,
        Self::Undertow,
        Self::BadFeeling,
        Self::DejaVu,
        Self::Leapfrog,
        Self::OldRoutine,
        Self::IOweYou,
        Self::DoubleAct,
        Self::WithoutAWord,
    ];
    pub const TALENTS: [Self; 28] = [
        Self::Catfoot,
        Self::Slipstream,
        Self::Sidestep,
        Self::FiremansLift,
        Self::Relay,
        Self::SecondPairOfHands,
        Self::LastOneOut,
        Self::StayWithMe,
        Self::Plumber,
        Self::LiveWire,
        Self::Doorman,
        Self::FurnitureMover,
        Self::Locksmith,
        Self::Improviser,
        Self::FamiliarFace,
        Self::TrafficWarden,
        Self::SteadyVoice,
        Self::FollowThrough,
        Self::Wrestler,
        Self::Counterweight,
        Self::Opportunist,
        Self::WaterReader,
        Self::ColdReader,
        Self::HeatSense,
        Self::Matador,
        Self::Undertow,
        Self::BadFeeling,
        Self::DejaVu,
    ];
    pub const PAIRS: [Self; 5] = [
        Self::Leapfrog,
        Self::OldRoutine,
        Self::IOweYou,
        Self::DoubleAct,
        Self::WithoutAWord,
    ];
    pub const fn shared(self) -> bool {
        matches!(
            self,
            Self::Leapfrog
                | Self::OldRoutine
                | Self::IOweYou
                | Self::DoubleAct
                | Self::WithoutAWord
        )
    }
    /// Counted since campaign journal v52. Earlier attempts never credit them.
    pub const FIELDCRAFT: [Self; 7] = [
        Self::Breacher,
        Self::QuietHands,
        Self::Knifework,
        Self::Bouncer,
        Self::Steady,
        Self::Bearer,
        Self::Breakfall,
    ];

    /// Counted since campaign journal v56. Earlier attempts never credit them.
    pub const STREETCRAFT: [Self; 8] = [
        Self::BorrowedEyes,
        Self::AfterYou,
        Self::Guardian,
        Self::Judo,
        Self::LoadBearer,
        Self::Discretion,
        Self::Scrambler,
        Self::PressLiaison,
    ];

    /// Whether it takes the uncanny slot instead of an ordinary one.
    pub const fn uncanny(self) -> bool {
        matches!(
            self,
            Self::BorrowedEyes
                | Self::WaterReader
                | Self::ColdReader
                | Self::HeatSense
                | Self::Matador
                | Self::Undertow
                | Self::BadFeeling
                | Self::DejaVu
        )
    }

    pub const fn name(self) -> &'static str {
        match self {
            Self::Quickdraw => "Quickdraw",
            Self::Sentinel => "Sentinel",
            Self::Medic => "Medic",
            Self::Usher => "Usher",
            Self::Spotter => "Spotter",
            Self::Deadeye => "Deadeye",
            Self::Anatomist => "Anatomist",
            Self::Breacher => "Breacher",
            Self::QuietHands => "Quiet hands",
            Self::Knifework => "Knifework",
            Self::Bouncer => "Bouncer",
            Self::Steady => "Steady",
            Self::Bearer => "Bearer",
            Self::Breakfall => "Breakfall",
            Self::BorrowedEyes => "Borrowed Eyes",
            Self::AfterYou => "After You",
            Self::Guardian => "Guardian",
            Self::Judo => "Judo",
            Self::LoadBearer => "Load Bearer",
            Self::Discretion => "Discretion",
            Self::Scrambler => "Scrambler",
            Self::PressLiaison => "Press Liaison",
            Self::Catfoot => "Catfoot",
            Self::Slipstream => "Slipstream",
            Self::Sidestep => "Sidestep",
            Self::FiremansLift => "Fireman’s Lift",
            Self::Relay => "Relay",
            Self::SecondPairOfHands => "Second Pair of Hands",
            Self::LastOneOut => "Last One Out",
            Self::StayWithMe => "Stay With Me",
            Self::Plumber => "Plumber",
            Self::LiveWire => "Live Wire",
            Self::Doorman => "Doorman",
            Self::FurnitureMover => "Furniture Mover",
            Self::Locksmith => "Locksmith",
            Self::Improviser => "Improviser",
            Self::FamiliarFace => "Familiar Face",
            Self::TrafficWarden => "Traffic Warden",
            Self::SteadyVoice => "Steady Voice",
            Self::FollowThrough => "Follow-through",
            Self::Wrestler => "Wrestler",
            Self::Counterweight => "Counterweight",
            Self::Opportunist => "Opportunist",
            Self::WaterReader => "Water Reader",
            Self::ColdReader => "Cold Reader",
            Self::HeatSense => "Heat Sense",
            Self::Matador => "Matador",
            Self::Undertow => "Undertow",
            Self::BadFeeling => "Bad Feeling",
            Self::DejaVu => "Déjà Vu",
            Self::Leapfrog => "Leapfrog",
            Self::OldRoutine => "Old Routine",
            Self::IOweYou => "I Owe You",
            Self::DoubleAct => "Double Act",
            Self::WithoutAWord => "Without a Word",
        }
    }

    pub const fn threshold(self) -> u8 {
        match self {
            Self::Quickdraw | Self::Deadeye | Self::Knifework => 6,
            Self::Anatomist => 2,
            Self::Steady | Self::Scrambler => 5,
            Self::Sentinel | Self::Bouncer => 4,
            Self::Medic
            | Self::Breacher
            | Self::QuietHands
            | Self::Bearer
            | Self::Breakfall
            | Self::BorrowedEyes
            | Self::AfterYou
            | Self::Guardian
            | Self::Judo
            | Self::LoadBearer
            | Self::Discretion
            | Self::PressLiaison => 3,
            Self::Usher | Self::Spotter => 6,
            Self::Catfoot => 3,
            Self::Slipstream => 6,
            Self::Sidestep => 5,
            Self::FiremansLift => 3,
            Self::Relay => 3,
            Self::SecondPairOfHands => 3,
            Self::LastOneOut => 3,
            Self::StayWithMe => 3,
            Self::Plumber => 3,
            Self::LiveWire => 3,
            Self::Doorman => 5,
            Self::FurnitureMover => 3,
            Self::Locksmith => 4,
            Self::Improviser => 4,
            Self::FamiliarFace => 8,
            Self::TrafficWarden => 3,
            Self::SteadyVoice => 4,
            Self::FollowThrough => 4,
            Self::Wrestler => 4,
            Self::Counterweight => 3,
            Self::Opportunist => 5,
            Self::WaterReader => 3,
            Self::ColdReader => 3,
            Self::HeatSense => 3,
            Self::Matador => 3,
            Self::Undertow => 3,
            Self::BadFeeling => 3,
            Self::DejaVu => 3,
            Self::Leapfrog => 6,
            Self::OldRoutine => 5,
            Self::IOweYou => 2,
            Self::DoubleAct => 3,
            Self::WithoutAWord => 3,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Knacks {
    counts: [u8; Knack::ALL.len()],
    pub(crate) veteran: bool,
}

impl Default for Knacks {
    fn default() -> Self {
        Self {
            counts: [0; Knack::ALL.len()],
            veteran: false,
        }
    }
}
impl Knacks {
    /// Counts in `Knack::ALL` order. A shorter list leaves the rest at zero.
    pub fn checked<const N: usize>(counts: [u8; N]) -> Option<Self> {
        Self::checked_for_service(counts, false)
    }

    /// Standalone recordings carry the deployment's eligibility without a casebook.
    pub fn checked_for_service<const N: usize>(counts: [u8; N], veteran: bool) -> Option<Self> {
        let mut all = [0; Knack::ALL.len()];
        all.get_mut(..N)?.copy_from_slice(&counts);
        let progress = Self {
            counts: all,
            veteran,
        };
        (progress.earned() <= KNACK_CAP
            && progress.uncanny() <= progress.uncanny_cap()
            && Knack::ALL
                .into_iter()
                .all(|k| progress.count(k) <= if k.shared() { 0 } else { k.threshold() }))
        .then_some(progress)
    }

    pub fn count(self, k: Knack) -> u8 {
        self.counts[k as usize]
    }

    pub fn has(self, k: Knack) -> bool {
        self.count(k) == k.threshold()
    }

    /// Ordinary knacks earned.
    pub fn earned(self) -> usize {
        self.held(false)
    }

    pub fn uncanny_cap(self) -> usize {
        UNCANNY_CAP + usize::from(self.veteran)
    }

    /// Uncanny knacks earned.
    pub fn uncanny(self) -> usize {
        self.held(true)
    }

    fn held(self, uncanny: bool) -> usize {
        Knack::ALL
            .into_iter()
            .filter(|&k| k.uncanny() == uncanny && self.has(k))
            .count()
    }

    /// Whether the kind of slot `k` needs is still free.
    pub fn has_room(self, k: Knack) -> bool {
        if k.shared() {
            false
        } else if k.uncanny() {
            self.uncanny() < self.uncanny_cap()
        } else {
            self.earned() < KNACK_CAP
        }
    }

    /// A final deed can still unlock this individual knack. Do not advertise
    /// stored partial credit after another knack has taken the last slot.
    pub fn one_away(self, k: Knack) -> bool {
        self.count(k) + 1 == k.threshold() && self.has_room(k)
    }

    // Process in deed order so two milestones competing for the last
    // slot cannot be decided by display order at debrief.
    pub(crate) fn record(&mut self, k: Knack) {
        if !self.has(k) && self.has_room(k) {
            self.counts[k as usize] += 1;
        }
    }
}
