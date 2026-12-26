//! Where the Bureau stands with each faction (ADR 0057): what a friend gives, what they ask
//! for, and the alliance and its favour. Their letters are here too.
use super::captives::{changes, paired};
use super::*;
use crate::saves::Pact;
use sim::city::{
    ALLIED, ALLY_DISCOUNT, Aid, Broken, CityError, CityEvent, DRY_DAYS, Errand as Wish, FRIENDLY,
    Favour, IGNORED_STANDING, LEAVING_STANDING, LOST_LOAN_STANDING, LOST_VATBORN_STANDING, Parting,
    REFUSED_STANDING, REQUEST_DAYS, RIVAL_LIMIT, Request, Tip, rivals,
};
use sim::equipment::Item;
use sim::factions::TEAMS;
use sim::grid::FactionId;
use sim::heat::DistrictId;
use sim::makers::SECRET_PRICE;
use sim::prototype_map::BIOTECH_HOUSE;
use sim::sites::{CAISSON, PAX, RESERVE, SENATE, SKYWARD};

/// What the ledger button says, or `None` while no faction has anything to discuss.
pub(super) fn notice(c: &Campaign) -> Option<String> {
    match (c.requests().count(), c.allies().count()) {
        (0, 0) => None,
        (0, 1) => Some("Factions · 1 ally".into()),
        (0, n) => Some(format!("Factions · {n} allies")),
        (1, _) => Some("Factions · 1 request".into()),
        (n, _) => Some(format!("Factions · {n} requests")),
    }
}

/// The page to open: whoever is waiting for an answer, then an ally, then the best friend.
pub(in crate::city) fn opening(c: &Campaign) -> OfficePage {
    let best = TEAMS.into_iter().max_by_key(|&f| {
        let waiting = c.request(f).is_some();
        (waiting, c.is_ally(f), c.standing(f))
    });
    OfficePage::Factions(best.unwrap_or(SENATE))
}

pub(in crate::city) fn adjacent(faction: FactionId, next: bool) -> OfficePage {
    let at = TEAMS.iter().position(|&f| f == faction).unwrap_or(0);
    let step = if next { 1 } else { TEAMS.len() - 1 };
    OfficePage::Factions(TEAMS[(at + step) % TEAMS.len()])
}

fn listed(names: &FactionNames, factions: impl Iterator<Item = FactionId>) -> String {
    let all: Vec<_> = factions.map(|f| names.name(f)).collect();
    match all.as_slice() {
        [] => String::new(),
        [one] => one.clone(),
        [most @ .., last] => format!("{} and {last}", most.join(", ")),
    }
}

/// Who is speaking: the Bureau on its own pages, or a faction in a letter to it.
#[derive(Clone, Copy)]
enum Voice {
    Bureau,
    Faction,
}

impl Voice {
    fn pick<'a>(self, bureau: &'a str, faction: &'a str) -> &'a str {
        match self {
            Self::Bureau => bureau,
            Self::Faction => faction,
        }
    }
}

/// What a request comes down to.
fn wish(c: &Campaign, names: &FactionNames, request: Request, by: Voice) -> String {
    let our = by.pick("our", "your");
    match request.errand {
        Wish::TakeCase(at) => format!("Answer the case at {} before any other", at.title()),
        Wish::LeaveCase { location, rival } => format!(
            "Leave the case at {} to {}",
            location.title(),
            names.name(rival)
        ),
        Wish::File(_) => format!(
            "File {our} next witness testimony with {}",
            by.pick(names.name(request.from).as_str(), "us")
        ),
        Wish::Give(finding) => format!(
            "Hand over {our} findings on {} for nothing",
            sharing::name(finding).to_lowercase()
        ),
        Wish::HandOver(id) => {
            let held = c.captives().iter().find(|held| held.id == id);
            let what = held.map_or("captive", |held| crate::results::kind_name(held.kind));
            format!("Hand over the {what} {} are holding", by.pick("we", "you"))
        }
    }
}

/// What doing it costs, read from a copy of the campaign where that is possible.
fn price(c: &Campaign, names: &FactionNames, request: Request) -> Vec<String> {
    match request.errand {
        Wish::TakeCase(_) => vec!["Our other cases have to wait".into()],
        Wish::LeaveCase { rival, .. } => vec![format!(
            "{} standing {}  ·  Spread +{}",
            names.name(rival),
            signed(IGNORED_STANDING),
            sim::pressure::IGNORED_SPREAD
        )],
        Wish::File(_) => vec!["It counts only if we have a witness".into()],
        Wish::Give(_) | Wish::HandOver(_) => {
            let mut after = c.clone();
            if after.grant_request(request.from).is_err() {
                return Vec::new();
            }
            paired(&changes(c, &after, names, &TEAMS))
        }
    }
}

/// What an ally gives, apart from its favour.
fn ally_terms(faction: FactionId, by: Voice) -> String {
    use sim::prototype_map::WATER_MONOPOLY;
    let (its, title) = (by.pick("its", "our"), by.pick("Its", "Our"));
    let (ours, our) = (by.pick("ours", "yours"), by.pick("our", "your"));
    let off = |what: &str| format!("{ALLY_DISCOUNT}% off {what}");
    match faction {
        SENATE => format!(
            "The University takes a day off {our} own work, with {}.",
            off(&format!("{its} annex"))
        ),
        RESERVE => format!(
            "{}. {title} rifle licence is free and {ours} for good.",
            off("everything from Greaves Ordnance")
        ),
        PAX => format!(
            "{}. {title} pistol and carbine licences are free and {ours} for good.",
            off(&format!("{its} gear"))
        ),
        CAISSON => format!(
            "{}. {title} plate licence is free and {ours} for good.",
            off(&format!("{its} gear and workshop"))
        ),
        BIOTECH_HOUSE => format!(
            "{}. {title} field stim licence is free and {ours} for good.",
            off(&format!("{its} gear and clinic"))
        ),
        SKYWARD => format!(
            "{}. {title} watchers’ notes halve the cost of creature studies and spare the laboratory.",
            off(&format!("{its} gear"))
        ),
        WATER_MONOPOLY => format!("{}, sealed suit included.", off(&format!("{its} gear"))),
        _ => format!("{}.", off(&format!("{its} gear"))),
    }
}

pub(in crate::city) fn favour_name(favour: Favour) -> &'static str {
    match favour {
        Favour::LiftInquiry => "Lift an inquiry",
        Favour::Officers => "Send officers",
        Favour::GasLeak => "Call a gas leak",
        Favour::ShutWater => "Shut off the water",
        Favour::LendCrew => "Lend a crew",
        Favour::PrivateWard => "Open the private ward",
        Favour::BuryStory => "Bury a story",
        Favour::NameHidden => "Name the hidden",
        Favour::SettleBill => "Settle a bill",
    }
}

fn favour_does(favour: Favour) -> String {
    match favour {
        Favour::LiftInquiry => "A district that is closed to us reopens today".into(),
        Favour::Officers => "Two armed officers hold an exit in one case".into(),
        Favour::GasLeak => {
            "Bystanders are sent home before we arrive. Anyone the case is about stays".into()
        }
        Favour::ShutWater => {
            format!("No flooding and no Silt in one district for {DRY_DAYS} days")
        }
        Favour::LendCrew => "The work under way at HQ is finished overnight".into(),
        Favour::PrivateWard => "Every wounded agent is fit for duty tomorrow".into(),
        Favour::BuryStory => {
            "The next report with witnesses costs no money and no secrecy for them".into()
        }
        Favour::NameHidden => "Every Window in one case is marked before we go in".into(),
        Favour::SettleBill => {
            "It pays every damage claim from the next mission that has any".into()
        }
    }
}

/// Why a favour cannot be called in today.
fn no_use(favour: Favour) -> &'static str {
    match favour {
        Favour::LiftInquiry => "No district is closed to us.",
        Favour::ShutWater => "The water is off everywhere already.",
        Favour::LendCrew => "No work is under way at HQ.",
        Favour::PrivateWard => "No agent is recovering.",
        _ => "None of today’s cases can use it.",
    }
}

/// What allies have arranged for a case, in the order the squad will notice it.
pub(super) fn arranged(aid: Aid) -> Vec<&'static str> {
    [
        (aid.officers, "Two Pax officers will hold an exit"),
        (aid.emptied, "A gas leak has sent the bystanders home"),
        (aid.marked, "Skyward has marked every Window"),
        (aid.dry, "The water is off. No flooding and no Silt"),
        (aid.vatborn, "Amarant’s Vatborn will fight beside the squad"),
    ]
    .into_iter()
    .filter_map(|(given, line)| given.then_some(line))
    .collect()
}

/// What breaking or refusing a request costs.
fn refusal(request: Request) -> String {
    if request.seals {
        format!("Costs nothing. They ask again in {REQUEST_DAYS} days")
    } else {
        format!("Standing {}", signed(REFUSED_STANDING))
    }
}

/// What the map and the correspondence list say.
pub(in crate::city) fn news(
    event: &CityEvent,
    c: &Campaign,
    names: &FactionNames,
) -> Option<String> {
    Some(match *event {
        CityEvent::TipOff { from, tip } => {
            let what = match tip {
                Tip::Case { district, task } => format!(
                    "Tomorrow’s new case is in {}: {}",
                    captives::ward(c, district),
                    task.name().to_lowercase()
                ),
                Tip::Raid(target) => {
                    format!("Raiders come in two days for {}", raid::wanted(c, target))
                }
            };
            format!("A tip from {}. {what}.", names.name(from))
        }
        CityEvent::RequestMade(request) => {
            let why = if request.seals {
                "would be our ally"
            } else {
                "wants its favour paid back"
            };
            format!(
                "{} {why}. {} by day {}.",
                names.name(request.from),
                wish(c, names, request, Voice::Bureau),
                request.until
            )
        }
        CityEvent::RequestDone(faction) => {
            format!("We are even with {}.", names.name(faction))
        }
        CityEvent::RequestBroken {
            faction,
            how,
            standing,
        } => {
            let name = names.name(faction);
            let what = match how {
                Broken::TurnedDown => format!("We turned {name} down."),
                Broken::Missed => format!("We did not do what {name} asked."),
            };
            if standing == 0 {
                format!("{what} It may ask again.")
            } else {
                format!("{what} Standing {}.", signed(standing))
            }
        }
        CityEvent::RequestWithdrawn(faction) => {
            format!("{} has dropped its request.", names.name(faction))
        }
        CityEvent::AllianceMade(faction) => format!("{} is now our ally.", names.name(faction)),
        CityEvent::AllianceEnded { ally, how } => {
            let why = match how {
                Parting::Cooled => "Relations have cooled",
                Parting::Raided => "We raided it",
                Parting::Left => "We walked away",
            };
            format!("{} is no longer our ally. {why}.", names.name(ally))
        }
        CityEvent::LoanLost { item, standing } => format!(
            "{} did not come back. Standing {}.",
            lent_name(item),
            signed(standing)
        ),
        CityEvent::VatbornLost { standing } => format!(
            "Amarant’s Vatborn was killed. Standing {}.",
            signed(standing)
        ),
        CityEvent::LoanReturned(item) => {
            format!("{} has gone back to its owner.", lent_name(item))
        }
        CityEvent::FavourUsed { favour, saved } => {
            let who = names.name(favour.giver());
            let did = if favour == Favour::BuryStory {
                "buried the story"
            } else {
                "settled the bill"
            };
            if saved > 0 {
                format!("{who} {did} and saved us {saved} funds.")
            } else {
                format!("{who} {did}.")
            }
        }
        _ => return None,
    })
}

/// Who owns a piece of secret technology.
pub(super) fn lender(item: Item) -> Option<FactionId> {
    sim::makers::maker(item)?.faction()
}

/// "The Pax crowd stunner".
fn lent_name(item: Item) -> String {
    let made = crate::symbols::made_name(item, sim::makers::maker(item));
    format!("The {made}")
}

/// The secret technology that `faction` lends to its allies.
fn secret(faction: FactionId) -> Option<Item> {
    Item::all().find(|&item| item.is_secret() && lender(item) == Some(faction))
}

/// The letter itself, where it says more than the headline.
pub(super) fn letter(event: &CityEvent, c: &Campaign, names: &FactionNames) -> Option<String> {
    let feud = |ally| listed(names, rivals(ally));
    Some(match *event {
        CityEvent::TipOff { from, tip } => {
            let name = names.name(from);
            match tip {
                Tip::Case { district, task } => format!(
                    "Someone at {name} rang our night desk. A new case will come in from {} tomorrow. It will be marked {}. Keep a rested squad for it if you can.",
                    captives::ward(c, district),
                    task.name(),
                ),
                Tip::Raid(target) => format!(
                    "Someone at {name} rang our night desk. Raiders will be at our office the day after tomorrow for {}. That is a day more than we would have had. {}",
                    raid::wanted(c, target),
                    raid::way_out(target)
                ),
            }
        }
        CityEvent::RequestMade(request) if request.seals => format!(
            "We think well of the Bureau, and would like to stand beside it. First, one thing. {} by day {}. Do it and we are allies. While we are, {} will never think better of you than {}. Declining costs you nothing. Open Factions at HQ to answer.",
            wish(c, names, request, Voice::Faction),
            request.until,
            feud(request.from),
            signed(RIVAL_LIMIT)
        ),
        CityEvent::RequestMade(request) => format!(
            "We did you a favour, and now we need one. {} by day {}. If you refuse or forget, our standing changes by {}. Open Factions at HQ to answer.",
            wish(c, names, request, Voice::Faction),
            request.until,
            signed(REFUSED_STANDING)
        ),
        CityEvent::RequestDone(_) => {
            "That settles it. You may call on us again when you need to.".into()
        }
        CityEvent::RequestWithdrawn(_) => {
            "Circumstances have changed. Please disregard our request. You owe us nothing for it."
                .into()
        }
        CityEvent::AllianceMade(faction) => {
            let favour = Favour::of(faction).map_or_else(String::new, |favour| {
                format!(
                    " When you need it, ask us to {}.",
                    favour_name(favour).to_lowercase()
                )
            });
            let lent = if faction == BIOTECH_HOUSE {
                format!(
                    " For {SECRET_PRICE} funds a mission we will also lend you something we grew. It does not talk, and neither should you."
                )
            } else {
                String::new()
            };
            let shown = secret(faction).map_or_else(String::new, |item| {
                format!(
                    " For {SECRET_PRICE} funds we will also lend you a {}. You have never heard of it.",
                    crate::symbols::item_name(item).to_lowercase()
                )
            });
            format!(
                "The papers are signed and we are allies. {}{favour}{shown}{lent} {} will have heard by now, and will keep a distance.",
                ally_terms(faction, Voice::Faction),
                feud(faction)
            )
        }
        CityEvent::LoanLost { standing, .. } => format!(
            "We lent you something that does not exist, and now somebody else has it. Our standing changes by {}. You may borrow another at the same price. Take better care of it.",
            signed(standing)
        ),
        CityEvent::VatbornLost { standing } => format!(
            "What we lent you is dead. Our standing changes by {}. We have collected what was left, and there was never anything to collect.",
            signed(standing)
        ),
        CityEvent::LoanReturned(item) => format!(
            "{} was collected this morning by two people who did not give their names. There is no receipt, and we have been asked not to write one.",
            lent_name(item)
        ),
        CityEvent::AllianceEnded { how, .. } => {
            let why = match how {
                Parting::Cooled => "We no longer recognise the Bureau we signed with.",
                Parting::Raided => {
                    "Your people broke into our building with our signature on file."
                }
                Parting::Left => "We have received your notice.",
            };
            format!(
                "{why} The alliance is over. You may keep any licence we gave you. Our prices go back to what they were."
            )
        }
        _ => return None,
    })
}

impl Layout {
    pub(in crate::city::hud) fn factions(
        &self,
        commands: &mut Commands,
        city: &CityLayer,
        names: &FactionNames,
        shown: FactionId,
    ) {
        let c = &city.campaign;
        self.wide_sheet(commands, 940., |p| {
            p.spawn(Node {
                justify_content: JustifyContent::SpaceBetween,
                ..row(8.)
            })
            .with_children(|p| {
                let title = format!("FACTIONS    /    Day {}", c.day());
                p.spawn(self.label(title, 16., GREEN, true));
                p.spawn(row(6.)).with_children(|p| {
                    self.button(p, Action::Mail, "Mail");
                    self.button(p, Action::Back, "Ledger");
                });
            });
            rule(p);
            p.spawn(Node {
                align_items: AlignItems::FlexStart,
                ..row(if self.small { 10. } else { 20. })
            })
            .with_children(|p| {
                p.spawn(Node {
                    flex_shrink: 0.,
                    width: px(if self.small { 232. } else { 300. }),
                    ..column(if self.small { 3. } else { 5. })
                })
                .with_children(|p| {
                    for faction in TEAMS {
                        self.faction_row(p, c, names, faction, faction == shown);
                    }
                });
                p.spawn(Node {
                    flex_grow: 1.,
                    flex_basis: px(0),
                    ..column(if self.small { 3. } else { 7. })
                })
                .with_children(|p| {
                    self.faction(p, c, names, shown);
                    if let Some(refusal) = city.refusal {
                        p.spawn(self.label(explain(refusal), 14., SEAL, true));
                    }
                });
            });
        });
    }

    fn faction_row(
        &self,
        p: &mut ChildSpawnerCommands,
        c: &Campaign,
        names: &FactionNames,
        faction: FactionId,
        shown: bool,
    ) {
        let standing = signed(c.standing(faction));
        let (note, tint) = if c.request(faction).is_some() {
            ("Asks", SEAL)
        } else {
            match relationship(c, faction) {
                "Neutral" => ("", INK),
                "Hostile" => ("Hostile", SEAL),
                state => (state, GREEN),
            }
        };
        p.spawn(Node {
            justify_content: JustifyContent::SpaceBetween,
            ..row(6.)
        })
        .with_children(|p| {
            let (width, height) = if self.small { (156., 26.) } else { (220., 38.) };
            p.spawn(Node {
                width: px(width),
                min_height: px(height),
                justify_content: JustifyContent::Center,
                ..column(0.)
            })
            .with_children(|p| {
                let name = names.name(faction);
                if shown {
                    self.noted(p, Mark::of(faction), name, 15., INK, true);
                } else {
                    self.choice(p, Action::Faction(faction), name, Mark::of(faction));
                }
            });
            let line = format!("{note} {standing}");
            p.spawn(self.label(line.trim_start(), 14., tint, true));
        });
    }

    fn faction(
        &self,
        p: &mut ChildSpawnerCommands,
        c: &Campaign,
        names: &FactionNames,
        faction: FactionId,
    ) {
        let ally = c.is_ally(faction);
        p.spawn(row(12.)).with_children(|p| {
            if let Some(crest) = Mark::of(faction) {
                self.mark(p, crest, if self.small { 32. } else { 44. }, WHITE);
            }
            p.spawn(column(1.)).with_children(|p| {
                p.spawn(self.label(names.name(faction), 22., INK, true));
                let state = relationship(c, faction);
                let line = format!("{state}   ·   Standing {}", signed(c.standing(faction)));
                p.spawn(self.label(line, 15., GREEN, true));
            });
        });
        let heading = |p: &mut ChildSpawnerCommands, text: &str| {
            rule(p);
            p.spawn(self.label(text, 14., SEAL, true));
        };
        if let Some(request) = c.request(faction) {
            heading(
                p,
                if request.seals {
                    "THEY WOULD BE OUR ALLY"
                } else {
                    "THEY WANT THE FAVOUR PAID BACK"
                },
            );
            self.request(p, c, names, request);
        }
        if ally {
            heading(p, "OUR ALLY");
            p.spawn(self.label(ally_terms(faction, Voice::Bureau), 15., INK, false));
            if let Some(item) = secret(faction) {
                heading(p, "BETWEEN US ONLY");
                let state = if c.on_loan(item) {
                    "On loan to us now".to_owned()
                } else {
                    format!("{SECRET_PRICE} funds to borrow it, on an agent’s Equipment page")
                };
                let line = format!(
                    "{} · {}\n{state}. It goes back if the alliance ends, and losing it costs {} standing.",
                    crate::symbols::item_name(item),
                    super::loadout::effect(c, item),
                    LOST_LOAN_STANDING.unsigned_abs()
                );
                p.spawn(self.label(line, 15., INK, false));
            }
            if faction == BIOTECH_HOUSE {
                heading(p, "BETWEEN US ONLY");
                self.vatborn(p, c);
            }
        } else {
            heading(p, &format!("FRIENDS, FROM {}", signed(FRIENDLY)));
            p.spawn(self.label(research::friend_terms(faction), 15., INK, false));
            heading(p, &format!("ALLIES, FROM {} WHEN THEY ASK", signed(ALLIED)));
            p.spawn(self.label(ally_terms(faction, Voice::Bureau), 15., INK, false));
            if secret(faction).is_some() || faction == BIOTECH_HOUSE {
                let hint = "They also have something that they only talk about with allies.";
                p.spawn(self.label(hint, 15., INK, false));
            }
        }
        if let Some(favour) = Favour::of(faction) {
            if ally {
                heading(p, "ONE FAVOUR, THEN THEY ASK FOR ONE BACK");
                self.favour(p, c, favour);
            } else {
                let line = format!("Favour · {}. {}.", favour_name(favour), favour_does(favour));
                p.spawn(self.label(line, 15., INK, false));
            }
        }
        let feud = listed(names, rivals(faction));
        let line = if let Some(other) = c.held_back_by(faction) {
            format!(
                "Rival of our ally {}. Standing stays at {} or below.",
                names.name(other),
                signed(RIVAL_LIMIT)
            )
        } else if ally {
            format!(
                "{feud}: standing stays at {} or below.",
                signed(RIVAL_LIMIT)
            )
        } else {
            format!(
                "An alliance would hold {feud} at {} or below.",
                signed(RIVAL_LIMIT)
            )
        };
        rule(p);
        p.spawn(self.label(line, 14., SEAL, false));
        if ally {
            let mut effects = vec![
                format!("Standing {}", signed(LEAVING_STANDING)),
                "We keep our licences. The favour and the lower prices end".into(),
            ];
            if let Some(item) = secret(faction).filter(|&item| c.on_loan(item)) {
                let item = crate::symbols::item_name(item).to_lowercase();
                effects.push(format!("The {item} goes back"));
            }
            let leave = Action::Ally(Pact::Leave(faction));
            self.alternative(p, leave, "End the alliance".into(), None, &effects, &[]);
        }
    }

    fn request(
        &self,
        p: &mut ChildSpawnerCommands,
        c: &Campaign,
        names: &FactionNames,
        request: Request,
    ) {
        let line = format!(
            "{} by day {}.",
            wish(c, names, request, Voice::Bureau),
            request.until
        );
        p.spawn(self.label(line, 16., INK, true));
        let costs = price(c, names, request);
        if c.can_grant(request.from).is_ok() {
            let grant = Action::Ally(Pact::Grant(request.from));
            self.alternative(p, grant, "Hand it over".into(), None, &costs, &[]);
        } else {
            for line in costs {
                p.spawn(self.label(line, 14., INK, false));
            }
            if let Wish::TakeCase(at) | Wish::LeaveCase { location: at, .. } = request.errand {
                p.spawn(row(0.)).with_children(|p| {
                    self.button(p, Action::File(at.building()), "See the case");
                });
            }
        }
        let refuse = Action::Ally(Pact::Refuse(request.from));
        self.alternative(
            p,
            refuse,
            "Turn them down".into(),
            None,
            &[refusal(request)],
            &[],
        );
    }

    /// Borrow the Vatborn, for whichever of today's cases can use it.
    fn vatborn(&self, p: &mut ChildSpawnerCommands, c: &Campaign) {
        let line = format!(
            "A Vatborn on loan · It fights by itself beside the squad in one case. {SECRET_PRICE} funds each time. Whoever sees it is a horror witness, and if it is killed we lose {} standing.",
            LOST_VATBORN_STANDING.unsigned_abs()
        );
        p.spawn(self.label(line, 15., INK, false));
        let wards = || {
            c.districts()
                .iter()
                .map(|d| (d, c.can_borrow_vatborn(d.id)))
        };
        for (ward, _) in wards().filter(|(d, _)| c.aid(d.id).vatborn) {
            let line = format!("Waiting for our case in {}.", ward.name);
            p.spawn(self.label(line, 14., GREEN, true));
        }
        if wards().all(|(_, can)| can == Err(CityError::NoUse)) {
            p.spawn(self.label("None of today’s cases can use it.", 14., SEAL, true));
        }
        if wards().any(|(_, can)| can == Err(CityError::InsufficientFunds)) {
            let line = format!("We need {SECRET_PRICE} funds.");
            p.spawn(self.label(line, 14., SEAL, true));
        }
        p.spawn(Node {
            flex_wrap: FlexWrap::Wrap,
            row_gap: px(4),
            ..row(6.)
        })
        .with_children(|p| {
            for (ward, _) in wards().filter(|(_, can)| can.is_ok()) {
                self.button(p, Action::Ally(Pact::Vatborn(ward.id)), ward.name);
            }
        });
    }

    fn favour(&self, p: &mut ChildSpawnerCommands, c: &Campaign, favour: Favour) {
        let giver = favour.giver();
        let line = format!("{}. {}.", favour_name(favour), favour_does(favour));
        p.spawn(self.label(line, 15., INK, false));
        let call = |ward| Action::Ally(Pact::Favour(favour, ward));
        let wards: Vec<Option<DistrictId>> = if favour.needs_ward() {
            c.districts().iter().map(|d| Some(d.id)).collect()
        } else {
            vec![None]
        };
        let open: Vec<_> = wards
            .into_iter()
            .filter(|&ward| c.can_call(favour, ward).is_ok())
            .collect();
        if c.favour_ready(favour) {
            let line = "Agreed. It waits for the next report that it can help with.";
            p.spawn(self.label(line, 14., GREEN, true));
        }
        if c.request(giver).is_some() || c.owes(giver) {
            let line = "We owe them one before we can ask again.";
            p.spawn(self.label(line, 14., SEAL, true));
        } else if open.is_empty() && !c.favour_ready(favour) {
            p.spawn(self.label(no_use(favour), 14., SEAL, true));
        }
        p.spawn(Node {
            flex_wrap: FlexWrap::Wrap,
            row_gap: px(4),
            ..row(6.)
        })
        .with_children(|p| {
            for ward in open {
                let place = ward.and_then(|d| c.district(d));
                let label = place.map_or("Ask for it", |d| d.name);
                self.button(p, call(ward), label);
            }
        });
    }

    /// Who minds if the squad answers the case at `at`, and what allies arranged there.
    pub(super) fn case_politics(
        &self,
        p: &mut ChildSpawnerCommands,
        c: &Campaign,
        names: &FactionNames,
        at: sim::sites::Location,
    ) {
        for line in arranged(c.aid(at.building().district())) {
            p.spawn(self.label(line, 14., GREEN, true));
        }
        for request in c.requests() {
            if request.errand == Wish::TakeCase(at) {
                let line = format!("{} asked us to take this first", names.name(request.from));
                self.noted(p, Mark::of(request.from), line, 14., GREEN, true);
            }
        }
        for request in c.crossed_by(at) {
            let name = names.name(request.from);
            let line = match request.errand {
                Wish::TakeCase(other) => {
                    format!("Breaks our word to {name}: {} first", other.title())
                }
                _ => format!("Breaks our word to {name}, who wants this left alone"),
            };
            let cost = if request.seals {
                "No alliance".into()
            } else {
                refusal(request)
            };
            let line = format!("{line} · {cost}");
            self.noted(p, Mark::of(request.from), line, 14., SEAL, true);
        }
    }
}

fn relationship(c: &Campaign, faction: FactionId) -> &'static str {
    if c.is_ally(faction) {
        return "Allied";
    }
    match sim::city::invitation(c.standing(faction)) {
        Some(Stance::Requested) => "Friendly",
        Some(_) => "Hostile",
        None => "Neutral",
    }
}
