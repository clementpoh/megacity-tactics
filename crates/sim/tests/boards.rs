//! The revelation case boards (ADR 0016): where evidence comes from, what a link costs
//! and what a finished board gives.

// The helpers below fail the test loudly, like the tests that call them.
#![allow(clippy::unwrap_used)]

use proptest::prelude::*;
use sim::{
    battle::Outcome,
    boards::*,
    catalogue::Encounters,
    city::*,
    headquarters::{LEVELS, Level, Room},
    heat::DistrictId,
    objectives::Task,
    pressure::{CONTAINMENT_REDUCTION, INVESTIGATION_REDUCTION},
    projects::Project,
    results::{MissionReport, StandingChange},
    scrutiny::Band,
    soldiers::Service,
};
use std::collections::{BTreeMap, BTreeSet};

fn report(plan: &MissionPlan, outcome: Outcome) -> MissionReport {
    MissionReport {
        gear: None,
        captives: vec![],
        assistance: vec![],
        encounters: Encounters::default(),
        field: None,
        soldiers: plan
            .lineup
            .into_iter()
            .flat_map(|l| l.members())
            .map(|before| Service::returned(before, 0, false))
            .collect(),
        outcome: Some(outcome),
        collateral: BTreeMap::new(),
        sabotage: BTreeMap::new(),
        public_witnesses: 0,
        press_witnesses: 0,
        faction_witnesses: BTreeMap::new(),
        evacuated: 0,
        teams: Vec::new(),
        raid: None,
        protection: None,
        injury_cost: 0,
        civilians_hurt: 0,
        civilians_dead: 0,
        civilians_taken: 0,
        goods: false,
        chalk: 0,
        secret_spread: 0,
        vatborn_lost: false,
        standing: StandingChange {
            faction: plan.context.district_owner,
            stance: plan.context.stance,
            from_outcome: 0,
            from_deaths: 0,
            from_missing: 0,
            from_collateral: 0,
        },
        scrutiny: 0,
        heat_added: 0,
        press_on_site: false,
        scrutiny_band: Band::of(0),
        cover_up_cost: 0,
    }
}

fn start(seed: u64) -> Campaign {
    let (mut c, _) = Campaign::new(prototype_districts(), seed);
    // Keep the authored Amarant cases out of these ordinary ones.
    c.preserve_escape_from(10_000);
    c
}

/// Wait until a district has a case with one of these contracts.
fn find(c: &mut Campaign, tasks: &[Task]) -> DistrictId {
    loop {
        let mut districts = c.districts().iter().map(|d| d.id);
        if let Some(d) = districts.find(|&d| c.incident(d).is_some_and(|i| tasks.contains(&i.task)))
        {
            return d;
        }
        c.wait().unwrap();
    }
}

/// Run the next case with one of these contracts.
fn play(c: &mut Campaign, tasks: &[Task], outcome: Outcome) -> (DistrictId, Vec<CityEvent>) {
    let d = find(c, tasks);
    let plan = c.launch(d).unwrap();
    (d, c.debrief(&report(&plan, outcome)).unwrap())
}

fn clues(events: &[CityEvent]) -> Vec<Clue> {
    let filed = events.iter().filter_map(|e| match e {
        CityEvent::ClueFiled { clue, .. } => Some(*clue),
        _ => None,
    });
    filed.collect()
}

fn link(clue: Clue, thread: Thread) -> Link {
    Link { clue, thread }
}

/// Every correct link that could be tested now.
fn answers(c: &Campaign) -> Vec<Link> {
    let evidence = c.evidence().into_iter();
    evidence
        .filter_map(|(clue, _)| Some(link(clue, clue.answers()?)))
        .filter(|&l| c.can_test(l) == Ok(()))
        .collect()
}

/// Answer every question on the current board, playing whatever cases it takes.
fn finish(c: &mut Campaign) -> Board {
    let board = c.board().unwrap();
    while c.board() == Some(board) {
        if let Some(&l) = answers(c).first() {
            c.test_link(l).unwrap();
            c.wait().unwrap();
        } else if c.link_test().is_none() {
            play(c, &[Task::Investigation, Task::Rescue], Outcome::SquadWon);
        }
    }
    board
}

#[test]
fn every_question_has_at_least_two_answers_and_every_clue_one_question() {
    for thread in Thread::all() {
        let answers = Clue::all().filter(|c| c.answers() == Some(thread));
        assert!(answers.count() >= 2, "{thread:?}");
        assert_eq!(Thread::from_code(thread.code()), Some(thread));
    }
    let mut codes = BTreeSet::new();
    for clue in Clue::all() {
        assert!(clue.answers().is_some(), "{clue:?}");
        assert_eq!(Clue::from_code(&clue.code()), Some(clue));
        assert!(codes.insert(clue.code()));
    }
}

#[test]
fn a_won_investigation_or_rescue_brings_home_what_the_board_lacks() {
    let mut c = start(1);
    let (d, events) = play(&mut c, &[Task::Investigation], Outcome::SquadWon);
    let found = clues(&events);
    assert!(matches!(found[..], [Clue::Record(_)]));
    assert_eq!(c.evidence(), [(found[0], d)]);
    let (_, events) = play(&mut c, &[Task::Rescue], Outcome::SquadWon);
    let account = clues(&events);
    assert!(matches!(account[..], [Clue::Account(_)]));
    assert_ne!(account[0].answers(), found[0].answers());
    for thread in [found[0].answers(), account[0].answers()] {
        assert!(Board::Source.threads().contains(&thread.unwrap()));
    }

    let before = c.evidence();
    play(&mut c, &[Task::Investigation], Outcome::EnemyWon);
    play(
        &mut c,
        &[
            Task::Combat,
            Task::Containment,
            Task::Infiltration,
            Task::Evacuation,
        ],
        Outcome::SquadWon,
    );
    assert_eq!(c.evidence(), before, "no other contract brings evidence");
}

#[test]
fn a_right_link_answers_its_question_a_day_later() {
    let mut c = start(1);
    let (_, events) = play(&mut c, &[Task::Investigation], Outcome::SquadWon);
    let clue = clues(&events)[0];
    let right = link(clue, clue.answers().unwrap());
    let (funds, exposure) = (c.funding(), c.researcher_exposure());
    c.test_link(right).unwrap();
    assert_eq!(c.link_test(), Some((right, LINK_DAYS)));
    assert_eq!(c.funding(), funds, "a test costs time alone");
    assert_eq!(c.answer(right.thread), None);

    let frozen = c.clone();
    let other = link(clue, Board::Source.threads()[0]);
    assert_eq!(c.test_link(other), Err(CityError::EvidenceBusy));
    assert_eq!(c, frozen, "a refused order changes nothing");

    let events = c.wait().unwrap();
    assert!(events.contains(&CityEvent::QuestionAnswered(right)));
    assert_eq!(c.answer(right.thread), Some(clue));
    assert_eq!(c.researcher_exposure(), exposure);
    // The clue is used up and the question is closed.
    for thread in Board::Source.threads() {
        assert_eq!(c.can_test(link(clue, thread)), Err(CityError::NoLink));
    }
}

#[test]
fn a_false_lead_costs_exposure_and_spread_and_cannot_be_repeated() {
    let mut c = start(1);
    let (d, events) = play(&mut c, &[Task::Investigation], Outcome::SquadWon);
    let clue = clues(&events)[0];
    let thread = Board::Source
        .threads()
        .into_iter()
        .find(|&t| Some(t) != clue.answers())
        .unwrap();
    let wrong = link(clue, thread);
    // The same day without the false lead, to leave out everything else that spreads.
    let mut quiet = c.clone();
    quiet.wait().unwrap();
    c.test_link(wrong).unwrap();
    let events = c.wait().unwrap();
    assert!(events.contains(&CityEvent::FalseLead {
        link: wrong,
        district: d
    }));
    assert_eq!(c.answer(thread), None);
    assert_eq!(
        c.researcher_exposure(),
        quiet.researcher_exposure() + FALSE_LEAD_EXPOSURE
    );
    assert_eq!(
        c.conditions(d).spread,
        quiet.conditions(d).spread + FALSE_LEAD_SPREAD
    );
    assert!(c.is_false_lead(wrong));
    assert_eq!(c.can_test(wrong), Err(CityError::NoLink));
    let right = link(clue, clue.answers().unwrap());
    assert_eq!(c.can_test(right), Ok(()), "the evidence is not used up");
}

#[test]
fn only_held_evidence_and_the_current_board_can_be_linked() {
    let mut c = start(1);
    let missing = link(Clue::Record(Thread::Origin), Thread::Origin);
    assert_eq!(c.can_test(missing), Err(CityError::NoLink));
    let (_, events) = play(&mut c, &[Task::Investigation], Outcome::SquadWon);
    let clue = clues(&events)[0];
    for thread in Board::Wellspring.threads() {
        assert_eq!(c.can_test(link(clue, thread)), Err(CityError::NoLink));
    }
    let d = find(&mut c, &Task::ALL);
    c.launch(d).unwrap();
    let right = link(clue, clue.answers().unwrap());
    assert_eq!(c.can_test(right), Err(CityError::MissionUnderway));
}

#[test]
fn finished_studies_and_the_records_stack_are_evidence() {
    let mut c = start(1);
    let restore = |c: &mut Campaign, room: Room| {
        while c.restore(room).is_err() {
            c.wait().unwrap();
        }
    };
    restore(&mut c, Room::Quarters);
    restore(&mut c, Room::Laboratory);
    let d = find(&mut c, &[Task::Combat]);
    let plan = c.launch(d).unwrap();
    let mut won = report(&plan, Outcome::SquadWon);
    won.encounters = Encounters::from_iter([(sim::catalogue::Card::Silt, 1)]);
    c.debrief(&won).unwrap();
    let study = Clue::Study(Project::SiltSample);
    let held = |c: &Campaign| c.evidence().iter().any(|&(clue, _)| clue == study);
    while c.research(Project::SiltSample).is_err() {
        c.wait().unwrap();
    }
    assert!(!held(&c), "an unfinished study proves nothing");
    c.wait().unwrap();
    assert!(c.evidence().contains(&(study, d)));

    let depth = LEVELS
        .iter()
        .position(|&l| l == Level::RecordsStack)
        .unwrap();
    while usize::from(c.headquarters().depth()) <= depth {
        assert!(
            c.evidence()
                .iter()
                .all(|&(clue, _)| clue != Clue::RecordsStack)
        );
        let _ = c.dig();
        c.wait().unwrap();
    }
    assert!(
        c.evidence()
            .iter()
            .any(|&(clue, _)| clue == Clue::RecordsStack)
    );
}

#[test]
fn boards_open_in_order_and_each_one_makes_cleanup_more_effective() {
    let mut c = start(3);
    for (i, board) in Board::ALL.into_iter().enumerate() {
        assert_eq!((c.board(), c.act()), (Some(board), i + 1));
        assert_eq!(finish(&mut c), board);
        assert!(c.revealed(board));
        let finished = u8::try_from(i + 1).unwrap();
        assert_eq!(c.revelation_relief(), REVELATION_RELIEF * finished);
    }
    assert_eq!((c.board(), c.act()), (None, Board::ALL.len()));

    let clean = [
        (Task::Investigation, INVESTIGATION_REDUCTION),
        (Task::Containment, CONTAINMENT_REDUCTION),
        (Task::Combat, 0),
    ];
    for (task, reduction) in clean {
        // Let missed cases build up more spread than one win can clear.
        while c.districts().iter().any(|d| c.conditions(d.id).spread < 40) {
            c.wait().unwrap();
        }
        let d = find(&mut c, &[task]);
        let before = c.conditions(d).spread;
        let plan = c.launch(d).unwrap();
        c.debrief(&report(&plan, Outcome::SquadWon)).unwrap();
        let relief = if reduction > 0 {
            c.revelation_relief()
        } else {
            0
        };
        assert_eq!(c.conditions(d).spread, before - reduction - relief);
    }
}

#[test]
fn the_post_brings_a_missing_record_so_no_board_can_stall() {
    let mut c = start(1);
    while c.day() < POST_INTERVAL {
        assert!(c.evidence().is_empty());
        c.wait().unwrap();
    }
    assert!(matches!(c.evidence()[..], [(Clue::Record(_), _)]));
    // A Bureau that never leaves the office still gets there.
    while c.board().is_some() {
        if let Some(&l) = answers(&c).first() {
            c.test_link(l).unwrap();
        }
        c.wait().unwrap();
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(24))]

    /// However badly the links go, no question ends up with a wrong answer and every
    /// board can still be finished.
    #[test]
    fn guessing_never_breaks_a_board(seed in any::<u64>(), guesses in prop::collection::vec(any::<prop::sample::Index>(), 60)) {
        let mut c = start(seed);
        for guess in guesses {
            let open: Vec<_> = c
                .evidence()
                .into_iter()
                .flat_map(|(clue, _)| Thread::all().map(move |t| link(clue, t)))
                .filter(|&l| c.can_test(l) == Ok(()))
                .collect();
            if open.is_empty() {
                play(&mut c, &[Task::Investigation, Task::Rescue], Outcome::SquadWon);
            } else {
                c.test_link(open[guess.index(open.len())]).unwrap();
                c.wait().unwrap();
            }
            for thread in Thread::all() {
                prop_assert!(c.answer(thread).is_none_or(|clue| clue.answers() == Some(thread)));
            }
        }
        while c.board().is_some() {
            finish(&mut c);
        }
    }
}

#[test]
fn each_board_rewards_only_its_requested_contract_from_the_next_mission() {
    use sim::results::Stance;
    let mut c = start(3);
    for (board, task) in [
        (Board::Source, Task::Rescue),
        (Board::Wellspring, Task::Containment),
        (Board::Outside, Task::Investigation),
    ] {
        assert_eq!(
            c.board_standing(task, Stance::Requested, Outcome::SquadWon),
            0
        );
        assert_eq!(finish(&mut c), board);
        assert_eq!(
            c.board_standing(task, Stance::Requested, Outcome::SquadWon),
            2
        );
        assert_eq!(
            c.board_standing(task, Stance::Uninvited, Outcome::SquadWon),
            0
        );
        assert_eq!(
            c.board_standing(task, Stance::Requested, Outcome::EnemyWon),
            0
        );
        assert_eq!(
            c.board_standing(Task::Combat, Stance::Requested, Outcome::SquadWon),
            0
        );
    }
}
