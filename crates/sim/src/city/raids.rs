//! Raids on the office in a campaign (ADR 0017): what brings them, the day's warning, who
//! defends, and what the building and its people lose. `battle/raid.rs` is the fight.
use super::*;
use crate::battle::raid::{Custody, Prize};
use crate::office::{Defence, HOUSE_STAFF};
use crate::projects::Project;
use crate::soldiers::SoldierId;
use crate::staff::Employee;
use std::collections::BTreeSet;

/// Nobody comes to the office before this day.
pub const RAID_DAY: u64 = 8;
/// Days from one raid to the next.
pub const RAID_INTERVAL: u64 = 14;
/// Days a captive is held before their friends know where they are.
pub const FOUND_DAYS: u64 = 2;
/// Days off work for a wounded member of staff.
pub const STAFF_RECOVERY_DAYS: u64 = 3;
/// Standing at which a faction sends someone for a copied design.
pub const PAPERS_STANDING: i32 = HOSTILE;

/// What a raid is after.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
    /// A colleague in the cells.
    Captive(CaptiveId),
    /// The Bureau's papers on a design it copied.
    Papers(Project),
}

impl Target {
    pub fn prize(self) -> Prize {
        match self {
            Self::Captive(_) => Prize::Captive,
            Self::Papers(_) => Prize::Papers,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Raiders {
    pub target: Target,
    pub crew: Crew,
    /// Who pays. The letter does not say.
    pub client: FactionId,
    /// The day they come.
    pub arrives: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Raids {
    /// The first day on which anyone may start planning one.
    from: u64,
    pub(super) coming: Option<Raiders>,
    /// Papers that raiders carried off. The Bureau remembers the work, but has nothing left
    /// to trade.
    stolen: BTreeSet<Project>,
    /// Wounded staff, with the day each is back.
    resting: BTreeMap<SoldierId, u64>,
    fallen: Vec<Employee>,
}

impl Default for Raids {
    fn default() -> Self {
        Self {
            from: RAID_DAY,
            coming: None,
            stolen: BTreeSet::new(),
            resting: BTreeMap::new(),
            fallen: Vec::new(),
        }
    }
}

impl Campaign {
    /// Keep the history of a journal from before raids.
    pub fn preserve_raids_from(&mut self, day: u64) {
        self.raids.from = day.max(RAID_DAY);
    }

    /// The raid that the Bureau has been warned about, or that is at the door.
    pub fn raid_expected(&self) -> Option<Raiders> {
        self.raids.coming
    }

    /// Raiders at the door. Nothing else can happen until they are dealt with.
    pub fn raid_today(&self) -> Option<Raiders> {
        self.raids.coming.filter(|r| self.day() >= r.arrives)
    }

    pub fn papers_stolen(&self, project: Project) -> bool {
        self.raids.stolen.contains(&project)
    }

    /// Staff killed in the office.
    pub fn fallen_staff(&self) -> &[Employee] {
        &self.raids.fallen
    }

    /// Days until a wounded member of staff is back at work.
    pub fn staff_rest(&self, id: SoldierId) -> Option<u64> {
        let back = self.raids.resting.get(&id)?;
        Some(back.saturating_sub(self.day())).filter(|&days| days > 0)
    }

    pub(super) fn door_clear(&self) -> Result<(), CityError> {
        match self.raid_today() {
            Some(_) => Err(CityError::RaidersAtDoor),
            None => Ok(()),
        }
    }

    fn still_here(&self, target: Target) -> bool {
        match target {
            Target::Captive(id) => self.captives.iter().any(|c| c.id == id),
            Target::Papers(project) => !self.papers_stolen(project),
        }
    }

    /// The raid that is planned on `day`, for the day after, if one is due by then.
    pub(super) fn raid_planned_for(&self, day: u64) -> Option<Raiders> {
        if self.raids.coming.is_some() || day < self.raids.from {
            return None;
        }
        self.next_raiders(day)
    }

    pub(super) fn plan_raid(&mut self, raid: Raiders) {
        self.raids.coming = Some(raid);
    }

    /// Someone who wants a thing that the Bureau has kept, colleagues first.
    fn next_raiders(&self, day: u64) -> Option<Raiders> {
        let arrives = day.saturating_add(1);
        let held = self
            .captives
            .iter()
            .filter(|c| c.day.saturating_add(FOUND_DAYS) <= day);
        let friends = held.filter_map(|c| {
            Some(Raiders {
                target: Target::Captive(c.id),
                crew: c.crew?,
                client: c.owner?,
                arrives,
            })
        });
        let hired = Project::ALL.into_iter().filter_map(|project| {
            let client = Knowledge::Project(project).owner()?;
            let angry = self.standing(client) <= PAPERS_STANDING;
            if !angry || !self.researched(project) || self.papers_stolen(project) {
                return None;
            }
            // The Bureau is nobody's usual client, so every group is free to take the job.
            let nobody = FactionId(u8::MAX);
            let turn = self.city_seed.wrapping_add(day) << 32;
            Some(Raiders {
                target: Target::Papers(project),
                crew: Crew::hired(client, nobody, day, turn, self.tallymen_backing())?,
                client,
                arrives,
            })
        });
        // A live specimen attracts a recovery crew and two turned observers.
        let specimen = self
            .captives
            .iter()
            .filter(|c| {
                self.signed() && c.kind.is_horror() && c.day.saturating_add(FOUND_DAYS) <= day
            })
            .map(|c| Raiders {
                target: Target::Captive(c.id),
                crew: Crew::QuietHours,
                client: BIOTECH_HOUSE,
                arrives,
            });
        friends.chain(specimen).chain(hired).next()
    }

    pub(super) fn advance_raids(&mut self, events: &mut Vec<CityEvent>) {
        let day = self.day();
        self.raids.resting.retain(|_, back| *back > day);
        match self.raids.coming {
            Some(raid) if !self.still_here(raid.target) => {
                self.raids.coming = None;
                events.push(CityEvent::RaidCalledOff);
            }
            Some(raid) if day >= raid.arrives => {
                self.raids.from = day.saturating_add(RAID_INTERVAL);
                events.push(CityEvent::RaidersArrived(raid.target));
            }
            // A friend told us of this one yesterday.
            Some(raid) => events.push(CityEvent::RaidWarning(raid.target)),
            None => {
                if let Some(raid) = self.raid_planned_for(day) {
                    self.plan_raid(raid);
                    events.push(CityEvent::RaidWarning(raid.target));
                }
            }
        }
    }

    /// The campaign snapshot reconstructed at launch and on journal replay.
    pub(super) fn house_rules(&self) -> u16 {
        if !self.signed() {
            return 0;
        }
        let mut flags = self.charter.posts | ((self.charter.patients.len() as u16) << 8);
        if let Some(Raiders {
            target: Target::Captive(id),
            ..
        }) = self.raid_today()
            && self
                .captives
                .iter()
                .any(|c| c.id == id && c.kind.is_horror())
        {
            flags |= crate::battle::charter::SPECIMEN;
        }
        flags
    }
    pub(super) fn raid_case(&self) -> Option<Incident> {
        self.raid_today()?;
        Some(Incident {
            early_ward: None,
            third_shift: None,
            two_taps: None,
            graft: None,
            contact: None,
            task: Task::Combat,
            team: None,
            location: Location::OFFICE,
            stance: Stance::Requested,
            days_left: 1,
        })
    }

    /// The office as the raiders find it.
    pub(super) fn defence(&self, raid: Raiders) -> Defence {
        let open = |room| self.headquarters.status(room, self.day()) == RoomStatus::Open;
        let mut staff = [None; HOUSE_STAFF];
        let present = self.staff().iter().filter(|e| self.at_work(e.id));
        for (place, employee) in staff.iter_mut().zip(present) {
            *place = Some(*employee);
        }
        Defence {
            prize: raid.target.prize(),
            rooms: Room::ALL.map(open),
            staff,
        }
    }

    pub(super) fn raid_issue(&self, raid: Raiders) -> Issue {
        Issue {
            employer: raid.client,
            grade: Grade::on(self.day()),
            gifts: self.gifts_to(raid.client),
        }
    }

    /// Let the raiders have what they came for, without a fight.
    pub fn stand_aside(&mut self) -> Result<Vec<CityEvent>, CityError> {
        if self.ending().is_some() {
            return Err(CityError::NoUse);
        }
        if self.mission.is_some() {
            return Err(CityError::MissionUnderway);
        }
        let raid = self.raid_today().ok_or(CityError::NoIncident)?;
        let mut events = Vec::new();
        self.hand_over(raid, true, &mut events);
        Ok(events)
    }

    fn hand_over(&mut self, raid: Raiders, taken: bool, events: &mut Vec<CityEvent>) {
        self.raids.coming = None;
        if taken {
            match raid.target {
                Target::Captive(id) => {
                    self.captives.retain(|c| c.id != id);
                    self.questions.release(id);
                }
                Target::Papers(project) => {
                    self.raids.stolen.insert(project);
                }
            }
        }
        events.push(CityEvent::RaidOver {
            target: raid.target,
            taken,
        });
    }

    /// What the building and its people are left with.
    pub(super) fn settle_raid(
        &mut self,
        defence: Defence,
        report: &MissionReport,
        events: &mut Vec<CityEvent>,
    ) {
        let Some(raid) = self.raids.coming else {
            return;
        };
        let lost = report.outcome != Some(crate::battle::Outcome::SquadWon);
        let after = report.raid.clone().unwrap_or_default();
        self.hand_over(raid, lost || after.custody == Some(Custody::Lost), events);
        for (place, employee) in (0..).zip(defence.staff).filter_map(|(i, e)| Some((i, e?))) {
            if after.dead.contains(&place) {
                self.dismiss(employee.id);
                self.raids.fallen.push(employee);
                events.push(CityEvent::StaffKilled(employee.id));
            } else if after.hurt.contains(&place) {
                let back = self.day().saturating_add(1 + STAFF_RECOVERY_DAYS);
                self.raids.resting.insert(employee.id, back);
                events.push(CityEvent::StaffWounded(employee.id));
            }
        }
        // The deployment snapshot is essential. The defenders may also be wounded now.
        for (place, id) in (HOUSE_STAFF..).zip(std::mem::take(&mut self.charter.patients)) {
            if after.dead.contains(&place) {
                self.roster.lost_in_ward(id);
                events.push(CityEvent::StaffKilled(id));
            } else if after.hurt.contains(&place)
                && let Some(m) = self.roster.member_mut(id)
            {
                m.ready_day = m.ready_day.saturating_add(STAFF_RECOVERY_DAYS);
                events.push(CityEvent::StaffWounded(id));
            }
        }
        for (room, open) in Room::ALL.into_iter().zip(defence.rooms) {
            if open && after.wrecked.contains(&room) {
                self.headquarters.wreck(room);
                events.push(CityEvent::RoomWrecked(room));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::battle::{Command, Side};
    use crate::enemy_ai::plan_turn;
    use crate::replay::{Command as Order, apply};

    /// Whatever a group does on an ordinary patrol, here it came for something.
    #[test]
    fn every_group_goes_for_what_it_came_for() {
        for crew in Crew::ALL {
            let (mut c, _) = Campaign::prototype();
            c.raids.coming = Some(Raiders {
                target: Target::Papers(Project::PlatePattern),
                crew,
                client: crate::sites::CAISSON,
                arrives: c.day(),
            });
            let plan = c.launch(Location::OFFICE.building().district()).unwrap();
            let mut state = c.start_operation(plan);
            let mut taken = false;
            for _ in 0..400 {
                let b = state.battle().unwrap();
                assert_eq!(b.crew(), Some(crew));
                taken |= matches!(b.raid().unwrap().custody(), Custody::Taken { .. });
                if taken || b.outcome().is_some() {
                    break;
                }
                let orders = match b.active().and_then(|id| b.unit(id)) {
                    Some(u) if u.side() == Side::Enemy => plan_turn(state.grid(), b),
                    _ => vec![Command::EndTurn],
                };
                for order in orders {
                    apply(&mut state, &Order::Battle(order)).unwrap();
                }
            }
            assert!(taken, "{crew:?} never reached the papers");
        }
    }
}
