//! Pair histories follow service numbers. Only earned flags travel to the field.
use super::*;
use std::collections::BTreeMap;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct History(BTreeMap<(SoldierId, SoldierId), [u8; 5]>);

fn pair(a: SoldierId, b: SoldierId) -> (SoldierId, SoldierId) {
    (a.min(b), a.max(b))
}

// Upper triangle of a six-seat deployment, in increasing order of the larger seat.
pub(crate) fn index(a: UnitId, b: UnitId) -> Option<usize> {
    let i = usize::from(a.min(b).0);
    let j = usize::from(a.max(b).0);
    (i > 0 && i < j && j <= FIELD_SIZE).then(|| (j - 1) * (j - 2) / 2 + i - 1)
}

impl Roster {
    pub fn joint_progress(&self, a: SoldierId, b: SoldierId, k: Knack) -> u8 {
        let Some(i) = Knack::PAIRS.iter().position(|&p| p == k) else {
            return 0;
        };
        let n = self.partners.0.get(&pair(a, b)).map_or(0, |row| row[i]);
        if k == Knack::IOweYou {
            n.count_ones() as u8
        } else {
            n
        }
    }
    /// For I Owe You, the agent who still needs to help and the original rescuer.
    pub fn owed_rescue(&self, a: SoldierId, b: SoldierId) -> Option<(SoldierId, SoldierId)> {
        let (low, high) = pair(a, b);
        let i = Knack::PAIRS.iter().position(|&k| k == Knack::IOweYou)?;
        match self.partners.0.get(&(low, high))?[i] {
            1 => Some((high, low)),
            2 => Some((low, high)),
            _ => None,
        }
    }

    pub(super) fn file_pairs(&mut self, returns: &[Service]) {
        for (i, a) in returns.iter().enumerate() {
            let (Some(first), Some(left)) = (a.after, a.joint) else {
                continue;
            };
            for (j, b) in returns.iter().enumerate().skip(i + 1) {
                let (Some(second), Some(right)) = (b.after, b.joint) else {
                    continue;
                };
                let key = pair(first.id, second.id);
                let counts = self.partners.0.entry(key).or_default();
                for (n, k) in Knack::PAIRS.into_iter().enumerate() {
                    let (x, y) = (left[j][n], right[i][n]);
                    if k == Knack::IOweYou {
                        let (low, high) = if first.id < second.id { (x, y) } else { (y, x) };
                        counts[n] |= u8::from(low > 0) | (u8::from(high > 0) << 1);
                    } else {
                        counts[n] = counts[n].saturating_add(x.max(y)).min(k.threshold());
                    }
                }
            }
        }
    }
}

impl Lineup {
    pub fn pairs(self) -> [u8; 15] {
        self.pairs
    }
    pub fn with_pairs(mut self, flags: [u8; 15]) -> Option<Self> {
        let count = self.members().count();
        let used = count * (count.saturating_sub(1)) / 2;
        if !self.tracks_talents()
            || flags
                .iter()
                .enumerate()
                .any(|(i, &bits)| bits != 0 && (i >= used || bits >= 32))
        {
            return None;
        }
        self.pairs = flags;
        Some(self)
    }
    pub fn partners(self, a: UnitId, b: UnitId, k: Knack) -> bool {
        let Some(pos) = index(a, b) else { return false };
        Knack::PAIRS
            .iter()
            .position(|&p| p == k)
            .is_some_and(|n| self.pairs[pos] & (1 << n) != 0)
    }
    pub(super) fn with_history(mut self, r: &Roster) -> Self {
        for (a, first) in self.seats() {
            for (b, second) in self.seats().filter(|(b, _)| *b > a) {
                if let Some(pos) = index(a, b) {
                    for (n, k) in Knack::PAIRS.into_iter().enumerate() {
                        if r.joint_progress(first.id, second.id, k) == k.threshold() {
                            self.pairs[pos] |= 1 << n;
                        }
                    }
                }
            }
        }
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn joint_credit_follows_service_ids_and_requires_two_returnees() {
        let mut roster = Roster::default();
        let (a, b, c) = (SoldierId(1), SoldierId(2), SoldierId(3));
        let mut first = Service::returned(Soldier::green(1), 0, false);
        let mut other = Service::returned(Soldier::green(2), 0, false);
        let mut joint = [[0; 5]; FIELD_SIZE];
        joint[1] = [2, 1, 1, 1, 1];
        first.joint = Some(joint);
        roster.file_pairs(&[first, other]);
        assert_eq!(roster.joint_progress(a, b, Knack::OldRoutine), 0);
        other.joint = Some([[0; 5]; FIELD_SIZE]);
        for _ in 0..5 {
            roster.file_pairs(&[first, other]);
        }
        assert_eq!(roster.joint_progress(a, b, Knack::IOweYou), 1);
        assert_eq!(roster.owed_rescue(b, a), Some((b, a)));
        assert_eq!(roster.owed_rescue(a, b), Some((b, a)));
        joint[0] = [0, 0, 1, 0, 0];
        other.joint = Some(joint);
        roster.file_pairs(&[first, other]);
        assert_eq!(roster.owed_rescue(a, b), None);
        let team = roster.selected(1, &[b, c, a]).unwrap();
        for k in Knack::PAIRS {
            assert!(team.partners(UnitId(3), UnitId(1), k));
            assert!(!team.partners(UnitId(2), UnitId(1), k));
        }
        assert!(team.pre_talents().is_none());
        assert!(team.with_pairs([1; 15]).is_none());
        assert!(team.with_pairs([32; 15]).is_none());
        assert!(team.members().all(|s| s.knacks.earned() == 0));
    }
}
