//! The city map between missions (ADR 0015).
//!
//! `sim::city::Campaign` holds the rules; this module draws Daymark and turns map clicks
//! and keys into campaign commands:
//!
//! - On the city map, 1 to 9 answer the incident in that district, and Space waits a day.
//! - I inspects the active case, M opens correspondence, and B opens the office.
//! - Enter opens the standalone playtest list from the map.
//! - L opens the landmark tour. Left and right change views and Esc returns to the map.
//! - In a mission, once the results are up, Enter debriefs it and returns to the city.
//!
//! While the city map is up, `BattlePaused` keeps the battle from taking input.

mod day;
pub(crate) mod fittings;
mod geometry;
mod hub;
mod hud;
mod input;
pub(crate) use hud::gear_difference;
mod landmarks;
mod motion;
mod office;
mod skyline;
mod stations;
mod texture;
pub(crate) mod title;
pub use title::TitlePlugin;
mod view;
mod wards;
use bevy::prelude::*;
pub use hud::{Bookmarks, Kit};
use hud::{Screen, Selection};
use sim::city::{Campaign, CityError, CityEvent, Graft};
use sim::disclosure::{Route, Support};
use sim::heat::{EXPOSE_AT, INQUIRY_AT};
use sim::results::Stance;

use crate::battle_view::BattlePaused;
use crate::controls::Bindings;
use crate::results::{FactionNames, MissionResults};
use crate::saves::Pact;

/// The campaign, what happened last, and whether the city map is up.
#[derive(Resource, Clone, Debug)]
pub struct CityLayer {
    pub campaign: Campaign,
    /// What the last command reported, oldest first.
    pub news: Vec<CityEvent>,
    /// Why the last command was refused, if it was.
    pub refusal: Option<CityError>,
    /// Which Catalogue pages the player has read.
    pub bookmarks: hud::Bookmarks,
    /// Loadouts the player saved by name.
    pub kits: Vec<Kit>,
}

impl CityLayer {
    pub fn new(campaign: Campaign, news: Vec<CityEvent>) -> Self {
        Self {
            campaign,
            news,
            refusal: None,
            bookmarks: Default::default(),
            kits: Vec::new(),
        }
    }

    /// The prototype campaign, on the city map.
    pub fn prototype() -> Self {
        let (campaign, news) = Campaign::prototype();
        Self::new(campaign, news)
    }
}

/// Marks the city panel and the debrief hint, so they can be rebuilt.
#[derive(Component, Clone, Copy, Debug)]
pub struct CityPanel;

/// The map stays on the picker while a standalone mission owns the window.
/// No campaign dispatch is created, so autosave has no active attempt to capture.
#[derive(Resource)]
pub(crate) struct PlayingTrial(Option<sim::sites::Location>);

/// The city map: a campaign between missions, shown over the battle.
pub struct CityPlugin;

impl Plugin for CityPlugin {
    fn build(&self, app: &mut App) {
        if !app.is_plugin_added::<crate::keycap::KeycapPlugin>() {
            app.add_plugins(crate::keycap::KeycapPlugin);
        }
        if !app.world().contains_resource::<CityLayer>() {
            app.insert_resource(CityLayer::prototype());
        }
        app.init_resource::<crate::knack_icons::KnackIcons>()
            .init_resource::<crate::symbols::Symbols>()
            .init_resource::<crate::portraits::Portraits>()
            .init_resource::<Bindings>()
            .init_resource::<FactionNames>()
            .init_resource::<MissionResults>()
            .insert_resource(BattlePaused)
            .init_resource::<Selection>()
            .add_message::<CursorMoved>()
            .add_message::<bevy::input::keyboard::KeyboardInput>()
            .add_systems(
                PreUpdate,
                // A key that ends a passing day is spent before the map can read it.
                (
                    day::advance.run_if(resource_exists::<day::Passing>),
                    (
                        hud::type_name,
                        hud::pointer.pipe(input::city_keys),
                        hud::point_at_card,
                    )
                        .chain()
                        .run_if(not(resource_exists::<day::Passing>))
                        .run_if(not(resource_exists::<view::Flight>))
                        .run_if(not(resource_exists::<PlayingTrial>))
                        .run_if(not(resource_exists::<title::Menu>)),
                )
                    .chain()
                    .after(bevy::input::InputSystems)
                    .after(bevy::ui::UiSystems::Focus),
            )
            .add_systems(
                Update,
                hud::show_city
                    .after(crate::results::publish_results)
                    .run_if(not(resource_exists::<title::Menu>)),
            )
            .add_systems(Last, view::advance.run_if(resource_exists::<view::Flight>));
        if app.is_plugin_added::<bevy::render::RenderPlugin>() {
            app.add_systems(Startup, view::build)
                .add_systems(
                    Update,
                    (
                        (office::update, office::activity::animate).chain(),
                        view::dusk,
                    ),
                )
                .add_systems(Update, wards::dress.run_if(day::settled))
                .add_systems(
                    PostUpdate,
                    wards::pins
                        .after(view::frame)
                        .before(TransformSystems::Propagate),
                )
                .add_systems(
                    Update,
                    motion::animate.run_if(resource_exists::<BattlePaused>),
                )
                .add_systems(PostUpdate, view::frame.before(TransformSystems::Propagate));
        }
    }
}

pub(crate) fn show_headquarters(world: &mut World) {
    world.resource_mut::<Selection>().screen = Screen::Office;
}

impl CityLayer {
    fn open_page(&mut self, topic: hud::Topic) {
        self.bookmarks.read(&self.campaign, topic);
    }

    /// Take the new mark off an item, once.
    fn look_at(&mut self, item: sim::equipment::Item) {
        if self.bookmarks.new_gear(&self.campaign, item) {
            self.bookmarks.look_at(item);
        }
    }

    /// The day's letters, with raiders on top.
    pub fn report(&mut self, mut events: Vec<CityEvent>) {
        use CityEvent::{RaidWarning, RaidersArrived, TipOff};
        use sim::city::Tip;
        events.sort_by_key(|e| match e {
            RaidWarning(_)
            | RaidersArrived(_)
            | TipOff {
                tip: Tip::Raid(_), ..
            } => 0,
            CityEvent::SenateForecast(_) | CityEvent::SenateVote(_) => 1,
            _ => 2,
        });
        self.news = events;
    }

    /// Settle something with a faction. Its letters join today's.
    pub(crate) fn agree(&mut self, pact: Pact) -> Result<(), CityError> {
        let news = pact.carry_out(&mut self.campaign)?;
        self.news.extend(news);
        Ok(())
    }

    fn record(&mut self, outcome: Result<Vec<CityEvent>, CityError>) {
        match outcome {
            Ok(events) => {
                self.report(events);
                self.refusal = None;
            }
            Err(e) => self.refusal = Some(e),
        }
    }
}

/// The lines of the city map, top to bottom.
pub fn city_lines(city: &CityLayer, names: &FactionNames) -> Vec<String> {
    let c = &city.campaign;
    let mut lines = vec![
        format!("DAYMARK, day {}", c.day()),
        String::new(),
        format!("Funding: {}", c.funding()),
        format!("City secrecy {} / 100", c.secrecy()),
    ];
    let standings: Vec<String> = c
        .standings()
        .map(|(f, s)| format!("{} {}", names.name(f), signed(s)))
        .collect();
    lines.push(format!(
        "Standing: {}",
        if standings.is_empty() {
            "no dealings yet".to_string()
        } else {
            standings.join(", ")
        }
    ));
    lines.push(String::new());
    for (i, d) in c.districts().iter().enumerate() {
        let state = if let Some(days) = c.closed_for(d.id) {
            format!("closed: Pax Mutual inquiry, {}", days_text(days))
        } else if c.incident(d.id).is_some() && c.raid_today().is_some() {
            "RAIDERS AT OUR OFFICE".to_string()
        } else if let Some(incident) = c.incident(d.id) {
            format!(
                "{} ({}), {} left",
                match incident.graft {
                    Some(Graft::Vatborn) => "VATBORN ESCAPE",
                    Some(Graft::Bulwark) => "BULWARK BREACH",
                    None => "INCIDENT",
                },
                match incident.stance {
                    Stance::Requested => "they asked for us",
                    Stance::Uninvited | Stance::Raid(_) => "uninvited",
                },
                days_text(incident.days_left)
            )
        } else {
            "quiet".to_string()
        };
        lines.push(format!(
            "  {}  {} ({}): heat {}, spread {}, {}",
            i + 1,
            d.name,
            names.name(d.owner),
            c.heat(d.id),
            c.conditions(d.id).spread,
            state
        ));
    }
    lines.push(String::new());
    lines.push(format!(
        "Heat fades 1 a day. From {} the press is there from the start, and a warm district gets it sooner; at {EXPOSE_AT} Panorama runs an exposé (funding cut); at {INQUIRY_AT} Pax Mutual shuts the agency out of the district.", c.press_threshold()
    ));
    if let Some(refusal) = city.refusal {
        lines.push(String::new());
        lines.push(format!("Refused: {}", explain(refusal)));
    }
    if !city.news.is_empty() {
        lines.push(String::new());
        lines.push("Since last time".to_string());
        for e in &city.news {
            lines.push(format!("  {}", event_line(e, c, names)));
        }
    }
    lines.push(String::new());
    lines.push(format!(
        "1-{}: answer the incident there | Space: wait a day",
        c.districts().len()
    ));
    lines
}

fn support_text(support: Support) -> String {
    use sim::disclosure::{PANORAMA_CREDIT, PAX_ASSISTANCE, SENATE_PROTECTION};
    match support {
        Support::PaxLead => {
            format!("Next mission · Pax reduces mission heat by up to {PAX_ASSISTANCE}")
        }
        Support::SourceProtection => {
            format!("Next mission · Panorama covers up to {PANORAMA_CREDIT} in witness costs")
        }
        Support::SenateCover => {
            format!("Next mission · Senate covers up to {SENATE_PROTECTION} of an exposé cut")
        }
    }
}

/// One event, as a line of news.
pub fn event_line(e: &CityEvent, c: &Campaign, names: &FactionNames) -> String {
    let district = |id| c.district(id).map_or("Unknown district", |d| d.name);
    match *e {
        CityEvent::SenateForecast(r) => format!(
            "Senate vote on day {} · {} · Review at HQ",
            r.vote_day,
            hud::senate::outlook(r)
        ),
        CityEvent::SenateVote(v) => {
            format!("Senate vote · {} · Review at HQ", hud::senate::result(v))
        }
        CityEvent::PatrolsEquipped(grade) => match grade {
            sim::issue::Grade::Full => {
                "Everyone on patrol now wears protection their client paid for".into()
            }
            sim::issue::Grade::Street | sim::issue::Grade::House => {
                "Patrols now carry their client's own gear, a clue to who hired them".into()
            }
        },
        CityEvent::GearLost { item, count } => {
            format!(
                "Lost in the field · {}",
                crate::results::counted(item, count)
            )
        }
        CityEvent::RaidWarning(target) => format!(
            "Raiders are coming to our office tomorrow for {}.",
            hud::raid::wanted(c, target)
        ),
        CityEvent::RaidCalledOff => {
            "What the raiders wanted has left the office. Nobody is coming.".into()
        }
        CityEvent::RaidersArrived(target) => format!(
            "Raiders are at our office door. They want {}.",
            hud::raid::wanted(c, target)
        ),
        CityEvent::RaidOver { target, taken } => match (target, taken) {
            (sim::city::Target::Captive(_), true) => {
                "The raiders left our office with the captive.".into()
            }
            (sim::city::Target::Papers(project), true) => format!(
                "The raiders left with our papers on {}. We still know the work, but have nothing left to trade.",
                hud::research::name(project)
            ),
            (_, false) => "The office held. The raiders left with nothing.".into(),
        },
        CityEvent::StaffKilled(id) => format!(
            "{} was killed in the raid on our office.",
            hud::bureau::full_name(c, id)
        ),
        CityEvent::StaffWounded(id) => format!(
            "{} was wounded in the raid and is off work for {}.",
            hud::bureau::full_name(c, id),
            days_text(sim::city::STAFF_RECOVERY_DAYS)
        ),
        CityEvent::RoomWrecked(room) => format!(
            "The raid wrecked {}. It stays closed until we repair it for {} funds.",
            room.name(),
            c.headquarters()
                .price(sim::headquarters::Order::Restore(room))
        ),
        CityEvent::SecretSpread {
            district: id,
            amount,
        } => format!(
            "What we borrowed left its mark on {}. Spread +{amount}.",
            district(id)
        ),
        CityEvent::ChalkSpread {
            district: id,
            amount,
        } => format!(
            "Warding chalk left marks in {}. Spread +{amount}.",
            district(id)
        ),
        CityEvent::GearRecovered { item, count } => {
            format!(
                "New in the stores · {}",
                crate::results::counted(item, count)
            )
        }
        CityEvent::Reissued { agent, lost } => {
            use crate::symbols::item_name;
            let slot = c
                .roster()
                .members()
                .iter()
                .find(|m| m.soldier.id == agent)
                .map(|m| m.loadout.item(lost.slot()));
            let now = match slot {
                Some(item) if !item.is_empty() => item_name(item).to_lowercase(),
                _ => "nothing in that slot".into(),
            };
            format!(
                "{} is back to {now}. The stores have no {} to spare.",
                agent.name(),
                item_name(lost).to_lowercase()
            )
        }
        CityEvent::SpecimenFiled(choice) => match choice {
            sim::city::SpecimenChoice::Return => format!(
                "Vatborn returned · +{} funds · Amarant {:+}",
                choice.payment(),
                choice.standing()
            ),
            sim::city::SpecimenChoice::Retain => format!(
                "Vatborn retained · Amarant {:+} · Study tissue at HQ",
                choice.standing()
            ),
        },
        CityEvent::CaptivesTaken { count } => format!(
            "{count} captive{} held. Open HQ to decide what becomes of them.",
            if count == 1 { "" } else { "s" }
        ),
        CityEvent::CaptiveTalked { accused, recipient } => format!(
            "A captive named {} as the one who hired them. {} would like to see the statement.",
            names.name(accused),
            names.name(recipient)
        ),
        CityEvent::LiveFindingFiled(finding) => hud::live_finding(finding).into(),
        CityEvent::ReturneesObserved => {
            "06:42 · A second report from Caisson. Read The Returnees at HQ.".into()
        }
        CityEvent::PatientStabilised(id) => format!(
            "The Early Ward · C{} stable in isolation. Interview filed on the case board.",
            id.0
        ),
        CityEvent::ScreeningFiled => {
            "The Early Ward · Patient findings filed in The Returnees at HQ.".into()
        }
        CityEvent::BaselineFiled => {
            "The Returnees · 06:42 recurred. The lab filed a baseline at HQ.".into()
        }
        CityEvent::VatbornCatalogued => {
            "U3 filed · House Amarant grows Vatborn from harvested horror tissue.".into()
        }
        CityEvent::SampleRecovered {
            study,
            district: id,
        } => format!(
            "{} open at HQ. The sample came from {}.",
            hud::research::name(study),
            district(id)
        ),
        CityEvent::ResearchFiled(project) => format!(
            "{} finished · {}",
            hud::research::name(project),
            hud::research::gives(project)
        ),
        CityEvent::FindingLeaked {
            project,
            outpost,
            secrecy,
        } => {
            let line = format!(
                "{} has read our work on {}, finished at the {}.",
                names.name(outpost.landlord()),
                hud::research::name(project),
                hud::bureau::premises(outpost)
            );
            if secrecy > 0 {
                format!("{line} Secrecy −{secrecy}.")
            } else {
                line
            }
        }
        CityEvent::ClinicTreated { count, secrecy } => format!(
            "The Amarant clinic treated {count} of our agents and kept its notes. Secrecy −{secrecy}."
        ),
        CityEvent::Payday { wages, rent, late } => format!(
            "Payday: wages −{wages}, rent −{rent}.{}",
            if late {
                " The rent left us in debt. Every landlord thinks less of us."
            } else {
                ""
            }
        ),
        CityEvent::Evicted { outpost, work } => format!(
            "{} has locked us out of the {}.{}",
            names.name(outpost.landlord()),
            hud::bureau::premises(outpost),
            work.map_or(String::new(), |project| format!(
                " Our work on {} is lost and has to start again.",
                hud::research::name(project)
            ))
        ),
        CityEvent::FindingSoldOn {
            finding,
            seller,
            buyer,
        } => format!(
            "{} sold our {} file to {}.",
            names.name(seller),
            hud::sharing::name(finding),
            names.name(buyer)
        ),
        CityEvent::LicencePaid {
            finding,
            holder,
            amount,
        } => format!(
            "{} paid {amount} funds for the {} licence.",
            names.name(holder),
            hud::sharing::name(finding)
        ),
        CityEvent::LicenceEnded { finding, holder } => format!(
            "{} has stopped paying for the {} licence.",
            names.name(holder),
            hud::sharing::name(finding)
        ),
        CityEvent::FriendMade(faction) => format!(
            "{} now counts us as a friend. {}",
            names.name(faction),
            hud::research::friend_terms(faction)
        ),
        CityEvent::FriendLost(faction) => format!(
            "{} no longer counts us as a friend. Friendly prices and offers have stopped.",
            names.name(faction)
        ),
        CityEvent::PatternWithdrawn { pattern, maker } => format!(
            "{} has taken back the licence for the {}. The stores hold only what we own.",
            names.name(maker),
            hud::research::name(pattern).to_lowercase()
        ),
        CityEvent::GraftsKnown { standing } => format!(
            "House Amarant knows about our grafts · Standing {}",
            signed(standing)
        ),
        CityEvent::ClueFiled { clue, district: id } => format!(
            "New evidence from {} · {}. Open the case board at HQ.",
            district(id),
            hud::board::evidence(clue).0
        ),
        CityEvent::QuestionAnswered(link) => format!(
            "{} {}",
            hud::board::question(link.thread),
            hud::board::finding(link.thread)
        ),
        CityEvent::FalseLead { link, district: id } => format!(
            "{} does not answer “{}” Our enquiries were noticed. {} spread +{}, lab exposure +{}.",
            hud::board::evidence(link.clue).0,
            hud::board::question(link.thread),
            district(id),
            sim::boards::FALSE_LEAD_SPREAD,
            sim::boards::FALSE_LEAD_EXPOSURE
        ),
        CityEvent::BoardFinished(board) => format!(
            "{} {}",
            hud::board::title(board),
            hud::board::conclusion(board)
        ),
        CityEvent::HeatOrganRecovered(id) => format!(
            "Stoker sample recovered in {}. Open HQ to study the heat organ.",
            district(id)
        ),
        CityEvent::GoodsSold(funds) => {
            format!("The Ferrymen's crate went to auction. +{funds} funds.")
        }
        CityEvent::HeatOrganCatalogued => {
            "Stoker anatomy filed. Every squad can now identify the heat organ on sight.".into()
        }
        CityEvent::TeamSent(order) => format!(
            "{} sent {} to {}. Relations with {} {}.",
            names.name(order.faction),
            sim::factions::assignment(order.faction),
            order.location.section(),
            names.name(order.host),
            signed(i32::from(order.relation))
        ),
        CityEvent::IncidentOpened {
            district,
            location,
            stance,
        } => {
            if let Some(graft) = c
                .incident(district)
                .filter(|a| a.location == location)
                .and_then(|a| a.graft)
            {
                let title = match graft {
                    Graft::Vatborn => "Vatborn escape",
                    Graft::Bulwark => "Bulwark breach",
                };
                format!("{title} · {}", location.address())
            } else if let Some(person) = c
                .incident(district)
                .filter(|a| a.location == location)
                .and_then(|a| a.contact)
            {
                format!(
                    "Rescue {} at {} · {}’s {}",
                    person.name(),
                    location.title(),
                    person.agent.name(),
                    person.relationship.to_lowercase()
                )
            } else {
                let invitation = if stance == Stance::Requested {
                    ", at the owner's request"
                } else {
                    ""
                };
                format!("New incident in {}{invitation}", location.title())
            }
        }
        CityEvent::IncidentIgnored {
            location,
            district: _,
            owner,
            standing,
        } => format!(
            "{} dealt with the incident in {} without us: standing {}",
            names.name(owner),
            location.title(),
            signed(standing)
        ),
        CityEvent::Testimony { route, host } => {
            let host = names.name(host);
            match route {
                Route::Suppress => format!(
                    "The Bureau kept witness accounts private. {host} welcomed our discretion."
                ),
                Route::Pax => format!(
                    "Pax Mutual received a named referral from the {host} case. {}",
                    support_text(Support::PaxLead)
                ),
                Route::Panorama => format!(
                    "Panorama reported on the {host} case without identifying the source. {}",
                    support_text(Support::SourceProtection)
                ),
                Route::Senate => format!(
                    "The Senate sealed the {host} brief and paid {}. {}",
                    sim::disclosure::SENATE_STIPEND,
                    support_text(Support::SenateCover)
                ),
                Route::Publish => format!(
                    "The Bureau put horror testimony from the {host} case on the public record."
                ),
            }
        }
        CityEvent::PapersSeized { accused, recipient } => format!(
            "We hold papers that show {} working against {}",
            names.name(accused),
            names.name(recipient)
        ),
        CityEvent::LoanRepaid { .. }
        | CityEvent::LoanMissed { .. }
        | CityEvent::LenderTrace(_)
        | CityEvent::LenderProven
        | CityEvent::LenderSecretOut => hud::lender::news(e).unwrap_or_default(),
        CityEvent::TipOff { .. }
        | CityEvent::RequestMade(_)
        | CityEvent::RequestDone(_)
        | CityEvent::RequestBroken { .. }
        | CityEvent::RequestWithdrawn(_)
        | CityEvent::AllianceMade(_)
        | CityEvent::AllianceEnded { .. }
        | CityEvent::FavourUsed { .. }
        | CityEvent::LoanLost { .. }
        | CityEvent::VatbornLost { .. }
        | CityEvent::LoanReturned(_) => hud::allies::news(e, c, names).unwrap_or_default(),
        CityEvent::SupportSettled { support, saved } => match support {
            Support::PaxLead => format!("Pax lead closed. Avoided {saved} mission heat."),
            Support::SourceProtection => {
                format!("Panorama protected its source. Witness costs reduced by {saved}.")
            }
            Support::SenateCover => {
                format!("Senate protection ended. Exposé cut reduced by {saved}.")
            }
        },
        CityEvent::MissionDebriefed {
            location,
            district: _,
            payment,
            heat_added,
            cover_up_paid,
            disclosure,
            compensation,
            faction,
            standing,
            raid,
        } => format!(
            "{} {}: {disclosure:?}, payment +{payment}, heat +{}, cover-up {}, claims {compensation}, standing with {} {}",
            if raid.is_some() {
                "Raid on"
            } else {
                "Mission in"
            },
            location.title(),
            heat_added,
            cover_up_paid,
            names.name(faction),
            signed(standing)
        ),
        CityEvent::Expose {
            district: d,
            funding_cut,
        } => format!(
            "Panorama runs an exposé on our work in {}: the senate cuts funding by {}",
            district(d),
            funding_cut
        ),
        CityEvent::InquiryOpened { district: d, days } => format!(
            "Pax Mutual opens an inquiry: {} is closed to us for {}",
            district(d),
            days_text(days)
        ),
        CityEvent::InquiryClosed { district: d } => {
            format!("The inquiry into {} is over", district(d))
        }
        CityEvent::RoomOpened(r) => {
            format!("Works complete. {} now open at headquarters.", r.name())
        }
        CityEvent::LevelDug(depth) => dug_line(depth),
        CityEvent::BayBuilt { depth, room } => format!(
            "Works complete. A {} is open on level {depth} below the house.",
            room.name().to_lowercase()
        ),
        CityEvent::GrantPaid { amount } => format!("Senate grant: +{amount}"),
    }
}

/// What the crew found at the bottom of a newly dug level.
pub fn dug_line(depth: u8) -> String {
    use sim::headquarters::{BAYS, Level};
    match sim::headquarters::LEVELS.get(usize::from(depth).saturating_sub(1)) {
        Some(Level::RecordsStack) => format!(
            "The crew broke through into level {depth}: a founding-era records stack, shelved floor to vault. Nothing here can be moved."
        ),
        Some(Level::Archive) => format!(
            "The crew reached level {depth} and stopped at a green door under a brass sunburst. The seal is unbroken."
        ),
        _ => format!("Level {depth} is dug. It has room for {BAYS} bays."),
    }
}

/// Why the campaign refused a command, in a few words.
pub fn explain(e: CityError) -> &'static str {
    match e {
        CityError::RaidersAtDoor => "raiders are at the office door · deal with them first",
        CityError::NoCell => "captives need a place · open HQ, Captives",
        CityError::NoCaptive => "that choice is not open for this captive",
        CityError::NothingToLearn => "there is nothing more to learn from this captive",
        CityError::StudyFirst => "finish the study of its kind first",
        CityError::NoLoan => "Evenhand has nothing to offer us today",
        CityError::NoVerdict => "there is nothing to decide about Evenhand",
        CityError::NoStatement => "that is not open for this statement",
        CityError::InvalidCustody => "check the recovered specimen decision",
        CityError::NotAllied => "only an ally would do that",
        CityError::FavourOwed => "we owe them a favour first",
        CityError::NoUse => "there is nothing for it to help with",
        CityError::NoRequest => "they are not asking for that",
        CityError::LabClosed => "restore the laboratory first",
        CityError::NotInvented => "the engineers cannot make that yet",
        CityError::NotFit => "only for an agent who is fit for duty and has none yet",
        CityError::NoProject => "that project is not open",
        CityError::AlreadyShared => "we have already been paid for this finding",
        CityError::NoTrade => "they will not trade for that",
        CityError::WorkshopClosed => "restore the workshop first",
        CityError::EvidenceBusy => "the evidence office checks one link at a time",
        CityError::NoLink => "that evidence cannot be checked against this question",
        CityError::NoApplicant => "nobody else is applying yet",
        CityError::NoPost => "no free post",
        CityError::NoLease => "every lease is taken",
        CityError::LandlordRefuses => "its owner thinks too little of us",
        CityError::OutpostBusy => "finish the work there first",
        CityError::EngineersBusy => "the engineers finish one project at a time",
        CityError::NoLinkedPatient => "no patient awaiting suppression",
        CityError::NoSample => "no unstudied sample available",
        CityError::NoRoom => "no room on this agent's belt",
        CityError::OutOfStock => "none left in the stores",
        CityError::NotForSale => "the Bureau cannot buy this",
        CityError::SupplierRefuses => "its maker refuses to deal with the Bureau",
        CityError::RosterFull => "all six places filled",
        CityError::NoReadySoldiers => "no agents ready · open HQ to hire or wait",
        CityError::WrongSquad => "check the deployed agents and their availability",
        CityError::RoomUnavailable => "room already open or still sealed",
        CityError::InsufficientFunds => "insufficient funding",
        CityError::CrewBusy => "the restoration crew is already assigned",
        CityError::UnknownDistrict => "no such district",
        CityError::CaseOpen => "answer the open case there instead",
        CityError::OnAlert => "its owner is watching for another raid",
        CityError::NothingToTake => "we can already make everything they keep",
        CityError::NoIncident => "nothing to answer there",
        CityError::DistrictClosed => "a Pax Mutual inquiry keeps us out",
        CityError::MissionUnderway => "a mission is under way",
        CityError::NoMission => "no mission to debrief",
        CityError::NoTestimony => "no witness testimony for this filing",
        CityError::MissionUnfinished => "the mission has not ended",
    }
}

fn days_text(days: impl Into<u64>) -> String {
    let days = days.into();
    if days == 1 {
        "1 day".to_string()
    } else {
        format!("{days} days")
    }
}

fn signed(n: i32) -> String {
    if n > 0 {
        format!("+{n}")
    } else {
        n.to_string()
    }
}

#[cfg(test)]
mod tests;
