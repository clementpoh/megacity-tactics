//! The case board (ADR 0016): the questions of the current act on one side, the evidence on
//! the other. A finished board keeps its answer, the two accounts of what it means and the
//! one fact that fits neither (ADR 0051).
use super::*;
use sim::{
    boards::{
        Board, Clue, FALSE_LEAD_EXPOSURE, FALSE_LEAD_SPREAD, LINK_DAYS, REVELATION_RELIEF, Thread,
    },
    city::Link,
    projects::Project,
};

const CORK: Color = Color::srgb(0.71, 0.55, 0.38);
/// Evidence that fits on the cork at once.
pub(in crate::city) const EVIDENCE_PAGE: usize = 6;

/// What the whole board asks.
pub(in crate::city) fn title(board: Board) -> &'static str {
    match board {
        Board::Source => "What connects these cases?",
        Board::Wellspring => "What is under the Hub?",
        Board::Outside => "What happened outside?",
    }
}

pub(in crate::city) fn question(thread: Thread) -> &'static str {
    match thread {
        Thread::Contagion => "How does it pass from one person to the next?",
        Thread::Route => "How does it get from one ward to another?",
        Thread::Origin => "Where did it start?",
        Thread::Hunger => "What do the creatures have in common?",
        Thread::Foreknowledge => "Who knew before we did?",
        Thread::Fuel => "What does the Wellspring burn?",
        Thread::Sound => "What can the crews hear below?",
        Thread::Term => "How long was the Wellspring meant to run?",
        Thread::Demand => "What happens when the city draws more power?",
        Thread::Silence => "Who kept it quiet?",
        Thread::Shaft => "What did the old world build?",
        Thread::Sequence => "How did the old world end?",
        Thread::Survivors => "Why did anyone survive?",
        Thread::LostRoute => "Why did the silent enclave stop answering?",
        Thread::Lesson => "Who chose the history we teach?",
    }
}

/// Where to look. It is always shown, so it says nothing about what is already on file.
fn lead(thread: Thread) -> &'static str {
    match thread {
        Thread::Contagion => "Someone who changed, or someone close to them.",
        Thread::Route => "Whatever the wards share.",
        Thread::Origin => "The earliest reports.",
        Thread::Hunger => "Remains, and whoever has kept one.",
        Thread::Foreknowledge => "Anyone who was there too early.",
        Thread::Fuel => "The plant's own books and staff.",
        Thread::Sound => "The deepest shifts.",
        Thread::Term => "Papers from the founding.",
        Thread::Demand => "The nights when the lights stay on.",
        Thread::Silence => "Whoever wrote the official answer.",
        Thread::Shaft => "Crews who have flown over the ruins.",
        Thread::Sequence => "Anything written while it was happening.",
        Thread::Survivors => "Who was where, and since when.",
        Thread::LostRoute => "The ship gates.",
        Thread::Lesson => "Schoolbooks, and the people who print them.",
    }
}

/// What the Bureau concludes. These say what happened and who did it, never what the
/// horror is.
pub(in crate::city) fn finding(thread: Thread) -> &'static str {
    match thread {
        Thread::Contagion => {
            "It passes through what people see and hear. Nobody has to be touched."
        }
        Thread::Route => "It follows the city's own water mains.",
        Thread::Origin => "The first cases were under the Hub. The rest came later, further out.",
        Thread::Hunger => "None of them feeds. Something else keeps them going.",
        Thread::Foreknowledge => "Skyward was watching these addresses before anyone called us.",
        Thread::Fuel => "Nothing. No fuel has ever been delivered.",
        Thread::Sound => "A steady rhythm from below the lowest shaft. No machine there makes it.",
        Thread::Term => {
            "Only until the first plant was repaired. The repair was dropped and the order to shut down was filed away."
        }
        Thread::Demand => "The more power the city draws, the more people we lose that night.",
        Thread::Silence => {
            "The Wellspring Authority. Director Mara Vale signed the story about the pipes."
        }
        Thread::Shaft => "A shaft like the one under our Hub, and a city that lived on it.",
        Thread::Sequence => {
            "There was no war. Places stopped answering one at a time, nearest the shaft first."
        }
        Thread::Survivors => {
            "They were already under domes. Somebody had started moving them years before."
        }
        Thread::LostRoute => "Its dome failed first. The people went quiet days later.",
        Thread::Lesson => "Our first Senate. It chose the war and had the other version pulped.",
    }
}

/// What the finished board adds up to.
pub(in crate::city) fn conclusion(board: Board) -> &'static str {
    match board {
        Board::Source => {
            "These are not separate cases. They all lead back to one place under the Hub, and people carry it by knowing about it."
        }
        Board::Wellspring => {
            "The Wellspring is not a reactor. It draws on something under the Hub, and all our light and power come from there. The founders opened it as a stopgap. They wrote that it works both ways."
        }
        Board::Outside => {
            "An older city drew its power the same way, and the world around it emptied within a generation. Only people under domes were left. Our founders came from there, and then they dug a shaft of their own."
        }
    }
}

struct Statement {
    author: &'static str,
    words: &'static str,
}

/// Two people who read the same evidence differently. The board never says who is right.
fn statements(board: Board) -> [Statement; 2] {
    let by = |author, words| Statement { author, words };
    match board {
        Board::Source => [
            by(
                "Lio Ferrant, House Amarant",
                "It's an infection. Whatever infects can be treated.",
            ),
            by(
                "The Lamplighter, Skyward",
                "They looked up, and they were answered.",
            ),
        ],
        Board::Wellspring => [
            by(
                "Wellspring Authority",
                "Pipes settle under load. The rhythm is the pumps.",
            ),
            by(
                "Sabine Oduya, Caisson Syndicate",
                "It's breathing. It gets slower every year.",
            ),
        ],
        Board::Outside => [
            by(
                "The founders' records",
                "It stirred, and its attention did this.",
            ),
            by(
                "Log from another dome",
                "Nothing came. People opened the gates and walked out.",
            ),
        ],
    }
}

/// The piece that stays pinned at the edge for the rest of the campaign.
fn left_over(board: Board) -> &'static str {
    match board {
        Board::Source => "Some of these people had already changed before the first incident.",
        Board::Wellspring => {
            "A recording made before the pipes were laid has exactly the same rhythm."
        }
        Board::Outside => "The two accounts describe different years.",
    }
}

/// What a piece of evidence is called, and what it says.
pub(in crate::city) fn evidence(clue: Clue) -> (&'static str, &'static str) {
    match clue {
        Clue::Record(thread) => record(thread),
        Clue::Account(thread) => account(thread),
        Clue::Study(Project::WindowAutopsy) => (
            "Window autopsy",
            "No wound, no fever, nothing in the blood. The last thing this person did was look at one of them.",
        ),
        Clue::Study(Project::SiltSample) => (
            "Silt sample",
            "The residue holds scale from four different mains. It had crossed the city before we caught it.",
        ),
        Clue::Study(Project::PlateGraft) => (
            "Plate graft",
            "The plate is still growing in a sealed drawer. We have given it nothing.",
        ),
        Clue::Study(Project::GutStone) => (
            "Gut stone",
            "Brick, pipe and rock, in the order it ate them. The oldest layer is squared stone, from far below our deepest tunnel.",
        ),
        Clue::Study(Project::HuskTissue) => (
            "Husk tissue",
            "The shell is generations older than the worker it came out of. There is not one wound on it.",
        ),
        Clue::Study(_) => ("Laboratory report", "On file."),
        Clue::HeatOrgan => (
            "Heat organ study",
            "It gives off heat for days after death. We found no fuel in it and no waste.",
        ),
        Clue::LiveStoker => (
            "Stoker watch log",
            "We kept it beside a grid gauge for a day. Its heat rose at lamp-lighting and fell when the ward went dark.",
        ),
        Clue::VatbornTissue => (
            "Vatborn tissue report",
            "The donor tissue was kept in an empty tank. It never needed feeding.",
        ),
        Clue::Screening => (
            "Early Ward screening",
            "We found nothing to culture. The trouble began with something that was seen.",
        ),
        Clue::WardAccount => (
            "Early Ward interview",
            "“I could hear the lift go down. It stopped at the last floor. The tapping kept going, further and further down.”",
        ),
        Clue::RecordsStack => (
            "Repair file, records stack",
            "Works on the city's first plant. “Wellspring to close on completion.” The entries stop halfway down a page.",
        ),
    }
}

fn record(thread: Thread) -> (&'static str, &'static str) {
    match thread {
        Thread::Contagion => (
            "Hospital intake sheet",
            "Eleven admissions. No shared address, meal or water. All eleven had watched the same broadcast.",
        ),
        Thread::Route => (
            "Conservancy valve log",
            "Four intakes fouled in one night, in the order the pumps run.",
        ),
        Thread::Origin => (
            "Pax call map",
            "Two years of odd calls, inked by date. The oldest pins stand in a ring around the Senate steps.",
        ),
        Thread::Hunger => (
            "Amarant holding notes",
            "Three specimens, forty days, no food taken. None has lost weight.",
        ),
        Thread::Foreknowledge => (
            "Skyward vigil list",
            "Six addresses where members were sent to kneel. We were called to all six in the weeks that followed.",
        ),
        Thread::Fuel => (
            "Wellspring delivery ledger",
            "Two centuries of filters, bearings and lamp glass. The column for fuel is empty on every page.",
        ),
        Thread::Sound => (
            "Caisson tape",
            "Nine hours from the bottom of the excavation, with the pumps switched off. One beat, evenly spaced, all the way through.",
        ),
        Thread::Term => (
            "Wellspring charter, sealed clause",
            "“Supply shall cease when the first plant is restored.” The date beside it passed long ago.",
        ),
        Thread::Demand => (
            "Grid load chart",
            "Somebody has pencilled our case numbers onto it. Each one sits on a peak.",
        ),
        Thread::Silence => (
            "Director's memorandum",
            "“Tell the crews it is the pipes settling. Use the same words each time.” Signed M. Vale.",
        ),
        Thread::Shaft => (
            "Salvage survey",
            "Aerial plates of a ruined capital. At its centre is a lined shaft with the same bore as ours.",
        ),
        Thread::Sequence => (
            "Relay station log",
            "Harvests and traffic as usual. Then the stations sign off, one a week, from the centre outward.",
        ),
        Thread::Survivors => (
            "Founding passenger lists",
            "Six domes, filled over nine years. The last list is dated a month before the first station fell silent.",
        ),
        Thread::LostRoute => (
            "Rim gate log",
            "The last ship in reports the enclave's dome lamps out and everyone indoors and well. No ship followed.",
        ),
        Thread::Lesson => (
            "Senate minute, first session",
            "“The Collapse shall be taught as war and weather.” Carried without a count.",
        ),
    }
}

fn account(thread: Thread) -> (&'static str, &'static str) {
    match thread {
        Thread::Contagion => (
            "A typist's statement",
            "“My sister never left the flat. I told her what I'd seen. Now she stands at the window too.”",
        ),
        Thread::Route => (
            "A pipefitter's statement",
            "“Monday it was in the north intake. By Wednesday I was scraping it off a valve in Terrace.”",
        ),
        Thread::Origin => (
            "A foreman's statement",
            "“My lads under the Hub went strange a good month before anybody upstairs did.”",
        ),
        Thread::Hunger => (
            "A storekeeper's statement",
            "“I ran the feed store. Nobody ever drew a sack for the locked wing.”",
        ),
        Thread::Foreknowledge => (
            "A night porter's statement",
            "“They came with candles the week before and asked which window faced the lift.”",
        ),
        Thread::Fuel => (
            "A grid warden's statement",
            "“Nineteen years in that turbine hall. I've never seen a fuel line, and I've been told not to ask.”",
        ),
        Thread::Sound => (
            "A pump hand's statement",
            "“We time our breaks by it. It's never once been late.”",
        ),
        Thread::Term => (
            "A clerk's statement",
            "“There's a page in the charter we copy with a blank sheet over it. It says temporary.”",
        ),
        Thread::Demand => (
            "A ward nurse's statement",
            "“When they hold the lights at full all night, I put out extra beds. I always need them.”",
        ),
        Thread::Silence => (
            "A secretary's statement",
            "“The Director had me type the explanation first. The noise wasn't reported until the Friday.”",
        ),
        Thread::Shaft => (
            "A pilot's statement",
            "“There's a hole out there as neat as a well, with streets all round it. Nothing grows.”",
        ),
        Thread::Sequence => (
            "A family diary",
            "“No soldiers, no storm. The Marsh road stopped sending milk. Then our road stopped, too.”",
        ),
        Thread::Survivors => (
            "A descendant's statement",
            "“Great-grandmother was moved here as a girl. She said the lamps outside were all still lit.”",
        ),
        Thread::LostRoute => (
            "A gate controller's statement",
            "“They radioed that they could see the sky. They sounded pleased. That was the last call.”",
        ),
        Thread::Lesson => (
            "A printer's statement",
            "“Two versions of page one came down from the Senate. We were paid to pulp the shorter one.”",
        ),
    }
}

fn act(board: Board) -> &'static str {
    match board {
        Board::Source => "ACT ONE",
        Board::Wellspring => "ACT TWO",
        Board::Outside => "ACT THREE",
    }
}

fn ward(c: &Campaign, id: sim::heat::DistrictId) -> &str {
    c.district(id).map_or("the city", |d| d.name)
}

/// Evidence that has not answered a question yet.
pub(in crate::city) fn unused(c: &Campaign) -> Vec<(Clue, sim::heat::DistrictId)> {
    let used: Vec<_> = Thread::all().filter_map(|t| c.answer(t)).collect();
    let mut evidence = c.evidence();
    evidence.retain(|(clue, _)| !used.contains(clue));
    evidence
}

/// The board to open first, at its first open question.
pub(in crate::city) fn opening(c: &Campaign) -> OfficePage {
    let board = c.board().unwrap_or(Board::Outside);
    let open = board.threads().iter().position(|&t| c.answer(t).is_none());
    OfficePage::Board {
        board,
        question: open.unwrap_or(0),
        page: 0,
    }
}

impl Layout {
    pub(in crate::city::hud) fn board(
        &self,
        commands: &mut Commands,
        city: &CityLayer,
        board: Board,
        question: usize,
        page: usize,
    ) {
        let c = &city.campaign;
        self.wide_sheet(commands, 1080., |p| {
            p.spawn(row(8.)).with_children(|p| {
                p.spawn(Node {
                    flex_grow: 1.,
                    ..default()
                })
                .with_children(|p| {
                    let heading = format!("CASE BOARD    /    {}", act(board));
                    self.tally(p, Symbol::EvidenceRoom, heading, 18., GREEN, true);
                });
                for other in Board::ALL {
                    if other != board && (c.revealed(other) || c.board() == Some(other)) {
                        self.button(p, Action::Board(other), title(other));
                    }
                }
                self.control(p, Action::Wait, "Wait a day", None);
                self.button(p, Action::Back, "Ledger");
            });
            p.spawn(self.label(title(board), 25., INK, true));
            rule(p);
            if c.revealed(board) {
                self.revelation(p, board, c);
            } else {
                self.open_board(p, city, board, question, page);
            }
        });
    }

    fn open_board(
        &self,
        p: &mut ChildSpawnerCommands,
        city: &CityLayer,
        board: Board,
        index: usize,
        page: usize,
    ) {
        let c = &city.campaign;
        let threads = board.threads();
        let chosen = threads[index.min(threads.len() - 1)];
        p.spawn(Node {
            align_items: AlignItems::Stretch,
            ..row(12.)
        })
        .with_children(|p| {
            p.spawn(Node {
                width: percent(42),
                flex_shrink: 0.,
                ..column(if self.small { 4. } else { 8. })
            })
            .with_children(|p| {
                for thread in threads {
                    self.question(p, c, thread, thread == chosen);
                }
            });
            p.spawn((
                Node {
                    flex_grow: 1.,
                    flex_basis: px(0),
                    padding: UiRect::all(px(if self.small { 6. } else { 10. })),
                    ..column(if self.small { 4. } else { 7. })
                },
                BackgroundColor(CORK),
            ))
            .with_children(|p| {
                let all = unused(c);
                if all.is_empty() {
                    p.spawn(self.label(
                        "No evidence yet. Win an Investigation to recover a document, or a Rescue to hear what somebody saw. Finished creature studies count too.",
                        15.,
                        INK,
                        true,
                    ));
                }
                let pages = all.len().div_ceil(EVIDENCE_PAGE).max(1);
                let page = page % pages;
                for &(clue, source) in all.iter().skip(page * EVIDENCE_PAGE).take(EVIDENCE_PAGE) {
                    self.evidence(p, c, clue, source, chosen);
                }
                if pages > 1 {
                    let label = format!("More evidence  ·  {} of {pages}", page + 1);
                    self.button(p, Action::MoreEvidence, label);
                }
            });
        });
        rule(p);
        let note = match (city.refusal, c.link_test()) {
            (Some(e), _) => explain(e).to_string(),
            (None, Some(_)) if c.signed() => format!(
                "{} checks due tomorrow. Pick another question and a separate clue to run them together.",
                c.link_tests().count()
            ),
            (None, Some((link, days))) => format!(
                "Staff are checking “{}” against “{}”. {} left.",
                evidence(link.clue).0,
                question(link.thread),
                days_text(days)
            ),
            (None, None) => format!(
                "Pick a question, then the evidence that answers it. Checking takes {}. A false lead adds {FALSE_LEAD_SPREAD} spread where the evidence came from and {FALSE_LEAD_EXPOSURE} lab exposure.",
                days_text(LINK_DAYS)
            ),
        };
        p.spawn(self.label(note, 14., INK, false));
    }

    fn question(&self, p: &mut ChildSpawnerCommands, c: &Campaign, thread: Thread, chosen: bool) {
        let answer = c.answer(thread);
        p.spawn((
            Action::Thread(thread),
            Node {
                padding: UiRect::axes(px(10), px(if self.small { 4. } else { 8. })),
                border: UiRect::left(px(5)),
                ..column(2.)
            },
            BorderColor::all(match (chosen, answer) {
                (true, _) => SEAL,
                (false, Some(_)) => GREEN,
                (false, None) => RULE,
            }),
            BackgroundColor(Action::Thread(thread).background(chosen)),
        ))
        .with_children(|p| {
            p.spawn(self.label(question(thread), 16., INK, true));
            match answer {
                Some(clue) => {
                    p.spawn(self.label(finding(thread), 14., GREEN, true));
                    p.spawn(self.label(evidence(clue).0, 13., INK, false));
                }
                None => {
                    p.spawn(self.label(lead(thread), 14., INK, false));
                }
            }
        });
    }

    fn evidence(
        &self,
        p: &mut ChildSpawnerCommands,
        c: &Campaign,
        clue: Clue,
        source: sim::heat::DistrictId,
        chosen: Thread,
    ) {
        let link = Link {
            clue,
            thread: chosen,
        };
        let testing = c.link_tests().find(|(test, _)| test.clue == clue);
        p.spawn((
            Node {
                padding: UiRect::axes(px(9), px(if self.small { 3. } else { 6. })),
                ..row(9.)
            },
            BackgroundColor(STOCK),
        ))
        .with_children(|p| {
            // The pin.
            p.spawn((
                Node {
                    width: px(10),
                    height: px(10),
                    flex_shrink: 0.,
                    border_radius: BorderRadius::all(px(5)),
                    ..default()
                },
                BackgroundColor(if testing.is_some() { GREEN } else { SEAL }),
            ));
            p.spawn(Node {
                flex_grow: 1.,
                flex_basis: px(0),
                ..column(1.)
            })
            .with_children(|p| {
                let (name, words) = evidence(clue);
                p.spawn(self.label(format!("{name}  ·  {}", ward(c, source)), 14., INK, true));
                p.spawn(self.label(words, 14., INK, false));
            });
            if let Some((test, days)) = testing {
                let text = if test.thread == chosen {
                    format!("{} left", days_text(days))
                } else {
                    "Being checked".into()
                };
                p.spawn(self.label(text, 14., GREEN, true));
            } else if c.is_false_lead(link) {
                p.spawn(self.label("False lead", 14., SEAL, true));
            } else if c.can_test(link).is_ok() {
                self.button(p, Action::TestLink(link), "Check");
            }
        });
    }

    fn revelation(&self, p: &mut ChildSpawnerCommands, board: Board, c: &Campaign) {
        p.spawn(self.label(conclusion(board), 19., INK, true));
        for thread in board.threads() {
            p.spawn(row(8.)).with_children(|p| {
                p.spawn(Node {
                    width: percent(36),
                    flex_shrink: 0.,
                    ..default()
                })
                .with_children(|p| {
                    p.spawn(self.label(question(thread), 14., GREEN, true));
                });
                p.spawn(self.label(finding(thread), 14., INK, false));
            });
        }
        rule(p);
        p.spawn(self.label("WHAT PEOPLE MAKE OF IT", 14., GREEN, true));
        for Statement { author, words } in statements(board) {
            p.spawn(row(8.)).with_children(|p| {
                p.spawn(Node {
                    width: percent(36),
                    flex_shrink: 0.,
                    ..default()
                })
                .with_children(|p| {
                    p.spawn(self.label(author, 14., INK, true));
                });
                p.spawn(self.label(format!("“{words}”"), 15., INK, false));
            });
        }
        p.spawn((
            Node {
                padding: UiRect::axes(px(12), px(8)),
                ..column(2.)
            },
            BackgroundColor(CORK),
        ))
        .with_children(|p| {
            p.spawn(self.label("STILL PINNED TO THE EDGE", 13., INK, true));
            p.spawn(self.label(left_over(board), 16., INK, true));
        });
        p.spawn(self.label(
            format!(
                "From the next mission, requested {} wins earn +{} host standing. Investigation and Containment wins clear {REVELATION_RELIEF} more spread, now {} in all.",
                board.contract().name(),sim::boards::BOARD_STANDING,
                c.revelation_relief()
            ),
            14.,
            INK,
            false,
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_question_and_piece_of_evidence_has_its_own_words() {
        let mut seen = std::collections::BTreeSet::new();
        for thread in Thread::all() {
            for text in [question(thread), lead(thread), finding(thread)] {
                assert!(seen.insert(text), "{text}");
            }
        }
        for clue in Clue::all() {
            let (name, words) = evidence(clue);
            assert!(seen.insert(name) && seen.insert(words), "{name}");
        }
    }

    /// Story rules (ADR 0051): the name for what is under the city belongs to the founders,
    /// and the dome's real purpose to the archive.
    #[test]
    fn the_boards_never_say_what_the_horror_is() {
        let mut texts: Vec<_> = Board::ALL.map(conclusion).to_vec();
        texts.extend(Board::ALL.map(left_over));
        for thread in Thread::all() {
            texts.extend([question(thread), lead(thread), finding(thread)]);
        }
        for clue in Clue::all() {
            texts.extend([evidence(clue).0, evidence(clue).1]);
        }
        for text in texts {
            let lower = text.to_lowercase();
            for word in ["sleeper", "entity", "veil", "calyx", "asleep"] {
                assert!(!lower.contains(word), "{word} in {text}");
            }
        }
    }
}
