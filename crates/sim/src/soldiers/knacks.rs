//! Persistent deed counts. Thresholds also encode ownership, so there is
//! no second list of unlocked abilities to get out of sync.
/// Ordinary knacks an agent keeps. They are never swapped.
pub const KNACK_CAP: usize = 3;
/// The separate slot for something the horror taught them.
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
}

impl Knack {
    /// Stable order in tactical recordings and hashes.
    pub const ALL: [Self; 22] = [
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
    ];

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

    /// Counted since campaign journal v55. Earlier attempts never credit them.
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
        matches!(self, Self::BorrowedEyes)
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
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Knacks([u8; Knack::ALL.len()]);

impl Knacks {
    /// Counts in `Knack::ALL` order. A shorter list leaves the rest at zero.
    pub fn checked<const N: usize>(counts: [u8; N]) -> Option<Self> {
        let mut all = [0; Knack::ALL.len()];
        all.get_mut(..N)?.copy_from_slice(&counts);
        let progress = Self(all);
        (progress.earned() <= KNACK_CAP
            && progress.uncanny() <= UNCANNY_CAP
            && Knack::ALL
                .into_iter()
                .all(|k| progress.count(k) <= k.threshold()))
        .then_some(progress)
    }

    pub fn count(self, k: Knack) -> u8 {
        self.0[k as usize]
    }

    pub fn has(self, k: Knack) -> bool {
        self.count(k) == k.threshold()
    }

    /// Ordinary knacks earned.
    pub fn earned(self) -> usize {
        self.held(false)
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
        if k.uncanny() {
            self.uncanny() < UNCANNY_CAP
        } else {
            self.earned() < KNACK_CAP
        }
    }

    // Process in deed order so two milestones competing for the last
    // slot cannot be decided by display order at debrief.
    pub(crate) fn record(&mut self, k: Knack) {
        if !self.has(k) && self.has_room(k) {
            self.0[k as usize] += 1;
        }
    }
}
