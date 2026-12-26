//! Turn order by initiative with a delay turn (ADR 0003, design doc "Tactical layer").
//!
//! A round is a queue of units. Each unit acts once, highest initiative first. Ties
//! break by unit id, so the order is the same on every run. A unit may delay: it
//! moves to the end of the queue and acts later in the same round. A unit can delay
//! only once per round, which stops two units from swapping forever.

use std::collections::BTreeSet;

/// Identifies one unit in a battle. Ordered, so ties in initiative have a fixed winner.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct UnitId(pub u16);

/// One unit's place in the round: its initiative, and whether it has delayed already.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Entry {
    pub unit: UnitId,
    pub initiative: u8,
}

/// The queue of units still to act this round.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Round {
    /// Units still to act, next first.
    queue: Vec<Entry>,
    /// Units that have already delayed this round. A delayed unit cannot delay again.
    delayed: BTreeSet<UnitId>,
}

/// Why a delay was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DelayError {
    /// The unit is not waiting to act this round (it has acted, or is not in the round).
    NotWaiting,
    /// The unit already delayed this round.
    AlreadyDelayed,
    /// The unit is the only one left, so there is nobody to act before it.
    NothingToWaitFor,
}

impl Round {
    /// Build a round from the units taking part. Sorted: highest initiative first, then
    /// lowest unit id. Duplicate unit ids keep their first entry.
    pub fn new(entries: impl IntoIterator<Item = Entry>) -> Self {
        let mut seen = BTreeSet::new();
        let mut queue: Vec<Entry> = entries
            .into_iter()
            .filter(|e| seen.insert(e.unit))
            .collect();
        queue.sort_by(|a, b| b.initiative.cmp(&a.initiative).then(a.unit.cmp(&b.unit)));
        Self {
            queue,
            delayed: BTreeSet::new(),
        }
    }

    /// The unit that acts next, if any unit is left.
    pub fn next_actor(&self) -> Option<UnitId> {
        self.queue.first().map(|e| e.unit)
    }

    /// The units still to act, in order.
    pub fn waiting(&self) -> impl Iterator<Item = UnitId> + '_ {
        self.queue.iter().map(|e| e.unit)
    }

    pub(crate) fn encode(&self, h: &mut crate::replay::Fnv1a, legacy: bool) {
        h.write_u64(self.queue.len() as u64);
        for id in self.waiting() {
            h.write_u64(u64::from(id.0));
        }
        if !legacy && !self.delayed.is_empty() {
            h.write_u64(0x44454c4159);
            h.write_u64(self.delayed.len() as u64);
            for id in &self.delayed {
                h.write_u64(u64::from(id.0));
            }
        }
    }

    pub(crate) fn has_delayed(&self, unit: UnitId) -> bool {
        self.delayed.contains(&unit)
    }

    /// Exchange places without granting the current actor a second turn start.
    pub(crate) fn exchange(&mut self, unit: UnitId, partner: UnitId) -> Result<(), DelayError> {
        if self.next_actor() != Some(unit) || self.has_delayed(unit) || self.has_delayed(partner) {
            return Err(DelayError::NotWaiting);
        }
        let i = self
            .queue
            .iter()
            .position(|e| e.unit == partner && partner != unit)
            .ok_or(DelayError::NotWaiting)?;
        self.queue.swap(0, i);
        self.delayed.insert(unit);
        Ok(())
    }

    /// The current actor finishes its turn and leaves the queue. Returns the unit, or
    /// `None` if the round is over.
    pub fn finish_turn(&mut self) -> Option<UnitId> {
        if self.queue.is_empty() {
            return None;
        }
        Some(self.queue.remove(0).unit)
    }

    /// Only the unit whose turn it is may delay, and only once per round.
    fn check_delay(&self, unit: UnitId) -> Result<(), DelayError> {
        if self.delayed.contains(&unit) {
            return Err(DelayError::AlreadyDelayed);
        }
        if self.next_actor() != Some(unit) {
            return Err(DelayError::NotWaiting);
        }
        Ok(())
    }

    /// Move `unit` to the end of the queue. Only the unit whose turn it is may delay, and
    /// only once per round, and only when another unit is still to act after it.
    pub fn delay(&mut self, unit: UnitId) -> Result<(), DelayError> {
        self.check_delay(unit)?;
        if self.queue.len() < 2 {
            return Err(DelayError::NothingToWaitFor);
        }
        let entry = self.queue.remove(0);
        self.queue.push(entry);
        self.delayed.insert(unit);
        Ok(())
    }

    /// `delay`, but `unit` acts straight after `after`, who must still be waiting.
    pub fn delay_after(&mut self, unit: UnitId, after: UnitId) -> Result<(), DelayError> {
        self.check_delay(unit)?;
        let place = self
            .queue
            .iter()
            .position(|e| e.unit == after && after != unit)
            .ok_or(DelayError::NothingToWaitFor)?;
        let entry = self.queue.remove(0);
        self.queue.insert(place, entry);
        self.delayed.insert(unit);
        Ok(())
    }

    /// Whether any unit is still to act.
    pub fn is_over(&self) -> bool {
        self.queue.is_empty()
    }

    /// Take a unit out of the round (it was killed) without changing anyone else's
    /// place. Rebuilding the queue would re-sort it by initiative and undo any delays
    /// already made this round.
    pub fn remove(&mut self, unit: UnitId) {
        self.queue.retain(|e| e.unit != unit);
        self.delayed.remove(&unit);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn e(unit: u16, initiative: u8) -> Entry {
        Entry {
            unit: UnitId(unit),
            initiative,
        }
    }

    fn order(round: &Round) -> Vec<u16> {
        round.waiting().map(|u| u.0).collect()
    }

    #[test]
    fn acts_highest_initiative_first() {
        let round = Round::new([e(1, 5), e(2, 9), e(3, 7)]);
        assert_eq!(order(&round), vec![2, 3, 1]);
    }

    #[test]
    fn ties_break_by_unit_id() {
        let round = Round::new([e(7, 5), e(2, 5), e(4, 5)]);
        assert_eq!(order(&round), vec![2, 4, 7]);
    }

    #[test]
    fn duplicate_units_keep_one_entry() {
        let round = Round::new([e(1, 5), e(1, 9)]);
        assert_eq!(order(&round), vec![1]);
    }

    #[test]
    fn finish_turn_moves_to_the_next_unit_and_ends_the_round() {
        let mut round = Round::new([e(1, 5), e(2, 9)]);
        assert_eq!(round.finish_turn(), Some(UnitId(2)));
        assert_eq!(round.finish_turn(), Some(UnitId(1)));
        assert!(round.is_over());
        assert_eq!(round.finish_turn(), None);
    }

    #[test]
    fn delay_moves_the_actor_to_the_end_of_the_round() {
        let mut round = Round::new([e(1, 9), e(2, 7), e(3, 5)]);
        round.delay(UnitId(1)).unwrap();
        assert_eq!(order(&round), vec![2, 3, 1]);
    }

    #[test]
    fn a_unit_can_rejoin_straight_after_someone_still_waiting() {
        let start = Round::new([e(1, 9), e(2, 7), e(3, 5), e(4, 3)]);
        for (after, expected) in [(2, [2, 1, 3, 4]), (3, [2, 3, 1, 4]), (4, [2, 3, 4, 1])] {
            let mut round = start.clone();
            round.delay_after(UnitId(1), UnitId(after)).unwrap();
            assert_eq!(order(&round), expected);
            assert_eq!(
                round.delay_after(UnitId(1), UnitId(2)),
                Err(DelayError::AlreadyDelayed)
            );
        }
        let mut round = start;
        for after in [1, 9] {
            let refused = round.delay_after(UnitId(1), UnitId(after));
            assert_eq!(refused, Err(DelayError::NothingToWaitFor));
        }
        let refused = round.delay_after(UnitId(2), UnitId(3));
        assert_eq!(refused, Err(DelayError::NotWaiting));
    }

    #[test]
    fn a_delayed_unit_acts_after_everyone_else_still_waiting() {
        let mut round = Round::new([e(1, 9), e(2, 7), e(3, 5)]);
        round.delay(UnitId(1)).unwrap();
        assert_eq!(round.finish_turn(), Some(UnitId(2)));
        assert_eq!(round.finish_turn(), Some(UnitId(3)));
        assert_eq!(round.finish_turn(), Some(UnitId(1)));
    }

    #[test]
    fn one_unit_delaying_does_not_stop_another_from_delaying() {
        let mut round = Round::new([e(1, 9), e(2, 7), e(3, 5)]);
        round.delay(UnitId(1)).unwrap(); // queue: 2, 3, 1
        assert_eq!(round.delay(UnitId(2)), Ok(())); // queue: 3, 1, 2
        assert_eq!(order(&round), vec![3, 1, 2]);
    }

    #[test]
    fn delaying_twice_is_refused_even_when_it_is_your_turn_again() {
        let mut round = Round::new([e(1, 9), e(2, 7)]);
        round.delay(UnitId(1)).unwrap(); // queue: 2, 1
        round.delay(UnitId(2)).unwrap(); // queue: 1, 2
        assert_eq!(round.delay(UnitId(1)), Err(DelayError::AlreadyDelayed));
    }

    #[test]
    fn only_the_unit_whose_turn_it_is_can_delay() {
        let mut round = Round::new([e(1, 9), e(2, 7)]);
        assert_eq!(round.delay(UnitId(2)), Err(DelayError::NotWaiting));
    }

    #[test]
    fn the_last_unit_cannot_delay() {
        let mut round = Round::new([e(1, 9)]);
        assert_eq!(round.delay(UnitId(1)), Err(DelayError::NothingToWaitFor));
    }

    #[test]
    fn removing_a_unit_keeps_everyone_elses_place_in_the_queue() {
        let mut round = Round::new([e(1, 9), e(2, 7), e(3, 5), e(4, 1)]);
        round.delay(UnitId(1)).unwrap(); // queue: 2, 3, 4, 1
        round.remove(UnitId(3));
        assert_eq!(order(&round), vec![2, 4, 1]);
    }

    #[test]
    fn an_acted_unit_cannot_delay() {
        let mut round = Round::new([e(1, 9), e(2, 7)]);
        round.finish_turn();
        assert_eq!(round.delay(UnitId(1)), Err(DelayError::NotWaiting));
    }
}

#[cfg(test)]
mod encoding_tests {
    use super::*;
    #[test]
    fn delay_history_matters_even_when_the_queue_order_is_unchanged() {
        let mut round = Round::new([
            Entry {
                unit: UnitId(1),
                initiative: 9,
            },
            Entry {
                unit: UnitId(2),
                initiative: 5,
            },
        ]);
        let original = round.clone();
        round.delay(UnitId(1)).unwrap();
        round.delay(UnitId(2)).unwrap();
        assert!(round.waiting().eq(original.waiting()));
        assert_ne!(round.delayed, original.delayed);
        let encode = |r: &Round| {
            let mut h = crate::replay::Fnv1a::new();
            r.encode(&mut h, false);
            h.finish()
        };
        assert_ne!(encode(&round), encode(&original));
    }
}
