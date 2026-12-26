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
use hud::{Action, Errand, OfficePage, Rack, Screen, Selection};
pub use hud::{Bookmarks, Kit};
use sim::city::{Campaign, CityError, CityEvent, Goal, Graft};
use sim::disclosure::{Filing, Route, Support};
use sim::heat::{EXPOSE_AT, INQUIRY_AT};
use sim::results::{Disclosure, Stance};

use sim::sites::Building;

use crate::battle_view::{BattlePaused, BattleSim};
use crate::fog::FogMemory;
use crate::results::{FactionNames, MissionResults};
use crate::saves::{Deal, Pact};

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
                        hud::pointer.pipe(city_keys),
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

use crate::controls::{BACK, Bind, Bindings, CONFIRM, DISTRICTS};

pub(crate) fn show_headquarters(world: &mut World) {
    world.resource_mut::<Selection>().screen = Screen::Office;
}

/// Key shortcuts and map buttons go through the same campaign commands.
/// A rendered trip holds BattlePaused until after the final frame. A
/// headless game can switch modes immediately.
#[allow(clippy::too_many_arguments)]
fn city_keys(
    In(click): In<Option<Action>>,
    mut commands: Commands,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mouse: Option<ResMut<ButtonInput<MouseButton>>>,
    bindings: Res<Bindings>,
    menu: Option<Res<crate::battle_view::Menu>>,
    mut selection: ResMut<Selection>,
    mut city: ResMut<CityLayer>,
    sim: Option<ResMut<BattleSim>>,
    mut results: ResMut<MissionResults>,
    fog: Option<ResMut<FogMemory>>,
    roots: Query<(), With<view::CityRoot>>,
    mut save: Option<ResMut<crate::saves::Slot>>,
    preferences: Option<Res<title::Preferences>>,
) {
    let still = preferences.is_some_and(|p| p.still);
    if menu.is_some_and(|m| m.active()) {
        return;
    }
    let pressed = |b| bindings.pressed(&keys, b);
    if let Some(plan) = city.campaign.mission() {
        // Keep custody provisional until filing. Reopening a finished mission
        // asks again, so a restart cannot spend or duplicate the specimen.
        let recovered = results
            .0
            .as_ref()
            .is_some_and(|report| plan.recovers_vatborn(report));
        if recovered && selection.specimen.is_none() {
            use sim::city::SpecimenChoice::*;
            let choice = match click {
                Some(Action::Specimen(choice)) => Some(choice),
                _ if pressed(DISTRICTS[0]) => Some(Return),
                _ if pressed(DISTRICTS[1]) => Some(Retain),
                _ => None,
            };
            if choice.is_some() {
                selection.specimen = choice;
            }
            return;
        }
        if selection.recipients && (keys.just_pressed(BACK) || click == Some(Action::Back)) {
            keys.clear_just_pressed(BACK);
            selection.recipients = false;
            return;
        }
        if recovered && (click == Some(Action::ChangeSpecimen) || keys.just_pressed(BACK)) {
            // The tactical pause menu also handles Escape later in Update.
            keys.clear_just_pressed(BACK);
            selection.specimen = None;
            return;
        }
        if !recovered && selection.specimen.is_some() {
            selection.specimen = None;
        }
        let Some(preview) = results.0.as_ref() else {
            if selection.recipients {
                selection.recipients = false;
            }
            return;
        };
        let filing = if selection.recipients {
            let recipient = match click {
                Some(Action::Recipient(route)) => Some(route),
                _ => Route::RECIPIENTS
                    .into_iter()
                    .zip(DISTRICTS)
                    .find_map(|(route, key)| pressed(key).then_some(route)),
            };
            recipient.map(Filing::Testimony)
        } else {
            let policy = match click {
                Some(Action::Debrief(policy)) => policy,
                _ if keys.just_pressed(CONFIRM) || pressed(DISTRICTS[0]) => Disclosure::Suppress,
                _ if pressed(DISTRICTS[1]) => Disclosure::Selective,
                _ if pressed(DISTRICTS[2]) => Disclosure::Publish,
                _ => return,
            };
            // Nobody outside is told about a fight in our own office.
            let policy = if plan.raid.is_some() {
                Disclosure::Suppress
            } else {
                policy
            };
            if policy == Disclosure::Selective && preview.has_testimony() {
                selection.recipients = true;
                return;
            }
            Filing::from_policy(preview, policy)
        };
        if let Some(filing) = filing
            && let Some(dispatch) = sim.as_deref().and_then(|battle| battle.dispatch(plan))
            && let Some(report) = dispatch.report()
        {
            let outcome = city
                .campaign
                .file_report(&report, filing, selection.specimen);
            let success = outcome.is_ok();
            city.record(outcome);
            if success {
                if let Some(slot) = save.as_mut() {
                    slot.complete(dispatch, filing, selection.specimen);
                }
                results.0 = None;
                selection.recipients = false;
                selection.specimen = None;
                selection.reset_news();
                if plan.is_opening() {
                    selection.screen = Screen::Office;
                    selection.office = OfficePage::Roster;
                }
                let (used, places) = city.campaign.containment();
                if used > places {
                    selection.screen = Screen::Office;
                    selection.office = OfficePage::Captives(0);
                }
                commands.insert_resource(BattlePaused);
                if !roots.is_empty() {
                    let mut flight = view::Flight::new(plan.location.building());
                    if !still && selection.screen == Screen::Map {
                        flight.then = day::Passing::after_mission(&city.news);
                    }
                    commands.insert_resource(flight);
                }
            }
        }
        return;
    }
    if matches!(selection.screen, Screen::Playtests { .. }) {
        if keys.just_pressed(BACK) || click == Some(Action::Back) {
            selection.screen = Screen::Map;
            return;
        }
        let index = match click {
            Some(Action::Play(i)) => Some(i),
            _ => DISTRICTS.iter().position(|&b| pressed(b)),
        };
        if let Some(start) = index.and_then(|i| crate::playtest::checkpoints::STARTS.get(i))
            && let Some(mut sim) = sim
        {
            match start.launch(&mut sim) {
                Ok(memory) => {
                    // Neither a key nor the click that chose a checkpoint may
                    // also issue an order or file a report on the first frame.
                    keys.clear();
                    if let Some(mut mouse) = mouse {
                        mouse.clear();
                    }
                    results.0 = None;
                    selection.screen = Screen::Playtests { failed: false };
                    commands.insert_resource(memory);
                    commands.insert_resource(PlayingTrial(sim.location()));
                    commands.remove_resource::<BattlePaused>();
                }
                Err(error) => {
                    warn!("Cannot open {}: {error}", start.label);
                    selection.screen = Screen::Playtests { failed: true };
                }
            }
        }
        return;
    }
    // The sheet covers the page it opened from, so it takes every key first.
    if let Some(id) = selection.loadout {
        let Rack { slot, card } = selection.rack;
        let previous = pressed(Bind::Previous);
        let next = pressed(Bind::Next);
        let up = pressed(Bind::Above);
        let down = pressed(Bind::Below);
        let confirm = keys.just_pressed(CONFIRM);
        let members = city.campaign.roster().members();
        let Some(at) = members.iter().position(|m| m.soldier.id == id) else {
            selection.loadout = None;
            return;
        };
        let worn = members[at].loadout;
        let back = keys.just_pressed(BACK);
        let drop = pressed(Bind::DropKit) || click == Some(Action::DropKit);
        if let Some(mut desk) = selection.kits.take() {
            let count = city.kits.len();
            let kit = match click {
                Some(Action::Kit(at)) => Some(at),
                None if confirm && desk.at < count => Some(desk.at),
                _ => None,
            };
            let (mut open, mut spent) = (true, true);
            if click == Some(Action::SaveKit) {
                city.save_kit(&mut desk, id);
            } else if back || pressed(Bind::Kits) || click == Some(Action::Slots) {
                // Esc leaves the name first, then the kits.
                open = desk.naming.take().is_some();
                city.refusal = None;
            } else if let Some(at) = kit
                && let Some(loadout) = city.kits.get(at).map(|k| k.loadout)
            {
                desk.select(at);
                match hud::give(&mut city.campaign, id, loadout) {
                    Ok(given) => {
                        city.refusal = None;
                        if let Some(slot) = save.as_mut() {
                            for item in given.orders {
                                slot.equip(id, item);
                            }
                        }
                    }
                    Err(error) => city.refusal = Some(error),
                }
            } else if confirm || click == Some(Action::NameKit) {
                desk.select(count);
                desk.naming = Some(String::new());
            } else if drop && desk.at < count {
                if desk.doomed {
                    city.kits.remove(desk.at);
                    desk.select(desk.at);
                } else {
                    desk.doomed = true;
                }
            } else if up || down {
                desk.select((desk.at + if up { count } else { 1 }) % (count + 1));
            } else {
                // The rest of the sheet still works: its slots, its agents and the way out.
                spent = false;
                open = !matches!(click, Some(Action::Slot(_)));
                if click.is_some() || previous || next {
                    desk.select(desk.at);
                }
            }
            if open {
                selection.kits = Some(desk);
            }
            if spent {
                return;
            }
        } else if pressed(Bind::Kits) || click == Some(Action::Kits) {
            let carried = city.kits.iter().position(|kit| kit.loadout == worn);
            selection.kits = Some(hud::Desk {
                at: carried.unwrap_or_default(),
                ..default()
            });
            selection.rack.card = None;
            city.refusal = None;
            return;
        }
        let item = match click {
            Some(Action::Equip(item)) => Some(item),
            _ => card.filter(|_| confirm),
        };
        let buy = match (click, card) {
            (Some(Action::Buy(item) | Action::Smuggle(item)), _) => Some(item),
            (_, Some(item)) if pressed(Bind::Buy) => Some(item),
            _ => None,
        };
        // One key for whoever is selling. The card says who that is.
        let smuggled = buy.is_some_and(|item| hud::from_ferrymen(&city.campaign, item));
        if (back && card.is_some()) || click == Some(Action::Slots) {
            selection.rack.card = None;
            city.refusal = None;
        } else if back || pressed(Bind::Equipment) || click == Some(Action::Back) {
            selection.loadout = None;
            city.refusal = None;
        } else if let Some(Action::Slot(slot)) = click {
            let card = worn.item(slot);
            selection.rack = Rack::open(slot, card);
            city.refusal = None;
            city.look_at(card);
        } else if matches!(click, Some(Action::Previous | Action::Next))
            || (card.is_none() && (previous || next))
        {
            // The arrows change agent until a slot is open. Then they move along its cards.
            let members = city.campaign.roster().members();
            let step = if previous || click == Some(Action::Previous) {
                members.len() - 1
            } else {
                1
            };
            selection.loadout = Some(members[(at + step) % members.len()].soldier.id);
            selection.rack.card = None;
            city.refusal = None;
        } else if let Some(item) = buy {
            let bought = if smuggled {
                city.campaign.smuggle(item)
            } else {
                city.campaign.buy(item)
            };
            city.refusal = bought.err();
            if city.refusal.is_none()
                && let Some(save) = save.as_mut()
            {
                if smuggled {
                    save.smuggle(item);
                } else {
                    save.buy(item);
                }
            }
        } else if let Some(item) = item {
            selection.rack = Rack::open(item.slot(), item);
            city.look_at(item);
            if worn.carries(item) {
                city.refusal = None;
                return;
            }
            city.refusal = city.campaign.equip(id, item).err();
            if city.refusal.is_none()
                && let Some(slot) = save.as_mut()
            {
                slot.equip(id, item);
            }
        } else if let Some(card) = card {
            if let Some(card) = hud::step(&city.campaign, card, [previous, next, up, down]) {
                selection.rack.card = Some(card);
                city.refusal = None;
                city.look_at(card);
            }
        } else if confirm {
            let card = worn.item(slot);
            selection.rack.card = Some(card);
            city.look_at(card);
        } else if up || down {
            let count = hud::SLOT_ORDER.len();
            let by = if up { count - 1 } else { 1 };
            let at = hud::SLOT_ORDER
                .iter()
                .position(|&s| s == slot)
                .unwrap_or_default();
            selection.rack.slot = hud::SLOT_ORDER[(at + by) % count];
        }
        return;
    }
    let first = match (selection.screen, selection.office) {
        (Screen::Squad(_), _) => selection.squad.first().copied().or_else(|| {
            let members = city.campaign.roster().members();
            members.first().map(|m| m.soldier.id)
        }),
        (Screen::Office, OfficePage::Person(id)) => Some(id),
        _ => None,
    };
    if first.is_some() && (pressed(Bind::Equipment) || matches!(click, Some(Action::Loadout(_)))) {
        // An applicant has a personnel file but no equipment yet.
        selection.loadout = first.filter(|&id| {
            let mut members = city.campaign.roster().members().iter();
            members.any(|m| m.soldier.id == id)
        });
        selection.rack = Rack::default();
        selection.kits = None;
        city.refusal = None;
        return;
    }
    if selection.screen == Screen::Map
        && (keys.just_pressed(CONFIRM) || click == Some(Action::Playtests))
    {
        selection.screen = Screen::Playtests { failed: false };
        return;
    }
    if let Some(Action::File(site)) = click {
        selection.screen = Screen::File(site);
        city.refusal = None;
        return;
    }
    if pressed(Bind::Office) || click == Some(Action::Office) {
        selection.office = OfficePage::Roster;
        selection.screen = if selection.screen == Screen::Office {
            Screen::Map
        } else {
            Screen::Office
        };
        city.refusal = None;
        return;
    }
    if click == Some(Action::Senate)
        || (selection.screen == Screen::Office
            && matches!(selection.office, OfficePage::Roster | OfficePage::Knacks)
            && pressed(Bind::Two))
    {
        selection.screen = Screen::Office;
        selection.office = OfficePage::Senate;
        city.refusal = None;
        return;
    }
    if let Some(Action::Faction(faction)) = click {
        selection.screen = Screen::Office;
        selection.office = OfficePage::Factions(faction);
        city.refusal = None;
        return;
    }
    if let Some(Action::Catalogue(topic)) = click {
        selection.screen = Screen::Office;
        selection.office = OfficePage::Catalogue(topic);
        city.open_page(topic);
        return;
    }
    if pressed(Bind::Mail) || click == Some(Action::Mail) {
        selection.screen = if matches!(selection.screen, Screen::Mail(_)) {
            Screen::Map
        } else {
            Screen::Mail(0)
        };
        return;
    }
    if pressed(Bind::Incident) && selection.screen == Screen::Map {
        if let Some(d) = city
            .campaign
            .districts()
            .get(selection.selected(&city.campaign))
            && let Some(a) = city.campaign.incident(d.id)
        {
            selection.screen = Screen::File(a.location.building());
        }
        return;
    }
    if let Screen::File(site) = selection.screen {
        let order = match click {
            Some(Action::Raid(goal)) => Some(goal),
            _ => Goal::ALL
                .into_iter()
                .zip(DISTRICTS)
                .find(|&(_, key)| pressed(key))
                .map(|(goal, _)| goal),
        };
        if let Some(goal) = order {
            city.refusal = city.campaign.can_raid(site, goal).err();
            if city.refusal.is_none()
                && let Some(lineup) = city.campaign.roster().lineup(city.campaign.day())
            {
                selection.squad = lineup.members().map(|s| s.id).collect();
                selection.screen = Screen::Squad(Errand::Raid(site, goal));
            }
            return;
        }
    }
    let mut chosen = None;
    let mut raid = None;
    let mut click = click;
    if let Screen::Squad(errand) = selection.screen {
        if keys.just_pressed(BACK) || click == Some(Action::Back) {
            selection.screen = match errand {
                Errand::Case(_) => Screen::Map,
                Errand::Raid(site, _) => Screen::File(site),
            };
            city.refusal = None;
            return;
        }
        let roster = city.campaign.roster();
        let toggle = match click {
            Some(Action::Toggle(id)) => Some(id),
            _ => DISTRICTS
                .iter()
                .position(|&key| pressed(key))
                .and_then(|i| roster.members().get(i))
                .map(|m| m.soldier.id),
        };
        if let Some(id) = toggle {
            if let Some(slot) = selection.squad.iter().position(|&s| s == id) {
                selection.squad.remove(slot);
            } else if selection.squad.len() < sim::soldiers::FIELD_SIZE
                && roster
                    .members()
                    .iter()
                    .any(|m| m.soldier.id == id && m.ready_day <= city.campaign.day())
            {
                selection.squad.push(id);
            }
            return;
        }
        if selection.squad.is_empty()
            || !(keys.just_pressed(CONFIRM) || click == Some(Action::Deploy))
        {
            return;
        }
        chosen = Some(std::mem::take(&mut selection.squad));
        selection.screen = Screen::Map;
        let index = match errand {
            Errand::Case(index) => Some(index),
            Errand::Raid(site, goal) => {
                raid = Some((site, goal));
                let mut districts = city.campaign.districts().iter();
                districts.position(|d| d.id == site.district())
            }
        };
        click = index.map(Action::Launch);
    }
    if selection.screen != Screen::Map {
        if keys.just_pressed(BACK) || pressed(Bind::Landmarks) || click == Some(Action::Back) {
            match (selection.screen, selection.office) {
                (Screen::Office, OfficePage::History(id, _))
                    if (id == sim::soldiers::TOMAS
                        && city.campaign.changed() == sim::city::Changed::Tomas)
                        || city
                            .campaign
                            .roster()
                            .missing()
                            .iter()
                            .any(|(s, _)| s.id == id) =>
                {
                    selection.office = OfficePage::Roster;
                }
                (Screen::Office, OfficePage::History(id, _)) => {
                    selection.office = city
                        .campaign
                        .memorial()
                        .position(|entry| entry.agent == id)
                        .map_or(OfficePage::Person(id), |i| {
                            OfficePage::Memorial(i / hud::MEMORIAL_PAGE)
                        })
                }
                (
                    Screen::Office,
                    OfficePage::Directory
                    | OfficePage::Rooms(_)
                    | OfficePage::Laboratory
                    | OfficePage::Research(_)
                    | OfficePage::Staff(_)
                    | OfficePage::Outposts
                    | OfficePage::Sharing(..)
                    | OfficePage::Board { .. }
                    | OfficePage::Captives(_)
                    | OfficePage::Statements(_)
                    | OfficePage::Lender
                    | OfficePage::Factions(_)
                    | OfficePage::Returnees
                    | OfficePage::Senate
                    | OfficePage::Inspectors
                    | OfficePage::Memorial(_)
                    | OfficePage::OneAway(_)
                    | OfficePage::Catalogue(_)
                    | OfficePage::Person(_),
                ) => selection.office = OfficePage::Roster,
                _ => selection.screen = Screen::Map,
            }
            return;
        }
        let next = pressed(Bind::Next) || click == Some(Action::Next);
        let previous = pressed(Bind::Previous) || click == Some(Action::Previous);
        if selection.screen == Screen::Office {
            if click == Some(Action::Directory) {
                selection.office = OfficePage::Directory;
                city.refusal = None;
                return;
            }
            if matches!(
                selection.office,
                OfficePage::Roster
                    | OfficePage::Knacks
                    | OfficePage::Fieldwork
                    | OfficePage::Streetcraft
                    | OfficePage::Talents(_)
                    | OfficePage::Directory
            ) && (click == Some(Action::Rooms) || keys.just_pressed(CONFIRM))
            {
                selection.office = OfficePage::Rooms(0);
                return;
            }
            if let OfficePage::Rooms(i) = selection.office {
                if (click == Some(Action::Visit) || keys.just_pressed(CONFIRM))
                    && let Some((desk, _)) = office::desk(&city.campaign, i).1
                {
                    use office::Desk;
                    match desk {
                        Desk::Mail => selection.screen = Screen::Mail(0),
                        Desk::Staff => selection.office = OfficePage::Knacks,
                        Desk::Restoration => selection.office = OfficePage::Roster,
                        Desk::Lab => selection.office = OfficePage::Laboratory,
                        Desk::Board => selection.office = hud::board::opening(&city.campaign),
                        Desk::Captives => selection.office = OfficePage::Captives(0),
                        Desk::Catalogue => {
                            let topic = city.bookmarks.opening(&city.campaign);
                            city.open_page(topic);
                            selection.office = OfficePage::Catalogue(topic);
                        }
                    }
                } else if next || previous {
                    let count = office::views(&city.campaign);
                    selection.office =
                        OfficePage::Rooms((i + if next { 1 } else { count - 1 }) % count);
                }
                return;
            }
            if click == Some(Action::Laboratory) {
                selection.office = OfficePage::Laboratory;
                return;
            }
            if click == Some(Action::ResearchDesk) {
                selection.office = OfficePage::Research(hud::Shelf::default());
                city.refusal = None;
                return;
            }
            if click == Some(Action::Staff) {
                selection.office = OfficePage::Staff(0);
                city.refusal = None;
                return;
            }
            if click == Some(Action::Outposts) {
                selection.office = OfficePage::Outposts;
                city.refusal = None;
                return;
            }
            if let Some(Action::Sharing(finding)) = click {
                selection.office = hud::sharing::opening(&city.campaign, finding);
                city.refusal = None;
                return;
            }
            if let Some(Action::Recipients(finding, faction)) = click {
                selection.office = OfficePage::Sharing(finding, Some(faction));
                return;
            }
            if let Some(Action::Share(finding, faction, payment)) = click {
                city.refusal = city.campaign.share(finding, faction, payment).err();
                if city.refusal.is_none()
                    && let Some(slot) = save.as_mut()
                {
                    slot.share(finding, faction, payment);
                }
                return;
            }
            if click == Some(Action::CaseBoard) {
                selection.office = hud::board::opening(&city.campaign);
                city.refusal = None;
                return;
            }
            if let OfficePage::Board {
                board,
                question,
                page,
            } = selection.office
                && click != Some(Action::Wait)
            {
                let threads = board.threads();
                let step = |n: usize| (question + n) % threads.len();
                let (mut chosen, mut shown) = (question, page);
                match click {
                    Some(Action::Board(other)) => {
                        selection.office = OfficePage::Board {
                            board: other,
                            question: 0,
                            page: 0,
                        };
                        return;
                    }
                    Some(Action::Thread(thread)) => {
                        chosen = threads.iter().position(|&t| t == thread).unwrap_or(0);
                    }
                    Some(Action::MoreEvidence) => shown += 1,
                    Some(Action::TestLink(link)) => {
                        city.refusal = city.campaign.test_link(link).err();
                        if city.refusal.is_none()
                            && let Some(slot) = save.as_mut()
                        {
                            slot.test_link(link);
                        }
                    }
                    _ if next => chosen = step(1),
                    _ if previous => chosen = step(threads.len() - 1),
                    _ => {}
                }
                selection.office = OfficePage::Board {
                    board,
                    question: chosen,
                    page: shown,
                };
                return;
            }
            if click == Some(Action::Captives) {
                selection.office = OfficePage::Captives(0);
                return;
            }
            if click == Some(Action::Statements) {
                selection.office = OfficePage::Statements(0);
                city.refusal = None;
                return;
            }
            if click == Some(Action::Factions) {
                selection.office = hud::allies::opening(&city.campaign);
                city.refusal = None;
                return;
            }
            if let Some(Action::Ally(pact)) = click {
                city.refusal = city.agree(pact).err();
                if city.refusal.is_none()
                    && let Some(slot) = save.as_mut()
                {
                    slot.pact(pact);
                }
                return;
            }
            if click == Some(Action::Lender) {
                selection.office = OfficePage::Lender;
                city.refusal = None;
                return;
            }
            let deal = match click {
                Some(Action::Borrow) => Some(Deal::Borrow),
                Some(Action::Repay) => Some(Deal::Repay),
                Some(Action::Expose(verdict)) => Some(Deal::Settle(verdict)),
                _ => None,
            };
            if let Some(deal) = deal {
                city.refusal = deal.carry_out(&mut city.campaign).err();
                if city.refusal.is_none()
                    && let Some(slot) = save.as_mut()
                {
                    slot.deal(deal);
                }
                return;
            }
            if let OfficePage::Statements(index) = selection.office {
                if let Some(Action::UseStatement(id, how)) = click {
                    city.refusal = city.campaign.use_statement(id, how).err();
                    if city.refusal.is_none()
                        && let Some(slot) = save.as_mut()
                    {
                        slot.use_statement(id, how);
                    }
                }
                let count = city.campaign.statements().len();
                selection.office = turn_page(index, count, next, previous)
                    .map_or(OfficePage::Roster, OfficePage::Statements);
                return;
            }
            if let OfficePage::Captives(index) = selection.office {
                if let Some(Action::Question(id)) = click {
                    city.refusal = city.campaign.question(id).err();
                    if city.refusal.is_none()
                        && let Some(slot) = save.as_mut()
                    {
                        slot.question(id);
                    }
                }
                if let Some(Action::Settle(id, fate)) = click {
                    city.refusal = city.campaign.settle_captive(id, fate).err();
                    if city.refusal.is_none()
                        && let Some(slot) = save.as_mut()
                    {
                        slot.settle_captive(id, fate);
                    }
                }
                let count = city.campaign.captives().len();
                selection.office = turn_page(index, count, next, previous)
                    .map_or(OfficePage::Roster, OfficePage::Captives);
                return;
            }
            if selection.office == OfficePage::Returnees {
                if (click == Some(Action::SuppressLink) || keys.just_pressed(CONFIRM))
                    && city.campaign.can_suppress_link().is_ok()
                {
                    city.refusal = city.campaign.suppress_link().err();
                    if city.refusal.is_none()
                        && let Some(slot) = save.as_mut()
                    {
                        slot.suppress_link();
                    }
                } else if (click == Some(Action::ScreenPatients) || keys.just_pressed(CONFIRM))
                    && matches!(city.campaign.assessment(), sim::city::Research::Complete(_))
                    && matches!(city.campaign.screening(), sim::city::Research::Recovered(_))
                {
                    city.refusal = city.campaign.screen_patients().err();
                    if city.refusal.is_none()
                        && let Some(slot) = save.as_mut()
                    {
                        slot.screen_patients();
                    }
                } else if (click == Some(Action::AssessExposure) || keys.just_pressed(CONFIRM))
                    && matches!(
                        city.campaign.assessment(),
                        sim::city::Research::Recovered(_)
                    )
                {
                    city.refusal = city.campaign.assess_exposure().err();
                    if city.refusal.is_none()
                        && let Some(slot) = save.as_mut()
                    {
                        slot.assess_exposure();
                    }
                }
                return;
            }
            if (click == Some(Action::Returnees) || pressed(Bind::One))
                && matches!(
                    selection.office,
                    OfficePage::Roster
                        | OfficePage::Knacks
                        | OfficePage::Fieldwork
                        | OfficePage::Streetcraft
                        | OfficePage::Talents(_)
                        | OfficePage::Laboratory
                        | OfficePage::Directory
                )
                && city.campaign.returnees().is_some()
            {
                selection.office = OfficePage::Returnees;
                city.refusal = None;
                return;
            }
            if click == Some(Action::OneAway)
                || (selection.office == OfficePage::Roster
                    && pressed(Bind::Three)
                    && hud::discovery::available(city.campaign.roster()))
            {
                selection.office = OfficePage::OneAway(0);
                return;
            }
            if click == Some(Action::Memorial) {
                selection.office = OfficePage::Memorial(0);
                return;
            }
            if click == Some(Action::Inspectors) {
                selection.office = OfficePage::Inspectors;
                return;
            }
            if let Some(Action::History(id, page)) = click {
                selection.office = OfficePage::History(id, page);
                return;
            }
            if let Some(Action::Personnel(id)) = click {
                selection.office = OfficePage::Person(id);
                return;
            }
            if click == Some(Action::Roster) {
                selection.office = OfficePage::Roster;
                return;
            }
            if next || previous {
                selection.office = match selection.office {
                    page @ (OfficePage::Senate
                    | OfficePage::Laboratory
                    | OfficePage::Sharing(..)
                    | OfficePage::Lender
                    | OfficePage::Outposts) => page,
                    OfficePage::Factions(faction) => hud::allies::adjacent(faction, next),
                    OfficePage::Staff(page) => {
                        let count = city.campaign.staff().len();
                        let pages = count.div_ceil(hud::bureau::STAFF_PAGE).max(1);
                        OfficePage::Staff((page + if next { 1 } else { pages - 1 }) % pages)
                    }
                    OfficePage::Research(shelf) => {
                        OfficePage::Research(shelf.other(&city.campaign).unwrap_or(shelf))
                    }
                    OfficePage::OneAway(page) => {
                        let pages = hud::discovery::pages(city.campaign.roster());
                        OfficePage::OneAway((page + if next { 1 } else { pages - 1 }) % pages)
                    }
                    OfficePage::Memorial(page) => {
                        let pages = city
                            .campaign
                            .memorial()
                            .count()
                            .div_ceil(hud::MEMORIAL_PAGE)
                            .max(1);
                        OfficePage::Memorial((page + if next { 1 } else { pages - 1 }) % pages)
                    }
                    OfficePage::Knacks if next => OfficePage::Fieldwork,
                    OfficePage::Fieldwork if previous => OfficePage::Knacks,
                    OfficePage::Fieldwork => OfficePage::Streetcraft,
                    OfficePage::Streetcraft if previous => OfficePage::Fieldwork,
                    OfficePage::Streetcraft => OfficePage::Talents(0),
                    OfficePage::Talents(0) if previous => OfficePage::Streetcraft,
                    OfficePage::Talents(i) if previous => OfficePage::Talents(i - 1),
                    OfficePage::Talents(i)
                        if i + 1 < 4 + city.campaign.roster().members().len().max(1) =>
                    {
                        OfficePage::Talents(i + 1)
                    }
                    OfficePage::Talents(_) if city.campaign.roster().losses() > 0 => {
                        OfficePage::Memorial(0)
                    }
                    page @ OfficePage::Talents(_) => page,
                    OfficePage::History(id, page) => {
                        let pages = city
                            .campaign
                            .history(id)
                            .count()
                            .div_ceil(hud::HISTORY_PAGE)
                            .max(1);
                        let step = if next { 1 } else { pages - 1 };
                        OfficePage::History(id, (page + step) % pages)
                    }
                    OfficePage::Catalogue(topic) => {
                        let topic = hud::adjacent_topic(&city.campaign, topic, next);
                        city.open_page(topic);
                        OfficePage::Catalogue(topic)
                    }
                    OfficePage::Person(id) => hud::adjacent_file(&city.campaign, id, next),
                    OfficePage::Roster if previous => {
                        let c = &city.campaign;
                        let roster = c.roster();
                        roster
                            .candidate(c.day())
                            .or_else(|| roster.members().first().map(|m| m.soldier))
                            .map_or(OfficePage::Roster, |s| OfficePage::Person(s.id))
                    }
                    _ if next => OfficePage::Knacks,
                    _ => OfficePage::Roster,
                };
                return;
            }
            let aid = city.campaign.aid_available();
            match click {
                Some(Action::Recruit) => match city.campaign.recruit() {
                    Ok(soldier) => {
                        selection.office = OfficePage::Roster;
                        city.refusal = None;
                        if let Some(slot) = save.as_mut() {
                            slot.recruit(soldier.id, aid)
                        }
                    }
                    Err(error) => city.refusal = Some(error),
                },
                Some(Action::StudyVatborn) => {
                    city.refusal = city.campaign.study_vatborn().err();
                    if city.refusal.is_none()
                        && let Some(slot) = save.as_mut()
                    {
                        slot.study_vatborn();
                    }
                }
                Some(Action::StudyHeatOrgan) => {
                    city.refusal = city.campaign.study_heat_organ().err();
                    if city.refusal.is_none()
                        && let Some(slot) = save.as_mut()
                    {
                        slot.study_heat_organ();
                    }
                }
                Some(Action::Research(project)) => {
                    city.refusal = city.campaign.research(project).err();
                    if city.refusal.is_none()
                        && let Some(slot) = save.as_mut()
                    {
                        slot.research(project);
                    }
                }
                Some(Action::License(pattern)) => {
                    city.refusal = city.campaign.license_pattern(pattern).err();
                    if city.refusal.is_none()
                        && let Some(slot) = save.as_mut()
                    {
                        slot.license(pattern);
                    }
                }
                Some(Action::Employ(profession)) => match city.campaign.employ(profession) {
                    Ok(employee) => {
                        city.refusal = None;
                        if let Some(slot) = save.as_mut() {
                            slot.employ(employee.id);
                        }
                    }
                    Err(error) => city.refusal = Some(error),
                },
                Some(Action::LetGo(id)) => {
                    city.refusal = city.campaign.let_go(id).err();
                    if city.refusal.is_none()
                        && let Some(slot) = save.as_mut()
                    {
                        slot.let_go(id);
                    }
                }
                Some(Action::Lease(outpost)) => {
                    city.refusal = city.campaign.lease(outpost).err();
                    if city.refusal.is_none()
                        && let Some(slot) = save.as_mut()
                    {
                        slot.lease(outpost);
                    }
                }
                Some(Action::EndLease(outpost)) => {
                    city.refusal = city.campaign.end_lease(outpost).err();
                    if city.refusal.is_none()
                        && let Some(slot) = save.as_mut()
                    {
                        slot.end_lease(outpost);
                    }
                }
                Some(Action::Graft(id)) => {
                    city.refusal = city.campaign.graft(id).err();
                    if city.refusal.is_none()
                        && let Some(slot) = save.as_mut()
                    {
                        slot.graft(id);
                    }
                }
                Some(Action::Restore(room)) => {
                    city.refusal = city.campaign.restore(room).err();
                    if city.refusal.is_none()
                        && let Some(slot) = save.as_mut()
                    {
                        slot.order(room);
                    }
                }
                Some(Action::Dig) => {
                    city.refusal = city.campaign.dig().err();
                    if city.refusal.is_none()
                        && let Some(slot) = save.as_mut()
                    {
                        slot.dig();
                    }
                }
                Some(Action::Build(depth, room)) => {
                    city.refusal = city.campaign.build(depth, room).err();
                    if city.refusal.is_none()
                        && let Some(slot) = save.as_mut()
                    {
                        slot.build(depth, room);
                    }
                }
                Some(Action::Wait) => {
                    let events = city.campaign.wait();
                    if events.is_ok()
                        && let Some(slot) = save.as_mut()
                    {
                        slot.wait();
                    }
                    city.record(events);
                    selection.reset_news();
                }
                _ => {}
            }
            return;
        }
        if next || previous {
            let shift = |i: usize, n: usize| if next { (i + 1) % n } else { (i + n - 1) % n };
            selection.screen = match selection.screen {
                Screen::Tour(i) => Screen::Tour(shift(i, Building::LANDMARKS.len())),
                Screen::File(site) => {
                    let sites: Vec<_> = Building::all()
                        .filter(|b| b.district() == site.district())
                        .collect();
                    let index = sites
                        .iter()
                        .position(|b| *b == site)
                        .expect("registered building");
                    Screen::File(sites[shift(index, sites.len())])
                }
                Screen::Mail(i) => Screen::Mail(shift(i, city.news.len().max(1))),
                Screen::Map | Screen::Office | Screen::Squad(_) | Screen::Playtests { .. } => {
                    Screen::Map
                }
            };
            return;
        }
        if click == Some(Action::StandAside) {
            let outcome = city.campaign.stand_aside();
            if outcome.is_ok()
                && let Some(slot) = save.as_mut()
            {
                slot.stand_aside();
            }
            city.record(outcome);
            *selection = Selection::default();
            return;
        }
        // Dossiers can only dispatch to the incident shown on the open file.
        if let (Screen::File(site), Some(Action::Launch(index) | Action::Review(index))) =
            (selection.screen, click)
            && let Some(d) = city.campaign.districts().get(index)
            && city
                .campaign
                .incident(d.id)
                .is_some_and(|a| a.location.building() == site)
        {
            selection.screen = Screen::Map;
        } else {
            return;
        }
    }
    if pressed(Bind::Landmarks) || click == Some(Action::Landmarks) {
        selection.screen = Screen::Tour(0);
        return;
    }
    let action = if matches!(click, Some(Action::Launch(_) | Action::Review(_))) {
        click
    } else if pressed(Bind::Wait) {
        Some(Action::Wait)
    } else {
        DISTRICTS
            .iter()
            .position(|k| pressed(*k))
            .map(Action::Launch)
            .or(click)
    };
    let index = match action {
        Some(Action::Select(i)) => {
            selection.index = Some(i);
            city.refusal = None;
            return;
        }
        Some(Action::Wait) => {
            let outcome = city.campaign.wait();
            if let Ok(events) = &outcome {
                if let Some(slot) = save.as_mut() {
                    slot.wait();
                }
                if !still && !roots.is_empty() {
                    commands.insert_resource(day::Passing::new(events));
                }
            }
            city.record(outcome);
            *selection = Selection::default();
            return;
        }
        Some(Action::News) => {
            selection.news = (selection.news + 1) % city.news.len().max(1);
            return;
        }
        Some(Action::Heat) => {
            selection.heat = !selection.heat;
            return;
        }
        Some(Action::Launch(i) | Action::Review(i)) => i,
        _ => return,
    };
    let Some(district) = city.campaign.districts().get(index).map(|d| d.id) else {
        return;
    };
    selection.index = Some(index);
    let Some(mut sim) = sim else { return };
    let c = &city.campaign;
    if chosen.is_none()
        && let Some(case) = c.incident(district)
        && let Some(lineup) = c.roster().lineup(c.day())
        && (case.early_ward.is_some() || case.third_shift.is_some() || case.two_taps.is_some() || case.graft == Some(Graft::Bulwark) || case.contact.is_some()
            || matches!(action, Some(Action::Review(_)))
            // Keep the opportunity to hold back a reserve on larger teams.
            || lineup.members().count() > sim::soldiers::STARTING_AGENTS)
    {
        selection.squad = lineup.members().map(|s| s.id).collect();
        selection.screen = Screen::Squad(Errand::Case(index));
        city.refusal = None;
        return;
    }
    let plan = match chosen {
        Some(ids) if let Some((site, goal)) = raid => city.campaign.raid(site, goal, &ids),
        Some(ids) => city.campaign.launch_with_squad(district, &ids),
        None => city.campaign.launch(district),
    };
    match plan {
        Ok(plan) => {
            city.refusal = None;
            city.news.clear();
            // Headless dispatch can enable battle input in this same frame.
            // Consume the district shortcut before it can select a shot mode.
            if let Some(&key) = DISTRICTS.get(index) {
                keys.clear_just_pressed(bindings.key(key));
            }
            sim.launch_campaign(plan, &city.campaign);
            if let Some(mut fog) = fog {
                *fog = FogMemory::default();
            }
            results.0 = None;
            if roots.is_empty() {
                commands.remove_resource::<BattlePaused>();
            } else {
                commands.insert_resource(view::Flight::new(plan.location.building()));
            }
        }
        Err(e) => city.refusal = Some(e),
    }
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
        use CityEvent::{RaidWarning, RaidersArrived};
        events.sort_by_key(|e| match e {
            RaidWarning(_) | RaidersArrived(_) => 0,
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

/// The page to show after a key or a choice, or `None` once there are none left.
fn turn_page(index: usize, count: usize, next: bool, previous: bool) -> Option<usize> {
    let last = count.checked_sub(1)?;
    Some(match index {
        i if next => (i + 1) % count,
        i if previous => (i + last) % count,
        i => i.min(last),
    })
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
        CityEvent::RequestMade(_)
        | CityEvent::RequestDone(_)
        | CityEvent::RequestBroken { .. }
        | CityEvent::RequestWithdrawn(_)
        | CityEvent::AllianceMade(_)
        | CityEvent::AllianceEnded { .. }
        | CityEvent::FavourUsed { .. }
        | CityEvent::LoanLost { .. }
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
mod tests {
    use super::*;
    use crate::results::prototype_faction_names;

    #[test]
    fn the_map_lists_every_district_with_its_owner_heat_and_incident() {
        let city = CityLayer::prototype();
        let lines = city_lines(&city, &prototype_faction_names());
        assert_eq!(lines[0], "DAYMARK, day 1");
        let rows: Vec<_> = lines.iter().filter(|l| l.contains(": heat ")).collect();
        assert_eq!(rows.len(), 4);
        assert!(rows[0].starts_with("  1  Hub (Wellspring Authority): heat 0"));
        assert_eq!(
            rows.iter().filter(|l| l.contains("INCIDENT")).count(),
            2,
            "{rows:?}"
        );
        assert!(lines.iter().any(|l| l.starts_with("  New incident in ")));
    }

    #[test]
    fn a_refusal_is_explained() {
        let mut city = CityLayer::prototype();
        city.refusal = Some(CityError::DistrictClosed);
        let lines = city_lines(&city, &FactionNames::default());
        assert!(lines.contains(&"Refused: a Pax Mutual inquiry keeps us out".to_string()));
    }

    fn city_app() -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
                std::time::Duration::from_millis(100),
            ))
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<ButtonInput<MouseButton>>()
            .insert_resource(BattleSim::new(sim::prototype_map::prototype_state()))
            .add_plugins(CityPlugin);
        let mut window = Window::default();
        window.set_cursor_position(Some(Vec2::splat(30.)));
        app.world_mut().spawn(window);
        app.world_mut().spawn(view::CityRoot);
        app.update();
        app
    }

    // Stand in for layout only. Exercise the actual HUD buttons and hit tests.
    #[track_caller]
    fn skip_night(app: &mut App) {
        if app.world().contains_resource::<day::Passing>() {
            app.world_mut().remove_resource::<day::Passing>();
            app.update();
        }
    }

    /// Press a button on the map, past any night still playing.
    #[track_caller]
    fn click(app: &mut App, action: Action) {
        skip_night(app);
        press(app, action);
        if action == Action::Wait {
            skip_night(app);
        }
    }

    #[track_caller]
    fn press(app: &mut App, action: Action) {
        let world = app.world_mut();
        let mut buttons = world.query::<(&Action, &mut ComputedNode, &mut UiGlobalTransform)>();
        let (_, mut node, mut transform) = buttons
            .iter_mut(world)
            .find(|(button, ..)| **button == action)
            .expect("visible control");
        node.size = Vec2::splat(20.);
        *transform = UiGlobalTransform::from_xy(30., 30.);
        world
            .resource_mut::<ButtonInput<MouseButton>>()
            .press(MouseButton::Left);
        app.update();
        app.world_mut()
            .resource_mut::<ButtonInput<MouseButton>>()
            .reset_all();
    }

    #[test]
    fn a_key_ends_the_night_without_waiting_another_day() {
        let mut app = city_app();
        let start = app.world().resource::<CityLayer>().campaign.day();
        let day = |app: &App| app.world().resource::<CityLayer>().campaign.day() - start;
        let playing = |app: &App| app.world().contains_resource::<day::Passing>();
        let space = |app: &mut App| {
            app.world_mut()
                .resource_mut::<ButtonInput<KeyCode>>()
                .press(KeyCode::Space);
            app.update();
            app.world_mut()
                .resource_mut::<ButtonInput<KeyCode>>()
                .reset_all();
            app.update();
        };
        space(&mut app);
        assert!(playing(&app));
        assert_eq!(day(&app), 1);
        // The map's buttons are away, and the next press only skips.
        let world = app.world_mut();
        assert_eq!(world.query::<&Action>().iter(world).count(), 0);
        space(&mut app);
        assert!(!playing(&app));
        assert_eq!(day(&app), 1);
        space(&mut app);
        assert_eq!(day(&app), 2);
        // Left alone, the day ends by itself.
        for _ in 0..200 {
            app.update();
        }
        assert!(!playing(&app));
        assert_eq!(day(&app), 2);
        // Without title and map animation there is nothing to skip.
        app.insert_resource(title::Preferences {
            still: true,
            ..default()
        });
        space(&mut app);
        assert!(!playing(&app));
        assert_eq!(day(&app), 3);
    }

    /// Win the mission under way, killing its enemies or taking every one alive.
    fn win(battle: &mut BattleSim, alive: bool) {
        use sim::battle::{Command, Side};
        use sim::soldiers::Down;
        // Isolate filing from enemy tactics. Patrols wait while the squad
        // approaches each occupied cell and issues legal orders.
        for _ in 0..400 {
            let b = battle.battle().unwrap();
            if b.outcome().is_some() {
                break;
            }
            let unit = b.active().unwrap();
            let actor = b.unit(unit).unwrap();
            let grid = battle.state().grid();
            let cmd = if actor.side() != Side::Squad {
                Command::EndTurn
            } else if b.holds_field() {
                Command::Secure { unit }
            } else {
                let enemies = || {
                    b.units()
                        .filter(|u| u.side() == Side::Enemy && u.down() != Some(Down::Restrained))
                };
                enemies()
                    .flat_map(|u| {
                        let target = u.id();
                        if alive {
                            [
                                Command::Restrain { unit, target },
                                Command::Subdue { unit, target },
                            ]
                        } else {
                            [
                                Command::Shoot { unit, target },
                                Command::Attack { unit, target },
                            ]
                        }
                    })
                    .find(|&cmd| b.check(grid, cmd).is_ok())
                    .or_else(|| {
                        enemies()
                            .filter_map(|u| {
                                sim::path::find_path(grid, actor.pos(), u.pos(), |p| {
                                    p != u.pos() && !b.grid_free(p)
                                })
                            })
                            .min_by_key(|p| p.cost)
                            .and_then(|p| p.steps.first().copied())
                            .map(|to| Command::Move { unit, to })
                            .filter(|&cmd| b.check(grid, cmd).is_ok())
                    })
                    .unwrap_or(Command::EndTurn)
            };
            battle.send(cmd);
            assert_eq!(battle.refusal(), None);
        }
    }

    fn hud_text(app: &mut App) -> Vec<String> {
        let world = app.world_mut();
        let mut text = world.query::<&Text>();
        text.iter(world).map(|t| t.0.clone()).collect()
    }

    #[test]
    fn directory_opens_each_desk_without_issuing_orders() {
        let app = city_app();
        let city = app.world().resource::<CityLayer>();
        let c = &city.campaign;
        let applicant = c.roster().candidate(c.day()).unwrap().id;
        for action in [
            Action::Office,
            Action::Mail,
            Action::Roster,
            Action::Staff,
            Action::Personnel(applicant),
            Action::Catalogue(city.bookmarks.opening(c)),
            Action::ResearchDesk,
            Action::Laboratory,
            Action::CaseBoard,
            Action::Outposts,
            Action::Rooms,
            Action::Back,
        ] {
            let mut app = city_app();
            let before = app.world().resource::<CityLayer>().campaign.clone();
            click(&mut app, Action::Office);
            click(&mut app, Action::Directory);
            let text = hud_text(&mut app);
            for heading in [
                "Operations",
                "Personnel",
                "Research",
                "Intelligence",
                "Facilities",
            ] {
                assert!(text.iter().any(|s| s == heading));
            }
            click(&mut app, action);
            let selection = app.world().resource::<Selection>();
            assert!(
                selection.screen != Screen::Office || selection.office != OfficePage::Directory
            );
            assert_eq!(app.world().resource::<CityLayer>().campaign, before);
        }
    }

    #[test]
    fn room_desks_open_their_own_records_without_committing_orders() {
        for room in [
            "Dispatch",
            "Quarters",
            "Workshop",
            "Laboratory",
            "Containment",
            "Caretaker",
        ] {
            let mut app = city_app();
            let before = app.world().resource::<CityLayer>().campaign.clone();
            click(&mut app, Action::Office);
            click(&mut app, Action::Rooms);
            for _ in 0..office::views(&before) {
                if hud_text(&mut app).iter().any(|text| text.starts_with(room)) {
                    break;
                }
                click(&mut app, Action::Next);
            }
            assert!(
                hud_text(&mut app).iter().any(|text| text.starts_with(room)),
                "{room}"
            );
            if room == "Caretaker" {
                let world = app.world_mut();
                assert!(
                    !world
                        .query::<&Action>()
                        .iter(world)
                        .any(|a| *a == Action::Visit)
                );
            } else {
                click(&mut app, Action::Visit);
                let page = app.world().resource::<Selection>();
                match room {
                    "Dispatch" => assert_eq!(page.screen, Screen::Mail(0)),
                    "Quarters" => assert_eq!(page.office, OfficePage::Knacks),
                    "Workshop" => assert_eq!(page.office, OfficePage::Roster),
                    "Laboratory" => assert_eq!(page.office, OfficePage::Laboratory),
                    _ => {
                        assert!(matches!(page.office, OfficePage::Catalogue(_)));
                        let read = &app.world().resource::<CityLayer>().bookmarks;
                        assert_ne!(*read, Default::default(), "the open page counts as read");
                    }
                }
            }
            assert_eq!(app.world().resource::<CityLayer>().campaign, before);
        }
    }

    #[test]
    fn playtest_buttons_cancel_and_launch_without_a_campaign_dispatch() {
        let mut app = city_app();
        let before = app.world().resource::<CityLayer>().campaign.clone();
        click(&mut app, Action::Playtests);
        click(&mut app, Action::Back);
        assert_eq!(app.world().resource::<Selection>().screen, Screen::Map);
        click(&mut app, Action::Playtests);
        click(&mut app, Action::Play(5));
        assert_eq!(app.world().resource::<CityLayer>().campaign, before);
        assert!(app.world().contains_resource::<PlayingTrial>());
        assert!(!app.world().contains_resource::<view::Flight>());
        assert!(!app.world().contains_resource::<BattlePaused>());
        assert_eq!(app.world().resource::<BattleSim>().log().len(), 178);
        assert_eq!(
            app.world_mut()
                .query::<&CityPanel>()
                .iter(app.world())
                .count(),
            0
        );
    }

    #[test]
    fn ward_labels_show_the_owner_the_contract_and_the_heat() {
        use crate::symbols::{Crest, Symbol};
        let mut app = city_app();
        app.update();
        let campaign = app.world().resource::<CityLayer>().campaign.clone();
        let world = app.world_mut();
        let drawn: Vec<String> = world
            .query_filtered::<&Name, With<ImageNode>>()
            .iter(world)
            .map(|n| n.to_string())
            .collect();
        for d in campaign.districts() {
            if let Some(crest) = Crest::of(d.owner) {
                assert!(drawn.contains(&format!("{crest:?} crest")), "{}", d.name);
            }
            if let Some(a) = campaign.incident(d.id) {
                let contract = format!("{:?}", Symbol::contract(a.task));
                assert!(drawn.contains(&contract), "{contract}: {drawn:?}");
            }
        }
        // One on each label, and one beside the word in the panel below.
        let heat = drawn.iter().filter(|n| *n == "Heat").count();
        assert_eq!(heat, campaign.districts().len() + 1);
    }

    #[test]
    fn a_dossier_carries_vigils_mark_the_owner_and_the_contract() {
        use crate::symbols::{Crest, Symbol};
        let mut app = city_app();
        let campaign = app.world().resource::<CityLayer>().campaign.clone();
        let (d, case) = campaign
            .districts()
            .iter()
            .find_map(|d| Some((d, campaign.incident(d.id)?)))
            .unwrap();
        let site = case.location.building();
        app.world_mut().resource_mut::<Selection>().screen = Screen::File(site);
        app.update();
        let world = app.world_mut();
        let drawn: Vec<String> = world
            .query_filtered::<&Name, With<ImageNode>>()
            .iter(world)
            .map(|n| n.to_string())
            .collect();
        let owner = Crest::of(site.owner(d.owner)).unwrap();
        let contract = Symbol::contract(case.task);
        for name in [
            "Vigil crest".into(),
            format!("{owner:?} crest"),
            format!("{contract:?}"),
            "Heat".into(),
            "Spread".into(),
            "Standing".into(),
        ] {
            assert!(drawn.contains(&name), "no {name} in {drawn:?}");
        }
    }

    #[test]
    fn one_away_groups_agents_and_partners_without_filing_again() {
        use sim::{
            battle::{Battle, Side, Unit},
            civilians::{Civilian, CivilianId},
            grid::{GridPos, TileGridBuilder},
            replay::SimState,
            turn::UnitId,
        };
        let mut app = city_app();
        click(&mut app, Action::Office);
        let world = app.world_mut();
        assert!(
            !world
                .query::<&Action>()
                .iter(world)
                .any(|&a| a == Action::OneAway)
        );

        // Four returns together, twice with a news crew. Use the same service
        // records that the field report supplies, without running enemy turns.
        let mut c = Campaign::prototype().0;
        for day in 0..4 {
            let district = c
                .districts()
                .iter()
                .find(|d| c.incident(d.id).is_some())
                .unwrap()
                .id;
            let plan = c.launch(district).unwrap();
            let lineup = plan.lineup.unwrap();
            let at = |x| GridPos { x, y: 1, z: 0 };
            let mut agents: Vec<_> = (1..=lineup.members().count() as u16)
                .map(|i| Unit::new(UnitId(i), Side::Squad, at(i), 10, 80 - 10 * i as u8))
                .collect();
            agents.push(Unit::new(
                UnitId(10),
                Side::Enemy,
                GridPos { x: 2, y: 2, z: 0 },
                1,
                1,
            ));
            let crew = if day < 2 {
                vec![Civilian::press(CivilianId(1), at(0))]
            } else {
                Vec::new()
            };
            let mut battle = Battle::with_civilians(agents, crew).with_lineup(lineup);
            let mut grid = TileGridBuilder::new(8, 3, 1).build();
            battle
                .apply(&mut grid, sim::battle::Command::EndTurn)
                .unwrap();
            battle
                .apply(
                    &mut grid,
                    sim::battle::Command::Attack {
                        unit: UnitId(2),
                        target: UnitId(10),
                    },
                )
                .unwrap();
            let state = SimState::mission(grid, 1, battle, 0);
            let mut report = sim::results::mission_report(&state, plan.context);
            report.field = None;
            c.debrief(&report).unwrap();
        }
        app.world_mut().resource_mut::<CityLayer>().campaign = c.clone();
        app.update();
        click(&mut app, Action::OneAway);
        let world = app.world_mut();
        let labels: Vec<_> = world
            .query::<&Text>()
            .iter(world)
            .map(|t| t.as_str())
            .collect();
        assert!(
            labels.contains(&"Next  ·  End a turn beside a reporter. Win with the crew unharmed.")
        );
        assert!(labels.contains(&"Next  ·  Return from one more mission together."));
        assert_eq!(
            labels
                .iter()
                .filter(|t| t.starts_with("Press Liaison   2/3"))
                .count(),
            1
        );
        assert_eq!(
            labels
                .iter()
                .filter(|t| t.starts_with("Old Routine   4/5"))
                .count(),
            1
        );
        assert!(labels.contains(&"Reward  ·  Exchange turns before acting."));
        let members = c.roster().members();
        for (i, a) in members.iter().enumerate() {
            for b in &members[i + 1..] {
                let pair = format!("{} + {}", a.soldier.id.name(), b.soldier.id.name());
                assert_eq!(labels.iter().filter(|t| t.contains(&pair)).count(), 1);
            }
        }
        assert!(
            world
                .query_filtered::<&Name, With<ImageNode>>()
                .iter(world)
                .any(|n| n.as_str() == "Press Liaison")
        );
        click(&mut app, Action::Roster);
        assert_eq!(
            app.world().resource::<Selection>().office,
            OfficePage::Roster
        );
        for (key, page) in [
            (KeyCode::Digit3, OfficePage::OneAway(0)),
            (KeyCode::Escape, OfficePage::Roster),
        ] {
            app.world_mut()
                .resource_mut::<ButtonInput<KeyCode>>()
                .press(key);
            app.update();
            app.world_mut()
                .resource_mut::<ButtonInput<KeyCode>>()
                .reset_all();
            assert_eq!(app.world().resource::<Selection>().office, page);
        }
        assert_eq!(app.world().resource::<CityLayer>().campaign, c);
    }

    #[test]
    fn knack_profiles_show_progress_without_changing_the_campaign() {
        let mut app = city_app();
        let before = app.world().resource::<CityLayer>().campaign.clone();
        click(&mut app, Action::Office);
        let pages = [
            OfficePage::Knacks,
            OfficePage::Fieldwork,
            OfficePage::Streetcraft,
            OfficePage::Talents(0),
            OfficePage::Talents(1),
            OfficePage::Talents(2),
            OfficePage::Talents(3),
            OfficePage::Talents(4),
        ];
        let listed = |page: OfficePage| page.knacks().unwrap();
        let mut every: Vec<_> = pages.into_iter().flat_map(listed).copied().collect();
        every.sort_by_key(|&k| k as usize);
        assert_eq!(every, sim::soldiers::Knack::ALL);
        for (page, knack) in pages
            .into_iter()
            .flat_map(|p| listed(p).iter().map(move |&k| (p, k)))
        {
            if app.world().resource::<Selection>().office != page {
                click(&mut app, Action::Next);
            }
            assert_eq!(app.world().resource::<Selection>().office, page);
            let world = app.world_mut();
            let count = world
                .query_filtered::<&Name, With<ImageNode>>()
                .iter(world)
                .filter(|icon| icon.as_str() == knack.name())
                .count();
            assert_eq!(count, 1, "{knack:?}");
            assert!(
                world
                    .query::<&Text>()
                    .iter(world)
                    .any(|text| text.as_str() == knack.name())
            );
            let progress = format!("0/{}", knack.threshold());
            let shared = listed(page)
                .iter()
                .filter(|k| k.threshold() == knack.threshold())
                .count();
            let shown = world
                .query::<&Text>()
                .iter(world)
                .filter(|t| t.as_str() == progress)
                .count();
            assert_eq!(
                shown,
                shared * (before.roster().members().len() - usize::from(knack.shared()))
            );
        }
        for _ in 0..5 {
            click(&mut app, Action::Previous);
        }
        click(&mut app, Action::Previous);
        click(&mut app, Action::Previous);
        click(&mut app, Action::Previous);
        assert!(
            app.world_mut()
                .query::<&Action>()
                .iter(app.world())
                .any(|a| *a == Action::Recruit)
        );
        assert_eq!(app.world().resource::<CityLayer>().campaign, before);
    }

    #[test]
    fn a_late_hire_keeps_the_previewed_knack_and_older_appointments_stay_green() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("late.json");
        let load = || {
            let mut app = city_app();
            crate::saves::install(&mut app, path.clone()).unwrap();
            app.update();
            app
        };
        // Start with a real journal so every city schedule has its normal boundary.
        drop(load());
        let mut journal: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        let day = sim::soldiers::EXPERIENCED_RECRUIT_DAY;
        journal["version"] = 66.into();
        journal["history"] = serde_json::json!(vec!["Wait"; day as usize - 1]);
        journal["raids_from"] = (day + 1).into();
        std::fs::write(&path, journal.to_string()).unwrap();
        let mut app = load();
        let c = &app.world().resource::<CityLayer>().campaign;
        assert_eq!(c.day(), day);
        let s = c.roster().candidate(c.day()).unwrap();
        let k = sim::soldiers::Knack::ALL
            .into_iter()
            .find(|&k| s.knacks.has(k))
            .unwrap();
        click(&mut app, Action::Office);
        for file in [false, true] {
            if file {
                click(&mut app, Action::Personnel(s.id));
            }
            let world = app.world_mut();
            assert!(
                world
                    .query::<&Text>()
                    .iter(world)
                    .any(|t| t.contains(k.name()))
            );
        }
        click(&mut app, Action::Recruit);
        let last = |app: &App| {
            app.world()
                .resource::<CityLayer>()
                .campaign
                .roster()
                .members()
                .last()
                .unwrap()
                .soldier
        };
        assert_eq!(last(&app), s);
        assert_eq!(last(&load()), s);
        let mut old: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        old["version"] = 66.into();
        old["history"].as_array_mut().unwrap().last_mut().unwrap()["Appoint"]
            .as_object_mut()
            .unwrap()
            .remove("career_knack");
        std::fs::write(&path, old.to_string()).unwrap();
        for _ in 0..2 {
            let prior = last(&load());
            assert_eq!(prior.id, s.id);
            assert_eq!(prior.knacks, sim::soldiers::Knacks::default());
        }
    }

    #[test]
    fn personnel_files_preview_and_restore_the_same_application() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("files.json");
        let mut app = city_app();
        crate::saves::install(&mut app, path.clone()).unwrap();
        app.update();
        let before = app.world().resource::<CityLayer>().campaign.clone();
        let offer = before.roster().candidate(before.day()).unwrap();
        let bio = before.roster().biography(offer.id);
        let visible = |app: &mut App, part: &str| {
            let world = app.world_mut();
            world
                .query::<&Text>()
                .iter(world)
                .any(|line| line.contains(part))
        };
        click(&mut app, Action::Office);
        click(&mut app, Action::Personnel(offer.id));
        assert!(visible(&mut app, "APPLICATION"));
        assert!(visible(&mut app, bio.career.motive));
        assert!(visible(&mut app, "Strength +1"));
        assert!(visible(&mut app, "Resolve +1"));
        for stat in ["Aim +0", "Reflex +0", "Toughness +1"] {
            assert!(visible(&mut app, stat), "{stat}");
        }
        click(&mut app, Action::Next);
        assert!(visible(&mut app, "Mara Venn"));
        click(&mut app, Action::Previous);
        assert!(visible(&mut app, "Rin Aziz"));
        assert_eq!(before, app.world().resource::<CityLayer>().campaign);
        click(&mut app, Action::Recruit);
        let mut restored = city_app();
        crate::saves::install(&mut restored, path).unwrap();
        restored.update();
        click(&mut restored, Action::Office);
        click(&mut restored, Action::Personnel(offer.id));
        assert!(visible(&mut restored, "FIELD STAFF"));
        assert!(visible(&mut restored, bio.interest));
        let c = &restored.world().resource::<CityLayer>().campaign;
        assert_eq!(c.roster().members().last().unwrap().soldier, offer);
        assert_eq!(c.roster().biography(offer.id), bio);
    }

    #[test]
    fn rin_and_elias_survive_squad_review_restart_reload_and_debrief() {
        use sim::{
            battle::{Command, Outcome},
            grid::GridPos,
            soldiers::SoldierId,
            turn::UnitId,
        };
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("rescue.json");
        let load = || {
            let mut app = city_app();
            app.add_plugins(crate::results::ResultsPlugin);
            crate::saves::install(&mut app, path.clone()).unwrap();
            app.update();
            app
        };
        let mut app = load();
        click(&mut app, Action::Office);
        click(&mut app, Action::Recruit);
        click(&mut app, Action::Wait);
        click(&mut app, Action::Back);
        let rin = SoldierId(5);
        let before = app.world().resource::<CityLayer>().campaign.clone();
        let district = Building::Caisson.district();
        let i = before
            .districts()
            .iter()
            .position(|d| d.id == district)
            .unwrap();
        click(&mut app, Action::Select(i));
        click(&mut app, Action::Launch(i));
        assert!(
            app.world_mut()
                .query::<&Text>()
                .iter(app.world())
                .any(|t| t.contains("Elias Tan"))
        );
        click(&mut app, Action::Toggle(SoldierId(4)));
        click(&mut app, Action::Toggle(rin));
        click(&mut app, Action::Back);
        assert_eq!(app.world().resource::<CityLayer>().campaign, before);
        click(&mut app, Action::Launch(i));
        click(&mut app, Action::Toggle(SoldierId(4)));
        click(&mut app, Action::Deploy);
        let plan = app
            .world()
            .resource::<CityLayer>()
            .campaign
            .mission()
            .unwrap();
        assert_eq!(plan.lineup.unwrap().at(UnitId(4)).unwrap().id, rin);
        let mut ordinary = BattleSim::new(sim::prototype_map::prototype_state());
        ordinary.launch(
            before
                .clone()
                .launch_with_squad(district, &[1, 2, 3, 4].map(SoldierId))
                .unwrap(),
        );
        assert_eq!(ordinary.remembered_lift(), None);
        assert_eq!(ordinary.contact(), plan.contact);
        let mut app = load();
        assert_eq!(
            app.world().resource::<CityLayer>().campaign.mission(),
            Some(plan)
        );
        let mut battle = app.world_mut().resource_mut::<BattleSim>();
        battle.restart();
        assert!(battle.remembered_lift().is_some());
        // Walk the existing stairs and direct C20 out. Rin is on the team,
        // while Mara actually gives the order. No story-specific battle command.
        let lead = UnitId(1);
        let landing = GridPos { x: 12, y: 8, z: 1 };
        for _ in 0..80 {
            let b = battle.battle().unwrap();
            let grid = battle.state().grid();
            let from = b.unit(lead).unwrap().pos();
            if from == landing && b.active() == Some(lead) {
                break;
            }
            let step = sim::path::find_path(grid, from, landing, |p| !b.grid_free(p))
                .and_then(|path| path.steps.first().copied())
                .map(|to| Command::Move { unit: lead, to })
                .filter(|&order| b.check(grid, order).is_ok());
            battle.send(step.unwrap_or(Command::EndTurn));
            assert_eq!(battle.refusal(), None);
        }
        battle.send(Command::Evacuate {
            unit: lead,
            civilian: sim::objectives::STAFF,
        });
        assert_eq!(battle.refusal(), None);
        app.update();
        let mut app = load();
        let mut alternative = app.world().resource::<CityLayer>().campaign.clone();
        let mut battle = app.world_mut().resource_mut::<BattleSim>();
        let mut checked_contact = false;
        for _ in 0..320 {
            let b = battle.battle().unwrap();
            if b.outcome().is_some() {
                break;
            }
            let unit = b.active().unwrap();
            let actor = b.unit(unit).unwrap();
            let from = actor.pos();
            let grid = battle.state().grid();
            // Elias stays safe even if no agent gets out after him.
            if !checked_contact && b.primary_complete() && actor.side() == sim::battle::Side::Squad
            {
                let mut cut_off = battle.state().clone();
                sim::replay::apply(
                    &mut cut_off,
                    &sim::replay::Command::Battle(Command::Abandon { unit }),
                )
                .unwrap();
                let failed = sim::results::mission_report(&cut_off, plan.context);
                assert_eq!(failed.outcome, Some(Outcome::EnemyWon));
                assert!(failed.primary_complete());
                assert!(
                    failed
                        .assistance
                        .contains(&sim::results::Assistance::EvacuatedStaff {
                            helper: SoldierId(1)
                        })
                );
                alternative.debrief(&failed).unwrap();
                assert!(alternative.history(rin).any(|e| matches!(
                    e.event,
                    sim::city::ServiceEvent::Contact {
                        disposition: sim::city::Disposition::Rescued,
                        ..
                    }
                )));
                assert_eq!(alternative.memorial().count(), 0);
                checked_contact = true;
            }
            let command = if !b.primary_complete() || actor.side() != sim::battle::Side::Squad {
                Command::EndTurn
            } else if b.holds_field() {
                Command::Secure { unit }
            } else if grid.is_exit(from) {
                Command::Extract { unit }
            } else {
                grid.exits()
                    .iter()
                    .filter_map(|&p| sim::path::find_path(grid, from, p, |p| !b.grid_free(p)))
                    .min_by_key(|p| p.cost)
                    .and_then(|p| p.steps.first().copied())
                    .map(|to| Command::Move { unit, to })
                    .filter(|&cmd| b.check(grid, cmd).is_ok())
                    .unwrap_or(Command::EndTurn)
            };
            battle.send(command);
            assert_eq!(battle.refusal(), None);
        }
        assert!(checked_contact);
        let report = battle.dispatch(plan).unwrap().report().unwrap();
        assert_eq!(report.outcome, Some(Outcome::SquadWon));
        let old_hash = sim::replay::pre_assistance_state_hash(battle.state());
        app.world_mut().resource_mut::<MissionResults>().0 = Some(report);
        app.update();
        assert_eq!(
            app.world_mut()
                .query::<&Text>()
                .iter(app.world())
                .filter(|text| text.as_str() == "Mara directed Elias Tan to safety")
                .count(),
            1
        );
        let mara = SoldierId(1);
        assert!(
            hud_text(&mut app)
                .iter()
                .any(|t| t == "Commendation  ·  Lifesaver")
        );
        assert!(
            app.world()
                .resource::<CityLayer>()
                .campaign
                .commendations(mara)
                .is_empty()
        );
        click(&mut app, Action::Debrief(Disclosure::Suppress));
        // A current debrief must reject a hash that omits the recorded guide.
        let mut previous: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        previous["history"][2]["Debrief"]["hash"] = old_hash.into();
        let altered = folder.path().join("altered.json");
        std::fs::write(&altered, previous.to_string()).unwrap();
        assert!(crate::saves::install(&mut city_app(), altered).is_err());
        let mut restored = load();
        let c = &restored.world().resource::<CityLayer>().campaign;
        assert_eq!(*c, app.world().resource::<CityLayer>().campaign);
        assert_eq!(c.history(rin).count(), 4);
        assert_eq!(c.volunteer(c.reference(SoldierId(1))).unwrap().agent, rin);
        assert_eq!(c.volunteer(c.reference(rin)), None);
        assert_eq!(c.history(SoldierId(4)).count(), 1);
        assert_eq!(c.commendations(mara).len(), 1);
        assert!(c.commendations(rin).is_empty());
        click(&mut restored, Action::Office);
        for view in [Action::Personnel(mara), Action::History(mara, 0)] {
            click(&mut restored, view);
            assert!(
                hud_text(&mut restored)
                    .iter()
                    .any(|t| t == "Guided Elias Tan out")
            );
            let world = restored.world_mut();
            assert_eq!(
                world
                    .query_filtered::<&Name, With<ImageNode>>()
                    .iter(world)
                    .filter(|name| name.as_str() == "Lifesaver ribbon")
                    .count(),
                1
            );
        }
        click(&mut restored, Action::Back);
        click(&mut restored, Action::Roster);
        click(&mut restored, Action::Personnel(rin));
        click(&mut restored, Action::History(rin, 0));
        for phrase in [
            "Elias Tan",
            "Mara directed Elias Tan to safety",
            "Rin trusts Mara",
            "Served on the rescue team",
            "Joined the Bureau",
        ] {
            assert!(
                restored
                    .world_mut()
                    .query::<&Text>()
                    .iter(restored.world())
                    .any(|t| t.contains(phrase))
            );
        }
        // Keep the normal incident schedule. A later call for Mara's contact
        // should elicit an offer without replacing anyone in the suggested team.
        click(&mut restored, Action::Back);
        click(&mut restored, Action::Roster);
        click(&mut restored, Action::Back);
        for _ in 0..100 {
            let c = &restored.world().resource::<CityLayer>().campaign;
            if let Some(index) = c.districts().iter().position(|d| {
                c.incident(d.id)
                    .and_then(|i| i.contact)
                    .is_some_and(|p| p.agent == SoldierId(1))
            }) {
                let before = c.clone();
                let suggested: Vec<_> = c
                    .roster()
                    .lineup(c.day())
                    .unwrap()
                    .members()
                    .map(|s| s.id)
                    .collect();
                let mut resumed = load();
                click(&mut resumed, Action::Select(index));
                click(&mut resumed, Action::Launch(index));
                assert_eq!(resumed.world().resource::<Selection>().squad, suggested);
                let world = resumed.world_mut();
                let (_, parent) = world
                    .query::<(&Text, &ChildOf)>()
                    .iter(world)
                    .find(|(s, _)| {
                        s.contains("Rin  /  “Mara helped Elias Tan get out of Caisson Syndicate")
                    })
                    .expect("the volunteer recalls the earlier rescue and site");
                assert!(
                    world
                        .get::<Children>(parent.parent())
                        .unwrap()
                        .iter()
                        .any(|child| world.get::<ImageNode>(child).is_some())
                );
                click(&mut resumed, Action::Back);
                assert_eq!(resumed.world().resource::<CityLayer>().campaign, before);
                return;
            }
            click(&mut restored, Action::Wait);
        }
        panic!("expected a follow-up call in the prototype campaign");
    }

    #[test]
    fn recruitment_at_hq_survives_autosave_and_charges_once() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("hires.json");
        let mut app = city_app();
        crate::saves::install(&mut app, path.clone()).unwrap();
        app.update();
        click(&mut app, Action::Office);
        click(&mut app, Action::Recruit);
        for label in ["Quick +0", "Aimed +0", "Guard +0"] {
            let count = app
                .world_mut()
                .query::<&Text>()
                .iter(app.world())
                .filter(|t| t.as_str() == label)
                .count();
            assert_eq!(count, 5, "{label}");
        }
        let hired = &app.world().resource::<CityLayer>().campaign;
        assert_eq!(hired.roster().members().len(), 5);
        assert_eq!(hired.day(), 1);
        assert_eq!(
            hired.funding(),
            sim::city::START_FUNDING - sim::soldiers::RECRUIT_COST
        );
        let mut restored = city_app();
        crate::saves::install(&mut restored, path).unwrap();
        assert_eq!(&restored.world().resource::<CityLayer>().campaign, hired);
    }

    #[test]
    fn inspecting_districts_and_paging_news_do_not_spend_a_day_or_launch() {
        let mut app = city_app();
        let city = app.world().resource::<CityLayer>();
        let quiet = city
            .campaign
            .districts()
            .iter()
            .position(|d| city.campaign.incident(d.id).is_none())
            .unwrap();
        click(&mut app, Action::Select(quiet));
        assert_eq!(app.world().resource::<Selection>().index, Some(quiet));
        click(&mut app, Action::News);
        assert_eq!(app.world().resource::<Selection>().news, 1);
        click(&mut app, Action::Heat);
        assert!(app.world().resource::<Selection>().heat);
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(DISTRICTS[quiet].default_key());
        app.update();
        let city = app.world().resource::<CityLayer>();
        assert_eq!(city.refusal, Some(CityError::NoIncident));
        assert!(city.campaign.mission().is_none());
        assert_eq!(city.campaign.day(), 1);
        assert!(!app.world().contains_resource::<view::Flight>());
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .reset_all();
        click(&mut app, Action::Wait);
        assert_eq!(app.world().resource::<CityLayer>().campaign.day(), 2);
        assert!(!app.world().resource::<Selection>().heat);
    }

    #[test]
    fn landmark_tour_wraps_and_preserves_the_campaign_and_map_controls() {
        let mut app = city_app();
        let before = app.world().resource::<CityLayer>().clone();
        let open = before
            .campaign
            .districts()
            .iter()
            .position(|d| before.campaign.incident(d.id).is_some())
            .unwrap();
        click(&mut app, Action::Select(open));
        click(&mut app, Action::News);
        click(&mut app, Action::Heat);
        click(&mut app, Action::Landmarks);
        let current = |app: &App| match app.world().resource::<Selection>().screen {
            Screen::Tour(i) => Some(i),
            _ => None,
        };
        assert_eq!(current(&app), Some(0));
        click(&mut app, Action::Previous);
        assert_eq!(current(&app), Some(landmarks::SITES.len() - 1));
        for i in 0..landmarks::SITES.len() {
            click(&mut app, Action::Next);
            assert_eq!(current(&app), Some(i));
        }
        click(&mut app, Action::Back);
        let selection = app.world().resource::<Selection>();
        assert_eq!(selection.screen, Screen::Map);
        assert_eq!(selection.index, Some(open));
        assert_eq!(selection.news, 1);
        assert!(selection.heat);
        let city = app.world().resource::<CityLayer>();
        assert_eq!(city.campaign, before.campaign);
        assert_eq!(city.news, before.news);
        assert!(city.campaign.mission().is_none() && city.refusal.is_none());
        assert!(!app.world().contains_resource::<view::Flight>());
        assert!(app.world().contains_resource::<BattlePaused>());
    }

    #[test]
    fn staff_files_mark_employers_figures_and_shot_practice() {
        use crate::symbols::Mark;
        let mut app = city_app();
        let campaign = app.world().resource::<CityLayer>().campaign.clone();
        let shown = |agent| {
            let employer = campaign.roster().biography(agent).career.employer;
            [employer, campaign.friend(agent).workplace].map(Mark::employer)
        };
        let drawn = |app: &mut App| -> Vec<String> {
            let world = app.world_mut();
            world
                .query_filtered::<&Name, With<ImageNode>>()
                .iter(world)
                .map(|n| n.to_string())
                .collect()
        };
        let check = |app: &mut App, names: &[&str]| {
            let drawn = drawn(app);
            for name in names {
                assert!(drawn.iter().any(|d| d == name), "no {name} in {drawn:?}");
            }
        };
        click(&mut app, Action::Office);
        check(
            &mut app,
            &[
                "Aim",
                "Toughness",
                "Quick order",
                "Aimed order",
                "Guard order",
            ],
        );
        let agents = campaign.roster().members().iter().map(|m| m.soldier.id);
        let mut crests = 0;
        for agent in agents.clone() {
            click(&mut app, Action::Personnel(agent));
            let expected: Vec<_> = shown(agent)
                .into_iter()
                .flatten()
                .map(|mark| match mark {
                    Mark::Crest(crest) => format!("{crest:?} crest"),
                    other => panic!("{other:?}"),
                })
                .collect();
            let found: Vec<_> = drawn(&mut app)
                .into_iter()
                .filter(|n| n.ends_with(" crest") && n != "Vigil crest")
                .collect();
            assert_eq!(found.len(), expected.len(), "{found:?} {expected:?}");
            assert!(expected.iter().all(|e| found.contains(e)));
            crests += found.len();
            click(&mut app, Action::Roster);
        }
        assert!(crests > 0);
        let agent = agents.clone().next().unwrap();
        click(&mut app, Action::Personnel(agent));
        check(
            &mut app,
            &[
                "Vigil crest",
                "Aim",
                "Reflex",
                "Toughness",
                "Strength",
                "Resolve",
            ],
        );
        click(&mut app, Action::History(agent, 0));
        check(&mut app, &["Vigil crest", "Bureau crest"]);
    }

    #[test]
    fn the_ledger_and_the_tour_show_a_symbol_for_every_room() {
        let mut app = city_app();
        let drawn = |app: &mut App| -> Vec<String> {
            let world = app.world_mut();
            world
                .query_filtered::<&Name, With<ImageNode>>()
                .iter(world)
                .map(|n| n.to_string())
                .filter(|n| n.ends_with("Room"))
                .collect()
        };
        click(&mut app, Action::Office);
        let mut ledger = drawn(&mut app);
        click(&mut app, Action::Rooms);
        assert!(drawn(&mut app).is_empty(), "the overview is no one room");
        let mut tour = Vec::new();
        let views = office::views(&app.world().resource::<CityLayer>().campaign);
        for _ in 1..views {
            click(&mut app, Action::Next);
            let shown = drawn(&mut app);
            assert_eq!(shown.len(), 1, "{shown:?}");
            tour.extend(shown);
        }
        ledger.sort();
        tour.sort();
        assert_eq!(ledger, tour);
        tour.dedup();
        assert_eq!(tour.len(), views - 1);
    }

    #[test]
    fn a_letter_opens_with_the_crest_of_whoever_sent_it() {
        use crate::symbols::Crest;
        use sim::sites::{PANORAMA, PAX, SENATE};
        let mut app = city_app();
        let district = sim::city::prototype_districts()[0].id;
        let CityEvent::IncidentOpened { location, .. } =
            app.world().resource::<CityLayer>().news[0]
        else {
            panic!("expected dispatch request");
        };
        let opened = |stance| CityEvent::IncidentOpened {
            location,
            district: location.building().district(),
            stance,
        };
        let campaign = &app.world().resource::<CityLayer>().campaign;
        let ward = campaign.district(location.building().district()).unwrap();
        let host = Crest::of(location.building().owner(ward.owner));
        for (letter, crest) in [
            (opened(sim::results::Stance::Requested), host),
            (opened(sim::results::Stance::Uninvited), Some(Crest::Bureau)),
            (CityEvent::GrantPaid { amount: 5 }, Crest::of(SENATE)),
            (CityEvent::InquiryClosed { district }, Crest::of(PAX)),
            (
                CityEvent::Expose {
                    district,
                    funding_cut: 5,
                },
                Crest::of(PANORAMA),
            ),
            (CityEvent::HeatOrganCatalogued, Some(Crest::Bureau)),
            (
                CityEvent::ResearchFiled(sim::projects::Project::Signals),
                Some(Crest::Bureau),
            ),
            (CityEvent::ReturneesObserved, None),
        ] {
            app.world_mut().resource_mut::<CityLayer>().news = vec![letter];
            app.world_mut().resource_mut::<Selection>().screen = Screen::Mail(0);
            app.update();
            let world = app.world_mut();
            let drawn: Vec<String> = world
                .query_filtered::<&Name, With<ImageNode>>()
                .iter(world)
                .map(|n| n.to_string())
                .filter(|n| n.ends_with(" crest"))
                .collect();
            let expected: Vec<_> = crest.iter().map(|c| format!("{c:?} crest")).collect();
            assert_eq!(drawn, expected, "{letter:?}");
        }
    }

    #[test]
    fn mail_and_dossiers_open_the_right_property_and_only_dispatch_its_case() {
        let mut app = city_app();
        let before = app.world().resource::<CityLayer>().clone();
        let CityEvent::IncidentOpened {
            location, district, ..
        } = before.news[0]
        else {
            panic!("expected dispatch request");
        };
        let i = before
            .campaign
            .districts()
            .iter()
            .position(|d| d.id == district)
            .unwrap();
        let screen = |app: &App| app.world().resource::<Selection>().screen;
        click(&mut app, Action::Mail);
        click(&mut app, Action::Next);
        assert_eq!(screen(&app), Screen::Mail(1));
        click(&mut app, Action::Previous);
        click(&mut app, Action::File(location.building()));
        assert_eq!(screen(&app), Screen::File(location.building()));
        click(&mut app, Action::Next);
        assert_ne!(screen(&app), Screen::File(location.building()));
        assert!(
            !app.world_mut()
                .query::<&Action>()
                .iter(app.world())
                .any(|a| matches!(a, Action::Launch(_)))
        );
        assert_eq!(
            app.world().resource::<CityLayer>().campaign,
            before.campaign
        );
        click(&mut app, Action::File(location.building()));
        click(&mut app, Action::Launch(i));
        let plan = app
            .world()
            .resource::<CityLayer>()
            .campaign
            .mission()
            .unwrap();
        assert_eq!(plan.location, location);
        let mut battle = app.world_mut().resource_mut::<BattleSim>();
        battle.restart();
        assert_eq!(battle.location(), Some(location));
        assert_eq!(
            sim::replay::state_hash(battle.state()),
            sim::replay::state_hash(&plan.start().with_extraction(None))
        );
    }

    fn review_bulwark(app: &mut App, researched: bool) {
        let terrace = sim::sites::Location::PACKING_BAY.building().district();
        for _ in 0..12 {
            if app
                .world()
                .resource::<CityLayer>()
                .campaign
                .incident(terrace)
                .is_some_and(|a| a.graft == Some(Graft::Bulwark))
            {
                break;
            }
            click(app, Action::Wait);
        }
        if researched {
            let before = app.world().resource::<CityLayer>().campaign.clone();
            click(app, Action::Office);
            click(app, Action::Laboratory);
            assert!(
                hud_text(app)
                    .iter()
                    .any(|line| line.contains("gold plates stop frontal hits"))
            );
            click(
                app,
                Action::File(sim::sites::Location::PACKING_BAY.building()),
            );
            assert_eq!(app.world().resource::<CityLayer>().campaign, before);
            click(app, Action::Back);
        }
        click(app, Action::Select(2));
        click(app, Action::Launch(2));
        let world = app.world_mut();
        let text = world
            .query::<&Text>()
            .iter(world)
            .map(|t| t.as_str())
            .collect::<Vec<_>>()
            .join(" ");
        assert!(
            text.contains("Bulwark breach") && text.contains("guard equipment"),
            "{text}"
        );
        assert_eq!(text.contains("gold plates stop frontal hits"), researched);
        assert_eq!(text.contains("Electrified water"), researched);
        assert_eq!(text.contains("serial numbers"), !researched);
    }

    #[test]
    fn bulwark_dispatch_without_u3_restarts_reloads_and_replays() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("breach.json");
        let load = || {
            let mut app = city_app();
            crate::saves::install(&mut app, path.clone()).unwrap();
            app.update();
            app
        };
        let data = include_bytes!("../tests/fixtures/bulwark-breach.json");
        std::fs::write(&path, data).unwrap();
        let mut app = load();
        let records = dir.path().join("recordings");
        app.world_mut()
            .resource_mut::<BattleSim>()
            .record_to(records.clone());
        review_bulwark(&mut app, false);
        click(&mut app, Action::Deploy);
        for _ in 0..20 {
            app.update();
        }
        let hash = |app: &App| sim::replay::state_hash(app.world().resource::<BattleSim>().state());
        let initial = hash(&app);
        assert!(app.world().resource::<BattleSim>().bulwark_breach());
        app.world_mut()
            .resource_mut::<BattleSim>()
            .send(sim::battle::Command::EndTurn);
        app.update();
        let saved = load();
        assert!(saved.world().resource::<BattleSim>().bulwark_breach());
        assert_ne!(hash(&saved), initial);
        assert_eq!(hash(&saved), hash(&app));
        let file = std::fs::read_dir(records)
            .unwrap()
            .next()
            .unwrap()
            .unwrap()
            .path();
        let played = crate::playtest::replay_file(&file).unwrap();
        assert_eq!(sim::replay::state_hash(&played), hash(&app));
        app.world_mut().resource_mut::<BattleSim>().restart();
        assert_eq!(hash(&app), initial);

        // A version 23 city has already seen its original day-ten calls.
        let mut old: serde_json::Value = serde_json::from_slice(data).unwrap();
        old["version"] = 23.into();
        old.as_object_mut().unwrap().remove("breach_from");
        std::fs::write(&path, old.to_string()).unwrap();
        let mut migrated = load();
        let terrace = sim::sites::Location::PACKING_BAY.building().district();
        for _ in 0..sim::city::INCIDENT_DAYS {
            assert!(
                migrated
                    .world()
                    .resource::<CityLayer>()
                    .campaign
                    .incident(terrace)
                    .is_none_or(|a| a.graft != Some(Graft::Bulwark))
            );
            click(&mut migrated, Action::Wait);
        }
        review_bulwark(&mut migrated, false);
        assert_eq!(
            migrated.world().resource::<CityLayer>().campaign,
            load().world().resource::<CityLayer>().campaign
        );
    }

    #[test]
    fn a_vatborn_taken_alive_is_held_until_it_is_sold_and_the_choice_reloads() {
        use sim::battle::UnitKind;
        use sim::city::{Fate, Research, SpecimenChoice};
        use sim::sites::SKYWARD;
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("escape.json");
        let load = || {
            let mut app = city_app();
            crate::saves::install(&mut app, path.clone()).unwrap();
            app.update();
            app
        };
        let campaign = |a: &App| a.world().resource::<CityLayer>().campaign.clone();
        let office = |a: &App| a.world().resource::<Selection>().office;
        let fixture = include_bytes!("../tests/fixtures/vatborn-escape.json");
        std::fs::write(&path, fixture).unwrap();
        let mut app = load();
        // Taking anyone alive needs batons, chosen on the equipment sheet.
        let baton = sim::equipment::Item::Secondary(sim::equipment::Secondary::Baton);
        for member in campaign(&app).roster().members() {
            app.world_mut().resource_mut::<Selection>().loadout = Some(member.soldier.id);
            app.update();
            click(&mut app, Action::Slot(sim::equipment::Slot::Secondary));
            click(&mut app, Action::Equip(baton));
        }
        click(&mut app, Action::Back);
        click(&mut app, Action::Select(2));
        click(&mut app, Action::Launch(2));
        for _ in 0..20 {
            app.update();
        }
        let plan = campaign(&app).mission().unwrap();
        let mut battle = app.world_mut().resource_mut::<BattleSim>();
        win(&mut battle, true);
        let report = battle.dispatch(plan).unwrap().report().unwrap();
        let taken = report.captives.len();
        assert!(report.captives.iter().any(|c| c.kind == UnitKind::Vatborn));
        app.world_mut().resource_mut::<MissionResults>().0 = Some(report);
        app.update();
        assert!(hud_text(&mut app).contains(&"Keep it alive for research".to_owned()));
        click(&mut app, Action::Specimen(SpecimenChoice::Retain));
        assert!(hud_text(&mut app).contains(&"Captives · Decide at HQ".to_owned()));
        click(&mut app, Action::Debrief(Disclosure::Suppress));

        // Containment is not restored, so the filing leads straight to the choice.
        assert_eq!(campaign(&app).captives().len(), taken);
        assert_eq!(office(&app), OfficePage::Captives(0));
        let mut app = load();
        let before = campaign(&app);
        assert_eq!(before.captives().len(), taken);
        assert!(matches!(before.vatborn_research(), Research::Recovered(_)));
        click(&mut app, Action::Wait);
        assert_eq!(campaign(&app), before, "the day waits for the captives");

        click(&mut app, Action::Office);
        click(&mut app, Action::Captives);
        for step in 0..taken {
            let held = campaign(&app).captives().to_vec();
            if held[0].kind != UnitKind::Vatborn {
                click(&mut app, Action::Settle(held[0].id, Fate::Ransom));
                continue;
            }
            if step + 1 < taken {
                click(&mut app, Action::Previous);
                click(&mut app, Action::Next);
            }
            let text = hud_text(&mut app);
            let warning = "Ends the unfinished study";
            assert!(text.iter().any(|t| t.starts_with("Sell to ")));
            assert!(text.contains(&warning.to_owned()));
            click(&mut app, Action::Settle(held[0].id, Fate::Sell(SKYWARD)));
        }
        let after = campaign(&app);
        assert!(after.captives().is_empty());
        assert_eq!(office(&app), OfficePage::Roster);
        assert_eq!(after.vatborn_research(), Research::Missing);
        assert!(after.funding() > before.funding());
        assert_eq!(campaign(&load()), after);
        click(&mut app, Action::Wait);
        assert_eq!(campaign(&app).day(), after.day() + 1);
    }

    /// Before version 39 no mission recorded what became of the gear.
    fn before_salvage(journal: &mut serde_json::Value) {
        match journal {
            serde_json::Value::Object(fields) => {
                fields.remove("salvage");
                fields.remove("spread");
                fields.remove("talents");
                fields.remove("reflexes");
                fields.remove("streetcraft");
                fields.remove("goods");
                fields.remove("breach");
                fields.remove("borer");
                fields.remove("husk");
                fields.remove("fieldcraft");
                fields.remove("named");
                fields.values_mut().for_each(before_salvage);
            }
            serde_json::Value::Array(items) => items.iter_mut().for_each(before_salvage),
            _ => {}
        }
    }

    /// Load `path` as a fresh game would.
    fn reopened(path: &std::path::Path) -> App {
        let mut app = city_app();
        crate::saves::install(&mut app, path.to_owned()).unwrap();
        app.update();
        app
    }

    // These fixtures also replay as journals 36 and 56. Leave enough for
    // Containment even when the earlier lab order is charged at 90.
    fn affordable_in_both_journals(mut c: Campaign, room: sim::headquarters::Room) -> bool {
        use sim::headquarters::Room;
        c.restore(room).is_ok()
            && (room != Room::Containment || c.funding() >= 90 - Room::Laboratory.price())
    }

    /// A campaign that has spent most of its money on the office and owes Evenhand for it.
    #[test]
    fn a_loan_is_offered_when_money_is_short_and_survives_a_reload() {
        use sim::city::{LOAN, LOAN_DAYS, REPAYMENT, SHORT_OF_FUNDS};
        use sim::headquarters::Room;
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("loan.json");
        let campaign = |a: &App| a.world().resource::<CityLayer>().campaign.clone();
        let shows = |a: &mut App, part: &str| hud_text(a).iter().any(|t| t.contains(part));
        let mut app = reopened(&path);
        click(&mut app, Action::Office);
        assert!(!shows(&mut app, "Evenhand"), "nothing to borrow for");
        for room in [Room::Quarters, Room::Laboratory, Room::Containment] {
            while !affordable_in_both_journals(campaign(&app), room) {
                click(&mut app, Action::Wait);
            }
            click(&mut app, Action::Restore(room));
        }
        let before = campaign(&app);
        assert!(before.funding() < SHORT_OF_FUNDS);
        click(&mut app, Action::Lender);
        // Both numbers, the day and the price of missing it come before the choice.
        let due = format!("Collected on day {}", before.day() + LOAN_DAYS);
        let back = format!("{REPAYMENT} to pay back");
        for part in [
            &back,
            &due,
            "If we are short that day",
            "“Field reconciliation”",
        ] {
            assert!(shows(&mut app, part), "{part}");
        }
        click(&mut app, Action::Borrow);
        assert_eq!(campaign(&app).funding(), before.funding() + LOAN);
        let mut app = reopened(&path);
        let owing = campaign(&app);
        assert_eq!(owing.loan().map(|l| l.owed), Some(REPAYMENT));

        // An older save could not have borrowed.
        let mut old: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        old["version"] = 56.into();
        let v56 = dir.path().join("v56.json");
        std::fs::write(&v56, old.to_string()).unwrap();
        let error = crate::saves::install(&mut city_app(), v56).unwrap_err();
        assert!(error.to_string().contains("lender"), "{error}");

        while campaign(&app).funding() < REPAYMENT {
            click(&mut app, Action::Wait);
        }
        click(&mut app, Action::Office);
        click(&mut app, Action::Lender);
        click(&mut app, Action::Repay);
        let paid = campaign(&app);
        assert_eq!(paid.loan(), None);
        assert_eq!(campaign(&reopened(&path)), paid);
    }

    /// A campaign that has just won an Investigation in which the Tallymen took somebody.
    fn lender_proven() -> Campaign {
        use sim::soldiers::{Lineup, Service};
        let mut c = Campaign::prototype().0;
        for _ in 0..200 {
            let open = c.districts().iter().map(|d| d.id);
            let cases: Vec<_> = open.filter(|&d| c.incident(d).is_some()).collect();
            for district in cases {
                let mut trial = c.clone();
                let Ok(plan) = trial.launch(district) else {
                    continue;
                };
                if plan.crew != Some(sim::crews::Crew::Tallymen)
                    || plan.task != sim::objectives::Task::Investigation
                {
                    continue;
                }
                let start = trial.start_operation(plan);
                let mut report = sim::results::mission_report(&start, plan.context);
                report.outcome = Some(sim::battle::Outcome::SquadWon);
                report.civilians_taken = 1;
                report.field = None;
                report.soldiers = (plan.lineup.into_iter().flat_map(Lineup::members))
                    .map(|agent| Service::returned(agent, 0, false))
                    .collect();
                trial.debrief(&report).unwrap();
                return trial;
            }
            c.wait().unwrap();
        }
        panic!("no Investigation against the Tallymen in 200 days");
    }

    #[test]
    fn the_proof_against_the_lender_is_decided_once_with_every_price_shown() {
        use sim::city::LenderVerdict;
        let mut app = city_app();
        let c = lender_proven();
        assert!(c.lender_proven());
        app.world_mut().resource_mut::<CityLayer>().campaign = c.clone();
        app.update();
        click(&mut app, Action::Office);
        assert!(hud_text(&mut app).contains(&"Evenhand · proof on file".into()));
        click(&mut app, Action::Lender);
        let text = hud_text(&mut app).join("\n");
        for part in ["PROVEN", "Publish it", "Keep it to ourselves", "+30 funds"] {
            assert!(text.contains(part), "{part}: {text}");
        }
        click(&mut app, Action::Expose(LenderVerdict::Publish));
        let after = app.world().resource::<CityLayer>().campaign.clone();
        assert_eq!(after.lender_verdict(), Some(LenderVerdict::Publish));
        let mut buttons = app.world_mut().query::<&Action>();
        let mut left = buttons.iter(app.world());
        assert!(!left.any(|a| matches!(a, Action::Expose(_))));
    }

    fn patches(app: &mut App, crew: sim::crews::Crew) -> usize {
        let name = format!("{crew:?} patch");
        let mut names = app.world_mut().query::<&Name>();
        names
            .iter(app.world())
            .filter(|n| n.as_str() == name)
            .count()
    }

    #[test]
    fn a_raid_starts_from_a_quiet_file_and_survives_a_reload() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("raid.json");
        let campaign = |a: &App| a.world().resource::<CityLayer>().campaign.clone();
        let screen = |a: &App| a.world().resource::<Selection>().screen;
        let visible = |a: &mut App, part: &str| hud_text(a).iter().any(|t| t.contains(part));
        let mut app = reopened(&path);
        // The first morning has its own case to answer.
        click(&mut app, Action::Wait);
        let before = campaign(&app);
        let quiet = |b: &Building| {
            before.incident(b.district()).is_none() && before.can_raid(*b, Goal::Gear).is_ok()
        };
        let site = Building::all().find(quiet).unwrap();
        let owner = site.owner(before.district(site.district()).unwrap().owner);
        app.world_mut().resource_mut::<Selection>().screen = Screen::File(site);
        app.update();
        assert!(visible(&mut app, "RAID THIS BUILDING"));
        assert!(visible(&mut app, "Standing -12   ·   Heat +4   ·   No fee"));

        // Choosing a raid commits nothing until the squad is sent.
        click(&mut app, Action::Raid(Goal::Gear));
        assert_eq!(screen(&app), Screen::Squad(Errand::Raid(site, Goal::Gear)));
        assert!(visible(&mut app, "RAID    /    Take gear"));
        click(&mut app, Action::Back);
        assert_eq!(screen(&app), Screen::File(site));
        assert_eq!(campaign(&app), before);
        click(&mut app, Action::Raid(Goal::Gear));
        click(&mut app, Action::Deploy);
        let plan = campaign(&app).mission().unwrap();
        assert_eq!(plan.location.building(), site);
        assert_eq!(plan.context.stance.raid().map(|r| r.goal), Some(Goal::Gear));

        // The raid is still a raid after a reload, and older saves cannot hold one.
        let mut app = reopened(&path);
        assert_eq!(campaign(&app).mission(), Some(plan));
        let mut old: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        assert_eq!(old["active"]["raid"], "gear");
        old["version"] = 48.into();
        let v48 = dir.path().join("v48.json");
        std::fs::write(&v48, old.to_string()).unwrap();
        assert!(crate::saves::install(&mut city_app(), v48).is_err());

        let mut battle = app.world_mut().resource_mut::<BattleSim>();
        assert!(battle.raid().is_some());
        win(&mut battle, false);
        let report = battle.dispatch(plan).unwrap().report().unwrap();
        app.world_mut().resource_mut::<MissionResults>().0 = Some(report);
        app.update();
        click(&mut app, Action::Debrief(Disclosure::Suppress));
        let mut app = reopened(&path);
        assert!(campaign(&app).on_alert(owner).is_some());
        app.world_mut().resource_mut::<Selection>().screen = Screen::File(site);
        app.update();
        assert!(visible(&mut app, "ON ALERT"));
        assert!(!visible(&mut app, "No fee"));
    }

    #[test]
    fn a_gunman_talks_overnight_and_the_statement_is_used_after_a_reload() {
        use sim::battle::UnitKind;
        use sim::city::StatementUse;
        use sim::equipment::{Item, Secondary, Slot};
        use sim::headquarters::Room;
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("captive.json");
        let campaign = |a: &App| a.world().resource::<CityLayer>().campaign.clone();
        let office = |a: &App| a.world().resource::<Selection>().office;
        let mut app = reopened(&path);

        // Restore Containment, waiting on the map for money and for the crew.
        for room in [Room::Quarters, Room::Laboratory, Room::Containment] {
            while !affordable_in_both_journals(campaign(&app), room) {
                click(&mut app, Action::Wait);
            }
            click(&mut app, Action::Office);
            click(&mut app, Action::Restore(room));
            click(&mut app, Action::Back);
        }
        while campaign(&app).containment().1 == 0 {
            click(&mut app, Action::Wait);
        }
        for member in campaign(&app).roster().members() {
            app.world_mut().resource_mut::<Selection>().loadout = Some(member.soldier.id);
            app.update();
            click(&mut app, Action::Slot(Slot::Secondary));
            click(&mut app, Action::Equip(Item::Secondary(Secondary::Baton)));
        }
        click(&mut app, Action::Back);

        // Take a gunman alive and file the report.
        let c = campaign(&app);
        let open = |i: &usize| c.incident(c.districts()[*i].id).is_some();
        let district = (0..c.districts().len()).find(open).unwrap();
        click(&mut app, Action::Select(district));
        click(&mut app, Action::Launch(district));
        for _ in 0..20 {
            app.update();
        }
        // A version 36 save is rebuilt from this mission, and its squad began in a block.
        let mut city = app.world_mut().resource_mut::<CityLayer>();
        city.campaign.recall_spread().unwrap();
        city.campaign.recall_goods().unwrap();
        city.campaign.recall_breach().unwrap();
        let plan = city.campaign.recall_fieldcraft().unwrap();
        let packed = city.campaign.clone();
        let mut battle = app.world_mut().resource_mut::<BattleSim>();
        battle.launch_campaign(plan, &packed);
        win(&mut battle, true);
        let report = battle.dispatch(plan).unwrap().report().unwrap();
        app.world_mut().resource_mut::<MissionResults>().0 = Some(report);
        app.update();
        click(&mut app, Action::Debrief(Disclosure::Suppress));
        let c = campaign(&app);
        let gunman = |h: &sim::city::Held| h.kind == UnitKind::Standard;
        let index = c.captives().iter().position(gunman).unwrap();
        let held = c.captives()[index];

        // The camera is still flying home, so pick the campaign up from its save.
        let mut app = reopened(&path);
        click(&mut app, Action::Office);
        click(&mut app, Action::Captives);
        for _ in 0..index {
            click(&mut app, Action::Next);
        }
        // Until somebody asks, this is an ordinary version 36 save.
        let mut plain: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        before_salvage(&mut plain);
        plain["version"] = 36.into();
        let v36 = dir.path().join("v36.json");
        std::fs::write(&v36, plain.to_string()).unwrap();
        for _ in 0..2 {
            // Its captives had an employer and no group.
            let old = campaign(&reopened(&v36));
            assert_eq!(
                old.captives()[index],
                sim::city::Held { crew: None, ..held }
            );
            assert!(old.fates(held.id).contains(&sim::city::Fate::Return));
            assert_eq!(
                old.funding(),
                campaign(&app).funding() + Room::Laboratory.price() - 90
            );
        }

        let question = Action::Question(held.id);
        let crew = held.crew.unwrap();
        let text = hud_text(&mut app);
        let has = |part: &str| text.iter().any(|t| t.contains(part));
        assert!(has(crew.member()) && has("We do not know who paid"));
        // One patch by the name and one on the ransom.
        assert_eq!(patches(&mut app, crew), 2);
        assert!(has("A statement naming who paid"));
        assert!(has(&format!("Ransom to {}", crew.name())) && !has("Return to"));
        // An address on bad terms buys nobody, so there may be no sale to describe.
        assert_eq!(
            has("-5 standing with whoever paid"),
            has("Sell to "),
            "{text:?}"
        );
        let names = crate::results::prototype_faction_names();
        assert!(!has(&names.name(held.owner.unwrap())), "{text:?}");
        click(&mut app, question);
        let text = hud_text(&mut app);
        assert!(
            text.iter()
                .any(|t| t.starts_with("Asking who hired them · 1 day left"))
        );
        assert!(text.contains(&"Ends it before we learn anything".to_owned()));

        // The question and the statement both survive a reload.
        let mut app = reopened(&path);
        assert_eq!(campaign(&app).questioning(held.id), Some(1));
        click(&mut app, Action::Wait);
        let statement = campaign(&app).statements()[0];
        assert_eq!(Some(statement.accused), held.owner);
        click(&mut app, Action::Office);
        click(&mut app, Action::Statements);
        let text = hud_text(&mut app);
        assert!(
            text.iter()
                .any(|t| t.ends_with(&format!(" hired {}", crew.name())))
        );
        assert_eq!(patches(&mut app, crew), 1);
        let before = campaign(&app);
        click(
            &mut app,
            Action::UseStatement(statement.id, StatementUse::Share),
        );
        let after = campaign(&app);
        assert!(after.statements().is_empty());
        assert!(after.standing(statement.recipient) > before.standing(statement.recipient));
        assert_eq!(office(&app), OfficePage::Roster);
        assert_eq!(campaign(&reopened(&path)), after);

        // Version 36 had belts but no questions, so it could not have held this one.
        let old = dir.path().join("old.json");
        let mut journal: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        before_salvage(&mut journal);
        journal["version"] = 36.into();
        std::fs::write(&old, journal.to_string()).unwrap();
        assert!(crate::saves::install(&mut city_app(), old).is_err());
    }

    /// Buy one field stim for the first agent, from the equipment sheet.
    fn buy_a_field_stim(app: &mut App) {
        use sim::equipment::{Belt, Item, Pouch, Slot};
        let campaign = &app.world().resource::<CityLayer>().campaign;
        let agent = campaign.roster().members()[0].soldier.id;
        let stim = Item::Belt(Pouch::First, Belt::FieldStim);
        app.world_mut().resource_mut::<Selection>().loadout = Some(agent);
        app.update();
        click(app, Action::Slot(Slot::Belt(Pouch::First)));
        assert!(hud_text(app).iter().any(|t| t == "None in stores"));
        app.world_mut().resource_mut::<Selection>().rack.card = Some(stim);
        app.update();
        click(app, Action::Buy(stim));
        click(app, Action::Back);
    }

    /// From a filed tissue report to an agent with muscle grafts, on the screens and back
    /// from the save.
    fn graft_an_agent(path: &std::path::Path) {
        use sim::headquarters::Room;
        use sim::projects::Project;
        let campaign = |a: &App| a.world().resource::<CityLayer>().campaign.clone();
        let offers = |app: &mut App, wanted: Action| {
            let mut buttons = app.world_mut().query::<&Action>();
            buttons.iter(app.world()).any(|a| *a == wanted)
        };
        let mut app = reopened(path);
        let agent = campaign(&app).roster().members()[0].soldier.id;
        let wait_until = |app: &mut App, ready: &dyn Fn(&Campaign) -> bool| {
            for _ in 0..120 {
                if ready(&campaign(app)) {
                    return;
                }
                // House Amarant sends for its method once it is angry enough.
                if campaign(app).raid_today().is_some() {
                    let page = {
                        let mut view = app.world_mut().resource_mut::<Selection>();
                        let page = (view.screen, view.office);
                        view.screen = Screen::File(Building::Office);
                        page
                    };
                    app.update();
                    click(app, Action::StandAside);
                    let mut view = app.world_mut().resource_mut::<Selection>();
                    (view.screen, view.office) = page;
                    app.update();
                }
                click(app, Action::Wait);
            }
            panic!(
                "not ready after 120 days: {} funds",
                campaign(app).funding()
            );
        };
        let file = |app: &mut App| {
            app.world_mut().resource_mut::<Selection>().office = OfficePage::Person(agent);
            app.update();
        };
        wait_until(&mut app, &|c| c.clone().restore(Room::Workshop).is_ok());
        click(&mut app, Action::Office);
        click(&mut app, Action::Restore(Room::Workshop));
        for project in [Project::FieldStims, Project::MuscleGrafts] {
            file(&mut app);
            assert!(!offers(&mut app, Action::Graft(agent)));
            app.world_mut().resource_mut::<Selection>().office = OfficePage::Research(default());
            app.update();
            if project == Project::MuscleGrafts {
                assert!(!offers(&mut app, Action::Research(project)));
                click(&mut app, Action::Next);
            }
            wait_until(&mut app, &|c| c.clone().can_research(project).is_ok());
            click(&mut app, Action::Research(project));
            wait_until(&mut app, &|c| c.researched(project));
        }
        wait_until(&mut app, &|c| c.clone().can_graft(agent).is_ok());
        file(&mut app);
        click(&mut app, Action::Graft(agent));
        let has = |c: &Campaign| {
            let mut members = c.roster().members().iter();
            members.any(|m| m.soldier.id == agent && m.soldier.grafted)
        };
        assert!(has(&campaign(&app)));
        assert!(!offers(&mut app, Action::Graft(agent)));
        let shown = hud_text(&mut app);
        assert!(shown.iter().any(|t| t.starts_with("Muscle grafts · ")));
        assert_eq!(campaign(&reopened(path)), campaign(&app));

        // Older versions had no such operation.
        let saved = std::fs::read(path).unwrap();
        let mut journal: serde_json::Value = serde_json::from_slice(&saved).unwrap();
        // Nor did raiders come to the office.
        let history = journal["history"].as_array_mut().unwrap();
        history.retain(|d| *d != "StandAside");
        journal["version"] = 42.into();
        std::fs::write(path, journal.to_string()).unwrap();
        let refused = crate::saves::install(&mut city_app(), path.to_owned());
        assert!(refused.unwrap_err().to_string().contains("operation"));
    }

    #[test]
    fn vatborn_custody_and_research_survive_filing_and_reload() {
        use sim::battle::Outcome;
        use sim::catalogue::Card;
        use sim::city::{Research, SpecimenChoice};
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("escape.json");
        let load = || {
            let mut app = city_app();
            crate::saves::install(&mut app, path.clone()).unwrap();
            app.update();
            app
        };
        let campaign = |a: &App| a.world().resource::<CityLayer>().campaign.clone();
        // The Bureau bought a stim on the first day, while Amarant would still sell to it.
        let mut buyer = load();
        buy_a_field_stim(&mut buyer);
        let journal = |bytes: &[u8]| serde_json::from_slice::<serde_json::Value>(bytes).unwrap();
        let bought = journal(&std::fs::read(&path).unwrap())["history"][0].take();
        std::fs::write(
            &path,
            include_bytes!("../tests/fixtures/vatborn-escape.json"),
        )
        .unwrap();
        drop(load());
        let mut escape = journal(&std::fs::read(&path).unwrap());
        let history = escape["history"].as_array_mut().unwrap();
        history.insert(0, bought);
        std::fs::write(&path, escape.to_string()).unwrap();
        let mut app = load();
        let d = sim::sites::Location::ISOLATION_WING.building().district();
        assert_eq!(campaign(&app).day(), 5);
        assert!(campaign(&app).incident(d).unwrap().graft == Some(Graft::Vatborn));
        let records = dir.path().join("records");
        click(&mut app, Action::Select(2));
        click(&mut app, Action::Launch(2));
        // The version 42 journal below repeats this mission, whose squad began in a block.
        let mut city = app.world_mut().resource_mut::<CityLayer>();
        city.campaign.recall_spread().unwrap();
        city.campaign.recall_goods().unwrap();
        city.campaign.recall_breach().unwrap();
        let plan = city.campaign.recall_fieldcraft().unwrap();
        let packed = city.campaign.clone();
        let mut battle = app.world_mut().resource_mut::<BattleSim>();
        battle.record_to(records.clone());
        battle.launch_campaign(plan, &packed);
        assert!(plan.graft == Some(Graft::Vatborn));
        for _ in 0..20 {
            app.update();
        }
        assert!(!app.world().contains_resource::<view::Flight>());
        let saved = load();
        assert_eq!(campaign(&saved), campaign(&app));
        let mut battle = app.world_mut().resource_mut::<BattleSim>();
        win(&mut battle, false);
        let report = battle.dispatch(plan).unwrap().report().unwrap();
        assert_eq!(report.outcome, Some(Outcome::SquadWon));
        let replay = std::fs::read_dir(records)
            .unwrap()
            .next()
            .unwrap()
            .unwrap()
            .path();
        assert_eq!(
            sim::replay::state_hash(battle.state()),
            sim::replay::state_hash(&crate::playtest::replay_file(&replay).unwrap())
        );
        app.world_mut().resource_mut::<MissionResults>().0 = Some(report);
        app.update();
        // A normal filing shortcut alone must never surrender the evidence.
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(CONFIRM);
        app.update();
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .reset_all();
        assert_eq!(campaign(&app).mission(), Some(plan));
        let unfiled = std::fs::read(&path).unwrap();
        for choice in [SpecimenChoice::Return, SpecimenChoice::Retain] {
            assert!(hud_text(&mut app).contains(&format!(
                "Amarant {:+} for custody alone",
                choice.standing()
            )));
        }
        click(&mut app, Action::Specimen(SpecimenChoice::Return));
        assert!(campaign(&app).mission().is_some());
        click(&mut app, Action::ChangeSpecimen);
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::Digit1);
        app.update();
        assert_eq!(
            app.world().resource::<Selection>().specimen,
            Some(SpecimenChoice::Return)
        );
        {
            let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
            keys.reset_all();
            keys.press(BACK);
        }
        app.update();
        assert_eq!(app.world().resource::<Selection>().specimen, None);
        assert!(
            !app.world()
                .resource::<ButtonInput<KeyCode>>()
                .just_pressed(BACK)
        );
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .reset_all();
        click(&mut app, Action::Specimen(SpecimenChoice::Retain));
        click(&mut app, Action::Debrief(Disclosure::Suppress));
        let mut after = load();
        assert_eq!(campaign(&app), campaign(&after));
        assert_eq!(campaign(&after).vatborn_research(), Research::Recovered(d));
        let retained = campaign(&after);
        click(&mut after, Action::Office);
        click(&mut after, Action::Laboratory);
        assert!(
            hud_text(&mut after)
                .iter()
                .any(|t| t.contains("Body retained"))
        );
        click(&mut after, Action::StudyVatborn);
        let mut studying = load();
        assert_eq!(campaign(&after), campaign(&studying));
        assert!(matches!(
            campaign(&studying).vatborn_research(),
            Research::Studying { .. }
        ));
        click(&mut studying, Action::Wait);
        let finished = load();
        assert_eq!(campaign(&studying), campaign(&finished));
        assert_eq!(
            campaign(&finished).vatborn_research(),
            Research::Complete(d)
        );

        // The replayed journal rebuilds the card, with the laboratory's line on it.
        let mut reader = load();
        assert_eq!(
            campaign(&reader).catalogue(),
            campaign(&finished).catalogue()
        );
        click(&mut reader, Action::Office);
        let first = hud_text(&mut reader);
        assert!(!first.iter().any(|t| t.contains("Bulwark")));
        click(&mut reader, Action::Laboratory);
        let lab = hud_text(&mut reader);
        assert!(
            lab.iter()
                .any(|line| line.contains("U3 · Vatborn tissue filed"))
        );
        assert!(!lab.iter().any(|line| line.contains("Bulwark")));
        click(
            &mut reader,
            Action::Catalogue(hud::Topic::Card(Card::Vatborn)),
        );
        let page = hud_text(&mut reader);
        for line in [
            "Vatborn",
            "1 defeated",
            "Haymaker",
            "FROM THE LABORATORY",
            "House Amarant",
        ] {
            assert!(page.iter().any(|t| t.contains(line)), "{line} in {page:?}");
        }
        for unearned in ["Bulwark", "Window", "Stoker"] {
            assert!(!page.iter().any(|t| t.contains(unearned)), "{unearned}");
        }
        click(&mut reader, Action::Next);
        assert!(
            !hud_text(&mut reader)
                .iter()
                .any(|t| t.contains("1 defeated"))
        );
        click(&mut reader, Action::Back);
        assert!(
            hud_text(&mut reader)
                .iter()
                .any(|t| t == "Restoration ledger")
        );

        // Reading is saved without a campaign command, so the page stays read.
        let count = |app: &mut App| {
            let texts = hud_text(app);
            let button = texts.iter().find(|t| t.starts_with("Daybook")).cloned();
            button.expect("the headquarters button")
        };
        let before = first.iter().find(|t| t.starts_with("Daybook")).unwrap();
        let left = count(&mut reader);
        assert_ne!(&left, before);
        let mut again = load();
        click(&mut again, Action::Mail);
        assert!(
            hud_text(&mut again)
                .iter()
                .any(|t| t.starts_with("New in the Daybook: ") && !t.contains("Vatborn"))
        );
        click(&mut again, Action::Back);
        click(&mut again, Action::Office);
        assert_eq!(count(&mut again), left);

        review_bulwark(&mut load(), true);
        graft_an_agent(&path);

        // Replay the same victory from before filing and hand the body back.
        std::fs::write(&path, unfiled).unwrap();
        let mut second = load();
        let report = second
            .world()
            .resource::<BattleSim>()
            .dispatch(plan)
            .unwrap()
            .report()
            .unwrap();
        second.world_mut().resource_mut::<MissionResults>().0 = Some(report);
        second.update();
        click(&mut second, Action::Specimen(SpecimenChoice::Return));
        click(&mut second, Action::Debrief(Disclosure::Suppress));
        let returned = campaign(&load());
        assert_eq!(returned, campaign(&second));
        assert_eq!(returned.vatborn_research(), Research::Missing);
        review_bulwark(&mut load(), false);
        assert_eq!(
            returned.funding() - retained.funding(),
            sim::city::RETURN_FEE
        );
    }

    #[test]
    fn moving_the_mouse_onto_a_card_compares_it_and_a_click_equips_it() {
        use sim::equipment::{Armour, Item, Slot};
        let mut app = city_app();
        app.update();
        let kit = |app: &App| {
            let city = app.world().resource::<CityLayer>();
            city.campaign.roster().members()[0].loadout.armour
        };
        let agent = app
            .world()
            .resource::<CityLayer>()
            .campaign
            .roster()
            .members()[0]
            .soldier
            .id;
        app.world_mut().resource_mut::<Selection>().loadout = Some(agent);
        app.update();
        click(&mut app, Action::Slot(Slot::Armour));
        let plate = Item::Armour(Armour::Plate);
        let world = app.world_mut();
        let window = world
            .query_filtered::<Entity, With<Window>>()
            .single(world)
            .unwrap();
        let mut buttons = world.query::<(&Action, &mut ComputedNode, &mut UiGlobalTransform)>();
        let (_, mut node, mut transform) = buttons
            .iter_mut(world)
            .find(|(button, ..)| **button == Action::Equip(plate))
            .unwrap();
        node.size = Vec2::splat(20.);
        *transform = UiGlobalTransform::from_xy(30., 30.);
        world.write_message(CursorMoved {
            window,
            position: Vec2::splat(30.),
            delta: None,
        });
        app.update();
        let rack = app.world().resource::<Selection>().rack;
        assert_eq!(rack, Rack::open(Slot::Armour, plate));
        assert_eq!(kit(&app), Armour::Vest, "looking is free");
        click(&mut app, Action::Equip(plate));
        assert_eq!(kit(&app), Armour::Plate);
    }

    /// Nobody answers a call until the maker of a copied design sends raiders for it.
    #[test]
    fn a_raid_on_the_office_is_fought_or_conceded_and_survives_a_reload() {
        use sim::{headquarters::Room, projects::Project, sites::Building};
        let dir = tempfile::tempdir().unwrap();
        let load = |name: &str| {
            let mut app = city_app();
            crate::saves::install(&mut app, dir.path().join(name)).unwrap();
            app.update();
            app
        };
        let campaign = |app: &App| app.world().resource::<CityLayer>().campaign.clone();
        let mut app = load("raid.json");
        click(&mut app, Action::Office);
        click(&mut app, Action::Restore(Room::Quarters));
        click(&mut app, Action::Back);
        click(&mut app, Action::Wait);
        click(&mut app, Action::Office);
        click(&mut app, Action::Restore(Room::Workshop));
        click(&mut app, Action::Back);
        for _ in 0..60 {
            let c = campaign(&app);
            if c.raid_today().is_some() {
                break;
            }
            let copied = [Project::GunPattern, Project::PlatePattern];
            if let Some(&next) = copied.iter().find(|&&p| c.can_research(p).is_ok()) {
                click(&mut app, Action::Office);
                click(&mut app, Action::ResearchDesk);
                click(&mut app, Action::Research(next));
                click(&mut app, Action::Back);
                click(&mut app, Action::Back);
            }
            click(&mut app, Action::Wait);
        }
        let raid = campaign(&app).raid_today().expect("raiders came");
        let sim::city::Target::Papers(project) = raid.target else {
            panic!("nobody is in the cells")
        };
        for copy in ["aside.json", "old.json"] {
            std::fs::copy(dir.path().join("raid.json"), dir.path().join(copy)).unwrap();
        }

        let top = app.world().resource::<CityLayer>().news.first().copied();
        assert_eq!(top, Some(CityEvent::RaidersArrived(raid.target)));

        // The door comes before the day.
        let day = campaign(&app).day();
        click(&mut app, Action::Wait);
        assert_eq!(campaign(&app).day(), day);
        click(&mut app, Action::File(Building::Office));
        let page = hud_text(&mut app).join("\n");
        assert!(page.contains(hud::research::name(project)), "{page}");
        click(&mut app, Action::Launch(0));
        let mission = campaign(&app).mission().expect("defending");
        assert!(mission.raid.is_some());

        // Resume the fight, hold the house and close the file.
        let mut app = load("raid.json");
        assert_eq!(campaign(&app).mission(), Some(mission));
        win(&mut app.world_mut().resource_mut::<BattleSim>(), false);
        let battle = app.world().resource::<BattleSim>();
        let report = battle.dispatch(mission).unwrap().report();
        assert!(report.as_ref().is_some_and(|r| r.raid.is_some()));
        app.world_mut().resource_mut::<MissionResults>().0 = report;
        app.update();
        click(&mut app, Action::Debrief(Disclosure::Suppress));
        let mut app = load("raid.json");
        let c = campaign(&app);
        assert_eq!((c.day(), c.raid_today()), (day + 1, None));
        assert!(!c.papers_stolen(project));
        app.update();

        // Stand aside instead.
        let mut app = load("aside.json");
        click(&mut app, Action::File(Building::Office));
        click(&mut app, Action::StandAside);
        assert!(campaign(&app).papers_stolen(project));
        let c = campaign(&load("aside.json"));
        assert!(c.papers_stolen(project));
        assert_eq!((c.day(), c.raid_today()), (day, None));

        // A journal from before raids keeps its history, and gets its first letter later.
        let path = dir.path().join("old.json");
        let mut old: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        old["version"] = 45.into();
        std::fs::write(&path, old.to_string()).unwrap();
        let mut app = load("old.json");
        assert_eq!(campaign(&app).raid_expected(), None);
        click(&mut app, Action::Wait);
        assert!(campaign(&app).raid_expected().is_some());
        assert_eq!(campaign(&load("old.json")), campaign(&app));
    }

    #[test]
    fn senate_forecast_and_probation_survive_reloading_the_journal() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("senate.json");
        let load = || {
            let mut app = city_app();
            crate::saves::install(&mut app, path.clone()).unwrap();
            app.update();
            app
        };
        let mut app = load();
        click(&mut app, Action::Office);
        click(&mut app, Action::Senate);
        assert!(hud_text(&mut app).iter().any(|t| t == "Vote on day 90"));
        click(&mut app, Action::Back);
        for _ in 0..60 {
            click(&mut app, Action::Wait);
        }
        let layer = app.world().resource::<CityLayer>();
        assert!(matches!(
            layer.news.first(),
            Some(CityEvent::SenateForecast(_))
        ));
        assert!(!layer.campaign.on_probation());
        click(&mut app, Action::Back);
        click(&mut app, Action::Mail);
        click(&mut app, Action::Senate);
        let forecast = hud_text(&mut app);
        assert!(forecast.iter().any(|t| t.contains("At risk")));
        assert!(forecast.iter().any(|t| t.contains("30 days left")));
        assert!(forecast.iter().any(|t| t.contains("out of reach")));
        click(&mut app, Action::Back);
        for _ in 60..90 {
            click(&mut app, Action::Wait);
        }
        let layer = app.world().resource::<CityLayer>();
        assert!(matches!(layer.news.first(), Some(CityEvent::SenateVote(_))));
        let before = layer.campaign.clone();
        assert!(before.on_probation());
        let mut restored = load();
        assert_eq!(restored.world().resource::<CityLayer>().campaign, before);
        click(&mut restored, Action::Office);
        click(&mut restored, Action::Senate);
        let text = hud_text(&mut restored);
        assert!(text.iter().any(|t| t == "ON PROBATION"));
        assert!(text.iter().any(|t| t == "Vote on day 180"));
        assert!(
            text.iter()
                .any(|t| t.contains("Day 90 · Bureau placed on probation"))
        );
        click(&mut restored, Action::Back);
        click(&mut restored, Action::Wait);
        assert_eq!(restored.world().resource::<CityLayer>().campaign.day(), 92);
    }

    #[test]
    fn staff_and_leases_survive_a_reload() {
        use sim::{headquarters::Room, outposts::Outpost, staff::Profession};
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("bureau.json");
        let load = || {
            let mut app = city_app();
            crate::saves::install(&mut app, path.clone()).unwrap();
            app.update();
            app
        };
        let campaign = |app: &App| app.world().resource::<CityLayer>().campaign.clone();
        let offers = |app: &mut App, wanted: Action| {
            let mut buttons = app.world_mut().query::<&Action>();
            buttons.iter(app.world()).any(|a| *a == wanted)
        };
        let hire = Action::Employ(Profession::Engineer);
        let mut app = load();
        click(&mut app, Action::Office);
        click(&mut app, Action::Staff);
        assert!(!offers(&mut app, hire), "nowhere to put anyone");
        click(&mut app, Action::Back);
        click(&mut app, Action::Restore(Room::Quarters));
        click(&mut app, Action::Staff);
        click(&mut app, Action::Wait);
        click(&mut app, hire);
        let engineer = campaign(&app).staff()[0];
        click(&mut app, Action::Outposts);
        click(&mut app, Action::Lease(Outpost::Workshop));
        click(&mut app, Action::Lease(Outpost::Clinic));
        assert!(
            !offers(&mut app, Action::Lease(Outpost::Annex)),
            "two at most"
        );
        click(&mut app, Action::EndLease(Outpost::Clinic));

        let mut app = load();
        let c = campaign(&app);
        assert_eq!(c.staff(), [engineer]);
        assert!(c.leases().eq([Outpost::Workshop]));
        // The research page says who else will read the result.
        click(&mut app, Action::Office);
        click(&mut app, Action::ResearchDesk);
        click(&mut app, Action::Research(sim::projects::Project::Signals));
        let shared = hud_text(&mut app);
        assert!(
            shared.iter().any(|t| t.contains("reads the result")),
            "{shared:?}"
        );
        click(&mut app, Action::Back);
        click(&mut app, Action::Staff);
        click(&mut app, Action::LetGo(engineer.id));
        assert!(campaign(&load()).staff().is_empty());
    }

    #[test]
    fn a_friend_offers_a_licence_and_older_purchases_keep_their_price() {
        use sim::{
            city::{Knowledge, Payment, Supply},
            equipment::{Item, MainWeapon},
            projects::Project,
            sites::RESERVE,
        };
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("friends.json");
        let load = || {
            let mut app = city_app();
            crate::saves::install(&mut app, path.clone()).unwrap();
            app.update();
            app
        };
        let campaign = |app: &App| app.world().resource::<CityLayer>().campaign.clone();
        let offers = |app: &mut App, wanted: Action| {
            let mut buttons = app.world_mut().query::<&Action>();
            buttons.iter(app.world()).any(|a| *a == wanted)
        };
        let rifle = Item::Main(MainWeapon::MarksmanRifle);
        let licence = Action::License(Project::GunPattern);
        let mut app = load();
        click(&mut app, Action::Office);
        click(&mut app, Action::ResearchDesk);
        assert!(!offers(&mut app, licence));
        // Three findings given to the Reserve make a friend of it.
        for project in [Project::Composites, Project::Signals, Project::Training] {
            click(&mut app, Action::Research(project));
            for _ in 0..project.days() {
                click(&mut app, Action::Wait);
            }
            let finding = Knowledge::Project(project);
            click(&mut app, Action::Sharing(finding));
            click(&mut app, Action::Recipients(finding, RESERVE));
            click(&mut app, Action::Share(finding, RESERVE, Payment::Favour));
            app.world_mut().resource_mut::<Selection>().office = OfficePage::Research(default());
            app.update();
        }
        let friends = campaign(&app);
        assert!(friends.is_friend(RESERVE), "{}", friends.standing(RESERVE));

        // A journal from before this rule bought the same rifle at the full price.
        let new: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        let mut old = new.clone();
        old["version"] = 53.into();
        let bought = serde_json::json!({ "Purchase": rifle.key() });
        old["history"].as_array_mut().unwrap().push(bought);
        std::fs::write(&path, old.to_string()).unwrap();
        for _ in 0..2 {
            // The second load reads the journal in its new form.
            let mut app = load();
            let c = campaign(&app);
            assert_eq!(c.funding(), friends.funding() - sim::makers::PRICE);
            assert!(c.is_friend(RESERVE));
            assert_eq!(c.can_buy(rifle), Ok(12));
            click(&mut app, Action::Office);
            click(&mut app, Action::ResearchDesk);
        }

        std::fs::write(&path, new.to_string()).unwrap();
        let mut app = load();
        click(&mut app, Action::Office);
        click(&mut app, Action::ResearchDesk);
        click(&mut app, licence);
        assert!(hud_text(&mut app).iter().any(|t| t == "On licence"));
        assert!(!offers(&mut app, licence));
        let again = campaign(&load());
        assert_eq!(again, campaign(&app));
        assert_eq!(again.supply(rifle), Supply::Unlimited);
    }

    #[test]
    fn the_factions_page_answers_a_request_calls_a_favour_and_ends_an_alliance() {
        use sim::{
            battle::Outcome,
            city::{ALLIED, Errand as Wish, Favour, LEAVING_STANDING},
            soldiers::{Lineup, Service},
        };
        // Clean wins for the Reserve, until it asks for something and gets it.
        let (mut c, _) = Campaign::prototype();
        let ally = sim::sites::RESERVE;
        let win = |c: &mut Campaign| {
            let wanted = c.request(ally).and_then(|r| match r.errand {
                Wish::TakeCase(at) => Some(at.building().district()),
                _ => None,
            });
            let first = || c.districts().iter().find(|d| c.incident(d.id).is_some());
            let Some(ward) = wanted.or_else(|| first().map(|d| d.id)) else {
                return c.wait().map(drop);
            };
            let plan = c.launch(ward)?;
            let start = c.start_operation(plan);
            let mut report = sim::results::mission_report(&start, plan.context);
            report.outcome = Some(Outcome::SquadWon);
            report.standing.faction = ally;
            report.standing.from_outcome = 10;
            report.field = None;
            report.soldiers = (plan.lineup.into_iter().flat_map(Lineup::members))
                .map(|agent| Service::returned(agent, 0, false))
                .collect();
            c.debrief(&report).map(drop)
        };
        while c.request(ally).is_none() {
            assert!(c.day() < 30);
            win(&mut c).unwrap();
        }
        let campaign = |app: &App| app.world().resource::<CityLayer>().campaign.clone();
        let mut app = city_app();
        let asked = CityEvent::RequestMade(c.request(ally).unwrap());
        let mut city = app.world_mut().resource_mut::<CityLayer>();
        city.campaign = c.clone();
        city.report(vec![asked]);
        // The letter leads straight to the page, and so does the ledger.
        click(&mut app, Action::Mail);
        click(&mut app, Action::Faction(ally));
        assert!(
            hud_text(&mut app)
                .iter()
                .any(|t| t == "THEY WOULD BE OUR ALLY")
        );
        click(&mut app, Action::Back);
        click(&mut app, Action::Factions);
        let page = hud_text(&mut app);
        assert!(
            page.iter().any(|t| t == "THEY WOULD BE OUR ALLY"),
            "{page:?}"
        );
        click(&mut app, Action::Ally(Pact::Refuse(ally)));
        assert_eq!(campaign(&app).request(ally), None);
        assert!(campaign(&app).standing(ally) >= ALLIED);
        let news = app.world().resource::<CityLayer>().news.last().copied();
        assert!(matches!(news, Some(CityEvent::RequestBroken { .. })));

        while !c.is_ally(ally) {
            assert!(c.day() < 60);
            if c.grant_request(ally).is_err() {
                win(&mut c).unwrap();
            }
        }
        app.world_mut().resource_mut::<CityLayer>().campaign = c;
        app.update();
        assert!(hud_text(&mut app).iter().any(|t| t == "OUR ALLY"));
        click(
            &mut app,
            Action::Ally(Pact::Favour(Favour::SettleBill, None)),
        );
        let c = campaign(&app);
        assert!(c.owes(ally) && c.favour_ready(Favour::SettleBill));
        let page = hud_text(&mut app);
        let owed = "We owe them one before we can ask again.";
        assert!(page.iter().any(|t| t == owed), "{page:?}");
        click(&mut app, Action::Ally(Pact::Leave(ally)));
        let left = campaign(&app);
        assert!(!left.is_ally(ally));
        assert_eq!(left.standing(ally), c.standing(ally) + LEAVING_STANDING);
    }

    #[test]
    fn a_purchase_from_the_ferrymen_survives_a_reload() {
        use sim::equipment::{Item, MainWeapon};
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("market.json");
        let load = || {
            let mut app = city_app();
            crate::saves::install(&mut app, path.clone()).map(|()| {
                app.update();
                app
            })
        };
        let campaign = |app: &App| app.world().resource::<CityLayer>().campaign.clone();
        let rifle = Item::Main(MainWeapon::MarksmanRifle);
        let mut app = load().unwrap();
        let mut expected = campaign(&app);
        expected.smuggle(rifle).unwrap();
        app.world_mut()
            .resource_mut::<crate::saves::Slot>()
            .smuggle(rifle);
        click(&mut app, Action::Wait);
        expected.wait().unwrap();
        assert_eq!(campaign(&load().unwrap()), expected);
        // They did not sell to anyone before.
        let mut old: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        old["version"] = 59.into();
        std::fs::write(&path, old.to_string()).unwrap();
        assert!(load().is_err());
    }

    #[test]
    fn a_restricted_purchase_needs_a_journal_that_knows_about_it() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("restricted.json");
        let load = || {
            let mut app = city_app();
            crate::saves::install(&mut app, path.clone()).map(|()| {
                app.update();
                app
            })
        };
        let campaign = |app: &App| app.world().resource::<CityLayer>().campaign.clone();
        let mut app = load().unwrap();
        let goods = loop {
            let c = campaign(&app);
            if let Some(item) = c
                .restricted_goods()
                .filter(|&item| c.can_smuggle(item).is_ok())
            {
                break item;
            }
            click(&mut app, Action::Wait);
        };
        let mut expected = campaign(&app);
        expected.smuggle(goods).unwrap();
        app.world_mut()
            .resource_mut::<crate::saves::Slot>()
            .smuggle(goods);
        click(&mut app, Action::Wait);
        expected.wait().unwrap();
        assert_eq!(campaign(&load().unwrap()), expected);
        let mut old: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        old["version"] = 64.into();
        std::fs::write(&path, old.to_string()).unwrap();
        assert!(load().is_err());
    }

    #[test]
    fn research_survives_a_reload_and_puts_its_gear_on_the_equipment_sheet() {
        use sim::{
            city::Supply,
            equipment::{Armour, Item},
            projects::Project,
        };
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("research.json");
        let load = || {
            let mut app = city_app();
            crate::saves::install(&mut app, path.clone()).unwrap();
            app.update();
            app
        };
        let campaign = |app: &App| app.world().resource::<CityLayer>().campaign.clone();
        let offers = |app: &mut App, wanted: Action| {
            let mut buttons = app.world_mut().query::<&Action>();
            buttons.iter(app.world()).any(|a| *a == wanted)
        };
        let vest = Item::Armour(Armour::Composite);
        let mut app = load();
        click(&mut app, Action::Office);
        click(&mut app, Action::ResearchDesk);
        assert!(offers(&mut app, Action::Research(Project::Signals)));
        click(&mut app, Action::Research(Project::Composites));
        assert_eq!(campaign(&app).workbench(), Some(Project::Composites));
        // One project at a time, so the others lose their buttons.
        assert!(!offers(&mut app, Action::Research(Project::Signals)));

        let mut app = load();
        assert_eq!(campaign(&app).workbench(), Some(Project::Composites));
        let agent = campaign(&app).roster().members()[0].soldier.id;
        let sheet = |app: &mut App| {
            click(app, Action::Office);
            click(app, Action::Personnel(agent));
            click(app, Action::Loadout(agent));
            click(app, Action::Slot(sim::equipment::Slot::Armour));
        };
        sheet(&mut app);
        assert!(offers(&mut app, Action::Equip(Item::Armour(Armour::Plate))));
        assert!(!offers(&mut app, Action::Equip(vest)), "not invented yet");
        for back in [Action::Back, Action::Roster] {
            click(&mut app, back);
        }
        for _ in 0..Project::Composites.days() {
            click(&mut app, Action::Wait);
        }
        assert!(campaign(&app).researched(Project::Composites));
        click(&mut app, Action::ResearchDesk);
        click(&mut app, Action::Research(Project::Training));
        for _ in 0..Project::Training.days() {
            click(&mut app, Action::Wait);
        }

        let is_new = |app: &App| {
            let city = app.world().resource::<CityLayer>();
            city.bookmarks.new_gear(&city.campaign, vest)
        };
        let news = |app: &App| {
            let city = app.world().resource::<CityLayer>();
            city.bookmarks.opening(&city.campaign) == hud::Topic::Item(vest)
        };
        let mut app = load();
        assert!(news(&app), "the Daybook opens at its new page");
        sheet(&mut app);
        assert!(is_new(&app), "listed, but nobody has looked at it");
        // From the vest they wear, down a row and back to the new one.
        for key in [KeyCode::ArrowDown, KeyCode::ArrowLeft] {
            app.world_mut()
                .resource_mut::<ButtonInput<KeyCode>>()
                .press(key);
            app.update();
            app.world_mut()
                .resource_mut::<ButtonInput<KeyCode>>()
                .reset_all();
        }
        assert_eq!(app.world().resource::<Selection>().rack.card, Some(vest));
        click(&mut app, Action::Equip(vest));
        assert!(!is_new(&app));
        assert!(!news(&app), "one look counts for both");
        assert_eq!(
            campaign(&app).supply(vest),
            Supply::Limited { free: 2, owned: 3 }
        );

        // The briefing goes out with the squad, into its recording and the save.
        let mut app = load();
        assert!(!is_new(&app), "looking at it is remembered");
        let records = dir.path().join("records");
        app.world_mut()
            .resource_mut::<BattleSim>()
            .record_to(records.clone());
        let ready = campaign(&app);
        let i = (ready.districts().iter())
            .position(|d| ready.incident(d.id).is_some())
            .unwrap();
        click(&mut app, Action::Select(i));
        click(&mut app, Action::Launch(i));
        let state = app.world().resource::<BattleSim>().state();
        let squad = state.battle().unwrap().unit(sim::turn::UnitId(1)).unwrap();
        assert!(squad.briefing().has(Project::Training));
        assert_eq!(squad.loadout().unwrap().armour, Armour::Composite);
        let hash = sim::replay::state_hash(state);
        app.update();
        let record = std::fs::read_dir(records).unwrap().next().unwrap().unwrap();
        let replayed = crate::playtest::replay_file(&record.path()).unwrap();
        assert_eq!(hash, sim::replay::state_hash(&replayed));
        let resumed = load();
        let state = resumed.world().resource::<BattleSim>().state();
        assert_eq!(hash, sim::replay::state_hash(state));

        // Older journals cannot hold a research order, and an unknown one is refused.
        let journal: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        let mut old = journal.clone();
        old["version"] = 31.into();
        let mut unknown = journal;
        unknown["history"][0]["Research"] = "S99".into();
        for broken in [old, unknown] {
            let file = dir.path().join("broken.json");
            std::fs::write(&file, broken.to_string()).unwrap();
            assert!(crate::saves::install(&mut city_app(), file).is_err());
        }
    }

    #[test]
    fn a_shared_finding_survives_a_reload_and_older_journals_refuse_it() {
        use sim::{
            city::{Knowledge, LICENCE_DAYS, Payment, RESALE_DAYS},
            projects::Project,
            sites::{PAX, SENATE},
        };
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("sharing.json");
        let campaign = |app: &App| app.world().resource::<CityLayer>().campaign.clone();
        let mut app = reopened(&path);
        click(&mut app, Action::Office);
        click(&mut app, Action::ResearchDesk);
        click(&mut app, Action::Research(Project::Composites));
        for _ in 0..Project::Composites.days() {
            click(&mut app, Action::Wait);
        }
        let weave = Knowledge::Project(Project::Composites);
        click(&mut app, Action::Sharing(weave));
        click(&mut app, Action::Recipients(weave, SENATE));
        let text = hud_text(&mut app);
        assert!(text.contains(&"Ask for favour".to_owned()));
        assert!(text.contains(&"Ask for gear".to_owned()), "a loudhailer");
        click(&mut app, Action::Recipients(weave, PAX));
        let text = hud_text(&mut app);
        for line in [
            "The gunman on their patrols can wear a composite vest.",
            "Ask for gear",
            "License it",
        ] {
            assert!(text.contains(&line.to_owned()), "{line}: {text:?}");
        }
        assert!(text.iter().any(|t| t.contains("% chance they sell it on")));
        // A licence pays by the week, and the save keeps count.
        let licensed = dir.path().join("licensed.json");
        std::fs::copy(&path, &licensed).unwrap();
        let mut other = reopened(&licensed);
        click(&mut other, Action::Office);
        click(&mut other, Action::ResearchDesk);
        click(&mut other, Action::Sharing(weave));
        click(&mut other, Action::Recipients(weave, PAX));
        click(&mut other, Action::Share(weave, PAX, Payment::Licence));
        let text = hud_text(&mut other);
        let line = "holds the licence. Next fee of 3 funds in 7 days.";
        assert!(text.iter().any(|t| t.ends_with(line)), "{text:?}");
        click(&mut other, Action::ResearchDesk);
        for _ in 0..LICENCE_DAYS {
            click(&mut other, Action::Wait);
        }
        assert_eq!(campaign(&reopened(&licensed)), campaign(&other));

        let before = campaign(&app);
        click(&mut app, Action::Share(weave, PAX, Payment::Funds));
        let after = campaign(&app);
        assert_eq!(after.funding(), before.funding() + weave.price());
        assert!(after.traded(weave));
        let text = hud_text(&mut app);
        assert!(text.contains(&"We have had our price for this one.".to_owned()));
        assert_eq!(campaign(&reopened(&path)), after);

        // Whatever Pax decides, the save decides it the same way.
        click(&mut app, Action::ResearchDesk);
        for _ in 0..RESALE_DAYS {
            click(&mut app, Action::Wait);
        }
        assert_eq!(campaign(&reopened(&path)), campaign(&app));

        let journal: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        let share = journal["history"].as_array().unwrap();
        let share = share.iter().position(|d| d.get("Share").is_some()).unwrap();
        let mut old = journal.clone();
        old["version"] = 43.into();
        let mut unknown = journal;
        unknown["history"][share]["Share"]["finding"] = "S99".into();
        for broken in [old, unknown] {
            let file = dir.path().join("broken.json");
            std::fs::write(&file, broken.to_string()).unwrap();
            assert!(crate::saves::install(&mut city_app(), file).is_err());
        }
    }

    #[test]
    fn case_board_links_survive_a_reload_and_older_journals_refuse_them() {
        use sim::{
            boards::{Board, POST_INTERVAL},
            city::Link,
        };
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("board.json");
        let load = || {
            let mut app = city_app();
            crate::saves::install(&mut app, path.clone()).unwrap();
            app.update();
            app
        };
        let campaign = |game: &App| game.world().resource::<CityLayer>().campaign.clone();
        let office = |game: &App| game.world().resource::<Selection>().office;
        let offers = |game: &mut App, action: Action| {
            let world = game.world_mut();
            world.query::<&Action>().iter(world).any(|a| *a == action)
        };
        let mut app = load();
        // The post brings the first document to a Bureau that never answers a call.
        while campaign(&app).day() < POST_INTERVAL {
            click(&mut app, Action::Wait);
        }
        let (clue, _) = campaign(&app).evidence()[0];
        let right = Link {
            clue,
            thread: clue.answers().unwrap(),
        };
        let threads = Board::Source.threads();
        let wrong = threads.into_iter().find(|&t| t != right.thread).unwrap();
        let wrong = Link {
            clue,
            thread: wrong,
        };
        click(&mut app, Action::Office);
        click(&mut app, Action::CaseBoard);
        click(&mut app, Action::Thread(wrong.thread));
        assert!(offers(&mut app, Action::TestLink(wrong)));
        assert!(!offers(&mut app, Action::TestLink(right)));
        click(&mut app, Action::TestLink(wrong));
        assert!(!offers(&mut app, Action::TestLink(wrong)), "being checked");
        assert_eq!(campaign(&load()), campaign(&app));
        click(&mut app, Action::Wait);
        assert!(campaign(&app).is_false_lead(wrong));
        assert!(matches!(office(&app), OfficePage::Board { .. }));

        // The arrow keys walk down the questions.
        let first = office(&app);
        let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        keys.press(Bind::Next.default_key());
        app.update();
        let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        keys.reset_all();
        assert_ne!(office(&app), first);
        click(&mut app, Action::Thread(right.thread));
        click(&mut app, Action::TestLink(right));
        click(&mut app, Action::Wait);
        assert_eq!(campaign(&app).answer(right.thread), Some(clue));
        assert_eq!(campaign(&load()), campaign(&app));
        click(&mut app, Action::Back);
        assert_eq!(office(&app), OfficePage::Roster);

        let journal: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        let position = journal["history"].as_array().unwrap();
        let link = position
            .iter()
            .position(|d| d.get("Link").is_some())
            .unwrap();
        let mut old = journal.clone();
        old["version"] = 37.into();
        let mut unknown = journal;
        unknown["history"][link]["Link"]["clue"] = "record:nothing".into();
        for broken in [old, unknown] {
            let file = dir.path().join("broken.json");
            std::fs::write(&file, broken.to_string()).unwrap();
            assert!(crate::saves::install(&mut city_app(), file).is_err());
        }
    }

    #[test]
    fn laboratory_order_survives_reload_and_briefs_the_next_dispatch() {
        use sim::city::{HeatResearch, StokerIntel};
        use sim::heat::DistrictId;
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("lab.json");
        // A completed investigation recorded through BattleSim, followed by
        // waits up to the eve of the next Stoker incident.
        std::fs::write(&path, include_bytes!("../tests/fixtures/stoker-lab.json")).unwrap();
        let load = || {
            let mut app = city_app();
            crate::saves::install(&mut app, path.clone()).unwrap();
            app.update();
            app
        };
        let mut app = load();
        let campaign = |game: &App| game.world().resource::<CityLayer>().campaign.clone();
        let source = DistrictId(1);
        assert_eq!(
            campaign(&app).heat_research(),
            HeatResearch::Recovered(source)
        );
        click(&mut app, Action::Office);
        click(&mut app, Action::Laboratory);
        click(&mut app, Action::StudyHeatOrgan);
        let mut resumed = load();
        assert_eq!(campaign(&app), campaign(&resumed));
        assert!(matches!(
            campaign(&resumed).heat_research(),
            HeatResearch::Studying { .. }
        ));
        click(&mut resumed, Action::Office);
        click(&mut resumed, Action::Wait);
        let mut finished = load();
        assert_eq!(campaign(&resumed), campaign(&finished));
        assert_eq!(
            campaign(&finished).heat_research(),
            HeatResearch::Complete(source)
        );
        assert_eq!(
            campaign(&finished).stoker_intel(source),
            Some(StokerIntel::Catalogued)
        );
        let records = dir.path().join("records");
        finished
            .world_mut()
            .resource_mut::<BattleSim>()
            .record_to(records.clone());
        click(&mut finished, Action::Select(1));
        click(&mut finished, Action::Launch(1));
        let start = finished.world().resource::<BattleSim>().state();
        assert!(start.battle().unwrap().units().any(|u| u.kind()
            == sim::battle::UnitKind::Stoker(sim::battle::HeatOrgan::Exposed)
            && u.footprint() == sim::battle::Footprint::Square));
        let hash = sim::replay::state_hash(start);
        let replay = std::fs::read_dir(records)
            .unwrap()
            .next()
            .unwrap()
            .unwrap()
            .path();
        assert_eq!(
            hash,
            sim::replay::state_hash(&crate::playtest::replay_file(&replay).unwrap())
        );
        let restored = load();
        assert_eq!(
            hash,
            sim::replay::state_hash(restored.world().resource::<BattleSim>().state())
        );
    }

    #[test]
    fn the_ledger_hires_one_crew_and_reports_the_opening() {
        use sim::headquarters::{Room::Workshop, RoomStatus};
        let mut app = city_app();
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("office.json");
        crate::saves::install(&mut app, path.clone()).unwrap();
        click(&mut app, Action::Office);
        let funds = app.world().resource::<CityLayer>().campaign.funding();
        click(&mut app, Action::Restore(Workshop));
        let city = app.world().resource::<CityLayer>();
        assert_eq!(city.campaign.funding(), funds - Workshop.price());
        assert_eq!(city.campaign.headquarters().project(), Some(Workshop));
        let mut restored = city_app();
        crate::saves::install(&mut restored, path.clone()).unwrap();
        assert_eq!(
            restored.world().resource::<CityLayer>().campaign,
            city.campaign
        );
        restored.update();
        let mut app = restored;
        click(&mut app, Action::Office);
        click(&mut app, Action::Wait);
        let city = app.world().resource::<CityLayer>();
        assert_eq!(
            city.campaign
                .headquarters()
                .status(Workshop, city.campaign.day()),
            RoomStatus::Open
        );
        assert!(city.news.contains(&CityEvent::RoomOpened(Workshop)));
        let mut restored = city_app();
        crate::saves::install(&mut restored, path).unwrap();
        assert_eq!(
            restored.world().resource::<CityLayer>().campaign,
            city.campaign
        );
        assert_eq!(app.world().resource::<Selection>().screen, Screen::Office);
        click(&mut app, Action::Back);
        assert_eq!(app.world().resource::<Selection>().screen, Screen::Map);
    }

    #[test]
    fn the_ledger_digs_below_the_house_and_the_save_replays_it() {
        use sim::headquarters::{Level, Room::Workshop};
        let mut app = city_app();
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("dig.json");
        crate::saves::install(&mut app, path.clone()).unwrap();
        click(&mut app, Action::Office);
        click(&mut app, Action::Restore(Workshop));
        click(&mut app, Action::Wait);
        click(&mut app, Action::Dig);
        assert!(app.world().resource::<CityLayer>().refusal.is_none());
        click(&mut app, Action::Wait);
        let city = app.world().resource::<CityLayer>();
        assert!(city.news.contains(&CityEvent::LevelDug(1)));
        assert_eq!(city.campaign.headquarters().level(1), Some(Level::Bays));
        click(&mut app, Action::Build(1, Workshop));
        assert!(app.world().resource::<CityLayer>().refusal.is_none());
        click(&mut app, Action::Wait);
        let city = app.world().resource::<CityLayer>();
        assert_eq!(city.campaign.headquarters().bay(1, 0), Some(Workshop));
        let mut restored = city_app();
        crate::saves::install(&mut restored, path).unwrap();
        assert_eq!(
            restored.world().resource::<CityLayer>().campaign,
            city.campaign
        );

        restored.update();
        click(&mut restored, Action::Office);
        click(&mut restored, Action::Rooms);
        click(&mut restored, Action::Previous);
        assert!(
            hud_text(&mut restored)
                .iter()
                .any(|t| t.contains("Bay 3   ·   Empty"))
        );
        click(&mut restored, Action::Next);
        assert_eq!(
            restored.world().resource::<Selection>().office,
            OfficePage::Rooms(0)
        );
        for _ in 0..3 {
            click(&mut restored, Action::Previous);
        }
        assert!(
            hud_text(&mut restored)
                .iter()
                .any(|t| t.contains("Bay 1   ·   Workshop"))
        );
        click(&mut restored, Action::Visit);
        assert_eq!(
            restored.world().resource::<Selection>().office,
            OfficePage::Roster
        );
        assert_eq!(
            restored.world().resource::<CityLayer>().campaign,
            city.campaign
        );
    }

    #[test]
    fn deploy_and_debrief_hold_the_pause_until_the_camera_lands() {
        let mut app = city_app();
        let city = app.world().resource::<CityLayer>();
        let index = city
            .campaign
            .districts()
            .iter()
            .rposition(|d| city.campaign.incident(d.id).is_some())
            .unwrap();
        let district = city.campaign.districts()[index].id;
        let mut expected = city.campaign.clone();
        let plan = expected.launch(district).unwrap();
        click(&mut app, Action::Select(index));
        click(&mut app, Action::Launch(index));
        assert_eq!(
            app.world().resource::<CityLayer>().campaign.mission(),
            Some(plan)
        );
        assert!(app.world().contains_resource::<view::Flight>());
        assert!(app.world().contains_resource::<BattlePaused>());
        for _ in 0..20 {
            app.update();
        }
        assert!(!app.world().contains_resource::<BattlePaused>());
        assert!(!app.world().contains_resource::<view::Flight>());
        let sim = app.world().resource::<BattleSim>();
        assert!(sim.log().is_empty());
        let mut battle = app.world_mut().resource_mut::<BattleSim>();
        for _ in 0..120 {
            let b = battle.battle().unwrap();
            if b.outcome().is_some() {
                break;
            }
            let unit = b.active().unwrap();
            if b.unit(unit).unwrap().side() == sim::battle::Side::Squad {
                battle.send(sim::battle::Command::Ignite { unit });
            }
            battle.send(sim::battle::Command::EndTurn);
        }
        let report = battle.dispatch(plan).unwrap().report().unwrap();
        let heat = report.heat_added.saturating_sub(sim::heat::DECAY_PER_DAY);
        app.world_mut().resource_mut::<MissionResults>().0 = Some(report);
        app.update();
        click(
            &mut app,
            Action::Debrief(sim::results::Disclosure::Suppress),
        );
        assert!(app.world().contains_resource::<view::Flight>());
        assert!(app.world().contains_resource::<BattlePaused>());
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(DISTRICTS[1].default_key());
        app.update();
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .reset_all();
        for _ in 0..20 {
            app.update();
        }
        let city = app.world().resource::<CityLayer>();
        assert!(city.campaign.mission().is_none() && city.refusal.is_none());
        assert_eq!(city.campaign.day(), 2);
        assert_eq!(city.campaign.heat(district), heat);
        assert!(app.world().contains_resource::<BattlePaused>());
        assert!(!app.world().contains_resource::<view::Flight>());
    }

    #[test]
    fn memorial_opens_the_original_file_after_a_wipe_and_reload() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("memorial.json");
        let mut app = city_app();
        crate::saves::install(&mut app, path.clone()).unwrap();
        app.update();
        let c = &app.world().resource::<CityLayer>().campaign;
        let i = c
            .districts()
            .iter()
            .position(|d| c.incident(d.id).is_some())
            .unwrap();
        click(&mut app, Action::Select(i));
        click(&mut app, Action::Launch(i));
        let plan = app
            .world()
            .resource::<CityLayer>()
            .campaign
            .mission()
            .unwrap();
        let mut battle = app.world_mut().resource_mut::<BattleSim>();
        for _ in 0..150 {
            let b = battle.battle().unwrap();
            if b.outcome().is_some() {
                break;
            }
            let unit = b.active().unwrap();
            if b.unit(unit).unwrap().side() == sim::battle::Side::Squad {
                if b.round_number() >= 10 {
                    battle.send(sim::battle::Command::Abandon { unit });
                    break;
                }
                if unit.0 != 4 {
                    battle.send(sim::battle::Command::Ignite { unit });
                }
            }
            battle.send(sim::battle::Command::EndTurn);
        }
        let report = battle.dispatch(plan).unwrap().report().unwrap();
        app.world_mut().resource_mut::<MissionResults>().0 = Some(report);
        for _ in 0..20 {
            app.update();
        }
        click(&mut app, Action::Debrief(Disclosure::Suppress));
        let mut restored = city_app();
        crate::saves::install(&mut restored, path).unwrap();
        restored.update();
        let c = restored.world().resource::<CityLayer>().campaign.clone();
        assert_eq!(c.memorial().count(), 3);
        assert_eq!(c.roster().missing().len(), 1);
        let id = c.memorial().next().unwrap().agent;
        click(&mut restored, Action::Office);
        let missing = c.roster().missing()[0].0.id;
        click(&mut restored, Action::History(missing, 0));
        assert!(
            restored
                .world_mut()
                .query::<&Text>()
                .iter(restored.world())
                .any(|s| s.contains("Failed · Missing"))
        );
        click(&mut restored, Action::Back);
        click(&mut restored, Action::Memorial);
        click(&mut restored, Action::History(id, 0));
        for line in ["Joined the Bureau", "Lost", "Back to memorial"] {
            assert!(
                restored
                    .world_mut()
                    .query::<&Text>()
                    .iter(restored.world())
                    .any(|s| s.contains(line))
            );
        }
        click(&mut restored, Action::Back);
        click(&mut restored, Action::Roster);
        assert_eq!(restored.world().resource::<CityLayer>().campaign, c);
    }
}
