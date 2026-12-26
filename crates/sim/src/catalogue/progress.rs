//! What the Bureau has learned about each creature (ADR 0050).
//!
//! A battle collects `Encounters` and the campaign adds them to its `Files` at debrief.
//! Both are derived from replayed commands, so neither is hashed or saved.
use super::{Card, Learned, Line, Subject};
use crate::battle::UnitKind;
use crate::crews::Crew;
use crate::projects::Project;
use std::collections::{BTreeMap, BTreeSet};

/// Defeats across a campaign that fill in what a team could have seen for itself.
pub const EXPERIENCE: u32 = 3;
/// The same for a creature the campaign fields only once.
pub const RARE_EXPERIENCE: u32 = 1;

impl Card {
    pub fn experience(self) -> u32 {
        match self {
            Self::Bulwark | Self::Vatborn => RARE_EXPERIENCE,
            Self::Silt
            | Self::Window
            | Self::Stoker
            | Self::Borer
            | Self::Husk
            | Self::Murmuration => EXPERIENCE,
            // Issued cards have nothing left to learn.
            Self::Carbine
            | Self::Water
            | Self::LiveWater
            | Self::Fire
            | Self::Steam
            | Self::Oil
            | Self::Foam
            | Self::Gas => 0,
        }
    }
}

/// One mission's sightings and defeats, and the hired group the team saw, if any.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Encounters(BTreeMap<Card, u32>, Option<Crew>);

impl Encounters {
    pub(crate) fn meet(&mut self, crew: Crew) {
        self.1 = Some(crew);
    }

    /// The gang or private force whose people the team saw (ADR 0053).
    pub fn crew(&self) -> Option<Crew> {
        self.1
    }

    /// Whether the squad has seen no creature worth a card.
    pub(crate) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub(crate) fn sight(&mut self, kind: UnitKind) {
        if let Some(card) = Card::of_unit(kind) {
            self.0.entry(card).or_default();
        }
    }

    /// The team can only report the loss of a kind it has seen.
    pub(crate) fn defeat(&mut self, kind: UnitKind) {
        if let Some(count) = Card::of_unit(kind).and_then(|card| self.0.get_mut(&card)) {
            *count = count.saturating_add(1);
        }
    }

    /// How many of `kind` the team is known to have beaten, captives included.
    pub(crate) fn defeated(&self, kind: UnitKind) -> u32 {
        Card::of_unit(kind)
            .and_then(|card| self.0.get(&card))
            .copied()
            .unwrap_or(0)
    }

    /// Each kind the team saw, with the number defeated.
    pub fn iter(&self) -> impl Iterator<Item = (Card, u32)> + '_ {
        self.0.iter().map(|(&card, &defeated)| (card, defeated))
    }
}

impl FromIterator<(Card, u32)> for Encounters {
    fn from_iter<I: IntoIterator<Item = (Card, u32)>>(cards: I) -> Self {
        Self(cards.into_iter().collect(), None)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CreatureFile {
    pub first_seen: u64,
    pub defeated: u32,
}

/// Every creature a campaign's teams have reported.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Files(BTreeMap<Card, CreatureFile>);

impl Files {
    pub(crate) fn report(&mut self, day: u64, encounters: &Encounters) {
        for (card, defeated) in encounters.iter() {
            let file = self.0.entry(card).or_insert(CreatureFile {
                first_seen: day,
                defeated: 0,
            });
            file.defeated = file.defeated.saturating_add(defeated);
        }
    }
}

/// A card as the player may read it. Unearned lines are left out, never counted.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub card: Card,
    /// `None` for weapons and surfaces, which are known from the first day.
    pub file: Option<CreatureFile>,
    pub lines: Vec<Line>,
}

/// The earned cards. `studied` holds the creatures that finished research explains; a
/// study of a creature no team has seen adds no card.
pub(crate) fn entries(
    files: &Files,
    studied: &BTreeSet<Card>,
    researched: impl Fn(Project) -> bool,
) -> Vec<Entry> {
    let earned = |&card: &Card| {
        let file = files.0.get(&card).copied();
        if card.subject() == Subject::Creature && file.is_none() {
            return None;
        }
        let experienced = file.is_some_and(|f| f.defeated >= card.experience());
        let studied = studied.contains(&card);
        let mut lines = card.lines();
        lines.retain(|line| match line.learned {
            Learned::Issued => true,
            Learned::Sight => file.is_some(),
            Learned::Experience => experienced,
            Learned::Study => studied,
            Learned::Finding(project) => researched(project),
            Learned::ExperienceOrStudy => experienced || studied,
        });
        Some(Entry { card, file, lines })
    };
    Card::ALL.iter().filter_map(earned).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalogue::Fact;

    fn files(kind: UnitKind, defeated: u32) -> Files {
        let mut encounters = Encounters::default();
        encounters.defeat(kind); // Not seen yet, so not reported.
        encounters.sight(kind);
        for _ in 0..defeated {
            encounters.defeat(kind);
        }
        let mut files = Files::default();
        files.report(1, &encounters);
        files
    }

    fn lines(kind: UnitKind, defeated: u32, studied: bool) -> Vec<Line> {
        let card = Card::of_unit(kind).unwrap();
        let studied_all = studied;
        let studied = studied.then_some(card).into_iter().collect();
        let entries = entries(&files(kind, defeated), &studied, |_| studied_all);
        entries.into_iter().find(|e| e.card == card).unwrap().lines
    }

    #[test]
    fn only_a_study_reveals_a_research_finding() {
        use crate::battle::HeatOrgan;
        for kind in [
            UnitKind::Stoker(HeatOrgan::Unknown),
            UnitKind::Bulwark,
            UnitKind::Vatborn,
            UnitKind::Silt,
            UnitKind::Window,
            UnitKind::Borer,
            UnitKind::Husk(crate::battle::HuskState::Living),
            UnitKind::Murmuration,
        ] {
            let findings = |lines: &[Line]| {
                let studied = lines
                    .iter()
                    .filter(|l| matches!(l.learned, Learned::Study | Learned::Finding(_)));
                studied.count()
            };
            assert_eq!(findings(&lines(kind, 100, false)), 0);
            assert!(findings(&lines(kind, 0, true)) > 0);
            let all = Card::of_unit(kind).unwrap().lines();
            assert_eq!(lines(kind, EXPERIENCE, true), all);
        }
    }

    #[test]
    fn a_study_explains_the_bulwark_without_waiting_for_defeats() {
        let has = |lines: Vec<Line>| lines.iter().any(|l| l.fact == Fact::FrontPlate);
        assert!(!has(lines(UnitKind::Bulwark, 0, false)));
        assert!(has(lines(UnitKind::Bulwark, 1, false)));
        assert!(has(lines(UnitKind::Bulwark, 0, true)));
    }

    #[test]
    fn studying_an_unseen_creature_adds_no_card() {
        let studied = Card::ALL.iter().copied().collect();
        let known = entries(&Files::default(), &studied, |_| true);
        assert!(known.iter().all(|e| e.card.subject() != Subject::Creature));
    }
}
