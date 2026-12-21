//! Persistent deed counts. Thresholds also encode ownership, so there is
//! no second list of unlocked abilities to get out of sync.
pub const KNACK_CAP: usize = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Knack {
    Quickdraw,
    Sentinel,
    Medic,
    Usher,
    Spotter,
    Deadeye,
    Anatomist,
}

impl Knack {
    /// Stable order in tactical recordings and hashes.
    pub const ALL: [Self; 7] = [
        Self::Quickdraw,
        Self::Sentinel,
        Self::Medic,
        Self::Usher,
        Self::Spotter,
        Self::Deadeye,
        Self::Anatomist,
    ];

    pub const fn name(self) -> &'static str {
        match self {
            Self::Quickdraw => "Quickdraw",
            Self::Sentinel => "Sentinel",
            Self::Medic => "Medic",
            Self::Usher => "Usher",
            Self::Spotter => "Spotter",
            Self::Deadeye => "Deadeye",
            Self::Anatomist => "Anatomist",
        }
    }

    pub const fn threshold(self) -> u8 {
        match self {
            Self::Quickdraw | Self::Deadeye => 6,
            Self::Anatomist => 2,
            Self::Sentinel => 4,
            Self::Medic => 3,
            Self::Usher | Self::Spotter => 6,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Knacks([u8; Knack::ALL.len()]);

impl Knacks {
    pub fn checked(counts: [u8; Knack::ALL.len()]) -> Option<Self> {
        let progress = Self(counts);
        (progress.earned() <= KNACK_CAP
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

    pub fn earned(self) -> usize {
        Knack::ALL.into_iter().filter(|&k| self.has(k)).count()
    }

    // Process in deed order so two milestones competing for the last
    // slot cannot be decided by display order at debrief.
    pub(crate) fn record(&mut self, k: Knack) {
        if !self.has(k) && self.earned() < KNACK_CAP {
            self.0[k as usize] += 1;
        }
    }
}
