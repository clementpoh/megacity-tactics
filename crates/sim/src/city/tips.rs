//! Tip-offs (ADR 0057, `docs/design/alliances.md`): now and then a friend says where tomorrow's
//! new case will be, or that raiders are coming two days from now.
use super::*;
use crate::factions::TEAMS;

/// Days from one tip-off to the earliest next one.
pub const TIP_DAYS: u64 = 7;
/// Once a week has gone by, a friend has a case to tell of on one day in this many. A raid
/// is always worth telling.
const TIP_ODDS: u64 = 3;

/// What a friend lets slip.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tip {
    /// Tomorrow's new case.
    Case { district: DistrictId, task: Task },
    /// Raiders will be at the office the day after tomorrow.
    Raid(Target),
}

/// A case that somebody has been told of. It opens tomorrow.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Promised {
    district: DistrictId,
    location: Location,
    task: Task,
    roll: u64,
    count: u64,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Tips {
    /// The first day on which anyone may send one.
    from: u64,
    promised: Option<Promised>,
}

impl Campaign {
    /// Keep the history of a journal from before tip-offs.
    pub fn preserve_tips_from(&mut self, day: u64) {
        self.tips.from = day;
    }

    /// The friend who thinks best of the Bureau, apart from `not`.
    fn best_friend(&self, not: Option<FactionId>) -> Option<FactionId> {
        TEAMS
            .into_iter()
            .filter(|&f| Some(f) != not && self.is_friend(f))
            .max_by_key(|&f| (self.standing(f), std::cmp::Reverse(f)))
    }

    pub(super) fn advance_tips(&mut self, events: &mut Vec<CityEvent>) {
        if self.day() < self.tips.from || self.best_friend(None).is_none() {
            return;
        }
        if let Some((from, tip)) = self.hear_of_raid().or_else(|| self.hear_of_case()) {
            self.tips.from = self.day().saturating_add(TIP_DAYS);
            events.push(CityEvent::TipOff { from, tip });
        }
    }

    /// The raid that everyone else would learn of tomorrow. Whoever pays for it keeps quiet.
    fn hear_of_raid(&mut self) -> Option<(FactionId, Tip)> {
        let raid = self.raid_planned_for(self.day().saturating_add(1))?;
        let from = self.best_friend(Some(raid.client))?;
        self.plan_raid(raid);
        Some((from, Tip::Raid(raid.target)))
    }

    /// Settle now what opens tomorrow, so that the tip-off comes true whatever the Bureau does
    /// today. Whoever owns the place tells, if they are a friend.
    fn hear_of_case(&mut self) -> Option<(FactionId, Tip)> {
        let turn = self.city_seed.wrapping_add(self.day());
        let turn = turn.wrapping_mul(0x9e37_79b9_7f4a_7c15) >> 32;
        if !turn.is_multiple_of(TIP_ODDS) {
            return None;
        }
        let free = self.free_districts();
        let count = u64::try_from(free.len()).ok()?;
        let roll = self.rng.next_u64();
        let index = usize::try_from(roll.checked_rem(count)?).ok()?;
        let district = *free.get(index)?;
        let location = Location::choose(district, roll >> 4)?;
        let task = self.ordinary_roll(district, location, roll, count)?.task;
        let owner = location.building().owner(self.district(district)?.owner);
        let from = Some(owner).filter(|&f| self.is_friend(f));
        let from = from.or_else(|| self.best_friend(None))?;
        self.tips.promised = Some(Promised {
            district,
            location,
            task,
            roll,
            count,
        });
        Some((from, Tip::Case { district, task }))
    }

    /// Open the case that a friend told of, unless its ward has closed or filled up since.
    pub(super) fn open_promised(&mut self, free: &[DistrictId]) -> Option<(DistrictId, Incident)> {
        let told = self.tips.promised.take()?;
        let case = self.ordinary_roll(told.district, told.location, told.roll, told.count)?;
        // The ward may have grown worse overnight, but the case is the one we heard of.
        let case = Incident {
            task: told.task,
            contact: self.matching_contact(told.task, told.location),
            ..case
        };
        free.contains(&told.district)
            .then_some((told.district, case))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::battle::UnitKind;
    use crate::headquarters::Room;
    use crate::sites::{CAISSON, PAX, RESERVE};

    fn befriended(seed: u64, friends: &[(FactionId, i32)]) -> Campaign {
        let (mut c, _) = Campaign::new(prototype_districts(), seed);
        // Creatures out of the Orchard are cases of their own.
        c.preserve_escape_from(10_000);
        c.preserve_breach_from(10_000);
        for &(faction, standing) in friends {
            c.add_standing(faction, standing);
        }
        c
    }

    fn tips(events: &[CityEvent]) -> Vec<(FactionId, Tip)> {
        let tip = |e: &CityEvent| match *e {
            CityEvent::TipOff { from, tip } => Some((from, tip)),
            _ => None,
        };
        events.iter().filter_map(tip).collect()
    }

    /// Lock up somebody whom `client` wants back, caught long enough ago to be found
    /// `days` from now.
    fn lock_up(c: &mut Campaign, client: FactionId, days: u64) {
        let id = CaptiveId(c.next_captive);
        c.next_captive += 1;
        c.captives.push(Held {
            id,
            kind: UnitKind::Standard,
            large: false,
            owner: Some(client),
            crew: Some(crate::crews::Crew::Tallymen),
            host: CAISSON,
            district: DistrictId(0),
            sample: false,
            talked: false,
            day: (c.day() + days) - FOUND_DAYS,
        });
    }

    #[test]
    fn a_friend_tells_of_tomorrows_case_at_most_once_a_week() {
        let mut told = 0;
        for seed in 0..12 {
            let mut c = befriended(seed, &[(RESERVE, 20)]);
            let mut last = None;
            let mut promised = None;
            for _ in 0..40 {
                let events = c.wait().unwrap();
                if let Some((district, task)) = promised.take() {
                    let opened = events.iter().find_map(|e| match e {
                        CityEvent::IncidentOpened { district, .. } => Some(*district),
                        _ => None,
                    });
                    assert_eq!(opened, Some(district), "the tip-off comes true");
                    assert_eq!(c.incident(district).unwrap().task, task);
                }
                let news = tips(&events);
                assert!(news.len() <= 1);
                if let [(from, tip)] = news[..] {
                    assert!(c.is_friend(from));
                    if let Some(day) = last.replace(c.day()) {
                        assert!(c.day() >= day + TIP_DAYS);
                    }
                    let Tip::Case { district, task } = tip else {
                        panic!("nobody is locked up")
                    };
                    assert!(c.incident(district).is_none(), "nothing is open there yet");
                    promised = Some((district, task));
                    told += 1;
                }
                // Friends who are ignored cool off, which isn't what this is about.
                c.add_standing(RESERVE, 20);
            }
        }
        assert!(told >= 36, "about one in ten days: {told} in 480 days");
    }

    #[test]
    fn nobody_sends_a_tip_off_without_a_friend_or_in_an_old_campaign() {
        for seed in 0..12 {
            let mut strangers = befriended(seed, &[(RESERVE, FRIENDLY - 1)]);
            let mut old = befriended(seed, &[(RESERVE, 20)]);
            old.preserve_tips_from(10_000);
            let rolls = strangers.rng.clone();
            for c in [&mut strangers, &mut old] {
                let mut events = Vec::new();
                for _ in 0..30 {
                    c.advance_tips(&mut events);
                }
                assert_eq!(tips(&events), []);
                assert_eq!(c.rng, rolls, "the campaign's dice are left alone");
            }
        }
    }

    #[test]
    fn a_friend_warns_of_a_raid_a_day_before_the_porter_does() {
        let mut c = befriended(3, &[(RESERVE, FRIENDLY)]);
        c.funding = 1_000;
        for room in [Room::Quarters, Room::Laboratory, Room::Containment] {
            c.restore(room).unwrap();
            while c.headquarters().project().is_some() {
                c.wait().unwrap();
            }
        }
        while c.day() < RAID_DAY {
            c.wait().unwrap();
        }
        c.add_standing(RESERVE, 40);
        c.tips = Tips::default();
        lock_up(&mut c, PAX, 1);
        let target = Target::Captive(c.captives[0].id);
        let mut quiet = c.clone();
        quiet.preserve_tips_from(10_000);

        let mut events = Vec::new();
        c.advance_tips(&mut events);
        assert_eq!(tips(&events), [(RESERVE, Tip::Raid(target))]);
        assert_eq!(c.raid_expected().unwrap().arrives, c.day() + 2);
        assert_eq!(c.raid_today(), None);

        for city in [&mut c, &mut quiet] {
            let eve = city.wait().unwrap();
            assert!(eve.contains(&CityEvent::RaidWarning(target)));
        }
        assert_eq!(
            c.raid_expected(),
            quiet.raid_expected(),
            "a tip-off changes nothing about the raid"
        );
        for city in [&mut c, &mut quiet] {
            let dawn = city.wait().unwrap();
            assert!(dawn.contains(&CityEvent::RaidersArrived(target)));
        }
    }

    #[test]
    fn whoever_pays_the_raiders_says_nothing_about_them() {
        let mut c = befriended(3, &[(PAX, 20)]);
        while c.day() < RAID_DAY {
            c.wait().unwrap();
        }
        c.tips = Tips::default();
        lock_up(&mut c, PAX, 1);
        assert_eq!(c.hear_of_raid(), None);
        assert_eq!(c.raid_expected(), None);
        c.add_standing(RESERVE, 40);
        assert_eq!(c.hear_of_raid().map(|(from, _)| from), Some(RESERVE));
    }

    #[test]
    fn a_ward_that_closes_overnight_breaks_the_promise_quietly() {
        let mut c = befriended(1, &[(RESERVE, 20)]);
        let district = loop {
            let events = c.wait().unwrap();
            c.add_standing(RESERVE, 20);
            if let [(_, Tip::Case { district, .. })] = tips(&events)[..] {
                break district;
            }
        };
        c.closed.insert(district, 3);
        c.wait().unwrap();
        assert!(c.incident(district).is_none());
        assert_eq!(c.tips.promised, None, "it doesn't turn up later");
    }
}
