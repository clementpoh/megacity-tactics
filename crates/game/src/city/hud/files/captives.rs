//! One captive to a page, with every choice open for it and what each would change.
use super::*;
use crate::results::kind_name;
use sim::{
    battle::UnitKind,
    city::{
        CityError, Fate, HELD_EXPOSURE, HELD_SPREAD, Held, LiveFinding, QUESTION_DAYS, Research,
        STUDY_EXPOSURE, Source, Statement, StatementUse,
    },
    grid::FactionId,
    heat::DistrictId,
    projects::Project,
};

/// Research that keeping this captive opens. A person opens none.
fn keep_opens(held: Held) -> Option<String> {
    if let Some(project) = Project::study_of(held.kind) {
        return Some(format!(
            "Keeping them opens {}.",
            super::research::name(project)
        ));
    }
    match LiveFinding::of(held.kind) {
        Some(LiveFinding::Stoker) => Some("Keeping them opens the heat study.".into()),
        Some(LiveFinding::Vatborn) => Some("Keeping them opens the maker's study.".into()),
        Some(LiveFinding::Window | LiveFinding::Silt) | None => None,
    }
    .filter(|_| !matches!(held.kind, UnitKind::Standard))
}

impl Layout {
    pub(in crate::city::hud) fn captives(
        &self,
        commands: &mut Commands,
        c: &Campaign,
        names: &FactionNames,
        index: usize,
    ) {
        let all = c.captives();
        let index = index.min(all.len().saturating_sub(1));
        let (used, places) = c.containment();
        self.sheet(commands, |p| {
            let heading = format!("CAPTIVES    /    {} of {}", index + 1, all.len());
            self.tally(p, Symbol::Restrained, heading, 18., GREEN, true);
            p.spawn(self.label(
                format!(
                    "Day {}    ·    {} funds    ·    Places: {used} needed, {places} available",
                    c.day(),
                    c.funding()
                ),
                15.,
                INK,
                true,
            ));
            if used > places {
                let warning = if places == 0 {
                    "There is nowhere to hold captives until Containment is restored. Decide before the day can go on."
                } else {
                    "There are not enough places. Decide on someone before the day can go on."
                };
                p.spawn(self.label(warning, 14., SEAL, true));
            }
            rule(p);
            if let Some(&held) = all.get(index) {
                self.captive(p, c, names, held);
            }
            p.spawn(row(6.)).with_children(|p| {
                if all.len() > 1 {
                    self.button(p, Action::Previous, "Previous");
                    self.button(p, Action::Next, "Next");
                }
                self.button(p, Action::Back, "Ledger");
            });
        });
    }

    fn captive(
        &self,
        p: &mut ChildSpawnerCommands,
        c: &Campaign,
        names: &FactionNames,
        held: Held,
    ) {
        let horror = held.kind.is_horror();
        p.spawn(row(10.)).with_children(|p| {
            if let Some(crew) = held.crew {
                self.mark(p, Mark::Patch(crew), 40., WHITE);
            }
            if let Some(mark) = owner(c, held).and_then(Mark::of) {
                self.mark(p, mark, 40., WHITE);
            }
            p.spawn(column(2.)).with_children(|p| {
                p.spawn(self.label(title(held), 22., INK, true));
                p.spawn(self.label(origin(c, names, held), 15., INK, false));
            });
        });
        let keeping = match (horror, used_places(held)) {
            (true, places) => format!(
                "If kept: {places}. Each day +{HELD_SPREAD} spread in {}. Lab exposure +{HELD_EXPOSURE}.",
                ward(c, held.district)
            ),
            (false, places) => format!("If kept: {places}. No other cost."),
        };
        p.spawn(self.label(keeping, 15., GREEN, true));
        if let Some(opens) = keep_opens(held) {
            p.spawn(self.label(opens, 15., GREEN, false));
        }
        self.questions(p, c, names, held);
        rule(p);
        for fate in c.fates(held.id) {
            let mark = match fate {
                Fate::Ransom if held.crew.is_some() => held.crew.map(Mark::Patch),
                Fate::Return | Fate::Ransom => owner(c, held).and_then(Mark::of),
                Fate::Sell(buyer) => Mark::of(buyer),
                Fate::PutDown => None,
            };
            let mut warnings = Vec::new();
            if loses_study(c, held, fate) {
                warnings.push("Ends the unfinished study");
            }
            if c.questioning(held.id).is_some() {
                warnings.push("Ends it before we learn anything");
            }
            self.alternative(
                p,
                Action::Settle(held.id, fate),
                choice(names, held, fate),
                mark,
                &outcome(c, names, held, fate),
                &warnings,
            );
        }
        rule(p);
        let (used, places) = c.containment();
        p.spawn(self.label(
            if used > places {
                "Every choice is final."
            } else {
                "Do nothing to keep them. Any other choice is final."
            },
            14.,
            INK,
            false,
        ));
    }

    /// A choice on the left, and on the right what it would change.
    pub(super) fn alternative(
        &self,
        p: &mut ChildSpawnerCommands,
        action: Action,
        label: String,
        mark: Option<Mark>,
        effects: &[String],
        warnings: &[&str],
    ) {
        p.spawn(row(12.)).with_children(|p| {
            p.spawn(Node {
                width: percent(42),
                flex_shrink: 0.,
                ..row(0.)
            })
            .with_children(|p| self.choice(p, action, label, mark));
            p.spawn(Node {
                flex_shrink: 1.,
                ..column(1.)
            })
            .with_children(|p| {
                for line in effects {
                    p.spawn(self.label(line.clone(), 14., INK, false));
                }
                for line in warnings {
                    p.spawn(self.label(*line, 14., SEAL, true));
                }
            });
        });
    }

    /// Asking a person, or watching a creature, while it is still here.
    fn questions(
        &self,
        p: &mut ChildSpawnerCommands,
        c: &Campaign,
        names: &FactionNames,
        held: Held,
    ) {
        let horror = held.kind.is_horror();
        if let Some(days) = c.questioning(held.id) {
            let doing = if horror {
                "Watching it"
            } else {
                "Asking who hired them"
            };
            let line = format!("{doing} · {} left. Keep them until then.", days_text(days));
            p.spawn(self.label(line, 14., GREEN, true));
            return;
        }
        let finding = LiveFinding::of(held.kind);
        match c.can_question(held.id) {
            Err(CityError::NothingToLearn) => {
                let known = match finding {
                    Some(f) if c.learned(f) => live_finding(f),
                    Some(_) => "We are already watching another of its kind.",
                    None if horror => "Watching it alive would teach us nothing more.",
                    None if held.talked => "They have told us who hired them.",
                    None => "Someone else from this raid is telling us who hired them.",
                };
                p.spawn(self.label(known, 14., INK, false));
            }
            answer => {
                let label = if horror {
                    "Watch it alive"
                } else {
                    "Ask who hired them"
                };
                let gives = match (finding, owner(c, held)) {
                    (Some(f), _) => promise(f).into(),
                    (None, None) if held.crew.is_some() => format!(
                        "A statement naming who paid, which {} would like to see",
                        names.name(held.host)
                    ),
                    (None, Some(owner)) => format!(
                        "A statement against {}, which {} would like to see",
                        names.name(owner),
                        names.name(held.host)
                    ),
                    (None, None) => String::new(),
                };
                let mut effects = vec![gives, days_text(QUESTION_DAYS)];
                if horror {
                    effects[1] = format!(
                        "{} funds  ·  {}  ·  +{} spread in {}  ·  Lab exposure +{STUDY_EXPOSURE}",
                        Campaign::question_cost(held),
                        days_text(QUESTION_DAYS),
                        c.study_spread(),
                        ward(c, held.district)
                    );
                }
                match answer {
                    Ok(()) => {
                        self.alternative(
                            p,
                            Action::Question(held.id),
                            label.into(),
                            None,
                            &effects,
                            &[],
                        );
                    }
                    Err(refusal) => {
                        let line = format!("{label}: {}", explain(refusal));
                        p.spawn(self.label(line, 14., SEAL, false));
                    }
                }
            }
        }
    }

    /// One statement to a page: who it is against, and who could be shown it.
    pub(in crate::city::hud) fn statements(
        &self,
        commands: &mut Commands,
        c: &Campaign,
        names: &FactionNames,
        index: usize,
    ) {
        let all = c.statements();
        let index = index.min(all.len().saturating_sub(1));
        self.sheet(commands, |p| {
            let heading = format!("STATEMENTS    /    {} of {}", index + 1, all.len());
            self.tally(p, Symbol::Witness, heading, 18., GREEN, true);
            p.spawn(self.label(
                format!("Day {}    ·    {} funds", c.day(), c.funding()),
                15.,
                INK,
                true,
            ));
            rule(p);
            if let Some(&statement) = all.get(index) {
                self.statement(p, c, names, statement);
            }
            p.spawn(row(6.)).with_children(|p| {
                if all.len() > 1 {
                    self.button(p, Action::Previous, "Previous");
                    self.button(p, Action::Next, "Next");
                }
                self.button(p, Action::Back, "Ledger");
            });
        });
    }

    fn statement(
        &self,
        p: &mut ChildSpawnerCommands,
        c: &Campaign,
        names: &FactionNames,
        statement: Statement,
    ) {
        let accused = names.name(statement.accused);
        let recipient = names.name(statement.recipient);
        let place = ward(c, statement.district);
        let (title, detail) = if statement.horror {
            (
                format!("{accused} grew a Vatborn"),
                format!(
                    "Our notes from watching one caught in {place}. {recipient} would like to see them."
                ),
            )
        } else if statement.source == Source::Papers {
            (
                format!("{accused} hired gunmen"),
                format!("Papers we took in {place} show payments for work against {recipient}."),
            )
        } else {
            (
                match statement.crew {
                    Some(crew) => format!("{accused} hired {}", crew.name()),
                    None => format!("{accused} hired gunmen"),
                },
                format!("A captive says they were paid to raid {recipient} in {place}."),
            )
        };
        p.spawn(row(10.)).with_children(|p| {
            if let Some(mark) = Mark::of(statement.accused) {
                self.mark(p, mark, 40., WHITE);
            }
            if let Some(crew) = statement.crew {
                self.mark(p, Mark::Patch(crew), 40., WHITE);
            }
            p.spawn(column(2.)).with_children(|p| {
                p.spawn(self.label(title, 22., INK, true));
                p.spawn(self.label(detail, 15., INK, false));
            });
        });
        rule(p);
        let uses = c.statement_uses(statement.id);
        for &how in &uses {
            let (label, who) = match how {
                StatementUse::Share => (format!("Show {recipient}"), statement.recipient),
                StatementUse::Silence => (format!("Sell it to {accused}"), statement.accused),
            };
            let mut after = c.clone();
            if after.use_statement(statement.id, how).is_err() {
                continue;
            }
            let parties = [statement.recipient, statement.accused];
            let effects = changes(c, &after, names, &parties);
            let action = Action::UseStatement(statement.id, how);
            self.alternative(p, action, label, Mark::of(who), &paired(&effects), &[]);
        }
        if !uses.contains(&StatementUse::Silence) {
            let line = format!("{accused} will not deal with us, so it will not buy this back.");
            p.spawn(self.label(line, 14., INK, false));
        }
        rule(p);
        p.spawn(self.label(
            "Do nothing to hold on to it. It can be used once.",
            14.,
            INK,
            false,
        ));
    }
}

/// What a finished finding does for the squad and the Bureau. It says what the creature
/// does and never what it is (ADR 0051).
pub(in crate::city) fn live_finding(finding: LiveFinding) -> &'static str {
    match finding {
        LiveFinding::Window => {
            "Windows turn to face one another through walls. Every open case now says how many are there."
        }
        LiveFinding::Silt => {
            "Silt stir the water in a pattern our gauges can read. Every open case now says how many are there."
        }
        LiveFinding::Stoker => {
            "Its heat rises and falls with the city’s power draw, hour for hour. Nobody can say why."
        }
        LiveFinding::Vatborn => {
            "It answers to a House Amarant ward bell. We have a statement against them. Open Statements at HQ."
        }
    }
}

fn promise(finding: LiveFinding) -> &'static str {
    match finding {
        LiveFinding::Window => "Every open case will say how many Windows are there",
        LiveFinding::Silt => "Every open case will say how many Silt are there",
        LiveFinding::Stoker => "What its heat follows",
        LiveFinding::Vatborn => "Proof of who grew it, which the Senate would like to see",
    }
}

/// What a finding shows about one open case.
pub(super) fn case_sign(finding: LiveFinding, count: usize) -> (Symbol, String) {
    let (symbol, one, many) = match finding {
        LiveFinding::Silt => (Symbol::Silt, "Silt", "Silt"),
        LiveFinding::Stoker => (Symbol::Stoker, "Stoker", "Stokers"),
        LiveFinding::Vatborn => (Symbol::Vatborn, "Vatborn", "Vatborn"),
        LiveFinding::Window => (Symbol::Window, "Window", "Windows"),
    };
    let sign = match count {
        0 => format!("No {many} here"),
        1 => format!("1 {one} here"),
        n => format!("{n} {many} here"),
    };
    (symbol, sign)
}

fn used_places(held: Held) -> &'static str {
    if held.places() > 1 {
        "takes two places"
    } else {
        "takes one place"
    }
}

pub(super) fn ward(c: &Campaign, id: DistrictId) -> &str {
    c.district(id).map_or("an unknown district", |d| d.name)
}

/// Whose captive this is, as far as the Bureau knows.
fn owner(c: &Campaign, held: Held) -> Option<FactionId> {
    held.owner.filter(|_| c.client_known(held))
}

fn title(held: Held) -> &'static str {
    held.crew
        .map_or_else(|| kind_name(held.kind), |crew| crew.member())
}

fn origin(c: &Campaign, names: &FactionNames, held: Held) -> String {
    let place = ward(c, held.district);
    match owner(c, held) {
        None if held.crew.is_some() => format!(
            "Taken in {place}. Hired to work against {}. We do not know who paid.",
            names.name(held.host)
        ),
        Some(owner) if held.kind.is_horror() => {
            format!("Taken in {place}. {} claims it.", names.name(owner))
        }
        Some(owner) => format!(
            "Taken in {place}. Hired by {} to work against {}.",
            names.name(owner),
            names.name(held.host)
        ),
        None => format!("Taken in {place}. It belongs to nobody."),
    }
}

fn choice(names: &FactionNames, held: Held, fate: Fate) -> String {
    let owner = || held.owner.map_or_else(String::new, |f| names.name(f));
    match fate {
        Fate::Return => format!("Return to {}", owner()),
        Fate::Ransom => match held.crew {
            Some(crew) => format!("Ransom to {}", crew.name()),
            None => format!("Ransom to {}", owner()),
        },
        Fate::Sell(buyer) => format!("Sell to {}", names.name(buyer)),
        Fate::PutDown => "Put it down".into(),
    }
}

/// What changes, read from a copy of the campaign that has already made the choice.
fn outcome(c: &Campaign, names: &FactionNames, held: Held, fate: Fate) -> Vec<String> {
    let mut after = c.clone();
    if after.settle_captive(held.id, fate).is_err() {
        return Vec::new();
    }
    let known = owner(c, held);
    let mut parts = changes(c, &after, names, known.as_slice());
    // Say what it costs without saying with whom.
    if known.is_none()
        && let Some(client) = held.owner
    {
        let change = after.standing(client) - c.standing(client);
        if change != 0 {
            parts.push(format!("{} standing with whoever paid", signed(change)));
        }
    }
    if fate == Fate::PutDown {
        let body = if held.sample {
            "Frees its place. The body stays for the study"
        } else {
            "Frees its place"
        };
        parts.push(body.into());
    }
    paired(&parts)
}

/// Two effects to a line keep the choices readable side by side.
pub(super) fn paired(parts: &[String]) -> Vec<String> {
    parts.chunks(2).map(|pair| pair.join("  ·  ")).collect()
}

/// The difference between two campaigns, for the factions named.
pub(super) fn changes(
    c: &Campaign,
    after: &Campaign,
    names: &FactionNames,
    parties: &[FactionId],
) -> Vec<String> {
    let mut parts = Vec::new();
    let funds = after.funding() - c.funding();
    if funds != 0 {
        parts.push(format!("{} funds", signed(funds)));
    }
    for &party in parties {
        let (old, new) = (c.standing(party), after.standing(party));
        if old != new {
            parts.push(format!(
                "{} standing {} → {}",
                names.name(party),
                signed(old),
                signed(new)
            ));
        }
    }
    if after.secrecy() != c.secrecy() {
        parts.push(format!("Secrecy {} → {}", c.secrecy(), after.secrecy()));
    }
    for d in c.districts() {
        let (old, new) = (c.conditions(d.id).spread, after.conditions(d.id).spread);
        if old != new {
            parts.push(format!("{} spread {old} → {new}", d.name));
        }
    }
    parts
}

fn loses_study(c: &Campaign, held: Held, fate: Fate) -> bool {
    use sim::{city::ProjectStatus, projects::Project};
    let mut after = c.clone();
    let studies = |c: &Campaign| {
        let files = [c.vatborn_research(), c.heat_research()];
        let unopened = files.iter().filter(|r| **r == Research::Missing).count();
        let hidden = Project::ALL.into_iter().filter(|&p| {
            p.track() == sim::projects::Track::Unknown && c.project(p) == ProjectStatus::Hidden
        });
        unopened + hidden.count()
    };
    after.settle_captive(held.id, fate).is_ok() && studies(&after) > studies(c)
}
