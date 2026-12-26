//! The pages of the office: turning them, following their links and giving their orders.
use super::*;
use crate::city::office::{Desk, desk, views};
use crate::saves::Deal;
use sim::boards::Board;
use sim::city::Research;

/// The page to show after a key or a choice, or `None` once there are none left.
fn turn_page(index: usize, count: usize, turn: Option<bool>) -> Option<usize> {
    let last = count.checked_sub(1)?;
    Some(turn.map_or(index.min(last), |next| step(index, count, next)))
}

impl Input<'_, '_> {
    pub(super) fn office(&mut self, click: Option<Action>) {
        if let Some(click) = click
            && (self.follow(click) || self.give_order(click))
        {
            return;
        }
        let page = self.selection.office;
        let turn = self.turn(click);
        if let Some(list) = page.knacks() {
            use hud::KnackView;
            if let Some(Action::KnackRow(k)) = click
                && list.contains(&k)
            {
                self.selection.knack_view = if self.selection.knack_view == KnackView::Deed(k) {
                    KnackView::Rewards
                } else {
                    KnackView::Deed(k)
                };
                return;
            }
            if click == Some(Action::ToggleDeeds) || self.pressed(Bind::Three) {
                self.selection.knack_view = if self.selection.knack_view == KnackView::Deeds {
                    KnackView::Rewards
                } else {
                    KnackView::Deeds
                };
                return;
            }
            if turn.is_some() && matches!(self.selection.knack_view, KnackView::Deed(_)) {
                self.selection.knack_view = KnackView::Rewards;
            }
        }
        // The roster and everything filed behind it share the shortcuts at the foot of the page.
        let front = matches!(
            page,
            OfficePage::Roster
                | OfficePage::Knacks
                | OfficePage::Fieldwork
                | OfficePage::Streetcraft
                | OfficePage::Talents(_)
                | OfficePage::Directory
        );
        match page {
            _ if front && (self.confirm() || click == Some(Action::Rooms)) => {
                self.selection.office = OfficePage::Rooms(0);
            }
            OfficePage::Charter(tab, page) => {
                if let Some(Action::CharterOrder(key, id)) = click {
                    let newly_booked = self.city.campaign.expedition().is_none();
                    let accepted = self.order(
                        |c| c.charter_order(key, id),
                        |slot, _| slot.charter_order(key, id),
                    );
                    let c = &self.city.campaign;
                    if accepted
                        && newly_booked
                        && let Some((d, _)) = c.expedition()
                        && let Some(index) = c.districts().iter().position(|v| v.id == d)
                    {
                        self.answer(index, true);
                    }
                } else if let Some(next) = turn {
                    let pages = self.city.campaign.charter_offers(tab).len().div_ceil(4);
                    self.selection.office = OfficePage::Charter(tab, step(page, pages, next));
                }
            }
            OfficePage::Rooms(room) => self.rooms(click, room),
            OfficePage::Board {
                board,
                question,
                page,
            } => self.board(click, board, question, page),
            OfficePage::Statements(index) => {
                if let Some(Action::UseStatement(id, how)) = click {
                    self.order(
                        |c| c.use_statement(id, how),
                        |slot, _| slot.use_statement(id, how),
                    );
                }
                let count = self.city.campaign.statements().len();
                self.selection.office = turn_page(index, count, turn)
                    .map_or(OfficePage::Roster, OfficePage::Statements);
            }
            OfficePage::Captives(index) => {
                match click {
                    Some(Action::Question(id)) => {
                        self.order(|c| c.question(id), |slot, _| slot.question(id));
                    }
                    Some(Action::Settle(id, fate)) => {
                        self.order(
                            |c| c.settle_captive(id, fate),
                            |slot, _| slot.settle_captive(id, fate),
                        );
                    }
                    _ => {}
                }
                let count = self.city.campaign.captives().len();
                self.selection.office =
                    turn_page(index, count, turn).map_or(OfficePage::Roster, OfficePage::Captives);
            }
            OfficePage::Returnees => self.returnees(click),
            _ if (front || page == OfficePage::Laboratory)
                && (click == Some(Action::Returnees) || self.pressed(Bind::One))
                && self.city.campaign.returnees().is_some() =>
            {
                self.selection.office = OfficePage::Returnees;
                self.city.refusal = None;
            }
            OfficePage::Roster
                if self.pressed(Bind::Three)
                    && hud::discovery::available(self.city.campaign.roster()) =>
            {
                self.selection.office = OfficePage::OneAway(0);
            }
            _ => {
                if let Some(next) = turn {
                    self.turn_office(next);
                }
            }
        }
    }

    /// Open the page a button leads to.
    fn follow(&mut self, click: Action) -> bool {
        let c = &self.city.campaign;
        // These start on a clean page, without the last refusal.
        let fresh = match click {
            Action::Directory => Some(OfficePage::Directory),
            Action::ResearchDesk => Some(OfficePage::Research(hud::Shelf::default())),
            Action::Staff => Some(OfficePage::Staff(0)),
            Action::Outposts => Some(OfficePage::Outposts),
            Action::Sharing(finding) => Some(hud::sharing::opening(c, finding)),
            Action::CaseBoard => Some(hud::board::opening(c)),
            Action::Statements => Some(OfficePage::Statements(0)),
            Action::Factions => Some(hud::allies::opening(c)),
            Action::Lender => Some(OfficePage::Lender),
            _ => None,
        };
        if fresh.is_some() {
            self.city.refusal = None;
        }
        let page = fresh.or(match click {
            Action::Laboratory => Some(OfficePage::Laboratory),
            Action::Recipients(finding, faction) => {
                Some(OfficePage::Sharing(finding, Some(faction)))
            }
            Action::Captives => Some(OfficePage::Captives(0)),
            Action::OneAway => Some(OfficePage::OneAway(0)),
            Action::Memorial => Some(OfficePage::Memorial(0)),
            Action::Inspectors => Some(OfficePage::Inspectors),
            Action::History(id, page) => Some(OfficePage::History(id, page)),
            Action::Personnel(id) => Some(OfficePage::Person(id)),
            Action::Roster => Some(OfficePage::Roster),
            _ => None,
        });
        if let Some(page) = page {
            self.selection.office = page;
        }
        page.is_some()
    }

    /// Give the order on a button that works from any page that shows it.
    fn give_order(&mut self, click: Action) -> bool {
        match click {
            Action::Share(finding, faction, payment) => self.order(
                |c| c.share(finding, faction, payment),
                |slot, _| slot.share(finding, faction, payment),
            ),
            Action::Ally(pact) => {
                let outcome = self.city.agree(pact);
                self.settle(outcome, |slot, _| slot.pact(pact))
            }
            Action::Borrow => self.deal(Deal::Borrow),
            Action::Repay => self.deal(Deal::Repay),
            Action::Expose(verdict) => self.deal(Deal::Settle(verdict)),
            Action::Recruit => {
                let aid = self.city.campaign.aid_available();
                let hired = self.order(
                    |c| c.recruit(),
                    |slot, soldier| slot.recruit(soldier.id, aid),
                );
                if hired {
                    self.selection.office = OfficePage::Roster;
                }
                hired
            }
            Action::StudyVatborn => {
                self.order(|c| c.study_vatborn(), |slot, _| slot.study_vatborn())
            }
            Action::StudyHeatOrgan => {
                self.order(|c| c.study_heat_organ(), |slot, _| slot.study_heat_organ())
            }
            Action::Research(project) => {
                self.order(|c| c.research(project), |slot, _| slot.research(project))
            }
            Action::License(pattern) => self.order(
                |c| c.license_pattern(pattern),
                |slot, _| slot.license(pattern),
            ),
            Action::Employ(profession) => self.order(
                |c| c.employ(profession),
                |slot, employee| slot.employ(employee.id),
            ),
            Action::LetGo(id) => self.order(|c| c.let_go(id), |slot, _| slot.let_go(id)),
            Action::Lease(outpost) => {
                self.order(|c| c.lease(outpost), |slot, _| slot.lease(outpost))
            }
            Action::EndLease(outpost) => {
                self.order(|c| c.end_lease(outpost), |slot, _| slot.end_lease(outpost))
            }
            Action::Graft(id) => self.order(|c| c.graft(id), |slot, _| slot.graft(id)),
            Action::Restore(room) => self.order(|c| c.restore(room), |slot, _| slot.order(room)),
            Action::Dig => self.order(|c| c.dig(), |slot, _| slot.dig()),
            Action::Build(depth, room) => {
                self.order(|c| c.build(depth, room), |slot, _| slot.build(depth, room))
            }
            Action::Wait => {
                self.wait();
                self.selection.reset_news();
                true
            }
            _ => return false,
        };
        true
    }

    fn deal(&mut self, deal: Deal) -> bool {
        self.order(|c| deal.carry_out(c), |slot, _| slot.deal(deal))
    }

    /// The tour of the office. Each room has a desk that leads to its page.
    fn rooms(&mut self, click: Option<Action>, room: usize) {
        let c = &self.city.campaign;
        if (click == Some(Action::Visit) || self.confirm())
            && let Some((desk, _)) = desk(c, room).1
        {
            self.selection.office = match desk {
                Desk::Mail => {
                    self.selection.screen = Screen::Mail(0);
                    return;
                }
                Desk::Staff => OfficePage::Knacks,
                Desk::Restoration => OfficePage::Roster,
                Desk::Lab => OfficePage::Laboratory,
                Desk::Board => hud::board::opening(c),
                Desk::Captives => OfficePage::Captives(0),
                Desk::Catalogue => {
                    let topic = self.city.bookmarks.opening(c);
                    self.city.open_page(topic);
                    OfficePage::Catalogue(topic)
                }
            };
        } else if let Some(next) = self.turn(click) {
            self.selection.office = OfficePage::Rooms(step(room, views(c), next));
        }
    }

    fn board(
        &mut self,
        click: Option<Action>,
        mut board: Board,
        mut question: usize,
        mut page: usize,
    ) {
        let threads = board.threads();
        match click {
            Some(Action::Board(other)) => (board, question, page) = (other, 0, 0),
            Some(Action::Thread(thread)) => {
                question = threads.iter().position(|&t| t == thread).unwrap_or(0);
            }
            Some(Action::MoreEvidence) => page += 1,
            Some(Action::TestLink(link)) => {
                self.order(|c| c.test_link(link), |slot, _| slot.test_link(link));
            }
            _ => {
                if let Some(next) = self.turn(click) {
                    question = step(question, threads.len(), next);
                }
            }
        }
        self.selection.office = OfficePage::Board {
            board,
            question,
            page,
        };
    }

    /// The study that is ready next, by its button or the confirm key.
    fn returnees(&mut self, click: Option<Action>) {
        let c = &self.city.campaign;
        let chosen = |action| click == Some(action) || self.confirm();
        if chosen(Action::SuppressLink) && c.can_suppress_link().is_ok() {
            self.order(|c| c.suppress_link(), |slot, _| slot.suppress_link());
        } else if chosen(Action::ScreenPatients)
            && matches!(c.assessment(), Research::Complete(_))
            && matches!(c.screening(), Research::Recovered(_))
        {
            self.order(|c| c.screen_patients(), |slot, _| slot.screen_patients());
        } else if chosen(Action::AssessExposure) && matches!(c.assessment(), Research::Recovered(_))
        {
            self.order(|c| c.assess_exposure(), |slot, _| slot.assess_exposure());
        }
    }

    /// Turn from one page to the next in the same file.
    fn turn_office(&mut self, next: bool) {
        let c = &self.city.campaign;
        let roster = c.roster();
        self.selection.office = match self.selection.office {
            page @ (OfficePage::Senate
            | OfficePage::Laboratory
            | OfficePage::Sharing(..)
            | OfficePage::Lender
            | OfficePage::Outposts) => page,
            OfficePage::Factions(faction) => hud::allies::adjacent(faction, next),
            OfficePage::Staff(page) => {
                let pages = c.staff().len().div_ceil(hud::bureau::STAFF_PAGE);
                OfficePage::Staff(step(page, pages, next))
            }
            OfficePage::Research(shelf) => OfficePage::Research(shelf.next(c).unwrap_or(shelf)),
            OfficePage::OneAway(page) => {
                let pages = hud::discovery::pages(roster);
                OfficePage::OneAway(step(page, pages, next))
            }
            OfficePage::Memorial(page) => {
                let pages = c.memorial().count().div_ceil(hud::MEMORIAL_PAGE);
                OfficePage::Memorial(step(page, pages, next))
            }
            OfficePage::History(id, page) => {
                let pages = c.history(id).count().div_ceil(hud::HISTORY_PAGE);
                OfficePage::History(id, step(page, pages, next))
            }
            OfficePage::Catalogue(topic) => {
                let topic = hud::adjacent_topic(c, topic, next);
                self.city.open_page(topic);
                OfficePage::Catalogue(topic)
            }
            OfficePage::Person(id) => hud::adjacent_file(c, id, next),
            // The roster, the knacks, the talents and the memorial read as one file.
            OfficePage::Knacks if next => OfficePage::Fieldwork,
            OfficePage::Fieldwork if next => OfficePage::Streetcraft,
            OfficePage::Fieldwork => OfficePage::Knacks,
            OfficePage::Streetcraft if next => OfficePage::Talents(0),
            OfficePage::Streetcraft => OfficePage::Fieldwork,
            OfficePage::Talents(i) if next => {
                if i + 1 < 4 + roster.members().len().max(1) {
                    OfficePage::Talents(i + 1)
                } else if roster.losses() > 0 {
                    OfficePage::Memorial(0)
                } else {
                    OfficePage::Talents(i)
                }
            }
            OfficePage::Talents(0) => OfficePage::Streetcraft,
            OfficePage::Talents(i) => OfficePage::Talents(i - 1),
            OfficePage::Roster if !next => {
                let candidate = roster.candidate(c.day());
                candidate
                    .or_else(|| roster.members().first().map(|m| m.soldier))
                    .map_or(OfficePage::Roster, |s| OfficePage::Person(s.id))
            }
            _ if next => OfficePage::Knacks,
            _ => OfficePage::Roster,
        };
    }
}
