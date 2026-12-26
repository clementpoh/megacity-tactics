//! The revelation case boards in a campaign (ADR 0016): what evidence the Bureau holds,
//! the one link its staff are testing and what the answers add up to.
use super::*;
use crate::battle::Outcome;
use crate::boards::*;
use std::collections::BTreeSet;

/// Evidence pinned to a question.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Link {
    pub clue: Clue,
    pub thread: Thread,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Casework {
    /// Records and accounts, oldest first, with the district each came from.
    found: Vec<(Clue, DistrictId)>,
    /// The link being tested, with the day the answer is due.
    testing: Vec<(Link, u64)>,
    answered: BTreeMap<Thread, Clue>,
    false_leads: BTreeSet<Link>,
}

/// Where evidence from the Bureau's own building counts as coming from.
const HOUSE: DistrictId = DistrictId(0);

impl Campaign {
    /// The board being worked on, or `None` once all three are finished.
    pub fn board(&self) -> Option<Board> {
        Board::ALL.into_iter().find(|&b| !self.revealed(b))
    }

    /// Whether every question on `board` is answered.
    pub fn revealed(&self, board: Board) -> bool {
        let answered = &self.casework.answered;
        board.threads().iter().all(|t| answered.contains_key(t))
    }

    /// The act the campaign is in, from 1. Finishing a board begins the next one.
    pub fn act(&self) -> usize {
        let finished = Board::ALL.iter().filter(|&&b| self.revealed(b)).count();
        (finished + 1).min(Board::ALL.len())
    }

    /// Everything on file that bears on a board, with where it came from.
    pub fn evidence(&self) -> Vec<(Clue, DistrictId)> {
        let complete = |research| match research {
            Research::Complete(source) => Some(source),
            _ => None,
        };
        let filed = Clue::FILED.into_iter().filter_map(|clue| {
            let source = match clue {
                Clue::Study(project) => self
                    .researched(project)
                    .then(|| self.project_source(project).unwrap_or(HOUSE)),
                Clue::HeatOrgan => complete(self.heat_research),
                // Only a studied kind can be watched, so the study says where it came from.
                Clue::LiveStoker => {
                    complete(self.heat_research).filter(|_| self.learned(LiveFinding::Stoker))
                }
                Clue::VatbornTissue => complete(self.vatborn_research),
                Clue::Screening => complete(self.screening),
                Clue::WardAccount => {
                    complete(self.screening).filter(|_| self.suppression == Suppression::Stable)
                }
                Clue::RecordsStack => (1..=self.headquarters.depth())
                    .any(|d| {
                        self.headquarters.level(d) == Some(crate::headquarters::Level::RecordsStack)
                    })
                    .then_some(HOUSE),
                Clue::Record(_) | Clue::Account(_) => None,
            };
            source.map(|source| (clue, source))
        });
        self.casework.found.iter().copied().chain(filed).collect()
    }

    /// The evidence that answered a question.
    pub fn answer(&self, thread: Thread) -> Option<Clue> {
        self.casework.answered.get(&thread).copied()
    }

    /// The link being tested, with the days left.
    pub fn link_test(&self) -> Option<(Link, u64)> {
        self.link_tests().next()
    }
    pub fn link_tests(&self) -> impl Iterator<Item = (Link, u64)> + '_ {
        self.casework
            .testing
            .iter()
            .map(|&(link, due)| (link, due.saturating_sub(self.day())))
    }

    pub fn is_false_lead(&self, link: Link) -> bool {
        self.casework.false_leads.contains(&link)
    }

    /// Whether the evidence office can test `link` today.
    pub fn can_test(&self, link: Link) -> Result<(), CityError> {
        self.office_available()?;
        if self.link_tests().any(|(other, _)| {
            !self.signed() || other.thread == link.thread || other.clue == link.clue
        }) {
            return Err(CityError::EvidenceBusy);
        }
        let open = self.board().is_some_and(|b| {
            b.threads().contains(&link.thread) && self.answer(link.thread).is_none()
        });
        let held = self.evidence().iter().any(|&(clue, _)| clue == link.clue);
        let used = self.casework.answered.values().any(|&c| c == link.clue);
        if !open || !held || used || self.is_false_lead(link) {
            return Err(CityError::NoLink);
        }
        Ok(())
    }

    /// Have the evidence office find out whether `clue` answers `thread`.
    pub fn test_link(&mut self, link: Link) -> Result<(), CityError> {
        self.can_test(link)?;
        self.casework
            .testing
            .push((link, self.day().saturating_add(LINK_DAYS)));
        Ok(())
    }

    pub(super) fn advance_casework(&mut self, events: &mut Vec<CityEvent>) {
        let day = self.day();
        let due = self
            .casework
            .testing
            .partition_point(|&(_, ready)| ready <= day);
        let links: Vec<_> = self.casework.testing.drain(..due).collect();
        for (link, _) in links {
            if link.clue.answers() == Some(link.thread) {
                self.casework.answered.insert(link.thread, link.clue);
                events.push(CityEvent::QuestionAnswered(link));
                let finished = Board::ALL
                    .into_iter()
                    .find(|b| b.threads().contains(&link.thread) && self.revealed(*b));
                events.extend(finished.map(CityEvent::BoardFinished));
            } else {
                self.casework.false_leads.insert(link);
                let evidence = self.evidence();
                let source = evidence.iter().find(|(clue, _)| *clue == link.clue);
                let district = source.map_or(HOUSE, |&(_, district)| district);
                self.pressure.add_spread(district, FALSE_LEAD_SPREAD);
                events.push(CityEvent::FalseLead { link, district });
            }
        }
        if day.is_multiple_of(POST_INTERVAL)
            && let Some(board) = self.board()
            && let Some(thread) = self.loose_thread(board, day)
        {
            self.file_clue(Clue::Record(thread), HOUSE, events);
        }
    }

    /// A question on `board` that nothing on file can answer yet.
    pub(super) fn loose_thread(&self, board: Board, pick: u64) -> Option<Thread> {
        let evidence = self.evidence();
        let loose: Vec<_> = board
            .threads()
            .into_iter()
            .filter(|&t| evidence.iter().all(|(clue, _)| clue.answers() != Some(t)))
            .collect();
        let index = pick.checked_rem(u64::try_from(loose.len()).ok()?)?;
        loose.get(usize::try_from(index).ok()?).copied()
    }

    /// An Investigation brings home a record and a Rescue somebody's account. It bears on
    /// the first unfinished board with a question that nothing on file can answer.
    pub(super) fn collect_clue(
        &mut self,
        plan: MissionPlan,
        outcome: Outcome,
        events: &mut Vec<CityEvent>,
    ) {
        let clue = match plan.task {
            Task::Investigation => Clue::Record,
            Task::Rescue => Clue::Account,
            _ => return,
        };
        if outcome != Outcome::SquadWon {
            return;
        }
        // The low bits already decide who hired the gunmen.
        let pick = plan.seed >> 16;
        let thread = Board::ALL
            .into_iter()
            .find_map(|board| self.loose_thread(board, pick));
        if let Some(thread) = thread {
            self.file_clue(clue(thread), plan.district, events);
        }
    }

    pub(super) fn file_clue(
        &mut self,
        clue: Clue,
        district: DistrictId,
        events: &mut Vec<CityEvent>,
    ) {
        self.casework.found.push((clue, district));
        events.push(CityEvent::ClueFiled { clue, district });
    }

    /// Read before end_day checks today's link. An invitation is fixed at opening.
    pub fn board_standing(&self, task: Task, stance: Stance, outcome: Outcome) -> i32 {
        if outcome == Outcome::SquadWon
            && stance == Stance::Requested
            && Board::ALL
                .into_iter()
                .any(|b| b.contract() == task && self.revealed(b))
        {
            BOARD_STANDING
        } else {
            0
        }
    }

    /// Finished boards tell field teams what to look for.
    pub(super) fn apply_revelations(&mut self, plan: MissionPlan, outcome: Outcome) {
        if outcome == Outcome::SquadWon
            && matches!(plan.task, Task::Investigation | Task::Containment)
        {
            self.pressure
                .clear_spread(plan.district, self.revelation_relief());
        }
    }

    /// Extra spread that each Investigation or Containment win clears.
    pub fn revelation_relief(&self) -> u8 {
        Board::ALL
            .iter()
            .filter(|&&b| self.revealed(b))
            .fold(0, |sum: u8, _| sum.saturating_add(REVELATION_RELIEF))
    }

    pub(super) fn false_lead_exposure(&self) -> u8 {
        self.casework
            .false_leads
            .iter()
            .fold(0, |sum: u8, _| sum.saturating_add(FALSE_LEAD_EXPOSURE))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{results::mission_report, soldiers::Service};

    #[test]
    fn the_ward_interview_can_answer_a_question_only_after_funded_care() {
        use crate::battle::early_ward::{Disposition, Report, Returnee, Ward};
        let (mut c, _) = Campaign::prototype();
        c.opening = Some(OpeningFile {
            encounter: None,
            below: None,
            search: Default::default(),
            disclosure: Disclosure::Suppress,
            ward: Some(Report {
                ward: Ward {
                    returnee: Returnee::Porter,
                    checked: true,
                    transfer: false,
                },
                patients: [Disposition::Evacuated; 3],
                nurse: Disposition::LeftBehind,
            }),
        });
        c.screening = Research::Complete(Building::Amarant.district());
        for thread in Board::Source.threads() {
            c.casework.answered.insert(thread, Clue::Record(thread));
        }
        let link = Link {
            clue: Clue::WardAccount,
            thread: Thread::Sound,
        };
        c.funding = THERAPY_COST - 1;
        let before = c.clone();
        assert_eq!(c.suppress_link(), Err(CityError::InsufficientFunds));
        assert_eq!(c, before);
        c.funding = THERAPY_COST;
        c.suppress_link().unwrap();
        assert_eq!(c.funding(), 0);
        assert_eq!(c.test_link(link), Err(CityError::NoLink));
        c.wait().unwrap();
        assert_eq!(c.answer(Thread::Sound), None);
        c.test_link(link).unwrap();
        c.wait().unwrap();
        assert_eq!(c.answer(Thread::Sound), Some(Clue::WardAccount));
    }

    #[test]
    fn filing_never_rewards_the_board_finished_that_night() {
        let (mut c, _) = Campaign::prototype();
        let [last, rest @ ..] = Board::Source.threads();
        for thread in rest {
            c.casework.answered.insert(thread, Clue::Record(thread));
        }
        let clue = Clue::Record(last);
        c.casework.found.push((clue, HOUSE));
        c.test_link(Link { clue, thread: last }).unwrap();
        for expected in [0, BOARD_STANDING] {
            let (&d, case) = c.incidents.iter_mut().next().unwrap();
            case.task = Task::Rescue;
            case.stance = Stance::Requested;
            let plan = c.launch(d).unwrap();
            let mut report = mission_report(&c.start_operation(plan), plan.context);
            report.field = None;
            report.outcome = Some(Outcome::SquadWon);
            report.soldiers = plan
                .lineup
                .unwrap()
                .members()
                .map(|s| Service::returned(s, 0, false))
                .collect();
            let ordinary = report.standing.total();
            let events = c.debrief(&report).unwrap();
            assert!(events.iter().any(|e|matches!(e,CityEvent::MissionDebriefed{standing,..} if *standing == ordinary + expected)));
            assert!(c.revealed(Board::Source));
        }
    }
}
