//! What a captive gives away while it is alive (ADR 0027, "What a captive is worth").
//! A person makes a statement against whoever hired them. A creature is watched in the
//! laboratory, as a second stage of its study.
use super::*;
use crate::battle::UnitKind;
use crate::civilians::{Civilian, Nature};
use crate::factions::Cooperation;
use crate::sites::SENATE;
use std::collections::BTreeSet;

pub const QUESTION_DAYS: u64 = 1;
/// Standing with the owner for handing back someone who has already talked.
pub const TALKED_RETURN_STANDING: i32 = 2;
/// Standing with whoever is shown a statement about what was done to them.
pub const SHARED_STANDING: i32 = 4;
/// Standing with the accused once somebody else has seen it.
pub const ACCUSED_STANDING: i32 = -5;
/// Standing with the accused when they had to buy it back.
pub const SILENCE_STANDING: i32 = -2;

/// The second finding of a creature's study, which a body cannot give.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum LiveFinding {
    /// How many Windows are at each open case.
    Window,
    /// How many Silt are in the water at each open case.
    Silt,
    /// Its heat follows the city's power draw: a clue to the tap.
    Stoker,
    /// Who made it: a statement against House Amarant.
    Vatborn,
}

impl LiveFinding {
    pub const ALL: [Self; 4] = [Self::Window, Self::Silt, Self::Stoker, Self::Vatborn];

    /// The Bulwark has none yet: only one ever appears in a campaign, so there would be
    /// nothing to use it on.
    pub fn of(kind: UnitKind) -> Option<Self> {
        match kind {
            UnitKind::Window => Some(Self::Window),
            UnitKind::Silt => Some(Self::Silt),
            UnitKind::Stoker(_) => Some(Self::Stoker),
            UnitKind::Vatborn => Some(Self::Vatborn),
            UnitKind::Standard
            | UnitKind::Bulwark
            | UnitKind::Borer
            | UnitKind::Husk(_)
            | UnitKind::Murmuration => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct StatementId(pub u32);

/// How the Bureau came by a statement.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    Captive,
    /// Papers taken from the accused's own building (ADR 0056).
    Papers,
}

/// Proof of what a faction did, to share, to sell back or to hold.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Statement {
    pub id: StatementId,
    pub source: Source,
    /// Whether it proves that the accused grows horrors, rather than hires gunmen.
    pub horror: bool,
    pub accused: FactionId,
    /// Who would most like to see it.
    pub recipient: FactionId,
    /// The group it paid, if it had a name.
    pub crew: Option<Crew>,
    /// Where the captive was caught.
    pub district: DistrictId,
}

impl Statement {
    /// What the accused pays to have it back.
    pub fn price(self) -> i32 {
        ransom_of(if self.horror {
            UnitKind::Vatborn
        } else {
            UnitKind::Standard
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StatementUse {
    /// Show it to the recipient.
    Share,
    /// Take money from the accused to forget it.
    Silence,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Questions {
    /// Captives being questioned or watched, with the day each is done.
    asking: BTreeMap<CaptiveId, u64>,
    /// The raids that somebody has already talked about, by the day they were filed.
    raids: BTreeSet<u64>,
    findings: BTreeSet<LiveFinding>,
    statements: Vec<Statement>,
    next: u32,
}

impl Questions {
    fn take_statement(&mut self, held: Held, accused: FactionId, recipient: FactionId) {
        let id = self.next_id();
        self.statements.push(Statement {
            id,
            source: Source::Captive,
            horror: held.kind.is_horror(),
            accused,
            recipient,
            crew: held.crew,
            district: held.district,
        });
    }

    fn next_id(&mut self) -> StatementId {
        let id = StatementId(self.next);
        self.next = self.next.saturating_add(1);
        id
    }

    pub(super) fn file_papers(
        &mut self,
        accused: FactionId,
        recipient: FactionId,
        district: DistrictId,
    ) {
        let id = self.next_id();
        self.statements.push(Statement {
            id,
            source: Source::Papers,
            horror: false,
            accused,
            recipient,
            crew: None,
            district,
        });
    }

    #[cfg(test)]
    pub(super) fn mark_last(&mut self, horror: bool) {
        if let Some(last) = self.statements.last_mut() {
            last.horror = horror;
        }
    }

    pub(super) fn spend(&mut self, id: StatementId) {
        self.statements.retain(|s| s.id != id);
    }

    pub(super) fn release(&mut self, id: CaptiveId) {
        self.asking.remove(&id);
    }
}

impl Campaign {
    /// Whether a finding is on file. Findings are permanent.
    pub fn learned(&self, finding: LiveFinding) -> bool {
        self.questions.findings.contains(&finding)
    }

    pub fn statements(&self) -> &[Statement] {
        &self.questions.statements
    }

    /// Days until a captive has said or shown what it can, if somebody is asking.
    pub fn questioning(&self, id: CaptiveId) -> Option<u64> {
        let ready = self.questions.asking.get(&id)?;
        Some(ready.saturating_sub(self.day()))
    }

    /// Whether somebody from the raid filed on `day` has said who hired them.
    pub(super) fn raid_told(&self, day: u64) -> bool {
        self.questions.raids.contains(&day)
    }

    /// The study that has to be finished before a creature is worth watching.
    fn studied(&self, finding: LiveFinding) -> bool {
        let filed = |r| matches!(r, Research::Complete(_));
        match finding {
            LiveFinding::Window => self.researched(Project::WindowAutopsy),
            LiveFinding::Silt => self.researched(Project::SiltSample),
            LiveFinding::Stoker => filed(self.heat_research),
            LiveFinding::Vatborn => filed(self.vatborn_research),
        }
    }

    /// What questioning a captive costs today. A person costs only the day.
    pub fn question_cost(held: Held) -> i32 {
        if held.kind.is_horror() { STUDY_COST } else { 0 }
    }

    /// Whether a captive has anything left to give, and what stands in the way of it.
    pub fn can_question(&self, id: CaptiveId) -> Result<(), CityError> {
        self.office_available()?;
        let held = self.captive(id).ok_or(CityError::NoCaptive)?;
        let asked = |f: &dyn Fn(Held) -> bool| {
            let asking = self.questions.asking.keys();
            asking.filter_map(|&c| self.captive(c)).any(f)
        };
        if held.kind.is_horror() {
            let finding = LiveFinding::of(held.kind).ok_or(CityError::NothingToLearn)?;
            if self.learned(finding) || asked(&|c| LiveFinding::of(c.kind) == Some(finding)) {
                return Err(CityError::NothingToLearn);
            }
            if !self.studied(finding) {
                return Err(CityError::StudyFirst);
            }
            if self.headquarters.status(Room::Laboratory, self.day()) != RoomStatus::Open {
                return Err(CityError::LabClosed);
            }
        } else if held.owner.is_none()
            // A guard from a building we raided works for its owner, which is no secret.
            || held.is_guard()
            || self.raid_told(held.day)
            || asked(&|c| !c.kind.is_horror() && c.day == held.day)
        {
            // Everyone on a raid was hired for the same job.
            return Err(CityError::NothingToLearn);
        }
        if self.containment().1 == 0 {
            return Err(CityError::NoCell);
        }
        if self.funding < Self::question_cost(held) {
            return Err(CityError::InsufficientFunds);
        }
        Ok(())
    }

    /// Question a person, or watch a creature alive. A refused order changes nothing.
    pub fn question(&mut self, id: CaptiveId) -> Result<(), CityError> {
        self.can_question(id)?;
        let held = self.captive(id).ok_or(CityError::NoCaptive)?;
        self.funding -= Self::question_cost(held);
        if held.kind.is_horror() {
            self.pressure.add_spread(held.district, self.study_spread());
        }
        let ready = self.day().saturating_add(QUESTION_DAYS);
        self.questions.asking.insert(id, ready);
        Ok(())
    }

    fn captive(&self, id: CaptiveId) -> Option<Held> {
        self.captives.iter().copied().find(|c| c.id == id)
    }

    pub(super) fn advance_questions(&mut self, events: &mut Vec<CityEvent>) {
        let day = self.day();
        // Live observations use the laboratory. Interviews can still proceed.
        if self.headquarters.wrecked(Room::Laboratory) {
            for held in self.captives.iter().filter(|held| held.kind.is_horror()) {
                if let Some(ready) = self.questions.asking.get_mut(&held.id) {
                    *ready = ready.saturating_add(1);
                }
            }
        }
        let done: Vec<_> = self
            .questions
            .asking
            .iter()
            .filter(|&(_, &ready)| day >= ready)
            .map(|(&id, _)| id)
            .collect();
        for id in done {
            self.questions.asking.remove(&id);
            let Some(held) = self.captives.iter_mut().find(|c| c.id == id) else {
                continue;
            };
            if let Some(finding) = LiveFinding::of(held.kind) {
                self.questions.findings.insert(finding);
                if finding == LiveFinding::Vatborn {
                    self.questions.take_statement(*held, BIOTECH_HOUSE, SENATE);
                }
                events.push(CityEvent::LiveFindingFiled(finding));
            } else if let Some(accused) = held.owner {
                held.talked = true;
                self.questions.raids.insert(held.day);
                self.questions.take_statement(*held, accused, held.host);
                events.push(CityEvent::CaptiveTalked {
                    accused,
                    recipient: held.host,
                });
                let crew = held.crew;
                if let Some(crew) = crew {
                    self.mark(Milestone::Talked(crew));
                }
                if crew == Some(Crew::Tallymen) {
                    self.lender_trace(Trace::Statement, events);
                }
            }
        }
    }

    /// Exposure from watching creatures, on top of holding them.
    pub(super) fn question_exposure(&self) -> u8 {
        let watching = self
            .questions
            .asking
            .keys()
            .filter_map(|&id| self.captive(id))
            .filter(|c| c.kind.is_horror())
            .count();
        let watched = watching.saturating_add(self.questions.findings.len());
        u8::try_from(watched)
            .unwrap_or(u8::MAX)
            .saturating_mul(STUDY_EXPOSURE)
    }

    /// What can be done with a statement besides holding it. A faction with Reserved
    /// terms pays for nothing.
    pub fn statement_uses(&self, id: StatementId) -> Vec<StatementUse> {
        let Some(statement) = self.questions.statements.iter().find(|s| s.id == id) else {
            return Vec::new();
        };
        let mut uses = vec![StatementUse::Share];
        if Cooperation::from_standing(self.standing(statement.accused)) == Cooperation::Open {
            uses.push(StatementUse::Silence);
        }
        uses
    }

    /// Use a statement up. It happens at once and cannot be undone.
    pub fn use_statement(&mut self, id: StatementId, how: StatementUse) -> Result<(), CityError> {
        self.office_available()?;
        if !self.statement_uses(id).contains(&how) {
            return Err(CityError::NoStatement);
        }
        let position = self.questions.statements.iter().position(|s| s.id == id);
        let index = position.ok_or(CityError::NoStatement)?;
        let statement = self.questions.statements.remove(index);
        match how {
            StatementUse::Share => {
                // The Senate learns part of the truth, as the buyer of a horror does.
                if statement.horror {
                    self.pressure.leak(SALE_SECRECY);
                }
                self.add_standing(statement.recipient, SHARED_STANDING);
                self.add_standing(statement.accused, ACCUSED_STANDING);
            }
            StatementUse::Silence => {
                self.funding = self.funding.saturating_add(statement.price());
                self.add_standing(statement.accused, SILENCE_STANDING);
            }
        }
        self.remember(&[]);
        Ok(())
    }

    /// What live findings show about the case open in `district`: how many Windows are
    /// there, hidden or turned, and how many Silt wait in the water.
    pub fn case_signs(&self, district: DistrictId) -> Vec<(LiveFinding, usize)> {
        let known: Vec<_> = [LiveFinding::Window, LiveFinding::Silt]
            .into_iter()
            .filter(|&f| self.learned(f))
            .collect();
        if known.is_empty() {
            return Vec::new();
        }
        let Some(incident) = self.incident(district) else {
            return Vec::new();
        };
        // The squad that would leave today meets exactly this.
        let seed = self.rng.clone().next_u64();
        let stoker = self.stoker_intel(district);
        let Some(mut plan) = self.plan(district, incident, None, true, stoker, seed) else {
            return Vec::new();
        };
        plan.large_stoker = plan.stoker.is_some();
        plan.issue = self.issue_for(plan);
        let state = plan.start();
        let Some(battle) = state.battle() else {
            return Vec::new();
        };
        let count = |finding: LiveFinding| {
            let hidden =
                |c: &&Civilian| finding == LiveFinding::Window && c.nature() == Nature::Window;
            let units = battle
                .units()
                .filter(|u| LiveFinding::of(u.kind()) == Some(finding));
            units.count() + battle.crowd().present().iter().filter(hidden).count()
        };
        known.into_iter().map(|f| (f, count(f))).collect()
    }
}
