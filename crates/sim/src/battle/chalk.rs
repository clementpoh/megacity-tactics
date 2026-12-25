//! Skyward's warding chalk (ADR 0058). No horror walks over a marked doorway while the mark
//! lasts, and each mark makes the district a little worse. It holds back nothing else:
//! people, shots, gas and whoever is thrown go through as usual.
use super::*;
use std::collections::BTreeMap;

pub const CHALK_AP: u16 = 1;
/// Ends of rounds that a mark lasts for, as with steam.
pub const CHALK_ROUNDS: u8 = 2;
/// What each mark adds to the spread in its district.
pub const CHALK_SPREAD: u8 = 1;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Chalk {
    marks: BTreeMap<GridPos, u8>,
    /// Marks made in this mission, faded or not.
    used: u8,
}

impl Chalk {
    /// The end of a round.
    pub(super) fn fade(&mut self) {
        self.marks.retain(|_, rounds| {
            *rounds = rounds.saturating_sub(1);
            *rounds > 0
        });
    }
}

impl Battle {
    /// Marked doorways, with the rounds each has left.
    pub fn chalked(&self) -> impl Iterator<Item = (GridPos, u8)> + '_ {
        self.chalk.marks.iter().map(|(&at, &rounds)| (at, rounds))
    }

    pub fn chalk_used(&self) -> u8 {
        self.chalk.used
    }

    /// Whether a mark on `at` keeps `unit` from walking there.
    pub fn bars(&self, unit: &Unit, at: GridPos) -> bool {
        unit.kind.is_horror() && self.chalk.marks.contains_key(&at)
    }

    /// Mark the doorway the agent stands in, or one beside them.
    pub(super) fn mark_doorway(
        &mut self,
        grid: &TileGrid,
        e: &mut ActionEffects,
        id: UnitId,
        at: GridPos,
    ) -> Result<(), BattleError> {
        let item = Belt::WardingChalk;
        let (unit, left) = self.belt_actor(id, item, CHALK_AP)?;
        let from = unit.pos;
        if !grid.in_bounds(at) {
            return Err(BattleError::OffMap);
        }
        if at != from && !in_melee_reach(grid, from, at) {
            return Err(BattleError::NotAdjacent);
        }
        if !grid.is_doorway(at) {
            return Err(BattleError::NotTargetable);
        }
        if self.chalk.marks.get(&at) == Some(&CHALK_ROUNDS) {
            return Err(BattleError::Unavailable);
        }
        self.use_up(id, item, left);
        face_target(&mut self.units, id, from, at);
        self.chalk.marks.insert(at, CHALK_ROUNDS);
        self.chalk.used = self.chalk.used.saturating_add(1);
        e.events.push(Event::Chalked { unit: id, at });
        Ok(())
    }

    pub(super) fn encode_chalk(&self, h: &mut crate::replay::Fnv1a) {
        if self.chalk.used == 0 {
            return;
        }
        h.write_u64(0x0043_4841_4C4B);
        h.write_u64(self.chalk.used.into());
        h.write_u64(self.chalk.marks.len() as u64);
        for (at, rounds) in &self.chalk.marks {
            for v in [at.x, at.y, at.z.into(), (*rounds).into()] {
                h.write_u64(v.into());
            }
        }
    }
}
